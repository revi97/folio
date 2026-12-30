#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr;
use std::sync::{Arc, Mutex};

const MPV_FORMAT_FLAG: c_int = 3;
const MPV_FORMAT_DOUBLE: c_int = 5;

const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;
const MPV_RENDER_PARAM_INVALID: c_int = 0;

#[repr(C)]
struct mpv_handle {
    _private: [u8; 0],
}

#[repr(C)]
struct mpv_render_context {
    _private: [u8; 0],
}

#[repr(C)]
struct mpv_render_param {
    param_type: c_int,
    data: *mut c_void,
}

#[repr(C)]
struct mpv_opengl_init_params {
    get_proc_address: unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void,
    get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
struct mpv_opengl_fbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    internal_format: c_int,
}

unsafe extern "C" {
    fn mpv_create() -> *mut mpv_handle;
    fn mpv_initialize(ctx: *mut mpv_handle) -> c_int;
    fn mpv_terminate_destroy(ctx: *mut mpv_handle);
    fn mpv_set_option_string(
        ctx: *mut mpv_handle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    fn mpv_command(ctx: *mut mpv_handle, args: *const *const c_char) -> c_int;
    fn mpv_set_property(
        ctx: *mut mpv_handle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    fn mpv_get_property(
        ctx: *mut mpv_handle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    fn mpv_render_context_create(
        res: *mut *mut mpv_render_context,
        mpv: *mut mpv_handle,
        params: *mut mpv_render_param,
    ) -> c_int;
    fn mpv_render_context_set_update_callback(
        ctx: *mut mpv_render_context,
        callback: Option<unsafe extern "C" fn(*mut c_void)>,
        callback_ctx: *mut c_void,
    );
    fn mpv_render_context_render(
        ctx: *mut mpv_render_context,
        params: *mut mpv_render_param,
    ) -> c_int;
    fn mpv_render_context_free(ctx: *mut mpv_render_context);
}

#[cfg(unix)]
unsafe extern "C" fn get_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    unsafe { libc::dlsym(libc::RTLD_DEFAULT, name) }
}

#[cfg(windows)]
unsafe extern "C" fn get_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    #[link(name = "opengl32")]
    unsafe extern "system" {
        fn wglGetProcAddress(lpszProc: *const c_char) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(lpModuleName: *const c_char) -> *mut c_void;
        fn GetProcAddress(hModule: *mut c_void, lpProcName: *const c_char) -> *mut c_void;
    }
    unsafe {
        let p = wglGetProcAddress(name);
        if !p.is_null() {
            return p;
        }
        let gl_mod = GetModuleHandleA(c"opengl32.dll".as_ptr());
        if !gl_mod.is_null() {
            GetProcAddress(gl_mod, name)
        } else {
            ptr::null_mut()
        }
    }
}

unsafe extern "C" fn on_mpv_render_update(ctx_ptr: *mut c_void) {
    if ctx_ptr.is_null() {
        return;
    }
    let egui_ctx = unsafe { &*(ctx_ptr as *const egui::Context) };
    egui_ctx.request_repaint();
}

struct MpvInner {
    handle: *mut mpv_handle,
    render_ctx: *mut mpv_render_context,
    wakeup_ctx_ptr: *mut egui::Context,
}

unsafe impl Send for MpvInner {}
unsafe impl Sync for MpvInner {}

impl Drop for MpvInner {
    fn drop(&mut self) {
        unsafe {
            if !self.render_ctx.is_null() {
                mpv_render_context_set_update_callback(self.render_ctx, None, ptr::null_mut());
                mpv_render_context_free(self.render_ctx);
            }
            if !self.handle.is_null() {
                mpv_terminate_destroy(self.handle);
            }
            if !self.wakeup_ctx_ptr.is_null() {
                drop(Box::from_raw(self.wakeup_ctx_ptr));
            }
        }
    }
}

#[derive(Clone)]
pub struct MpvGlPlayer {
    inner: Arc<Mutex<MpvInner>>,
}

impl MpvGlPlayer {
    pub fn new(egui_ctx: egui::Context) -> Result<Self, String> {
        unsafe {
            let handle = mpv_create();
            if handle.is_null() {
                return Err("mpv_create() returned null".to_owned());
            }

            let set_opt = |k: &CStr, v: &CStr| {
                mpv_set_option_string(handle, k.as_ptr(), v.as_ptr());
            };
            set_opt(c"vo", c"libmpv");
            set_opt(c"hwdec", c"auto-safe");
            set_opt(c"keep-open", c"yes");
            set_opt(c"sub-auto", c"fuzzy");
            set_opt(c"sid", c"1");
            set_opt(c"sub-visibility", c"yes");
            set_opt(c"sub-pos", c"95");

            let rc = mpv_initialize(handle);
            if rc < 0 {
                mpv_terminate_destroy(handle);
                return Err(format!("mpv_initialize failed with code {rc}"));
            }

            let api_type = c"opengl";
            let mut init_params = mpv_opengl_init_params {
                get_proc_address,
                get_proc_address_ctx: ptr::null_mut(),
            };
            let mut params = [
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_API_TYPE,
                    data: api_type.as_ptr() as *mut c_void,
                },
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
                    data: (&raw mut init_params).cast(),
                },
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_INVALID,
                    data: ptr::null_mut(),
                },
            ];

            let mut render_ctx: *mut mpv_render_context = ptr::null_mut();
            let rc = mpv_render_context_create(&raw mut render_ctx, handle, params.as_mut_ptr());
            if rc < 0 || render_ctx.is_null() {
                mpv_terminate_destroy(handle);
                return Err(format!("mpv_render_context_create failed with code {rc}"));
            }

            let wakeup_ctx_ptr = Box::into_raw(Box::new(egui_ctx));
            mpv_render_context_set_update_callback(
                render_ctx,
                Some(on_mpv_render_update),
                wakeup_ctx_ptr.cast(),
            );

            Ok(Self {
                inner: Arc::new(Mutex::new(MpvInner {
                    handle,
                    render_ctx,
                    wakeup_ctx_ptr,
                })),
            })
        }
    }

    pub fn load_file(&self, path: &str) -> Result<(), String> {
        let c_path = CString::new(path).map_err(|_| "Invalid file path".to_owned())?;
        let guard = self
            .inner
            .lock()
            .map_err(|_| "MPV lock poisoned".to_owned())?;
        let args = [c"loadfile".as_ptr(), c_path.as_ptr(), ptr::null()];
        let rc = unsafe { mpv_command(guard.handle, args.as_ptr()) };
        if rc < 0 {
            Err(format!("mpv loadfile failed with code {rc}"))
        } else {
            Ok(())
        }
    }

    pub fn set_paused(&self, paused: bool) {
        if let Ok(guard) = self.inner.lock() {
            let mut flag: c_int = i32::from(paused);
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"pause".as_ptr(),
                    MPV_FORMAT_FLAG,
                    (&raw mut flag).cast(),
                );
            }
        }
    }

    pub fn seek_absolute(&self, secs: f64) {
        if let Ok(guard) = self.inner.lock() {
            let mut val = secs;
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"time-pos".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    pub fn set_speed(&self, speed: f64) {
        if let Ok(guard) = self.inner.lock() {
            let mut val = speed;
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"speed".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    pub fn frame_step(&self) {
        if let Ok(guard) = self.inner.lock() {
            let args = [c"frame-step".as_ptr(), ptr::null()];
            unsafe {
                mpv_command(guard.handle, args.as_ptr());
            }
        }
    }

    pub fn set_muted(&self, muted: bool) {
        if let Ok(guard) = self.inner.lock() {
            let mut flag: c_int = i32::from(muted);
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"mute".as_ptr(),
                    MPV_FORMAT_FLAG,
                    (&raw mut flag).cast(),
                );
            }
        }
    }

    /// Sets playback volume (`0.0` = silent, `1.0` = 100%).
    pub fn set_volume(&self, volume_0_to_1: f64) {
        if let Ok(guard) = self.inner.lock() {
            let mut val = (volume_0_to_1 * 100.0).clamp(0.0, 100.0);
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"volume".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    /// Sets vertical subtitle placement (`0` = top of frame, `100` = bottom of frame).
    pub fn set_sub_pos(&self, pos: i32) {
        if let Ok(guard) = self.inner.lock() {
            let mut val = f64::from(pos.clamp(0, 100));
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"sub-pos".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    pub fn set_hwdec(&self, enabled: bool) {
        if let Ok(guard) = self.inner.lock() {
            let val = if enabled { c"auto-safe" } else { c"no" };
            unsafe {
                mpv_set_option_string(guard.handle, c"hwdec".as_ptr(), val.as_ptr());
            }
        }
    }

    pub fn set_ab_loop(&self, a: Option<f64>, b: Option<f64>) {
        if let Ok(guard) = self.inner.lock() {
            let mut va = a.unwrap_or(-1.0);
            let mut vb = b.unwrap_or(-1.0);
            unsafe {
                mpv_set_property(
                    guard.handle,
                    c"ab-loop-a".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut va).cast(),
                );
                mpv_set_property(
                    guard.handle,
                    c"ab-loop-b".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut vb).cast(),
                );
            }
        }
    }

    pub fn screenshot_to_file(&self, out_path: &str) -> Result<(), String> {
        let c_path = CString::new(out_path).map_err(|_| "Invalid path".to_owned())?;
        let guard = self
            .inner
            .lock()
            .map_err(|_| "MPV lock poisoned".to_owned())?;
        let args = [
            c"screenshot-to-file".as_ptr(),
            c_path.as_ptr(),
            c"subtitles".as_ptr(),
            ptr::null(),
        ];
        let rc = unsafe { mpv_command(guard.handle, args.as_ptr()) };
        if rc < 0 {
            Err(format!("screenshot failed: {rc}"))
        } else {
            Ok(())
        }
    }

    pub fn position_and_duration(&self) -> (f64, f64) {
        let Ok(guard) = self.inner.lock() else {
            return (0.0, 0.0);
        };
        let mut pos: f64 = 0.0;
        let mut dur: f64 = 0.0;
        unsafe {
            mpv_get_property(
                guard.handle,
                c"time-pos".as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&raw mut pos).cast(),
            );
            mpv_get_property(
                guard.handle,
                c"duration".as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&raw mut dur).cast(),
            );
        }
        (pos.max(0.0), dur.max(0.0))
    }

    pub fn render_into_fbo(&self, fbo: c_int, width: c_int, height: c_int) {
        if let Ok(guard) = self.inner.lock() {
            let mut fbo_param = mpv_opengl_fbo {
                fbo,
                w: width,
                h: height,
                internal_format: 0,
            };
            let mut flip_y: c_int = 1;
            let mut params = [
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_OPENGL_FBO,
                    data: (&raw mut fbo_param).cast(),
                },
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_FLIP_Y,
                    data: (&raw mut flip_y).cast(),
                },
                mpv_render_param {
                    param_type: MPV_RENDER_PARAM_INVALID,
                    data: ptr::null_mut(),
                },
            ];
            unsafe {
                mpv_render_context_render(guard.render_ctx, params.as_mut_ptr());
            }
        }
    }
}

