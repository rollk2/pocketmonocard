// Pocket Monocard: the one screen, a picture and the tools under it.
// GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SecondaryTabRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import io.github.rollk2.pocketmonocard.engine.Controls

class MainActivity : ComponentActivity() {
    private val model: EditorModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                Editor(model)
            }
        }
    }
}

/** The MIME types a DNG comes under, as providers name it. */
private val RAW_TYPES = arrayOf("image/x-adobe-dng", "image/dng", "image/x-dng", "application/octet-stream")

@Composable
fun Editor(model: EditorModel) {
    val state by model.state.collectAsState()
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let(model::open)
    }
    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TextButton(onClick = { pick.launch(RAW_TYPES) }) { Text("Open") }
            Text(
                state.name ?: "Pocket Monocard",
                Modifier.weight(1f),
                style = MaterialTheme.typography.titleSmall,
                color = Color.LightGray,
                maxLines = 1,
            )
            val info = state.info
            TextButton(onClick = model::undo, enabled = info?.canUndo == true) { Text("Undo") }
            TextButton(onClick = model::redo, enabled = info?.canRedo == true) { Text("Redo") }
            TextButton(onClick = model::export, enabled = info != null && state.busy == null) { Text("Export") }
        }
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            state.picture?.let { ZoomablePicture(it) }
                ?: Button(onClick = { pick.launch(RAW_TYPES) }) { Text("Open a DNG") }
            state.busy?.let {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    CircularProgressIndicator()
                    Text(it, color = Color.LightGray)
                }
            }
        }
        state.message?.let {
            Text(
                it,
                Modifier.fillMaxWidth().padding(8.dp),
                color = Color.LightGray,
                style = MaterialTheme.typography.bodySmall,
            )
        }
        state.controls?.let { Tools(it, state, model) }
    }
}

@Composable
private fun ZoomablePicture(bitmap: android.graphics.Bitmap) {
    var scale by remember(bitmap.width, bitmap.height) { mutableFloatStateOf(1f) }
    var offset by remember(bitmap.width, bitmap.height) { mutableStateOf(Offset.Zero) }
    val zoom = rememberTransformableState { by, pan, _ ->
        scale = (scale * by).coerceIn(1f, 8f)
        offset = if (scale == 1f) Offset.Zero else offset + pan
    }
    Image(
        bitmap.asImageBitmap(),
        contentDescription = null,
        contentScale = ContentScale.Fit,
        modifier = Modifier
            .fillMaxSize()
            .transformable(zoom)
            .graphicsLayer(
                scaleX = scale,
                scaleY = scale,
                translationX = offset.x,
                translationY = offset.y,
            ),
    )
}

@Composable
private fun Tools(controls: Controls, state: EditorState, model: EditorModel) {
    var tab by remember { mutableIntStateOf(0) }
    Column(Modifier.fillMaxWidth().padding(bottom = 8.dp)) {
        SecondaryTabRow(selectedTabIndex = tab) {
            listOf("Exposure", "Contrast", "Look").forEachIndexed { i, label ->
                Tab(selected = tab == i, onClick = { tab = i }, text = { Text(label) })
            }
        }
        when (tab) {
            0 -> Labeled("%+.2f EV".format(controls.exposure)) {
                Slider(
                    value = controls.exposure,
                    onValueChange = { model.preview(controls.copy(exposure = it)) },
                    onValueChangeFinished = { model.set() },
                    valueRange = -5f..5f,
                )
            }
            1 -> Labeled("%+.0f".format(controls.contrast)) {
                Slider(
                    value = controls.contrast,
                    onValueChange = { model.preview(controls.copy(contrast = it)) },
                    onValueChangeFinished = { model.set() },
                    valueRange = -100f..100f,
                )
            }
            else -> Column {
                LazyRow(
                    Modifier.padding(horizontal = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    item {
                        FilterChip(
                            selected = controls.look == null,
                            onClick = { model.set(controls.copy(look = null)) },
                            label = { Text("None") },
                        )
                    }
                    items(state.looks) { look ->
                        FilterChip(
                            selected = controls.look == look.name,
                            onClick = { model.set(controls.copy(look = look.name)) },
                            label = { Text(look.name) },
                        )
                    }
                }
                if (controls.look != null) {
                    Labeled("%.0f %%".format(controls.lookStrength * 100)) {
                        Slider(
                            value = controls.lookStrength,
                            onValueChange = { model.preview(controls.copy(lookStrength = it)) },
                    onValueChangeFinished = { model.set() },
                        )
                    }
                }
            }
        }
        state.seconds?.let {
            Text(
                "preview in %.2f s".format(it),
                Modifier.padding(horizontal = 16.dp),
                color = Color.Gray,
                style = MaterialTheme.typography.labelSmall,
            )
        }
    }
}

@Composable
private fun Labeled(value: String, slider: @Composable () -> Unit) {
    Row(Modifier.padding(horizontal = 16.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) { slider() }
        Text(value, Modifier.padding(start = 12.dp), color = Color.LightGray)
    }
}
