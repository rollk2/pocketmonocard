# §5016. Local adjustments: the brush

2026-12-15. The brush after the gradients (§5015): a mask painted with
one finger on the GPU view, with the strokes Greycard's brush already
draws (`greycard_edit::brush::Stroke`, `Shape::Brush`), so the CPU
finish and the viewport's shader apply it as they do on the desktop.

## What the app does

- **+ Brush** makes a mask with no strokes and Monocard's mask
  adjustment (`masks::new_mask`). A brush has no handles.
- With a brush chosen, its controls sit under Delete mask: Add,
  Subtract or Erase (`brush::Op`), Size in view pixels, Softness (the
  stroke's feather) and Flow.
- One finger that moves past the touch slop paints; a second finger
  down before it moves leaves the gesture to the pinch, which saw the
  first touch unconsumed, so two fingers still zoom on a brush mask.
  A white circle of the brush's size follows the finger.

## How a stroke goes to the engine

`Engine::begin_stroke`, `extend_stroke` and `end_stroke`. The stroke
under the finger is the session's (`Session::stroke`); each call puts
the mask with that stroke after its own (`masks::painted`) and shows
it on the GPU, unrecorded; the release records one step, "Brush 1:
painted", that Undo takes off whole.

The points are view pixels, mapped to the masks' units through the
view's map of a full develop's draw (`Map::exact`, §5015); the size is
the brush's diameter on the screen, so a stroke's radius in the
picture is that over the zoom (`Map::length_to_source`): a finer
stroke where the picture is zoomed in, as a painter expects.

The app queues the points (`EditorModel.paints`) and sends together
every one gathered while the engine drew the last, so a quick stroke
keeps its every turn and the engine draws once per batch, not once a
point. A begin or an end is never merged into its neighbours.

## On the phone

R0000327: + Brush, one stroke drawn top to bottom over the left
buildings: hatched along the path at the 90-pixel size, the GPU
preview in 0.07 s. Erase across it cut a 90-pixel gap. The mask's
exposure at -2.15 EV darkened the stroke and not the gap. Two Undo took
off the exposure and then the erasing stroke. Delete mask left the
picture without masks. No crash.

## Left

The handles and the brush wait for a full develop's draw: on the
reduced one, its map's agreement with the masks' units is unchecked.
