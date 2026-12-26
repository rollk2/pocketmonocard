// Monocard Pocket: the editor's state, and the engine called off the
// main thread. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.app.Application
import android.content.IntentSender
import android.graphics.Bitmap
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.core.content.ContextCompat
import android.os.storage.StorageManager
import android.content.IntentFilter
import android.content.Intent
import android.content.Context
import android.content.BroadcastReceiver
import android.provider.MediaStore
import android.provider.OpenableColumns
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.rollk2.pocketmonocard.engine.CurvePoint
import io.github.rollk2.pocketmonocard.engine.Dirs
import io.github.rollk2.pocketmonocard.engine.Engine
import io.github.rollk2.pocketmonocard.engine.FrameInfo
import io.github.rollk2.pocketmonocard.engine.MaskInfo
import io.github.rollk2.pocketmonocard.engine.ModuleInfo
import io.github.rollk2.pocketmonocard.engine.AppliedInfo
import io.github.rollk2.pocketmonocard.engine.Borders
import io.github.rollk2.pocketmonocard.engine.FilmLook
import io.github.rollk2.pocketmonocard.engine.FilmState
import io.github.rollk2.pocketmonocard.engine.PatchInfo
import io.github.rollk2.pocketmonocard.engine.Picture
import io.github.rollk2.pocketmonocard.engine.Point
import io.github.rollk2.pocketmonocard.engine.RowInfo
import io.github.rollk2.pocketmonocard.engine.Value
import io.github.rollk2.pocketmonocard.engine.ViewPoint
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
    val picture: Bitmap? = null,
    /** False while the picture is the reduced develop's. */
    val exact: Boolean = true,
    /** The loupe's region at 1:1 (§5005), and whether it is the one shown. */
    val loupe: Bitmap? = null,
    val loupeOn: Boolean = false,
    /** The editor's modules, in the tiles' order (§5039). */
    val panels: List<ModuleInfo> = emptyList(),
    /** The module open full screen, none at rest. */
    val openModule: String? = null,
    /** The modules that change the picture, in the develop's order. */
    val applied: List<AppliedInfo> = emptyList(),
    /** The Film module's looks and the open photo's (§5046). */
    val filmLooks: List<FilmLook> = emptyList(),
    val film: FilmState? = null,
    /** An edit copied (§5043): its file's name and the modules it sets. */
    val copied: Copied? = null,
    /** Modules of that list hidden to compare, the edit kept. */
    val hidden: Set<String> = emptySet(),
    /** A press held on the picture: shown without the module's change. */
    val comparing: Boolean = false,
    val rows: Map<String, List<RowInfo>> = emptyMap(),
    val busy: String? = null,
    /** The gallery on show, not the editor. */
    val inGallery: Boolean = true,
    val entries: List<Entry> = emptyList(),
    /** Photos chosen in the gallery (§5041), by their address. */
    val selected: Set<String> = emptySet(),
    /** A batch over chosen photos at work: what it is at. */
    val batch: String? = null,
    /** JPEGs made for a share, for the share sheet. */
    val share: List<Uri>? = null,
    /** The keys of the entries with an edit of their own. */
    val edited: Set<String> = emptySet(),
    val galleryLoading: Boolean = false,
    /** The entry open in the editor, when it came from the gallery. */
    val current: Entry? = null,
    /** An entry whose JPEG twin asks a choice before the trash. */
    val choosing: Entry? = null,
    /** The system's request to move items to the trash, or back out of
     *  it, to launch. */
    val trash: IntentSender? = null,
    /** The raw going to the trash, and whether its JPEG goes too. */
    val trashing: Pair<Entry, Boolean>? = null,
    /** The last raw moved to the trash, which Undo brings back (§5014). */
    val undoable: Pair<Entry, Boolean>? = null,
    /** The request on its way is a move back out of the trash. */
    val restoring: Boolean = false,
    val message: String? = null,
    val seconds: Double? = null,
    /** The picture is on the GPU view (§5011), not in `picture`; its size
     *  there, centred in the view. */
    val onView: Boolean = false,
    val viewSize: Pair<Int, Int> = 0 to 0,
    /** On the GPU view, the expand canvas to paint round the picture
     *  (§5035): the picture's left, top, right, bottom, then the
     *  canvas's, in view pixels; empty for none. Its grey, 0 to 1. */
    val canvas: List<Float> = emptyList(),
    val canvasLevel: Float = 0f,
    /** The GPU view zoomed past the fitted picture (§5012). */
    val zoomed: Boolean = false,
    /** The MASKS tab on show, the edit's masks, the one chosen and its
     *  controls (§5015). */
    val masksTab: Boolean = false,
    val masks: List<MaskInfo> = emptyList(),
    val maskIndex: Int? = null,
    /** The chosen mask hatched on the view; off, it stays chosen and its
     *  handles and controls work, the effect judged alone (§5036). */
    val maskHatched: Boolean = true,
    /** The HEAL tab on show (§5037): a tap or a stroke on the view makes
     *  a patch of `healMethod`, `healSize` view pixels across. */
    val healTab: Boolean = false,
    val patches: List<PatchInfo> = emptyList(),
    val healMethod: String = "Heal",
    val healSize: Float = 80f,
    /** The FRAME tab on show (§5038): the crop and the whole picture on
     *  the view, left, top, right, bottom each; and the angle on the move,
     *  for the finer grid. */
    val frameTab: Boolean = false,
    val frameBox: List<Float> = emptyList(),
    val straightening: Boolean = false,
    val maskRows: List<RowInfo> = emptyList(),
    /** The brush (§5016): its size in view pixels, softness, flow, and
     *  whether it adds, subtracts or erases. */
    val brushSize: Float = 90f,
    val brushSoft: Float = 0.5f,
    val brushFlow: Float = 1f,
    val brushOp: String = "Add",
)

/** A control moved (`record` false) or let go (`record` true): a value
 *  by its control's id, or the tone curve's points. */
