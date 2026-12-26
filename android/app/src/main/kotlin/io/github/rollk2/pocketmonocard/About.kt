// Monocard Pocket: what the app is, its license, and the notices it
// carries (§5020).
//
// Copyright (C) 2026 rollk2. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val SOURCE = "https://github.com/rollk2/pocketmonocard"

/** The app's version, its license and where its source is; the GPL's
 *  text and the third-party notices the build put in its assets, each
 *  shown on a press. */
@Composable
fun About(onBack: () -> Unit) {
    val context = LocalContext.current
    val version = remember {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
            .getOrNull() ?: "?"
    }
    var shown by remember { mutableStateOf<String?>(null) }
    val asset = shown
    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = { if (asset != null) shown = null else onBack() }) { Text("Back") }
            Text(
                asset ?: "About",
                Modifier.weight(1f),
                style = MaterialTheme.typography.titleSmall,
                color = Color.LightGray,
            )
        }
        if (asset != null) {
            AssetText(asset)
            return@Column
        }
        Column(Modifier.padding(16.dp)) {
            Text("Monocard Pocket $version", style = MaterialTheme.typography.titleLarge, color = Color.White)
            Text(
                "A touch editor for monochrome raws, on Monocard's engine. " +
                    "Edits are kept in the app; the raws are never written.",
                Modifier.padding(top = 8.dp),
                color = Color.LightGray,
            )
            Text(
                "Free software under the GNU General Public License, version 3 or later; " +
                    "the app as a whole is under version 3, as it carries code that states no " +
                    "\"or later\" (the toner baths, from NegPy; the film's curves, from spektrafilm). Built on Monocard by Stéphane Busso, itself built on " +
                    "Greycard by Jess Olmstead; not published or endorsed by either.",
                Modifier.padding(top = 12.dp),
                color = Color.LightGray,
                style = MaterialTheme.typography.bodySmall,
            )
            TextButton(onClick = {
                context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(SOURCE)))
            }) { Text("Source: $SOURCE") }
            TextButton(onClick = { shown = "LICENSE" }) { Text("The license (GPL-3.0)") }
            TextButton(onClick = { shown = "THIRD-PARTY-NOTICES.txt" }) { Text("Third-party notices") }
        }
    }
}

/** A text file of the app's assets, a line a row: the notices run to
 *  tens of thousands of lines. */
@Composable
private fun AssetText(name: String) {
    val context = LocalContext.current
    val lines by produceState<List<String>?>(null, name) {
        value = withContext(Dispatchers.IO) {
            runCatching { context.assets.open(name).bufferedReader().readLines() }
                .getOrElse { listOf("$name is not in this build: scripts/android-notices.sh writes it.") }
        }
    }
    val all = lines
    if (all == null) {
        Text("Reading…", Modifier.padding(16.dp), color = Color.Gray)
        return
    }
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 12.dp)) {
        items(all) { line ->
            Text(line, color = Color.LightGray, fontFamily = FontFamily.Monospace, fontSize = 10.sp, lineHeight = 13.sp)
        }
    }
}
