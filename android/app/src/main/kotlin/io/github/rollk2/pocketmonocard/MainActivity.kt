// Monocard Pocket: the one screen, a picture and the tools under it.
// GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Bundle
import android.content.Intent
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.IntentSenderRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SecondaryScrollableTabRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.foundation.layout.width
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import io.github.rollk2.pocketmonocard.engine.PatchInfo
import io.github.rollk2.pocketmonocard.engine.RowInfo
import io.github.rollk2.pocketmonocard.engine.Value
import io.github.rollk2.pocketmonocard.engine.ViewPoint
import io.github.rollk2.pocketmonocard.engine.curveLine
import io.github.rollk2.pocketmonocard.engine.curveMove
import io.github.rollk2.pocketmonocard.engine.curvePress
import io.github.rollk2.pocketmonocard.engine.curveRemove

class MainActivity : ComponentActivity() {
    private val model: EditorModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        debugOpen(intent)
        setContent {
            MaterialTheme(
                colorScheme = darkColorScheme(
                    primary = Amber,
                    onPrimary = Color.Black,
                    secondaryContainer = Amber,
                    onSecondaryContainer = Color.Black,
                    background = Color.Black,
                    surface = Color(0xFF121212),
                ),
            ) {
                Editor(model)
            }
        }
    }

    override fun onNewIntent(intent: android.content.Intent) {
        super.onNewIntent(intent)
        debugOpen(intent)
    }

    /** The debug build only: timings on, and a raw opened from an `open`
     *  extra, for measuring on the phone by adb (§5036). */
    private fun debugOpen(intent: android.content.Intent?) {
        if (applicationInfo.flags and android.content.pm.ApplicationInfo.FLAG_DEBUGGABLE == 0) return
        Timing.on = true
        intent?.getStringExtra("open")?.let { model.openPicked(android.net.Uri.parse(it)) }
    }
}

/** The MIME types a DNG comes under, as providers name it. */
private val RAW_TYPES = arrayOf("image/x-adobe-dng", "image/dng", "image/x-dng", "application/octet-stream")

