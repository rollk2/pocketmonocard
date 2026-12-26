// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 rollk2

package io.github.rollk2.pocketmonocard

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.SnapshotStateMap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.rollk2.pocketmonocard.engine.AppliedInfo
import io.github.rollk2.pocketmonocard.engine.FilmLook
import io.github.rollk2.pocketmonocard.engine.FilmState
import io.github.rollk2.pocketmonocard.engine.ModuleInfo
import io.github.rollk2.pocketmonocard.engine.RowInfo
import io.github.rollk2.pocketmonocard.engine.Value
import kotlin.math.abs
import kotlin.math.roundToInt

/** The app's one accent (§5039). */
val Amber = Color(0xFFE8A33D)

/** A slider's value as a module's pill and list show it: signed where
 *  the control goes both ways. */
internal fun signed(row: RowInfo, v: Float): String {
    val x = v * row.scale
    val sign = if (row.min < 0f && x > 0f) "+" else ""
    return sign + "%.${row.places}f".format(x) + row.unit
}

/** The sliders of a module a swipe sets, those under a shut fold left
 *  out. */
internal fun parameters(rows: List<RowInfo>, folds: Map<String, Boolean>): List<RowInfo> {
    var open = true
    val out = mutableListOf<RowInfo>()
    rows.forEach { r ->
        when (r.kind) {
            "fold" -> open = folds[r.id] == true
            "heading" -> open = true
            "slider" -> if (open) out += r
        }
    }
    return out
}