/// Headless audio-only libmpv player for music playback while browsing.
#[derive(Clone)]
pub struct MpvAudioPlayer {
    handle: Arc<Mutex<AudioHandle>>,
}

struct AudioHandle(*mut mpv_handle);
unsafe impl Send for AudioHandle {}
unsafe impl Sync for AudioHandle {}

impl Drop for AudioHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { mpv_terminate_destroy(self.0) };
        }
    }
}

impl MpvAudioPlayer {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let handle = mpv_create();
            if handle.is_null() {
                return Err("mpv_create() returned null".to_owned());
            }
            mpv_set_option_string(handle, c"vid".as_ptr(), c"no".as_ptr());
            mpv_set_option_string(handle, c"vo".as_ptr(), c"null".as_ptr());
            let rc = mpv_initialize(handle);
            if rc < 0 {
                mpv_terminate_destroy(handle);
                return Err(format!("mpv_initialize audio failed: {rc}"));
            }
            Ok(Self {
                handle: Arc::new(Mutex::new(AudioHandle(handle))),
            })
        }
    }

    pub fn load_file(&self, path: &str) -> Result<(), String> {
        let c_path = CString::new(path).map_err(|_| "Invalid audio path".to_owned())?;
        let guard = self
            .handle
            .lock()
            .map_err(|_| "Audio lock poisoned".to_owned())?;
        let args = [c"loadfile".as_ptr(), c_path.as_ptr(), ptr::null()];
        let rc = unsafe { mpv_command(guard.0, args.as_ptr()) };
        if rc < 0 {
            Err(format!("mpv audio loadfile failed: {rc}"))
        } else {
            Ok(())
        }
    }

    pub fn set_paused(&self, paused: bool) {
        if let Ok(guard) = self.handle.lock() {
            let mut flag: c_int = i32::from(paused);
            unsafe {
                mpv_set_property(
                    guard.0,
                    c"pause".as_ptr(),
                    MPV_FORMAT_FLAG,
                    (&raw mut flag).cast(),
                );
            }
        }
    }

    pub fn seek_absolute(&self, secs: f64) {
        if let Ok(guard) = self.handle.lock() {
            let mut val = secs;
            unsafe {
                mpv_set_property(
                    guard.0,
                    c"time-pos".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    pub fn position_and_duration(&self) -> (f64, f64) {
        let Ok(guard) = self.handle.lock() else {
            return (0.0, 0.0);
        };
        let mut pos: f64 = 0.0;
        let mut dur: f64 = 0.0;
        unsafe {
            mpv_get_property(
                guard.0,
                c"time-pos".as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&raw mut pos).cast(),
            );
            mpv_get_property(
                guard.0,
                c"duration".as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&raw mut dur).cast(),
            );
        }
        (pos.max(0.0), dur.max(0.0))
    }

    pub fn set_replay_gain(&self, enabled: bool) {
        if let Ok(guard) = self.handle.lock() {
            let val = if enabled { c"track" } else { c"no" };
            unsafe {
                mpv_set_option_string(guard.0, c"replaygain".as_ptr(), val.as_ptr());
            }
        }
    }

    pub fn set_gapless(&self, enabled: bool) {
        if let Ok(guard) = self.handle.lock() {
            let val = if enabled { c"yes" } else { c"no" };
            unsafe {
                mpv_set_option_string(guard.0, c"gapless-audio".as_ptr(), val.as_ptr());
            }
        }
    }

    /// Sets audio playback volume (`0.0` = silent, `1.0` = 100%).
    pub fn set_volume(&self, volume_0_to_1: f64) {
        if let Ok(guard) = self.handle.lock() {
            let mut val = (volume_0_to_1 * 100.0).clamp(0.0, 100.0);
            unsafe {
                mpv_set_property(
                    guard.0,
                    c"volume".as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&raw mut val).cast(),
                );
            }
        }
    }

    #[allow(dead_code)]
    pub fn set_muted(&self, muted: bool) {
        if let Ok(guard) = self.handle.lock() {
            let mut flag: c_int = i32::from(muted);
            unsafe {
                mpv_set_property(
                    guard.0,
                    c"mute".as_ptr(),
                    MPV_FORMAT_FLAG,
                    (&raw mut flag).cast(),
                );
            }
        }
    }
}
