// Monocard Pocket: the GR IV's Wi-Fi (§5022, §5023). The camera's own
// network asked for by name and password, the app's requests to the
// camera bound to it, and the read-only routes the import uses: GET
// alone, nothing that shoots, sets or deletes. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.wifi.WifiNetworkSpecifier
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.security.MessageDigest

/** The camera's address on its own network. */
private const val CAMERA = "http://192.168.0.1"

/** A store of the camera: `in`, its memory, or `sd1`, its card. */
data class Store(val name: String, val photos: Int)

/** What `/v1/props` says that the import needs. The serial number is
 *  read only to make [camera], never kept nor shown. */
data class CameraInfo(val model: String, val firmware: String, val battery: Int, val stores: List<Store>, val camera: String)

/** A file on the camera, with what `/info` gives of it. */
data class CameraPhoto(
    val store: String,
    val dir: String,
    val file: String,
    val size: Long,
    /** The capture, local, to the second, as the camera gives it. */
    val taken: String,
) {
    val isRaw: Boolean get() = file.endsWith(".DNG", true)
    val base: String get() = file.substringBeforeLast('.')
}

/** The camera answered, but with an error in its body (it says so with
 *  HTTP 200 and an `errCode` other than 200, §5022). */
class CameraError(message: String) : IOException(message)

object CameraLink {
    sealed interface State {
        data object Off : State
        data object Asking : State
        data class On(val network: Network) : State
        data class Failed(val why: String) : State
    }

    private val _state = MutableStateFlow<State>(State.Off)
    val state: StateFlow<State> = _state

    private var callback: ConnectivityManager.NetworkCallback? = null
    private var joinedAt = 0L

    /** Whether GR WORLD is on the phone: what takes the camera's Wi-Fi
     *  back is said only where it can be. */
    fun grWorldInstalled(context: Context): Boolean = runCatching {
        context.packageManager.getPackageInfo("com.ricohimaging.grworld", 0)
    }.isSuccess

    /** Whether the camera screen is shown: a batch that ends with it gone
     *  lets the network go. */
    @Volatile var inUse = false

    /** Ask Android for the camera's network, `ssid` with `password`.
     *  Android asks the user once; no location is needed for it. WPA3
     *  alone: the GR IV offers WPA2 and WPA3 together, and turned a WPA2
     *  connection away at once, as GR WORLD's WPA3 one went through
     *  (§5023). */
    fun connect(context: Context, ssid: String, password: String) {
        // The network asked before let go, not the camera's Bluetooth
        // link: the camera keeps its Wi-Fi only while that stays (§5030).
        dropNetwork(context)
        val specifier = WifiNetworkSpecifier.Builder()
            .setSsid(ssid)
            .apply { if (password.isNotEmpty()) setWpa3Passphrase(password) }
            .build()
        val manager = context.getSystemService(ConnectivityManager::class.java)
        val request = NetworkRequest.Builder()
            .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
            // It has no internet, and is not asked to.
            .removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
            .setNetworkSpecifier(specifier)
            .build()
        val cb = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                joinedAt = android.os.SystemClock.elapsedRealtime()
                _state.value = State.On(network)
            }

            override fun onLost(network: Network) {
                // Lost within seconds of joining is GR WORLD's mark: it
                // takes the camera's Wi-Fi back while it runs (§5023).
                val soon = android.os.SystemClock.elapsedRealtime() - joinedAt < 30_000
                _state.value = State.Failed(
                    if (soon) "The camera's Wi-Fi was taken back as soon as it was joined: GR WORLD does that while it runs. Force it to stop, then try again."
                    else "The camera's Wi-Fi went away",
                )
            }

