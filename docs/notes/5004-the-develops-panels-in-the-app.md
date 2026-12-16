# §5004. The develop's panels in the app

2026-12-15. Follows §5002. The app had three controls of its own
(exposure, contrast, a look). The aim now is the RAW develop first;
looks and recipes wait.

## Monocard's panels, as data

`mono_ui::panel` already holds the desktop's panels as data: each
control's id, label, kind, range, step, shown scale and places, unit,
default, and whether it is on (`PANELS`, `rows`), and a setter by id
(`set`). mono-ui names no toolkit, so the app reads the same list:
`android_engine::panels` hands Kotlin the rows of four panels, BASIC,
LIGHT, DETAIL, and HIGHLIGHTS, the develop proper, and sets a control by
id. LOOK, FILM, and FINISH are left out for now. The app draws a tab a
panel and a row a control, so a control added to the desktop's panel
appears on the phone with its range and default, with no Kotlin change.

What the app leaves out of those panels:

- **The view's controls** (`Row::View`: the zone view, the clip map),
  which change what the window paints, not the edit; the app paints the
  CPU finish and has nowhere to show them yet.
- **Buttons, notes, the curve, and the expert scales**, which want a
  drawing of their own.
- **The learned denoisers** (Fast, Best), which need ONNX Runtime, which
  the app does not ship (§5001); neither offered nor taken.
- **A section title with nothing under it** once those are out.

Every fold is open: the phone shows a panel as one scrolled list.

A step is recorded under `mono_ui::panel::describe`'s words, the
desktop's history labels.

## A move that changes the develop

A control whose move leaves the develop's steps alone finishes from the
kept develop (§5002, 0.3 to 0.7 s on the phone): exposure and contrast
were timed so. One that changes them asks for a full develop, 2 to 7 s:
the local contrast was checked to (`local.amount`), and the Hard look's
own local contrast took 7.3 s (§5002). Which controls do is the steps'
answer (`stages::stages`), not a list the app keeps.

So while such a slider moves, the picture is the reduced develop's, the
edit's thumbnail at 2048 as the editor makes it (`reduced::develop`,
`edited_pictures::make_mono`, about 1.5 s on the phone), marked as such
(`Picture::exact` false); letting go records the step and develops in
full. The reduced develop reads the raw again, so the app keeps the
document's descriptor open while the frame is.

Of moves queued while the engine works, only the last unrecorded one is
shown; every release is recorded, in order.

## On the phone

R0000033 (ISO 20000) opened in 4.7 s; the four tabs show the panels'
rows, the denoise offers Off, Profiled, and Wavelet, and its sliders
are off while it is. Undo after a move puts the control back and offers
Redo. The app's RSS stood at 611 MB.

The denoise is the slow control. A choice records at once, so it
develops in full with nothing shown meanwhile: Profiled took 23.4 s,
Wavelet 13.8 s. A slider on the move showed the reduced develop in
2.4 s, and the full develop after the release took 12.5 s. The reduced
develop leaves the profiled denoise out (`Skip::Reduced`), so what it
shows of a denoise move is the rest of the edit, not the denoise.
A denoise seen at the size the phone shows it, in a second or two, is
the next question for the develop on the phone.

