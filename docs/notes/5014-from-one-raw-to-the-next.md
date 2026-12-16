# §5014. From one raw to the next

2026-12-15. Follows §5010. Culling meant going back to the gallery for
every raw; and a raw moved to the trash by mistake could only come back
through Android's own trash, without its edit.

## Previous and next

A raw opened from the gallery shows ‹ and › at the picture's sides,
which open the gallery's previous and next raw, in its order, newest
first; each is off at its end. On the GPU view, fitted, a sideways
swipe does the same, left for the next; zoomed, a drag moves the
picture as before (§5012). The swipe is the pinch detector's own drag at
a scale of one, summed while it goes on and taken once past 220 pixels.

## Undo after the trash

After a move to the trash, its message stays under the picture, the
editor on the next raw, with Undo: Android's request to move the same
items back out of the trash (`MediaStore.createTrashRequest` with
`false`), the JPEG with the raw where it went too, after Android's own
confirmation. The gallery is read again after.

So that the raw comes back as it was, its edit is no longer let go when
it goes to the trash (§5010 had `Engine::forget` there). A sidecar is a
few kilobytes; one whose raw Android empties from the trash after 30
days stays in the app's folder, found again by nothing.

## On the phone

A copy of R0000024 with its JPEG in `Pictures/pm-test`: › went on to
R0000327, a swipe left to R0000246 and a swipe right back; Delete with
DNG and JPEG, allowed, left the editor on R0000327 with "moved to the
trash" and Undo; Undo brought Android's "remove 2 photos from the
trash?", allowed, and both files were back in the folder and in
MediaStore, "brought back" said. The copy was removed after.
