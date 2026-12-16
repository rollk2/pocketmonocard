// Monocard Pocket: the import ledger (§5023), every camera photo ever
// imported, never cleared when a photo leaves the phone: what the camera
// screen's delta is read from. GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper
import org.json.JSONArray
import org.json.JSONObject
import java.io.InputStream
import java.io.OutputStream

/** A photo's key in the ledger (§5022): the camera, a hash of its model
 *  and serial number; the file's name; its capture time as the camera
 *  gives it; its size in bytes. The store is not in it: a photo copied
 *  from the camera's memory to its card is the same photo. */
data class PhotoKey(val camera: String, val name: String, val taken: String, val size: Long) {
    companion object {
        fun of(camera: String, p: CameraPhoto) = PhotoKey(camera, p.file, p.taken, p.size)
    }
}

class Ledger private constructor(context: Context) :
    SQLiteOpenHelper(context, FILE, null, 1) {

    companion object {
        /** In the app's databases/, which Auto Backup carries. */
        const val FILE = "imports.db"

        @Volatile private var one: Ledger? = null
        fun of(context: Context): Ledger =
            one ?: synchronized(this) { one ?: Ledger(context.applicationContext).also { one = it } }
    }

    init {
        // Every write in imports.db itself, none waiting in a journal
        // beside it, so Auto Backup carries the whole ledger.
        setWriteAheadLoggingEnabled(false)
    }

    override fun onCreate(db: SQLiteDatabase) {
        db.execSQL(
            """
            CREATE TABLE imported (
                camera TEXT NOT NULL,
                name TEXT NOT NULL,
                taken TEXT NOT NULL,
                size INTEGER NOT NULL,
                store TEXT NOT NULL,
                volume TEXT NOT NULL,
                path TEXT NOT NULL,
                imported_at INTEGER NOT NULL,
                PRIMARY KEY (camera, name, taken, size)
            )
            """.trimIndent(),
        )
    }

    override fun onUpgrade(db: SQLiteDatabase, old: Int, new: Int) {}

    /** The keys of `camera`'s photos ever imported. */
    fun imported(camera: String): Set<PhotoKey> {
        val out = HashSet<PhotoKey>()
        readableDatabase.query(
            "imported", arrayOf("name", "taken", "size"), "camera = ?", arrayOf(camera), null, null, null,
        ).use { c ->
            while (c.moveToNext()) out += PhotoKey(camera, c.getString(0), c.getString(1), c.getLong(2))
        }
        return out
    }

    /** A photo imported to `path` on `volume`, from `store`; a photo
     *  imported again takes the newer row. */
    fun record(key: PhotoKey, store: String, volume: String, path: String, at: Long = System.currentTimeMillis()) {
        writableDatabase.insertWithOnConflict("imported", null, values(key, store, volume, path, at), SQLiteDatabase.CONFLICT_REPLACE)
    }

    private fun values(key: PhotoKey, store: String, volume: String, path: String, at: Long) = ContentValues().apply {
        put("camera", key.camera)
        put("name", key.name)
        put("taken", key.taken)
        put("size", key.size)
        put("store", store)
        put("volume", volume)
        put("path", path)
        put("imported_at", at)
    }

    fun count(): Int = readableDatabase.rawQuery("SELECT COUNT(*) FROM imported", null).use { c ->
        if (c.moveToFirst()) c.getInt(0) else 0
    }

    /** Every row, as JSON, for a file the user keeps. */
    fun export(out: OutputStream) {
        val rows = JSONArray()
        readableDatabase.query("imported", null, null, null, null, null, "imported_at").use { c ->
            while (c.moveToNext()) {
                rows.put(
                    JSONObject()
                        .put("camera", c.getString(c.getColumnIndexOrThrow("camera")))
                        .put("name", c.getString(c.getColumnIndexOrThrow("name")))
                        .put("taken", c.getString(c.getColumnIndexOrThrow("taken")))
                        .put("size", c.getLong(c.getColumnIndexOrThrow("size")))
                        .put("store", c.getString(c.getColumnIndexOrThrow("store")))
                        .put("volume", c.getString(c.getColumnIndexOrThrow("volume")))
                        .put("path", c.getString(c.getColumnIndexOrThrow("path")))
                        .put("importedAt", c.getLong(c.getColumnIndexOrThrow("imported_at"))),
                )
            }
        }
        out.write(JSONObject().put("format", "monocard-pocket-imports").put("version", 1).put("imported", rows).toString(1).toByteArray())
    }

    /** The rows of an exported file added to the ledger; a row already
     *  there kept as it is. The number added. */
    fun import(input: InputStream): Int {
        val o = JSONObject(input.bufferedReader().readText())
        // The app's first name is read too (§5024).
        require(o.optString("format") in setOf("monocard-pocket-imports", "pocket-monocard-imports")) {
            "not a Monocard Pocket imports file"
        }
        val rows = o.getJSONArray("imported")
        var added = 0
        val db = writableDatabase
        db.beginTransaction()
        try {
            for (i in 0 until rows.length()) {
                val r = rows.getJSONObject(i)
                val key = PhotoKey(r.getString("camera"), r.getString("name"), r.getString("taken"), r.getLong("size"))
                val id = db.insertWithOnConflict(
                    "imported", null,
                    values(key, r.optString("store"), r.optString("volume"), r.optString("path"), r.optLong("importedAt")),
                    SQLiteDatabase.CONFLICT_IGNORE,
                )
                if (id != -1L) added++
            }
            db.setTransactionSuccessful()
        } finally {
            db.endTransaction()
        }
        return added
    }
}
