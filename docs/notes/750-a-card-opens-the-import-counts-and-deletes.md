# §750. A card opens the import, counts what is imported, and can delete

2026-12-13. From the user's use of 0.5.0 with a card in a reader.

## What the user saw

- A card put in the reader opened nothing. Only a camera on the USB
  cable opened a window by itself.
- The sheet said **Import 255 frames** for a card of which most frames
  were imported before. The run copied only the new ones, and its last
  line said so, but nothing before the click did.
- The camera window marked no photo **Imported**. The app in use was
  0.5.0, whose library index is schema 18; 0.5.2 had written schema 19,
  so 0.5.0 opened no index and found no photo in it. A current build
  reads it. Nothing in the code is changed for this.

## A card opens the sheet

`mono::card` reads the folders volumes are mounted under every 2 s on
a thread of its own (`import::volumes`, so `GREYCARD_MOUNTS` works for
a test). A volume seen for the first time is asked once for a `DCIM`
folder. A new one opens the sheet with that folder as **From**, under
the camera window's rule (`mono::popup`): not over a sheet or a menu,
not during an import or an export, and only with the setting on. The
setting is the camera window's, renamed **Open the import when a card
or a camera is connected**, and shown in every Monocard build.

A card in the reader when the window opens is not offered.

Ceiling: a poll is up to 2 s late. The system's mount notices
(DiskArbitration, udisks, `WM_DEVICECHANGE`) are at once, at three
times the code, one for each system.

## The count before the click

Once the source is read, and each time the folders change,
`import::imported_before` counts the frames a run would not copy,
with the run's own test (`Run::imported_as`: the same bytes under
**To**, or a copy the library knows). The note under **From** adds
"N imported before, not copied again", and the button counts the new
frames. The run still checks each frame itself.

## Delete from the card after import

A switch, off each time the sheet opens, as **Verify** is. With it on:

- A frame and its companions go from the card after their copies, and
  their backups, are made. A new copy is read back against the card's
  hash, so it is whole.
- A frame imported before is first compared with its copy byte for
  byte, since the check that found it read 64 KiB at each end alone
  (unless **Verify** was on). One that differs stays.
- A frame whose JPEG or XMP was not copied (its name was another
  file's) stays with them, so the two still meet on the next import.
- A frame whose copy is outside **To** (the library holds it) goes, and
  its companions stay: the import did not copy them.
- Videos and other files the scan leaves stay.
- A file the card refuses is said in the log and in the last line.

The files are removed, not moved to the trash: a trash on the card
keeps the space taken.

The camera window does not offer it. The GR IV refuses a delete over
the cable (camera-connection.md).