            override fun onUnavailable() {
                callback = null
                _state.value = State.Failed("The camera's network was not joined: is its Wi-Fi on, and GR WORLD stopped?")
            }
        }
        _state.value = State.Asking
        callback = cb
        manager.requestNetwork(request, cb)
    }

    /** Joining given up before it was asked: `why` said on the screen. */
    fun refused(why: String) {
        _state.value = State.Failed(why)
    }

    /** Let the camera's network go; the phone goes back to its own. */
    fun disconnect(context: Context) {
        // The camera's Bluetooth link, held while on its network, let go.
        CameraBle.close()
        dropNetwork(context)
    }

    private fun dropNetwork(context: Context) {
        val manager = context.getSystemService(ConnectivityManager::class.java)
        callback?.let { runCatching { manager.unregisterNetworkCallback(it) } }
        callback = null
        _state.value = State.Off
    }

    private fun network(): Network =
        (state.value as? State.On)?.network ?: throw IOException("Not connected to the camera")

    /** A GET on the camera, through its network alone. */
    private fun get(path: String, timeout: Int = 10_000): HttpURLConnection {
        val c = network().openConnection(URL("$CAMERA$path")) as HttpURLConnection
        c.requestMethod = "GET"
        c.connectTimeout = timeout
        c.readTimeout = timeout
        c.useCaches = false
        return c
    }

    private fun json(path: String): JSONObject {
        val c = get(path)
        try {
            if (c.responseCode != 200) throw CameraError("HTTP ${c.responseCode} for $path")
            val o = JSONObject(c.inputStream.bufferedReader().readText())
            val code = o.optInt("errCode", 200)
            if (code != 200) throw CameraError("${o.optString("errMsg", "error")} ($code) for $path")
            return o
        } finally {
            c.disconnect()
        }
    }

    private fun enc(s: String) = URLEncoder.encode(s, "UTF-8")

    fun info(): CameraInfo {
        val o = json("/v1/props")
        val stores = o.optJSONArray("storages")?.let { a ->
            (0 until a.length()).map { a.getJSONObject(it) }
                .filter { it.optBoolean("equipped") && it.optBoolean("available") }
                .map { Store(it.getString("name"), it.optInt("numOfPhotos")) }
        } ?: listOf(Store("sd1", 0))
        val model = o.optString("model")
        val digest = MessageDigest.getInstance("SHA-256")
            .digest("$model\u0000${o.optString("serialNo")}".toByteArray())
        val camera = digest.take(8).joinToString("") { "%02x".format(it) }
        return CameraInfo(model, o.optString("firmwareVersion"), o.optInt("battery", -1), stores, camera)
    }

    /** The files of `store`, as `dir/file` pairs. */
    fun list(store: String): List<Pair<String, String>> {
        val dirs = json("/v1/photos?storage=${enc(store)}").optJSONArray("dirs") ?: return emptyList()
        return (0 until dirs.length()).flatMap { i ->
            val d = dirs.getJSONObject(i)
            val files = d.optJSONArray("files") ?: return@flatMap emptyList()
            (0 until files.length()).map { d.getString("name") to files.getString(it) }
        }
    }

    fun photo(store: String, dir: String, file: String): CameraPhoto {
        val o = json("/v1/photos/${enc(dir)}/${enc(file)}/info?storage=${enc(store)}")
        return CameraPhoto(store, dir, file, o.getLong("size"), o.optString("datetime"))
    }

    /** The camera's own 720x480 JPEG of a photo (§5022). */
    fun thumb(p: CameraPhoto): Bitmap? {
        val c = get("/v1/photos/${enc(p.dir)}/${enc(p.file)}?size=thumb&storage=${enc(p.store)}")
        return try {
            if (c.responseCode != 200 || c.contentType?.startsWith("image/") != true) null
            else c.inputStream.use { BitmapFactory.decodeStream(it) }
        } finally {
            c.disconnect()
        }
    }

    /** The whole file of `p` into `to`, `progress` told the bytes so far;
     *  `stop` asked between reads. The bytes are checked against the size
     *  the camera gave: a short or long file is an error, `to` deleted. */
    fun download(p: CameraPhoto, to: File, stop: () -> Boolean, progress: (Long) -> Unit) {
        val c = get("/v1/photos/${enc(p.dir)}/${enc(p.file)}?size=full&storage=${enc(p.store)}", timeout = 30_000)
        try {
            if (c.responseCode != 200) throw CameraError("HTTP ${c.responseCode} for ${p.file}")
            if (c.contentType?.startsWith("application/json") == true) {
                throw CameraError("the camera refused ${p.file}")
            }
            var got = 0L
            c.inputStream.use { input ->
                to.outputStream().use { out ->
                    val buffer = ByteArray(256 * 1024)
                    while (true) {
                        if (stop()) throw InterruptedException("stopped")
                        val n = input.read(buffer)
                        if (n < 0) break
                        out.write(buffer, 0, n)
                        got += n
                        progress(got)
                    }
                }
            }
            if (got != p.size) throw CameraError("${p.file}: $got bytes, the camera said ${p.size}")
        } catch (e: Exception) {
            to.delete()
            throw e
        } finally {
            c.disconnect()
        }
    }
}
