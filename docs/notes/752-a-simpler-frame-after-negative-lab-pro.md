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

## The view switches, for now

Zone view, Zones, Clip map, Surround, Picture, and Paper proof change
the screen and not the photo. They are rows of a **View** fold at the
end of FINISH (`view-group`, open on a first run), and of no other
panel. They go to a View menu when the window below exists.

## The frame: a design for Monocard's own window

The owner decided that Monocard gets its own window on the Greycard
engine crates, in place of more `Mono.only` conditions in the shared
`app.slint`. So the frame is not built there. This is its design, for
that window. A first build of the right pane's parts was made and taken
out again (commit 1cc5addd, and its revert): `mono-ui/ui/frame.slint`
in that commit has `MarksBar`, `EditFoot`, and `ViewButton`, with
tests, and can be taken from the history.

### Panes

- **Top bar**: Grid (G), Frame (D), Compare (V), and Before/After
  (A, B, S). A View menu: Zone view (Z), Zones, Clip map (C), Clip
  warnings (J), Focus peaking (Shift+J), Paper proof, Surround, and the
  camera's JPEG or the developed picture.
- **Left pane, the same in every view**: the navigator; tabs Folders,
  Filter, Metadata; roots, folders, collections, and the export queue.
  At the foot: Import, Camera, Export, then Settings, Help, and Report
  a problem.
- **Center**: the photo or the grid, the filmstrip, and a toolbar under
  the photo: turn, crop, flag, stars, label, zoom, Fit.
- **Right pane**: the scopes; tabs Develop, Crop (with the lens),
  Masks, Retouch, History (history, snapshots, versions, presets); the
  panels; a fixed foot with Copy, Paste, Sync, and Reset.

### Where each Cull feature goes

| Today, in the Cull tab | In the new window |
| --- | --- |
| Stars, flags, labels | The toolbar under the photo; the keys stay |
| Picture: Camera JPEG or Developed | The View menu |
| Turn | The toolbar |
| Show (the filter bar) | The left pane's Filter tab |
| Compare 1, 2, 4 | The top bar |
| Move on after a mark | The toolbar's menu |
| Move rejects, Delete selection, Delete rejects folder, Move back, the archives' rejects | The photo's menu and the Folders menu |
| METADATA | The left pane's Metadata tab |

### What the first build showed

- A mark can send the key the keyboard has for it (`meta-key`), so a
  click acts on the selection as the key does. Fourteen marks fit the
  right pane at 16 to 19 px each.
- Copy, Paste, Sync, and Reset need no new code: `copy-asked`,
  `paste-asked`, `sync-open-asked`, `sync-quick-asked` for a middle
  click, and `menu-reset`.
- The view rows can stay rows of `panel::PANELS` under a name that is
  not in `panel::NAMES`: `panel::set` and the keys reach them, and no
  panel shows them.
- The export sheet can open short (the preset, a line on the file, the
  folder, Export) with its rows under Options, by hiding the scroll
  pane that holds them; the rows need no condition each.
- The stock window places its parts by their own coordinates (the left
  pane, the grid, the edge arrows), and keeps one order and one set of
  heights for the left pane's lists for each view
  (`panel::order::VIEWS`). A top bar, a toolbar, and a library-only
  left pane are easier in a new window than as conditions there.

**Open folder...**, **Report a problem...**, and the Export defaults of
Settings stay. Looks and presets are still two things.
