# §5005. The loupe: a region developed alone

2026-12-15. Follows §5004, which found the denoise slow on the phone: a
full develop of R0000033 (ISO 20000) takes 23.4 s with the profiled
denoise and 13.8 s with the wavelets, and the reduced develop the app
shows during a move leaves the profiled denoise out.

## Why not faster

The denoise is already spread over the cores (rayon, in mono-denoise and
in core's `denoise_plane`); the cost is the work itself, non-local means
and seven wavelet scales over 26 million samples. Showing it on the
reduced develop would mean denoising the binned plane under a noise
model scaled for the bin, a change to the engine's reduced develop, and
at 2048 on the long edge the noise it removes is mostly averaged away
already. What a photographer judges a denoise by is the picture at full
size.

## A region developed alone

`RawFrame::crop` is the region the camera calls the picture, and the
prepare cuts the mosaic to it before anything else. Narrowed to a
square about a point, the whole develop runs on that square alone.
`android_engine::loupe` does that: the point is taken back through the
orientation and the camera's frame onto the sensor, a square of 1024
pixels with 64 of margin is placed about it inside the active area, the
camera frame is dropped from the narrowed copy, and the margin is cut
from the finished picture.

`examples/crop_bench.rs` and `examples/loupe_check.rs` hold it to the
whole develop.

**Placed right.** On R0000033 (Normal), R0000327 (Rotate270), and
R0000024 (the camera's 1:1 frame), at three points each, the loupe's
picture is the whole develop's square at a shift of at most one pixel,
under the start edit (denoise off): 0.00 to 0.19 levels apart on average.

**Fast.** On the phone, R0000033 under the profiled denoise: the whole
frame 24.8 s, the region 1.96 s; under the wavelets 14.6 s and 1.19 s.
The M1: 5.25 s and 0.33 s.

**Near, not equal, under a denoise.** Two things the denoise takes from
the whole plane differ on a region: the count of wavelet scales
(`scale_count`, seven at 6192 pixels, six at 1152) and the variance it
estimates for each scale. Under the profiled denoise the region parts
from the whole by 0.62 levels on average, 7.6 % of pixels by more than
one, the worst by 24; a margin of 512 brings that to 0.41 and 3.7 % at
four times the cost, so the margin stays at 64. Everything else agrees
to 0.19 levels. The export is always the whole develop.

## In the app

A double tap on the picture, or 100 %, puts the loupe on that point:
the region at 1:1, labelled. While it is on, every move shows the
region under the edit, a release records the step and develops the
region alone, and nothing develops the whole frame. Fit, or a double
tap on the loupe, goes back to the whole, which develops then. The
region's develop is kept like the whole one's (§5002): a move that
leaves its steps alone only finishes it again.

On the phone, R0000033 reopened under its edit (the wavelets on, Undo
offered). A double tap on the cat's head showed the region in 1.15 s;
Profiled under it took 1.75 s against 23.4 s for the whole, each move
of Strength 1.8 s, and its release 0.16 s, the region's develop kept.
At 1:1 the two denoisers part plainly: the wavelets leave a blotched
grain, the non-local means at 76 a clean ground with the fur kept. Fit
developed the whole in 23.4 s. The app's RSS stood at 590 MB.

