// Monocard Pocket: the window of a SurfaceView for the engine's GPU view
// (§5011), through the two JNI functions of the engine's library.
// GPL-3.0-or-later.
package io.github.rollk2.pocketmonocard

import android.view.Surface

object NativeWindow {
    init {
        System.loadLibrary("android_engine")
    }

    /** The surface's `ANativeWindow`, with a reference to give back
     *  through [release]; 0 where it has none. */
    external fun fromSurface(surface: Surface): Long

    external fun release(window: Long)
}