@Composable
fun Editor(model: EditorModel) {
    val state by model.state.collectAsState()
    // The gallery's place, kept while a raw is open: Back comes to where
    // it was (§5036).
    val galleryScroll = androidx.compose.foundation.lazy.grid.rememberLazyGridState()
    val app = LocalContext.current.applicationContext as android.app.Application
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let(model::openPicked)
    }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) model.loadGallery()
    }
    val trash = rememberLauncherForActivityResult(ActivityResultContracts.StartIntentSenderForResult()) { result ->
        model.trashed(result.resultCode == Activity.RESULT_OK)
    }
    LaunchedEffect(Unit) {
        val read = Manifest.permission.READ_MEDIA_IMAGES
        if (ContextCompat.checkSelfPermission(app, read) == PackageManager.PERMISSION_GRANTED) {
            model.loadGallery()
        } else {
            permission.launch(read)
        }
    }
    // JPEGs made for a share: Android's share sheet (§5041).
    LaunchedEffect(state.share) {
        val uris = state.share ?: return@LaunchedEffect
        val send = if (uris.size == 1) {
            Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uris[0])
        } else {
            Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, ArrayList(uris))
        }
        send.type = "image/jpeg"
        send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        app.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        model.shared()
    }
    LaunchedEffect(state.trash) {
        state.trash?.let { trash.launch(IntentSenderRequest.Builder(it).build()) }
    }
    var about by remember { mutableStateOf(false) }
    var settings by remember { mutableStateOf(false) }
    var camera by remember { mutableStateOf(false) }
    // A batch imported: the gallery reads itself again (§5023).
    val imports by Importer.progress.collectAsState()
    LaunchedEffect(imports.finished) { if (imports.finished > 0) model.loadGallery() }
    BackHandler(enabled = about || settings || camera) { about = false; settings = false; camera = false }
    BackHandler(enabled = !about && !settings && !camera && !state.inGallery) { model.toGallery() }
    var pairNow by remember { mutableStateOf(false) }
    // The first open with no GR camera paired: pairing offered once (§5034).
    // Without the nearby devices leave the phone's pairings cannot be read:
    // asked then all the same, the user saying whether it is paired.
    var offerPairing by remember {
        mutableStateOf(
            !cameraPrefs(app).getBoolean("offered", false) &&
                runCatching { CameraBle.paired(app).isEmpty() }.getOrDefault(true) &&
                !cameraPrefs(app).getBoolean("by_hand", false),
        )
    }
    if (offerPairing) {
        val done = { offerPairing = false; cameraPrefs(app).edit().putBoolean("offered", true).apply() }
        AlertDialog(
            onDismissRequest = done,
            title = { Text("Pair your GR camera") },
            text = { Text("Monocard Pocket imports from a RICOH GR over its Wi-Fi. Pair the camera once; then Camera wakes it and connects on its own. If it is paired with this phone already, there is nothing to do.") },
            confirmButton = { TextButton(onClick = { done(); pairNow = true; settings = true }) { Text("Pair now") } },
            dismissButton = {
                Row {
                    TextButton(onClick = done) { Text("Already paired") }
                    TextButton(onClick = done) { Text("Later") }
                }
            },
        )
    }
    if (camera) {
        CameraScreen(onBack = { camera = false }, onSettings = { camera = false; pairNow = true; settings = true })
        return
    }
    if (about) {
        About(onBack = { about = false })
        return
    }
    if (settings) {
        Settings(onBack = { settings = false; pairNow = false }, pairNow = pairNow)
        return
    }
    state.choosing?.takeIf { state.trash == null }?.let { entry ->
        TrashChoice(entry, onChoose = { model.trash(entry, it) }, onCancel = model::cancelTrash)
    }
    var shareAsk by remember { mutableStateOf(false) }
    var pasteAsk by remember { mutableStateOf(false) }
    state.copied?.takeIf { pasteAsk }?.let { c ->
        PasteDialog(c, state.selected.size, onPaste = { pasteAsk = false; model.paste(it) }, onCancel = { pasteAsk = false })
    }
    if (shareAsk) {
        ShareDialog(
            state.selected.size,
            remember { model.borderRatios() },
            onShare = { shareAsk = false; model.share(it) },
            onCancel = { shareAsk = false },
        )
    }
    if (state.inGallery) {
        Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
            if (state.selected.isNotEmpty()) {
                // Photos chosen (§5041): what can be done to them.
                Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    TextButton(onClick = model::clearSelection) { Text("✕") }
                    Text("${state.selected.size} selected", Modifier.weight(1f), color = Color.White)
                    if (state.copied != null) {
                        TextButton(onClick = { pasteAsk = true }, enabled = state.batch == null) { Text("Paste") }
                    }
                    TextButton(onClick = { shareAsk = true }, enabled = state.batch == null) { Text("Share") }
                    TextButton(
                        onClick = { state.entries.firstOrNull { it.uri.toString() in state.selected }?.let(model::askTrash); model.clearSelection() },
                        enabled = state.selected.size == 1 && state.batch == null,
                    ) { Text("Delete", color = Color(0xFFE57373)) }
                }
            } else Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    "Monocard Pocket",
                    Modifier.weight(1f).padding(start = 12.dp),
                    style = MaterialTheme.typography.titleSmall,
                    color = Color.LightGray,
                )
                TextButton(onClick = { camera = true }) { Text("Camera") }
                TextButton(onClick = { pick.launch(RAW_TYPES) }) { Text("Files") }
                Overflow {
                    androidx.compose.material3.DropdownMenuItem(text = { Text("Refresh") }, onClick = { it(); model.loadGallery() })
                    androidx.compose.material3.DropdownMenuItem(text = { Text("Settings") }, onClick = { it(); settings = true })
                    androidx.compose.material3.DropdownMenuItem(text = { Text("About") }, onClick = { it(); about = true })
                }
            }
            Note(state, model)
            state.batch?.let {
                Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp)
                    Text(it, Modifier.padding(start = 10.dp), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
                }
            }
            // A batch importing while the app does something else, or
            // after the camera screen was left: shown, and a tap goes back.
            if (imports.running) {
                Text(
                    "Importing ${minOf(imports.done + 1, imports.total)} of ${imports.total} from the camera · tap to see",
                    Modifier.fillMaxWidth().clickable { camera = true }.padding(horizontal = 16.dp, vertical = 6.dp),
                    color = MaterialTheme.colorScheme.primary,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            when {
                state.entries.isNotEmpty() ->
                    GalleryGrid(
                        state.entries,
                        state.edited,
                        app,
                        galleryScroll,
                        // A long press chooses; chosen ones, a tap does too.
                        onOpen = { if (state.selected.isEmpty()) model.openEntry(it) else model.select(it) },
                        onDelete = model::select,
                        selected = state.selected,
                    )
                state.galleryLoading -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator()
                }
                else -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    Text("No monochrome DNG found. Files opens one from anywhere.", color = Color.Gray)
                }
            }
        }
        return
    }
    // The editor by modules (§5039): at rest the picture alone, Tools,
    // Export and More below; a module full screen with ✗ and ✓.
    val module = state.openModule?.let { n -> state.panels.firstOrNull { it.name == n } }
    var tools by remember { mutableStateOf(false) }
    var appliedSheet by remember { mutableStateOf(false) }
    val params = remember { androidx.compose.runtime.mutableStateMapOf<String, String>() }
    val folds = remember { androidx.compose.runtime.mutableStateMapOf<String, Boolean>() }
    val live = remember { mutableStateOf<Pair<String, Float>?>(null) }
    val hint = hintSeen()
    val context = LocalContext.current
    BackHandler(enabled = module != null) { model.closeModule(false) }
    val moduleRows = module?.let { state.rows[it.name] }.orEmpty()
    val moduleParams = parameters(moduleRows, folds)
    val current = module?.let { m ->
        moduleParams.firstOrNull { it.id == params[m.name] } ?: moduleParams.firstOrNull { it.enabled } ?: moduleParams.firstOrNull()
    }
    // A value moved and landed: the live one let go.
    androidx.compose.runtime.LaunchedEffect(current?.id, current?.value) {
        if (live.value?.first == current?.id && live.value?.second == current?.value) live.value = null
    }
    Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
        if (module == null) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TextButton(onClick = model::toGallery) { Text("‹ Back") }
                Text(
                    state.name ?: "",
                    Modifier.weight(1f).padding(horizontal = 4.dp),
                    style = MaterialTheme.typography.bodySmall,
                    color = Color.Gray,
                    maxLines = 1,
                    overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                )
                val info = state.info
                TextButton(onClick = model::undo, enabled = info?.canUndo == true) { Text("Undo") }
                TextButton(onClick = model::redo, enabled = info?.canRedo == true) { Text("Redo") }
            }
        }
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            val loupe = state.loupe
            if (state.info != null) GpuView(model)
            if (state.onView && state.canvas.size == 8 && !(loupe != null && state.loupeOn)) {
                ExpandCanvas(state.canvas, state.canvasLevel)
            }
            when {
                loupe != null && state.loupeOn -> LoupePicture(loupe, onFit = model::fit)
                module != null && module.kind == "rows" -> ModuleGestures(
                    moduleParams,
                    current,
                    live,
                    model.global,
                    onPick = { params[module.name] = it },
                    onCompare = model::compare,
                    onUsed = { if (!hint.value) { hint.value = true; markHintSeen(context) } },
                )
                state.onView -> ViewGestures(
                    state.viewSize,
                    state.zoomed,
                    model,
                    handles = state.maskIndex?.takeIf { state.masksTab }?.let { i ->
                        state.masks.getOrNull(i)?.let { i to it.handles }
                    },
                    brush = state.maskIndex?.takeIf {
                        state.masksTab && state.masks.getOrNull(it)?.kind == "Brush"
                    }?.let { it to state.brushSize },
                    heal = state.healSize.takeIf { state.healTab },
                    frame = state.frameBox.takeIf { state.frameTab && it.size == 8 },
                    straightening = state.straightening,
                    patches = state.patches.takeIf { state.healTab && !state.zoomed }.orEmpty(),
                )
                state.picture != null -> Box(Modifier.fillMaxSize().background(Color.Black)) {
                    ZoomablePicture(state.picture!!, onLoupe = model::loupeAt)
                }
                state.busy == null -> Button(onClick = { pick.launch(RAW_TYPES) }) { Text("Open a DNG") }
            }
            if (module != null && module.kind == "rows") {
                Box(Modifier.align(Alignment.TopCenter)) {
                    val pill = current?.let { r ->
                        val v = live.value?.takeIf { it.first == r.id }?.second ?: r.value
                        "${r.label} ${signed(r, v)}"
                    } ?: if (state.comparing) "" else module.title
                    ModulePill(if (state.comparing) "Before" else pill, hint = !hint.value && current != null)
                }
            }
            state.busy?.let {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    CircularProgressIndicator()
                    Text(it, color = Color.LightGray)
                }
            }
        }
        Note(state, model)
        if (state.info != null) {
            if (module == null) {
                val line = listOfNotNull(
                    "100 %, the region alone".takeIf { state.loupeOn },
                    "reduced, the full develop follows".takeIf { !state.exact },
                ).joinToString(" · ")
                if (line.isNotEmpty()) {
                    Text(line, Modifier.padding(horizontal = 16.dp), color = Color.Gray, style = MaterialTheme.typography.labelSmall)
                }
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceAround,
                ) {
                    TextButton(onClick = { tools = true }) { Text("Tools", style = MaterialTheme.typography.titleMedium) }
                    TextButton(onClick = model::export, enabled = state.busy == null) {
                        Text("Export", style = MaterialTheme.typography.titleMedium)
                    }
                    Overflow {
                        androidx.compose.material3.DropdownMenuItem(
                            text = { Text("Modules applied") },
                            onClick = { it(); model.loadApplied(); appliedSheet = true },
                        )
                        androidx.compose.material3.DropdownMenuItem(
                            text = { Text("Copy edit") },
                            onClick = { it(); model.copyEdit() },
                        )
                        if (state.picture != null || state.onView) {
                            androidx.compose.material3.DropdownMenuItem(
                                text = { Text(if (state.loupeOn) "Fit to screen" else "View at 100 %") },
                                onClick = { it(); if (state.loupeOn) model.fit() else model.loupeAt(0.5f, 0.5f) },
                                enabled = state.busy == null,
                            )
                        }
                        state.current?.let { entry ->
                            androidx.compose.material3.DropdownMenuItem(
                                text = { Text("Delete photo", color = Color(0xFFE57373)) },
                                onClick = { it(); model.askTrash(entry) },
                            )
                        }
                    }
                }
            } else {
                ModuleArea {
                    when (module.kind) {
                        "crop" -> FramePanel(moduleRows, model)
                        "local" -> MasksPanel(state, model)
                        "heal" -> HealPanel(state, model)
                        "film" -> FilmPanel(state.filmLooks, state.film, model)
                        else -> ModuleRows(moduleRows, folds, current, live, model.global, onPick = { params[module.name] = it })
                    }
                }
                ModuleBar(
                    module.title,
                    onCancel = { live.value = null; model.closeModule(false) },
                    onKeep = { live.value = null; model.closeModule(true) },
                )
            }
        }
    }
    if (tools) {
        ToolsSheet(state.panels, onPick = { tools = false; model.openModule(it) }, onClose = { tools = false })
    }
    if (appliedSheet) {
        AppliedSheet(
            state.applied,
            state.hidden,
            onOpen = { appliedSheet = false; model.unhideAll(); model.openModule(it) },
            onHide = model::toggleHidden,
            onRemove = model::removeModule,
            onClose = { appliedSheet = false; model.unhideAll() },
        )
    }
}

