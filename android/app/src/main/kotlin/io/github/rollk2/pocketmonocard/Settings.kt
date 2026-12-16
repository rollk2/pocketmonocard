// Monocard Pocket: the settings, where imported raws and exported JPEGs
// go (§5021). GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp

/** Two destinations, Imports and Exports, each a volume, a root and a
 *  folder; saved as they change. */
@Composable
fun Settings(onBack: () -> Unit, pairNow: Boolean = false) {
    val context = LocalContext.current
    val volumes = remember { Destinations.volumes(context) }
    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = onBack) { Text("Back") }
            Text("Settings", Modifier.weight(1f), style = MaterialTheme.typography.titleSmall, color = Color.LightGray)
        }
        Column(Modifier.verticalScroll(rememberScrollState()).padding(16.dp)) {
            CameraSettings(pairNow)
            DestinationEditor(
                "Imports",
                "Where raws imported from the camera go.",
                Destinations.imports(context),
                Destinations.DEFAULT_IMPORTS,
                volumes,
            ) { Destinations.setImports(context, it) }
            DestinationEditor(
                "Exports",
                "Where exported JPEGs go.",
                Destinations.exports(context),
                Destinations.DEFAULT_EXPORTS,
                volumes,
            ) { Destinations.setExports(context, it) }
            LedgerFile()
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DestinationEditor(
    title: String,
    what: String,
    initial: Destination,
    default: Destination,
    volumes: List<Volume>,
    save: (Destination) -> Unit,
) {
    val context = LocalContext.current
    var d by remember { mutableStateOf(initial) }
    var folder by remember { mutableStateOf(initial.folder) }
    val set = { next: Destination -> d = next; save(next) }
    Text(title, Modifier.padding(top = 12.dp), style = MaterialTheme.typography.titleMedium, color = Color.White)
    Text(what, color = Color.Gray, style = MaterialTheme.typography.bodySmall)
    Text("Storage", Modifier.padding(top = 8.dp), color = Color.LightGray, style = MaterialTheme.typography.labelMedium)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        volumes.forEach { v ->
            FilterChip(selected = d.volume == v.name, onClick = { set(d.copy(volume = v.name)) }, label = { Text(v.label) })
        }
        if (volumes.none { it.name == d.volume }) {
            // Set to a card that is not in the phone now: kept, and said.
            FilterChip(selected = true, onClick = {}, label = { Text("Card not in the phone (${d.volume})") })
        }
    }
    Text("Folder", Modifier.padding(top = 8.dp), color = Color.LightGray, style = MaterialTheme.typography.labelMedium)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Destinations.ROOTS.forEach { root ->
            FilterChip(selected = d.root == root, onClick = { set(d.copy(root = root)) }, label = { Text("$root/") })
        }
    }
    OutlinedTextField(
        value = folder,
        onValueChange = {
            folder = it
            set(d.copy(folder = Destinations.clean(it)))
        },
        label = { Text("Under ${d.root}/") },
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
    )
    Text(Destinations.describe(context, d), Modifier.padding(top = 4.dp), color = Color.Gray, style = MaterialTheme.typography.bodySmall)
    if (d != default) {
        TextButton(onClick = { folder = default.folder; set(default) }) { Text("Back to ${Destinations.describe(context, default)}") }
    }
}

/** The import ledger kept as a file the user chooses (§5023), and read
 *  back after a reinstall Auto Backup did not cover. */
@Composable
private fun LedgerFile() {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var count by remember { mutableStateOf<Int?>(null) }
    var said by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(said) { count = withContext(Dispatchers.IO) { Ledger.of(context).count() } }
    val save = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { uri ->
        if (uri != null) scope.launch {
            said = withContext(Dispatchers.IO) {
                runCatching {
                    context.contentResolver.openOutputStream(uri)!!.use { Ledger.of(context).export(it) }
                    "Saved ${Ledger.of(context).count()} imported photos"
                }.getOrElse { "Cannot save: ${it.message}" }
            }
        }
    }
    val load = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) scope.launch {
            said = withContext(Dispatchers.IO) {
                runCatching {
                    val added = context.contentResolver.openInputStream(uri)!!.use { Ledger.of(context).import(it) }
                    "Added $added imported photos"
                }.getOrElse { "Cannot read it: ${it.message}" }
            }
        }
    }
    Text("Imported photos", Modifier.padding(top = 20.dp), style = MaterialTheme.typography.titleMedium, color = Color.White)
    Text(
        "The camera photos imported so far (${count ?: "…"}), which the camera screen leaves out. " +
            "Kept when a photo leaves the phone, carried by Android's backup, and kept here as a file.",
        color = Color.Gray,
        style = MaterialTheme.typography.bodySmall,
    )
    Row {
        TextButton(onClick = { save.launch("monocard-pocket-imports.json") }) { Text("Save to a file") }
        TextButton(onClick = { load.launch(arrayOf("application/json", "application/octet-stream", "text/plain")) }) { Text("Read a file") }
    }
    said?.let { Text(it, color = Color.LightGray, style = MaterialTheme.typography.bodySmall) }
}

/** The camera the app connects to (§5034): the GR cameras paired with the
 *  phone, the one chosen kept; a camera paired from here; and, for one
 *  that is not, its network typed by hand. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CameraSettings(pairNow: Boolean) {
    val context = LocalContext.current
    val app = context.applicationContext
    val prefs = cameraPrefs(context)
    fun pairedNames() = runCatching { CameraBle.paired(app).mapNotNull { it.name } }.getOrDefault(emptyList())
    var paired by remember { mutableStateOf(pairedNames()) }
    var chosen by remember { mutableStateOf(prefs.getString("camera", null)) }
    Text("Camera", style = MaterialTheme.typography.titleMedium, color = Color.White)
    Text(
        if (paired.isEmpty()) "No GR camera is paired with this phone yet."
        else "Camera, in the gallery, wakes and connects to this one:",
        color = Color.Gray,
        style = MaterialTheme.typography.bodySmall,
    )
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        paired.forEach { name ->
            FilterChip(
                selected = name == chosen || (chosen == null && paired.size == 1),
                onClick = { chosen = name; prefs.edit().putString("camera", name).apply() },
                label = { Text(name) },
            )
        }
    }
    PairCamera(onPaired = { paired = pairedNames() }, startOpen = pairNow)
    var byHand by remember { mutableStateOf(prefs.getBoolean("by_hand", false)) }
    var ssid by remember { mutableStateOf(prefs.getString("ssid", "") ?: "") }
    var password by remember { mutableStateOf(prefs.getString("password", "") ?: "") }
    TextButton(onClick = { byHand = !byHand; prefs.edit().putBoolean("by_hand", byHand).apply() }) {
        Text(if (byHand) "Stop using a network typed by hand" else "A camera not paired: type its network")
    }
    if (byHand) {
        OutlinedTextField(
            ssid,
            { ssid = it.trim(); prefs.edit().putString("ssid", ssid).apply() },
            label = { Text("Network name") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            password,
            { password = it; prefs.edit().putString("password", password).apply() },
            label = { Text("Password") },
            singleLine = true,
            visualTransformation = androidx.compose.ui.text.input.PasswordVisualTransformation(),
            modifier = Modifier.fillMaxWidth(),
        )
    }
    Spacer(Modifier.height(8.dp))
}

