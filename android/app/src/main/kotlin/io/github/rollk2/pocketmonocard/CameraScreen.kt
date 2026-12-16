// Monocard Pocket: the camera screen (§5023). The GR IV's photos over its
// Wi-Fi, those never imported first, chosen and imported into the
// Imports destination. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import android.graphics.Bitmap
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext

/** The camera's network name and password, kept in the app alone (out of
 *  its backups) so they are typed once. */
private fun cameraPrefs(context: Context) = context.getSharedPreferences("camera", Context.MODE_PRIVATE)

private val thumbs = LruCache<String, Bitmap>(200)
private val reading = Semaphore(2)

private fun CameraPhoto.id() = "$store/$dir/$file"

private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"

@Composable
fun CameraScreen(onBack: () -> Unit) {
    val context = LocalContext.current
    val app = context.applicationContext
    val link by CameraLink.state.collectAsState()
    val progress by Importer.progress.collectAsState()
    var ssid by remember { mutableStateOf(cameraPrefs(context).getString("ssid", "GR_") ?: "GR_") }
    var password by remember { mutableStateOf(cameraPrefs(context).getString("password", "") ?: "") }
    var info by remember { mutableStateOf<CameraInfo?>(null) }
    val photos = remember { mutableStateListOf<CameraPhoto>() }
    var listing by remember { mutableStateOf<String?>(null) }
    var imported by remember { mutableStateOf<Set<PhotoKey>>(emptySet()) }
    var showAll by remember { mutableStateOf(false) }
    var withJpeg by remember { mutableStateOf(false) }
    val chosen = remember { mutableStateListOf<String>() }
    // The batch's notification wants leave to show; the batch runs
    // whatever the answer.
    val notifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    // Android 17 lets an app reach a device of the local network only
    // with the user's leave (§5023); without it the camera never answers.
    val join = { CameraLink.connect(app, ssid, password) }
    val localNetwork = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) join() else CameraLink.refused("Monocard Pocket needs leave to reach devices of the local network")
    }
    val joinWithLeave = {
        cameraPrefs(context).edit().putString("ssid", ssid).putString("password", password).apply()
        if (ContextCompat.checkSelfPermission(app, LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED) {
            join()
        } else {
            localNetwork.launch(LOCAL_NETWORK)
        }
    }
    // The camera's Wi-Fi turned on over Bluetooth, its name and password
    // read from it, then joined (§5025).
    var waking by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    // Several GR cameras may be paired (a GR III beside the GR IV): the
    // one chosen is kept.
    var cameraName by remember { mutableStateOf(cameraPrefs(context).getString("camera", null)) }
    var pairedNames by remember { mutableStateOf<List<String>>(emptyList()) }
    val wake = {
        val cameras = CameraBle.paired(app)
        pairedNames = cameras.mapNotNull { it.name }
        val device = cameras.firstOrNull { it.name == cameraName } ?: cameras.singleOrNull()
        if (cameras.isEmpty()) {
            waking = "No GR camera is paired with the phone, or Bluetooth is off. Pair it once (GR WORLD does), then try again."
        } else if (device == null) {
            waking = "Several GR cameras are paired with the phone: choose one."
        } else {
            cameraName = device.name
            cameraPrefs(context).edit().putString("camera", device.name).apply()
            waking = "Turning on the Wi-Fi of ${device.name}…"
            scope.launch {
                waking = runCatching {
                    CameraBle.wake(app, device)
                }.fold(
                    { wlan ->
                        ssid = wlan.ssid
                        password = wlan.password
                        joinWithLeave()
                        null
                    },
                    { "The camera's Wi-Fi was not turned on: ${it.message}. Is the camera on, and GR WORLD stopped?" },
                )
            }
        }
    }
    val bluetooth = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) wake() else waking = "Monocard Pocket needs leave to reach the paired camera (nearby devices)"
    }

    // The network let go when the screen is, unless a batch still runs:
    // the service then keeps it until the batch ends.
    DisposableEffect(Unit) {
        CameraLink.inUse = true
        onDispose {
            CameraLink.inUse = false
            if (!Importer.progress.value.running) CameraLink.disconnect(app)
        }
    }
    LaunchedEffect(progress.running) {
        if (!progress.running && progress.finished > 0) {
            info?.let { i -> imported = withContext(Dispatchers.IO) { Ledger.of(app).imported(i.camera) } }
            chosen.clear()
        }
    }
    // Once on the camera's network: what it is, then its photos, store
    // by store, each with its /info.
    var reads by remember { mutableStateOf(0) }
    LaunchedEffect(link, reads) {
        if (link !is CameraLink.State.On) return@LaunchedEffect
        listing = "Reading the camera"
        val read = withContext(Dispatchers.IO) {
            runCatching {
                // Just joined, the camera's server may not answer yet:
                // asked again for a while before giving up.
                var tries = 0
                val i = generateSequence { runCatching { CameraLink.info() } }
                    .onEach { if (it.isFailure && ++tries < 8) Thread.sleep(2000) }
                    .first { it.isSuccess || tries >= 8 }
                    .getOrThrow()
                info = i
                imported = Ledger.of(app).imported(i.camera)
                withContext(Dispatchers.Main) { photos.clear() }
                for (store in i.stores) {
                    val files = CameraLink.list(store.name)
                    for ((n, f) in files.withIndex()) {
                        listing = "Reading ${store.name}: ${n + 1} of ${files.size}"
                        val p = CameraLink.photo(store.name, f.first, f.second)
                        withContext(Dispatchers.Main) { photos += p }
                    }
                }
            }
        }
        listing = read.exceptionOrNull()?.let {
            "Cannot read the camera: ${it.message}. If GR WORLD is open, force it to stop"
        }
    }

    // A camera JPEG of a raw (same store, folder and name) goes with its
    // raw when asked, and is not listed on its own.
    val raws = photos.filter { it.isRaw }.map { "${it.store}/${it.dir}/${it.base}" }.toSet()
    fun isTwin(p: CameraPhoto) = !p.isRaw && "${p.store}/${p.dir}/${p.base}" in raws
    fun twins(p: CameraPhoto) = photos.filter { isTwin(it) && it.store == p.store && it.dir == p.dir && it.base == p.base }
    val camera = info?.camera
    fun isImported(p: CameraPhoto) = camera != null && PhotoKey.of(camera, p) in imported
    val shown = photos.filter { !isTwin(it) && (showAll || !isImported(it)) }

    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = onBack) { Text("Back") }
            Text(
                info?.let { "${it.model} ${it.firmware}" + if (it.battery >= 0) " · ${it.battery} %" else "" } ?: "Camera",
                Modifier.weight(1f),
                style = MaterialTheme.typography.titleSmall,
                color = Color.LightGray,
            )
            if (link is CameraLink.State.On) {
                TextButton(onClick = { CameraLink.disconnect(app); info = null; photos.clear() }, enabled = !progress.running) { Text("Disconnect") }
            }
        }
        if (link !is CameraLink.State.On) {
            Column(Modifier.padding(16.dp)) {
                Text(
                    "The camera, on or off, paired with the phone (GR WORLD pairs it once): it is started, " +
                        "its Wi-Fi turned on and joined. Nothing to type. No location is needed.",
                    color = Color.Gray,
                    style = MaterialTheme.typography.bodySmall,
                )
                Button(
                    onClick = {
                        if (ContextCompat.checkSelfPermission(app, Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED) {
                            wake()
                        } else {
                            bluetooth.launch(Manifest.permission.BLUETOOTH_CONNECT)
                        }
                    },
                    enabled = waking?.endsWith("…") != true && link !is CameraLink.State.Asking,
                    modifier = Modifier.padding(top = 12.dp).fillMaxWidth(),
                ) { Text(if (link is CameraLink.State.Asking) "Joining the camera's Wi-Fi…" else "Connect to the camera") }
                waking?.let { Text(it, color = Color.LightGray, style = MaterialTheme.typography.bodySmall) }
                if (pairedNames.size > 1) {
                    Row {
                        pairedNames.forEach { name ->
                            FilterChip(
                                selected = name == cameraName,
                                onClick = {
                                    cameraName = name
                                    cameraPrefs(context).edit().putString("camera", name).apply()
                                },
                                label = { Text(name) },
                                modifier = Modifier.padding(end = 6.dp),
                            )
                        }
                    }
                }
                (link as? CameraLink.State.Failed)?.let { Text(it.why, color = Color(0xFFE57373)) }
                PairCamera(onPaired = { pairedNames = CameraBle.paired(app).mapNotNull { it.name } })
                // By hand, for a camera not paired: out of the way (§5032).
                var byHand by remember { mutableStateOf(false) }
                TextButton(onClick = { byHand = !byHand }, modifier = Modifier.padding(top = 12.dp)) {
                    Text(if (byHand) "Hide the network typed by hand" else "Type the network by hand")
                }
                if (byHand) {
                    OutlinedTextField(ssid, { ssid = it.trim() }, label = { Text("Network name") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(
                        password,
                        { password = it },
                        label = { Text("Password") },
                        singleLine = true,
                        visualTransformation = PasswordVisualTransformation(),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                        modifier = Modifier.fillMaxWidth(),
                    )
                    TextButton(
                        onClick = { joinWithLeave() },
                        enabled = ssid.isNotEmpty() && link !is CameraLink.State.Asking,
                    ) { Text("Connect with this network") }
                }
                if (remember { CameraLink.grWorldInstalled(app) }) {
                    Text(
                        "GR WORLD takes the camera's Wi-Fi back while it runs: force it to stop first.",
                        Modifier.padding(top = 8.dp),
                        color = Color.Gray,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            return@Column
        }
        if (progress.running || progress.finished > 0 && progress.total > 0) {
            ImportProgressView(progress)
        }
        Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("Show imported", color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            Switch(showAll, { showAll = it }, Modifier.padding(horizontal = 8.dp))
            Text("JPEG of a raw too", color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            Checkbox(withJpeg, { withJpeg = it })
        }
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = { chosen.clear(); chosen += shown.map { it.id() } }) { Text("Select all") }
            TextButton(onClick = { chosen.clear() }) { Text("None") }
            if (listing?.startsWith("Cannot") == true) {
                TextButton(onClick = { reads++ }) { Text("Read again") }
            }
            Text(
                listing ?: "${shown.size} shown · ${chosen.size} chosen",
                Modifier.weight(1f),
                color = Color.Gray,
                style = MaterialTheme.typography.bodySmall,
            )
            Button(
                onClick = {
                    if (ContextCompat.checkSelfPermission(app, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                        notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
                    }
                    val picked = photos.filter { it.id() in chosen }
                    val batch = picked + if (withJpeg) picked.flatMap { twins(it) } else emptyList()
                    camera?.let { Importer.start(app, it, batch) }
                },
                enabled = chosen.isNotEmpty() && !progress.running && camera != null,
            ) { Text("Import") }
        }
        LazyVerticalGrid(GridCells.Adaptive(112.dp), Modifier.fillMaxSize()) {
            items(shown, key = { it.id() }) { p ->
                CameraTile(p, chosen = p.id() in chosen, imported = isImported(p)) {
                    if (p.id() in chosen) chosen -= p.id() else chosen += p.id()
                }
            }
        }
    }
}

@Composable
private fun ImportProgressView(p: ImportProgress) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp)) {
        val text = when {
            p.running -> "Copying ${minOf(p.done + 1, p.total)} of ${p.total}" +
                (p.current?.let { " · $it · %.0f MB".format(p.bytes / 1e6) } ?: "")
            p.stopped -> "Stopped: ${p.written} of ${p.total} imported"
            else -> "Imported ${p.written} of ${p.total} in %.0f s".format(p.seconds)
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(text, Modifier.weight(1f), color = Color.White, style = MaterialTheme.typography.bodyMedium)
            if (p.running) TextButton(onClick = Importer::stop, enabled = !Importer.stopAsked) { Text("Stop") }
        }
        if (p.running) LinearProgressIndicator(progress = { if (p.total == 0) 0f else p.done.toFloat() / p.total }, Modifier.fillMaxWidth())
        p.failed.takeLast(3).forEach { Text(it, color = Color(0xFFE57373), style = MaterialTheme.typography.bodySmall) }
    }
}

@Composable
private fun CameraTile(p: CameraPhoto, chosen: Boolean, imported: Boolean, onTap: () -> Unit) {
    val bitmap by produceState(thumbs.get(p.id()), p.id()) {
        if (value == null) {
            value = reading.withPermit {
                withContext(Dispatchers.IO) { runCatching { CameraLink.thumb(p) }.getOrNull() }
            }?.also { thumbs.put(p.id(), it) }
        }
    }
    Box(
        Modifier
            .padding(2.dp)
            .aspectRatio(1f)
            .background(Color(0xFF151515))
            .then(if (chosen) Modifier.border(3.dp, MaterialTheme.colorScheme.primary) else Modifier)
            .clickable(onClick = onTap),
    ) {
        bitmap?.let { Image(it.asImageBitmap(), p.file, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
        Column(Modifier.align(Alignment.BottomStart).background(Color(0x99000000)).padding(horizontal = 4.dp)) {
            Text(
                p.file + if (p.store == "in") " · memory" else "",
                color = Color.White,
                style = MaterialTheme.typography.labelSmall,
            )
            if (imported) Text("imported", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.labelSmall)
        }
        if (chosen) {
            Box(
                Modifier.align(Alignment.TopEnd).padding(6.dp).background(MaterialTheme.colorScheme.primary).padding(4.dp),
            ) { Text("✓", color = Color.Black, style = MaterialTheme.typography.labelSmall) }
        }
    }
}

/** A camera paired from the app, as GR WORLD pairs it (§5033): the
 *  camera in its pairing mode is found nearby, chosen, and paired with
 *  Android's own code, confirmed on the phone and on the camera. */
@Composable
private fun PairCamera(onPaired: () -> Unit) {
    val context = LocalContext.current
    val app = context.applicationContext
    val scope = rememberCoroutineScope()
    var open by remember { mutableStateOf(false) }
    var said by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    val found = remember { mutableStateListOf<android.bluetooth.BluetoothDevice>() }
    var scanning by remember { mutableStateOf<android.bluetooth.le.ScanCallback?>(null) }
    DisposableEffect(Unit) { onDispose { CameraBle.stopScan(app, scanning) } }
    val start = {
        found.clear()
        said = "Looking for cameras nearby…"
        scanning = runCatching {
            CameraBle.scan(app) { d -> if (found.none { it.address == d.address }) found += d }
        }.getOrElse { said = "Cannot look for cameras: ${it.message}"; null }
    }
    val leave = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { granted ->
        if (granted.values.all { it }) start() else said = "Monocard Pocket needs leave to find nearby devices"
    }
    TextButton(onClick = { open = !open; if (!open) { CameraBle.stopScan(app, scanning); scanning = null } }, modifier = Modifier.padding(top = 8.dp)) {
        Text(if (open) "Hide pairing" else "Pair a camera")
    }
    if (!open) return
    Text(
        "On the camera, open its pairing with a smartphone (its Bluetooth menu), then look for it here. " +
            "The same code shows on both screens: Execute Pairing on the camera, and pair on the phone. " +
            "No location is needed.",
        color = Color.Gray,
        style = MaterialTheme.typography.bodySmall,
    )
    TextButton(
        onClick = {
            val wanted = arrayOf(Manifest.permission.BLUETOOTH_SCAN, Manifest.permission.BLUETOOTH_CONNECT)
            if (wanted.all { ContextCompat.checkSelfPermission(app, it) == PackageManager.PERMISSION_GRANTED }) start() else leave.launch(wanted)
        },
        enabled = !busy,
    ) { Text("Look for cameras") }
    found.forEach { d ->
        TextButton(
            onClick = {
                CameraBle.stopScan(app, scanning)
                scanning = null
                busy = true
                said = "Pairing ${d.name}: confirm the code on the phone and on the camera…"
                scope.launch {
                    said = runCatching { CameraBle.pair(app, d) }.fold(
                        { onPaired(); "${d.name} is paired: connect to it above." },
                        { "${d.name} was not paired: ${it.message}" },
                    )
                    busy = false
                }
            },
            enabled = !busy,
        ) { Text("Pair ${d.name}") }
    }
    said?.let { Text(it, color = Color.LightGray, style = MaterialTheme.typography.bodySmall) }
}