private data class Move(
    val id: String,
    val value: Value?,
    val record: Boolean,
    val points: List<CurvePoint>? = null,
    /** The contrast equalizer's curve by scale (§5018). */
    val values: List<Float>? = null,
    /** The mask the move is on (§5015), none for the global edit. */
    val mask: Int? = null,
    /** A mask's handle dragged: its number and where on the view. */
    val drag: Triple<Int, Float, Float>? = null,
    /** The crop's handle dragged (§5038): its number, and how far on the
     *  view since the drag began. */
    val frame: Triple<Int, Float, Float>? = null,
    /** When the finger made it, for the debug build's timings. */
    val at: Long = android.os.SystemClock.uptimeMillis(),
)

/** The debug build's timings (§5036), in the log under `pmtime`. */
internal object Timing {
    @Volatile var on = false
    fun log(what: String) {
        if (on) android.util.Log.d("pmtime", what)
    }
}

/** Where a control's moves go: the global edit, or a mask's (§5015). */
interface Target {
    fun preview(id: String, value: Value)
    fun set(id: String, value: Value)
    fun previewCurve(points: List<CurvePoint>)
    fun setCurve(points: List<CurvePoint>)
    /** The contrast equalizer's curve by scale (§5018): the global
     *  edit's alone, a mask has none. */
    fun previewScales(values: List<Float>) {}
    fun setScales(values: List<Float>) {}
}

@OptIn(ExperimentalCoroutinesApi::class)
class EditorModel(app: Application) : AndroidViewModel(app) {
    private val _state = MutableStateFlow(EditorState())
    val state: StateFlow<EditorState> = _state.asStateFlow()

    /** One engine call at a time, in order. */
    private val engineThread = Dispatchers.Default.limitedParallelism(1)

    private val moves = Channel<Move>(Channel.UNLIMITED)

    /** The open document, kept readable: the engine's reduced develop
     *  reads the raw again while the frame is open. */
    private var held: ParcelFileDescriptor? = null
    private var copy: File? = null

    /** The MediaStore volume the open raw is on, none for a copy. */
    @Volatile private var heldVolume: String? = null

