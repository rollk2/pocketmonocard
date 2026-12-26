# Monocard Pocket changelog

The Android app's releases, newest first. The desktop editor's are in
[changelog.md](changelog.md); the two number their versions apart. A
release on GitHub carries its version's section.

## 0.5.0

Monocard Pocket 0.5.0 puts the editor in modules, one full screen at
a time, adds toning, grain and film looks, and shares photos from the
gallery, with borders and an edit copied from one photo to others. It
installs over earlier releases and keeps your edits.

### The editor

- **Modules in place of the tabs.** A photo opens alone on the screen,
  with Back, Undo and Redo above and Tools, Export and More below.
  Tools lists the modules by kind of result; a module opens full
  screen, a swipe sideways changes its control, up or down picks
  another, a hold shows the photo before it; ✗ leaves it as it was, ✓
  keeps it as one step. More lists the modules applied, each with an
  eye to see the photo without it.
  ([§5039](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5039-the-editor-by-modules.md))
- **Toning.** Monocard's split toning (hues, amounts, balance, the
  presets) and its six toner baths.
  ([§5044](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5044-the-toning-module.md))
- **Grain.** Amount, size, roughness and the film speed it imitates.
  ([§5045](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5045-the-grain-module.md))
- **Film looks.** The built-in looks and your own `.cube` LUTs,
  imported once and kept, applied with a strength, deleted, and any
  look exported as a `.cube` for another app.
  ([§5046](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5046-the-film-module.md))
- **A quicker first picture.** A raw shows developed in about 1.3 to
  2.5 seconds where it took 1.8 to 3.1; with the profiled denoise on,
  the picture shown while a develop control moves now has the denoise
  in it, so it no longer turns noisy until the full develop lands.
  ([§5047](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5047-speed-the-first-picture-and-the-denoise-on-the-move.md))

### The gallery

- **Share.** A long press chooses photos; Share exports them and
  opens Android's share sheet.
  ([§5041](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5041-share-from-the-gallery.md))
- **Borders at share time.** Share can put a border on the shared
  files alone, by ratio and side, its grey from black to white,
  without touching the edits.
  ([§5042](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5042-borders-at-share-time.md))
- **Copy and paste an edit.** Copy edit under More, then Paste on
  photos chosen in the gallery, module by module; each paste is one
  step, undone in the editor.
  ([§5043](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5043-copy-and-paste-an-edit.md))

### The camera

- **Newest first.** The camera's photos are listed newest first, its
  memory and card merged.
  ([§5040](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5040-the-cameras-photos-newest-first.md))
- **A file cut short is tried again.** In an import, a file whose
  transfer is cut short is tried once more before it counts as
  failed.
  ([§5049](https://github.com/rollk2/pocketmonocard/blob/monocard/docs/notes/5049-a-batch-with-the-screen-off.md))

### Limits

- Tested on one RICOH GR IV Monochrome, firmware 1.11, and one Android
  17 phone. A batch of 24 raws imported whole with the screen off, the
  phone on its charger; on battery it is not tried yet.
- Ricoh does not publish the camera's Bluetooth and Wi-Fi interfaces;
  the app relies on the community's reading of them and on what GR
  WORLD was seen to do. The app writes three values to the camera over
  Bluetooth: the one that turns its Wi-Fi on, the one that starts it
  from off, and the phone's name when pairing. It only reads over
  Wi-Fi.
- With the profiled denoise on, the picture shown while a develop
  control moves takes 3 to 6 seconds on a high-ISO raw, against about
  2 before, the price of the denoise in it.
- A copied edit lasts while the app runs.
- The editor opens monochrome DNGs only. The app runs on arm64 phones
  with Android 12 or later.
