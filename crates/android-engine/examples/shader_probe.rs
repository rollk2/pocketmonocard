//! Builds one pipeline from a WGSL file on this machine's adapter, to find
//! what in a shader a driver's compiler refuses or dies on (§5003). The
//! shader is read from a file, so a cut-down copy is tried without a
//! rebuild; the layout is wgpu's own from the shader.
//!
//! `shader_probe render <wgsl> [unchecked]`, the viewport's `vs_main` and
//! `fs_main` into Rgba8Unorm; `shader_probe compute <wgsl> <entry>
//! [unchecked]`; `shader_probe spv <wgsl> <out.spv>`, naga's SPIR-V of it.
//! `unchecked` drops naga's bounds checks and loop bounding.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mode, path) = (args[0].as_str(), args[1].as_str());
    let source = std::fs::read_to_string(path)?;
    if mode == "spv" {
        let module = naga::front::wgsl::parse_str(&source)?;
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)?;
        let words = naga::back::spv::write_vec(&module, &info, &Default::default(), None)?;
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        std::fs::write(&args[2], bytes)?;
        println!("wrote {} words", words.len());
        return Ok(());
    }
    let unchecked = args.iter().any(|a| a == "unchecked");

    let instance = greycard_gpu::instance();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let info = adapter.get_info();
    println!(
        "adapter {} ({:?}, {})",
        info.name, info.backend, info.driver_info
    );
    let limits = wgpu::Limits {
        max_texture_dimension_2d: 16384.min(adapter.limits().max_texture_dimension_2d),
        ..wgpu::Limits::default()
    };
    let (device, _queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: limits,
        ..Default::default()
    }))?;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let t = Instant::now();
    let desc = wgpu::ShaderModuleDescriptor {
        label: Some("probe"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    };
    let module = if unchecked {
        // Safety: a probe; the shader's indices are what the editor sends.
        unsafe { device.create_shader_module_trusted(desc, wgpu::ShaderRuntimeChecks::unchecked()) }
    } else {
        device.create_shader_module(desc)
    };
    println!("module in {:.2} s", t.elapsed().as_secs_f64());
    let t = Instant::now();
    match mode {
        "render" => {
            let _pipeline =
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("probe"),
                    layout: None,
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs_main"),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(
                            args.get(2).map_or("fs_main", |s| {
                                if s == "unchecked" { "fs_main" } else { s }
                            }),
                        ),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                });
        }
        "compute" => {
            let _pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("probe"),
                layout: None,
                module: &module,
                entry_point: Some(args[2].as_str()),
                compilation_options: Default::default(),
                cache: None,
            });
        }
        other => anyhow::bail!("no mode {other}"),
    }
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    match pollster::block_on(scope.pop()) {
        Some(e) => println!("FAILED in {:.2} s: {e}", t.elapsed().as_secs_f64()),
        None => println!("OK pipeline in {:.2} s", t.elapsed().as_secs_f64()),
    }
    Ok(())
}
