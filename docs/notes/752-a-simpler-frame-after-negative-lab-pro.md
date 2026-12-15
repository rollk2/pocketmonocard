# §752. A simpler frame, after Negative Lab Pro

2026-12-15. From the owner's review of 0.7.0: "The current flow has a
lot of dupes and mixes. For example, looks include film."

Monocard grew a panel or a button with each feature. A review of the
mono build found fifteen duplicates and twelve mixes. The owner chose
Negative Lab Pro Desktop as the model: one place for each thing, and
the same panes in every view. No feature is removed. Each one has one
home, and a second door goes only where the first one is in the mono
build.

## The panels

The panels of `mono_ui::panel` are now LOOK, BASIC, FILM, PRINT, LIGHT,
DETAIL, FINISH, and ADVANCED. They follow the darkroom: the negative,
then the print, then the finish.

- HIGHLIGHTS is gone as a panel. Its **Shoulder** was the same field as
  BASIC's **Whites** (`highlights.shoulder`), so only **Whites** stays.
  **Edge inpaint** and **Radius** are in ADVANCED.
- FILM keeps the negative: the film, its development, halation, the
  edge effect, and the grain. The paper, the grade, the split grade,
  and the process are in PRINT, with **Toning** from FINISH. The paper
  grade and the process never needed a film, so they did not belong
  under one.
- BASIC keeps the six sliders a first edit needs. The curve and the
  levels are folds of it. The display transform, its five expert
  sliders, and the raw threshold are in ADVANCED.
- The rows that only went to a tab or a menu's command are gone:
  **Masks**, **Crop and straighten**, **Merge burst**, and **Merge
  brackets**. The tabs and the photo's menu have each of them.
  **Lens corrections** showed and hid the LENS panel under FINISH; the
  panel is now on the Crop tab, always.

The panels' names are kept in the settings (`panel::edit::FOLDS`) and
found by their place in `panel::NAMES`. `mono-print` and `mono-advanced`
are new names. A settings file that names `mono-highlights` folds
nothing, and nothing fails. The curve's fold, `curve-fold`, is in
`panel::OPEN`, so it is open on a first run; a settings file from
before has it shut until the user opens it.

The welcome's **Show Highlights** opened HIGHLIGHTS. It now opens BASIC
and turns the clip map on.

## Film is in FILM

The LOOK grid held None, ten looks, twelve film curves from
t3mujinpack, and the user's looks, with the camera's modes under them.
Nine of the twelve film names were also films of the FILM panel, with
another picture.

The twelve are still looks: `looks::pick` puts one on, **Strength**
fades it, and a sidecar keeps its name. They are offered by one row of
FILM, **Film curves (t3mujinpack)**, and by no tile
(`looks::FILM_CURVES`, `looks::is_film_curve`). **None** in that row
takes a film curve off and leaves any other look on.

The tiles are in three groups: **Camera modes**, **Looks**, and **My
looks** (`Mono.mode-looks`, `Mono.looks`, `Mono.own-looks`). Solar 1 to
3 and Selenium stay, though FINISH and PRINT have rows that do the
same: nobody said to drop them.

## One CAMERA window

What belongs to the camera was in five places: the **Camera modes**
tiles, the Settings page **Camera profiles**, a setting on the Editing
page, **Recipes...** in the Import menu, and **From the camera...** in
the same menu. The Import menu showed in the grid only, so the recipe
book could not be opened with a photo open, where **From this photo**
needs one.

**Camera...** in the left pane, in every view, opens one window with
three tabs: **Photos**, **Recipes**, and **Modes**. Each tab is the
window it was (`CameraWindow`, `RecipesWindow`, and `ModesWindow` over
`MonoProfiles`), with the same row of tabs in its header
(`mono-ui/ui/tabs.slint`). A tab asked for shuts the other two and opens
its own (`camera-show` in `app.slint`), so the Rust side of each window
is as it was. A build without `mono-usb` has no Photos tab.

The Settings sheet has no Camera profiles page. Its Editing page has a
**Camera modes...** button that opens the Modes tab. A settings file
that names the old page opens the first one
(`settings::category_named`). The test chart is drawn by the app's
window, not by the Settings sheet.

## One import window

A card had two windows: the camera window (§751), with pictures and
marks, and the import sheet, with **Verify against the card** and
**Add in place**. The guide told the user to close the one to use the
other.

The camera window is now the import of the mono build, where it is
compiled (`mono-usb`). **Import...** and Ctrl+Shift+I open it.

- A folder is a source as a card is. **Choose folder...** hands it to
  `usb::folder_in`, and `usb::disk::Card::folder` lists every photo
  under it, where a card lists its `DCIM` folder alone. It is imported
  from where it is, by the stock import with the chosen files, as a
  card is.
- **Verify against the card** is the sheet's own switch
  (`import-verify`), which `panel::import::options` already read for a
  card. It shows for a card or a folder, not for a camera on the cable,
  whose import is checked against a temporary copy.
- **Copy** and **Add in place** show for a card or a folder. Add in
  place adds the window's folder as a root (`roots::add_and_open`), as
  the sheet did. The window opens on Copy each time.
- A card that is in the reader when the window opens with nothing to
  read is looked for on a thread (`camera::look_for_a_card`), as the
  sheet looked for one.
- **A Lightroom catalog...** is in the window's **...** menu.

The sheet's button **Delete N frames from the card**, for a card whose
photos are all imported, has no twin. In the window, show all the
photos, select them, and import them: none is copied again, and each is
compared and deleted, by the same code.

The import sheet is still in the tree: the stock build uses it, and so
does a mono build without `mono-usb`, for a card and from the menu.
**Open folder...** stays.