/** Rects round the crop's left and right handles, kept from the
 *  system's Back gesture. */
private fun frameExclusion(frame: List<Float>?): Modifier {
    val b = frame ?: return Modifier
    val (l, t, r, bottom) = b
    val mid = (t + bottom) / 2f
    var m: Modifier = Modifier
    for (x in listOf(l, r)) for (y in listOf(t, mid, bottom)) {
        m = m.systemGestureExclusion { androidx.compose.ui.geometry.Rect(x - 70f, y - 64f, x + 70f, y + 64f) }
    }
    return m
}

/** The ⋮ menu: what a bar holds that is seldom wanted (§5038). Each
 *  item is handed the menu's close. */
@Composable
internal fun Overflow(items: @Composable androidx.compose.foundation.layout.ColumnScope.(close: () -> Unit) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { open = true }) { Text("⋮", style = MaterialTheme.typography.titleLarge) }
        androidx.compose.material3.DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            items { open = false }
        }
    }
}

/** The whole frame, pinch to zoom; a double tap puts the loupe on the
 *  point tapped. */
@Composable
private fun ZoomablePicture(bitmap: android.graphics.Bitmap, onLoupe: (Float, Float) -> Unit) {
    var scale by remember(bitmap.width, bitmap.height) { mutableFloatStateOf(1f) }
    var offset by remember(bitmap.width, bitmap.height) { mutableStateOf(Offset.Zero) }
    var box by remember { mutableStateOf(IntSize.Zero) }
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
            .onSizeChanged { box = it }
            .pointerInput(bitmap.width, bitmap.height) {
                detectTapGestures(onDoubleTap = { tap ->
                    // The tap through the zoom, then on the picture as fitted.
                    val centre = Offset(box.width / 2f, box.height / 2f)
                    val at = (tap - centre - offset) / scale + centre
                    val fit = minOf(box.width / bitmap.width.toFloat(), box.height / bitmap.height.toFloat())
                    val (w, h) = bitmap.width * fit to bitmap.height * fit
                    val x = (at.x - (box.width - w) / 2) / w
                    val y = (at.y - (box.height - h) / 2) / h
                    if (x in 0f..1f && y in 0f..1f) onLoupe(x, y)
                })
            }
            .transformable(zoom)
            .graphicsLayer(
                scaleX = scale,
                scaleY = scale,
                translationX = offset.x,
                translationY = offset.y,
            ),
    )
}

/** A tab's rows: a heading is always open, a fold shut until tapped,
 *  what follows either belonging to it until the next. */
@Composable
internal fun Sections(rows: List<RowInfo>, target: Target) {
    val open = remember { androidx.compose.runtime.mutableStateMapOf<String, Boolean>() }
    var shown = true
    rows.forEach { row ->
        when (row.kind) {
            "fold" -> {
                val isOpen = open[row.id] == true
                shown = isOpen
                Text(
                    (if (isOpen) "▾  " else "▸  ") + row.label.uppercase(),
                    Modifier
                        .fillMaxWidth()
                        .clickable { open[row.id] = !isOpen }
                        .padding(top = 12.dp, bottom = 6.dp),
                    color = Color.Gray,
                    style = MaterialTheme.typography.labelMedium,
                )
            }
            "heading" -> {
                shown = true
                Text(
                    row.label.uppercase(),
                    Modifier.padding(top = 12.dp, bottom = 2.dp),
                    color = Color.Gray,
                    style = MaterialTheme.typography.labelMedium,
                )
            }
            else -> if (shown) androidx.compose.runtime.key(row.id) { Control(row, target) }
        }
    }
}

