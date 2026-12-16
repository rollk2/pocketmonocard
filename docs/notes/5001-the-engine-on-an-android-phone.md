# §5001. The engine on an Android phone

2026-12-14. Phase 0 of an Android app: a spike with no UI, to learn
whether the engine runs on a phone before anything is built on it.

## What was run

The `monocard` binary (greycard-cli with `mono`), built for
`aarch64-linux-android` and run from `adb shell` on a Sony Xperia 10 VII
(XQ-FE54, Snapdragon 6 Gen 3 / SM6475, Adreno 710, 8 cores, 7.3 GB
seen by the kernel), Android 17, build 72.2.A.2.58.

- Toolchain: Rust stable 1.100.1 (the workspace's minimum is 1.98),
  NDK r30 (30.0.16248370), cargo-ndk 4.1.2, API level 31:
  `cargo ndk -t arm64-v8a -P 31 build --release -p greycard-cli
  --features mono --bin monocard`.
- Vulkan: instance 1.3, device API 1.3.284, Qualcomm's Adreno driver
  0800.79 (build 8064ed5465, 07/03/26, shader compiler E031.47.18.56),
  conformance 1.3.0.8.
- Frames: three GR IV Monochrome DNGs as the phone holds them, read in
  place from `/sdcard/Pictures/GR WORLD/`: R0000024 (ISO 320, the
  camera's 1:1 crop), R0000033 (ISO 20000, so the raw denoise runs),
  R0000327 (ISO 160, 20 % of samples over white, turned).
- Command: `monocard export <dng> out.jpg`, with and without `--cpu`,
  under the default mono edit. `monocard develop` was run once with
  `--preview` and works, but it calls core's ops from its own flags and
  never walks the stage list (architecture §2), so `export` is the
  measure of the engine.

## What compiled as it is

Everything. No line of the workspace changed. The C dependencies
(lcms2, bundled SQLite, bzip2) build with cargo-ndk's NDK clang. The
binary is 42 MB, statically linked but for the system's `libandroid`,
`libdl`, `libm`, and `libc`. Release takes 7 min 49 s from cold on an
M1, and `target/` is 1.1 GB.

What the brief expected to need work did not:

- **ONNX Runtime.** `ort` is `load-dynamic`, so nothing is linked.
  At run time `monocard models` says "the AI features are off: no ONNX
  Runtime of Monocard's own is made for this platform", and an edit that
  asks for a learned model exits 2 with the model named, as on any
  machine without one. No feature or cfg was needed to keep it out.
- **`dirs`.** Every store reads `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, or
  `XDG_DATA_HOME` before `dirs` (settings, models, library, looks,
  profiles, lenses, presets), so the spike sets the three under
  `/data/local/tmp/mc/xdg`. An app will set them to its own folders
  before the first call, or this becomes a flag.
- **greycard-library.** The engine depends on it directly (architecture
  §1), so the export cannot leave it out without a change to the
  engine's structure. It builds and costs nothing at run time here;
  the `notify` watcher is never started by an export.

## Measurements

Wall time from `adb shell`, process start to exit, two runs each; peak
RSS from `VmHWM`. The desktop is an M1 with 8 GB, the same release
build for macOS.

| Frame | Phone, `--cpu` | Phone, GPU lent | Peak RSS (cpu / gpu) | M1, `--cpu` | M1 RSS |
|---|---|---|---|---|---|
| R0000024 | 3.52 s, 3.49 s | 4.53 s, 4.37 s | 1130 / 1175 MB | 1.80 s | 1277 MB |
| R0000033 | 4.46 s, 4.73 s | 5.58 s, 5.52 s | 1106 / 1153 MB | 2.33 s | 1265 MB |
| R0000327 | 3.81 s, 3.77 s | 4.94 s, 4.80 s | 1201 / 1247 MB | 1.86 s | 1267 MB |

The engine's own split on the phone, R0000033: open 0.48 s, prepare
0.61 s, raw denoise 0.79 s, detail 1.15 s, develop 2.57 s, then the
finish and the JPEG write. The M1 does the same develop in 1.06 s
(0.29, 0.21, 0.56). The phone is two and a half to three times slower
than an M1, at the same memory.

**The GPU is lent and not used.** No mono stage has a device version
(`Stage::device`, `crates/greycard-engine/src/stages.rs`); the export
of a monochrome frame runs on the CPU whether a device is lent or not,
and its develop takes the same time either way. The extra second is
the device and its pipelines made at the start. A headless export on a
phone should pass `--cpu`.

**Output.** The phone's JPEGs, GPU lent or not, are the same file but
for the modified date in the EXIF and XMP. Decoded, the phone's picture
against the M1's: R0000024 identical; R0000033 24 values of 76 million
off, by 1 or 2; R0000327 96 values off, by 1 or 2. Floating point on
two aarch64 machines, not a fault.

## The GPU

wgpu takes the Vulkan adapter, "Adreno (TM) 710", as an integrated GPU.
`device_on` asks `Limits::default()` with `max_texture_dimension_2d`
raised to what the adapter has (16384), and the device is made at once:
no limit had to change.

The device ops were then held to their references on the phone, with
the test binaries built the same way and run with
`GREYCARD_REQUIRE_GPU=1` and `WGPU_BACKEND=vulkan`:

| Suite | Result |
|---|---|
| mono-tone (unit), `point_gpu` (the mono WGSL against the CPU) | pass |
| greycard-gpu: `ca`, `dehaze`, `lens`, `local_contrast`, `sharpen`, `halves`, `instance`, unit | pass |
| greycard-gpu: `amaze`, `demosaic` | fail: the driver logs "Failed to link shaders. Pipeline create failed" and the device is lost |
| greycard-viewport, 98 render tests (one process a test) | 14 pass; 84 end in SIGSEGV, every one that builds the viewport's pipeline, the 8 mono ones among them |

The crash is a null dereference inside Qualcomm's shader compiler,
`/vendor/lib64/libllvm-qgl.so`, while the viewport's pipeline is made.
`WGPU_BACKEND=gl` crashes the same way. The demosaic only matters for a
color raw; the viewport is the editor's picture on screen, so this is
the first blocker for an app that draws with it.

## What follows

1. **The viewport on Adreno.** Find which part of `viewport.wgsl`
   (and its naga output) kills the compiler: bisect the shader, try
   naga's SPIR-V options, try a newer driver if one ships for this
   phone. Until it is fixed, an app can show the CPU finish (the
   export's), at a screen's size, which is the same picture; the spike
   shows a full frame in about 3.5 s, so a 2048-pixel picture of it
   is the reduced develop's job.
2. **The demosaic on Adreno**, for color raws, after the viewport: same
   cause or a cousin. The CPU demosaic stands meanwhile.
3. **An entry the app can call.** The spike went through the command
   line. An app needs a library crate (`android-` prefix) over the
   engine's headless worker, which already delivers to a channel
   (architecture §3), with the paths of the `dirs` item above given to
   it.
