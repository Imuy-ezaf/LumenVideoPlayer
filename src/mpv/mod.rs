//! Safe wrapper around one libmpv instance.

pub mod ffi;

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::Arc;

use eframe::egui;

pub use ffi::Api;

/// What the player needs to hear about from mpv.
pub enum Event {
    /// An observed property changed; the value is the id given to `observe`.
    Changed(u64),
    FileLoaded,
    Error(String),
}

pub struct Mpv {
    pub api: Arc<Api>,
    pub handle: *mut ffi::Handle,
    /// Used by the wakeup callback; boxed so its address never moves.
    repaint: Box<egui::Context>,
}

/// mpv calls this from its own threads when there is something new to show.
pub unsafe extern "C" fn request_repaint(data: *mut c_void) {
    unsafe { (*(data as *const egui::Context)).request_repaint() }
}

fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).expect("NUL bytes were removed")
}

impl Mpv {
    /// Creates and initialises mpv. `options` are applied before startup.
    pub fn new(ctx: egui::Context, options: &[(&str, &str)]) -> Result<Self, String> {
        let api = Arc::new(Api::load()?);
        let handle = unsafe { (api.mpv_create)() };
        if handle.is_null() {
            return Err("mpv_create failed".into());
        }
        let mut mpv = Self { api, handle, repaint: Box::new(ctx) };
        for (name, value) in options {
            let (n, v) = (cstr(name), cstr(value));
            // Unknown options on older builds are not fatal, so ignore the result.
            unsafe { (mpv.api.mpv_set_option_string)(handle, n.as_ptr(), v.as_ptr()) };
        }
        mpv.check(unsafe { (mpv.api.mpv_initialize)(handle) })?;
        let data = &mut *mpv.repaint as *mut egui::Context as *mut c_void;
        unsafe { (mpv.api.mpv_set_wakeup_callback)(handle, Some(request_repaint), data) };
        Ok(mpv)
    }

    pub fn check(&self, code: c_int) -> Result<(), String> {
        if code >= 0 {
            return Ok(());
        }
        let text = unsafe { CStr::from_ptr((self.api.mpv_error_string)(code)) };
        Err(text.to_string_lossy().into_owned())
    }

    /// Runs an mpv input command, e.g. `["seek", "5"]`.
    pub fn command(&self, args: &[&str]) -> Result<(), String> {
        let owned: Vec<CString> = args.iter().map(|a| cstr(a)).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        self.check(unsafe { (self.api.mpv_command)(self.handle, ptrs.as_ptr()) })
    }

    pub fn set(&self, name: &str, value: impl ToString) {
        let (n, v) = (cstr(name), cstr(&value.to_string()));
        unsafe { (self.api.mpv_set_property_string)(self.handle, n.as_ptr(), v.as_ptr()) };
    }

    pub fn get(&self, name: &str) -> Option<String> {
        let n = cstr(name);
        unsafe {
            let raw = (self.api.mpv_get_property_string)(self.handle, n.as_ptr());
            if raw.is_null() {
                return None;
            }
            let value = CStr::from_ptr(raw).to_string_lossy().into_owned();
            (self.api.mpv_free)(raw as *mut c_void);
            Some(value)
        }
    }

    pub fn number(&self, name: &str) -> f64 {
        self.get(name).and_then(|v| v.parse().ok()).unwrap_or(0.0)
    }

    pub fn flag(&self, name: &str) -> bool {
        self.get(name).as_deref() == Some("yes")
    }

    pub fn observe(&self, id: u64, name: &str) {
        let n = cstr(name);
        unsafe { (self.api.mpv_observe_property)(self.handle, id, n.as_ptr(), ffi::FORMAT_NONE) };
    }

    /// Drains pending events without blocking.
    pub fn events(&self) -> Vec<Event> {
        let mut out = Vec::new();
        loop {
            // The returned pointer is valid until the next call.
            let event = unsafe { &*(self.api.mpv_wait_event)(self.handle, 0.0) };
            match event.event_id {
                ffi::EVENT_NONE => return out,
                ffi::EVENT_PROPERTY_CHANGE => out.push(Event::Changed(event.reply_userdata)),
                ffi::EVENT_FILE_LOADED => out.push(Event::FileLoaded),
                ffi::EVENT_END_FILE if !event.data.is_null() => {
                    let end = unsafe { &*(event.data as *const ffi::EndFile) };
                    if end.reason == ffi::END_FILE_ERROR {
                        if let Err(e) = self.check(end.error) {
                            out.push(Event::Error(e));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe {
            (self.api.mpv_set_wakeup_callback)(self.handle, None, std::ptr::null_mut());
            (self.api.mpv_terminate_destroy)(self.handle);
        }
    }
}