/** FRAME (§5038): the aspect, the frame turned on end, the crop reset,
 *  and the straighten, whose move shows a finer grid. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun FramePanel(rows: List<RowInfo>, model: EditorModel) {
    rows.firstOrNull { it.id == "frame.aspect" }?.let { row ->
        Text(row.label, color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            row.options.forEach { option ->
                FilterChip(
                    selected = row.current == option,
                    onClick = { model.global.set(row.id, Value.Choice(option)) },
                    label = { Text(option) },
                )
            }
        }
        Row {
            TextButton(onClick = model::swapFrame) { Text("Swap orientation") }
            TextButton(onClick = model::resetFrame) { Text("Reset crop") }
        }
    }
    rows.firstOrNull { it.id == "frame.angle" }?.let { row ->
        var v by remember(row.id, row.value) { mutableFloatStateOf(row.value) }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(row.label, Modifier.weight(1f), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            SliderNumber(row, v) { x ->
                v = x
                model.global.set(row.id, Value.Number(x))
            }
        }
        Slider(
            value = v,
            onValueChange = {
                v = snap(row, it)
                model.straightening(true)
                model.global.preview(row.id, Value.Number(v))
            },
            onValueChangeFinished = {
                model.straightening(false)
                model.global.set(row.id, Value.Number(v))
            },
            valueRange = row.min..row.max,
        )
    }
    Text(
        "Drag a corner or a side of the frame, or inside it to move it. A double tap on the picture resets the crop.",
        Modifier.padding(vertical = 4.dp),
        color = Color.Gray,
        style = MaterialTheme.typography.bodySmall,
    )
}

/** A slider's number as the desktop shows it. */
internal fun shown(row: RowInfo, v: Float): String =
    "%.${row.places}f".format(v * row.scale) + row.unit

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun Control(row: RowInfo, target: Target) {
    when (row.kind) {
        "fold", "heading" -> Text(
            row.label.uppercase(),
            Modifier.padding(top = 10.dp, bottom = 2.dp),
            color = Color.Gray,
            style = MaterialTheme.typography.labelSmall,
        )
        "slider" -> {
            var v by remember(row.id, row.value) { mutableFloatStateOf(row.value) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    row.label,
                    Modifier.weight(1f),
                    color = if (row.enabled) Color.LightGray else Color.DarkGray,
                    style = MaterialTheme.typography.bodySmall,
                )
                SliderNumber(row, v) { x ->
                    v = x
                    target.set(row.id, Value.Number(x))
                }
            }
            Slider(
                value = v,
                onValueChange = {
                    v = snap(row, it)
                    target.preview(row.id, Value.Number(v))
                },
                onValueChangeFinished = { target.set(row.id, Value.Number(v)) },
                valueRange = row.min..row.max,
                enabled = row.enabled,
            )
        }
        "curve" -> CurveEditor(row, target)
        "scales" -> ScalesEditor(row, target)
        "toggle" -> Row(verticalAlignment = Alignment.CenterVertically) {
            Text(row.label, Modifier.weight(1f), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            Switch(
                checked = row.on,
                onCheckedChange = { target.set(row.id, Value.Switch(it)) },
                enabled = row.enabled,
            )
        }
        "choice" -> Column {
            Text(row.label, color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                row.options.forEach { option ->
                    FilterChip(
                        selected = row.current == option,
                        onClick = { target.set(row.id, Value.Choice(option)) },
                        label = { Text(option) },
                        enabled = row.enabled,
                    )
                }
            }
        }
    }
}

/** `v` on the control's own steps. */
/** The number beside a slider (§5036): a tap types a value in the unit
 *  shown, Done sets it as one step and anything else lets it go; a double
 *  tap puts the control back at its default. */
