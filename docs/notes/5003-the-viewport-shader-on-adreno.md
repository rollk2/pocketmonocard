# §5003. The viewport shader on Adreno

2026-12-14. Follows §5001, which found that every viewport test segfaults
on a Snapdragon 6 Gen 3 (Adreno 710, Qualcomm driver 0800.79, compiler
E031.47.18.56), inside the driver's shader compiler `libllvm-qgl.so`.

## The probe

`crates/android-engine/examples/shader_probe.rs` builds one pipeline
from a WGSL file on the device's adapter, with wgpu's layout made from
the shader, and says OK, a validation error, or dies. The shader is read
from a file, so a cut-down copy is tried with no rebuild:
`shader_probe render <wgsl> [fs entry] [unchecked]`, `shader_probe
compute <wgsl> <entry>`, and `shader_probe spv <wgsl> <out>` for naga's
SPIR-V. The variants were cut from `viewport.wgsl` by a script: `fs_main`
ended early with a `return` at a given statement, or a loop unrolled.

## What kills the compiler

`viewport.wgsl` alone, `vs_main` and `fs_main`: the crash §5001 saw.
`create_shader_module_trusted` with `ShaderRuntimeChecks::unchecked()`
(no bounds checks, no loop bounding) crashes the same way, so naga's
guards are not it.

Cut by cut: `fs_main` ended before the mixer's first loop builds; ended
just after it, it crashes. That loop writes, by a loop index, into the
arrays inside the function's `Look` struct:

```wgsl
var look: Look;          // struct Look { ..., bw_w: array<f32, 8>, hue: ..., sat: ..., lum: ... }
for (var b = 0u; b < 8u; b = b + 1u) {
    look.bw_w[b] = ...;
}
```

The same loop unrolled builds, and so does the loop writing a plain
local `array<f32, 8>`. With both of `fs_main`'s writing loops so
rewritten (the global look's and each local's mixer), the cut moves on
and crashes at the next read of those arrays by a runtime index: the
`mixer_acts` loop's `look.hue[b]`, and `mix_color`'s
`look.hue[below]`. Read through a copy, `fn at8(a: array<f32, 8>, i:
u32) -> f32 { return a[i]; }`, they build.

So the compiler dies on a struct-field array of a function variable
indexed at run time, written or read. The fix that builds, and keeps
the loops and the arithmetic as they are:

- the first loop fills four local arrays and assigns them to `look`
  whole afterwards;
- the locals' mixer loop copies `look.hue`, `sat`, and `lum` out, adds
  into the copies, and assigns them back;
- the six runtime-index reads of `look`'s arrays go through `at8`.

`viewport.wgsl` so changed builds its pipeline on the phone in 1.8 s
(the first time; the driver keeps a cache), and is now the crate's.

Held to the CPU by greycard-viewport's own tests:

| Where | Result |
|---|---|
| M1, Metal, with `mono` | 137 pass, 9 ignored |
| M1, Metal, stock | 128 pass, 9 ignored |
| Phone, Adreno 710, Vulkan, with `mono` | 128 pass, 9 fail, 9 ignored; no crash (84 crashed before) |

Every mono test passes on the phone,
`the_mono_shader_is_the_cpu_over_random_edits` among them. The nine
that fail are the stock shader's: the random edits (151 edits off, many
by 255 levels), the output
sharpen four times, the flat picture's edges twice, a texture read
through a turn (2 levels), and the masks' output sharpen. They pass on
Metal with the same shader, so the change keeps the picture and the
driver computes the stock path differently; which construct, the next
probe says. A mono viewport on the phone does not run that path.

The gamut code's `c.h[k]` and `c.t[k]` (a `Chans` struct's arrays, by a
loop index) build as they are: the crash wants more than the pattern
alone, likely the size of `fs_main` around it.

## The mono pipeline

The mono viewport (`mono::shader()`, `fs_mono`, the stock shader with
`point.wgsl`, `look.wgsl` and `mono.wgsl` after it) builds on the phone
as it is: `fs_mono` never reaches the `Look` code. What stops a mono
viewport today is only that `Renderer::new` builds the stock `fs_main`
pipeline first, always.

## The demosaic

Every compute entry of the demosaic module (RCD, VNG4, dual, 13
kernels) and of AMaZE (19) builds on the phone with wgpu's layout from
the shader. §5001's "Failed to link shaders" came under the engine's
own layout, which binds all eight storage buffers to every kernel. The
adapter's limits are far above eight, so it is not a limit; it stays
open, and matters to color raws only.

## What follows

1. Find what the Adreno computes differently in the stock path (the
   nine tests above), and offer the fix upstream with it.
2. Report the crash to Qualcomm with the SPIR-V of the smallest cut
   that dies (`shader_probe spv`).
3. The demosaic under the engine's layout, for color raws, later.
