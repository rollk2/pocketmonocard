# §5037. Heal and Clone

2026-12-24. Snapseed's Healing, from the edit's own retouch
(`greycard_edit::retouch`): a HEAL tab after MASKS, with Heal or Clone
and a brush size. A finger that lifts where it touched heals a spot,
one that moves brushes a stroke; each is a patch of the edit and one
step, so Undo takes the last off, and Remove last does the same as a
step of its own. Fill stays out: it needs a model the app does not ship.

## What the engine lacked

Nothing of the retouch itself. The patch, its region, the source search
and the heal or clone are the engine's, and the develop already applies
the retouch before everything else of the mono develop (`mono::stages`),
so a patch is in the export as in the view. The app crate gained
`retouch.rs`: a patch from view points and a view radius, added and
taken off by index, and the patches back on the view with their sources.

One thing the desktop does that the app did not: keep the source a
develop chose. A patch is recorded without a source (`source: None`);
the develop looks for one and hands it back (`Walked::sources`), and the
desktop puts it into every state that has the patch, without a step
(`Sidecar::take_sources`, §724). The app's develop dropped it, so every
develop would have searched again, and the kept develop, made for the
edit without the source, would never have served the edit with it.
`develop_held` now hands the sources back with the picture; the session
puts them into the sidecar and keeps the develop under the edit with
them. A test on a real raw (ignored without `MONOCARD_DNG`) says the
source is taken, no step is added, the develop is kept for the edit
after, and undo and redo carry the patch with its source.

## The touch

The tap and the stroke are one detector, nearest the content after the
brush: a second finger before the first moves leaves the gesture to the
pinch. On the HEAL tab a tap is always a patch, so the loupe's double
tap is not there; zoomed, one finger heals rather than moves, and two
fingers move. The patches are drawn as outlines (a circle, a stroke's
sides and round ends) so the picture shows through, and their sources
as fainter ones joined to them once the full develop has chosen them;
zoomed they are not drawn.

On the phone, on R0000024: a spot healed and its source drawn when the
full develop landed, 2.5 s after the tap; a stroke along a crack in the
table removed it, 2.8 s; undo brought the crack back, redo took it
away; a Clone spot found its source; the patches came back with the
raw reopened.
