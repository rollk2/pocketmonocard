# §5046. The Film module

2026-12-26. Film, under LOOK, lists the looks: Monocard's built-in ones
(Street, Hard, Soft Print, the camera modes', t3mujinpack's films) and
those imported, each with its line, an imported one marked and with a
✕ to delete it. A tap puts the look on (one step); Strength sets how
far, 0 to 100 %, drawn as the slider moves and recorded when it is let
go; None takes the look off. Import .cube opens the system's picker:
the file (a `.cube`, or a HaldCLUT `.png`) is copied to the cache under
its own name and read by `mono_look::lut::import_file`, which keeps a
LUT's grey axis as the curve and its channels' spread as toning
(Monocard's §742); the look is saved in the app's data folder
(`<data>/looks`, `looks::save`), " 2" and on after a name taken, so it
is listed at every start. What the import says (how near a filter mix
comes) is shown as the message. Export .cube writes the chosen look, at
full strength over a fresh edit, as a 33-node 3D `.cube`
(`lut::cube_3d`) where the system's save dialog says.

A look sets other modules' tools as Monocard's look panel does (its
curve, often its toning), so those are listed among the modules
applied too. Removing, hiding or pasting Film takes the look off by its
definition and puts the other's on at its strength
(`Engine::transfer`, since `layout` holds no looks); a look the app
does not know (a camera mode's start) is carried by name.

A choice whose values match none of its options is listed as
"custom", not as an empty name.

Found on the phone: a slider at its end sits on the screen's edge,
where a drag starting on it was taken by Android's Back gesture, which
in a module is ✗. The modules' sliders are now excluded from the
system's gestures (`systemGestureExclusion`), within Android's 200 dp
an edge.

Decision: Export writes the look alone, at full strength, not the open
photo's whole edit, since the brief asks for a look as `.cube`; the
strength is then the other program's to set.
