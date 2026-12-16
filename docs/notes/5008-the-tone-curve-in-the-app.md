# §5008. The tone curve in the app

2026-12-15. Follows §5004, which left the panels' curve row out of the
app: the last of the develop's main tools missing on the phone.

## The desktop's rules, from the engine

`mono_ui::curve` holds what a press, a drag, and a double tap do to the
curve's points (a press takes the point within 0.05 or puts one in, a
drag holds a point between its neighbours, a double tap takes out any
but an end, 16 points at most), and its line comes from mono-tone's
`MonotoneCurve`. `android_engine::curve` hands Kotlin those as plain
functions (`curve_press`, `curve_move`, `curve_remove`, `curve_line`),
so the phone's curve moves as the desktop's does. The panel's curve row
now reaches the app with its points (`RowInfo::points`).

`Engine::preview_curve` shows the frame under a curve a finger is still
shaping, nothing recorded; `Engine::set_curve` records it as a step on
release. The curve is the finish's, so a move comes from the kept
develop.

## A curve tidied, not refused

A press at the left edge, away from the first point, puts a second point
on input 0: `press` holds a new point between its neighbours, and before
the first there is no room. The desktop's editor has the same edge. The
app's first check refused such a curve ("points out of order"); that
error was seen on the phone after a stray drag, though which press made
it was not caught. The engine now tidies what it is handed
(`panels::with_curve`): values held to the unit square, inputs sorted,
and of points on one input the first kept, which at the left edge is
the one the press put there and the finger holds. Only a curve of fewer
than two inputs, or more than 16 points, is refused.

## Its own tab

In BASIC the curve sat below a dozen rows, in a panel that scrolls, and
a drag on it was the curve's, never the panel's: the curve could not be
scrolled past, nor seen whole. The app now shows the curve, from its
heading on, in a tab of its own, CURVE, the curve on top in a 200 dp
square, then its presets and the levels.

On the phone, R0000327: the CURVE tab shows the curve whole above its
presets. A drag put a point in and carried it, the picture following at
0.48 s a step; a double tap took it out; a drag from the left edge made
a curve the engine took, with no error; the Linear preset brought the
straight line back and the editor redrew from it. No crash.

