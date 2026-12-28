//! The small part of the libmpv C API that Lumen uses.
//! Signatures follow `mpv/client.h`, `mpv/render.h` and `mpv/render_gl.h`.

use std::ffi::{c_char, c_int, c_void};

use libloading::Library;

pub enum Handle {}
pub enum RenderContext {}

pub const FORMAT_NONE: c_int = 0;

pub const EVENT_NONE: c_int = 0;
pub const EVENT_END_FILE: c_int = 7;
pub const EVENT_FILE_LOADED: c_int = 8;
pub const EVENT_PROPERTY_CHANGE: c_int = 22;

pub const END_FILE_ERROR: c_int = 4;

pub const PARAM_INVALID: c_int = 0;
pub const PARAM_API_TYPE: c_int = 1;
pub const PARAM_OPENGL_INIT_PARAMS: c_int = 2;
pub const PARAM_OPENGL_FBO: c_int = 3;
pub const PARAM_FLIP_Y: c_int = 4;

#[repr(C)]
pub struct Event {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

/// Leading fields of `mpv_event_end_file`.
#[repr(C)]
pub struct EndFile {
    pub reason: c_int,
    pub error: c_int,
}

#[repr(C)]
pub struct RenderParam {
    pub kind: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct OpenGlInitParams {
    pub get_proc_address: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
pub struct OpenGlFbo {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

pub type Callback = unsafe extern "C" fn(*mut c_void);

/// Declares the `Api` struct and loads every symbol by its C name.
macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        pub struct Api {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            /// Keeps the shared library loaded as long as the pointers live.
            _lib: Library,
        }

        impl Api {
            pub fn load() -> Result<Self, String> {
                let lib = open_library()?;
                unsafe {
                    Ok(Self {
                        $($name: *lib
                            .get(concat!(stringify!($name), "\0").as_bytes())
                            .map_err(|e| format!("libmpv is too old: {e}"))?,)*
                        _lib: lib,
                    })
                }
            }
        }
    };
}

api! {
    mpv_create: fn() -> *mut Handle;
    mpv_initialize: fn(*mut Handle) -> c_int;
    mpv_terminate_destroy: fn(*mut Handle);
    mpv_free: fn(*mut c_void);
    mpv_error_string: fn(c_int) -> *const c_char;
    mpv_set_option_string: fn(*mut Handle, *const c_char, *const c_char) -> c_int;
    mpv_command: fn(*mut Handle, *const *const c_char) -> c_int;
    mpv_set_property_string: fn(*mut Handle, *const c_char, *const c_char) -> c_int;
    mpv_get_property_string: fn(*mut Handle, *const c_char) -> *mut c_char;
    mpv_observe_property: fn(*mut Handle, u64, *const c_char, c_int) -> c_int;
    mpv_wait_event: fn(*mut Handle, f64) -> *mut Event;
    mpv_set_wakeup_callback: fn(*mut Handle, Option<Callback>, *mut c_void);
    mpv_render_context_create: fn(*mut *mut RenderContext, *mut Handle, *mut RenderParam) -> c_int;
    mpv_render_context_set_update_callback: fn(*mut RenderContext, Option<Callback>, *mut c_void);
    mpv_render_context_render: fn(*mut RenderContext, *mut RenderParam) -> c_int;
    mpv_render_context_free: fn(*mut RenderContext);
}

/// Looks next to the executable first, then on the system search path.
fn open_library() -> Result<Library, String> {
    #[cfg(windows)]
    const NAMES: &[&str] = &["libmpv-2.dll", "mpv-2.dll"];
    #[cfg(target_os = "macos")]
    const NAMES: &[&str] = &["libmpv.2.dylib", "libmpv.dylib"];
    #[cfg(all(unix, not(target_os = "macos")))]
    const NAMES: &[&str] = &["libmpv.so.2", "libmpv.so"];

    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_owned()));
    for name in NAMES {
        if let Some(path) = exe_dir.as_ref().map(|d| d.join(name)).filter(|p| p.exists()) {
            return unsafe { Library::new(&path) }.map_err(|e| format!("{}: {e}", path.display()));
        }
    }
    for name in NAMES {
        if let Ok(lib) = unsafe { Library::new(*name) } {
            return Ok(lib);
        }
    }
    Err(format!("Could not find {}", NAMES[0]))
}
