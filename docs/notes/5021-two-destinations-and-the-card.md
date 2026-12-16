# §5021. Two destinations, and the card

2026-12-15. The first stage of the user's brief for importing from the
GR IV Monochrome over Wi-Fi: before any camera, where imported raws and
exported JPEGs go, as two settings, the phone's microSD card among the
choices. Exports went to a folder written into the code, Pictures/Pocket
Monocard on the phone's own storage.

## The settings

The gallery's Settings shows two destinations, Imports and Exports,
each a storage volume, a root and a folder under it
(`Destinations`, kept in the app's preferences). The volumes are those
`MediaStore.getExternalVolumeNames` gives, the phone's own first, each
under the name the phone gives it (`StorageVolume.getDescription`); a
card's is its owner's label, "2TO" on the test phone, so it is shown as
"2TO (microSD)". The roots are Pictures/ and DCIM/ alone, the two
MediaStore's images collection writes under; the folder typed is
cleaned of empty parts, "." and "..", and characters a card's FAT will
not take. Exports default to Pictures/Pocket Monocard on the phone's
storage, as before, so nothing changes for one who sets nothing; imports
to DCIM/Pocket Monocard there.

A destination is written through MediaStore on its own volume
(`MediaStore.Images.Media.getContentUri(volume)`) with RELATIVE_PATH,
pending while the bytes go and taken back out if the copy fails, so a
file is there whole or not at all. The limit to Pictures/ and DCIM/
held: nothing in this stage needs another root.

## The card in the gallery

The gallery's query was already the whole of MediaStore's external
volume, the card's items with the phone's: the test phone's card held
1381 images, among them some 250 color DNGs of other cameras, which the
gallery read and left out as it does on the phone's storage. No change
to the query was needed. A monochrome DNG copied to the card's
DCIM/pm-test showed in the gallery and opened.

Opened from the card and from the phone's storage, the same raw
(R0000024), twice each:

| | reduced picture | full develop |
|---|---|---|
| phone's storage | 3.19, 3.18 s | 7.26, 7.25 s |
| microSD card | 3.82, 3.00 s | 7.98, 7.09 s |

The first read of the card's copy costs about 0.6 s more; once in the
file cache, nothing.

## The card taken out

Unmounted (`sm unmount`, as a card taken out without warning is):

- The card's raws leave MediaStore's results, so the gallery no longer
  shows them, and their edits stay: put back, the card's DNG had the
  same media id (191318), so its edit's key, and opened at the
  exposure it was left at.
- An export to the card fails before the develop, with "The microSD
  card is not in the phone (volume 6464-3063): nothing was written",
  and nothing was written anywhere else. The settings keep the
  destination and say the card is not there.
- The app was killed. Android's vold, unmounting, kills every process
  that keeps a file of the volume open, and the app keeps the open
  raw's descriptor, which the reduced develop reads again (§5002). The
  app now listens for the card going (`ACTION_MEDIA_EJECT`,
  `ACTION_MEDIA_UNMOUNTED`, `ACTION_MEDIA_BAD_REMOVAL`), which comes
  about half a second before the kill: where the open raw is on that
  volume, its descriptor is let go at once, the frame closed, and the
  gallery shown with "The microSD card was taken out: … closed. Its
  edit is kept." Tried again, the app stayed, and showed it.

A tile's thumbnail being read from the card at that moment holds a
descriptor for a fraction of a second; it was not tried.

## On the phone

A JPEG exported to the phone's storage, Pictures/Pocket Monocard, in
1.6 s; another to the card, Pictures/pm-test, in 1.6 s, each where
MediaStore said. The test files and folders were deleted after, and
the debug app's exports set back to their default.
