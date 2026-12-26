// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 rollk2

package io.github.rollk2.pocketmonocard

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import io.github.rollk2.pocketmonocard.engine.BorderRatio
import io.github.rollk2.pocketmonocard.engine.Borders

/** Before a share (§5042): borders for the shared files alone, set as the
 *  Borders module sets them, the edits left as they are. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ShareDialog(count: Int, ratios: List<BorderRatio>, onShare: (Borders?) -> Unit, onCancel: () -> Unit) {
    var add by remember { mutableStateOf(false) }
    var ratio by remember { mutableStateOf(ratios.firstOrNull() ?: BorderRatio("None", 0f)) }
    val sides = remember { mutableStateOf(floatArrayOf(0.05f, 0.05f, 0.05f, 0.05f)) }
    var level by remember { mutableFloatStateOf(1f) }
    AlertDialog(
        onDismissRequest = onCancel,
        title = { Text("Share $count photo${if (count == 1) "" else "s"}") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                Text(
                    "Exported under their edits, as Export makes them.",
                    color = Color.Gray,
                    style = MaterialTheme.typography.bodySmall,
                )
                Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("Add borders", Modifier.weight(1f))
                    Switch(checked = add, onCheckedChange = { add = it })
                }
                if (add) {
                    Text(
                        "On the shared files only, in place of the edits' own.",
                        color = Color.Gray,
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Text("Ratio", Modifier.padding(top = 8.dp), style = MaterialTheme.typography.bodySmall)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        ratios.forEach { r ->
                            FilterChip(selected = r == ratio, onClick = { ratio = r }, label = { Text(r.name) })
                        }
                    }
                    if (ratio.value == 0f) {
                        val names = listOf("All sides", "Top", "Bottom", "Left", "Right")
                        names.forEachIndexed { i, name ->
                            val v = if (i == 0) sides.value.average().toFloat() else sides.value[i - 1]
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(name, Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                                Text("%.1f %%".format(v * 100), style = MaterialTheme.typography.bodySmall)
                            }
                            Slider(
                                value = v,
                                onValueChange = { x ->
                                    val snapped = Math.round(x * 200) / 200f
                                    sides.value = if (i == 0) FloatArray(4) { snapped } else sides.value.copyOf().also { it[i - 1] = snapped }
                                },
                                valueRange = 0f..0.5f,
                            )
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Canvas (black 0, white 100)", Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                        Text("%.0f".format(level * 100), style = MaterialTheme.typography.bodySmall)
                    }
                    Slider(value = level, onValueChange = { level = Math.round(it * 100) / 100f }, valueRange = 0f..1f)
                }
            }
        },
        confirmButton = {
            TextButton(onClick = {
                val s = sides.value
                onShare(
                    if (!add) null
                    else if (ratio.value != 0f) Borders(ratio.value, 0f, 0f, 0f, 0f, level)
                    else Borders(0f, s[0], s[1], s[2], s[3], level),
                )
            }) { Text("Share") }
        },
        dismissButton = { TextButton(onClick = onCancel) { Text("Cancel") } },
    )
}

/** Before a paste (§5043): which modules of the copied edit, all at
 *  first but Crop and Heal, which belong to the photo they were made on. */
@Composable
fun PasteDialog(copied: Copied, count: Int, onPaste: (List<String>) -> Unit, onCancel: () -> Unit) {
    val names = copied.modules.map { it.name }
    var picked by remember { mutableStateOf(names.filter { it != "crop" && it != "heal" }.toSet()) }
    AlertDialog(
        onDismissRequest = onCancel,
        title = { Text("Paste edit on $count photo${if (count == 1) "" else "s"}") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                Text("From ${copied.from}. One undo step on each.", color = Color.Gray, style = MaterialTheme.typography.bodySmall)
                if (names.isEmpty()) Text("The copied edit changes nothing.", Modifier.padding(top = 8.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(checked = picked.size == names.size && names.isNotEmpty(), onCheckedChange = { picked = if (it) names.toSet() else emptySet() })
                    Text("All")
                }
                copied.modules.forEach { m ->
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(checked = m.name in picked, onCheckedChange = { picked = if (it) picked + m.name else picked - m.name })
                        Column {
                            Text(m.title)
                            Text(m.summary, color = Color.Gray, style = MaterialTheme.typography.bodySmall, maxLines = 1)
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onPaste(names.filter { it in picked }) }, enabled = picked.isNotEmpty()) { Text("Paste") }
        },
        dismissButton = { TextButton(onClick = onCancel) { Text("Cancel") } },
    )
}