/** The Tools sheet: the modules as tiles, four a row, by the kind of
 *  result they give. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ToolsSheet(modules: List<ModuleInfo>, onPick: (String) -> Unit, onClose: () -> Unit) {
    ModalBottomSheet(
        onDismissRequest = onClose,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = Color(0xFF141414),
    ) {
        Column(Modifier.padding(horizontal = 16.dp).padding(bottom = 24.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Tools", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium, color = Color.White)
                TextButton(onClick = onClose) { Text("✕", style = MaterialTheme.typography.titleMedium) }
            }
            modules.groupBy { it.group }.forEach { (group, list) ->
                Text(
                    group,
                    Modifier.padding(top = 12.dp, bottom = 6.dp),
                    color = Color.Gray,
                    style = MaterialTheme.typography.labelMedium,
                )
                list.chunked(4).forEach { row ->
                    Row(Modifier.fillMaxWidth()) {
                        row.forEach { m ->
                            Column(
                                Modifier.weight(1f).clickable { onPick(m.name) }.padding(vertical = 10.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                            ) {
                                ModuleIcon(m.name, Color.White, 30.dp)
                                Text(
                                    m.title,
                                    Modifier.padding(top = 6.dp),
                                    color = Color.LightGray,
                                    style = MaterialTheme.typography.bodySmall,
                                )
                            }
                        }
                        repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
                    }
                }
            }
        }
    }
}

/** The modules that change the picture, in the develop's order: a tap
 *  opens one, the eye hides it to compare, the bin takes it off. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun AppliedSheet(
    applied: List<AppliedInfo>,
    hidden: Set<String>,
    onOpen: (String) -> Unit,
    onHide: (String) -> Unit,
    onRemove: (String) -> Unit,
    onClose: () -> Unit,
) {
    ModalBottomSheet(onDismissRequest = onClose, containerColor = Color(0xFF141414)) {
        Column(Modifier.padding(horizontal = 16.dp).padding(bottom = 24.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Modules applied", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium, color = Color.White)
                TextButton(onClick = onClose) { Text("✕", style = MaterialTheme.typography.titleMedium) }
            }
            if (applied.isEmpty()) {
                Text("Nothing changes this photo yet.", Modifier.padding(vertical = 12.dp), color = Color.Gray)
            }
            applied.forEach { a ->
                val off = a.name in hidden
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(
                        Modifier.weight(1f).alpha(if (off) 0.4f else 1f).clickable { onOpen(a.name) }.padding(vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        ModuleIcon(a.name, Color.White, 26.dp)
                        Column(Modifier.padding(start = 14.dp)) {
                            Text(a.title, color = Color.White, style = MaterialTheme.typography.bodyMedium)
                            Text(
                                a.summary,
                                color = Color.Gray,
                                style = MaterialTheme.typography.bodySmall,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                    Box(Modifier.clickable { onHide(a.name) }.padding(10.dp)) {
                        GlyphIcon(if (off) "eye-off" else "eye", if (off) Amber else Color.LightGray, 22.dp)
                    }
                    Box(Modifier.clickable { onRemove(a.name) }.padding(10.dp)) {
                        GlyphIcon("bin", Color(0xFFE57373), 22.dp)
                    }
                }
            }
        }
    }
}

/** Over the picture, the module's parameter and its value. */
@Composable
internal fun ModulePill(text: String, hint: Boolean) {
    Column(Modifier.fillMaxWidth().padding(top = 10.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        if (text.isNotEmpty()) {
            Text(
                text,
                Modifier
                    .background(Color.Black.copy(alpha = 0.65f), RoundedCornerShape(50))
                    .padding(horizontal = 16.dp, vertical = 6.dp),
                color = Color.White,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        if (hint) {
            Text(
                "Swipe ↔ to adjust · ↕ to choose · hold to compare",
                Modifier
                    .padding(top = 6.dp)
                    .background(Color.Black.copy(alpha = 0.55f), RoundedCornerShape(8.dp))
                    .padding(horizontal = 10.dp, vertical = 4.dp),
                color = Color.LightGray,
                style = MaterialTheme.typography.labelSmall,
            )
        }
    }
}

/** On the picture, a module's own gestures: a swipe across sets the
 *  parameter, one up or down lists the parameters and the lift picks the
 *  one under it, a press held shows the picture without the module. */
@Composable
internal fun ModuleGestures(
    params: List<RowInfo>,
    current: RowInfo?,
    live: MutableState<Pair<String, Float>?>,
    target: Target,
    onPick: (String) -> Unit,
    onCompare: (Boolean) -> Unit,
    onUsed: () -> Unit,
) {
    var listAt by remember { mutableStateOf<Int?>(null) }
    val paramsNow = rememberUpdatedState(params)
    val currentNow = rememberUpdatedState(current)
    Box(
        Modifier
            .fillMaxSize()
            .pointerInput(Unit) {
                val rowHeight = 52.dp.toPx()
                awaitEachGesture {
                    val down = awaitFirstDown()
                    val slop = viewConfiguration.touchSlop
                    val row = currentNow.value
                    val ps = paramsNow.value
                    val startV = row?.let { r -> live.value?.takeIf { it.first == r.id }?.second ?: r.value } ?: 0f
                    val startAt = ps.indexOfFirst { it.id == row?.id }.coerceAtLeast(0)
                    var v = startV
                    // 0 undecided, 1 across, 2 up or down, 3 held.
                    var mode = 0
                    try {
                        while (true) {
                            val event = if (mode == 0) {
                                withTimeoutOrNull(400L) { awaitPointerEvent() }
                            } else {
                                awaitPointerEvent()
                            }
                            if (event == null) {
                                mode = 3
                                onCompare(true)
                                continue
                            }
                            if (mode != 3 && event.changes.size > 1) break
                            val change = event.changes.firstOrNull { it.id == down.id } ?: break
                            if (!change.pressed) break
                            val d = change.position - down.position
                            if (mode == 0) {
                                if (abs(d.x) > slop && abs(d.x) >= abs(d.y)) {
                                    mode = 1
                                    onUsed()
                                } else if (abs(d.y) > slop && ps.isNotEmpty()) {
                                    mode = 2
                                    onUsed()
                                }
                            }
                            when (mode) {
                                1 -> row?.takeIf { it.enabled }?.let { r ->
                                    // The whole range over a width and a fifth.
                                    val x = startV + d.x / size.width * (r.max - r.min) / 1.2f
                                    v = snap(r, x.coerceIn(r.min, r.max))
                                    live.value = r.id to v
                                    target.preview(r.id, Value.Number(v))
                                    change.consume()
                                }
                                2 -> {
                                    listAt = (startAt + (d.y / rowHeight).roundToInt()).coerceIn(0, ps.size - 1)
                                    change.consume()
                                }
                            }
                        }
                    } finally {
                        when (mode) {
                            1 -> row?.takeIf { it.enabled }?.let { target.set(it.id, Value.Number(v)) }
                            2 -> listAt?.let { ps.getOrNull(it)?.let { p -> onPick(p.id) } }
                            3 -> onCompare(false)
                        }
                        listAt = null
                    }
                }
            },
    ) {
        listAt?.let { at ->
            Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.6f)), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    // A window of the list round the one under the finger.
                    val from = (at - 4).coerceAtLeast(0)
                    val to = (at + 4).coerceAtMost(params.size - 1)
                    for (i in from..to) {
                        val p = params[i]
                        val value = live.value?.takeIf { it.first == p.id }?.second ?: p.value
                        Text(
                            "${p.label}   ${signed(p, value)}",
                            Modifier.padding(vertical = 12.dp),
                            color = if (i == at) Amber else Color.LightGray,
                            style = if (i == at) MaterialTheme.typography.titleMedium else MaterialTheme.typography.bodyMedium,
                        )
                    }
                }
            }
        }
    }
}

