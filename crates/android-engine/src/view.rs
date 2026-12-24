//! The app's picture on the GPU (§5011): a wgpu surface on the window of
//! an Android `SurfaceView`, with a device of its own. The window comes
//! from the view through JNI (`NativeWindow` in the app), as a pointer
//! UniFFI hands back here; the app keeps a reference on it while the
//! surface lives.
//!
//! Copyright (C) 2026 rollk2. GPL-3.0-or-later.

use std::ffi::c_void;
use std::ptr::NonNull;

use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};

use crate::EngineError;

/// The window of a `android.view.Surface`, with a reference the caller
/// gives back through `release`; 0 where the surface has none.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_rollk2_pocketmonocard_NativeWindow_fromSurface(
    env: *mut jni_sys::JNIEnv,
    _class: jni_sys::jclass,
    surface: jni_sys::jobject,
) -> jni_sys::jlong {
    // Safety: the JVM calls this with its own environment and a live
    // `Surface`.
    unsafe { ndk_sys::ANativeWindow_fromSurface(env, surface) as jni_sys::jlong }
}

/// The reference `fromSurface` took, given back.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_rollk2_pocketmonocard_NativeWindow_release(
    _env: *mut jni_sys::JNIEnv,
    _class: jni_sys::jclass,
    window: jni_sys::jlong,
) {
    if window != 0 {
        // Safety: a window `fromSurface` made, released once.
        unsafe { ndk_sys::ANativeWindow_release(window as *mut ndk_sys::ANativeWindow) }
    }
}

/// A surface on `window`, an `ANativeWindow`.
///
/// # Safety
///
/// `window` stays valid until the surface is dropped.
unsafe fn surface_on(
    instance: &wgpu::Instance,
    window: *mut c_void,
) -> Result<wgpu::Surface<'static>, EngineError> {
    let window = NonNull::new(window).ok_or_else(|| failed("no window"))?;
    // Safety: the caller's.
    unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window)),
        })
    }
    .map_err(failed)
}

/// How the view draws on `surface`, `width` by `height`: Rgba8Unorm, which
/// the viewport's target is (its bytes encoded already, and a copy wants
/// the same format on both sides), taking a copy, since the viewport
/// draws into a texture of its own copied onto the surface's.
fn config_for(
    surface: &wgpu::Surface<'static>,
    adapter: &wgpu::Adapter,
    width: u32,
    height: u32,
) -> Result<wgpu::SurfaceConfiguration, EngineError> {
    let caps = surface.get_capabilities(adapter);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    if !caps.formats.contains(&format) {
        return Err(failed(format!(
            "the surface takes no Rgba8Unorm: {:?}",
            caps.formats
        )));
    }
    if !caps.usages.contains(wgpu::TextureUsages::COPY_DST) {
        return Err(failed("the surface takes no copy"));
    }
    Ok(wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        desired_maximum_frame_latency: 2,
        alpha_mode: caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(wgpu::CompositeAlphaMode::Auto),
        view_formats: vec![],
        color_space: wgpu::SurfaceColorSpace::Auto,
    })
}

/// A surface on the view's window, and the device that draws on it. The
/// device outlives the surface: the app's window goes when it leaves the
/// screen and comes back with a new one, and making a device and its
/// pipelines again took seven seconds on the phone (§5036).
pub struct View {
    surface: Option<wgpu::Surface<'static>>,
    instance: wgpu::Instance,
    gpu_adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    /// The adapter, as the app shows it.
    pub adapter: String,
}

fn failed(e: impl std::fmt::Display) -> EngineError {
    EngineError::Failed(format!("the GPU view: {e}"))
}

