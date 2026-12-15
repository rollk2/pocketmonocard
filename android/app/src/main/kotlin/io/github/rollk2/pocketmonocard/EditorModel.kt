// Pocket Monocard: the editor's state, and the engine called off the
// main thread. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.app.Application
import android.content.ContentValues
import android.graphics.Bitmap
import android.net.Uri
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.rollk2.pocketmonocard.engine.Controls
import io.github.rollk2.pocketmonocard.engine.Dirs
import io.github.rollk2.pocketmonocard.engine.Engine
import io.github.rollk2.pocketmonocard.engine.FrameInfo
import io.github.rollk2.pocketmonocard.engine.LookInfo
import io.github.rollk2.pocketmonocard.engine.Picture
import java.io.File
import java.nio.ByteBuffer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

data class EditorState(
    val name: String? = null,
    val info: FrameInfo? = null,
    val controls: Controls? = null,
    val picture: Bitmap? = null,
    val looks: List<LookInfo> = emptyList(),
    val busy: String? = null,
    val message: String? = null,
    val seconds: Double? = null,
)

@OptIn(ExperimentalCoroutinesApi::class)
class EditorModel(app: Application) : AndroidViewModel(app) {
    private val _state = MutableStateFlow(EditorState())
    val state: StateFlow<EditorState> = _state.asStateFlow()

    /** One engine call at a time, in order. */
    private val engineThread = Dispatchers.Default.limitedParallelism(1)

    /** The newest controls asked for, and whether to record them; older
     *  ones not yet run are dropped. */
    private val asked = Channel<Pair<Controls, Boolean>>(Channel.CONFLATED)

    private val engine: Engine by lazy {
        val files = app.filesDir
        Engine(
            Dirs(
                config = File(files, "engine/config").path,
                cache = File(app.cacheDir, "engine").path,
                data = File(files, "engine/data").path,
                edits = File(files, "edits").path,
            )
        )
    }

    init {
        viewModelScope.launch {
            val looks = withContext(engineThread) { engine.looks() }
            _state.update { it.copy(looks = looks) }
            for ((controls, record) in asked) {
                val picture = withContext(engineThread) {
                    runCatching {
                        val p = if (record) engine.set(controls) else engine.preview(controls)
                        p to engine.info()
                    }
                }
                picture.fold(
                    { (p, info) -> show(p, info) },
                    { e -> _state.update { it.copy(message = e.message) } },
                )
            }
        }
    }

    fun open(uri: Uri) {
        val app = getApplication<Application>()
        val name = displayName(uri) ?: "photo.dng"
        _state.update { it.copy(busy = "Developing $name", message = null) }
        viewModelScope.launch {
            val result = withContext(engineThread) {
                runCatching {
                    val info = openUri(app, uri, name)
                    info to engine.picture()
                }
            }
            result.fold(
                { (info, picture) ->
                    _state.update { it.copy(name = name, controls = info.controls) }
                    show(picture, info)
                },
                { e -> _state.update { it.copy(busy = null, message = "Cannot open $name: ${e.message}") } },
            )
        }
    }

    /** The engine reads the document through its file descriptor; a
     *  provider that hands out no real file gets a copy in the cache. */
    private fun openUri(app: Application, uri: Uri, name: String): FrameInfo {
        val key = uri.toString()
        app.contentResolver.openFileDescriptor(uri, "r")?.use { fd ->
            runCatching { return engine.open("/proc/self/fd/${fd.fd}", key, name) }
        }
        val copy = File(app.cacheDir, "open.dng")
        app.contentResolver.openInputStream(uri)!!.use { input ->
            copy.outputStream().use { input.copyTo(it) }
        }
        try {
            return engine.open(copy.path, key, name)
        } finally {
            copy.delete()
        }
    }

    /** Show the frame under `controls`, a slider still moving. */
    fun preview(controls: Controls) {
        _state.update { it.copy(controls = controls) }
        asked.trySend(controls to false)
    }

    /** Record `controls` (the current ones by default) as a step. */
    fun set(controls: Controls? = _state.value.controls) {
        controls ?: return
        _state.update { it.copy(controls = controls) }
        asked.trySend(controls to true)
    }

    fun undo() = step { engine.undo() }

    fun redo() = step { engine.redo() }

    private fun step(call: () -> Picture?) {
        viewModelScope.launch {
            val result = withContext(engineThread) { runCatching { call()?.let { it to engine.info() } } }
            result.getOrNull()?.let { (p, info) ->
                _state.update { it.copy(controls = info.controls) }
                show(p, info)
            }
        }
    }

    fun export() {
        val app = getApplication<Application>()
        val base = (_state.value.name ?: "photo").substringBeforeLast('.')
        _state.update { it.copy(busy = "Exporting", message = null) }
        viewModelScope.launch {
            val result = withContext(engineThread) {
                runCatching {
                    val out = File(app.cacheDir, "export.jpg")
                    val made = engine.export(out.path)
                    publish(app, out, "$base-pm.jpg")
                    out.delete()
                    made
                }
            }
            _state.update {
                it.copy(
                    busy = null,
                    message = result.fold(
                        { m -> "Exported ${m.width}x${m.height} to Pictures/Pocket Monocard in %.1f s".format(m.seconds) },
                        { e -> "Export failed: ${e.message}" },
                    ),
                )
            }
        }
    }

    fun dismissMessage() = _state.update { it.copy(message = null) }

    private fun show(p: Picture, info: FrameInfo) {
        val bitmap = Bitmap.createBitmap(p.width.toInt(), p.height.toInt(), Bitmap.Config.ARGB_8888)
        bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(p.rgba))
        _state.update { it.copy(picture = bitmap, info = info, busy = null, seconds = p.seconds) }
    }

    private fun displayName(uri: Uri): String? =
        getApplication<Application>().contentResolver
            .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { c -> if (c.moveToFirst()) c.getString(0) else null }

    /** The JPEG into the shared Pictures/Pocket Monocard folder. */
    private fun publish(app: Application, file: File, name: String) {
        val resolver = app.contentResolver
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/Pocket Monocard")
            put(MediaStore.Images.Media.IS_PENDING, 1)
        }
        val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
            ?: error("the gallery refused the file")
        resolver.openOutputStream(uri)!!.use { out -> file.inputStream().use { it.copyTo(out) } }
        values.clear()
        values.put(MediaStore.Images.Media.IS_PENDING, 0)
        resolver.update(uri, values, null, null)
    }

    override fun onCleared() {
        asked.close()
    }
}