/** Under the picture, a module of rows: its choices, switches and
 *  curves, then its parameters as chips, the chosen one filled, its
 *  folds as chips that open them, and the chosen one's slider. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ModuleRows(
    rows: List<RowInfo>,
    folds: SnapshotStateMap<String, Boolean>,
    current: RowInfo?,
    live: MutableState<Pair<String, Float>?>,
    target: Target,
    onPick: (String) -> Unit,
) {
    var open = true
    rows.forEach { r ->
        when (r.kind) {
            "fold" -> open = folds[r.id] == true
            "heading" -> open = true
            "choice", "toggle", "curve", "scales" -> if (open) androidx.compose.runtime.key(r.id) { Control(r, target) }
        }
    }
    val params = parameters(rows, folds)
    val foldRows = rows.filter { it.kind == "fold" && rows.any { r -> r.kind == "slider" } }
    if (params.size > 1 || foldRows.isNotEmpty()) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.padding(top = 4.dp)) {
            params.forEach { p ->
                FilterChip(
                    selected = p.id == current?.id,
                    onClick = { onPick(p.id) },
                    label = { Text(p.label) },
                    enabled = p.enabled,
                )
            }
            foldRows.forEach { f ->
                val isOpen = folds[f.id] == true
                FilterChip(
                    selected = false,
                    onClick = { folds[f.id] = !isOpen },
                    label = { Text(f.label + if (isOpen) "  ▾" else "  ▸", color = Color.Gray) },
                )
            }
        }
    }
    current?.let { row ->
        val v = live.value?.takeIf { it.first == row.id }?.second ?: row.value
        Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(
                row.label,
                Modifier.weight(1f),
                color = if (row.enabled) Color.LightGray else Color.DarkGray,
                style = MaterialTheme.typography.bodySmall,
            )
            Box(
                Modifier
                    .background(Color(0xFF242424), RoundedCornerShape(6.dp))
                    .padding(horizontal = 8.dp, vertical = 2.dp),
            ) {
                SliderNumber(row, v) { x ->
                    live.value = row.id to x
                    target.set(row.id, Value.Number(x))
                }
            }
        }
        Slider(
            value = v,
            onValueChange = {
                val x = snap(row, it)
                live.value = row.id to x
                target.preview(row.id, Value.Number(x))
            },
            onValueChangeFinished = { target.set(row.id, Value.Number(live.value?.second ?: v)) },
            valueRange = row.min..row.max,
            enabled = row.enabled,
            // A thumb at either end sits on the screen's edge, where
            // Android's Back gesture would take the drag (§5046).
            modifier = Modifier.systemGestureExclusion(),
        )
    }
}

/** A module's bottom bar: ✗ takes back what it did, ✓ keeps it. */
@Composable
internal fun ModuleBar(title: String, onCancel: () -> Unit, onKeep: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        TextButton(onClick = onCancel) { Text("✕", style = MaterialTheme.typography.titleLarge, color = Color.LightGray) }
        Text(title, Modifier.weight(1f), textAlign = TextAlign.Center, color = Color.White, style = MaterialTheme.typography.titleMedium)
        TextButton(onClick = onKeep) { Text("✓", style = MaterialTheme.typography.titleLarge, color = Amber) }
    }
}

/** The controls area of a module, scrolled when it is long. */
@Composable
internal fun ModuleArea(content: @Composable () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(max = 300.dp)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 4.dp),
    ) { content() }
}

/** Whether the swipe's hint has been seen. */
@Composable
internal fun hintSeen(): MutableState<Boolean> {
    val prefs = LocalContext.current.getSharedPreferences("ui", 0)
    return remember { mutableStateOf(prefs.getBoolean("swipe_hint", false)) }
}

internal fun markHintSeen(context: android.content.Context) {
    context.getSharedPreferences("ui", 0).edit().putBoolean("swipe_hint", true).apply()
}

/** A module's icon, drawn: no icon set is shipped. */
@Composable
internal fun ModuleIcon(name: String, color: Color, size: Dp) {
    Canvas(Modifier.size(size)) { moduleGlyph(name, color) }
}