impl View {
    /// A surface on `window`, `width` by `height` pixels.
    ///
    /// # Safety
    ///
    /// `window` is an `ANativeWindow` that stays valid until the view is
    /// dropped.
    pub unsafe fn on(window: *mut c_void, width: u32, height: u32) -> Result<Self, EngineError> {
        let instance = greycard_gpu::instance();
        // Safety: the caller's.
        let surface = unsafe { surface_on(&instance, window) }?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(failed)?;
        let info = adapter.get_info();
        let limits = wgpu::Limits {
            max_texture_dimension_2d: 16384.min(adapter.limits().max_texture_dimension_2d),
            ..wgpu::Limits::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("pocket monocard view"),
            required_limits: limits,
            ..Default::default()
        }))
        .map_err(failed)?;
        let config = config_for(&surface, &adapter, width, height)?;
        surface.configure(&device, &config);
        Ok(Self {
            surface: Some(surface),
            instance,
            adapter: format!("{} ({:?}, {:?})", info.name, info.backend, config.format),
            gpu_adapter: adapter,
            device,
            queue,
            config,
        })
    }

    /// A surface on a new `window`, `width` by `height`, on the device
    /// the view has.
    ///
    /// # Safety
    ///
    /// As [`Self::on`].
    pub unsafe fn reattach(
        &mut self,
        window: *mut c_void,
        width: u32,
        height: u32,
    ) -> Result<(), EngineError> {
        self.surface = None;
        // Safety: the caller's.
        let surface = unsafe { surface_on(&self.instance, window) }?;
        let config = config_for(&surface, &self.gpu_adapter, width, height)?;
        surface.configure(&self.device, &config);
        self.config = config;
        self.surface = Some(surface);
        Ok(())
    }

    /// The surface let go, the device kept, before the app gives its
    /// window back.
    pub fn detach(&mut self) {
        self.surface = None;
    }

    /// Whether the view has a surface to draw on.
    pub fn attached(&self) -> bool {
        self.surface.is_some()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        if let Some(surface) = &self.surface {
            surface.configure(&self.device, &self.config);
        }
    }

    /// The surface's next texture to draw into, and present after.
    pub fn frame(&mut self) -> Result<wgpu::SurfaceTexture, EngineError> {
        use wgpu::CurrentSurfaceTexture as Got;
        let surface = self.surface.as_ref().ok_or_else(|| failed("no surface"))?;
        match surface.get_current_texture() {
            Got::Success(t) | Got::Suboptimal(t) => Ok(t),
            Got::Outdated | Got::Lost => {
                surface.configure(&self.device, &self.config);
                match surface.get_current_texture() {
                    Got::Success(t) | Got::Suboptimal(t) => Ok(t),
                    other => Err(failed(format!("{other:?}"))),
                }
            }
            other => Err(failed(format!("{other:?}"))),
        }
    }

    /// The whole surface one grey, `level` 0 to 1: the surface's own
    /// test, before anything is drawn on it.
    pub fn clear(&mut self, level: f64) -> Result<(), EngineError> {
        let frame = self.frame()?;
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: level,
                            g: level,
                            b: level,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}

/// The view and the viewport's renderer on its device: the mono develop
/// finished by the shader, fitted to the view (§5011).
pub struct Gpu {
    pub view: View,
    renderer: greycard_viewport::render::Renderer,
    /// The zoom over the fitted picture's, 1 fitted; and the frame's point
    /// at the view's centre, as fractions of the frame's size, none for
    /// its middle. Fractions, not pixels: the reduced develop's frame is
    /// half the full one's, and a view drawn from one then the other
    /// keeps its place (§5017).
    zoom: f32,
    center: Option<(f32, f32)>,
    /// The last draw's fitted zoom and frame size, which a gesture moves
    /// from.
    last: Option<(f32, (f32, f32))>,
    /// The last draw's mapping between the view and the masks' units.
    map: Option<Map>,
    /// The last draw's expand canvas on the view, for the app to paint
    /// round the picture (§5035): none without one or zoomed.
    pub canvas: Option<Canvas>,
}

/// The expand canvas on the view, in its pixels: the picture's place and
/// the canvas's round it (left, top, right, bottom each), and its grey as
/// the screen shows it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub picture: [f32; 4],
    pub outer: [f32; 4],
    pub level: f32,
}

/// How a draw placed the frame on the view: what a point of the view is
/// in the masks' units (source pixels over the source's width, §5015),
/// and back, as the desktop's viewport maps them.
#[derive(Clone, Debug)]
pub struct Map {
    view: (f32, f32),
    zoom: f32,
    source: (f32, f32),
    geometry: greycard_edit::geometry::Geometry,
    origin: (f32, f32),
    center: (f32, f32),
    camera: Option<greycard_edit::geometry::Crop>,
}