@Composable
internal fun SliderNumber(row: RowInfo, v: Float, onSet: (Float) -> Unit) {
    var typing by remember(row.id) { mutableStateOf(false) }
    val haptic = androidx.compose.ui.platform.LocalHapticFeedback.current
    if (!typing) {
        Text(
            shown(row, v),
            Modifier.pointerInput(row.id, row.enabled, row.default, v) {
                if (!row.enabled) return@pointerInput
                detectTapGestures(
                    onTap = { typing = true },
                    onDoubleTap = {
                        if (v != row.default) {
                            haptic.performHapticFeedback(androidx.compose.ui.hapticfeedback.HapticFeedbackType.TextHandleMove)
                            onSet(row.default)
                        }
                    },
                )
            }.padding(start = 12.dp, top = 4.dp, bottom = 4.dp),
            color = Color.LightGray,
            style = MaterialTheme.typography.bodySmall,
        )
        return
    }
    val start = "%.${row.places}f".format(java.util.Locale.ROOT, v * row.scale)
    var field by remember {
        mutableStateOf(androidx.compose.ui.text.input.TextFieldValue(start, androidx.compose.ui.text.TextRange(0, start.length)))
    }
    val focus = remember { androidx.compose.ui.focus.FocusRequester() }
    var focused by remember { mutableStateOf(false) }
    BackHandler { typing = false }
    Row(verticalAlignment = Alignment.CenterVertically) {
        androidx.compose.foundation.text.BasicTextField(
            value = field,
            onValueChange = { field = it },
            singleLine = true,
            textStyle = MaterialTheme.typography.bodyMedium.copy(
                color = Color.White,
                textAlign = androidx.compose.ui.text.style.TextAlign.End,
            ),
            cursorBrush = androidx.compose.ui.graphics.SolidColor(Color.White),
            keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(
                keyboardType = androidx.compose.ui.text.input.KeyboardType.Decimal,
                imeAction = androidx.compose.ui.text.input.ImeAction.Done,
            ),
            keyboardActions = androidx.compose.foundation.text.KeyboardActions(onDone = {
                typed(row, field.text)?.let(onSet)
                typing = false
            }),
            modifier = Modifier
                .width(80.dp)
                .background(Color(0xFF333333))
                .padding(horizontal = 6.dp, vertical = 4.dp)
                .focusRequester(focus)
                .onFocusChanged {
                    if (focused && !it.isFocused) typing = false
                    focused = it.isFocused
                },
        )
        if (row.unit.isNotBlank()) {
            Text(row.unit.trim(), Modifier.padding(start = 4.dp), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        }
    }
    LaunchedEffect(Unit) { focus.requestFocus() }
}

/** A value typed in `row`'s shown unit as the control takes it: over its
 *  scale, held to its range, on its step; none for no number. */
internal fun typed(row: RowInfo, text: String): Float? {
    val shown = text.trim().replace(',', '.').replace('−', '-').toFloatOrNull() ?: return null
    if (!shown.isFinite()) return null
    val scale = if (row.scale == 0f) 1f else row.scale
    return snap(row, (shown / scale).coerceIn(row.min, row.max))
}

internal fun snap(row: RowInfo, v: Float): Float {
    if (row.step <= 0f) return v
    val steps = Math.round((v - row.min) / row.step)
    return (row.min + steps * row.step).coerceIn(row.min, row.max)
}

/** The loupe's region at 1:1; a double tap goes back to the whole. */
@Composable
private fun LoupePicture(bitmap: android.graphics.Bitmap, onFit: () -> Unit) {
    Image(
        bitmap.asImageBitmap(),
        contentDescription = null,
        contentScale = ContentScale.Fit,
        modifier = Modifier
            .fillMaxSize()
            .pointerInput(Unit) { detectTapGestures(onDoubleTap = { onFit() }) },
    )
}

/** The tone curve: a drag takes the point under the finger, or puts one
 *  there, and moves it; a double tap takes a point out. Monocard's own
 *  rules, from the engine (§5008). Input across, output up. */
@Composable
private fun CurveEditor(row: RowInfo, target: Target) {
    var points by remember(row.points) { mutableStateOf(row.points) }
    var held by remember { mutableStateOf<UInt?>(null) }
    val line = remember(points) { curveLine(points, 65u) }
    val on = { o: Offset, size: IntSize ->
        (o.x / size.width).coerceIn(0f, 1f) to (1f - o.y / size.height).coerceIn(0f, 1f)
    }
    val accent = MaterialTheme.colorScheme.primary
    // Square, and short enough to show whole in the tools' panel.
    Canvas(
        Modifier
            .padding(vertical = 6.dp)
            .size(200.dp)
            .background(Color(0xFF151515))
            .pointerInput(row.points) {
                detectTapGestures(onDoubleTap = { o ->
                    val (x, y) = on(o, size)
                    curveRemove(points, x, y)?.let {
                        points = it
                        target.setCurve(it)
                    }
                })
            }
            .pointerInput(row.points) {
                detectDragGestures(
                    onDragStart = { o ->
                        val (x, y) = on(o, size)
                        val press = curvePress(points, x, y)
                        points = press.points
                        held = press.index
                        target.previewCurve(points)
                    },
                    onDrag = { change, _ ->
                        change.consume()
                        val i = held ?: return@detectDragGestures
                        val (x, y) = on(change.position, size)
                        points = curveMove(points, i, x, y)
                        target.previewCurve(points)
                    },
                    onDragEnd = {
                        held = null
                        target.setCurve(points)
                    },
                    onDragCancel = {
                        held = null
                        target.setCurve(points)
                    },
                )
            },
    ) {
        val (w, h) = size.width to size.height
        val grid = Color(0xFF333333)
        for (k in 1..3) {
            drawLine(grid, Offset(w * k / 4, 0f), Offset(w * k / 4, h), 1f)
            drawLine(grid, Offset(0f, h * k / 4), Offset(w, h * k / 4), 1f)
        }
        drawLine(grid, Offset(0f, h), Offset(w, 0f), 1f)
        val path = Path()
        line.forEachIndexed { k, y ->
            val px = w * k / (line.size - 1)
            val py = h * (1f - y)
            if (k == 0) path.moveTo(px, py) else path.lineTo(px, py)
        }
        drawPath(path, Color.LightGray, style = Stroke(width = 3f))
        points.forEachIndexed { i, p ->
            val c = Offset(w * p.x, h * (1f - p.y))
            drawCircle(if (held?.toInt() == i) accent else Color.White, radius = 12f, center = c)
        }
    }
}

/** The expand canvas round the picture on the GPU view (§5035): four
 *  bands between the picture's place and the canvas's edge, a half pixel
 *  into the picture so no seam of the view's black shows between. */
@Composable
private fun ExpandCanvas(at: List<Float>, level: Float) {
    val grey = Color(level, level, level)
    androidx.compose.foundation.Canvas(Modifier.fillMaxSize()) {
        val (pl, pt, pr, pb) = at
        val (ol, ot, or, ob) = at.drop(4)
        fun band(l: Float, t: Float, r: Float, b: Float) {
            if (r > l && b > t) drawRect(grey, Offset(l, t), androidx.compose.ui.geometry.Size(r - l, b - t))
        }
        band(ol, ot, or, pt + 0.5f)
        band(ol, pb - 0.5f, or, ob)
        band(ol, pt, pl + 0.5f, pb)
        band(pr - 0.5f, pt, or, pb)
    }
}

/** The engine's GPU view (§5011): a SurfaceView whose surface the engine
 *  draws the frame on, behind the app's own pictures. */
@Composable
private fun GpuView(model: EditorModel) {
    AndroidView(
        factory = { context ->
            android.view.SurfaceView(context).apply {
                holder.addCallback(object : android.view.SurfaceHolder.Callback {
                    override fun surfaceCreated(holder: android.view.SurfaceHolder) {
                        val frame = holder.surfaceFrame
                        model.viewUp(holder.surface, frame.width(), frame.height())
                    }

                    override fun surfaceChanged(holder: android.view.SurfaceHolder, format: Int, width: Int, height: Int) {
                        model.viewResized(width, height)
                    }

                    override fun surfaceDestroyed(holder: android.view.SurfaceHolder) {
                        model.viewDown()
                    }
                })
            }
        },
        modifier = Modifier.fillMaxSize(),
    )
}

/** Over the GPU view: a pinch zooms about the fingers and a drag moves
 *  the picture (§5012); a double tap goes back to the fitted picture when
 *  zoomed, and puts the loupe on the point tapped when not, the picture
 *  `size` and centred in the view. */
@Composable
internal fun ViewGestures(
    size: Pair<Int, Int>,
    zoomed: Boolean,
    model: EditorModel,
    handles: Pair<Int, List<ViewPoint>>? = null,
    brush: Pair<Int, Float>? = null,
    heal: Float? = null,
    patches: List<PatchInfo> = emptyList(),
    frame: List<Float>? = null,
    straightening: Boolean = false,
) {
    val frameNow = rememberUpdatedState(frame)
    // The stroke of a patch under the finger, drawn as it goes (§5037).
    var healing by remember { mutableStateOf<List<Offset>>(emptyList()) }
    var cursor by remember { mutableStateOf<Offset?>(null) }
    var box by remember { mutableStateOf(IntSize.Zero) }
    // Read by the pinch's detector, which is not made again as it changes.
    val zoomedNow = rememberUpdatedState(zoomed)
    val handlesNow = rememberUpdatedState(handles)
    Box(
        Modifier
            .fillMaxSize()
            .onSizeChanged { box = it }
            // Framing, a handle by the screen's edge is the crop's, not
            // the system's Back (§5038): the corners and the sides'
            // middles left and right, small, as the system allows only
            // 200 dp of an edge.
            .then(frameExclusion(frame))
            // The double tap's detector outside the pinch's: a modifier
            // nearer the content sees a touch first, and the tap's own
            // takes the first touch down, after which the pinch's gives
            // the gesture up. The pinch takes a touch only once fingers
            // move, so a still double tap still reaches the tap's.
            .pointerInput(size, zoomed) {
                detectTapGestures(onDoubleTap = { tap ->
                    // Framing, a double tap is the crop's reset (§5038).
                    if (frameNow.value != null) {
                        model.resetFrame()
                        return@detectTapGestures
                    }
                    if (zoomed) {
                        model.fitView()
                        return@detectTapGestures
                    }
                    val (w, h) = size.first.toFloat() to size.second.toFloat()
                    if (w <= 0f || h <= 0f) return@detectTapGestures
                    val x = (tap.x - (box.width - w) / 2) / w
                    val y = (tap.y - (box.height - h) / 2) / h
                    if (x in 0f..1f && y in 0f..1f) model.loupeAt(x, y)
                })
            }
            .pointerInput(Unit) {
                // Zoomed, a drag moves the picture; fitted, only a pinch
                // does anything. Photos change through the gallery alone
                // (§5036).
                detectTransformGestures { centroid, pan, zoom, _ ->
                    if (!zoomedNow.value && zoom == 1f) return@detectTransformGestures
                    val focus = (centroid.x - box.width / 2f) to (centroid.y - box.height / 2f)
                    model.viewGesture(zoom, focus, pan.x to pan.y)
                }
            }
            // The brush (§5016), nearest the content: one finger that moves
            // paints; a second finger before it moves leaves the gesture
            // to the pinch, which saw its first touch unconsumed.
            .pointerInput(brush?.first) {
                val mask = brush?.first ?: return@pointerInput
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    var at = down.position
                    var painting = false
                    try { while (true) {
                        val event = awaitPointerEvent()
                        if (!painting && event.changes.size > 1) return@awaitEachGesture
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!change.pressed) break
                        if (!painting) {
                            val d = change.position - down.position
                            if (d.x * d.x + d.y * d.y < viewConfiguration.touchSlop * viewConfiguration.touchSlop) continue
                            painting = true
                            model.beginStroke(mask, down.position.x, down.position.y)
                        }
                        at = change.position
                        cursor = at
                        change.consume()
                        model.strokeTo(at.x, at.y)
                    } } finally {
                        // Ended however the gesture ends, as a handle's drag.
                        cursor = null
                        if (painting) model.endStroke()
                    }
                }
            }
            // The crop (§5038): a corner or a side within reach drags it,
            // inside it moves it; a second finger before the first moves
            // leaves the gesture to the pinch, a still one to the taps.
            .pointerInput(frame != null) {
                if (frame == null) return@pointerInput
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val b = frameNow.value ?: return@awaitEachGesture
                    val (l, t, r, bottom) = b
                    val p = down.position
                    val reach = 64f
                    val nearL = kotlin.math.abs(p.x - l) < reach
                    val nearR = kotlin.math.abs(p.x - r) < reach
                    val nearT = kotlin.math.abs(p.y - t) < reach
                    val nearB = kotlin.math.abs(p.y - bottom) < reach
                    val inX = p.x > l - reach && p.x < r + reach
                    val inY = p.y > t - reach && p.y < bottom + reach
                    val handle = when {
                        nearT && nearL -> 0
                        nearT && nearR -> 2
                        nearB && nearR -> 4
                        nearB && nearL -> 6
                        nearT && inX -> 1
                        nearR && inY -> 3
                        nearB && inX -> 5
                        nearL && inY -> 7
                        p.x in l..r && p.y in t..bottom -> 8
                        else -> return@awaitEachGesture
                    }
                    var moved = false
                    var last = p
                    try { while (true) {
                        val event = awaitPointerEvent()
                        if (!moved && event.changes.size > 1) return@awaitEachGesture
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!change.pressed) break
                        val d = change.position - p
                        if (!moved && d.x * d.x + d.y * d.y < viewConfiguration.touchSlop * viewConfiguration.touchSlop) continue
                        moved = true
                        change.consume()
                        last = change.position
                        model.dragFrame(handle, d.x, d.y, record = false)
                    } } finally {
                        if (moved) model.dragFrame(handle, last.x - p.x, last.y - p.y, record = true)
                    }
                }
            }
            // A patch (§5037): one finger still makes a spot where it
            // lifts, one that moves brushes a stroke; a second finger
            // before it moves leaves the gesture to the pinch. The lift
            // is consumed, so a tap here is no loupe's double tap.
            .pointerInput(heal != null) {
                if (heal == null) return@pointerInput
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    var line = listOf(down.position)
                    var moved = false
                    var lifted = false
                    try { while (true) {
                        val event = awaitPointerEvent()
                        if (!moved && event.changes.size > 1) return@awaitEachGesture
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (!change.pressed) {
                            change.consume()
                            lifted = true
                            break
                        }
                        val d = change.position - down.position
                        if (!moved && d.x * d.x + d.y * d.y < viewConfiguration.touchSlop * viewConfiguration.touchSlop) continue
                        moved = true
                        change.consume()
                        // A point every few pixels: the line, not every event.
                        val last = line.last()
                        val step = change.position - last
                        if (step.x * step.x + step.y * step.y > 36f) line = line + change.position
                        healing = line
                    } } finally {
                        healing = emptyList()
                        if (lifted || moved) model.addPatch(line.map { it.x to it.y })
                    }
                }
            }
            // A mask's handle, nearest the content so it sees a touch
            // first: a touch near a handle drags it (§5015); any other is
            // left to the pinch and the taps.
            // Keyed by the mask alone: its handles move with every preview
            // of a drag, and a key that changed would start the detector
            // again under the finger, the drag lost.
            .pointerInput(handles?.first) {
                val mask = handles?.first ?: return@pointerInput
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val points = handlesNow.value?.second ?: return@awaitEachGesture
                    val near = points.withIndex()
                        .minByOrNull { (_, p) -> (p.x - down.position.x).pow2() + (p.y - down.position.y).pow2() }
                        ?.takeIf { (_, p) -> (p.x - down.position.x).pow2() + (p.y - down.position.y).pow2() < 70f * 70f }
                        ?: return@awaitEachGesture
                    down.consume()
                    var at = down.position
                    // Recorded however the gesture ends: a detector
                    // cancelled under the finger (the view composed again)
                    // would leave the mask moved and never recorded, and
                    // no full develop asked after it (§5017).
                    try {
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) break
                            at = change.position
                            change.consume()
                            model.dragMask(mask, near.index, at.x, at.y, record = false)
                        }
                    } finally {
                        model.dragMask(mask, near.index, at.x, at.y, record = true)
                    }
                }
            },
    ) {
        frame?.let { b ->
            Canvas(Modifier.fillMaxSize()) {
                val (l, t, r, bottom) = b
                val shade = Color.Black.copy(alpha = 0.55f)
                val area = this@Canvas.size
                val w = area.width
                drawRect(shade, Offset(0f, 0f), androidx.compose.ui.geometry.Size(w, t))
                drawRect(shade, Offset(0f, bottom), androidx.compose.ui.geometry.Size(w, area.height - bottom))
                drawRect(shade, Offset(0f, t), androidx.compose.ui.geometry.Size(l, bottom - t))
                drawRect(shade, Offset(r, t), androidx.compose.ui.geometry.Size(w - r, bottom - t))
                // Thirds, or a finer grid while the angle moves.
                val n = if (straightening) 9 else 3
                val line = Color.White.copy(alpha = if (straightening) 0.45f else 0.35f)
                for (i in 1 until n) {
                    val x = l + (r - l) * i / n
                    val y = t + (bottom - t) * i / n
                    drawLine(line, Offset(x, t), Offset(x, bottom), strokeWidth = 1.5f)
                    drawLine(line, Offset(l, y), Offset(r, y), strokeWidth = 1.5f)
                }
                drawRect(Color.White, Offset(l, t), androidx.compose.ui.geometry.Size(r - l, bottom - t), style = Stroke(width = 2f))
                val k = 40f
                val thick = 7f
                listOf(
                    Offset(l, t) to Offset(1f, 1f),
                    Offset(r, t) to Offset(-1f, 1f),
                    Offset(r, bottom) to Offset(-1f, -1f),
                    Offset(l, bottom) to Offset(1f, -1f),
                ).forEach { (c, d) ->
                    drawLine(Color.White, c, Offset(c.x + k * d.x, c.y), strokeWidth = thick)
                    drawLine(Color.White, c, Offset(c.x, c.y + k * d.y), strokeWidth = thick)
                }
                val (mx, my) = (l + r) / 2f to (t + bottom) / 2f
                drawLine(Color.White, Offset(mx - k / 2, t), Offset(mx + k / 2, t), strokeWidth = thick)
                drawLine(Color.White, Offset(mx - k / 2, bottom), Offset(mx + k / 2, bottom), strokeWidth = thick)
                drawLine(Color.White, Offset(l, my - k / 2), Offset(l, my + k / 2), strokeWidth = thick)
                drawLine(Color.White, Offset(r, my - k / 2), Offset(r, my + k / 2), strokeWidth = thick)
            }
        }
        if (heal != null && (patches.isNotEmpty() || healing.isNotEmpty())) {
            Canvas(Modifier.fillMaxSize()) {
                // A spot is its circle; a stroke its outline, the two
                // sides and the round ends, so the picture under it shows.
                fun line(points: List<Offset>, radius: Float, color: Color, width: Float) {
                    if (points.size == 1) {
                        drawCircle(color, radius = radius, center = points[0], style = Stroke(width = width))
                        return
                    }
                    val path = androidx.compose.ui.graphics.Path().apply {
                        moveTo(points[0].x, points[0].y)
                        points.drop(1).forEach { lineTo(it.x, it.y) }
                    }
                    val round = Stroke(
                        width = 2f * radius,
                        cap = androidx.compose.ui.graphics.StrokeCap.Round,
                        join = androidx.compose.ui.graphics.StrokeJoin.Round,
                    )
                    drawIntoCanvas { canvas ->
                        canvas.saveLayer(androidx.compose.ui.geometry.Rect(Offset.Zero, this@Canvas.size), androidx.compose.ui.graphics.Paint())
                        drawPath(path, color, style = round.let { Stroke(it.width + 2f * width, cap = it.cap, join = it.join) })
                        drawPath(path, Color.Black, style = round, blendMode = androidx.compose.ui.graphics.BlendMode.Clear)
                        canvas.restore()
                    }
                }
                patches.forEach { p ->
                    val at = p.points.map { Offset(it.x, it.y) }
                    val from = p.source.map { Offset(it.x, it.y) }
                    if (from.isNotEmpty()) {
                        drawLine(Color.White.copy(alpha = 0.6f), from[0], at[0], strokeWidth = 2f)
                        line(from, p.radius, Color.White.copy(alpha = 0.5f), 2f)
                    }
                    line(at, p.radius, Color.White, 3f)
                }
                if (healing.isNotEmpty()) line(healing, heal / 2f, Color.White.copy(alpha = 0.7f), 3f)
            }
        }
        cursor?.let { c ->
            val size = brush?.second ?: 0f
            Canvas(Modifier.fillMaxSize()) {
                drawCircle(Color.White, radius = size / 2f, center = c, style = Stroke(width = 3f))
            }
        }
        handles?.second?.let { points ->
            Canvas(Modifier.fillMaxSize()) {
                points.forEachIndexed { i, p ->
                    val c = Offset(p.x, p.y)
                    drawCircle(Color.Black.copy(alpha = 0.5f), radius = if (i == 0) 26f else 20f, center = c)
                    drawCircle(Color.White, radius = if (i == 0) 22f else 16f, center = c, style = Stroke(width = 4f))
                }
            }
        }
    }
}

