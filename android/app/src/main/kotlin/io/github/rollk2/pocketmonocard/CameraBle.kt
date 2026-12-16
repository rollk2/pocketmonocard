// Monocard Pocket: the GR IV's Wi-Fi turned on over Bluetooth (§5025), as
// GR WORLD does, so the camera need not be woken by another app. Its
// network name and password are read from the camera, and two values
// may be written: the camera's power, 1, where it is off or asleep
// (§5026), and the WLAN network type, 1, its access point on. Nothing
// else is written. The UUIDs are the community's reading of the
// GR II/III profile (dm-zharov/ricoh-gr-bluetooth-api), reported the
// same on a GR IV 1.11. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.annotation.SuppressLint
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.content.IntentFilter
import android.content.Intent
import android.content.BroadcastReceiver
import android.bluetooth.le.ScanSettings
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanCallback
import android.content.Context
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeout
import java.io.IOException
import java.util.UUID

/** The camera's network as it gives it over Bluetooth. */
data class CameraWlan(val ssid: String, val password: String)

@SuppressLint("MissingPermission") // asked for by the screen before any call
object CameraBle {
    private val WLAN = UUID.fromString("F37F568F-9071-445D-A938-5441F2E82399")
    private val NETWORK_TYPE = UUID.fromString("9111CDD0-9F01-45C4-A2D4-E09E8FB0424D")
    private val SSID = UUID.fromString("90638E5A-E77D-409D-B550-78F7E1CA5AB4")
    private val PASSPHRASE = UUID.fromString("0F38279C-FE9E-461B-8596-81287E8C9A81")
    private val CAMERA = UUID.fromString("4B445988-CAA0-4DD3-941D-37B4F52ACA86")
    private val OPERATION_MODE = UUID.fromString("1452335A-EC7F-4877-B8AB-0F72E18BB295")

    /** The operation modes: 2 a camera off with its Bluetooth awake
     *  ("BLE startup"), 1 playback, where it serves its photos. */
    private const val BLE_STARTUP: Byte = 2
    private const val PLAYBACK: Byte = 1

    /** The network type that is the camera's access point. */
    private const val ACCESS_POINT: Byte = 1

    /** Kept open while the app is on the camera's network: a camera that
     *  loses its Bluetooth peer may turn its Wi-Fi off. */
    private var gatt: BluetoothGatt? = null

    /** The GR cameras the phone is paired with, by name ("GR_" and six
     *  letters and digits): a pairing is the phone's, so GR WORLD's
     *  serves. */
    fun paired(context: Context): List<BluetoothDevice> {
        val adapter = context.getSystemService(BluetoothManager::class.java)?.adapter ?: return emptyList()
        if (!adapter.isEnabled) return emptyList()
        return adapter.bondedDevices.filter { it.name?.startsWith("GR_") == true }
    }

    private class Waits {
        val connected = CompletableDeferred<Unit>()
        val discovered = CompletableDeferred<Unit>()
        var read: CompletableDeferred<ByteArray>? = null
        var written: CompletableDeferred<Unit>? = null
    }

    /** The camera's network turned on, and its name and password read. */
    suspend fun wake(context: Context, device: BluetoothDevice): CameraWlan {
        // A camera off, idle a while, drops the first link before its
        // services are read (status 8, the link's time out), and takes
        // the next (§5030): asked again, three times at most.
        var last: Exception? = null
        repeat(3) {
            try {
                return wakeOnce(context, device)
            } catch (e: Early) {
                last = e
                delay(1_000)
            }
        }
        throw last ?: IOException("the camera's Bluetooth did not answer")
    }

    /** The link lost before the camera's services were read: worth
     *  asking again. */
    private class Early(message: String) : IOException(message)

