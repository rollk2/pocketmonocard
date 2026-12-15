// Pocket Monocard: the settings, where imported raws and exported JPEGs
// go (§772). GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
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
fun Settings(onBack: () -> Unit) {
    val context = LocalContext.current
    val volumes = remember { Destinations.volumes(context) }
    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = onBack) { Text("Back") }
            Text("Settings", Modifier.weight(1f), style = MaterialTheme.typography.titleSmall, color = Color.LightGray)
        }
        Column(Modifier.verticalScroll(rememberScrollState()).padding(16.dp)) {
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