@Composable
internal fun GlyphIcon(name: String, color: Color, size: Dp) {
    Canvas(Modifier.size(size)) { moduleGlyph(name, color) }
}

private fun DrawScope.moduleGlyph(name: String, color: Color) {
    val w = size.width
    val s = Stroke(width = w * 0.07f)
    val c = Offset(w / 2, w / 2)
    fun line(x0: Float, y0: Float, x1: Float, y1: Float) =
        drawLine(color, Offset(x0 * w, y0 * w), Offset(x1 * w, y1 * w), strokeWidth = w * 0.07f)
    when (name) {
        "crop" -> {
            line(0.25f, 0.05f, 0.25f, 0.75f); line(0.25f, 0.75f, 0.95f, 0.75f)
            line(0.05f, 0.25f, 0.75f, 0.25f); line(0.75f, 0.25f, 0.75f, 0.95f)
        }
        "borders" -> {
            drawRect(color, Offset(w * 0.08f, w * 0.08f), Size(w * 0.84f, w * 0.84f), style = s)
            drawRect(color, Offset(w * 0.28f, w * 0.28f), Size(w * 0.44f, w * 0.44f))
        }
        "light" -> {
            drawCircle(color, w * 0.18f, c)
            for (i in 0 until 8) {
                val a = i * Math.PI / 4
                val (cx, cy) = kotlin.math.cos(a).toFloat() to kotlin.math.sin(a).toFloat()
                line(0.5f + cx * 0.3f, 0.5f + cy * 0.3f, 0.5f + cx * 0.45f, 0.5f + cy * 0.45f)
            }
        }
        "curve" -> {
            drawRect(color, Offset(w * 0.08f, w * 0.08f), Size(w * 0.84f, w * 0.84f), style = Stroke(w * 0.04f))
            val p = Path().apply {
                moveTo(w * 0.1f, w * 0.9f)
                cubicTo(w * 0.5f, w * 0.9f, w * 0.5f, w * 0.1f, w * 0.9f, w * 0.1f)
            }
            drawPath(p, color, style = s)
        }
        "vignette" -> {
            drawRect(color.copy(alpha = 0.5f), Offset(w * 0.05f, w * 0.15f), Size(w * 0.9f, w * 0.7f))
            drawOval(Color.Black, Offset(w * 0.15f, w * 0.22f), Size(w * 0.7f, w * 0.56f))
            drawOval(color, Offset(w * 0.15f, w * 0.22f), Size(w * 0.7f, w * 0.56f), style = Stroke(w * 0.04f))
        }
        "detail" -> {
            val p = Path().apply {
                moveTo(w * 0.5f, w * 0.05f); lineTo(w * 0.95f, w * 0.5f); lineTo(w * 0.5f, w * 0.95f); lineTo(w * 0.05f, w * 0.5f); close()
            }
            drawPath(p, color, style = s)
            drawCircle(color, w * 0.08f, c)
        }
        "grain" -> {
            listOf(0.2f to 0.25f, 0.55f to 0.15f, 0.8f to 0.35f, 0.35f to 0.5f, 0.65f to 0.6f, 0.2f to 0.8f, 0.5f to 0.85f, 0.85f to 0.8f)
                .forEach { (x, y) -> drawCircle(color, w * 0.06f, Offset(x * w, y * w)) }
        }
        "local" -> {
            drawCircle(color, w * 0.38f, c, style = Stroke(w * 0.07f, pathEffect = androidx.compose.ui.graphics.PathEffect.dashPathEffect(floatArrayOf(w * 0.12f, w * 0.08f))))
            drawCircle(color, w * 0.1f, c)
        }
        "heal" -> {
            drawRoundRect(color, Offset(w * 0.05f, w * 0.32f), Size(w * 0.9f, w * 0.36f), androidx.compose.ui.geometry.CornerRadius(w * 0.18f), style = s)
            line(0.5f, 0.38f, 0.5f, 0.62f); line(0.38f, 0.5f, 0.62f, 0.5f)
        }
        "film" -> {
            drawRect(color, Offset(w * 0.15f, w * 0.05f), Size(w * 0.7f, w * 0.9f), style = s)
            for (i in 0 until 4) {
                val y = w * (0.13f + i * 0.21f)
                drawRect(color, Offset(w * 0.2f, y), Size(w * 0.08f, w * 0.08f))
                drawRect(color, Offset(w * 0.72f, y), Size(w * 0.08f, w * 0.08f))
            }
        }
        "toning" -> {
            drawCircle(color, w * 0.4f, c, style = s)
            drawArc(color, 90f, 180f, true, Offset(w * 0.1f, w * 0.1f), Size(w * 0.8f, w * 0.8f))
        }
        "solarize" -> {
            drawCircle(color, w * 0.4f, c, style = s)
            val p = Path().apply {
                moveTo(w * 0.15f, w * 0.65f)
                cubicTo(w * 0.35f, w * 0.1f, w * 0.65f, w * 0.1f, w * 0.85f, w * 0.65f)
            }
            drawPath(p, color, style = s)
        }
        "advanced" -> {
            for ((i, x) in listOf(0.3f, 0.65f, 0.45f).withIndex()) {
                val y = 0.22f + i * 0.28f
                line(0.08f, y, 0.92f, y)
                drawCircle(color, w * 0.08f, Offset(x * w, y * w))
            }
        }
        "eye", "eye-off" -> {
            val p = Path().apply {
                moveTo(w * 0.05f, w * 0.5f)
                quadraticTo(w * 0.5f, w * 0.05f, w * 0.95f, w * 0.5f)
                quadraticTo(w * 0.5f, w * 0.95f, w * 0.05f, w * 0.5f)
            }
            drawPath(p, color, style = s)
            drawCircle(color, w * 0.12f, c)
            if (name == "eye-off") line(0.1f, 0.9f, 0.9f, 0.1f)
        }
        "bin" -> {
            line(0.15f, 0.2f, 0.85f, 0.2f); line(0.4f, 0.08f, 0.6f, 0.08f)
            drawRect(color, Offset(w * 0.22f, w * 0.25f), Size(w * 0.56f, w * 0.68f), style = s)
            line(0.42f, 0.38f, 0.42f, 0.8f); line(0.58f, 0.38f, 0.58f, 0.8f)
        }
        else -> drawCircle(color, w * 0.35f, c, style = s)
    }
}

