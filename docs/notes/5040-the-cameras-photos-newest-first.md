# §5040. The camera's photos newest first

2026-12-26. The camera screen listed store by store, each in the
camera's own order, so the newest photos came last. Now both stores'
names are read first and their `/info` asked newest first, by folder
then file number descending, so the newest arrive first; the grid shows
them sorted by the capture's date and time where `/info` gives it, and
by folder and file number, descending, where it does not. The date is
compared as its digits, year first as the camera writes it (`datetime`,
§5022); one in another order, or none, falls back to the numbers.
Thumbnails are fetched as tiles are drawn, two at a time, so in that
order. A new connection and Read again put the grid back at the top.
The "never imported" filter and the selection are unchanged.

The camera was not tried with this build: the phone stayed locked
behind its code while the list was worked through, and the camera was
not at hand.