    private suspend fun wakeOnce(context: Context, device: BluetoothDevice): CameraWlan {
        close()
        val waits = Waits()
        val callback = object : BluetoothGattCallback() {
            override fun onConnectionStateChange(g: BluetoothGatt, status: Int, state: Int) {
                when {
                    state == BluetoothProfile.STATE_CONNECTED -> waits.connected.complete(Unit)
                    else -> {
                        val e = IOException("the camera's Bluetooth closed ($status)")
                        waits.connected.completeExceptionally(e)
                        waits.discovered.completeExceptionally(e)
                        waits.read?.completeExceptionally(e)
                        waits.written?.completeExceptionally(e)
                    }
                }
            }

            override fun onServicesDiscovered(g: BluetoothGatt, status: Int) {
                if (status == BluetoothGatt.GATT_SUCCESS) waits.discovered.complete(Unit)
                else waits.discovered.completeExceptionally(IOException("the camera's services were not read ($status)"))
            }

            override fun onCharacteristicRead(g: BluetoothGatt, c: BluetoothGattCharacteristic, value: ByteArray, status: Int) {
                if (status == BluetoothGatt.GATT_SUCCESS) waits.read?.complete(value)
                else waits.read?.completeExceptionally(IOException("the camera refused a read ($status)"))
            }

            override fun onCharacteristicWrite(g: BluetoothGatt, c: BluetoothGattCharacteristic, status: Int) {
                if (status == BluetoothGatt.GATT_SUCCESS) waits.written?.complete(Unit)
                else waits.written?.completeExceptionally(IOException("the camera refused its Wi-Fi on ($status)"))
            }
        }
        val g = device.connectGatt(context, false, callback, BluetoothDevice.TRANSPORT_LE)
            ?: throw IOException("the camera's Bluetooth could not be opened")
        gatt = g
        try {
            try {
                withTimeout(15_000) { waits.connected.await() }
                g.discoverServices()
                withTimeout(15_000) { waits.discovered.await() }
            } catch (e: Exception) {
                throw Early(e.message ?: "the camera's Bluetooth closed")
            }
            val wlan = g.getService(WLAN) ?: throw IOException("the camera has no Wi-Fi control service")
            suspend fun readBytes(c: BluetoothGattCharacteristic): ByteArray {
                val wait = CompletableDeferred<ByteArray>().also { waits.read = it }
                if (!g.readCharacteristic(c)) throw IOException("the camera's ${c.uuid} was not read")
                return withTimeout(10_000) { wait.await() }
            }
            suspend fun read(uuid: UUID): String {
                val c = wlan.getCharacteristic(uuid) ?: throw IOException("the camera lacks $uuid")
                // UTF-8, padded with NULs at its end.
                return readBytes(c).toString(Charsets.UTF_8).trimEnd('\u0000')
            }
            suspend fun write(c: BluetoothGattCharacteristic, value: Byte, what: String) {
                val wait = CompletableDeferred<Unit>().also { waits.written = it }
                val started = g.writeCharacteristic(c, byteArrayOf(value), BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT)
                if (started != BluetoothGatt.GATT_SUCCESS) throw IOException("the camera was not asked $what ($started)")
                withTimeout(10_000) { wait.await() }
            }
            val type = wlan.getCharacteristic(NETWORK_TYPE) ?: throw IOException("the camera lacks its network type")
            write(type, ACCESS_POINT, "its Wi-Fi on")
            // A camera off is in BLE startup: started in playback, as GR
            // WORLD starts it, read in Bluetooth's log (§5031). A camera
            // already on is written nothing more.
            g.getService(CAMERA)?.getCharacteristic(OPERATION_MODE)?.let { mode ->
                if (runCatching { readBytes(mode).firstOrNull() }.getOrNull() == BLE_STARTUP) {
                    write(mode, PLAYBACK, "to start")
                }
            }
            return CameraWlan(read(SSID), read(PASSPHRASE))
        } catch (e: Exception) {
            close()
            throw e
        }
    }

    private val CONTROL = UUID.fromString("0F291746-0C80-4726-87A7-3C501FD3B4B6")
    private val PAIRED_NAME = UUID.fromString("FE3A32F8-A189-42DE-A391-BC81AE4DAA76")

