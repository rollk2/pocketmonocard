# §5044. The Toning module

2026-12-26. Toning, under LOOK, is Monocard's toning from its PRINT
panel and nothing else of it: the preset (None, Selenium, Sepia,
Platinum, Cyanotype, Gold), the split toning (overall, highlights and
shadows, each a hue and an amount, and the balance), and the toner
baths under a fold (selenium, sepia, gold, iron blue, copper,
vanadium). The paper, its split grade, its grade and its process are
not offered: no paper or print simulation, as the brief asks, so those
stay at a fresh open's values. The rows come from `mono-print` held to
the `toning.` ids (`panels::FINISH`); the render is the engine's own,
`mono_look::print` in the finish and the viewport's `mono.wgsl`, so the
picture on the phone, the export and the desktop agree.

The toner baths are ported from NegPy (`crates/mono-look/src/print.rs`),
which states GPL-3.0-only. The app already linked that file through
the finish, and its third-party notices carry NegPy's section; About
now names it beside spektrafilm as the code that makes the app as a
whole GPL-3.0.