    /** A card going out (§5021): Android kills a process that keeps a file
     *  of it open, about half a second after it says the card goes. The
     *  open raw's descriptor is let go at once, the frame closed, and the
     *  gallery shown; the edit, saved at every step, stays. */
    private val ejected = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            val path = intent.data?.path ?: return
            val storage = context.getSystemService(StorageManager::class.java)
            val volume = runCatching { storage.getStorageVolume(File(path))?.mediaStoreVolumeName }.getOrNull()
            if (volume == null || volume != heldVolume) return
            val name = _state.value.name ?: "The raw"
            held?.close()
            held = null
            heldVolume = null
            viewModelScope.launch {
                withContext(engineThread) { runCatching { engine.closeFrame() } }
                _state.update {
                    it.copy(
                        inGallery = true,
                        busy = null,
                        message = "The microSD card was taken out: $name closed. Its edit is kept.",
                    )
                }
                loadGallery()
            }
        }
    }

    private val engine: Engine by lazy { Engines.of(app) }

    init {
        ContextCompat.registerReceiver(
            app,
            ejected,
            IntentFilter().apply {
                addAction(Intent.ACTION_MEDIA_EJECT)
                addAction(Intent.ACTION_MEDIA_UNMOUNTED)
                addAction(Intent.ACTION_MEDIA_BAD_REMOVAL)
                addDataScheme("file")
            },
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        viewModelScope.launch {
            val panels = withContext(engineThread) { engine.modules() }
            _state.update { it.copy(panels = panels) }
            launch {
                for (first in paints) {
                    // Points queued meanwhile go together; a begin or an
                    // end is never merged.
                    var event = first
                    while (true) {
                        val more = paints.tryReceive().getOrNull() ?: break
                        if (event is Paint.Through && more is Paint.Through) {
                            event = Paint.Through(event.points + more.points)
                        } else {
                            paint(event)
                            event = more
                        }
                    }
                    paint(event)
                }
            }
            launch {
                for (signal in pinched) {
                    val p = synchronized(this@EditorModel) { pinch.also { pinch = null } } ?: continue
                    val drawn = withContext(engineThread) {
                        runCatching {
                            engine.viewGesture(p.scale, p.focus.first, p.focus.second, p.pan.first, p.pan.second)
                        }.getOrNull()
                    }
                    if (drawn != null) {
                        show(drawn, null, null)
                        if (_state.value.masksTab) withContext(engineThread) { runCatching { masksNow() } }
                    }
                }
            }
            for (first in moves) {
                // Of moves in a row only the last is shown; one let go is
                // always recorded, in order.
                var next = first
                while (true) {
                    val more = moves.tryReceive().getOrNull() ?: break
                    if (!next.record && !more.record) {
                        next = more
                    } else {
                        run(next)
                        next = more
                    }
                }
                run(next)
            }
        }
    }

    private suspend fun run(move: Move) {
        val result = withContext(engineThread) {
            runCatching {
                val points = move.points
                val mask = move.mask
                val frame = move.frame
                if (frame != null) {
                    if (!move.record) previews++
                    val (h, dx, dy) = frame
                    val p = engine.dragFrame(h, dx, dy, move.record)
                    if (move.record) Triple(p, engine.info(), rowsNow()) else Triple(p, null, null)
                } else if (mask != null) {
                    val i = mask.toUInt()
                    if (!move.record) previews++
                    val p = when {
                        move.drag != null -> {
                            val (h, x, y) = move.drag
                            engine.dragMask(i, h.toUInt(), x, y, move.record)
                        }
                        points != null -> engine.setMaskCurve(i, points, move.record)
                        else -> engine.setMaskValue(i, move.id, move.value!!, move.record)
                    }
                    masksNow()
                    Triple(p, if (move.record) engine.info() else null, null)
                } else if (move.record) {
                    val values = move.values
                    val p = when {
                        values != null -> engine.setScales(values)
                        points != null -> engine.setCurve(points)
                        else -> engine.setValue(move.id, move.value!!)
                    }
                    Triple(p, engine.info(), rowsNow())
                } else {
                    previews++
                    val values = move.values
                    val p = when {
                        values != null -> engine.previewScales(values)
                        points != null -> engine.previewCurve(points)
                        else -> engine.previewValue(move.id, move.value!!)
                    }
                    Triple(p, null, null)
                }
            }
        }
        result.fold(
            { (p, info, rows) ->
                show(p, info, rows)
                Timing.log(
                    "move ${move.id} record=${move.record} shown after ${android.os.SystemClock.uptimeMillis() - move.at} ms," +
                        " engine ${(p.seconds * 1000).toInt()} ms, exact=${p.exact} gpu=${p.onView}",
                )
                if (move.record && !p.exact) full()
            },
            { e -> _state.update { it.copy(message = e.message) } },
        )
    }

    /** The masks and the chosen one's controls read again, on the
     *  engine's thread, into the state. */
    private fun masksNow() {
        val masks = engine.masks()
        val index = _state.value.maskIndex?.takeIf { it < masks.size }
        val rows = index?.let { engine.maskRows(it.toUInt()) } ?: emptyList()
        _state.update { it.copy(masks = masks, maskIndex = index, maskRows = rows) }
    }

    /** The global edit's controls. */
    val global = object : Target {
        override fun preview(id: String, value: Value) = this@EditorModel.preview(id, value)
        override fun set(id: String, value: Value) = this@EditorModel.set(id, value)
        override fun previewCurve(points: List<CurvePoint>) = this@EditorModel.previewCurve(points)
        override fun setCurve(points: List<CurvePoint>) = this@EditorModel.setCurve(points)
        override fun previewScales(values: List<Float>) {
            moves.trySend(Move("eq.scales", null, record = false, values = values))
        }
        override fun setScales(values: List<Float>) {
            moves.trySend(Move("eq.scales", null, record = true, values = values))
        }
    }

    /** Mask `index`'s controls. */
    fun maskTarget(index: Int) = object : Target {
        override fun preview(id: String, value: Value) { moves.trySend(Move(id, value, false, mask = index)) }
        override fun set(id: String, value: Value) { moves.trySend(Move(id, value, true, mask = index)) }
        override fun previewCurve(points: List<CurvePoint>) {
            moves.trySend(Move("mask.curve", null, false, points = points, mask = index))
        }
        override fun setCurve(points: List<CurvePoint>) {
            moves.trySend(Move("mask.curve", null, true, points = points, mask = index))
        }
    }

    /** A handle of mask `index` dragged to `(x, y)` on the view; recorded
     *  when the finger lifts. */
    fun dragMask(index: Int, handle: Int, x: Float, y: Float, record: Boolean) {
        moves.trySend(Move("drag", null, record, mask = index, drag = Triple(handle, x, y)))
    }

    /** A brush stroke's events, in order: begun at a point, carried on
     *  through points, ended. Consecutive points are sent together, none
     *  dropped, so a stroke keeps its every turn (§5016). */
    private sealed interface Paint {
        data class Begin(val mask: Int, val x: Float, val y: Float) : Paint
        data class Through(val points: List<ViewPoint>) : Paint
        data object End : Paint
    }
    private val paints = Channel<Paint>(Channel.UNLIMITED)

    fun beginStroke(mask: Int, x: Float, y: Float) { paints.trySend(Paint.Begin(mask, x, y)) }
    fun strokeTo(x: Float, y: Float) { paints.trySend(Paint.Through(listOf(ViewPoint(x, y)))) }
    fun endStroke() { paints.trySend(Paint.End) }

    fun brush(size: Float? = null, soft: Float? = null, flow: Float? = null, op: String? = null) {
        _state.update {
            it.copy(
                brushSize = size ?: it.brushSize,
                brushSoft = soft ?: it.brushSoft,
                brushFlow = flow ?: it.brushFlow,
                brushOp = op ?: it.brushOp,
            )
        }
    }

    private suspend fun paint(event: Paint) {
        val s = _state.value
        val result = withContext(engineThread) {
            runCatching {
                when (event) {
                    is Paint.Begin -> engine.beginStroke(
                        event.mask.toUInt(), s.brushOp, s.brushSize / 2f, s.brushSoft, s.brushFlow, event.x, event.y,
                    ) to null
                    is Paint.Through -> engine.extendStroke(event.points) to null
                    Paint.End -> engine.endStroke() to engine.info()
                }
            }
        }
        result.fold(
            { (p, info) ->
                if (event !is Paint.End) previews++
                show(p, info, null)
                if (event is Paint.End && !p.exact) full()
            },
            { e -> _state.update { it.copy(message = e.message) } },
        )
    }

    /** The MASKS tab shown or left: the chosen mask hatched on the view
     *  while it is. */
    fun masksTab(on: Boolean) {
        if (on == _state.value.masksTab && !on) return
        _state.update { it.copy(masksTab = on) }
        viewModelScope.launch {
            val p = withContext(engineThread) {
                runCatching {
                    masksNow()
                    val index = _state.value.maskIndex?.takeIf { _state.value.maskHatched }
                    engine.showMask(if (on && index != null) index.toUInt() else null)
                }.getOrNull()
            }
            if (p != null) show(p, null, null)
        }
    }

    fun chooseMask(index: Int?) {
        _state.update { it.copy(maskIndex = index) }
        viewModelScope.launch {
            val p = withContext(engineThread) {
                runCatching {
                    masksNow()
                    engine.showMask(index?.takeIf { _state.value.maskHatched }?.toUInt())
                }.getOrNull()
            }
            if (p != null) show(p, null, null)
        }
    }

    /** Module `name` opened full screen (§5039): what ✗ takes back to
     *  and a held press compares with is the edit now; its tool on the
     *  picture, for the crop, the masks and the repairs. */
    fun openModule(name: String) {
        val kind = _state.value.panels.firstOrNull { it.name == name }?.kind ?: return
        _state.update { it.copy(openModule = name, comparing = false) }
        viewModelScope.launch { withContext(engineThread) { runCatching { engine.moduleBegin(name) } } }
        masksTab(kind == "local")
        healTab(kind == "heal")
        frameTab(kind == "crop")
        if (kind == "film") loadFilm()
    }

    /** The looks and the open photo's look read again. */
    private fun loadFilm() {
        viewModelScope.launch {
            val got = withContext(engineThread) { runCatching { engine.filmLooks() to engine.film() } }
            got.getOrNull()?.let { (looks, film) -> _state.update { it.copy(filmLooks = looks, film = film) } }
        }
    }

    private var filmNext: FilmState? = null
    private var filmBusy = false

    /** A look chosen, or its strength let go: one step (§5046). */
    fun setFilm(look: String?, strength: Float) {
        filmNext = null
        _state.update { it.copy(film = FilmState(look, strength)) }
        step(then = ::full) { engine.setFilm(look, strength, true) }
    }

    /** The strength on the move: the newest drawn, nothing recorded. */
    fun previewFilm(look: String?, strength: Float) {
        _state.update { it.copy(film = FilmState(look, strength)) }
        filmNext = FilmState(look, strength)
        if (filmBusy) return
        filmBusy = true
        viewModelScope.launch {
            while (true) {
                val n = filmNext ?: break
                filmNext = null
                val p = withContext(engineThread) { runCatching { engine.setFilm(n.look, n.strength, false) } }
                p.getOrNull()?.let { show(it, null, null) }
            }
            filmBusy = false
        }
    }

    /** A `.cube` or HaldCLUT chosen, kept as a look under its file's name. */
    fun importLut(uri: Uri) {
        val app = getApplication<Application>()
        viewModelScope.launch {
            val note = withContext(engineThread) {
                runCatching {
                    val name = displayName(uri)?.replace('/', '_') ?: "Imported.cube"
                    val dir = File(app.cacheDir, "lut").apply { deleteRecursively(); mkdirs() }
                    val file = File(dir, name)
                    app.contentResolver.openInputStream(uri)!!.use { i -> file.outputStream().use { i.copyTo(it) } }
                    try { engine.importLut(file.path) } finally { dir.deleteRecursively() }
                }
            }
            _state.update { it.copy(message = note.fold({ n -> n }, { e -> "Cannot import: ${e.message}" })) }
            loadFilm()
        }
    }

    /** Look `name` written as a `.cube` to `uri`. */
    fun exportCube(name: String, uri: Uri) {
        val app = getApplication<Application>()
        viewModelScope.launch {
            val done = withContext(engineThread) {
                runCatching {
                    val file = File(app.cacheDir, "look.cube").apply { delete() }
                    try {
                        engine.exportCube(name, file.path)
                        app.contentResolver.openOutputStream(uri, "wt")!!.use { o -> file.inputStream().use { it.copyTo(o) } }
                    } finally { file.delete() }
                }
            }
            _state.update { it.copy(message = done.fold({ "$name written as a .cube" }, { e -> "Cannot export: ${e.message}" })) }
        }
    }

    /** Imported look `name` deleted. */
    fun deleteLook(name: String) {
        viewModelScope.launch {
            val done = withContext(engineThread) { runCatching { engine.deleteLook(name) } }
            _state.update { it.copy(message = done.fold({ "$name deleted" }, { e -> "Cannot delete: ${e.message}" })) }
            loadFilm()
        }
    }

    /** The open module closed: kept as one step, or taken back. */
    fun closeModule(keep: Boolean) {
        if (_state.value.openModule == null) return
        masksTab(false)
        healTab(false)
        frameTab(false)
        _state.update { it.copy(openModule = null, comparing = false) }
        step(then = ::full) { engine.moduleDone(keep) }
    }

    /** A press held on the picture: without the module's change. */
    fun compare(on: Boolean) {
        if (_state.value.comparing == on) return
        _state.update { it.copy(comparing = on) }
        viewModelScope.launch {
            val p = withContext(engineThread) { runCatching { engine.moduleCompare(on) }.getOrNull() }
            p?.let { show(it, null, null) }
        }
    }

    /** The modules applied read again, nothing hidden. */
    /** The open photo's edit kept to paste on others (§5043). */
    fun copyEdit() {
        viewModelScope.launch {
            val got = withContext(engineThread) {
                runCatching { Copied(_state.value.name ?: "photo", engine.copyEdit(), engine.appliedModules()) }
            }
            _state.update {
                got.fold(
                    { c -> it.copy(copied = c, message = "Edit copied: ${c.modules.size} module${if (c.modules.size == 1) "" else "s"}") },
                    { e -> it.copy(message = "Cannot copy the edit: ${e.message}") },
                )
            }
        }
    }

    /** Modules `names` of the copied edit set on each chosen photo, one
     *  step on each (§5043). */
    fun paste(names: List<String>) {
        val c = _state.value.copied ?: return
        viewModelScope.launch {
            val list = chosen()
            val (done, failed) = overChosen("Pasting") { e, _ -> e.uri.toString().takeIf { engine.pasteEdit(c.edit, names) } }
            val changed = done.filterNotNull()
            _state.update {
                it.copy(
                    selected = emptySet(),
                    edited = it.edited + changed,
                    message = "Pasted on ${changed.size} of ${list.size}" +
                        if (failed.isEmpty()) "" else "; failed: " + failed.joinToString("; "),
                )
            }
        }
    }

    fun loadApplied() {
        viewModelScope.launch {
            val list = withContext(engineThread) { runCatching { engine.appliedModules() }.getOrDefault(emptyList()) }
            _state.update { it.copy(applied = list) }
        }
    }

    /** Module `name` hidden to compare, or shown again. */
    fun toggleHidden(name: String) {
        val hidden = _state.value.hidden.let { if (name in it) it - name else it + name }
        showHidden(hidden)
    }

    /** Nothing hidden any more: the picture as it is. */
    fun unhideAll() {
        if (_state.value.hidden.isNotEmpty()) showHidden(emptySet())
    }

    private fun showHidden(hidden: Set<String>) {
        _state.update { it.copy(hidden = hidden) }
        viewModelScope.launch {
            val p = withContext(engineThread) { runCatching { engine.hideModules(hidden.toList()) }.getOrNull() }
            p?.let { show(it, null, null) }
        }
    }

    /** Module `name` taken off the picture: one step. */
    fun removeModule(name: String) {
        _state.update { it.copy(hidden = it.hidden - name) }
        step(then = ::full) { engine.removeModule(name) }
        loadApplied()
    }

    /** The FRAME tab shown or left (§5038): shown, the view draws the
     *  whole picture and the crop goes over it. */
    fun frameTab(on: Boolean) {
        if (on == _state.value.frameTab) return
        _state.update { it.copy(frameTab = on, frameBox = emptyList()) }
        viewModelScope.launch {
            val p = withContext(engineThread) { runCatching { engine.frameTab(on) }.getOrNull() }
            p?.let { show(it, null, null) }
        }
    }

    fun dragFrame(handle: Int, dx: Float, dy: Float, record: Boolean) {
        moves.trySend(Move("frame", null, record, frame = Triple(handle, dx, dy)))
    }

    fun resetFrame() = step(then = ::full) { engine.resetFrame() }

    fun swapFrame() = step(then = ::full) { engine.swapFrame() }

    fun straightening(on: Boolean) {
        if (_state.value.straightening != on) _state.update { it.copy(straightening = on) }
    }

    private fun frameBoxNow() {
        val box = engine.frameBox()
        _state.update { it.copy(frameBox = box) }
    }

    /** The HEAL tab shown or left (§5037). */
    fun healTab(on: Boolean) {
        _state.update { it.copy(healTab = on) }
        if (on) viewModelScope.launch { withContext(engineThread) { runCatching { patchesNow() } } }
    }

    fun healMethod(method: String) = _state.update { it.copy(healMethod = method) }

    fun healSize(size: Float) = _state.update { it.copy(healSize = size) }

    /** A patch along `points` of the view, one for a spot, recorded as a
     *  step; the full develop, which chooses its source, after. */
    fun addPatch(points: List<Pair<Float, Float>>) {
        val s = _state.value
        step(then = ::full) {
            engine.addPatch(s.healMethod, points.map { ViewPoint(it.first, it.second) }, s.healSize / 2f)
        }
    }

    fun deletePatch(index: Int) = step(then = ::full) { engine.deletePatch(index.toUInt()) }

    /** The patches on the view read again, on the engine's thread. */
    private fun patchesNow() {
        val patches = engine.patches()
        _state.update { it.copy(patches = patches) }
    }

    /** The chosen mask's hatching shown or hidden, the mask kept chosen. */
    fun hatchMask(on: Boolean) {
        _state.update { it.copy(maskHatched = on) }
        viewModelScope.launch {
            val p = withContext(engineThread) {
                runCatching {
                    val index = _state.value.maskIndex?.takeIf { on && _state.value.masksTab }
                    engine.showMask(index?.toUInt())
                }.getOrNull()
            }
            if (p != null) show(p, null, null)
        }
    }

    fun addMask(kind: String) {
        viewModelScope.launch {
            val p = withContext(engineThread) {
                runCatching {
                    val index = engine.addMask(kind).toInt()
                    _state.update { it.copy(maskIndex = index) }
                    if (!_state.value.maskHatched) engine.showMask(null)
                    masksNow()
                    engine.quickPicture() to engine.info()
                }
            }
            p.fold(
                { (picture, info) ->
                    show(picture, info, null)
                    if (!picture.exact) full()
                },
                { e -> _state.update { it.copy(message = e.message) } },
            )
        }
    }

    fun deleteMask(index: Int) {
        viewModelScope.launch {
            val p = withContext(engineThread) {
                runCatching {
                    val picture = engine.deleteMask(index.toUInt())
                    _state.update { it.copy(maskIndex = null) }
                    masksNow()
                    picture to engine.info()
                }
            }
            p.getOrNull()?.let { (picture, info) ->
                show(picture, info, null)
                if (!picture.exact) full()
            }
        }
    }

    private fun rowsNow(): Map<String, List<RowInfo>> =
        _state.value.panels.ifEmpty { engine.modules() }.associate { it.name to engine.rows(it.name) }

    /** The gallery read again from the phone's media. */
    fun loadGallery() {
        val app = getApplication<Application>()
        val asked = android.os.SystemClock.uptimeMillis()
        _state.update { it.copy(galleryLoading = true) }
        viewModelScope.launch {
            val listed = withContext(Dispatchers.IO) {
                runCatching {
                    val entries = Raws.list(app)
                    entries to entries.map { it.uri.toString() }.filter { engine.hasEdit(it) }.toSet()
                }
            }
            listed.fold(
                { (entries, edited) ->
                    _state.update { it.copy(entries = entries, edited = edited, galleryLoading = false) }
                    Timing.log("gallery listed ${entries.size} raws in ${android.os.SystemClock.uptimeMillis() - asked} ms")
                },
                { e -> _state.update { it.copy(galleryLoading = false, message = "Cannot read the gallery: ${e.message}") } },
            )
        }
    }

    /** A raw picked from the files, not the gallery. */
    /** A photo chosen in the gallery, or let go. */
    fun select(entry: Entry) {
        val key = entry.uri.toString()
        _state.update { it.copy(selected = if (key in it.selected) it.selected - key else it.selected + key) }
    }

    fun clearSelection() = _state.update { it.copy(selected = emptySet()) }

    /** The chosen photos, in the gallery's order. */
    private fun chosen(): List<Entry> = _state.value.let { s -> s.entries.filter { it.uri.toString() in s.selected } }

    /** Each chosen photo opened in turn and `each` done to it, the
     *  frame let go after; what `each` answers, of those that worked. */
    private suspend fun <T> overChosen(verb: String, each: (Entry, Int) -> T): Pair<List<T>, List<String>> {
        val app = getApplication<Application>()
        val list = chosen()
        val done = mutableListOf<T>()
        val failed = mutableListOf<String>()
        _state.update { it.copy(current = null, info = null, picture = null, onView = false) }
        withContext(engineThread) {
            for ((i, e) in list.withIndex()) {
                _state.update { it.copy(batch = "$verb ${i + 1} of ${list.size}: ${e.name}") }
                runCatching {
                    openUri(app, e.uri, e.name)
                    each(e, i)
                }.fold({ done += it }, { failed += "${e.name}: ${it.message}" })
            }
            runCatching { engine.closeFrame() }
            release()
        }
        _state.update { it.copy(batch = null) }
        return done to failed
    }

    /** The chosen photos exported as JPEGs under their edits and handed
     *  to the share sheet (§5041); with `borders`, those in place of the
     *  edits' own, the edits left as they are (§5042). */
    fun share(borders: Borders? = null) {
        val app = getApplication<Application>()
        val dir = File(app.cacheDir, "share").apply { deleteRecursively(); mkdirs() }
        viewModelScope.launch {
            val (files, failed) = overChosen("Exporting") { e, _ ->
                val out = File(dir, e.name.substringBeforeLast('.') + "-pm.jpg")
                engine.exportShared(out.path, borders)
                out
            }
            val uris = files.map { androidx.core.content.FileProvider.getUriForFile(app, "${app.packageName}.share", it) }
            _state.update {
                it.copy(
                    share = uris.takeIf { u -> u.isNotEmpty() },
                    selected = emptySet(),
                    message = failed.takeIf { f -> f.isNotEmpty() }?.joinToString("\n", prefix = "Not exported: "),
                )
            }
        }
    }

    /** The ratios the borders take, for the share's borders. */
    fun borderRatios() = engine.borderRatios()

    /** The share sheet was shown. */
    fun shared() = _state.update { it.copy(share = null) }

    fun openPicked(uri: Uri) {
        _state.update { it.copy(current = null) }
        open(uri)
    }

    fun openEntry(entry: Entry) {
        _state.update { it.copy(current = entry) }
        open(entry.uri)
    }

    fun toGallery() {
        _state.update { it.copy(inGallery = true, edited = it.edited + listOfNotNull(it.current?.uri?.toString())) }
        loadGallery()
    }

    /** Ask for `entry` to go to the trash: the choice of its JPEG first
     *  where it has one, then the system's own confirmation. */
    fun askTrash(entry: Entry) {
        if (entry.twin != null) {
            _state.update { it.copy(choosing = entry) }
        } else {
            trash(entry, withTwin = false)
        }
    }

    fun cancelTrash() = _state.update { it.copy(choosing = null) }

    fun trash(entry: Entry, withTwin: Boolean) {
        val app = getApplication<Application>()
        val request = runCatching { Raws.trashRequest(app, entry, withTwin) }
        _state.update {
            it.copy(
                choosing = entry,
                trashing = entry to withTwin,
                restoring = false,
                trash = request.getOrNull(),
                message = request.exceptionOrNull()?.message,
            )
        }
    }

    /** The last raw moved to the trash brought back, its JPEG with it
     *  where it went too, after Android's own confirmation. Its edit was
     *  kept, so it comes back as it was. */
    fun untrash() {
        val (entry, withTwin) = _state.value.undoable ?: return
        val app = getApplication<Application>()
        val request = runCatching { Raws.trashRequest(app, entry, withTwin, trashed = false) }
        _state.update {
            it.copy(restoring = true, trash = request.getOrNull(), message = request.exceptionOrNull()?.message)
        }
    }

    /** The previous (`by` -1) or next (`by` 1) raw of the gallery. */
    /** The system's answer. A move to the trash allowed: the entry gone
     *  from the gallery and the editor on to the next raw, or back to the
     *  gallery after the last; its edit kept, so Undo brings it back as it
     *  was (§5014). A move back out allowed: the gallery read again. */
    fun trashed(done: Boolean) {
        val s0 = _state.value
        val trashing = s0.trashing
        _state.update { it.copy(trash = null, choosing = null, trashing = null) }
        if (s0.restoring) {
            _state.update { it.copy(restoring = false) }
            if (done) {
                val name = s0.undoable?.first?.name
                _state.update { it.copy(undoable = null, message = "$name brought back") }
                loadGallery()
            }
            return
        }
        if (!done || trashing == null) return
        val entry = trashing.first
        val note = "${entry.name} moved to the trash"
        val left = s0.entries.filterNot { it.uri == entry.uri }
        _state.update { it.copy(entries = left, undoable = trashing, message = note) }
        // The open raw gone: back to the gallery, which is where photos
        // change (§5036).
        if (!s0.inGallery && s0.current?.uri == entry.uri) {
            _state.update { it.copy(inGallery = true, current = null) }
        }
    }

    fun open(uri: Uri) {
        val app = getApplication<Application>()
        val name = displayName(uri) ?: "photo.dng"
        _state.update {
            it.copy(busy = "Developing $name", message = null, undoable = null, inGallery = false, picture = null, info = null)
        }
        val asked = android.os.SystemClock.uptimeMillis()
        viewModelScope.launch {
            val result = withContext(engineThread) {
                runCatching {
                    val info = openUri(app, uri, name)
                    Timing.log("open: $name read in ${android.os.SystemClock.uptimeMillis() - asked} ms")
                    Triple(engine.quickPicture(), info, rowsNow())
                }
            }
            result.fold(
                { (p, info, rows) ->
                    _state.update { it.copy(name = name) }
                    show(p, info, rows)
                    Timing.log("open: first picture after ${android.os.SystemClock.uptimeMillis() - asked} ms, exact=${p.exact} gpu=${p.onView}")
                    if (!p.exact) full()
                },
                { e -> _state.update { it.copy(busy = null, message = "Cannot open $name: ${e.message}") } },
            )
        }
    }

    /** The engine reads the document through its file descriptor, held
     *  open while the frame is; a provider that hands out no real file
     *  gets a copy in the cache. */
    private fun openUri(app: Application, uri: Uri, name: String): FrameInfo {
        // The media item's own address keys the edit, whichever way the
        // raw was reached (the gallery's, or the picker's document).
        val key = runCatching { MediaStore.getMediaUri(app, uri) }.getOrNull()?.toString() ?: uri.toString()
        release()
        val fd = app.contentResolver.openFileDescriptor(uri, "r")
        if (fd != null) {
            val opened = runCatching { engine.open("/proc/self/fd/${fd.fd}", key, name) }
            if (opened.isSuccess) {
                held = fd
                heldVolume = runCatching {
                    app.contentResolver.query(
                        Uri.parse(key),
                        arrayOf(MediaStore.MediaColumns.VOLUME_NAME),
                        null, null, null,
                    )?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                }.getOrNull()
                return opened.getOrThrow()
            }
            fd.close()
        }
        val file = File(app.cacheDir, "open.dng")
        app.contentResolver.openInputStream(uri)!!.use { input ->
            file.outputStream().use { input.copyTo(it) }
        }
        copy = file
        return engine.open(file.path, key, name)
    }

    private fun release() {
        held?.close()
        held = null
        heldVolume = null
        copy?.delete()
        copy = null
    }

    /** Show control `id` at `value`, a slider still moving. */
    fun preview(id: String, value: Value) {
        moves.trySend(Move(id, value, record = false))
    }

    /** Set control `id` to `value` and record the step. */
    fun set(id: String, value: Value) {
        moves.trySend(Move(id, value, record = true))
    }

    /** Show the tone curve through `points`, a point still moving. */
    fun previewCurve(points: List<CurvePoint>) {
        moves.trySend(Move("curve", null, record = false, points = points))
    }

    /** The tone curve through `points`, recorded as a step. */
    fun setCurve(points: List<CurvePoint>) {
        moves.trySend(Move("curve", null, record = true, points = points))
    }

    /** A pinch and a drag not yet drawn: their product of scales, the
     *  last focus, and the sum of pans. Drawn one at a time, the newest
     *  gathering what came meanwhile. */
    private data class Pinch(val scale: Float, val focus: Pair<Float, Float>, val pan: Pair<Float, Float>)
    private var pinch: Pinch? = null
    private val pinched = Channel<Unit>(Channel.CONFLATED)

    /** A pinch about `focus` (view pixels from its centre) by `scale`,
     *  and a drag by `pan`, on the GPU view (§5012). */
    fun viewGesture(scale: Float, focus: Pair<Float, Float>, pan: Pair<Float, Float>) {
        synchronized(this) {
            val p = pinch
            pinch = if (p == null) {
                Pinch(scale, focus, pan)
            } else {
                Pinch(p.scale * scale, focus, (p.pan.first + pan.first) to (p.pan.second + pan.second))
            }
        }
        pinched.trySend(Unit)
    }

    /** The GPU view back to the fitted picture. */
    fun fitView() {
        viewModelScope.launch {
            val p = withContext(engineThread) { runCatching { engine.fitView() }.getOrNull() }
            if (p != null) show(p, null, null)
        }
    }

    /** The GPU view's window, while its surface is up. */
    private var window = 0L

    /** The SurfaceView's surface came up: the engine's GPU view on it,
     *  and the frame drawn there where its full develop is kept. */
    fun viewUp(surface: android.view.Surface, width: Int, height: Int) {
        viewModelScope.launch {
            val drawn = withContext(engineThread) {
                runCatching {
                    window = NativeWindow.fromSurface(surface)
                    engine.attachView(window.toULong(), width.toUInt(), height.toUInt())
                    engine.drawView()
                }
            }
            drawn.exceptionOrNull()?.let { e -> _state.update { it.copy(message = "No GPU view: ${e.message}") } }
            if (drawn.getOrNull() == true) redrawn()
        }
    }

    fun viewResized(width: Int, height: Int) {
        viewModelScope.launch {
            val drawn = withContext(engineThread) {
                runCatching {
                    engine.resizeView(width.toUInt(), height.toUInt())
                    engine.drawView().also { if (it && _state.value.masksTab) masksNow() }
                }
            }
            if (drawn.getOrNull() == true) redrawn()
        }
    }

    /** The surface going: the engine lets it go before the window is
     *  given back, both before this returns, as Android asks. */
    fun viewDown() {
        kotlinx.coroutines.runBlocking(engineThread) { runCatching { engine.detachView() } }
        if (window != 0L) NativeWindow.release(window)
        window = 0L
        _state.update { it.copy(onView = false) }
    }

    /** After a draw on the view outside a move: its size and state. */
    private fun redrawn() {
        viewModelScope.launch {
            val p = withContext(engineThread) { runCatching { engine.quickPicture() }.getOrNull() }
            if (p != null) show(p, null, null)
        }
    }

    /** The loupe on the point at `x`, `y` of the whole picture. */
    fun loupeAt(x: Float, y: Float) {
        _state.update { it.copy(busy = "Developing at 100%") }
        step { engine.setLoupe(Point(x, y)) }
    }

    /** Back to the whole frame: the reduced develop's picture at once,
     *  then the full develop's. */
    fun fit() {
        step(then = ::full) { engine.setLoupe(null) }
    }

    /** The full develop of the edit as it stands, after a picture of the
     *  reduced one was shown (§5007). Queued behind the engine's work in
     *  hand, as every call is. */
    private fun full() {
        val since = previews
        val asked = android.os.SystemClock.uptimeMillis()
        viewModelScope.launch {
            // Off the engine's thread: the full develop runs on the
            // engine's own worker, and the moves meanwhile go on (§5009).
            val result = withContext(Dispatchers.IO) {
                runCatching { engine.fullPicture()?.let { it to engine.info() } }
            }
            result.fold(
                { landed ->
                    // None when a newer edit passed it, whose own follows;
                    // not shown over a move made since it was asked.
                    if (landed != null && previews == since) show(landed.first, landed.second, null)
                    Timing.log("full develop landed after ${android.os.SystemClock.uptimeMillis() - asked} ms, shown=${landed != null && previews == since}")
                },
                { e -> _state.update { it.copy(message = e.message) } },
            )
        }
    }

    /** How many moves were shown, so a full develop landing after one is
     *  not put over it. */
    @Volatile private var previews = 0

    fun undo() = step(then = ::full) { engine.undo() }

    fun redo() = step(then = ::full) { engine.redo() }

    private fun step(then: (() -> Unit)? = null, call: () -> Picture?) {
        viewModelScope.launch {
            val result = withContext(engineThread) {
                runCatching { call()?.let { Triple(it, engine.info(), rowsNow()) } }
            }
            result.fold(
                {
                    it?.let { (p, info, rows) ->
                        show(p, info, rows)
                        if (!p.exact) then?.invoke()
                        if (_state.value.masksTab) {
                            viewModelScope.launch { withContext(engineThread) { runCatching { masksNow() } } }
                        }
                        // A patch made, undone or taken off is drawn at once,
                        // its source once the full develop has chosen it.
                        if (_state.value.healTab) {
                            viewModelScope.launch { withContext(engineThread) { runCatching { patchesNow() } } }
                        }
                    } ?: _state.update { s -> s.copy(busy = null) }
                },
                { e -> _state.update { it.copy(busy = null, message = e.message) } },
            )
        }
    }

    fun export() {
        val app = getApplication<Application>()
        val base = (_state.value.name ?: "photo").substringBeforeLast('.')
        _state.update { it.copy(busy = "Exporting", message = null) }
        val to = Destinations.exports(app)
        viewModelScope.launch {
            val result = withContext(engineThread) {
                runCatching {
                    // Checked before the develop: a card taken out fails
                    // at once, not after seconds of work.
                    if (to.volume !in MediaStore.getExternalVolumeNames(app)) throw VolumeGone(to.volume)
                    val out = File(app.cacheDir, "export.jpg")
                    try {
                        val made = engine.export(out.path)
                        Destinations.write(app, to, out, "$base-pm.jpg", "image/jpeg")
                        made
                    } finally {
                        out.delete()
                    }
                }
            }
            _state.update {
                it.copy(
                    busy = null,
                    message = result.fold(
                        { m -> "Exported ${m.width}x${m.height} to ${Destinations.describe(app, to)} in %.1f s".format(m.seconds) },
                        { e -> "Export failed: ${e.message}" },
                    ),
                )
            }
        }
    }

    private fun show(p: Picture, info: FrameInfo?, rows: Map<String, List<RowInfo>>?) {
        // A draw on the view may have placed the frame anew (a resize, a
        // zoom, an undo): the masks' handles read again after it.
        if (p.onView && _state.value.masksTab) {
            viewModelScope.launch { withContext(engineThread) { runCatching { masksNow() } } }
        }
        if (p.onView && _state.value.healTab) {
            viewModelScope.launch { withContext(engineThread) { runCatching { patchesNow() } } }
        }
        if (p.onView && _state.value.frameTab) {
            viewModelScope.launch { withContext(engineThread) { runCatching { frameBoxNow() } } }
        }
        if (p.onView) {
            _state.update {
                it.copy(
                    onView = true,
                    viewSize = p.width.toInt() to p.height.toInt(),
                    canvas = p.canvas,
                    canvasLevel = p.canvasLevel,
                    zoomed = p.zoomed,
                    loupeOn = false,
                    exact = p.exact,
                    info = info ?: it.info,
                    rows = rows ?: it.rows,
                    busy = null,
                    seconds = p.seconds,
                )
            }
            return
        }
        val bitmap = Bitmap.createBitmap(p.width.toInt(), p.height.toInt(), Bitmap.Config.ARGB_8888)
        bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(p.rgba))
        _state.update {
            it.copy(
                picture = if (p.loupe) it.picture else bitmap,
                loupe = if (p.loupe) bitmap else it.loupe,
                loupeOn = p.loupe,
                onView = false,
                exact = p.exact,
                info = info ?: it.info,
                rows = rows ?: it.rows,
                busy = null,
                seconds = p.seconds,
            )
        }
    }

    private fun displayName(uri: Uri): String? =
        getApplication<Application>().contentResolver
            .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { c -> if (c.moveToFirst()) c.getString(0) else null }

    override fun onCleared() {
        getApplication<Application>().unregisterReceiver(ejected)
        moves.close()
        // The engine outlives the model; the frame, read through the
        // descriptor let go here, does not.
        runCatching { engine.closeFrame() }
        release()
    }
}

/** The process's one engine: a model made again (the activity recreated
 *  in the same process) takes it rather than make another, which would
 *  set the engine's folders again under the first one's threads. */
object Engines {
    @Volatile private var engine: Engine? = null

    fun of(app: Application): Engine =
        engine ?: synchronized(this) {
            engine ?: Engine(
                Dirs(
                    config = File(app.filesDir, "engine/config").path,
                    cache = File(app.cacheDir, "engine").path,
                    data = File(app.filesDir, "engine/data").path,
                    edits = File(app.filesDir, "edits").path,
                )
            ).also { engine = it }
        }
}

/** An edit copied to paste: whence, as JSON, and its modules. */
data class Copied(val from: String, val edit: String, val modules: List<AppliedInfo>)
