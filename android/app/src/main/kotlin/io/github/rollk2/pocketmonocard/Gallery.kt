// Monocard Pocket: the gallery, the phone's monochrome raws newest first,
// to open one or move it to the trash (§5010). GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.app.Application
import android.content.ContentUris
import android.content.IntentSender
import android.graphics.Bitmap
import android.net.Uri
import android.provider.MediaStore
import android.util.LruCache
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.foundation.border
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import io.github.rollk2.pocketmonocard.engine.isMonochrome
import io.github.rollk2.pocketmonocard.engine.thumbnail
import java.nio.ByteBuffer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext

/** A raw of the gallery: its media item, its name, when it was taken,
 *  and the JPEG the camera wrote beside it, where there is one. */
data class Entry(val uri: Uri, val name: String, val taken: Long, val twin: Uri?)

/** The phone's monochrome DNGs, newest first. */
object Raws {
    private val mono = HashMap<String, Boolean>()

    /** Whether a raw is monochrome, kept across starts by its item and
     *  the time it last changed: the header is read once a file. */
    private fun monochrome(app: Application, uri: Uri, modified: Long): Boolean {
        val known = "${uri.lastPathSegment}@$modified"
        mono[known]?.let { return it }
        val prefs = app.getSharedPreferences("monochrome", android.content.Context.MODE_PRIVATE)
        if (prefs.contains(known)) return prefs.getBoolean(known, false).also { mono[known] = it }
        val found = runCatching {
            app.contentResolver.openFileDescriptor(uri, "r")?.use { fd ->
                isMonochrome("/proc/self/fd/${fd.fd}")
            } == true
        }.getOrDefault(false)
        prefs.edit().putBoolean(known, found).apply()
        mono[known] = found
        return found
    }

    fun list(app: Application): List<Entry> {
        val resolver = app.contentResolver
        val images = MediaStore.Images.Media.EXTERNAL_CONTENT_URI
        val columns = arrayOf(
            MediaStore.Images.Media._ID,
            MediaStore.Images.Media.DISPLAY_NAME,
            MediaStore.Images.Media.RELATIVE_PATH,
            MediaStore.Images.Media.DATE_TAKEN,
            MediaStore.Images.Media.DATE_MODIFIED,
            MediaStore.Images.Media.MIME_TYPE,
        )
        data class Row(val uri: Uri, val name: String, val folder: String, val taken: Long, val modified: Long, val mime: String)
        val rows = ArrayList<Row>()
        resolver.query(images, columns, null, null, null)?.use { c ->
            while (c.moveToNext()) {
                val uri = ContentUris.withAppendedId(images, c.getLong(0))
                val taken = if (c.isNull(3)) c.getLong(4) * 1000 else c.getLong(3)
                rows += Row(uri, c.getString(1) ?: "", c.getString(2) ?: "", taken, c.getLong(4), c.getString(5) ?: "")
            }
        }
        val jpegs = rows
            .filter { it.name.endsWith(".jpg", true) || it.name.endsWith(".jpeg", true) }
            .associateBy { it.folder + it.name.substringBeforeLast('.').lowercase() }
        return rows
            .filter { it.mime == "image/x-adobe-dng" || it.name.endsWith(".dng", true) }
            .filter { r -> monochrome(app, r.uri, r.modified) }
            .sortedByDescending { it.taken }
            .map { r -> Entry(r.uri, r.name, r.taken, jpegs[r.folder + r.name.substringBeforeLast('.').lowercase()]?.uri) }
    }

    /** The items a move to the trash takes, or a move back out of it
     *  (`trashed` false): the raw, with its JPEG when asked. */
    fun trashRequest(app: Application, entry: Entry, withTwin: Boolean, trashed: Boolean = true): IntentSender {
        val uris = listOfNotNull(entry.uri, entry.twin.takeIf { withTwin })
        return MediaStore.createTrashRequest(app.contentResolver, uris, trashed).intentSender
    }

    private val thumbs = object : LruCache<Uri, Bitmap>(48 * 1024 * 1024) {
        override fun sizeOf(key: Uri, value: Bitmap) = value.byteCount
    }