    /** GR cameras advertising nearby, each told to `found` once, until
     *  the scan returned is stopped. A camera in its pairing mode is
     *  among them; no location is asked (§5033). */
    fun scan(context: Context, found: (BluetoothDevice) -> Unit): ScanCallback? {
        val scanner = context.getSystemService(BluetoothManager::class.java)?.adapter?.bluetoothLeScanner ?: return null
        val seen = HashSet<String>()
        val callback = object : ScanCallback() {
            override fun onScanResult(type: Int, result: ScanResult) {
                val d = result.device
                val name = result.scanRecord?.deviceName ?: d.name ?: return
                if (name.startsWith("GR_") && seen.add(d.address)) found(d)
            }
        }
        scanner.startScan(null, ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), callback)
        return callback
    }

    fun stopScan(context: Context, callback: ScanCallback?) {
        callback ?: return
        runCatching { context.getSystemService(BluetoothManager::class.java)?.adapter?.bluetoothLeScanner?.stopScan(callback) }
    }

    /** `device`, a camera in its pairing mode, paired with the phone as
     *  GR WORLD pairs it (§5033): a link, Android's own pairing (the
     *  same code on both screens, confirmed on each), then the phone's
     *  name written to the camera's paired device name, which the camera
     *  shows. Nothing else is written. */
    suspend fun pair(context: Context, device: BluetoothDevice) {
        close()
        val bonded = CompletableDeferred<Unit>()
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(c: Context, intent: Intent) {
                val d = intent.getParcelableExtra(BluetoothDevice.EXTRA_DEVICE, BluetoothDevice::class.java)
                if (d?.address != device.address) return
                when (intent.getIntExtra(BluetoothDevice.EXTRA_BOND_STATE, BluetoothDevice.ERROR)) {
                    BluetoothDevice.BOND_BONDED -> bonded.complete(Unit)
                    BluetoothDevice.BOND_NONE -> bonded.completeExceptionally(IOException("the pairing was refused or ran out of time"))
                }
            }
        }
        androidx.core.content.ContextCompat.registerReceiver(
            context, receiver, IntentFilter(BluetoothDevice.ACTION_BOND_STATE_CHANGED),
            androidx.core.content.ContextCompat.RECEIVER_EXPORTED,
        )
        try {
            val waits = Waits()
            val callback = object : BluetoothGattCallback() {
                override fun onConnectionStateChange(g: BluetoothGatt, status: Int, state: Int) {
                    if (state == BluetoothProfile.STATE_CONNECTED) waits.connected.complete(Unit)
                    else {
                        val e = IOException("the camera's Bluetooth closed ($status)")
                        waits.connected.completeExceptionally(e)
                        waits.discovered.completeExceptionally(e)
                        waits.written?.completeExceptionally(e)
                    }
                }
                override fun onServicesDiscovered(g: BluetoothGatt, status: Int) {
                    if (status == BluetoothGatt.GATT_SUCCESS) waits.discovered.complete(Unit)
                    else waits.discovered.completeExceptionally(IOException("the camera's services were not read ($status)"))
                }
                override fun onCharacteristicWrite(g: BluetoothGatt, c: BluetoothGattCharacteristic, status: Int) {
                    if (status == BluetoothGatt.GATT_SUCCESS) waits.written?.complete(Unit)
                    else waits.written?.completeExceptionally(IOException("the camera refused the phone's name ($status)"))
                }
            }
            val g = device.connectGatt(context, false, callback, BluetoothDevice.TRANSPORT_LE)
                ?: throw IOException("the camera's Bluetooth could not be opened")
            gatt = g
            withTimeout(20_000) { waits.connected.await() }
            if (device.bondState != BluetoothDevice.BOND_BONDED) {
                if (!device.createBond()) throw IOException("Android would not pair with the camera")
                // The user compares the code on both screens and confirms.
                withTimeout(120_000) { bonded.await() }
            }
            g.discoverServices()
            withTimeout(20_000) { waits.discovered.await() }
            val name = g.getService(CONTROL)?.getCharacteristic(PAIRED_NAME)
            if (name != null) {
                val wait = CompletableDeferred<Unit>().also { waits.written = it }
                val model = android.os.Build.MODEL.take(20).toByteArray(Charsets.UTF_8)
                if (g.writeCharacteristic(name, model, BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT) == BluetoothGatt.GATT_SUCCESS) {
                    runCatching { withTimeout(10_000) { wait.await() } }
                }
            }
        } finally {
            runCatching { context.unregisterReceiver(receiver) }
            close()
        }
    }

    /** The Bluetooth link let go. Nothing is written to the camera. */
    fun close() {
        gatt?.let { runCatching { it.disconnect() }; runCatching { it.close() } }
        gatt = null
    }
}
