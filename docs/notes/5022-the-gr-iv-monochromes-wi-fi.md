# §5022. The GR IV Monochrome's Wi-Fi

2026-12-15. The second stage of the brief for importing over Wi-Fi: the
camera's HTTP interface probed on the user's GR IV Monochrome, before
any import is written, since the routes in camera-connection.md had
been seen on a GR IV HDF alone. Only the GET routes the brief names were
called, with `?storage=` and `?size=` on them; nothing that shoots,
changes a setting or deletes.

## How it was reached

The phone joined the camera's network (WPA3, 2.4 GHz, the camera at
192.168.0.1, the phone given 192.168.0.7). GR WORLD had made that
connection, as an app's network request (`WifiNetworkSpecifier`): the
phone's other processes had no route to the camera, and the probe went
out through the interface itself (`curl --interface wlan0`, from adb
over USB, the phone having left the network adb used). The app's own
import will make its own request and bind its traffic to that network
(stage 3).

## What answers

Firmware 1.11. Every response is JSON with `errCode` and `errMsg`; an
error comes as HTTP 200 with `"errCode": 500` in the body, so a client
reads `errCode`, not the status. The server says `Crow/0.1`, and every
response is marked not to be cached.

- `/v1/ping`: `errCode`, `errMsg`, the camera's `datetime`, in 0.06 s.
- `/v1/props`: the model, the firmware, the battery (`100`), the
  operation mode (`playback`), the still format, and `storages`, two:
  `in`, the internal memory, and `sd1`, the card, each with `equipped`,
  `available`, `writable`, `format`, `remain` and `numOfPhotos`
  (which did not match the lists: 0 on the card for two DNGs). It also
  gives the camera's serial number, MAC address, network name, and the
  Wi-Fi password in clear: none of these goes into a log or a note.
- `/v1/photos`: `{"dirs": [{"name": "100RICOH", "files": [...]}]}`, the
  card's photos alone. `?storage=in` lists the internal memory's and
  `?storage=sd1` the card's. Both stores had a 100RICOH: one name can
  be in both.
- `/v1/photos/<dir>/<file>/info`: `cameraModel`, `dir`, `file`, `size`
  in bytes, `datetime` (the capture, local, to the second),
  `orientation`, `aspectRatio`, `av`, `tv`, `sv`, `xv`, `gpsInfo`,
  `duration`, `resolution`. No store, and nothing unique to the photo.
  For a file of the internal memory it wants `?storage=in`, else
  `errCode` 500.
- `?size=thumb` and `?size=view`: the same 720x480 JPEG, 58 KB, in
  0.1 s. An unknown size answers a 51-byte error.
- `?size=full`: the file as it is on the card, `image/x-adobe-dng`, its
  Content-Length the `size` of `/info`. HTTP Range is not honoured: a
  request for the first kilobyte got the whole file with a 200.

## Speed, and the bytes

Two DNGs copied whole: 39,236,472 bytes in 6.05 s and 52,881,337 bytes
in 7.98 s, 6.5 and 6.6 MB/s, about 8 s for a 50 MB raw: 214 of them
would take half an hour. The second, R0000868, had been copied to the
phone by GR WORLD; the two copies have the same SHA-256. GR WORLD names
its copy with the capture time in milliseconds since 1970 before the
camera's name (`1797196539000_R0000868.DNG`, 22:15:39 on the 13th, local,
as `/info` gives it).

## The ledger's key

The user's proposal was the file name, the capture date and time, and
the size. The probe bears it out, with one addition:

- Nothing in `/info` is unique to a photo, so the key is made of what
  it gives. The name alone repeats (two stores, and numbers that wrap),
  and the time is to the second; a name, a time and a size in bytes
  together do not repeat in practice.
- The store is not in the key: a photo copied from the internal memory
  to the card is the same photo. It is kept beside the key, as the
  brief has it.
- The camera is: its model and serial number, `/v1/props`'s, kept as a
  hash of the two, so a second camera's R0000868 of the same second and
  size is not taken for the first's, and the serial number itself is
  not stored.

So the key: hash(model, serial), file name, capture date and time as
`/info` gives it, size in bytes.

GR WORLD's copies carry the capture time and the name, and their size:
a raw already on the phone from GR WORLD could be matched to the
camera's and counted as imported. The user declined it: the photos go
on from the phone to a disk, so what is on the phone says nothing of
what was imported, and the ledger alone does.

The camera's JPEGs are to be handled too, not only a raw's twin: the
internal memory held a JPEG with no raw (`R0000176.JPG`).
