# Import

Monocard copies photos from a memory card, from a folder, or from a Ricoh GR IV Monochrome on a USB cable. It writes nothing on the card or the camera. It deletes photos from a card only when you turn on **Delete from the card after import**. On a Mac, use Cmd where this guide says Ctrl.

## Import from a card or folder

1. Put the card in the reader. The [camera window](#the-camera-window) opens with the card's photos. Or click **Import...** in the left pane, or press **Ctrl+Shift+I**.
2. To import from a folder, click **Choose folder...** at the top of the window. The window lists the photos of the folder and of its subfolders.
3. Set the rows at the right.
4. Select photos and click **Import selected**, or click **Import all**.

| Row | What it does |
| --- | --- |
| **Copy**, **Add in place** | **Copy** copies the photos. **Add in place** adds the folder to the library where it is. See [Add a folder in place](#add-a-folder-in-place) |
| **To** | The folder that the photos go into |
| **Folders** | Folders to make inside **To**, as a pattern. Leave it empty for none |
| **Name** | The new file name, as a pattern. `{name}` keeps the camera's name |
| **Preset** | A preset to apply to each imported photo |
| **Backup** | A second folder that gets a copy of every file. **Clear** takes it off |
| **Verify against the card** | Compares photos already in **To** with the card or the folder, byte for byte |
| **Delete from the card after import** | Deletes each photo from the card or the folder after its copy is checked. Off each time the window opens |

The line below **Name** shows where the first photo goes. **Import all** counts only the photos that are not imported yet.

With no camera and no card, the window says so. If a card is in the reader already, the window finds it.

### What is copied

- DNG files of a monochrome sensor, and monochrome JPEG, PNG, and TIFF files.
- The camera's JPEG of a raw, with the raw's new name.
- An `.xmp` file, with the photo that it belongs to.

Videos and other files stay on the card. With **Hide color photos** on, color photos stay on the card too.

### Patterns

| Token | Becomes |
| --- | --- |
| `{date}` | The day of the photo, such as `2026-09-24` |
| `{yyyy}` `{mm}` `{dd}` | The year, the month, and the day |
| `{name}` | The camera's file name, without its extension |
| `{camera}` | The camera model |
| `{seq}` | The number of the photo in this import, such as `0001` |
| `{folder}` | The photo's folder under **From** |

A `/` in **Folders** makes a folder in a folder, such as `{yyyy}/{date}`.

### Checks

Each copy is read back and compared with what was read from the card. If a file fails, the import stops and names it. Run the import again to continue.

A photo that you imported before is not copied again. Monocard looks for it in **To** and in the library. The line at the top of the window says how many photos there are and how many are imported, and each imported photo has the mark **Imported**. A file is never written over: a new file with a name that is taken gets `-1` after it.

### A card opens the camera window

The camera window opens by itself when you put a card in the reader. It does not open over another sheet or a menu, or during an import or an export. A card that is in the reader when Monocard starts does not open it. When you take the card out, the window shows that it is gone. To keep it closed, turn off **Open the import when a card or a camera is connected** in [Settings](settings.md#library).

### Delete from the card after import

Turn on **Delete from the card after import** to empty the card as you import.

- A photo, its JPEG, and its XMP are deleted only after their copies, and their backups, are checked.
- A photo that you imported before is compared with its copy byte for byte first. If they differ, the photo stays on the card.
- If the JPEG or the XMP of a photo was not copied, because its name was taken, the photo stays on the card with it.
- Videos and other files stay on the card.
- The files are deleted, not moved to the trash. This cannot be undone.

To delete photos that are imported already, set **Show** to **All**, select them, and click **Import selected**. They are not copied again. Each one is compared with its copy and then deleted.

For a camera on the cable, the window cannot delete photos: the camera refuses it over the cable.

To stop an import, click **Stop** in the window, or **Stop import** in the left pane. The photo in hand is finished first.

## Add a folder in place

To add a folder to your library without a copy:

1. Click **Import...** and then **Choose folder...**, and choose the folder.
2. Choose **Add in place** at the right.
3. Click **Add in place**.

The folder becomes a [root](library.md#roots). **Open folder...** in the left pane opens a folder without adding it.

## The camera window

Click **Camera...** in the left pane to open the camera window. The button is there in every view. The window has three tabs:

| Tab | What it has |
| --- | --- |
| **Photos** | The photos of the camera or the card, to import. This section describes it |
| **Recipes** | The [recipe book](looks.md#recipes) |
| **Modes** | The looks fitted to the [camera's picture modes](looks.md#the-cameras-picture-modes), the sensor's noise, and the test chart |

The camera window shows the photos of a card in a reader, of a folder, or of a Ricoh GR IV Monochrome on a USB cable, on a Mac, on Linux, and on Windows. Other cameras on a cable are not offered. Photos from a card or a folder are imported from where they are; photos from a camera go through a temporary folder. This import has had little testing, and none with a camera on Linux or Windows.

1. Connect the camera with a USB cable and turn it on. The camera window opens.
2. Wait for the list. It can grow for some seconds. If photos are missing, click **Read again**.
3. Set **To**, **Folders**, **Name**, **Preset**, and **Backup**, as for a card.
4. Select photos and click **Import selected**, or click **Import all**.

![The camera window with rows of photos by day](images/camera-window.webp "The camera window")

**Import all** leaves out the photos that are marked **Imported** and the ones that the window does not show. The window closes when the import ends without a fault. After a stop or a fault, it stays open and its marks show what is left.

| In the window | What it does |
| --- | --- |
| **Show** | **All** photos, or **Not imported**. The window keeps your choice for the next time |
| **Sort**, **Tile size** | The order and the size of the pictures |
| **Choose folder...** | Lists the photos of a folder in place of the camera's or the card's |
| **Read again** | Reads the list again |
| **...** | **A Lightroom catalog...** |
| Click, Cmd+click, Shift+click, Cmd+A | Select one photo, add or remove one, select a range, select all |
| Arrow keys | Go to another photo |
| **Space** | Selects the photo, or clears it |
| Double-click, or **Return** | Shows a larger picture. The arrow keys go to the next one |
| **Esc** | Closes the larger picture, then clears the selection, then closes the window |

The window opens by itself one time for each connection, but not over a sheet or a menu, or during an import or an export. To open it yourself, click **Import...** or **Camera...** in the left pane. To keep it closed, turn off **Open the import when a card or a camera is connected** in [Settings](settings.md#library).

### What is imported from the camera

- Only DNG and JPEG files are offered. Other files stay on the camera, and the window counts them.
- A DNG and a JPEG with the same name in the same folder are one photo.

The photos are copied to a temporary folder first, so the disk needs room for them twice. Each temporary copy must have the size that the camera gives. The import is checked against that copy and not against the camera.

If you click **Stop** during the copy from the camera, or disconnect the camera, nothing is imported.

On Linux and Windows the pictures in the window are the camera's own small thumbnails, so they look soft at a large **Tile size**.

### Camera access on Linux

Linux lets only the system open a USB device unless a udev rule allows you. If the window says that Monocard may not open the camera, install the rule that comes with Monocard, then disconnect the camera and connect it again:

```sh
sudo install -m 0644 70-monocard-camera.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=usb
```

The file `70-monocard-camera.rules` is in the unpacked tarball, beside `install.sh`. In the AppImage it is in `usr/share/doc/monocard`: run the AppImage with `--appimage-extract` to get it. Or make the file yourself, with this one line:

```text
SUBSYSTEM=="usb", ENV{DEVTYPE}=="usb_device", ATTR{idVendor}=="25fb", ATTR{idProduct}=="2127", TAG+="uaccess"
```

If the window says that another program has the camera open, the file manager may have opened it. Unmount the camera there, then click **Read again**.

### Camera access on Windows

There is nothing to install. Windows installs its own driver for the camera when you connect it the first time, and Monocard uses that driver. If you replaced the driver with WinUSB (for example with Zadig), Monocard uses WinUSB. If the window says that another program has the camera open, close the Photos app or the other import program, then click **Read again**.

Monocard does not take pictures with the camera, change its settings, delete its photos, or connect to it by Wi-Fi.

## A Lightroom catalog

Click **Import...**, then the **...** button at the top of the camera window, and choose **A Lightroom catalog...**. It reads a Lightroom Classic catalog (`.lrcat`). Quit Lightroom first.

Choose the catalog, and set the folders that were not found. Click **Check** and then **Write**.

It brings ratings, flags, color labels, keywords, titles, captions, crops, virtual copies as versions, stacks, and collections, and adds the folders as roots. Tone and color settings come as a step in the history, but the develop of a monochrome photo does not use them.

The import does not check whether a photo is monochrome. It writes `.mcd` files beside the color photos of the catalog too.

A photo that you edited or rated in Monocard is left as it is, unless you turn on the switch to write over it.
