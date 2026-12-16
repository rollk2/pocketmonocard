# §5017. The masks on the reduced picture

2026-12-15. The masks' handles and the brush waited for a full
develop's draw (§5015, §5016): while the reduced develop stood in, after
an open or a step of the develop, a gradient could not be moved nor a
stroke painted, the map of its draw unchecked against the masks'
units. Checked now, and let through.

## The check

`view::Map::of` places a frame on the view as the GPU draw does, apart
from the GPU, so the full and the reduced develop's maps compare on
the desktop. The ignored test
`the_reduced_develops_view_places_the_masks_as_the_full_ones` takes
both develops of each raw `MONOCARD_DNGS` names, under no geometry, a
7° turn, and a quarter turn with -3° and a crop, fitted and at three
times, and puts a grid of points in the masks' units through both:

| raws | geometry | worst, full-frame pixels |
|---|---|---|
| R0000024, R0000033, R0000327 | none | 0.00 |
| the same | 7° | 0.02 |
| R0000024 | quarter turn, -3°, crop | 0.00 |
| R0000033 | the same | 1.87 |
| R0000327 | the same | 1.51 |

The reduced develop is the full one binned by two, so a point of it
is within a pixel of its own, two of the full frame's: under a view
pixel fitted. A touch on the reduced view maps back to the point the
full one shows there within the same. `Map::exact` went.

## The zoom's centre

The view kept its centre in the frame's pixels, which the reduced
frame has half of: a view zoomed in, drawn from one develop then the
other, jumped to another place. The centre is kept as fractions of the
frame now, whatever develop draws it.

## A drag the full develop never followed

On the phone, a handle dragged while a Profiled denoise developed left
the picture reduced for good, the worker idle. Not caught again in
four tries, the engine's own round (a mask set while a develop runs,
then the release's wait) lands it; the likely way is the gesture
cancelled under the finger, the view composed again, so the release
was never sent: the mask moved, unrecorded, and no full develop asked.
The handles' drag and the brush's stroke now record however their
gesture ends, and the engine shows a move only over the edit it was
moved from (`Session::moving`), so a stale one goes with an undo.

## On the phone

R0000024, Profiled chosen, the middle handle taken on the reduced
picture at (590, 840), the handles drawn at (590, 839): moved 177
pixels, and the full develop landed 1.4 s after the release, shown,
the handles where they were.