private fun Float.pow2() = this * this

/** The masks: one chip a mask, new gradients, and the chosen mask's own
 *  controls, Monocard's (§5015). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun MasksPanel(state: EditorState, model: EditorModel) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        state.masks.forEach { m ->
            FilterChip(
                selected = state.maskIndex == m.index.toInt(),
                onClick = { model.chooseMask(m.index.toInt().takeIf { it != state.maskIndex }) },
                label = { Text(m.name) },
            )
        }
        TextButton(onClick = { model.addMask("Linear") }) { Text("Add linear") }
        TextButton(onClick = { model.addMask("Radial") }) { Text("Add radial") }
        TextButton(onClick = { model.addMask("Brush") }) { Text("Add brush") }
    }
    val index = state.maskIndex ?: run {
        Text(
            if (state.masks.isEmpty()) "No mask yet. A gradient darkens a sky or lights a face."
            else "Choose a mask to move its handles and set it.",
            Modifier.padding(vertical = 8.dp),
            color = Color.Gray,
            style = MaterialTheme.typography.bodySmall,
        )
        return
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        TextButton(onClick = { model.deleteMask(index) }) { Text("Delete mask", color = Color(0xFFE57373)) }
        Spacer(Modifier.weight(1f))
        // The hatching off, the effect judged alone; the mask stays chosen.
        Text("Show mask", color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        Switch(
            checked = state.maskHatched,
            onCheckedChange = model::hatchMask,
            modifier = Modifier.padding(start = 8.dp),
        )
    }
    if (state.masks.getOrNull(index)?.kind == "Brush") BrushControls(state, model)
    val target = remember(index) { model.maskTarget(index) }
    Sections(state.maskRows, target)
}

/** The HEAL tab (§5037): Heal or Clone, the brush's size, and the
 *  patches made; a tap on the picture heals a spot, a stroke a line. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun HealPanel(state: EditorState, model: EditorModel) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        listOf("Heal", "Clone").forEach { m ->
            FilterChip(selected = state.healMethod == m, onClick = { model.healMethod(m) }, label = { Text(m) })
        }
    }
    Text(
        if (state.healMethod == "Heal") "Tap a spot or brush over it: texture from nearby, its light kept."
        else "Tap a spot or brush over it: copied as it is from nearby.",
        Modifier.padding(vertical = 4.dp),
        color = Color.Gray,
        style = MaterialTheme.typography.bodySmall,
    )
    var size by remember { mutableFloatStateOf(state.healSize) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Size", Modifier.weight(1f), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        Text("${size.toInt()} px", color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
    }
    Slider(value = size, onValueChange = { size = it }, onValueChangeFinished = { model.healSize(size) }, valueRange = 16f..300f)
    if (state.patches.isNotEmpty()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                "${state.patches.size} patch${if (state.patches.size > 1) "es" else ""}. Undo takes the last off.",
                Modifier.weight(1f),
                color = Color.Gray,
                style = MaterialTheme.typography.bodySmall,
            )
            TextButton(onClick = { model.deletePatch(state.patches.last().index.toInt()) }) {
                Text("Delete last patch", color = Color(0xFFE57373))
            }
        }
    }
}

/** The message under the picture or over the gallery, with Undo after a
 *  move to the trash (§5014). */
