# §5029. The loupe's noise, and Adreno's leftovers

2026-12-16. Three items of the Android roadmap the user approved: the
loupe's denoise held to the whole frame's (§5005), the stock viewport's
nine tests that fail on Adreno, and the compiler crash reported to
Qualcomm (§5003).

## The loupe's noise

§5005 put the loupe's difference from the whole develop under the
profiled denoise (0.62 levels on average, 7.6 % of pixels by more than
one, 24 at worst) down to two things measured over the plane: the
count of wavelet scales and the variance estimated for each. Neither
was it. A region of 1152 pixels takes seven scales, as the whole frame
does (the count is capped at seven, past a side of about 1285); the
scale count left as it was, nothing moved. The difference is the noise
model: `mono-decode`'s `prepare` measures it on the plane it prepares
(`estimate_noise`), and on a region it measures the region's content.

A region now carries the whole frame's noise (`DngTags::whole_noise`,
none for a whole frame, never read from a file), and `prepare` takes
it instead of measuring. The app's loupe reads it from the points its
full develop kept (`Kept::mono_noise`) and sets it on the region it
narrows; before a full develop, the region measures its own, as
before, and is made again once the whole's is known.

`examples/loupe_check.rs R0000033.DNG profiled`, the whole developed
first, as the app does at an open:

| point | before | after |
|---|---|---|
| (0.5, 0.5) | 0.62 levels, 7.6 % by more than one, 24 at worst | 0.07, 0.0 %, 2 |
| (0.25, 0.3) | 0.21, 0.7 %, 30 | 0.07, 0.0 %, 2 |
| (0.8, 0.7) | 0.04, 0.0 %, 14 | 0.02, 0.0 %, 1 |

A mono-decode test has a region take the noise it is given; the app's
round test, on a real raw, has the loupe's region carry the noise its
full develop measured.

## The nine tests

On the phone after the merge (§5028), greycard-viewport with `mono`: 128
pass, 9 fail, 9 ignored, the same nine as §5003. Eight of them run the
output sharpen: its four GPU-against-CPU tests and the masks' two, the
flat picture's edges (which sharpen at their edges), and the random
edits (in tolerance without "local output sharpen" and "local detail").
The ninth, a texture read through a turn, is 2 levels off, the order of
a mobile sampler's coarser filtering weights.

Three causes were tried on the phone and ruled out, the results the
same to the decimal each time:

- a run-time index into the sharpen's function arrays and uniform
  vectors (`blurred[b]`, `amounts[t]`, `p.osharp_reads[t]`...), all
  turned to explicit selects, as §5003's crash was a run-time index;
- a NaN test taken as true (`abs(v) <= 1e30` on a NaN tap), in
  `viewport.wgsl`, then in the blur across's `osharp.wgsl` too, by the
  float's bits.

The experiments were taken out again. What is left is a stage that
writes wrong: the luminance target, a layer of the blurs' R32Float
array rendered through a single-layer view, or the first pass's
canvas mark. The next probe reads those targets back on the phone and
sets them beside the CPU's. A mono viewport does not run the stock
output sharpen, so the app is not touched by it.

## For Qualcomm

`testdata/android/qualcomm-report/` (not in the repository): the
viewport shader as it crashed (`b77005ea`'s parent), naga's SPIR-V of
it, the tombstone's first frames, and a README with the device, the
driver (build 8064ed5465, compiler E031.47.18.56), the pattern and the
workaround. The crash still happens with the phone's driver today
(`SIGSEGV` at 0x48 in `libllvm-qgl.so`). A shader of a few lines with
the pattern alone builds; a smaller crashing cut than the whole would
need a bisection by deletion, not done. Sending it is the user's.