/** The Film module (§5046): the looks, built in and imported, the
 *  chosen one's strength, a LUT imported, a look exported as a `.cube`. */
@Composable
internal fun FilmPanel(looks: List<FilmLook>, film: FilmState?, model: EditorModel) {
    val pick = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.OpenDocument(),
    ) { uri -> uri?.let(model::importLut) }
    val save = androidx.activity.compose.rememberLauncherForActivityResult(
        androidx.activity.result.contract.ActivityResultContracts.CreateDocument("application/octet-stream"),
    ) { uri -> val name = film?.look; if (uri != null && name != null) model.exportCube(name, uri) }
    val look = film?.look
    val strength = film?.strength ?: 1f
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Strength", Modifier.weight(1f), color = if (look != null) Color.LightGray else Color.DarkGray, style = MaterialTheme.typography.bodySmall)
        Text("%.0f %%".format(strength * 100), color = Color.LightGray, style = MaterialTheme.typography.bodySmall)
    }
    Slider(
        value = strength,
        onValueChange = { model.previewFilm(look, Math.round(it * 100) / 100f) },
        onValueChangeFinished = { model.setFilm(look, film?.strength ?: 1f) },
        enabled = look != null,
        modifier = Modifier.systemGestureExclusion(),
    )
    Row {
        TextButton(onClick = { pick.launch(arrayOf("*/*")) }) { Text("Import .cube") }
        TextButton(onClick = { look?.let { save.launch("$it.cube") } }, enabled = look != null) { Text("Export .cube") }
    }
    val rows = listOf<FilmLook?>(null) + looks
    rows.forEach { l ->
        val on = l?.name == look
        Row(
            Modifier
                .fillMaxWidth()
                .clickable { model.setFilm(l?.name, if (l == null) 1f else strength) }
                .padding(vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(l?.name ?: "None", color = if (on) Amber else Color.White, style = MaterialTheme.typography.bodyMedium)
                l?.description?.takeIf { it.isNotBlank() }?.let {
                    Text(it, color = Color.Gray, style = MaterialTheme.typography.bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            if (l?.imported == true) {
                Text("imported", Modifier.padding(horizontal = 6.dp), color = Color.Gray, style = MaterialTheme.typography.labelSmall)
                TextButton(onClick = { model.deleteLook(l.name) }) { Text("✕", color = Color(0xFFE57373)) }
            }
        }
    }
}

/** Unused space, for a row padded to its width. */
@Composable
internal fun Gap(width: Dp) = Spacer(Modifier.width(width))
