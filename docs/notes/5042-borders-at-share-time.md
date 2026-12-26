# §5042. Borders at share time

2026-12-26. Share (§5041) first asks one question: borders or not. With
borders, the ratio (the Borders module's own list, `expand::RATIOS`,
"None" for sides of their own), the four sides in shares of the
picture's long side (one slider for all, one each), and the canvas's
grey from black to white. They go to `Engine::export_shared` as a
`Borders` record, held to the Borders module's limits
(`Expand::held`), and are drawn round the finished picture in place of
the edit's own borders, for the shared files alone. The edit is not
touched: nothing is recorded.

Decision: the share's borders replace a photo's own borders rather
than adding to them, since a canvas round a canvas is never what is
meant; without the switch a photo is shared with its own. The default
is white, 5 % each side, the common frame for a feed.
