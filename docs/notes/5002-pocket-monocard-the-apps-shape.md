# §5002. Pocket Monocard: the app's shape

2026-12-14. Phase 1 of the Android app after §5001's spike: the first
milestone, a Kotlin/Compose app that opens a DNG, edits it with a few
controls, and exports it, on the engine as it is.

## Two parts

- `crates/android-engine`: a Rust library over greycard-engine with
  `mono`, built as a `cdylib` for the phone, its API made for Kotlin by
  UniFFI (0.33, proc macros). No engine crate changes for it.
- `android/`: the Gradle project, one app module, Kotlin and Compose,
  `io.github.rollk2.pocketmonocard`, minSdk 31. It calls the library
  through UniFFI's Kotlin and JNA.

`scripts/android.sh` builds the library with cargo-ndk into the app's
`jniLibs`, has UniFFI write the Kotlin from the built library, and runs
Gradle; `install` puts the APK on the phone. Both outputs are
gitignored.

**A workspace of its own.** The library takes greycard-engine with
`mono`. As a member of the root workspace it would turn `mono` on for
every crate of a workspace build, since cargo unifies features across
members, and the stock build and its tests would no longer be stock. So
it is its own workspace, as `fuzz/` is, with a copy of the root's
rawler patch, and its own `target/`. The root's `cargo test` and clippy
never see it, and the layering test's `cargo metadata` does not either.

**The symbols stay.** UniFFI's generator reads the API from metadata
symbols in the built library, so the crate's release profile strips the
debug info only, not the root's `strip = true`.

## The develop

The viewport's shader does not build on Adreno yet (§5003), so the app
shows the CPU finish, at 2048 on the long edge. Two ways to that picture
were timed on the phone (Snapdragon 6 Gen 3) over the three DNGs of §5001:

| Way | At open | Each change |
|---|---|---|
| The reduced develop and the edit's picture (`reduced::develop`, `edited_pictures::make_mono`), as the editor makes an edit's thumbnails | 1.5 to 1.8 s | the same, every time |
| The full develop once (`mono::develop`), then the finish at 2048 (`finish::render` under `mono::preview_settings`) | 1.8 to 2.4 s | 0.3 to 0.7 s |

The second is kept: each change costs a finish alone, and the develop is
the export's own, the profiled denoise included, which the reduced one
skips. A change re-develops only when the develop's steps for the new
edit differ from the kept ones (`stages::stages`, compared whole), the
rule the walk resumes by. Exposure, contrast, and a look's strength
leave the steps alone; the timings held on every change tried.

The export is the same develop, finished at full size under the export
sheet's defaults (JPEG, quality 92, sRGB) and written by
`greycard_render::export::write` with the raw's metadata and the edit in
the XMP.

## The edit

The DNG is never written. The edit is a sidecar of its own in the app's
private folder (`files/edits`), named by a hash of the document's URI,
since a URI is no file name: `Sidecar::starting_at` the frame's start
(`mono::start`, the camera profile and the Ricoh mode), then
`Sidecar::record`, `undo`, `redo`, and `write_to`, the calls that take
a path. The history is the sidecar's, so undo survives a restart.

A slider on the move is shown and not recorded (`Engine::preview`);
letting go records one step (`Engine::set`). A look is put on, moved,
and taken off as Monocard's look panel does it (`looks::apply`,
`set_strength`, `remove`); exposure and contrast are laid over it only
when they move, so a look that names them keeps its own.

The first controls are Exposure (−5 to 5 EV), Contrast (−100 to 100),
and a built-in look with its strength, Monocard's Basic ranges. The rest
of the panel waits for the app to read mono-ui's own control list
(`mono_ui::panel`), so the two never drift.

## Files and folders

- **Open**: the system's document picker. The engine reads the document
  through its descriptor, as `/proc/self/fd/N`; a provider with no real
  file behind it gets a copy in the cache, read and deleted.
- **Export**: written to the cache, then into the shared
  `Pictures/Pocket Monocard` through MediaStore. No storage permission.
- **Folders**: Android has none of the platform folders `dirs` looks
  for, and every store reads `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, and
  `XDG_DATA_HOME` first (§5001), so `Engine::new` sets the three to the
  app's own folders before the engine runs.

## Building it

AGP 9.4 with its own Kotlin, the Compose compiler plugin 2.3.21, Gradle
9.6, JDK from Android Studio. Compose BOM 2026.09.00, the newest whose
Compose compiles against the SDK platform installed (android-37.0;
2026.11 and later want 37.1). JNA 5.19.1 as an AAR, which UniFFI's
Kotlin needs; UniFFI is MPL-2.0 and JNA Apache-2.0, both fit the app's
GPL-3.0-or-later.

UniFFI's Kotlin makes every object `AutoCloseable`, so a method called
`close` collides with it; the engine's is `close_frame`.

## On the phone

Installed with `scripts/android.sh install` and used on R0000024: it
opens developed, Exposure follows the slider, Undo is offered after a
release, the built-in looks are listed. The Hard look changes the
develop's steps (its local contrast), so putting it on develops again:
7.3 s, against 0.3 to 0.7 s for a change that only finishes. The export,
4128x4128 in 2.8 s from the kept develop, lands in Pictures/Pocket
Monocard, and is pixel for pixel the JPEG `monocard export --cpu` makes
of the same DNG under the app's sidecar (9.2 s from cold). The reopen
under the edit was checked by the crate's own test on desktop; on the
phone it waits on a session with the screen unlocked.

A look that changes the develop is the slow case. The reduced develop
would show it in about 1.7 s while the full one runs behind it; that is
the next step for the preview.
