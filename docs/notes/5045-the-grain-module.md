# §5045. The Grain module

2026-12-26. Grain, under TEXTURE, is the grain of Monocard's FILM
panel: amount, size, roughness, and Link to ISO, which scales the
grain by the photo's ISO. The film's stock, its curve and its
development stay out (the film looks are the Film module's, §5046).
The rows come from `mono-film` held to the `grain.` ids
(`panels::FINISH`); the render is `mono_look`'s grain in the finish and
`mono_grain` in the viewport's `mono.wgsl`, which the view at fit
draws at the scale the export has, so the grain's size on the phone is
the print's.
