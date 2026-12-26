# §5048. The output sharpen on Adreno

2026-12-26. Of the nine greycard-viewport tests that fail on the
phone's Adreno (§5003, §5029), eight run the output sharpen. This
section finds the cause of most of them, fixes it in `viewport.wgsl`,
and narrows what is left.

## The targets are right

§5029 left three suspects: the luminance target, a layer of the blurs'
array rendered through a single-layer view, and the first pass's
canvas mark. A probe (`osharp_targets_probe`, ignored, run by hand)
renders a flat 0.18 picture with the output sharpen on and reads both
targets back, which the textures allow under `cfg(test)` alone
(`COPY_SRC`; `Osharp::last` hands them to the test). On the phone they
are Metal's to the decimal: -1 on the canvas, 0.710 inside, on every
layer. Only the last pass's output was wrong, 255 where it is 181.

## A store at a run-time index, lost

A second probe (`osharp_last_pass_probe`) builds the renderer with the
shader cut: the line that applies the sharpen replaced by a return of
one value the last pass computed. `osharp_down(pt, lo, hi, 0)` called
alone returns the blur, 181; `blurred[0]` after the loop that stores
`blurred[b] = osharp_down(pt, lo, hi, b)` reads 0. The phone's
compiler drops a store into a function-local array at a run-time index
inside a loop. §5029 had turned the reads at a run-time index into
selects, which did not help, since the value was never stored.

The fix keeps the sums the same and only moves where they are kept:
`blurred`, `amounts` and `osharp_add` are `vec4<f32>`, each lane
stored by name (`if (blurs > 1) { blurred.y = ...; }`) and read with a
dot against `osharp_lane(i)`, a vector with a one in lane `i`. The
same arithmetic in the same order, so Metal's results do not move: the
desktop suite passes as before (137 pass with `mono`, the three probes
among the 12 ignored).

On the phone, five of the seven sharpen tests that ran pass now: a
flat picture's edges and turned, the output sharpen on the GPU against
the CPU, at half, and a mask's output sharpen.

## What is left

Two fail still, and both have two masks with radii of their own,
which makes three blurs: masks' own output sharpen against the CPU,
and the output sharpen at the window's edge in its case with masks
(224 levels; its eleven other cases pass). A third probe
(`osharp_layers_probe`) prints, on that case's flat picture, each
value the last pass reads. Every uniform (the reads, the amounts, the
taps, the sigmas, the widths) and each layer's tap match Metal's; a
blur of any layer computed alone is right. Wrong is the second of the
blurs when they are computed one after another in the same
invocation: layers 0, 1, 2 give 181, 0, 181; layer 1 then layer 2
gives 181, 0; layer 2 then layer 0 gives 181, 1. Written out by hand
with constant bounds the blur of layer 1 is right; the three blurs in
one loop with a lane each (tried, then taken out) still lost lane 1.
So the compiler mishandles a run of loops over the same array texture
at different layers, and the cut that would show the minimal shape,
as a report to Qualcomm would want, was not made: the report is
dropped (the brief of 2026-12-26), and the app is not touched: a mono
viewport does not run the stock output sharpen (§5029).

## The rest of the suite

greycard-viewport with `mono` on the phone after the fix: 134 pass, 3
fail, 12 ignored, where §5029 had 128, 9 and 9. The random edits test,
the eighth sharpen test, passes too. The three left: the two above,
and a texture read through a turn, 2 levels off without the cubic
filter, the sampler's filtering weights (§5029), not touched.

The probes stay, ignored, so the next try starts from them.
