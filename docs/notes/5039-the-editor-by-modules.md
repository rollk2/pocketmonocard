# §5039. The editor by modules

2026-12-26. The tab bar of §5038 gives way to modules, as Snapseed has
them, in a layout the user validated: the picture alone at rest, a
Tools sheet of tiles, a module full screen with ✗ and ✓, and the
modules applied under More.

## At rest, Tools, a module

At rest the top bar is Back, the file's name, Undo and Redo; the bottom
bar is Tools, Export and More (⋮: Modules applied, View at 100 %,
Delete photo). Tools is a sheet over the dimmed picture, its modules as
tiles four a row under their group: FRAME (Crop, Borders), LIGHT
(Light, Curve, Vignette), TEXTURE (Detail, Grain), RETOUCH (Local,
Heal), LOOK (Film, Toning, Solarize), MORE (Advanced). Grain, Film and
Toning come with their own sections (§5043, §5042, §5044); a tile is
listed once its module is built. The icons are drawn on a canvas: no
icon set is shipped, which would be a dependency of some size.

A module open takes the screen: over the picture a pill with the
parameter and its value; under it the module's choices, switches and
curves, its sliders as chips, the chosen one filled, its folds as
chips that open them, and the chosen slider with its value in a box
(tapped to type, double tapped to reset, §5036). On the picture a
swipe across sets the chosen slider, the whole range over a width and
a fifth; a swipe up or down lists the sliders over the dimmed picture,
the one under the finger lit, and the lift picks it; a press held 0.4 s
shows the picture as it was when the module opened. The hint line
shows until the first swipe. Crop, Local and Heal keep their tools on
the picture (§5038, §5015, §5037) in the same frame. Pinching is left
to the picture at rest and to those three: a module of rows gives the
picture to its swipes.

✗ takes the edit back to where the module opened; ✓ keeps it as one
step. A control moved in a module records its step as before, and the
module closing folds them: the history is undone to the state it
opened on and the edit at ✓ recorded once, under the module's name and
its values. Where the history no longer holds that state (more than
fifty steps in one module), the edit is recorded as it is. After ✗ the
steps undone are still there to redo, as after any undo: the history
keeps no branch of its own to drop, and Redo bringing a module's work
back is no harm. Back, in a module, is ✗.

## The modules applied

`layout::applied` lists the modules whose controls the edit sets
otherwise than the edit a fresh open starts from (`mono::start`, kept
in the session), in the order the develop applies them: the raw's and
the highlights (Advanced), the repairs, the detail (the denoise comes
before the light), the light, the curve, the masks, the film look,
the crop, then the finish as `mono_look::finish` takes it (vignette,
solarize, grain, the print's colour) and the borders last. Each row
says its values ("Exposure +0.35 EV, Contrast +12"; "2 masks").

The eye draws the picture with that module as at the start and keeps
the edit; the sheet closed, the picture is drawn as it is. The bin sets
the module back as at the start, one step. Both go through
`layout::transfer`, which sets a module of one edit as it is in
another, control by control by id, choices and switches first since a
slider waits on them; the masks, the patches and the geometry whole.
Copying an edit to other photos (§5043) is the same move.

## Kept

Every control is still the develop's own, set by its id, so an edit
means what it meant. The test of §5038 follows the modules: every
control in one module once, every module in the develop's order once,
no two controls of a module named alike; a module removed goes back to
the start and leaves the others; a module pasted from another edit
sets that module alone.

The accent is amber, #E8A33D, on black.
