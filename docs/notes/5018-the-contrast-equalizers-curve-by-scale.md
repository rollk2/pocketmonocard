# §5018. The contrast equalizer's curve by scale

2026-12-15. The one row of Monocard's RAW panels the app left out
(§5004): the contrast equalizer's expert curve, "Curve by scale" under
the Detail panel's Contrast equalizer, one value a wavelet scale added
to the four sliders (`ContrastEq::scales`, mono-tone's
`spatial::contrast_eq`).

## As the desktop has it

The desktop draws it as eight bars about a middle line, finest on the
left, each -100 to 100 (`mono-ui/ui/panels.slint`, `Scales`): a press
on a bar and a move set it where the pointer is, a double click puts it
back to 0. Its values are `panel::scales` and a bar is set by
`panel::set_scale`, which holds it to the range and keeps all zero as
no curve at all, so the sidecar reads as the desktop's.

The app draws the same, with a finger: the bar under the press follows
it up and down, its value shown under the bars while it moves, taken
from the panel's scroll, recorded when the finger lifts, however the
gesture ends; a double tap puts a bar back to 0.

## In the engine

The row comes with its values (`RowInfo::values`, empty for every other
row). `Engine::preview_scales` and `set_scales` take the eight values
as the curve's calls take its points: shown as a slider's preview is
(the loupe's region, the kept develop, else the reduced one), recorded
as a step, "Contrast curve" in the history as the desktop words it.
`panels::with_scales` sets each through `panel::set_scale` and refuses
any other count or a value that is not a number.

The equalizer runs in the develop, so a bar moved shows on the reduced
develop first and the full one follows (§5007, §5009).

## On the phone

R0000327: the fifth bar pushed up moved the picture 1.9 levels a pixel
on average, 3 % of it more than 8, the reduced develop first and the
full one after; a double tap put the bar back flat, and two Undo took
both steps off.
