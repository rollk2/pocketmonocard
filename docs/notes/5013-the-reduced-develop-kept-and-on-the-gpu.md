# §5013. The reduced develop kept, and on the GPU

2026-12-15. Follows §5011, which left the reduced develop's picture the
CPU's, made again for every move before the full develop lands.

## Why keep it

From an open, or a step under the denoise, to the full develop's
landing is 15 to 25 s on the phone (§5009). Every move meanwhile showed
the reduced develop, walked again whole (2.5 to 5 s), though a move of
the finish alone (exposure, contrast, the curve) changes nothing of
what it walks. Drawing that picture on the GPU alone would have saved
its finish, 0.3 to 0.5 s of it; keeping the develop saves the rest.

## What changed

The session keeps its last reduced develop with the steps it walked
(`stages` under `Purpose::Reduced`), as it keeps the full one (§5002),
and walks it again only where the edit's steps differ. Its picture is
then a finish of the kept planes: the CPU's (`edited_pictures::
make_mono`) without the view, the viewport's with it (`Engine::on_gpu`,
which draws the full develop where it serves the edit and the reduced
one otherwise, `Picture::exact` false). The app shows that picture as it
shows the full one, the label saying the full develop follows.

## On the phone

`examples/background_bench.rs`, R0000033, the CPU's finish: exposure
moved while the profiled denoise's full develop ran was shown in
0.60 s, against 2.7 to 3.9 s when the reduced develop was walked again.

In the app on the GPU view, R0000033: Profiled chosen, its reduced
picture drawn on the view; exposure dragged meanwhile, drawn at
0.00 s a frame on the app's side, from the kept reduced develop; the
full develop landed about 29 s after the tap, exact on the view
(0.10 s). At an open the first picture is still the CPU's, the view's
surface not yet up when it is made. No crash.
