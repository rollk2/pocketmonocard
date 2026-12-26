# §5041. Share from the gallery

2026-12-26. A long press on a tile chooses it, and while any is chosen
a tap chooses or lets go; the bar then reads the count, Share, and
Delete (one photo at a time, as before, since the trash asks the system
per photo). Share opens each chosen photo in turn, exports it under
its edit at the export's settings (`export::Settings::default()`, what
Export writes), lets the frame go, and hands the JPEGs to Android's
share sheet through a `FileProvider` over the cache's `share/` folder,
emptied at each share. Nothing else: the files are not written to the
export folder. A photo that fails is named in the message and the
rest are shared.

The engine's export takes borders for a share in place of the edit's
own (`export_shared`, §5042); without them it is Export's.

The long press chose to delete a photo before; it now chooses, and
Delete is in the bar. The editor's own Delete photo, under More, is as
it was.