    /** Two at a time, so the grid does not take the cores from the editor. */
    private val reading = Semaphore(2)

    /** A raw's thumbnail: from memory, else from the app's cache on
     *  disk, else made from the raw and kept on disk for the next start. */
    /** A thumbnail already in memory, at once. */
    fun cached(uri: Uri): Bitmap? = thumbs.get(uri)

    suspend fun thumb(app: Application, uri: Uri): Bitmap? {
        thumbs.get(uri)?.let { return it }
        return reading.withPermit {
            withContext(Dispatchers.IO) {
                runCatching {
                    val file = java.io.File(app.cacheDir, "thumbs/${uri.lastPathSegment}.jpg")
                    android.graphics.BitmapFactory.decodeFile(file.path) ?: app.contentResolver
                        .openFileDescriptor(uri, "r")?.use { fd ->
                            val p = thumbnail("/proc/self/fd/${fd.fd}", 320u)
                            Bitmap.createBitmap(p.width.toInt(), p.height.toInt(), Bitmap.Config.ARGB_8888)
                                .apply { copyPixelsFromBuffer(ByteBuffer.wrap(p.rgba)) }
                        }?.also { made ->
                            file.parentFile?.mkdirs()
                            file.outputStream().use { made.compress(Bitmap.CompressFormat.JPEG, 85, it) }
                        }
                }.getOrNull()?.also { thumbs.put(uri, it) }
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GalleryGrid(
    entries: List<Entry>,
    edited: Set<String>,
    app: Application,
    scroll: androidx.compose.foundation.lazy.grid.LazyGridState,
    onOpen: (Entry) -> Unit,
    onDelete: (Entry) -> Unit,
    selected: Set<String> = emptySet(),
) {
    LazyVerticalGrid(GridCells.Adaptive(112.dp), Modifier.fillMaxSize(), state = scroll) {
        items(entries, key = { it.uri.toString() }) { entry ->
            // From memory in the first frame, so a tile shown again never
            // flashes empty (§5036).
            val bitmap by produceState(Raws.cached(entry.uri), entry.uri) {
                if (value == null) value = Raws.thumb(app, entry.uri)
            }
            Box(
                Modifier
                    .padding(2.dp)
                    .aspectRatio(1f)
                    .background(Color(0xFF151515))
                    .combinedClickable(onClick = { onOpen(entry) }, onLongClick = { onDelete(entry) }),
            ) {
                bitmap?.let {
                    Image(it.asImageBitmap(), entry.name, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
                }
                if (entry.uri.toString() in selected) {
                    // Chosen (§5041): an amber frame and a tick.
                    Box(Modifier.fillMaxSize().border(3.dp, Amber))
                    Box(
                        Modifier.align(Alignment.BottomEnd).padding(6.dp).size(22.dp).background(Amber, CircleShape),
                        contentAlignment = Alignment.Center,
                    ) { Text("✓", color = Color.Black, style = MaterialTheme.typography.labelMedium) }
                }
                if (entry.uri.toString() in edited) {
                    // Edited here: a dot in the corner.
                    Box(
                        Modifier
                            .align(Alignment.TopEnd)
                            .padding(6.dp)
                            .size(10.dp)
                            .background(MaterialTheme.colorScheme.primary, CircleShape),
                    )
                }
            }
        }
    }
}

/** The question before a move to the trash, where the camera wrote a
 *  JPEG beside the raw: the raw alone, or both. */
@Composable
fun TrashChoice(entry: Entry, onChoose: (withTwin: Boolean) -> Unit, onCancel: () -> Unit) {
    AlertDialog(
        onDismissRequest = onCancel,
        title = { Text("Move to trash") },
        text = { Text("${entry.name} has a JPEG beside it. Android keeps what goes to the trash for 30 days.") },
        confirmButton = {
            Column(horizontalAlignment = Alignment.End) {
                TextButton(onClick = { onChoose(true) }) { Text("DNG and JPEG") }
                TextButton(onClick = { onChoose(false) }) { Text("DNG only") }
                TextButton(onClick = onCancel) { Text("Cancel") }
            }
        },
    )
}