impl Map {
    /// How a frame of `base` pixels under `geometry` and the camera's
    /// frame `camera` goes on a view of `view` pixels: fitted, times
    /// `zoom`, with `center` (fractions of the shown frame, none for its
    /// middle) held at the view's middle as far as the picture covers it.
    /// The fitted zoom and the shown frame's size come with it. `expand`,
    /// the canvas round the picture (§5035), is fitted with it, and the
    /// fitted view centres the two together.
    pub fn of(
        base: (f32, f32),
        geometry: &greycard_edit::geometry::Geometry,
        camera: Option<greycard_edit::geometry::Crop>,
        view: (f32, f32),
        zoom: f32,
        center: Option<(f32, f32)>,
        expand: &mono_core::edit::Expand,
    ) -> (Self, f32, (f32, f32)) {
        let shown = geometry.frame(base.0, base.1, camera);
        let [t, b, l, r] = expand
            .pixels(shown.size.0.round() as u32, shown.size.1.round() as u32)
            .map(|p| p as f32);
        let fit = (view.0 / (shown.size.0 + l + r))
            .min(view.1 / (shown.size.1 + t + b))
            .min(1.0);
        let at = fit * zoom;
        let want = center.map_or((shown.size.0 / 2.0, shown.size.1 / 2.0), |c| {
            (c.0 * shown.size.0, c.1 * shown.size.1)
        });
        let center = if zoom <= 1.0 {
            // Fitted: the canvas's middle at the view's.
            ((shown.size.0 + r - l) / 2.0, (shown.size.1 + b - t) / 2.0)
        } else {
            held(want, at, shown.size, view)
        };
        let map = Map {
            view,
            zoom: at,
            source: base,
            geometry: geometry.clone(),
            origin: shown.origin,
            center,
            camera,
        };
        (map, fit, shown.size)
    }

    /// A point in the masks' units on the view, in its pixels.
    pub fn to_view(&self, u: f32, v: f32) -> (f32, f32) {
        let (sw, sh) = self.source;
        let r = self.geometry.to_plane((u * sw, v * sw), sw, sh);
        (
            (r.0 - self.origin.0 - self.center.0) * self.zoom + self.view.0 / 2.0,
            (r.1 - self.origin.1 - self.center.1) * self.zoom + self.view.1 / 2.0,
        )
    }

    /// A length of the view, in its pixels, in the masks' units.
    /// Where the frame `size` lies on the view, in its pixels: left,
    /// top, right, bottom.
    pub fn frame_on_view(&self, size: (f32, f32)) -> [f32; 4] {
        let x = self.view.0 / 2.0 - self.center.0 * self.zoom;
        let y = self.view.1 / 2.0 - self.center.1 * self.zoom;
        [x, y, x + size.0 * self.zoom, y + size.1 * self.zoom]
    }

    /// The source's size and the camera's frame the map was drawn under,
    /// which the crop's fractions are of (§5038).
    pub fn source(&self) -> ((f32, f32), Option<greycard_edit::geometry::Crop>) {
        (self.source, self.camera)
    }

    /// A crop (fractions of the leveled plane) on the view, in its
    /// pixels: left, top, right, bottom.
    pub fn crop_on_view(&self, c: &greycard_edit::geometry::Crop) -> [f32; 4] {
        let (pw, ph) = self.geometry.plane_size(self.source.0, self.source.1);
        let at = |x: f32, y: f32| {
            (
                (x * pw - self.origin.0 - self.center.0) * self.zoom + self.view.0 / 2.0,
                (y * ph - self.origin.1 - self.center.1) * self.zoom + self.view.1 / 2.0,
            )
        };
        let (l, t) = at(c.x, c.y);
        let (r, b) = at(c.x + c.w, c.y + c.h);
        [l, t, r, b]
    }

    /// A move on the view, in its pixels, in fractions of the plane.
    pub fn to_plane_fraction(&self, dx: f32, dy: f32) -> (f32, f32) {
        let (pw, ph) = self.geometry.plane_size(self.source.0, self.source.1);
        (dx / self.zoom / pw.max(1.0), dy / self.zoom / ph.max(1.0))
    }

    /// A length in the masks' units, in pixels of the view.
    pub fn length_to_view(&self, units: f32) -> f32 {
        units * self.source.0 * self.zoom
    }

