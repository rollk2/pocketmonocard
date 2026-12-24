# §5038. Tabs by how a picture is worked, and FRAME

2026-12-24. The editor's tabs had grown one at a time: the engine's
panels in its order (BASIC, CURVE split from it, LIGHT, DETAIL,
FINISH, ADVANCED), then EXPAND, MASKS and HEAL appended, and five
buttons in each bar. The user asked for a layout by how they work, and
for the crop and the straighten, which the engine has and the app did
not show.

## The tabs

FRAME, LIGHT, CURVE, DETAIL, LOCAL, HEAL, FINISH, ADVANCED, in
`layout.rs`. LIGHT holds what BASIC did, exposure to blacks, with the
zones (what LIGHT held, a zone system rather than the light) and their
mask folded under it; CURVE has the levels folded; DETAIL is sharpen,
local contrast, denoise, and the contrast equalizer folded; FINISH is
the vignette, the solarize, and the borders, which were EXPAND;
ADVANCED is folded whole. A fold is shut until tapped, a heading
always open. The editor opens on LIGHT, so the crop's frame is not over
every picture opened.

A tab places the develop's own controls by id and may name one so it
reads alone: two Strengths, two Details and two Shadows in DETAIL
became Sharpen strength, Denoise strength, Local detail and so on.
What a control does and what an edit means do not move with it: a test
says every control of the panels, the expand and the frame is in one
tab once, that a tab names nothing that is not a control, that no tab
has two controls named alike, and that a control placed is the
panel's own, value and range.

The user's draft had highlights and shadows in LIGHT. The develop has
no such global controls: whites, midtones, blacks and the zones do that
work, and the Highlights and Shadows in DETAIL are the local
contrast's, now named so. Grain is in Monocard's FILM panel, which the
app has left out since §5001; it waits on the user.

The editor's bar is Back, Undo, Redo, Export, and a ⋮ menu with the
file's name, View at 100 % and Delete photo; the gallery's is Camera,
Files, and a menu with Refresh, Settings and About. The ⋮ is a
character, not an icon, which would want a dependency. The line under
the tabs keeps what a tester needs (the loupe on, the reduced develop
shown); the timings and the GPU are the debug build's.

## FRAME

The crop and the straighten are the edit's geometry, as the desktop
writes it: `Geometry::crop` in fractions of the leveled plane, the
aspect and its way up, the angle. Everything about a crop is
`greycard_edit`'s already: a handle's drag held to the aspect and on the
picture (`drag_within`), the largest crop of a shape about a point
(`largest_fit`), the crop in force (`effective_crop`). `frame.rs` adds
what the tab does with them: an aspect picked is the largest crop of
it about the crop's centre (Free keeps the crop); Swap orientation
stands it on end about its centre; an angle that leaves the crop off
the picture shrinks it about its centre to the largest of its shape;
a reset, by Reset crop or a double tap, is the whole picture, the
aspect free, the angle kept. The aspects are Free, Original, 1:1, 4:5,
3:2 and 16:9; 4:5 is stored as 5:4 stood up, as the desktop stores a
ratio. The camera's crop modes, which the desktop offers as 35 mm and
50 mm, are left out at the user's word.

While the tab is up, the view draws the whole straightened picture,
the largest of the plane's shape on it, and no canvas; the app draws
the crop over it, shaded outside, with thirds, or a finer grid while
the angle moves. Elsewhere it draws the crop, as the export does. Both
are the viewport's geometry over the kept develop, so a drag of the
frame is a draw, about 70 ms a move on the phone, and nothing is
developed again. The export renders under the geometry and adds the
borders after, so the vignette follows the crop and the canvas goes
round it.

A corner by the screen's edge met the system's Back gesture, which
took the editor away mid-drag. The view keeps small rects round the
left and right handles from it while framing: the system allows 200 dp
of an edge, and the whole view is more.

On the phone, on R0000327: each aspect framed its shape, 16:9 standing
up on the upright picture; Original swapped to landscape; Straighten
at 1.5° showed the finer grid while it moved and the crop stayed on the
picture; a corner pulled in kept 3:2, a drag inside moved it; the
FINISH vignette darkened the cropped picture's corners, the borders
round it; the export was 3596 by 2545, cropped, straightened,
vignetted and bordered as on screen; three undos took back the
vignette, the move and the resize; a double tap reset to the whole
picture with the angle kept, and undo brought the crop back; reopened,
the raw showed its crop.
