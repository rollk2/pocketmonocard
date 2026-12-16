# §5010. The gallery, and the trash

2026-12-15. The app opened a raw only through Android's document picker,
where the phone's DNGs sit among its JPEGs in a list hard to find one
in. The user asked for a gallery to open from, and for a photo to be
deleted from it while editing: culling as one goes.

## The gallery

The app's first screen is a grid of the phone's monochrome DNGs, newest
first, read from MediaStore's images: a DNG by its MIME type or its
name, monochrome by its header alone (`android_engine::gallery::
is_monochrome`, core's `dng_monochrome`; the phone's GR III color raws
are left out), kept across starts by item and date in the app's preferences, since
reading every DNG's header took 22 to 31 s at a cold start. A tile's
picture is the camera's own preview in grey (`gallery::thumbnail`, the
engine's thumbnail), two read at a time, 48 MB of them kept in memory
and every one as a JPEG in the app's cache; a dot marks the
raws edited here (`Engine::has_edit`). A tap opens one; Back and Gallery
go back to the grid. Files still opens one from anywhere, through the
picker. The app asks `READ_MEDIA_IMAGES` at the first start.

## The key of an edit

An edit is a sidecar named by a hash of its document's address (§5002).
The picker's documents and the gallery's media items are two addresses
for one file, so the key is now the media item's, the picker's document
taken to it (`MediaStore.getMediaUri`) where it can be. Edits keyed by
a picker's document before this are not found under the gallery's key.

## The trash

A long press on a tile, or Delete in the editor, moves the raw to
Android's trash (`MediaStore.createTrashRequest`): it leaves the phone's
galleries at once and stays 30 days, as the user chose, after Android's
own confirmation. Where the camera wrote a JPEG of the same name in the
same folder, the app asks first whether it goes too: the raw alone, or
both. A raw gone takes its edit with it (`Engine::forget`, which also
lets the frame go where it is the open one), and the editor opens the
next raw of the gallery, or goes back to it after the last.

The raws on the phone are other apps' (GR WORLD, Image Sync), so a
trash needs the user's yes each time; the app writes nothing itself.

## On the phone

The gallery showed the 29 monochrome DNGs of GR WORLD and the test copy,
the GR III ones left out. A start: the list in 22 s the first time
(every header read), 7 s after, the thumbnails from the cache at once.
A copy of R0000024 with its JPEG, put in `Pictures/pm-test` for the
test, opened from its tile; Delete asked DNG and JPEG, DNG only, or
Cancel; DNG and JPEG brought Android's "move 2 photos to the trash?"
with both pictures; allowed, both left the folder and the editor opened
the next raw. The user's own raws were not touched.

