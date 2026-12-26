# §5047. Speed: the first picture, and the denoise on the move

2026-12-26. Two costs §5036 left: the first picture on open (about
3.2 s) and the profiled denoise missing from what a move of a develop
control shows (R0000033, ISO 20000, until its full develop lands). Both
measured with §5036's method: the debug build's `pmtime` lines, the
three raws opened by adb with the app running, two runs each.

## The first picture

The reduced develop read and decoded the raw again from its path
(`greycard_engine::reduced::develop` calls `open(path)`), though the
open had just decoded it and the session holds the frame: 0.4 to 0.8 s
of every reduced develop, the first picture's included.
`reduced::develop_input` walks from an `Input` already opened; the
session passes its own (`Input::Raw` of the frame it holds; for a
monochrome raw `mono::opened` changes nothing). The engine change is a
function split in two, no behaviour changed for the desktop.

| open, the first picture | R0000024 | R0000033 | R0000327 |
|---|---|---|---|
| §5036 (2026-12-24) | 3.35 s | 3.09 s | 3.20 s |
| before, today | 1.80 s | 1.92 s | 3.10 s |
| after (two runs) | 1.68, 1.51 s | 1.53, 1.32 s | 2.45, 2.47 s |
| of which the raw read, after | 0.42, 0.61 s | 0.44, 0.43 s | 0.48, 0.53 s |

"Before, today" is lower than §5036's for reasons outside this change
(caches warm, the edits since); the gain of this change is the 0.3 to
0.6 s between it and "after". What is left of the first picture is
the read (0.4 to 0.6 s) and the reduced develop's walk itself (about
1 s, 1.9 s on R0000327). Shortening that further means a smaller first
develop than the reduced one, a change of the develop's structure, so
it was not made.

## The denoise on the move

The reduced develop skips the denoise (`Skip::Reduced`), so on a noisy
raw a move of any develop control showed the picture undenoised, then
the full develop's 12 to 20 s later. Asked
(`greycard_engine::mono::reduced_denoised`, a thread-local switch off
by default, so the desktop's reduced develops are as they were), the
reduced steps now carry the profiled denoise and its sensor grain on
the binned plane. The binning (`Op::Reduce`) divides the noise model by
bin², the variance of a mean of bin² independent pixels, so the denoise
works at the noise the binned plane has; nothing else reads the noise
after a reduce. The app asks for it once the first picture is out: the
first picture stays as quick as above, its denoise coming with the full
develop as before. A test holds that the switch adds the denoise, that
the picture changes, and that without a denoise it changes nothing.

On R0000033, the picture under a move against the full develop at the
same strength, as the mean difference of neighbouring pixels of the
screen over two flat regions (more is noisier):

| | region 1 | region 2 |
|---|---|---|
| before: the reduced picture, no denoise | 11.1 | 4.8 |
| its full develop | 5.6 | 1.4 |
| after: the reduced picture, denoised | 4.59 | 1.90 |
| its full develop | 4.02 | 1.73 |

The picture on the move is now within about 12 % of the final one,
where it was two to three times noisier.

The cost: a move of a develop control on a raw under the profiled
denoise now takes the denoise of the binned plane, about 2 s on the
phone. On R0000033 a move is shown 3.2 to 5.8 s after the finger (the
longer when a release's step waits behind a move), where it was about
2 s without the denoise. Raws with the denoise off, and every control
of the finish (drawn on the GPU from the kept develop), are as fast as
before.

Decision: the denoise on the move is taken for every develop control
when the edit has the profiled denoise, not only for the denoise's own
sliders, since a picture that turns noisy as soon as any develop
control moves misleads more than a slower one. A tester who finds the
moves too slow on high-ISO raws can be offered a setting; none is made
yet.

greycard-engine's suite with `mono` on the desktop: 708 pass, 38
ignored; `a_big_fill_short_of_both_is_said_refused_at_512_alone`
failed once while the phone's build ran beside it and passes alone, a
test of time under load, not of this change.