@Composable
private fun Note(state: EditorState, model: EditorModel) {
    val text = state.message ?: return
    Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(text, Modifier.weight(1f), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        if (state.undoable != null) TextButton(onClick = model::untrash) { Text("Undo") }
    }
}

/** The brush's own controls: what a stroke does, its size, softness and
 *  flow; one finger paints on the picture, two still zoom (§5016). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun BrushControls(state: EditorState, model: EditorModel) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        listOf("Add", "Subtract", "Erase").forEach { op ->
            FilterChip(selected = state.brushOp == op, onClick = { model.brush(op = op) }, label = { Text(op) })
        }
    }
    @Composable
    fun line(label: String, value: Float, range: ClosedFloatingPointRange<Float>, shown: String, set: (Float) -> Unit) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(label, Modifier.weight(1f), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
            Text(shown, color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
        }
        Slider(value = value, onValueChange = set, valueRange = range)
    }
    line("Size", state.brushSize, 20f..400f, "%.0f px".format(state.brushSize)) { model.brush(size = it) }
    line("Softness", state.brushSoft, 0f..1f, "%.0f %%".format(state.brushSoft * 100)) { model.brush(soft = it) }
    line("Flow", state.brushFlow, 0.05f..1f, "%.0f %%".format(state.brushFlow * 100)) { model.brush(flow = it) }
    Text(
        "One finger paints on the picture; two fingers zoom.",
        color = Color.Gray,
        style = MaterialTheme.typography.labelSmall,
    )
}

/** The contrast equalizer's curve by scale (§5018), as the desktop's
 *  editor: a bar a wavelet scale, finest on the left, -100 to 100 about
 *  the middle line. A finger down on a bar and moved sets it where the
 *  finger is, recorded when it lifts; a double tap puts it back to 0. */
