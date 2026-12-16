# §5011. The picture on the GPU

2026-12-15. Follows §5003, which made the viewport's shader build on the
phone's Adreno, and §5002, which left the app showing the CPU finish: a
picture made on the CPU at 2048 for every move, 0.3 to 0.7 s from the
kept develop and about 3 s while a full develop runs (§5009).

## The view

The editor's picture now sits on an Android `SurfaceView`. Two JNI
functions in the engine's library (`NativeWindow.fromSurface` and
`release`) give the app the view's `ANativeWindow`, held while the
surface lives; `Engine::attach_view` makes a wgpu surface on it
(Vulkan, through `raw-window-handle`'s Android handle), with a device
of its own, and `resize_view` and `detach_view` follow the view's
callbacks, the detach done before Android's `surfaceDestroyed` returns.

On that device sits greycard-viewport's own `Renderer`, with `mono`, as
the desktop window holds it. It draws into a target of its own
(Rgba8Unorm, its bytes encoded by the shader), which is copied onto the
surface's texture: the surface is asked for Rgba8Unorm and a copy, and
refused without them. A frame is the session's kept develop's
`MonoFrame` (`set_mono`, which sends up only the planes whose `Arc`
changed) under a `View` built from the edit as the window builds it
(`View::with_look`, the geometry's matrix, plane and frame, the camera's
crop), fitted to the view.

## When the GPU draws

Wherever the kept develop serves the edit, the view is up, and the
loupe is off (`Engine::on_gpu`): a move of a slider or of the curve, a
step recorded, an undo or a redo, the full develop landing, Fit. The
answer then is a `Picture` marked `on_view`, with the picture's size on
the view and no pixels, and the app shows the view. The reduced
develop's picture (an open, a move that changes the develop) and the
loupe stay the CPU's, drawn over the view.

## On the phone

R0000327: the open showed the reduced picture (2.53 s), the CPU finish
of the full develop (0.52 s), then the view, drawn in 0.07 s. Exposure
dragged from 0 to 2.4 EV was drawn at 0.00 to 0.04 s a frame on the
app's side, against 0.3 to 0.7 s for the CPU finish; a curve point
dragged, 0.06 s; undo and Fit back from the loupe at once. The picture
is the CPU's to the eye; the shader is held to the CPU by the
viewport's tests, the mono ones passing on this Adreno (§5003). No
crash, nothing in the log.

Not yet: pinch zoom on the view, which stays fitted (the loupe shows
1:1), and the reduced develop drawn on the view rather than as a
picture.
