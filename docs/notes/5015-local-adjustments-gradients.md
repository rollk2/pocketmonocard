# §5015. Local adjustments: gradients

2026-12-15. The local adjustments, the develop tool the app lacked most.
The user chose the gradients first, linear and radial, with Monocard's
own mask controls; the brush follows. The learned masks (subject, sky)
need ONNX Runtime, which the app does not ship (§5001).

## What was there

The masks are the edit's (`Edit::adjustments`): a shape or several
(`Mask`, `Component`, `Shape::Linear`, `Shape::Radial`), in units of
the developed picture's width, each with its mono adjustment
(`Adjustment::mono`, a `MonoLocal`: exposure, the zones, local
contrast, a curve). The CPU finish applies them by itself, a brush
painted from its strokes and a gradient from its formula; the
viewport's shader draws them from `View::locals` with `MonoView`'s
adjustments, in the edit's order. The shapes' handles and how a drag
moves each are greycard-edit's (`Shape::handles`, `Shape::dragged`).
`mono_ui::panel::MASK_ROWS` holds the mask's controls, `set_mask` sets
one, `describe_mask` names a step.

## What was added

- **The masks** (`android_engine::masks`): a new linear gradient over
  the frame's top, as a sky wants, or an ellipse in its middle
  (`new_mask`), with its `MonoLocal`, which a mono frame needs or the
  mask does nothing (`greycard_render::mono::masks` skips one without);
  `Engine::masks`, `add_mask`, `delete_mask`, `drag_mask`, `mask_rows`,
  `set_mask_value`, `set_mask_curve`, each a move shown or a step
  recorded under the desktop's words.
- **The view's map** (`view::Map`): a draw keeps how it placed the
  frame (zoom, centre, the geometry, the frame's origin), so a point of
  the view goes to the masks' units and back, as the desktop's
  `view_to_source` and `ViewMap::to_view` do. The handles come to the
  app in the view's pixels; a drag comes back in them.
- **The masks on the GPU**: a draw fills `View::locals` from the edit's
  masks (`finish::rasterize`, `Local::of`, which the desktop's
  `bake_locals`, private to its window, also calls), and hatches the
  chosen mask (`View::show_mask`) while the MASKS tab is on.

## The app

A MASKS tab: a chip a mask, + Linear and + Radial, and the chosen
mask's controls drawn as the panels' are, through the same rows. Its
handles are drawn on the GPU view; a touch within 70 pixels of one
drags it, every other touch going on to the pinch, the drag and the
taps as before. The controls and the curve are the panels' own,
pointed at the mask (`Target`).

## Three faults the phone showed

The handles were first drawn away from the gradient they move, and a
drag of the middle one spread the ends instead. Logged on the phone:

- **The picture changed size under them.** The tools' panel took the
  height of its tab's content, so the MASKS tab made the picture area
  another height, the view was resized and drawn with another fit, and
  the handles read before that draw were 148 pixels off. The panel now
  has one height whatever the tab, and the handles are read again after
  every draw on the view while the tab is on.
- **The drag ended after its first move.** The handles' detector was
  keyed by the handles, which every preview of the drag moved, so it
  started again under the finger and the gesture went to the pinch's.
  It is keyed by the mask alone and reads the handles as they stand.
- **The handles stayed behind the finger.** They were the recorded
  edit's; the engine now hands back those of the mask being moved
  (`Session::moving`) until the release records it.

A map of the reduced develop's picture is not used for the handles
(`Map::exact`): they are given, and a drag taken, from a full develop's
draw alone, the reduced one's agreement with the masks' units not
having been checked.

## On the phone

R0000327: + Linear put a gradient over the sky, hatched; the mask's
exposure at -1.70 EV darkened it, drawn on the GPU in 0.05 s. Its
middle handle, touched where it was drawn, was taken (handle 0) and
dragged 200 pixels up: the three handles moved 198 pixels together and
the dark band with them. + Radial put an ellipse in the middle; its
centre dragged (-150, +250) carried the whole, and its +x handle pulled
120 pixels widened the ellipse, the -x handle mirrored. No crash.

