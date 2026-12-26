// Monocard Pocket: a batch of camera photos imported in a foreground
// service (§5023), so it goes on with the screen off: each downloaded to a
// file of the app's own, checked against the size the camera gave, then
// written to the Imports destination through MediaStore and put in the
// ledger. A file that fails the check is neither written nor recorded.
// GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.IBinder
import android.os.PowerManager
import android.provider.MediaStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.io.File

/** Where a batch stands, for the camera screen and the notification. */
data class ImportProgress(
    val total: Int = 0,
    /** Photos done so far, written or failed. */
    val done: Int = 0,
    val written: Int = 0,
    val failed: List<String> = emptyList(),
    val current: String? = null,
    val bytes: Long = 0,
    val running: Boolean = false,
    val stopped: Boolean = false,
    /** How many batches ended since the app started: the gallery reads
     *  itself again when it moves. */
    val finished: Int = 0,
    val seconds: Double = 0.0,
)

object Importer {
    private val _progress = MutableStateFlow(ImportProgress())
    val progress: StateFlow<ImportProgress> = _progress

    @Volatile var stopAsked = false
        private set

    /** The batch the service is to run, handed over in memory: the
     *  service runs in the app's own process. */
    internal var pending: Batch? = null

    data class Batch(val camera: String, val photos: List<CameraPhoto>)

    fun start(context: Context, camera: String, photos: List<CameraPhoto>) {
        if (_progress.value.running || photos.isEmpty()) return
        pending = Batch(camera, photos)
        stopAsked = false
        _progress.update { ImportProgress(total = photos.size, running = true, finished = it.finished) }
        context.startForegroundService(Intent(context, ImportService::class.java))
    }

    fun stop() {
        stopAsked = true
    }

    internal fun update(f: (ImportProgress) -> ImportProgress) = _progress.update(f)
}

class ImportService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var job: Job? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val batch = Importer.pending
        Importer.pending = null
        startForeground(1, notification("Connecting to the camera", 0, batch?.photos?.size ?: 0), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        if (batch == null || job != null) {
            if (job == null) stopSelf()
            return START_NOT_STICKY
        }
        // The batch goes on with the screen off: the CPU and the Wi-Fi
        // held awake while it runs, let go when it ends.
        val power = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "MonocardPocket:import")
        val wifi = getSystemService(WifiManager::class.java)
            .createWifiLock(WifiManager.WIFI_MODE_FULL_LOW_LATENCY, "MonocardPocket:import")
        job = scope.launch {
            power.acquire(6 * 60 * 60 * 1000L)
            wifi.acquire()
            try {
                run(batch)
            } finally {
                runCatching { wifi.release() }
                runCatching { power.release() }
                if (!CameraLink.inUse) CameraLink.disconnect(this@ImportService)
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
            }
        }
        return START_NOT_STICKY
    }

    private fun run(batch: Importer.Batch) {
        val to = Destinations.imports(this)
        val ledger = Ledger.of(this)
        val started = System.nanoTime()
        val temp = File(cacheDir, "import.tmp")
        for ((i, p) in batch.photos.withIndex()) {
            if (Importer.stopAsked) break
            Importer.update { it.copy(current = p.file, bytes = 0) }
            notify(notification("Copying ${i + 1} of ${batch.photos.size}: ${p.file}", i, batch.photos.size))
            // The camera gone (its Wi-Fi off, out of reach): every next
            // file would fail too, so the batch ends here.
            if (CameraLink.state.value !is CameraLink.State.On) {
                Importer.update { it.copy(failed = it.failed + "The camera's Wi-Fi went away: stopped before ${p.file}") }
                break
            }
            val attempt = {
                CameraLink.download(p, temp, stop = { Importer.stopAsked }) { got ->
                    Importer.update { it.copy(bytes = got) }
                }
                val mime = if (p.isRaw) "image/x-adobe-dng" else "image/jpeg"
                val uri = Destinations.write(this, to, temp, p.file, mime)
                // MediaStore names a file anew where the name is taken
                // ("R0000176 (1).JPG"): the ledger keeps the name written.
                val written = runCatching {
                    contentResolver.query(uri, arrayOf(MediaStore.MediaColumns.DISPLAY_NAME), null, null, null)
                        ?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                }.getOrNull() ?: p.file
                ledger.record(PhotoKey.of(batch.camera, p), p.store, to.volume, to.relativePath + written)
            }
            var result = runCatching { attempt() }
            // A transfer cut short (the radio dozing a moment with the
            // screen off, §5049) is tried once more while the camera is
            // still joined; the camera's own refusal and a card gone are
            // not.
            val again = result.exceptionOrNull()?.let {
                it is java.io.IOException && it !is CameraError
            } == true
            if (again && !Importer.stopAsked && CameraLink.state.value is CameraLink.State.On) {
                temp.delete()
                Thread.sleep(2000)
                result = runCatching { attempt() }
            }
            temp.delete()
            if (Importer.stopAsked && result.isFailure) break
            Importer.update {
                it.copy(
                    done = it.done + 1,
                    written = it.written + if (result.isSuccess) 1 else 0,
                    failed = if (result.isSuccess) it.failed else it.failed + "${p.file}: ${result.exceptionOrNull()?.message}",
                )
            }
            // A card taken out stops the batch: every next file would fail.
            if (result.exceptionOrNull() is VolumeGone) break
        }
        Importer.update {
            it.copy(
                running = false,
                current = null,
                stopped = Importer.stopAsked,
                finished = it.finished + 1,
                seconds = (System.nanoTime() - started) / 1e9,
            )
        }
    }

    private fun notification(text: String, done: Int, total: Int): Notification {
        val manager = getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel("import", "Import from the camera", NotificationManager.IMPORTANCE_LOW),
        )
        return Notification.Builder(this, "import")
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentTitle("Importing from the camera")
            .setContentText(text)
            .setProgress(total, done, total == 0)
            .setOngoing(true)
            .build()
    }

    private fun notify(n: Notification) {
        getSystemService(NotificationManager::class.java).notify(1, n)
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }
}