    pub fn length_to_source(&self, pixels: f32) -> f32 {
        pixels / self.zoom / self.source.0
    }

    /// A point of the view, in its pixels, in the masks' units.
    pub fn to_source(&self, x: f32, y: f32) -> (f32, f32) {
        let (sw, sh) = self.source;
        let r = (
            (x - self.view.0 / 2.0) / self.zoom + self.center.0 + self.origin.0,
            (y - self.view.1 / 2.0) / self.zoom + self.center.1 + self.origin.1,
        );
        let at = self.geometry.to_source(r, sw, sh);
        (at.0 / sw, at.1 / sw)
    }
}

/// The most a view shows of a frame's pixel: four view pixels.
pub const MOST_ZOOM: f32 = 4.0;

impl Gpu {
    pub fn new(view: View) -> Self {
        let renderer = greycard_viewport::render::Renderer::new(&view.device, &view.queue);
        Self {
            view,
            renderer,
            zoom: 1.0,
            center: None,
            last: None,
            map: None,
            canvas: None,
        }
    }

    /// The last draw's mapping of the view, none before a first draw.
    pub fn map(&self) -> Option<&Map> {
        self.map.as_ref()
    }

    /// Whether the view shows more than the fitted picture.
    pub fn zoomed(&self) -> bool {
        self.zoom > 1.0
    }

    /// Back to the fitted picture.
    pub fn fit(&mut self) {
        self.zoom = 1.0;
        self.center = None;
    }

    /// A pinch and a drag: the zoom times `scale` about `focus`, a point
    /// of the view in pixels from its centre, which keeps the frame's
    /// point under it, then the picture moved by `pan` view pixels. False
    /// before a first draw.
    pub fn gesture(&mut self, scale: f32, focus: (f32, f32), pan: (f32, f32)) -> bool {
        let Some((fit, size)) = self.last else {
            return false;
        };
        let center = self.center.map_or((size.0 / 2.0, size.1 / 2.0), |c| {
            (c.0 * size.0, c.1 * size.1)
        });
        let (zoom, center) = zoomed_about(fit, self.zoom, center, scale, focus, pan);
        self.zoom = zoom;
        self.center = Some((center.0 / size.0, center.1 / size.1));
        true
    }

    /// `frame` under `edit`, fitted to the view and shown: the seconds it
    /// took on this side (the planes sent up only where they changed), and
    /// the picture's size on the view, centred in it.
    pub fn draw(
        &mut self,
        frame: &mono_core::MonoFrame,
        edit: &greycard_edit::Edit,
        camera: Option<greycard_edit::geometry::Crop>,
        show_mask: Option<usize>,
        framing: bool,
    ) -> Result<(f64, u32, u32), EngineError> {
        use greycard_viewport::render::View as Look;
        let started = std::time::Instant::now();
        self.renderer.set_mono(frame);
        let (w, h) = (frame.base.width as f32, frame.base.height as f32);
        // Framed (§5038), the whole straightened picture and no canvas.
        let framed = framing.then(|| crate::frame::whole(&edit.geometry, (w, h)));
        let g = framed.as_ref().unwrap_or(&edit.geometry);
        let expand = if framing {
            mono_core::edit::Expand::default()
        } else {
            edit.mono.as_deref().map(|m| m.expand).unwrap_or_default()
        };
        let (vw, vh) = (self.view.config.width, self.view.config.height);
        let (map, fit, size) = Map::of(
            (w, h),
            g,
            camera,
            (vw as f32, vh as f32),
            self.zoom,
            self.center,
            &expand,
        );
        self.last = Some((fit, size));
        self.canvas = (self.zoom <= 1.0 && !expand.is_none()).then(|| {
            let picture = map.frame_on_view(size);
            let [t, b, l, r] = expand
                .pixels(size.0.round() as u32, size.1.round() as u32)
                .map(|p| p as f32 * map.zoom);
            Canvas {
                picture,
                outer: [
                    picture[0] - l,
                    picture[1] - t,
                    picture[2] + r,
                    picture[3] + b,
                ],
                level: expand.held().level,
            }
        });
        let (zoom, center, origin) = (map.zoom, map.center, map.origin);
        self.center = (self.zoom > 1.0).then_some((center.0 / size.0, center.1 / size.1));
        self.map = Some(map);
        // The masks, one a local in the edit's order as `MonoView::of`
        // reads them; a brush painted from its strokes, no learned one.
        let locals = edit
            .adjustments
            .iter()
            .take(greycard_render::finish::MAX_LOCALS)
            .map(|a| {
                let rasters = greycard_render::finish::rasterize(&a.mask, h / w, |_| None);
                greycard_render::finish::Local::of(a, rasters, None)
            })
            .collect();
        let look = Look {
            zoom,
            pixel: 1.0,
            center,
            matrix: g.matrix(),
            persp: g.perspective(w, h),
            plane: g.plane_size(w, h),
            cubic: g.resamples(),
            frame_origin: origin,
            frame_size: size,
            canvas: [0.0, 0.0, 0.0],
            locals,
            show_mask,
            ..Look::with_look(edit)
        };
        let (drawn, _) = self.renderer.render(vw, vh, &look);
        let out = self.view.frame()?;
        let mut encoder = self.view.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_texture(
            drawn.as_image_copy(),
            out.texture.as_image_copy(),
            wgpu::Extent3d {
                width: vw,
                height: vh,
                depth_or_array_layers: 1,
            },
        );
        self.view.queue.submit([encoder.finish()]);
        self.view.queue.present(out);
        // On the view, the picture's size at its zoom, held to the view.
        let fitted = |v: f32, view: u32| ((v * zoom).round() as u32).min(view);
        Ok((
            started.elapsed().as_secs_f64(),
            fitted(size.0, vw),
            fitted(size.1, vh),
        ))
    }
}

