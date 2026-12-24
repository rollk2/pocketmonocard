# §5036. Fixes after testing 0.4.6

2026-12-24. The user's list after trying 0.4.6 on the phone, item by
item.

## The expand canvas going away

Seen as the canvas leaving the screen when the user went elsewhere and
came back. The edit kept it: a develop control, a look put on, moved and
taken off, and the finish's vignette all leave `MonoEdit::expand` as it
was (a test says so). The view lost it. When the app leaves the screen
its window goes, and the engine let the whole GPU view go with it; on
the way back it made a new device and compiled the viewport's pipelines
again, 6.9 s on the phone, and meanwhile the app showed the last picture
it had from the CPU, made before the canvas was set on the GPU view. The
view now keeps its device and renderer and lets only the surface go
(`View::detach`, `View::reattach`); back on screen, the picture with its
canvas is there in 0.7 s, the zoom kept. A draw while there is no
surface is the CPU's. A test holds the fitted view's place for the frame
and its canvas.

## Photos change through the gallery

The arrows at the picture's sides and the sideways swipe to the next
raw (§5014) are gone; a raw moved to the trash from the editor goes back
to the gallery rather than on to the next. Zoomed, a drag still moves
the picture.

## The mask's hatching, hidden

"Show mask" beside Delete mask: off, the chosen mask is not hatched on
the view, and stays chosen, its handles and controls working, so its
effect is judged alone. It holds across tabs and for a mask added.

## FINISH

Monocard's FINISH panel, the vignette and the solarize, is among the
develop's (`panels::DEVELOP`), after DETAIL. The vignette is the
finish's, on the picture as cropped; the expand canvas goes round it
after (§5035), so a vignette never darkens the canvas.

## A value typed

A tap on the number beside a slider opens a field there, the number in
the unit shown, selected, with the numeric keyboard (which has a minus).
Done sets it as one step: the number over the row's scale, held to the
range, on the step. Back, or the field losing focus, lets it go. A
double tap puts the control back at its default, with a short haptic,
as one step; a single tap no longer does. The same for every slider:
the develop's, the masks', Expand's. Tried: the vignette typed to -60,
undone and redone as one step; 25 typed then Back left -60; a double
tap reset it; Expand's All sides typed to 5 gave 5.0 % on each side.

## Speed, measured

The debug build logs its timings under `pmtime` (`Timing`): a move from
the finger to its picture on screen, a release, the full develop
landing, an open, the gallery listed. It also opens a raw from an
`open` extra, so the same three raws are measured by adb: R0000024 (the
camera's 1:1 frame), R0000033 (ISO 20000) and R0000327. A drag is two
seconds over a slider, about 35 moves.

| | R0000024 | R0000033 | R0000327 |
|---|---|---|---|
| Exposure, a move shown, median (max) | 72 (125) ms | 79 (150) ms | 90 (129) ms |
| of which the engine, median | 47 ms | 53 ms | 49 ms |
| Exposure let go, shown | 130 ms | 164 ms | 106 ms |
| open: the raw read | 0.96 s | 0.96 s | 1.09 s |
| open: the first picture | 3.35 s | 3.09 s | 3.20 s |
| open: the full develop | 8.9 s | 20.7 s (profiled) | 2.8 s |
| the gallery listed after Back | 0.35 s | 0.24 s | 0.25 s |

Moves are already coalesced (of moves in a row only the last is
drawn), and a control of the finish is drawn on the GPU from the kept
develop, so a drag follows the finger. A control of the develop is
drawn from the reduced develop during the drag, 5 to 20 ms a move, but
that develop leaves the profiled denoise out (§5005): on R0000033 the
denoise's strength shows nothing until the full develop lands, 22.9 s
after the release; turning the profiled denoise on took 2.2 s to the
reduced picture and 21.4 s to the full one. That, and the 2.1 s the
reduced develop takes in an open, are the costs left; both are the
engine's develop, and changing either is a change to its structure,
put to the user rather than made.

What was fixed here. Back to the gallery kept its list, read again in
the background, but not its place: the grid came back at the top, and a
tile shown again was empty for a frame before its thumbnail, from
memory, came. The grid's place is now kept while a raw is open, and a
thumbnail in memory is there in the first frame: Back comes to the
tiles left, drawn. The GPU view kept across leaving the screen (above)
took the way back into the editor from 6.9 s to 0.7 s.
