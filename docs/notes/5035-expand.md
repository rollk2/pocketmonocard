# §5035. Expand

2026-12-17. The user asked for Snapseed's Expand: canvas added round the
picture, white or another grey, on the sides chosen, to put a picture on
a square or a band beside it. It goes with the export border, not in
place of it.

## In the edit

`MonoEdit::expand` (`mono_core::edit::Expand`): a ratio, width over
height, or, with none, four sides each a fraction of the picture's long
side (so equal sides are equal bands), up to a half; and the canvas's
grey, 0 black to 1 white, as the screen shows it. A ratio brings the
picture to it on the two sides it lacks, half on each, the odd pixel at
the end, and the sides are not read then. Its default adds nothing and
is not written, so a sidecar without it is as before and the desktop,
which does not draw it yet, keeps it when it writes the edit. A field
of the edit rather than an export setting because it is chosen picture
by picture, and undone as a step.

## Where it goes on

Last, round the finished picture: after the finish, the resize and the
sharpening, before the file is written; the develop and the look never
see it. `android_engine::expand::pad` is the CPU reference, with its
tests; the export pads the rendered picture, its grey in the file's own
encoding (a grey file's gamma 2.2 from the same light, a color file by
its space's recode), and an Ultra HDR gain with no gain on the canvas.
The app's pictures from the CPU take it alike. On the GPU view the
viewport's shader is left alone: the view fits the picture and its
canvas together and centres the two, and the app paints the canvas's
four bands over the view, from the places the draw returns. Zoomed past
the fit, the canvas is not shown.

## In the app

A panel of the app's own, EXPAND, after the develop's: the ratio (None,
1:1, 4:5, 5:4, 3:2, 2:3, 16:9, 9:16), all sides at once, each side, and
the canvas's grey.

## On the phone

R0000327 (4128 by 6192): 1:1 on white exported at 6192 by 6192, the
picture from x 1032 to 5159 and the canvas 255; 7 % a side on a grey of
6 exported at 4994 by 7058, 433 pixels a side. Both files deleted.
