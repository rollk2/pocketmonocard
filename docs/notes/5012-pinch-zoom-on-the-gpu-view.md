# §5012. Pinch zoom on the GPU view

2026-12-15. Follows §5011, which left the GPU view fitted, the loupe the
only way to 1:1.

## The engine

The view keeps a zoom over the fitted picture's, 1 fitted, and the
frame's point at its middle (`view::Gpu`). A pinch about a focus by a
scale, and a drag, move them (`view::zoomed_about`): the zoom held
between fitted and four view pixels a frame pixel (`MOST_ZOOM`), and
the centre moved so the frame's point under the focus stays under it,
then by the drag. At each draw the centre is held so the picture covers
the view along an axis where it is larger, and is centred along one
where it is not (`view::held`). `Engine::view_gesture` takes a gesture
and draws; `Engine::fit_view` goes back to fitted. Both are tested
without a device.

## The app

On the view, a pinch zooms about the fingers and a drag moves the
picture; a double tap goes back to fitted when zoomed, and puts the
loupe on the point tapped when not. Gestures not yet drawn gather (the
scales multiplied, the drags summed) and are drawn one at a time, so a
fast pinch never queues frames behind it.

The first build had the double tap's detector inside the pinch's. The
modifier nearer the content sees a touch first, and the tap's detector
takes the first touch down, after which the pinch's gives the whole
gesture up: no pinch reached the engine. The tap's detector is now the
outer one; the pinch takes a touch only once fingers move, so a still
double tap still reaches the tap's.

## On the phone

R0000327, pinched, dragged to the edges, and double tapped back by the
user, the draws logged for the test: 186 gestures drawn, every one
zoomed, at 12 ms the median on the app's side, 33 ms at the ninetieth
percentile, 101 ms at the worst; back to fitted after. No crash.
