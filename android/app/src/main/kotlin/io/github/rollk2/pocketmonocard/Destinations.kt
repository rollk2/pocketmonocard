// Monocard Pocket: where imported raws and exported JPEGs go (§5021), a
// storage volume (the phone's own, the microSD card) and a folder under
// Pictures/ or DCIM/, written through MediaStore. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Environment
import android.os.storage.StorageManager
import android.provider.MediaStore
import java.io.File

/** A place to write pictures: a MediaStore volume, a root the images'
 *  collection takes (Pictures or DCIM), and a folder under it. */
data class Destination(val volume: String, val root: String, val folder: String) {
    /** MediaStore's RELATIVE_PATH for it, with its trailing slash. */
    val relativePath: String get() = if (folder.isEmpty()) "$root/" else "$root/$folder/"
}

/** A volume a destination can name, as the phone describes it. */
data class Volume(val name: String, val label: String, val removable: Boolean)

/** The volume of a destination is not mounted: the card was taken out. */
class VolumeGone(volume: String) : Exception(
    if (volume == MediaStore.VOLUME_EXTERNAL_PRIMARY) "The phone's storage is not available"
    else "The microSD card is not in the phone (volume $volume): nothing was written",
)

object Destinations {
    /** The two roots MediaStore's images collection writes under. */
    val ROOTS = listOf(Environment.DIRECTORY_PICTURES, Environment.DIRECTORY_DCIM)

    /** Before anything is set: exports where they always went, imports
     *  beside the camera's own folders. */
    val DEFAULT_EXPORTS = Destination(MediaStore.VOLUME_EXTERNAL_PRIMARY, Environment.DIRECTORY_PICTURES, "Monocard Pocket")
    val DEFAULT_IMPORTS = Destination(MediaStore.VOLUME_EXTERNAL_PRIMARY, Environment.DIRECTORY_DCIM, "Monocard Pocket")

    private fun prefs(context: Context) = context.getSharedPreferences("destinations", Context.MODE_PRIVATE)

    fun exports(context: Context) = read(context, "exports", DEFAULT_EXPORTS)
    fun imports(context: Context) = read(context, "imports", DEFAULT_IMPORTS)

    fun setExports(context: Context, d: Destination) = write(context, "exports", d)
    fun setImports(context: Context, d: Destination) = write(context, "imports", d)

    private fun read(context: Context, key: String, default: Destination): Destination {
        val p = prefs(context)
        val volume = p.getString("$key.volume", null) ?: return default
        return Destination(
            volume,
            p.getString("$key.root", default.root)!!.takeIf { it in ROOTS } ?: default.root,
            clean(p.getString("$key.folder", default.folder)!!),
        )
    }

    private fun write(context: Context, key: String, d: Destination) {
        prefs(context).edit()
            .putString("$key.volume", d.volume)
            .putString("$key.root", d.root.takeIf { it in ROOTS } ?: Environment.DIRECTORY_PICTURES)
            .putString("$key.folder", clean(d.folder))
            .apply()
    }

    /** A folder as typed made one MediaStore takes: its parts trimmed,
     *  none empty, none "." or "..", none with a character a file name
     *  cannot hold on a card's FAT. */
    fun clean(folder: String): String = folder
        .split('/')
        .map { part -> part.trim().replace(Regex("[\\\\:*?\"<>|\\x00-\\x1f]"), "_") }
        .filter { it.isNotEmpty() && it != "." && it != ".." }
        .joinToString("/")

    /** The volumes mounted now, the phone's own first, each with the name
     *  the phone gives it ("Internal shared storage", "SD card"). */
    fun volumes(context: Context): List<Volume> {
        val mounted = MediaStore.getExternalVolumeNames(context)
        val storage = context.getSystemService(StorageManager::class.java)
        val labels = storage.storageVolumes.associate { v ->
            (v.mediaStoreVolumeName ?: "") to (v.getDescription(context) to v.isRemovable)
        }
        return mounted
            .filter { it != MediaStore.VOLUME_EXTERNAL }
            .map { name ->
                val (label, removable) = labels[name] ?: (name to (name != MediaStore.VOLUME_EXTERNAL_PRIMARY))
                // A card's label is the one its owner gave it ("2TO"):
                // said to be the card.
                Volume(name, if (removable) "$label (microSD)" else label, removable)
            }
            .sortedBy { it.removable }
    }

    /** How a destination reads to the user: its volume's label and its
     *  path, "SD card › DCIM/GR IV". */
    fun describe(context: Context, d: Destination): String {
        val label = volumes(context).firstOrNull { it.name == d.volume }?.label
            ?: if (d.volume == MediaStore.VOLUME_EXTERNAL_PRIMARY) "Phone" else "Card not in the phone"
        return "$label › ${d.relativePath.trimEnd('/')}"
    }

    /** `file` written to `d` as `name` of type `mime`, through MediaStore
     *  on `d`'s volume: pending while it is written, taken back out if
     *  the copy fails, so a file is there whole or not at all. Throws
     *  [VolumeGone] where the volume is not mounted: nothing is written
     *  anywhere else in its place. */
    fun write(context: Context, d: Destination, file: File, name: String, mime: String): Uri {
        if (d.volume !in MediaStore.getExternalVolumeNames(context)) throw VolumeGone(d.volume)
        val resolver = context.contentResolver
        val collection = MediaStore.Images.Media.getContentUri(d.volume)
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, name)
            put(MediaStore.Images.Media.MIME_TYPE, mime)
            put(MediaStore.Images.Media.RELATIVE_PATH, d.relativePath)
            put(MediaStore.Images.Media.IS_PENDING, 1)
        }
        val uri = try {
            resolver.insert(collection, values)
        } catch (e: IllegalArgumentException) {
            // The volume went between the check and the insert.
            throw VolumeGone(d.volume)
        } ?: error("the phone's media store refused ${d.relativePath}$name")
        try {
            resolver.openOutputStream(uri)!!.use { out -> file.inputStream().use { it.copyTo(out) } }
            values.clear()
            values.put(MediaStore.Images.Media.IS_PENDING, 0)
            resolver.update(uri, values, null, null)
        } catch (e: Exception) {
            runCatching { resolver.delete(uri, null, null) }
            if (d.volume !in MediaStore.getExternalVolumeNames(context)) throw VolumeGone(d.volume)
            throw e
        }
        return uri
    }
}
