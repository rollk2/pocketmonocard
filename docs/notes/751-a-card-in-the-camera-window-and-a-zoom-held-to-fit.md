# §751. A card in the camera window, and a zoom held to fit

2026-12-13. From the user's use of 0.6.0.

## A card opens the camera window

0.6.0 opened the import sheet for a card (§750). The user missed the
camera window: its pictures, its marks of what is imported, and its
choice of photos. The window was the camera's alone.

A card is now one more `usb::Camera`: `usb::disk::Card` lists the
files under its `DCIM` folder (`import::walk`, so hidden files and
links stay out), gives each one's picture, and reads its bytes. A
raw's picture is its embedded preview at 512 or more on the long edge
(`decode::preview_path_at_least`); a JPEG is its own picture, which
the window makes small. The time of a frame is its file's, which the
camera sets when it shoots; the EXIF date would need each file opened.

`mono::card` hands a card that comes in to `usb::card_in`, and a
volume that goes to `usb::card_out`. The window opens under the same
rule as for a camera (`mono::popup`). A card does not replace a camera
whose run is under way.

`Camera::on_disk` tells a card from a camera on the cable. A card's
frames are imported from the card itself, by the stock import of its
`DCIM` folder with the chosen files alone (`usb::import_card`), not
through a temporary copy. So **Delete from the card after import**
works as in the sheet, and the window shows it for a card only.

A build without `mono-usb` keeps §750's sheet.

## A zoom held to fit

The wheel and the pinch zoomed out down to 2%, below fit, and a zoom
about a point near the edge left the picture off the middle; §749's
pan would not pull it back.

- Fit is as far out as the wheel and the pinch go. A zoom that reaches
  it is fit: the zoom asked for is cleared and the picture is centered.
- After a zoom, the center is held to the frame (`zoom::held`): no
  further out than its edge, and the middle where the whole frame is
  in view. A pan takes the same hold.

A zoom to a level by a click or a key is not held: in the loupe the
picture standing in can be another size than the frame's.
