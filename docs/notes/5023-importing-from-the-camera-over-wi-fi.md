# §5023. Importing from the camera over Wi-Fi

2026-12-16. The third stage of the brief: the GR IV Monochrome's photos
listed over its Wi-Fi (§5022) and imported into the Imports destination
(§5021), a ledger of what was imported making the list a delta. All of
it is the app's Kotlin; the engine is untouched.

## Joining the camera's network

`CameraLink` asks Android for the camera's network by name and
password (`WifiNetworkSpecifier`, a network with no internet, not asked
to have it) and opens every request to the camera on that network alone
(`Network.openConnection`): the phone's own traffic stays on its own
networks. Android asks the user once, then remembers the app and the
network. Four things the phone showed:

- The camera offers WPA2 and WPA3 together, and turned a WPA2
  connection away at once, as GR WORLD's WPA3 one went through: the
  app asks for WPA3 alone.
- Android 17 lets an app reach a device of the local network only with
  the user's leave (`ACCESS_LOCAL_NETWORK`, "devices of the local
  network", not location): without it the camera, answering the shell,
  never answered the app. The app asks for it at Connect.
- Just joined, the camera's server did not answer for some seconds: the
  app asks again for about fifteen, then offers Read again.
- The camera's Wi-Fi is GR WORLD's: GR WORLD turns it on over
  Bluetooth, and while it runs it takes the network back; when Android
  gave the network to the app, the camera's Wi-Fi went off within
  milliseconds. With GR WORLD forced to stop, the camera's Wi-Fi stayed
  and the app joined it. The screen says so. Turning the Wi-Fi on
  from the app would be a Bluetooth write, which camera-connection.md
  forbids ("Never send"); that is the user's decision, not taken here.

No location permission is asked, for Wi-Fi or anything else, as the
user wanted. Cleartext HTTP is allowed to 192.168.0.1 alone
(`network_security_config.xml`).

The network's name and password are typed once and kept in the app's
preferences, out of its backups. The camera shows no Wi-Fi QR code:
the one it shows, beside "Install and start GR WORLD", read with ZXing
in a first try, is a link to download GR WORLD. GR WORLD reads the
password over Bluetooth, and the camera gives it in `/v1/props` only
to a phone already on its network. A QR reader was taken out again,
and ZXing with it, so the app adds no dependency. Where a user finds
the password the first time is left open.

## The camera screen

Camera, from the gallery: the camera's model, firmware and battery,
then its photos, both stores, each with the camera's 720x480 JPEG for
a tile. By default the photos never imported alone; Show imported lists
them all, and an imported one can be chosen and imported again, as the
user wanted. Select all, None, a tap to choose. A camera JPEG beside a
raw of the same name goes with its raw when "JPEG of a raw too" is
ticked, off by default, and is not listed on its own; a JPEG with no
raw is listed and imported as any photo.

## The ledger

`Ledger`, SQLite in the app's `databases/imports.db`, one row a photo
imported: the key §5022 settled (a hash of the camera's model and serial
number, the file's name, its capture time as `/info` gives it, its size
in bytes), the store it came from, the volume and path it went to, and
when. A photo trashed or deleted from the phone keeps its row; the
delta is "not in the ledger". The ledger is written without a
write-ahead journal, so the file is whole, and Auto Backup carries it
with the edits and the destinations (`backup_rules.xml`), not the
camera's password; Settings saves it to a file of the user's choice and
reads one back, adding the rows it lacks.

## The import

A batch runs in a foreground service (`ImportService`, data sync), with
a notification and the screen's "Copying 2 of 3 · R0000868.DNG · 20 MB"
and Stop. A foreground service keeps the process, not the CPU nor the
Wi-Fi radio awake with the screen off: the batch holds a partial wake
lock and a low-latency Wi-Fi lock while it runs, let go when it ends.
Each file is downloaded to the app's cache, checked against the size
`/info` gave (a short or long file is an error), written to the Imports
destination through MediaStore (§5021), then put in the ledger, under the
name MediaStore wrote it with (it names a file anew where the name is
taken, "R0000176 (1).JPG"): a file that fails is neither written nor
recorded. The camera's network lost, or a card taken out, ends the
batch rather than failing every file left. When a batch ends the
gallery reads itself again.

## On the phone

The GR IV Monochrome 1.11 held R0000176.JPG in its memory and R0000868
and R0000871 (DNG) on its card. Joined in WPA3 once GR WORLD was
stopped, the screen listed the three with their thumbnails; all three
imported in 12 s into DCIM/Pocket Monocard, their sizes the camera's,
R0000868 byte-identical to GR WORLD's copy. The two raws showed in the
gallery without a restart and opened in the editor. R0000871, moved to
the trash from the gallery, stayed marked imported: the camera screen,
joined again in 9 s without Android asking, showed 0 photos by
default, and the three marked imported under Show imported. R0000871
chosen there was imported again, in 7 s.

The ledger saved to a file in Downloads through Android's picker: three
rows, each with its key, store and path; read back, it added none, all
three being there. The file was deleted after. Not tried: a batch going
on with the screen off.