/// A pinch about `focus` (view pixels from the view's centre) by `scale`,
/// then a drag of `pan` view pixels, on a view at `zoom` over the fitted
/// zoom `fit` with the frame's point `center` at its middle: the new
/// zoom, held between fitted and [`MOST_ZOOM`], and the new centre, which
/// keeps the frame's point under the focus where it was.
pub fn zoomed_about(
    fit: f32,
    zoom: f32,
    center: (f32, f32),
    scale: f32,
    focus: (f32, f32),
    pan: (f32, f32),
) -> (f32, (f32, f32)) {
    let before = fit * zoom;
    let most = (MOST_ZOOM / fit).max(1.0);
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let zoom = (zoom * scale).clamp(1.0, most);
    let after = fit * zoom;
    let under = (center.0 + focus.0 / before, center.1 + focus.1 / before);
    (
        zoom,
        (
            under.0 - focus.0 / after - pan.0 / after,
            under.1 - focus.1 / after - pan.1 / after,
        ),
    )
}

/// The centre a view of `view` pixels can take at `zoom` over a frame of
/// `size`, wanting `want`: the picture held over the view along an axis
/// where it is larger, centred where it is not.
pub fn held(want: (f32, f32), zoom: f32, size: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    let axis = |c: f32, len: f32, view: f32| {
        let half = view / 2.0 / zoom;
        if len <= 2.0 * half {
            len / 2.0
        } else {
            c.clamp(half, len - half)
        }
    };
    (axis(want.0, size.0, view.0), axis(want.1, size.1, view.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_of_the_view_goes_to_the_masks_units_and_back() {
        // A 6000 by 4000 frame, no crop or turn, a sixth of it on a 1000
        // by 1000 view, its middle there.
        let map = Map {
            view: (1000.0, 1000.0),
            zoom: 1.0 / 6.0,
            source: (6000.0, 4000.0),
            geometry: greycard_edit::geometry::Geometry::default(),
            origin: (0.0, 0.0),
            center: (3000.0, 2000.0),
            camera: None,
        };
        let (u, v) = map.to_source(500.0, 500.0);
        assert!(
            (u - 0.5).abs() < 1e-4 && (v - 2.0 / 6.0).abs() < 1e-4,
            "{u} {v}"
        );
        for (x, y) in [(10.0, 200.0), (990.0, 800.0), (500.0, 500.0)] {
            let (u, v) = map.to_source(x, y);
            let (bx, by) = map.to_view(u, v);
            assert!(
                (bx - x).abs() < 1e-2 && (by - y).abs() < 1e-2,
                "{x},{y} came back {bx},{by}"
            );
        }
    }
}