@Composable
private fun ScalesEditor(row: RowInfo, target: Target) {
    var values by remember(row.values) { mutableStateOf(row.values) }
    var held by remember { mutableStateOf<Int?>(null) }
    val accent = MaterialTheme.colorScheme.primary
    val bar = { x: Float, width: Int -> (x / width * values.size).toInt().coerceIn(0, values.size - 1) }
    Column(Modifier.padding(vertical = 6.dp)) {
        // Above the bars, where the panel's end cannot cut them off.
        Row {
            Text("Fine", Modifier.weight(1f), color = Color.Gray, style = MaterialTheme.typography.labelSmall)
            held?.let { i ->
                Text("Scale ${i + 1}: ${values[i].toInt()}", color = Color.LightGray, style = MaterialTheme.typography.labelSmall)
            }
            Text("Coarse", Modifier.weight(1f), color = Color.Gray, style = MaterialTheme.typography.labelSmall, textAlign = androidx.compose.ui.text.style.TextAlign.End)
        }
        Canvas(
            Modifier
                .fillMaxWidth()
                .height(110.dp)
                .background(Color(0xFF151515))
                .pointerInput(row.values) {
                    detectTapGestures(onDoubleTap = { o ->
                        if (values.isEmpty()) return@detectTapGestures
                        values = values.toMutableList().also { it[bar(o.x, size.width)] = 0f }
                        target.setScales(values)
                    })
                }
                .pointerInput(row.values) {
                    awaitEachGesture {
                        val down = awaitFirstDown(requireUnconsumed = false)
                        if (values.isEmpty()) return@awaitEachGesture
                        val i = bar(down.position.x, size.width)
                        var moved = false
                        try {
                            while (true) {
                                val event = awaitPointerEvent()
                                val change = event.changes.firstOrNull { it.id == down.id } ?: break
                                if (!change.pressed) break
                                if (change.position == change.previousPosition) continue
                                // Taken from the panel's scroll: the bar
                                // follows the finger up and down.
                                change.consume()
                                moved = true
                                held = i
                                val v = ((0.5f - change.position.y / size.height) * 200f).coerceIn(-100f, 100f)
                                values = values.toMutableList().also { it[i] = v }
                                target.previewScales(values)
                            }
                        } finally {
                            held = null
                            if (moved) target.setScales(values)
                        }
                    }
                },
        ) {
            val n = values.size.coerceAtLeast(1)
            val w = size.width / n
            val half = size.height / 2f
            drawLine(Color.Gray, Offset(0f, half), Offset(size.width, half), strokeWidth = 2f)
            values.forEachIndexed { i, v ->
                val h = (kotlin.math.abs(v) / 100f * half).coerceAtLeast(2f)
                drawRect(
                    if (held == i) accent else Color.LightGray,
                    topLeft = Offset(i * w + 6f, if (v >= 0) half - h else half),
                    size = androidx.compose.ui.geometry.Size(w - 12f, h),
                )
            }
        }
    }
}

