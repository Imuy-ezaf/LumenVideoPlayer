//! Video output. mpv renders into an offscreen framebuffer sized to the video
//! area, which is then copied onto the window where egui left room for it.

use std::ffi::{c_char, c_void, CStr};
use std::sync::{Arc, Mutex};

use eframe::egui;
use eframe::egui_glow;
use eframe::glow::{self, HasContext as _};

use crate::mpv::{ffi, request_repaint, Api, Mpv};

type Loader = Arc<dyn Fn(&CStr) -> *const c_void + Send + Sync>;

struct Target {
    fbo: glow::Framebuffer,
    texture: glow::Texture,
    size: [i32; 2],
}

struct Renderer {
    api: Arc<Api>,
    context: *mut ffi::RenderContext,
    target: Option<Target>,
    _repaint: Box<egui::Context>,
    _loader: Box<Loader>,
}

// The raw context pointer is only used on the GL thread, behind the mutex.
unsafe impl Send for Renderer {}

#[derive(Clone)]
pub struct Video(Arc<Mutex<Renderer>>);

unsafe extern "C" fn proc_address(ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    unsafe {
        let loader = &*(ctx as *const Loader);
        loader(CStr::from_ptr(name)) as *mut c_void
    }
}

impl Video {
    /// Must be called with eframe's GL context current (during app creation).
    pub fn new(mpv: &Mpv, loader: Loader, ctx: egui::Context) -> Result<Self, String> {
        let mut loader = Box::new(loader);
        let mut repaint = Box::new(ctx);
        let mut init = ffi::OpenGlInitParams {
            get_proc_address: proc_address,
            get_proc_address_ctx: &mut *loader as *mut Loader as *mut c_void,
        };
        let mut params = [
            ffi::RenderParam { kind: ffi::PARAM_API_TYPE, data: c"opengl".as_ptr() as *mut c_void },
            ffi::RenderParam {
                kind: ffi::PARAM_OPENGL_INIT_PARAMS,
                data: &mut init as *mut _ as *mut c_void,
            },
            ffi::RenderParam { kind: ffi::PARAM_INVALID, data: std::ptr::null_mut() },
        ];
        let mut context = std::ptr::null_mut();
        mpv.check(unsafe {
            (mpv.api.mpv_render_context_create)(&mut context, mpv.handle, params.as_mut_ptr())
        })?;
        unsafe {
            (mpv.api.mpv_render_context_set_update_callback)(
                context,
                Some(request_repaint),
                &mut *repaint as *mut egui::Context as *mut c_void,
            );
        }
        Ok(Self(Arc::new(Mutex::new(Renderer {
            api: mpv.api.clone(),
            context,
            target: None,
            _repaint: repaint,
            _loader: loader,
        }))))
    }

    /// Queues the video to be drawn inside `rect`.
    pub fn paint(&self, painter: &egui::Painter, rect: egui::Rect) {
        let video = self.0.clone();
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                if let Ok(mut r) = video.lock() {
                    unsafe { r.draw(painter.gl(), &info, painter.intermediate_fbo()) };
                }
            })),
        });
    }

    /// Frees the render context. Must run before mpv itself is destroyed.
    pub fn destroy(&self, gl: Option<&glow::Context>) {
        let Ok(mut r) = self.0.lock() else { return };
        if !r.context.is_null() {
            unsafe { (r.api.mpv_render_context_free)(r.context) };
            r.context = std::ptr::null_mut();
        }
        if let (Some(gl), Some(t)) = (gl, r.target.take()) {
            unsafe {
                gl.delete_framebuffer(t.fbo);
                gl.delete_texture(t.texture);
            }
        }
    }
}

impl Renderer {
    unsafe fn draw(
        &mut self,
        gl: &glow::Context,
        info: &egui::PaintCallbackInfo,
        screen: Option<glow::Framebuffer>,
    ) {
        let vp = info.viewport_in_pixels();
        let size = [vp.width_px, vp.height_px];
        if self.context.is_null() || size[0] <= 0 || size[1] <= 0 {
            return;
        }
        unsafe {
            // (Re)create the offscreen target when the video area changes size.
            if self.target.as_ref().is_none_or(|t| t.size != size) {
                if let Some(old) = self.target.take() {
                    gl.delete_framebuffer(old.fbo);
                    gl.delete_texture(old.texture);
                }
                self.target = create_target(gl, size);
            }
            let Some(target) = &self.target else { return };

            gl.disable(glow::SCISSOR_TEST);
            restore_defaults(gl);
            let mut fbo = ffi::OpenGlFbo {
                fbo: target.fbo.0.get() as i32,
                w: size[0],
                h: size[1],
                internal_format: 0,
            };
            let mut flip: i32 = 1;
            let mut params = [
                ffi::RenderParam {
                    kind: ffi::PARAM_OPENGL_FBO,
                    data: &mut fbo as *mut _ as *mut c_void,
                },
                ffi::RenderParam {
                    kind: ffi::PARAM_FLIP_Y,
                    data: &mut flip as *mut _ as *mut c_void,
                },
                ffi::RenderParam { kind: ffi::PARAM_INVALID, data: std::ptr::null_mut() },
            ];
            (self.api.mpv_render_context_render)(self.context, params.as_mut_ptr());

            // Copy the finished frame onto the window.
            gl.disable(glow::SCISSOR_TEST);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(target.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, screen);
            gl.blit_framebuffer(
                0,
                0,
                size[0],
                size[1],
                vp.left_px,
                vp.from_bottom_px,
                vp.left_px + size[0],
                vp.from_bottom_px + size[1],
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
        }
    }
}

/// mpv expects OpenGL defaults (see render_gl.h), but egui leaves its own
/// state behind, which corrupts the picture unless it is reset.
unsafe fn restore_defaults(gl: &glow::Context) {
    unsafe {
        gl.disable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ZERO);
        gl.use_program(None);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.bind_sampler(0, None);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        gl.color_mask(true, true, true, true);
    }
}

unsafe fn create_target(gl: &glow::Context, size: [i32; 2]) -> Option<Target> {
    unsafe {
        let texture = gl.create_texture().ok()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            size[0],
            size[1],
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        let fbo = gl.create_framebuffer().ok()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        gl.bind_texture(glow::TEXTURE_2D, None);
        Some(Target { fbo, texture, size })
    }
}
