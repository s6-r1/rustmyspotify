#![cfg(target_os = "macos")]

use core::ffi::{c_char, c_double, c_ulong, c_void};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::CString;
use std::ptr;
use std::sync::Once;
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSPoint {
    x: c_double,
    y: c_double,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSSize {
    width: c_double,
    height: c_double,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSRect {
    origin: NSPoint,
    size: NSSize,
}

impl NSRect {
    fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: NSPoint { x, y },
            size: NSSize { width, height },
        }
    }
}

#[derive(Clone, Debug)]
pub enum NativeBarAction {
    PlayPause,
    Prev,
    Next,
    Shuffle,
    Repeat,
    ToggleQueue,
    ToggleMute,
    NavBack,
    NavForward,
    Seek(f64),
    Volume(u8),
    ToggleShield,
    ToggleLayout,
    ToggleSpotdl,
    ToggleNativeSettings,
    DownloadCurrent,
    CheckOrApplyUpdate,
    OpenReportBug,
    OpenFeedback,
    SidebarNav(String),
    SidebarPlaylist(usize),
    SidebarUser,
    SidebarSettings,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidebarPlaylistItem {
    pub title: String,
    pub art_url: String,
}

#[derive(Clone, Debug, Default)]
pub struct SidebarSync {
    pub active_nav: String,
    pub user_name: String,
    pub user_ava_url: String,
    pub update_available: bool,
    pub playlists: Vec<SidebarPlaylistItem>,
}

#[derive(Clone, Debug, Default)]
pub struct NowPlayingSync {
    pub visible: bool,
    pub title: String,
    pub artist: String,
    pub time: String,
    pub progress: f64,
    pub playing: bool,
    pub shuffle: bool,
    pub repeat_mode: u8, // 0 = off, 1 = all, 2 = one
    pub art_url: String,
    pub lyrics_avail: bool,
    pub lyrics_on: bool,
    pub queue_avail: bool,
    pub queue_on: bool,
}

#[link(name = "objc", kind = "dylib")]
#[link(name = "AppKit", kind = "framework")]
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_allocateClassPair(
        superclass: *mut c_void,
        name: *const c_char,
        extra_bytes: usize,
    ) -> *mut c_void;
    fn class_addMethod(
        cls: *mut c_void,
        name: *mut c_void,
        imp: *const c_void,
        types: *const c_char,
    ) -> bool;
    fn objc_registerClassPair(cls: *mut c_void);
    fn objc_msgSend();
}

unsafe fn cls(name: &core::ffi::CStr) -> *mut c_void {
    unsafe { objc_getClass(name.as_ptr()) }
}

unsafe fn sel(name: &core::ffi::CStr) -> *mut c_void {
    unsafe { sel_registerName(name.as_ptr()) }
}

unsafe fn nsstring(s: &str) -> *mut c_void {
    let clean = CString::new(s.replace('\0', "")).unwrap_or_default();
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        f(
            cls(c"NSString"),
            sel(c"stringWithUTF8String:"),
            clean.as_ptr(),
        )
    }
}

unsafe fn srgb_color(r: f64, g: f64, b: f64, a: f64) -> *mut c_void {
    unsafe {
        let f: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            c_double,
            c_double,
            c_double,
            c_double,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
        f(
            cls(c"NSColor"),
            sel(c"colorWithSRGBRed:green:blue:alpha:"),
            r,
            g,
            b,
            a,
        )
    }
}

unsafe fn system_color(selector: &core::ffi::CStr) -> *mut c_void {
    unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        f(cls(c"NSColor"), sel(selector))
    }
}

unsafe fn sf_symbol(name: &str, pt_size: f64, weight: f64) -> *mut c_void {
    unsafe {
        let f_sym: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
        let base = f_sym(
            cls(c"NSImage"),
            sel(c"imageWithSystemSymbolName:accessibilityDescription:"),
            nsstring(name),
            ptr::null_mut(),
        );
        if base.is_null() {
            return ptr::null_mut();
        }
        let f_cfg: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            c_double,
            c_double,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
        let cfg = f_cfg(
            cls(c"NSImageSymbolConfiguration"),
            sel(c"configurationWithPointSize:weight:"),
            pt_size,
            weight,
        );
        if cfg.is_null() {
            return base;
        }
        let f_apply: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let configured = f_apply(base, sel(c"imageWithSymbolConfiguration:"), cfg);
        if configured.is_null() {
            base
        } else {
            configured
        }
    }
}

struct HandlerContext {
    on_action: Box<dyn Fn(NativeBarAction)>,
    on_toggle_vol_popover: Box<dyn Fn()>,
    on_close_settings: Box<dyn Fn()>,
    on_hover_seek: Box<dyn Fn(bool)>,
    last_seek_interaction: Cell<Option<Instant>>,
}

// Single main-thread handler pointer (AppKit UI always runs on the main thread).
thread_local! {
    static HANDLER_CTX: Cell<*const HandlerContext> = const { Cell::new(ptr::null()) };
}

fn with_ctx<F: FnOnce(&HandlerContext)>(f: F) {
    HANDLER_CTX.with(|cell| {
        let p = cell.get();
        if !p.is_null() {
            unsafe { f(&*p) };
        }
    });
}

extern "C" fn act_play(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::PlayPause));
}
extern "C" fn act_prev(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::Prev));
}
extern "C" fn act_next(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::Next));
}
extern "C" fn act_shuffle(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::Shuffle));
}
extern "C" fn act_repeat(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::Repeat));
}
extern "C" fn act_queue(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::ToggleQueue));
}
extern "C" fn act_nav_back(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::NavBack));
}
extern "C" fn act_nav_fwd(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::NavForward));
}
extern "C" fn act_vol_btn(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_toggle_vol_popover)());
}
extern "C" fn act_mute(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::ToggleMute));
}
extern "C" fn act_seek(_this: *mut c_void, _cmd: *mut c_void, sender: *mut c_void) {
    if sender.is_null() {
        return;
    }
    let val = unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_double =
            std::mem::transmute(objc_msgSend as *const ());
        f(sender, sel(c"doubleValue"))
    };
    with_ctx(|ctx| {
        ctx.last_seek_interaction.set(Some(Instant::now()));
        (ctx.on_action)(NativeBarAction::Seek(val.clamp(0.0, 1.0)));
    });
}
extern "C" fn act_volume(_this: *mut c_void, _cmd: *mut c_void, sender: *mut c_void) {
    if sender.is_null() {
        return;
    }
    let val = unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_double =
            std::mem::transmute(objc_msgSend as *const ());
        f(sender, sel(c"doubleValue"))
    };
    let pct = val.round().clamp(0.0, 100.0) as u8;
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::Volume(pct)));
}
extern "C" fn hover_entered(_this: *mut c_void, _cmd: *mut c_void, _event: *mut c_void) {
    with_ctx(|ctx| (ctx.on_hover_seek)(true));
}
extern "C" fn hover_exited(_this: *mut c_void, _cmd: *mut c_void, _event: *mut c_void) {
    with_ctx(|ctx| (ctx.on_hover_seek)(false));
}
extern "C" fn act_close_settings(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_close_settings)());
}
extern "C" fn backdrop_mouse_down(_this: *mut c_void, _cmd: *mut c_void, _event: *mut c_void) {
    with_ctx(|ctx| (ctx.on_close_settings)());
}
extern "C" fn act_shield_sw(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::ToggleShield));
}
extern "C" fn act_layout_sw(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::ToggleLayout);
    });
}
extern "C" fn act_spotdl_sw(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::ToggleSpotdl));
}
extern "C" fn act_native_settings_sw(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::ToggleNativeSettings);
    });
}
extern "C" fn act_download(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::DownloadCurrent);
    });
}
extern "C" fn act_update(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::CheckOrApplyUpdate);
    });
}
extern "C" fn act_report_bug(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::OpenReportBug);
    });
}
extern "C" fn act_feedback(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| {
        (ctx.on_close_settings)();
        (ctx.on_action)(NativeBarAction::OpenFeedback);
    });
}

const SIDEBAR_NAV_KEYS: [&str; 9] = [
    "search",
    "home",
    "new",
    "recent",
    "artists",
    "albums",
    "liked",
    "madeforyou",
    "playlists",
];

extern "C" fn act_sidebar_nav(_this: *mut c_void, _cmd: *mut c_void, sender: *mut c_void) {
    if sender.is_null() {
        return;
    }
    let tag = unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        f(sender, sel(c"tag"))
    };
    if let Ok(idx) = usize::try_from(tag)
        && let Some(&nav) = SIDEBAR_NAV_KEYS.get(idx)
    {
        with_ctx(|ctx| (ctx.on_action)(NativeBarAction::SidebarNav(nav.to_string())));
    }
}

extern "C" fn act_sidebar_playlist(_this: *mut c_void, _cmd: *mut c_void, sender: *mut c_void) {
    if sender.is_null() {
        return;
    }
    let tag = unsafe {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        f(sender, sel(c"tag"))
    };
    if let Ok(idx) = usize::try_from(tag) {
        with_ctx(|ctx| (ctx.on_action)(NativeBarAction::SidebarPlaylist(idx)));
    }
}

extern "C" fn act_sidebar_settings(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::SidebarSettings));
}

extern "C" fn act_sidebar_user(_this: *mut c_void, _cmd: *mut c_void, _sender: *mut c_void) {
    with_ctx(|ctx| (ctx.on_action)(NativeBarAction::SidebarUser));
}

extern "C" fn flipped_yes(_this: *mut c_void, _cmd: *mut c_void) -> bool {
    true
}

extern "C" fn sidebar_drag_mouse_down(this: *mut c_void, _cmd: *mut c_void, event: *mut c_void) {
    if this.is_null() || event.is_null() {
        return;
    }
    unsafe {
        let f_get: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let win = f_get(this, sel(c"window"));
        if !win.is_null() {
            let f_drag: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            f_drag(win, sel(c"performWindowDragWithEvent:"), event);
        }
    }
}

static REGISTER_CLASSES: Once = Once::new();

unsafe fn ensure_custom_classes() {
    REGISTER_CLASSES.call_once(|| unsafe {
        let nsobj = cls(c"NSObject");
        let target_cls = objc_allocateClassPair(nsobj, c"RmsNativeBarTarget".as_ptr(), 0);
        if !target_cls.is_null() {
            let methods: &[(&core::ffi::CStr, *const c_void)] = &[
                (c"onPlay:", act_play as *const c_void),
                (c"onPrev:", act_prev as *const c_void),
                (c"onNext:", act_next as *const c_void),
                (c"onShuffle:", act_shuffle as *const c_void),
                (c"onRepeat:", act_repeat as *const c_void),
                (c"onQueue:", act_queue as *const c_void),
                (c"onNavBack:", act_nav_back as *const c_void),
                (c"onNavFwd:", act_nav_fwd as *const c_void),
                (c"onVolBtn:", act_vol_btn as *const c_void),
                (c"onMute:", act_mute as *const c_void),
                (c"onSeek:", act_seek as *const c_void),
                (c"onVolume:", act_volume as *const c_void),
                (c"onCloseSettings:", act_close_settings as *const c_void),
                (c"onShieldSwitch:", act_shield_sw as *const c_void),
                (c"onLayoutSwitch:", act_layout_sw as *const c_void),
                (c"onSpotdlSwitch:", act_spotdl_sw as *const c_void),
                (c"onNativeSettingsSwitch:", act_native_settings_sw as *const c_void),
                (c"onDownload:", act_download as *const c_void),
                (c"onUpdate:", act_update as *const c_void),
                (c"onReportBug:", act_report_bug as *const c_void),
                (c"onFeedback:", act_feedback as *const c_void),
                (c"onSidebarNav:", act_sidebar_nav as *const c_void),
                (c"onSidebarPlaylist:", act_sidebar_playlist as *const c_void),
                (c"onSidebarSettings:", act_sidebar_settings as *const c_void),
                (c"onSidebarUser:", act_sidebar_user as *const c_void),
            ];
            for (name, imp) in methods {
                class_addMethod(target_cls, sel(name), *imp, c"v@:@".as_ptr());
            }
            objc_registerClassPair(target_cls);
        }

        let nsview = cls(c"NSView");
        let track_cls = objc_allocateClassPair(nsview, c"RmsSeekHoverView".as_ptr(), 0);
        if !track_cls.is_null() {
            class_addMethod(
                track_cls,
                sel(c"mouseEntered:"),
                hover_entered as *const c_void,
                c"v@:@".as_ptr(),
            );
            class_addMethod(
                track_cls,
                sel(c"mouseExited:"),
                hover_exited as *const c_void,
                c"v@:@".as_ptr(),
            );
            objc_registerClassPair(track_cls);
        }

        let back_cls = objc_allocateClassPair(nsview, c"RmsSettingsBackdropView".as_ptr(), 0);
        if !back_cls.is_null() {
            class_addMethod(
                back_cls,
                sel(c"mouseDown:"),
                backdrop_mouse_down as *const c_void,
                c"v@:@".as_ptr(),
            );
            objc_registerClassPair(back_cls);
        }

        let flipped_cls = objc_allocateClassPair(nsview, c"RmsFlippedView".as_ptr(), 0);
        if !flipped_cls.is_null() {
            class_addMethod(
                flipped_cls,
                sel(c"isFlipped"),
                flipped_yes as *const c_void,
                c"B@:".as_ptr(),
            );
            objc_registerClassPair(flipped_cls);
        }

        let drag_cls = objc_allocateClassPair(nsview, c"RmsSidebarDragView".as_ptr(), 0);
        if !drag_cls.is_null() {
            class_addMethod(
                drag_cls,
                sel(c"mouseDown:"),
                sidebar_drag_mouse_down as *const c_void,
                c"v@:@".as_ptr(),
            );
            objc_registerClassPair(drag_cls);
        }
    });
}

unsafe fn make_glass_view(frame: NSRect, corner_radius: f64) -> (*mut c_void, *mut c_void) {
    unsafe {
        let f_alloc: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let f_init_rect: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
            std::mem::transmute(objc_msgSend as *const ());

        let content_rect = NSRect::new(0.0, 0.0, frame.size.width, frame.size.height);
        let content_view = f_init_rect(
            f_alloc(cls(c"NSView"), sel(c"alloc")),
            sel(c"initWithFrame:"),
            content_rect,
        );

        let glass_cls = cls(c"NSGlassEffectView");
        if !glass_cls.is_null() {
            let glass = f_init_rect(
                f_alloc(glass_cls, sel(c"alloc")),
                sel(c"initWithFrame:"),
                frame,
            );
            // Style 0 = Regular Apple HIG Liquid Glass (tracks System Settings transparency live)
            f_set_isize(glass, sel(c"setStyle:"), 0);
            f_set_f64(glass, sel(c"setCornerRadius:"), corner_radius);
            f_set_obj(glass, sel(c"setContentView:"), content_view);
            return (glass, content_view);
        }

        // Fallback for pre-macOS 26 systems
        let vev = f_init_rect(
            f_alloc(cls(c"NSVisualEffectView"), sel(c"alloc")),
            sel(c"initWithFrame:"),
            frame,
        );
        f_set_isize(vev, sel(c"setMaterial:"), 13); // NSVisualEffectMaterialHUDWindow
        f_set_isize(vev, sel(c"setBlendingMode:"), 1); // WithinWindow
        f_set_isize(vev, sel(c"setState:"), 1); // Active
        f_set_bool(vev, sel(c"setWantsLayer:"), true);
        let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let layer = f_get_obj(vev, sel(c"layer"));
        if !layer.is_null() {
            f_set_f64(layer, sel(c"setCornerRadius:"), corner_radius);
            f_set_bool(layer, sel(c"setMasksToBounds:"), true);
        }
        f_set_obj(vev, sel(c"addSubview:"), content_view);
        (vev, content_view)
    }
}

unsafe fn make_sidebar_glass_view(frame: NSRect) -> *mut c_void {
    unsafe {
        let f_alloc: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let f_init_rect: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            std::mem::transmute(objc_msgSend as *const ());

        let vev = f_init_rect(
            f_alloc(cls(c"NSVisualEffectView"), sel(c"alloc")),
            sel(c"initWithFrame:"),
            frame,
        );
        f_set_isize(vev, sel(c"setMaterial:"), 13); // NSVisualEffectMaterialHUDWindow
        f_set_isize(vev, sel(c"setBlendingMode:"), 1); // WithinWindow
        f_set_isize(vev, sel(c"setState:"), 1); // Active
        vev
    }
}

unsafe fn make_icon_button(
    symbol: &str,
    pt_size: f64,
    weight: f64,
    target: *mut c_void,
    action_sel: &core::ffi::CStr,
    tooltip: &str,
) -> *mut c_void {
    unsafe {
        let img = sf_symbol(symbol, pt_size, weight);
        let f_btn: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
        let btn = f_btn(
            cls(c"NSButton"),
            sel(c"buttonWithImage:target:action:"),
            img,
            target,
            sel(action_sel),
        );
        let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_ulong: unsafe extern "C" fn(*mut c_void, *mut c_void, c_ulong) =
            std::mem::transmute(objc_msgSend as *const ());
        f_set_bool(btn, sel(c"setBordered:"), false);
        // NSImageOnly = 1
        f_set_ulong(btn, sel(c"setImagePosition:"), 1);
        f_set_obj(
            btn,
            sel(c"setContentTintColor:"),
            system_color(c"labelColor"),
        );
        f_set_obj(btn, sel(c"setToolTip:"), nsstring(tooltip));
        btn
    }
}

unsafe fn make_label(text: &str, font_size: f64, weight: f64, color: *mut c_void, monospaced: bool, align_right: bool) -> *mut c_void {
    unsafe {
        let f_lbl: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let lbl = f_lbl(
            cls(c"NSTextField"),
            sel(c"labelWithString:"),
            nsstring(text),
        );
        let f_font: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            c_double,
            c_double,
        ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
        let font = if monospaced {
            f_font(
                cls(c"NSFont"),
                sel(c"monospacedDigitSystemFontOfSize:weight:"),
                font_size,
                weight,
            )
        } else {
            f_font(
                cls(c"NSFont"),
                sel(c"systemFontOfSize:weight:"),
                font_size,
                weight,
            )
        };
        let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_ulong: unsafe extern "C" fn(*mut c_void, *mut c_void, c_ulong) =
            std::mem::transmute(objc_msgSend as *const ());
        let f_set_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            std::mem::transmute(objc_msgSend as *const ());
        f_set_obj(lbl, sel(c"setFont:"), font);
        f_set_obj(lbl, sel(c"setTextColor:"), color);
        // NSLineBreakByTruncatingTail = 4
        f_set_ulong(lbl, sel(c"setLineBreakMode:"), 4);
        if align_right {
            // NSTextAlignmentRight = 2
            f_set_isize(lbl, sel(c"setAlignment:"), 2);
        }
        lbl
    }
}

pub struct MacOsNowPlayingBar {
    parent_content_view: *mut c_void,
    pill_glass: *mut c_void,
    pill_content: *mut c_void,
    btn_shuffle: *mut c_void,
    btn_prev: *mut c_void,
    btn_play: *mut c_void,
    btn_next: *mut c_void,
    btn_repeat: *mut c_void,
    art_box: *mut c_void,
    art_image_view: *mut c_void,
    seek_hover_view: *mut c_void,
    lbl_title: *mut c_void,
    lbl_artist: *mut c_void,
    lbl_time: *mut c_void,
    seek_slider: *mut c_void,
    btn_queue: *mut c_void,
    btn_vol: *mut c_void,

    nav_glass: *mut c_void,
    btn_nav_back: *mut c_void,
    btn_nav_fwd: *mut c_void,

    left_sidebar_container: *mut c_void,
    left_sidebar_glass: *mut c_void,
    left_sidebar_content: *mut c_void,
    sidebar_drag_view: *mut c_void,
    sidebar_scroll: *mut c_void,
    sidebar_doc: *mut c_void,
    sidebar_footer: *mut c_void,
    sidebar_nav_bgs: Vec<*mut c_void>,
    sidebar_nav_lbls: Vec<*mut c_void>,
    sidebar_pl_rows: Vec<(*mut c_void, *mut c_void, *mut c_void)>,
    sidebar_user_lbl: *mut c_void,
    sidebar_user_ava_view: *mut c_void,
    sidebar_update_dot: *mut c_void,
    right_sidebar_glass: *mut c_void,

    vol_glass: *mut c_void,
    lbl_vol_pct: *mut c_void,
    vol_slider: *mut c_void,
    btn_vol_mute: *mut c_void,

    settings_backdrop: *mut c_void,
    settings_glass: *mut c_void,
    lbl_set_tier: *mut c_void,
    lbl_set_vol_pct: *mut c_void,
    set_vol_slider: *mut c_void,
    set_btn_mute: *mut c_void,
    lbl_set_shield_sub: *mut c_void,
    sw_shield: *mut c_void,
    sw_layout: *mut c_void,
    sw_spotdl: *mut c_void,
    btn_set_update: *mut c_void,

    _target: *mut c_void,
    ctx_ptr: *mut HandlerContext,

    win_w: Cell<f64>,
    win_h: Cell<f64>,
    right_sidebar_w: Cell<f64>,
    seek_hovered: Cell<bool>,
    vol_open: Cell<bool>,
    settings_open: Cell<bool>,
    lyrics_avail: Cell<bool>,
    queue_avail: Cell<bool>,
    visible: Cell<bool>,
    current_art_url: RefCell<String>,
    sidebar_user_ava_url: RefCell<String>,
    sidebar_pl_urls: RefCell<Vec<String>>,
    sidebar_art_cache: RefCell<HashMap<String, Vec<u8>>>,
    last_playing: Cell<bool>,
    last_repeat_mode: Cell<u8>,
}

impl MacOsNowPlayingBar {
    pub fn new<F>(
        ns_window: *mut c_void,
        init_win_w: f64,
        init_win_h: f64,
        init_vol: u8,
        init_muted: bool,
        on_action: F,
    ) -> Option<std::rc::Rc<Self>>
    where
        F: Fn(NativeBarAction) + 'static,
    {
        if ns_window.is_null() {
            return None;
        }
        unsafe {
            ensure_custom_classes();

            let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_alloc: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_init: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_init_rect: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_ulong: unsafe extern "C" fn(*mut c_void, *mut c_void, c_ulong) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_add_above: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                isize,
                *mut c_void,
            ) = std::mem::transmute(objc_msgSend as *const ());

            // Allow native Liquid Glass sidebar to refract desktop/windows behind the window
            f_set_bool(ns_window, sel(c"setOpaque:"), false);
            f_set_obj(ns_window, sel(c"setBackgroundColor:"), system_color(c"clearColor"));

            let parent_content_view = f_get_obj(ns_window, sel(c"contentView"));
            if parent_content_view.is_null() {
                return None;
            }

            let target = f_init(
                f_alloc(cls(c"RmsNativeBarTarget"), sel(c"alloc")),
                sel(c"init"),
            );

            let green = srgb_color(0.118, 0.843, 0.376, 1.0); // #1ed760

            // Build main Now Playing Liquid Glass pill
            let (pill_glass, pill_content) =
                make_glass_view(NSRect::new(240.0, 14.0, 640.0, 56.0), 28.0);

            let btn_shuffle = make_icon_button("shuffle", 13.0, 0.2, target, c"onShuffle:", "Shuffle");
            let btn_prev = make_icon_button("backward.fill", 14.0, 0.3, target, c"onPrev:", "Previous");
            let btn_play = make_icon_button("play.fill", 18.0, 0.4, target, c"onPlay:", "Play / Pause");
            let btn_next = make_icon_button("forward.fill", 14.0, 0.3, target, c"onNext:", "Next");
            let btn_repeat = make_icon_button("repeat", 13.0, 0.2, target, c"onRepeat:", "Repeat");

            // Artwork container with rounded corners + fallback music note
            let art_box = f_init_rect(
                f_alloc(cls(c"NSView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(174.0, 9.0, 38.0, 38.0),
            );
            f_set_bool(art_box, sel(c"setWantsLayer:"), true);
            let art_layer = f_get_obj(art_box, sel(c"layer"));
            if !art_layer.is_null() {
                f_set_f64(art_layer, sel(c"setCornerRadius:"), 8.0);
                f_set_bool(art_layer, sel(c"setMasksToBounds:"), true);
                let bg_ns = srgb_color(1.0, 1.0, 1.0, 0.08);
                let cg_color = f_get_obj(bg_ns, sel(c"CGColor"));
                f_set_obj(art_layer, sel(c"setBackgroundColor:"), cg_color);
            }
            let art_image_view = f_init_rect(
                f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 0.0, 38.0, 38.0),
            );
            // NSImageScaleAxesIndependently = 1 / ProportionallyUpOrDown = 3
            f_set_ulong(art_image_view, sel(c"setImageScaling:"), 3);
            let fallback_note = sf_symbol("music.note", 15.0, 0.2);
            f_set_obj(art_image_view, sel(c"setImage:"), fallback_note);
            f_set_obj(
                art_image_view,
                sel(c"setContentTintColor:"),
                system_color(c"tertiaryLabelColor"),
            );
            f_set_obj(art_box, sel(c"addSubview:"), art_image_view);

            // Hover-sensitive center stack containing Title, Artist, Time, and Native Liquid Glass Seeker
            let seek_hover_view = f_init_rect(
                f_alloc(cls(c"RmsSeekHoverView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(220.0, 2.0, 300.0, 52.0),
            );
            // NSTrackingMouseEnteredAndExited (0x01) | NSTrackingActiveAlways (0x80) | NSTrackingInVisibleRect (0x200) = 0x281
            let f_init_ta: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NSRect,
                c_ulong,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let tracking_area = f_init_ta(
                f_alloc(cls(c"NSTrackingArea"), sel(c"alloc")),
                sel(c"initWithRect:options:owner:userInfo:"),
                NSRect::new(0.0, 0.0, 0.0, 0.0),
                0x281,
                seek_hover_view,
                ptr::null_mut(),
            );
            f_set_obj(seek_hover_view, sel(c"addTrackingArea:"), tracking_area);

            let lbl_title = make_label(
                "Not Playing",
                12.5,
                0.3, // Semibold
                system_color(c"labelColor"),
                false,
                false,
            );
            let lbl_artist = make_label(
                "Spotify",
                11.0,
                0.0, // Regular
                system_color(c"secondaryLabelColor"),
                false,
                false,
            );
            let lbl_time = make_label(
                "",
                10.5,
                0.0,
                system_color(c"tertiaryLabelColor"),
                true,
                true,
            );

            let f_slider: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                c_double,
                c_double,
                c_double,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let seek_slider = f_slider(
                cls(c"NSSlider"),
                sel(c"sliderWithValue:minValue:maxValue:target:action:"),
                0.0,
                0.0,
                1.0,
                target,
                sel(c"onSeek:"),
            );
            f_set_bool(seek_slider, sel(c"setContinuous:"), true);
            f_set_obj(seek_slider, sel(c"setTrackFillColor:"), green);
            // NSControlSizeMini = 2 when idle; expands to NSControlSizeRegular = 0 on hover!
            f_set_ulong(seek_slider, sel(c"setControlSize:"), 2);

            for sub in [lbl_title, lbl_artist, lbl_time, seek_slider] {
                f_set_obj(seek_hover_view, sel(c"addSubview:"), sub);
            }

            let btn_queue = make_icon_button(
                "list.bullet",
                14.0,
                0.2,
                target,
                c"onQueue:",
                "Toggle Queue",
            );
            let btn_vol = make_icon_button(
                "speaker.wave.2.fill",
                14.0,
                0.2,
                target,
                c"onVolBtn:",
                "Volume",
            );

            for sub in [
                btn_shuffle,
                btn_prev,
                btn_play,
                btn_next,
                btn_repeat,
                art_box,
                seek_hover_view,
                btn_queue,
                btn_vol,
            ] {
                f_set_obj(pill_content, sel(c"addSubview:"), sub);
            }

            // Build Top-Left Liquid Glass Back / Forward Navigation Pill
            let (nav_glass, nav_content) =
                make_glass_view(NSRect::new(236.0, init_win_h - 46.0, 68.0, 32.0), 16.0);
            let btn_nav_back = make_icon_button(
                "chevron.backward",
                12.5,
                0.3,
                target,
                c"onNavBack:",
                "Back",
            );
            let btn_nav_fwd = make_icon_button(
                "chevron.forward",
                12.5,
                0.3,
                target,
                c"onNavFwd:",
                "Forward",
            );
            let f_set_frame_nav: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());
            f_set_frame_nav(btn_nav_back, sel(c"setFrame:"), NSRect::new(4.0, 2.0, 28.0, 28.0));
            f_set_frame_nav(btn_nav_fwd, sel(c"setFrame:"), NSRect::new(36.0, 2.0, 28.0, 28.0));
            f_set_obj(nav_content, sel(c"addSubview:"), btn_nav_back);
            f_set_obj(nav_content, sel(c"addSubview:"), btn_nav_fwd);

            // Build Native Liquid Glass Volume Popover above the Now Playing bar
            let (vol_glass, vol_content) =
                make_glass_view(NSRect::new(640.0, 80.0, 236.0, 102.0), 18.0);
            f_set_bool(vol_glass, sel(c"setHidden:"), true);

            let lbl_vol_head = make_label(
                "Volume",
                12.5,
                0.3,
                system_color(c"labelColor"),
                false,
                false,
            );
            let f_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());
            f_set_frame(lbl_vol_head, sel(c"setFrame:"), NSRect::new(14.0, 72.0, 90.0, 18.0));

            let lbl_vol_pct = make_label(
                "100%",
                12.5,
                0.4,
                green,
                true,
                true,
            );
            f_set_frame(lbl_vol_pct, sel(c"setFrame:"), NSRect::new(132.0, 72.0, 90.0, 18.0));

            let vol_min_ico = f_init_rect(
                f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(14.0, 41.0, 14.0, 18.0),
            );
            f_set_obj(vol_min_ico, sel(c"setImage:"), sf_symbol("speaker.fill", 11.0, 0.2));
            f_set_obj(vol_min_ico, sel(c"setContentTintColor:"), system_color(c"secondaryLabelColor"));

            let vol_max_ico = f_init_rect(
                f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(206.0, 41.0, 16.0, 18.0),
            );
            f_set_obj(vol_max_ico, sel(c"setImage:"), sf_symbol("speaker.wave.3.fill", 11.0, 0.2));
            f_set_obj(vol_max_ico, sel(c"setContentTintColor:"), system_color(c"secondaryLabelColor"));

            // Regular-size native macOS 27 Liquid Glass NSSlider (transparent lensing thumb on click & hold!)
            let vol_slider = f_slider(
                cls(c"NSSlider"),
                sel(c"sliderWithValue:minValue:maxValue:target:action:"),
                f64::from(init_vol),
                0.0,
                100.0,
                target,
                sel(c"onVolume:"),
            );
            f_set_bool(vol_slider, sel(c"setContinuous:"), true);
            f_set_ulong(vol_slider, sel(c"setControlSize:"), 0); // NSControlSizeRegular = 0
            f_set_obj(vol_slider, sel(c"setTrackFillColor:"), green);
            f_set_frame(vol_slider, sel(c"setFrame:"), NSRect::new(32.0, 38.0, 170.0, 24.0));

            let f_btn_title: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let btn_vol_mute = f_btn_title(
                cls(c"NSButton"),
                sel(c"buttonWithTitle:target:action:"),
                nsstring(if init_muted { "Unmute" } else { "Mute" }),
                target,
                sel(c"onMute:"),
            );
            f_set_bool(btn_vol_mute, sel(c"setBordered:"), false);
            f_set_bool(btn_vol_mute, sel(c"setWantsLayer:"), true);
            let mute_layer = f_get_obj(btn_vol_mute, sel(c"layer"));
            if !mute_layer.is_null() {
                f_set_f64(mute_layer, sel(c"setCornerRadius:"), 8.0);
                let bg = srgb_color(1.0, 1.0, 1.0, 0.12);
                f_set_obj(
                    mute_layer,
                    sel(c"setBackgroundColor:"),
                    f_get_obj(bg, sel(c"CGColor")),
                );
            }
            f_set_frame(btn_vol_mute, sel(c"setFrame:"), NSRect::new(14.0, 10.0, 208.0, 24.0));

            for sub in [lbl_vol_head, lbl_vol_pct, vol_min_ico, vol_slider, vol_max_ico, btn_vol_mute] {
                f_set_obj(vol_content, sel(c"addSubview:"), sub);
            }

            let f_set_isize_sb: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
                std::mem::transmute(objc_msgSend as *const ());

            // Docked full-height macOS Liquid Glass sidebar (NSGlassEffectView flush at 0,0, corner_radius 0).
            let (left_sidebar_glass, left_sidebar_glass_content) = make_glass_view(
                NSRect::new(0.0, 0.0, 220.0, init_win_h),
                0.0,
            );
            let left_sidebar_container = left_sidebar_glass;
            let left_sidebar_content = f_init_rect(
                f_alloc(cls(c"NSView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 0.0, 220.0, init_win_h),
            );
            f_set_obj(
                left_sidebar_glass_content,
                sel(c"addSubview:"),
                left_sidebar_content,
            );
            let sidebar_sep = f_init_rect(
                f_alloc(cls(c"NSView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(219.0, 0.0, 1.0, init_win_h),
            );
            f_set_bool(sidebar_sep, sel(c"setWantsLayer:"), true);
            let sep_layer = f_get_obj(sidebar_sep, sel(c"layer"));
            if !sep_layer.is_null() {
                let sep_col = srgb_color(1.0, 1.0, 1.0, 0.08);
                f_set_obj(
                    sep_layer,
                    sel(c"setBackgroundColor:"),
                    f_get_obj(sep_col, sel(c"CGColor")),
                );
            }
            // NSViewMinXMargin (1) | NSViewHeightSizable (16) = 17
            f_set_ulong(sidebar_sep, sel(c"setAutoresizingMask:"), 17);
            f_set_obj(left_sidebar_glass_content, sel(c"addSubview:"), sidebar_sep);
            let sidebar_drag_view = f_init_rect(
                f_alloc(cls(c"RmsSidebarDragView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, (init_win_h - 52.0).max(0.0), 220.0, 52.0),
            );

            let sidebar_footer = f_init_rect(
                f_alloc(cls(c"NSView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 0.0, 220.0, 48.0),
            );

            let sidebar_user_ava_view = f_init_rect(
                f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(14.0, 12.0, 24.0, 24.0),
            );
            f_set_bool(sidebar_user_ava_view, sel(c"setWantsLayer:"), true);
            let ava_layer = f_get_obj(sidebar_user_ava_view, sel(c"layer"));
            if !ava_layer.is_null() {
                f_set_f64(ava_layer, sel(c"setCornerRadius:"), 12.0);
                f_set_bool(ava_layer, sel(c"setMasksToBounds:"), true);
            }
            f_set_ulong(sidebar_user_ava_view, sel(c"setImageScaling:"), 3);
            f_set_obj(
                sidebar_user_ava_view,
                sel(c"setImage:"),
                sf_symbol("person.crop.circle.fill", 18.0, 0.2),
            );
            f_set_obj(
                sidebar_user_ava_view,
                sel(c"setContentTintColor:"),
                system_color(c"secondaryLabelColor"),
            );

            let sidebar_user_lbl = make_label(
                "Account",
                12.5,
                0.2,
                srgb_color(1.0, 1.0, 1.0, 1.0),
                false,
                false,
            );
            f_set_frame(sidebar_user_lbl, sel(c"setFrame:"), NSRect::new(46.0, 15.0, 130.0, 18.0));

            let btn_sidebar_user = f_btn_title(
                cls(c"NSButton"),
                sel(c"buttonWithTitle:target:action:"),
                nsstring(""),
                target,
                sel(c"onSidebarUser:"),
            );
            f_set_bool(btn_sidebar_user, sel(c"setBordered:"), false);
            f_set_bool(btn_sidebar_user, sel(c"setTransparent:"), true);
            f_set_frame(btn_sidebar_user, sel(c"setFrame:"), NSRect::new(10.0, 8.0, 170.0, 32.0));

            let btn_sidebar_settings = make_icon_button(
                "gearshape.fill",
                14.0,
                0.2,
                target,
                c"onSidebarSettings:",
                "Settings",
            );
            f_set_frame(
                btn_sidebar_settings,
                sel(c"setFrame:"),
                NSRect::new(182.0, 10.0, 28.0, 28.0),
            );

            let sidebar_update_dot = f_init_rect(
                f_alloc(cls(c"NSView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(203.0, 30.0, 6.0, 6.0),
            );
            f_set_bool(sidebar_update_dot, sel(c"setWantsLayer:"), true);
            let dot_layer = f_get_obj(sidebar_update_dot, sel(c"layer"));
            if !dot_layer.is_null() {
                f_set_f64(dot_layer, sel(c"setCornerRadius:"), 3.0);
                f_set_obj(
                    dot_layer,
                    sel(c"setBackgroundColor:"),
                    f_get_obj(green, sel(c"CGColor")),
                );
            }
            f_set_bool(sidebar_update_dot, sel(c"setHidden:"), true);

            for sub in [
                sidebar_user_ava_view,
                sidebar_user_lbl,
                btn_sidebar_user,
                btn_sidebar_settings,
                sidebar_update_dot,
            ] {
                f_set_obj(sidebar_footer, sel(c"addSubview:"), sub);
            }

            let scroll_h = (init_win_h - 52.0 - 48.0).max(40.0);
            let sidebar_scroll = f_init_rect(
                f_alloc(cls(c"NSScrollView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 48.0, 220.0, scroll_h),
            );
            f_set_bool(sidebar_scroll, sel(c"setDrawsBackground:"), false);
            f_set_bool(sidebar_scroll, sel(c"setHasVerticalScroller:"), true);
            f_set_bool(sidebar_scroll, sel(c"setAutohidesScrollers:"), true);
            f_set_isize_sb(sidebar_scroll, sel(c"setBorderType:"), 0); // NSNoBorder

            let sidebar_doc = f_init_rect(
                f_alloc(cls(c"RmsFlippedView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 0.0, 220.0, 600.0),
            );

            let mut sidebar_nav_bgs = Vec::with_capacity(9);
            let mut sidebar_nav_lbls = Vec::with_capacity(9);
            let nav_specs: [(usize, &str, &str); 9] = [
                (0, "magnifyingglass", "Search"),
                (1, "house.fill", "Home"),
                (2, "sparkles", "New"),
                (3, "clock.arrow.circlepath", "Recently Played"),
                (4, "music.mic", "Artists"),
                (5, "square.stack", "Albums"),
                (6, "heart.fill", "Liked Songs"),
                (7, "person.2.fill", "Made for You"),
                (8, "music.note.list", "All Playlists"),
            ];

            let mut doc_y = 6.0;
            for (idx, sym, title) in nav_specs {
                if idx == 3 {
                    doc_y += 10.0;
                    let cap = make_label(
                        "Library",
                        11.0,
                        0.3,
                        srgb_color(1.0, 1.0, 1.0, 0.72),
                        false,
                        false,
                    );
                    f_set_frame(cap, sel(c"setFrame:"), NSRect::new(18.0, doc_y, 184.0, 15.0));
                    f_set_obj(sidebar_doc, sel(c"addSubview:"), cap);
                    doc_y += 20.0;
                } else if idx == 8 {
                    doc_y += 10.0;
                    let cap = make_label(
                        "Playlists",
                        11.0,
                        0.3,
                        srgb_color(1.0, 1.0, 1.0, 0.72),
                        false,
                        false,
                    );
                    f_set_frame(cap, sel(c"setFrame:"), NSRect::new(18.0, doc_y, 184.0, 15.0));
                    f_set_obj(sidebar_doc, sel(c"addSubview:"), cap);
                    doc_y += 20.0;
                }

                let bg = f_init_rect(
                    f_alloc(cls(c"NSView"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(10.0, doc_y, 200.0, 30.0),
                );
                f_set_bool(bg, sel(c"setWantsLayer:"), true);
                let bg_layer = f_get_obj(bg, sel(c"layer"));
                if !bg_layer.is_null() {
                    f_set_f64(bg_layer, sel(c"setCornerRadius:"), 8.0);
                }

                let ico = f_init_rect(
                    f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(10.0, 7.0, 16.0, 16.0),
                );
                f_set_obj(ico, sel(c"setImage:"), sf_symbol(sym, 13.0, 0.2));
                f_set_obj(ico, sel(c"setContentTintColor:"), green);

                let lbl = make_label(
                    title,
                    13.0,
                    0.2,
                    srgb_color(1.0, 1.0, 1.0, 1.0),
                    false,
                    false,
                );
                f_set_frame(lbl, sel(c"setFrame:"), NSRect::new(34.0, 6.0, 158.0, 18.0));

                let btn = f_btn_title(
                    cls(c"NSButton"),
                    sel(c"buttonWithTitle:target:action:"),
                    nsstring(""),
                    target,
                    sel(c"onSidebarNav:"),
                );
                f_set_bool(btn, sel(c"setBordered:"), false);
                f_set_bool(btn, sel(c"setTransparent:"), true);
                f_set_isize_sb(btn, sel(c"setTag:"), idx as isize);
                f_set_frame(btn, sel(c"setFrame:"), NSRect::new(0.0, 0.0, 200.0, 30.0));

                for sub in [ico, lbl, btn] {
                    f_set_obj(bg, sel(c"addSubview:"), sub);
                }
                f_set_obj(sidebar_doc, sel(c"addSubview:"), bg);
                sidebar_nav_bgs.push(bg);
                sidebar_nav_lbls.push(lbl);
                doc_y += 32.0;
            }

            let mut sidebar_pl_rows = Vec::with_capacity(16);
            for i in 0..16usize {
                let row = f_init_rect(
                    f_alloc(cls(c"NSView"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(10.0, doc_y, 200.0, 32.0),
                );
                f_set_bool(row, sel(c"setHidden:"), true);

                let art_iv = f_init_rect(
                    f_alloc(cls(c"NSImageView"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(8.0, 4.0, 24.0, 24.0),
                );
                f_set_bool(art_iv, sel(c"setWantsLayer:"), true);
                let pl_art_layer = f_get_obj(art_iv, sel(c"layer"));
                if !pl_art_layer.is_null() {
                    f_set_f64(pl_art_layer, sel(c"setCornerRadius:"), 5.0);
                    f_set_bool(pl_art_layer, sel(c"setMasksToBounds:"), true);
                }
                f_set_ulong(art_iv, sel(c"setImageScaling:"), 3);
                f_set_obj(art_iv, sel(c"setImage:"), sf_symbol("music.note", 11.0, 0.2));
                f_set_obj(
                    art_iv,
                    sel(c"setContentTintColor:"),
                    system_color(c"tertiaryLabelColor"),
                );

                let lbl = make_label(
                    "",
                    12.5,
                    0.0,
                    srgb_color(1.0, 1.0, 1.0, 1.0),
                    false,
                    false,
                );
                f_set_frame(lbl, sel(c"setFrame:"), NSRect::new(38.0, 7.0, 154.0, 18.0));

                let btn = f_btn_title(
                    cls(c"NSButton"),
                    sel(c"buttonWithTitle:target:action:"),
                    nsstring(""),
                    target,
                    sel(c"onSidebarPlaylist:"),
                );
                f_set_bool(btn, sel(c"setBordered:"), false);
                f_set_bool(btn, sel(c"setTransparent:"), true);
                f_set_isize_sb(btn, sel(c"setTag:"), i as isize);
                f_set_frame(btn, sel(c"setFrame:"), NSRect::new(0.0, 0.0, 200.0, 32.0));

                for sub in [art_iv, lbl, btn] {
                    f_set_obj(row, sel(c"addSubview:"), sub);
                }
                f_set_obj(sidebar_doc, sel(c"addSubview:"), row);
                sidebar_pl_rows.push((row, art_iv, lbl));
                doc_y += 32.0;
            }

            f_set_frame(
                sidebar_doc,
                sel(c"setFrame:"),
                NSRect::new(0.0, 0.0, 220.0, doc_y + 12.0),
            );
            f_set_obj(sidebar_scroll, sel(c"setDocumentView:"), sidebar_doc);
            for sub in [sidebar_drag_view, sidebar_scroll, sidebar_footer] {
                f_set_obj(left_sidebar_content, sel(c"addSubview:"), sub);
            }

            let right_sidebar_glass = make_sidebar_glass_view(NSRect::new(init_win_w, 0.0, 0.0, init_win_h));
            f_set_bool(right_sidebar_glass, sel(c"setHidden:"), true);

            let subviews = f_get_obj(parent_content_view, sel(c"subviews"));
            let first_subview = if !subviews.is_null() {
                f_get_obj(subviews, sel(c"firstObject"))
            } else {
                ptr::null_mut()
            };
            f_add_above(
                parent_content_view,
                sel(c"addSubview:positioned:relativeTo:"),
                right_sidebar_glass,
                -1, // NSWindowBelow
                first_subview,
            );

            // Build Centered Native AppKit Liquid Glass Settings Panel + Click-Outside Scrim Backdrop
            let settings_backdrop = f_init_rect(
                f_alloc(cls(c"RmsSettingsBackdropView"), sel(c"alloc")),
                sel(c"initWithFrame:"),
                NSRect::new(0.0, 0.0, init_win_w, init_win_h),
            );
            f_set_bool(settings_backdrop, sel(c"setWantsLayer:"), true);
            let back_layer = f_get_obj(settings_backdrop, sel(c"layer"));
            if !back_layer.is_null() {
                let scrim = srgb_color(0.0, 0.0, 0.0, 0.25);
                f_set_obj(
                    back_layer,
                    sel(c"setBackgroundColor:"),
                    f_get_obj(scrim, sel(c"CGColor")),
                );
            }
            f_set_bool(settings_backdrop, sel(c"setHidden:"), true);

            let set_w = 480.0;
            let set_h = 460.0;
            let (settings_glass, set_content) =
                make_glass_view(NSRect::new(400.0, 200.0, set_w, set_h), 16.0);
            f_set_bool(settings_glass, sel(c"setHidden:"), true);

            let f_set_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
                std::mem::transmute(objc_msgSend as *const ());

            let make_group_box = |rect: NSRect| -> *mut c_void {
                let bx = f_init_rect(
                    f_alloc(cls(c"NSBox"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    rect,
                );
                f_set_isize(bx, sel(c"setBoxType:"), 0); // NSBoxPrimary
                f_set_isize(bx, sel(c"setTitlePosition:"), 0); // NSNoTitle
                bx
            };

            let make_hairline = |y: f64| -> *mut c_void {
                let sep = f_init_rect(
                    f_alloc(cls(c"NSBox"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(34.0, y, set_w - 68.0, 1.0),
                );
                f_set_isize(sep, sel(c"setBoxType:"), 2); // NSBoxSeparator
                sep
            };

            let make_native_btn = |title: &str, action_sel: &core::ffi::CStr, rect: NSRect| -> *mut c_void {
                let b = f_btn_title(
                    cls(c"NSButton"),
                    sel(c"buttonWithTitle:target:action:"),
                    nsstring(title),
                    target,
                    sel(action_sel),
                );
                f_set_ulong(b, sel(c"setBezelStyle:"), 1); // NSBezelStyleRounded (standard push button)
                f_set_frame(b, sel(c"setFrame:"), rect);
                b
            };

            let make_switch = |action_sel: &core::ffi::CStr, x: f64, y: f64, on: bool| -> *mut c_void {
                let sw = f_init_rect(
                    f_alloc(cls(c"NSSwitch"), sel(c"alloc")),
                    sel(c"initWithFrame:"),
                    NSRect::new(x, y, 42.0, 24.0),
                );
                f_set_obj(sw, sel(c"setTarget:"), target);
                f_set_obj(sw, sel(c"setAction:"), sel(action_sel));
                f_set_isize(sw, sel(c"setState:"), if on { 1 } else { 0 });
                sw
            };

            // Header (macOS System Settings sheet style)
            let lbl_set_head = make_label("Settings", 16.0, 0.4, system_color(c"labelColor"), false, false);
            f_set_frame(lbl_set_head, sel(c"setFrame:"), NSRect::new(24.0, 422.0, 160.0, 22.0));

            let lbl_set_tier = make_label("Spotify", 12.0, 0.2, system_color(c"secondaryLabelColor"), false, true);
            f_set_frame(lbl_set_tier, sel(c"setFrame:"), NSRect::new(280.0, 424.0, 176.0, 16.0));

            // Section 1: Audio
            let lbl_sec_audio = make_label("Audio", 11.5, 0.3, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_sec_audio, sel(c"setFrame:"), NSRect::new(28.0, 394.0, 200.0, 15.0));
            let box_audio = make_group_box(NSRect::new(20.0, 326.0, 440.0, 64.0));

            let lbl_set_vol = make_label("App Volume", 13.0, 0.2, system_color(c"labelColor"), false, false);
            f_set_frame(lbl_set_vol, sel(c"setFrame:"), NSRect::new(36.0, 362.0, 160.0, 18.0));

            let lbl_set_vol_pct = make_label("100%", 13.0, 0.3, green, true, true);
            f_set_frame(lbl_set_vol_pct, sel(c"setFrame:"), NSRect::new(330.0, 362.0, 114.0, 18.0));

            let set_vol_slider = f_slider(
                cls(c"NSSlider"),
                sel(c"sliderWithValue:minValue:maxValue:target:action:"),
                f64::from(init_vol),
                0.0,
                100.0,
                target,
                sel(c"onVolume:"),
            );
            f_set_bool(set_vol_slider, sel(c"setContinuous:"), true);
            f_set_ulong(set_vol_slider, sel(c"setControlSize:"), 0);
            f_set_obj(set_vol_slider, sel(c"setTrackFillColor:"), green);
            f_set_frame(set_vol_slider, sel(c"setFrame:"), NSRect::new(36.0, 334.0, 320.0, 22.0));

            let set_btn_mute = make_native_btn(
                if init_muted { "Unmute" } else { "Mute" },
                c"onMute:",
                NSRect::new(364.0, 332.0, 82.0, 26.0),
            );

            // Section 2: Interface & Playback
            let lbl_sec_iface = make_label("Interface & Playback", 11.5, 0.3, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_sec_iface, sel(c"setFrame:"), NSRect::new(28.0, 304.0, 240.0, 15.0));
            let box_iface = make_group_box(NSRect::new(20.0, 200.0, 440.0, 100.0));

            let lbl_sh_t = make_label("Ad Shield", 13.0, 0.2, system_color(c"labelColor"), false, false);
            f_set_frame(lbl_sh_t, sel(c"setFrame:"), NSRect::new(36.0, 274.0, 240.0, 17.0));
            let lbl_set_shield_sub = make_label("Blocks audio & banner ads", 11.0, 0.0, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_set_shield_sub, sel(c"setFrame:"), NSRect::new(36.0, 258.0, 320.0, 15.0));
            let sw_shield = make_switch(c"onShieldSwitch:", 404.0, 262.0, true);

            let sep_r2 = make_hairline(250.0);

            let lbl_ly_t = make_label("Native Menu", 13.0, 0.2, system_color(c"labelColor"), false, false);
            f_set_frame(lbl_ly_t, sel(c"setFrame:"), NSRect::new(36.0, 224.0, 240.0, 17.0));
            let lbl_ly_s = make_label("Use Fusion sidebar & Liquid Glass bar", 11.0, 0.0, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_ly_s, sel(c"setFrame:"), NSRect::new(36.0, 208.0, 320.0, 15.0));
            let sw_layout = make_switch(c"onLayoutSwitch:", 404.0, 212.0, true);

            // Section 3: Downloads
            let lbl_sec_dl = make_label("Downloads", 11.5, 0.3, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_sec_dl, sel(c"setFrame:"), NSRect::new(28.0, 178.0, 200.0, 15.0));
            let box_dl = make_group_box(NSRect::new(20.0, 122.0, 440.0, 52.0));

            let lbl_dl_t = make_label("spotdl Downloads", 13.0, 0.2, system_color(c"labelColor"), false, false);
            f_set_frame(lbl_dl_t, sel(c"setFrame:"), NSRect::new(36.0, 148.0, 240.0, 17.0));
            let lbl_dl_s = make_label("Download songs, albums & playlists", 11.0, 0.0, system_color(c"secondaryLabelColor"), false, false);
            f_set_frame(lbl_dl_s, sel(c"setFrame:"), NSRect::new(36.0, 132.0, 320.0, 15.0));
            let sw_spotdl = make_switch(c"onSpotdlSwitch:", 404.0, 136.0, true);

            // Action buttons
            let btn_set_dl = make_native_btn(
                "Download Current",
                c"onDownload:",
                NSRect::new(20.0, 86.0, 214.0, 26.0),
            );
            let btn_set_update = make_native_btn(
                "Check for Updates",
                c"onUpdate:",
                NSRect::new(246.0, 86.0, 214.0, 26.0),
            );
            let btn_set_bug = make_native_btn(
                "Report a Bug",
                c"onReportBug:",
                NSRect::new(20.0, 56.0, 214.0, 26.0),
            );
            let btn_set_fb = make_native_btn(
                "Send Feedback",
                c"onFeedback:",
                NSRect::new(246.0, 56.0, 214.0, 26.0),
            );

            // Prominent native default "Done" button at bottom-right
            let btn_done = make_native_btn("Done", c"onCloseSettings:", NSRect::new(382.0, 16.0, 78.0, 28.0));
            f_set_obj(btn_done, sel(c"setKeyEquivalent:"), nsstring("\r"));

            let lbl_ver = make_label(
                &format!("RustMySpotify • v{}", crate::updater::CURRENT_VERSION),
                11.0,
                0.0,
                system_color(c"tertiaryLabelColor"),
                false,
                false,
            );
            f_set_frame(lbl_ver, sel(c"setFrame:"), NSRect::new(24.0, 22.0, 220.0, 16.0));

            for sub in [
                box_audio,
                box_iface,
                box_dl,
                lbl_set_head,
                lbl_set_tier,
                lbl_sec_audio,
                lbl_set_vol,
                lbl_set_vol_pct,
                set_vol_slider,
                set_btn_mute,
                lbl_sec_iface,
                lbl_sh_t,
                lbl_set_shield_sub,
                sw_shield,
                sep_r2,
                lbl_ly_t,
                lbl_ly_s,
                sw_layout,
                lbl_sec_dl,
                lbl_dl_t,
                lbl_dl_s,
                sw_spotdl,
                btn_set_dl,
                btn_set_update,
                btn_set_bug,
                btn_set_fb,
                lbl_ver,
                btn_done,
            ] {
                f_set_obj(set_content, sel(c"addSubview:"), sub);
            }

            // NSWindowAbove = 1
            for top_view in [
                left_sidebar_container,
                pill_glass,
                nav_glass,
                vol_glass,
                settings_backdrop,
                settings_glass,
            ] {
                f_set_bool(top_view, sel(c"setHidden:"), true);
                f_add_above(
                    parent_content_view,
                    sel(c"addSubview:positioned:relativeTo:"),
                    top_view,
                    1,
                    ptr::null_mut(),
                );
            }

            // Dummy placeholder ctx_ptr replaced immediately after Rc creation
            let dummy_ctx = Box::into_raw(Box::new(HandlerContext {
                on_action: Box::new(on_action),
                on_toggle_vol_popover: Box::new(|| {}),
                on_close_settings: Box::new(|| {}),
                on_hover_seek: Box::new(|_| {}),
                last_seek_interaction: Cell::new(None),
            }));

            let bar = std::rc::Rc::new(Self {
                parent_content_view,
                pill_glass,
                pill_content,
                btn_shuffle,
                btn_prev,
                btn_play,
                btn_next,
                btn_repeat,
                art_box,
                art_image_view,
                seek_hover_view,
                lbl_title,
                lbl_artist,
                lbl_time,
                seek_slider,
                btn_queue,
                btn_vol,
                nav_glass,
                btn_nav_back,
                btn_nav_fwd,
                left_sidebar_container,
                left_sidebar_glass,
                left_sidebar_content,
                sidebar_drag_view,
                sidebar_scroll,
                sidebar_doc,
                sidebar_footer,
                sidebar_nav_bgs,
                sidebar_nav_lbls,
                sidebar_pl_rows,
                sidebar_user_lbl,
                sidebar_user_ava_view,
                sidebar_update_dot,
                right_sidebar_glass,
                vol_glass,
                lbl_vol_pct,
                vol_slider,
                btn_vol_mute,
                settings_backdrop,
                settings_glass,
                lbl_set_tier,
                lbl_set_vol_pct,
                set_vol_slider,
                set_btn_mute,
                lbl_set_shield_sub,
                sw_shield,
                sw_layout,
                sw_spotdl,
                btn_set_update,
                _target: target,
                ctx_ptr: dummy_ctx,
                win_w: Cell::new(init_win_w),
                win_h: Cell::new(init_win_h),
                right_sidebar_w: Cell::new(0.0),
                seek_hovered: Cell::new(false),
                vol_open: Cell::new(false),
                settings_open: Cell::new(false),
                lyrics_avail: Cell::new(false),
                queue_avail: Cell::new(true),
                visible: Cell::new(false),
                current_art_url: std::cell::RefCell::new(String::new()),
                sidebar_user_ava_url: RefCell::new(String::new()),
                sidebar_pl_urls: RefCell::new(Vec::new()),
                sidebar_art_cache: RefCell::new(HashMap::new()),
                last_playing: Cell::new(false),
                last_repeat_mode: Cell::new(0),
            });

            let weak_vol = std::rc::Rc::downgrade(&bar);
            let weak_set = std::rc::Rc::downgrade(&bar);
            let weak_hov = std::rc::Rc::downgrade(&bar);
            (*dummy_ctx).on_toggle_vol_popover = Box::new(move || {
                if let Some(b) = weak_vol.upgrade() {
                    b.set_settings_open(false);
                    b.set_volume_popover_open(!b.vol_open.get());
                }
            });
            (*dummy_ctx).on_close_settings = Box::new(move || {
                if let Some(b) = weak_set.upgrade() {
                    b.set_settings_open(false);
                }
            });
            (*dummy_ctx).on_hover_seek = Box::new(move |hovered| {
                if let Some(b) = weak_hov.upgrade() {
                    b.set_seek_hovered(hovered);
                }
            });

            HANDLER_CTX.with(|cell| cell.set(dummy_ctx));

            bar.sync_volume(init_vol, init_muted);
            bar.relayout();
            Some(bar)
        }
    }

    pub fn resize_window(&self, logical_w: f64, logical_h: f64) {
        self.win_w.set(logical_w);
        self.win_h.set(logical_h);
        self.relayout();
    }

    pub fn set_visible(&self, visible: bool) {
        if self.visible.get() == visible {
            return;
        }
        self.visible.set(visible);
        unsafe {
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            f_set_bool(self.pill_glass, sel(c"setHidden:"), !visible);
            f_set_bool(self.nav_glass, sel(c"setHidden:"), !visible);
            if !visible {
                f_set_bool(self.left_sidebar_container, sel(c"setHidden:"), true);
                f_set_bool(self.right_sidebar_glass, sel(c"setHidden:"), true);
                self.set_volume_popover_open(false);
            }
        }
        if visible {
            self.relayout();
        }
    }

    pub fn set_right_sidebar_width(&self, width: f64) {
        let clamped = width.max(0.0);
        if (self.right_sidebar_w.get() - clamped).abs() < 0.5 {
            return;
        }
        self.right_sidebar_w.set(clamped);
        self.relayout();
    }

    pub fn dismiss_popovers(&self) {
        self.set_volume_popover_open(false);
        self.set_settings_open(false);
    }

    pub fn toggle_settings_panel(&self) {
        let next = !self.settings_open.get();
        if next {
            self.set_volume_popover_open(false);
        }
        self.set_settings_open(next);
    }

    pub fn set_settings_open(&self, open: bool) {
        self.settings_open.set(open);
        let win_w = self.win_w.get().max(320.0);
        let win_h = self.win_h.get().max(360.0);
        let compact = win_w <= 640.0;
        let side_w = if compact { 0.0 } else { 220.0 };
        let avail = (win_w - side_w).max(280.0);
        let set_w = 480.0;
        let set_h = 460.0;
        let set_x = if self.visible.get() && !compact {
            (side_w + (avail - set_w) * 0.5).max(16.0).round()
        } else {
            ((win_w - set_w) * 0.5).max(16.0).round()
        };
        let target_y = ((win_h - set_h) * 0.5).max(20.0).round();

        unsafe {
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_timing: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());

            let anim_cls = cls(c"NSAnimationContext");
            let ease_out = f_timing(
                cls(c"CAMediaTimingFunction"),
                sel(c"functionWithName:"),
                nsstring("easeOut"),
            );
            if open {
                self.relayout();
                f_set_f64(self.settings_backdrop, sel(c"setAlphaValue:"), 0.0);
                f_set_f64(self.settings_glass, sel(c"setAlphaValue:"), 0.0);
                f_set_frame(
                    self.settings_glass,
                    sel(c"setFrame:"),
                    NSRect::new(set_x, target_y - 8.0, set_w, set_h),
                );
                f_set_bool(self.settings_backdrop, sel(c"setHidden:"), false);
                f_set_bool(self.settings_glass, sel(c"setHidden:"), false);

                f_void(anim_cls, sel(c"beginGrouping"));
                let ctx = f_get_obj(anim_cls, sel(c"currentContext"));
                f_set_f64(ctx, sel(c"setDuration:"), 0.18);
                f_set_bool(ctx, sel(c"setAllowsImplicitAnimation:"), true);
                if !ease_out.is_null() {
                    f_set_obj(ctx, sel(c"setTimingFunction:"), ease_out);
                }
                let back_anim = f_get_obj(self.settings_backdrop, sel(c"animator"));
                let glass_anim = f_get_obj(self.settings_glass, sel(c"animator"));
                f_set_f64(back_anim, sel(c"setAlphaValue:"), 1.0);
                f_set_f64(glass_anim, sel(c"setAlphaValue:"), 1.0);
                f_set_frame(
                    glass_anim,
                    sel(c"setFrame:"),
                    NSRect::new(set_x, target_y, set_w, set_h),
                );
                f_void(anim_cls, sel(c"endGrouping"));
            } else {
                f_void(anim_cls, sel(c"beginGrouping"));
                let ctx = f_get_obj(anim_cls, sel(c"currentContext"));
                f_set_f64(ctx, sel(c"setDuration:"), 0.14);
                f_set_bool(ctx, sel(c"setAllowsImplicitAnimation:"), true);
                if !ease_out.is_null() {
                    f_set_obj(ctx, sel(c"setTimingFunction:"), ease_out);
                }
                let back_anim = f_get_obj(self.settings_backdrop, sel(c"animator"));
                let glass_anim = f_get_obj(self.settings_glass, sel(c"animator"));
                f_set_f64(back_anim, sel(c"setAlphaValue:"), 0.0);
                f_set_f64(glass_anim, sel(c"setAlphaValue:"), 0.0);
                f_set_frame(
                    glass_anim,
                    sel(c"setFrame:"),
                    NSRect::new(set_x, target_y - 6.0, set_w, set_h),
                );
                f_void(anim_cls, sel(c"endGrouping"));
                f_set_bool(self.settings_backdrop, sel(c"setHidden:"), true);
                f_set_bool(self.settings_glass, sel(c"setHidden:"), true);
            }
        }
    }

    pub fn sync_settings(
        &self,
        shield: bool,
        blocked: u64,
        redesign: bool,
        spotdl_enabled: bool,
        _native_settings: bool,
        account_tier: &str,
        update_ver: Option<&str>,
    ) {
        unsafe {
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
                std::mem::transmute(objc_msgSend as *const ());

            let tier_text = match account_tier {
                "premium" => "Spotify Premium",
                "free" => "Spotify Free",
                _ => "Spotify",
            };
            f_set_obj(self.lbl_set_tier, sel(c"setStringValue:"), nsstring(tier_text));

            let shield_sub = if shield {
                format!("Active • {blocked} ads blocked")
            } else {
                "Off • Ads not filtered".to_string()
            };
            f_set_obj(
                self.lbl_set_shield_sub,
                sel(c"setStringValue:"),
                nsstring(&shield_sub),
            );

            f_set_isize(self.sw_shield, sel(c"setState:"), if shield { 1 } else { 0 });
            f_set_isize(self.sw_layout, sel(c"setState:"), if redesign { 1 } else { 0 });
            f_set_isize(
                self.sw_spotdl,
                sel(c"setState:"),
                if spotdl_enabled { 1 } else { 0 },
            );

            let upd_title = match update_ver {
                Some(v) if !v.is_empty() => format!("Update to v{v}"),
                _ => "Check for Updates".to_string(),
            };
            f_set_obj(self.btn_set_update, sel(c"setTitle:"), nsstring(&upd_title));
        }
    }

    fn set_volume_popover_open(&self, open: bool) {
        let next = open && self.visible.get();
        let was_open = self.vol_open.get();
        self.vol_open.set(next);

        let win_w = self.win_w.get().max(320.0);
        let compact = win_w <= 640.0;
        let side_w = if compact { 0.0 } else { 220.0 };
        let avail = (win_w - side_w).max(280.0);
        let pill_w = if compact {
            (win_w - 20.0).max(280.0)
        } else {
            (avail - 32.0).clamp(380.0, 684.0)
        };
        let pill_h = 56.0;
        let pill_x = (side_w + (avail - pill_w) * 0.5).round();
        let pill_y = 14.0;
        let vol_w = 236.0;
        let vol_h = 102.0;
        let vol_x = (pill_x + pill_w - vol_w).max(12.0);
        let vol_y = pill_y + pill_h + 10.0;

        unsafe {
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_timing: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());

            let tint = if next {
                srgb_color(0.118, 0.843, 0.376, 1.0)
            } else {
                system_color(c"labelColor")
            };
            f_set_obj(self.btn_vol, sel(c"setContentTintColor:"), tint);

            if next && !was_open {
                let anim_cls = cls(c"NSAnimationContext");
                let ease_out = f_timing(
                    cls(c"CAMediaTimingFunction"),
                    sel(c"functionWithName:"),
                    nsstring("easeOut"),
                );
                f_set_f64(self.vol_glass, sel(c"setAlphaValue:"), 0.0);
                f_set_frame(
                    self.vol_glass,
                    sel(c"setFrame:"),
                    NSRect::new(vol_x, vol_y - 8.0, vol_w, vol_h),
                );
                f_set_bool(self.vol_glass, sel(c"setHidden:"), false);

                f_void(anim_cls, sel(c"beginGrouping"));
                let ctx = f_get_obj(anim_cls, sel(c"currentContext"));
                f_set_f64(ctx, sel(c"setDuration:"), 0.16);
                f_set_bool(ctx, sel(c"setAllowsImplicitAnimation:"), true);
                if !ease_out.is_null() {
                    f_set_obj(ctx, sel(c"setTimingFunction:"), ease_out);
                }
                let vol_anim = f_get_obj(self.vol_glass, sel(c"animator"));
                f_set_f64(vol_anim, sel(c"setAlphaValue:"), 1.0);
                f_set_frame(
                    vol_anim,
                    sel(c"setFrame:"),
                    NSRect::new(vol_x, vol_y, vol_w, vol_h),
                );
                f_void(anim_cls, sel(c"endGrouping"));
            } else if !next {
                f_set_bool(self.vol_glass, sel(c"setHidden:"), true);
                f_set_f64(self.vol_glass, sel(c"setAlphaValue:"), 1.0);
                f_set_frame(
                    self.vol_glass,
                    sel(c"setFrame:"),
                    NSRect::new(vol_x, vol_y, vol_w, vol_h),
                );
            }
        }
    }

    fn set_seek_hovered(&self, hovered: bool) {
        self.seek_hovered.set(hovered);
    }

    pub fn sync_volume(&self, volume: u8, muted: bool) {
        unsafe {
            let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());

            let eff = if muted { 0 } else { volume };
            f_set_f64(self.vol_slider, sel(c"setDoubleValue:"), f64::from(eff));
            f_set_f64(self.set_vol_slider, sel(c"setDoubleValue:"), f64::from(eff));
            let pct_str = if muted {
                "Muted".to_string()
            } else {
                format!("{volume}%")
            };
            f_set_obj(self.lbl_vol_pct, sel(c"setStringValue:"), nsstring(&pct_str));
            f_set_obj(self.lbl_set_vol_pct, sel(c"setStringValue:"), nsstring(&pct_str));
            let mute_title = nsstring(if muted { "Unmute" } else { "Mute" });
            f_set_obj(self.btn_vol_mute, sel(c"setTitle:"), mute_title);
            f_set_obj(self.set_btn_mute, sel(c"setTitle:"), mute_title);

            for m_btn in [self.btn_vol_mute, self.set_btn_mute] {
                let mute_layer = f_get_obj(m_btn, sel(c"layer"));
                if !mute_layer.is_null() {
                    let bg = if muted {
                        srgb_color(0.937, 0.267, 0.267, 0.28)
                    } else {
                        srgb_color(1.0, 1.0, 1.0, 0.12)
                    };
                    f_set_obj(
                        mute_layer,
                        sel(c"setBackgroundColor:"),
                        f_get_obj(bg, sel(c"CGColor")),
                    );
                }
            }

            let sym = if muted || volume == 0 {
                "speaker.slash.fill"
            } else if volume < 38 {
                "speaker.wave.1.fill"
            } else if volume < 75 {
                "speaker.wave.2.fill"
            } else {
                "speaker.wave.3.fill"
            };
            f_set_obj(self.btn_vol, sel(c"setImage:"), sf_symbol(sym, 14.0, 0.2));
        }
    }

    /// Update state from WebView playback sync. Returns `Some(art_url)` if new artwork needs fetching.
    pub fn sync_playback(&self, state: &NowPlayingSync) -> Option<String> {
        self.set_visible(state.visible);
        if !state.visible {
            return None;
        }

        let mut layout_changed = false;
        if self.lyrics_avail.get() != state.lyrics_avail {
            self.lyrics_avail.set(state.lyrics_avail);
            layout_changed = true;
        }
        if self.queue_avail.get() != state.queue_avail {
            self.queue_avail.set(state.queue_avail);
            layout_changed = true;
        }

        unsafe {
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, c_double) =
                std::mem::transmute(objc_msgSend as *const ());

            let title = if state.title.is_empty() {
                "Not Playing"
            } else {
                &state.title
            };
            let artist = if state.artist.is_empty() {
                "Spotify"
            } else {
                &state.artist
            };
            f_set_obj(self.lbl_title, sel(c"setStringValue:"), nsstring(title));
            f_set_obj(self.lbl_artist, sel(c"setStringValue:"), nsstring(artist));
            f_set_obj(self.lbl_time, sel(c"setStringValue:"), nsstring(&state.time));

            if self.last_playing.get() != state.playing {
                self.last_playing.set(state.playing);
                let ico = if state.playing {
                    sf_symbol("pause.fill", 18.0, 0.4)
                } else {
                    sf_symbol("play.fill", 18.0, 0.4)
                };
                f_set_obj(self.btn_play, sel(c"setImage:"), ico);
            }

            let green = srgb_color(0.118, 0.843, 0.376, 1.0);
            let dim = system_color(c"secondaryLabelColor");
            f_set_obj(
                self.btn_shuffle,
                sel(c"setContentTintColor:"),
                if state.shuffle { green } else { dim },
            );

            if self.last_repeat_mode.get() != state.repeat_mode {
                self.last_repeat_mode.set(state.repeat_mode);
                let sym = if state.repeat_mode == 2 {
                    "repeat.1"
                } else {
                    "repeat"
                };
                f_set_obj(self.btn_repeat, sel(c"setImage:"), sf_symbol(sym, 13.0, 0.2));
            }
            f_set_obj(
                self.btn_repeat,
                sel(c"setContentTintColor:"),
                if state.repeat_mode > 0 { green } else { dim },
            );

            f_set_bool(self.btn_queue, sel(c"setHidden:"), !state.queue_avail);
            f_set_obj(
                self.btn_queue,
                sel(c"setContentTintColor:"),
                if state.queue_on { green } else { dim },
            );

            // Avoid snapping slider while the user is actively dragging the seeker
            let user_seeking = (*self.ctx_ptr)
                .last_seek_interaction
                .get()
                .is_some_and(|t| t.elapsed() < Duration::from_millis(450));
            if !user_seeking {
                f_set_f64(
                    self.seek_slider,
                    sel(c"setDoubleValue:"),
                    state.progress.clamp(0.0, 1.0),
                );
            }
        }

        if layout_changed {
            self.relayout();
        }

        let mut cur_art = self.current_art_url.borrow_mut();
        if state.art_url != *cur_art {
            *cur_art = state.art_url.clone();
            if state.art_url.is_empty() {
                unsafe {
                    let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                        std::mem::transmute(objc_msgSend as *const ());
                    f_set_obj(
                        self.art_image_view,
                        sel(c"setImage:"),
                        sf_symbol("music.note", 15.0, 0.2),
                    );
                }
            } else if state.art_url.starts_with("https://") {
                return Some(state.art_url.clone());
            }
        }
        None
    }

    pub fn set_artwork_bytes(&self, url: &str, bytes: &[u8]) {
        if bytes.is_empty() || *self.current_art_url.borrow() != url {
            return;
        }
        unsafe {
            let f_data: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *const c_void,
                usize,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let ns_data = f_data(
                cls(c"NSData"),
                sel(c"dataWithBytes:length:"),
                bytes.as_ptr().cast(),
                bytes.len(),
            );
            if ns_data.is_null() {
                return;
            }
            let f_alloc: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_init_data: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let img = f_init_data(
                f_alloc(cls(c"NSImage"), sel(c"alloc")),
                sel(c"initWithData:"),
                ns_data,
            );
            if !img.is_null() {
                let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                    std::mem::transmute(objc_msgSend as *const ());
                f_set_obj(self.art_image_view, sel(c"setImage:"), img);
            }
        }
    }

    pub fn sync_sidebar(&self, state: &SidebarSync) -> Vec<String> {
        let mut to_fetch = Vec::new();
        unsafe {
            let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_get_obj: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());

            for (idx, &bg) in self.sidebar_nav_bgs.iter().enumerate() {
                let active = SIDEBAR_NAV_KEYS.get(idx).copied() == Some(state.active_nav.as_str());
                let layer = f_get_obj(bg, sel(c"layer"));
                if !layer.is_null() {
                    let bg_color = if active {
                        srgb_color(1.0, 1.0, 1.0, 0.14)
                    } else {
                        system_color(c"clearColor")
                    };
                    f_set_obj(
                        layer,
                        sel(c"setBackgroundColor:"),
                        f_get_obj(bg_color, sel(c"CGColor")),
                    );
                }
                if let Some(&lbl) = self.sidebar_nav_lbls.get(idx) {
                    let txt_color = srgb_color(1.0, 1.0, 1.0, 1.0);
                    f_set_obj(lbl, sel(c"setTextColor:"), txt_color);
                }
            }

            let user_display = if state.user_name.is_empty() {
                "Account"
            } else {
                &state.user_name
            };
            f_set_obj(
                self.sidebar_user_lbl,
                sel(c"setStringValue:"),
                nsstring(user_display),
            );
            f_set_bool(
                self.sidebar_update_dot,
                sel(c"setHidden:"),
                !state.update_available,
            );

            *self.sidebar_user_ava_url.borrow_mut() = state.user_ava_url.clone();
            let cache = self.sidebar_art_cache.borrow();
            if state.user_ava_url.is_empty() {
                f_set_obj(
                    self.sidebar_user_ava_view,
                    sel(c"setImage:"),
                    sf_symbol("person.crop.circle.fill", 18.0, 0.2),
                );
            } else if let Some(bytes) = cache.get(&state.user_ava_url) {
                Self::apply_image_bytes(self.sidebar_user_ava_view, bytes);
            } else if state.user_ava_url.starts_with("https://") {
                to_fetch.push(state.user_ava_url.clone());
            }

            let mut pl_urls = Vec::with_capacity(self.sidebar_pl_rows.len());
            let mut visible_count = 0usize;
            for (idx, &(row, art_iv, lbl)) in self.sidebar_pl_rows.iter().enumerate() {
                if let Some(pl) = state.playlists.get(idx) {
                    visible_count = idx + 1;
                    f_set_bool(row, sel(c"setHidden:"), false);
                    f_set_obj(lbl, sel(c"setStringValue:"), nsstring(&pl.title));
                    pl_urls.push(pl.art_url.clone());
                    if pl.art_url.is_empty() {
                        f_set_obj(art_iv, sel(c"setImage:"), sf_symbol("music.note", 11.0, 0.2));
                    } else if let Some(bytes) = cache.get(&pl.art_url) {
                        Self::apply_image_bytes(art_iv, bytes);
                    } else {
                        f_set_obj(art_iv, sel(c"setImage:"), sf_symbol("music.note", 11.0, 0.2));
                        if pl.art_url.starts_with("https://") && !to_fetch.contains(&pl.art_url) {
                            to_fetch.push(pl.art_url.clone());
                        }
                    }
                } else {
                    f_set_bool(row, sel(c"setHidden:"), true);
                }
            }
            drop(cache);
            *self.sidebar_pl_urls.borrow_mut() = pl_urls;

            // Base nav items + 2 section headers take ~346pt; each playlist row adds 32pt
            let doc_h = 346.0 + (visible_count as f64) * 32.0 + 12.0;
            f_set_frame(
                self.sidebar_doc,
                sel(c"setFrame:"),
                NSRect::new(0.0, 0.0, 220.0, doc_h),
            );
        }
        to_fetch
    }

    pub fn set_sidebar_art_bytes(&self, url: &str, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.sidebar_art_cache
            .borrow_mut()
            .insert(url.to_string(), bytes.to_vec());
        unsafe {
            if *self.sidebar_user_ava_url.borrow() == url {
                Self::apply_image_bytes(self.sidebar_user_ava_view, bytes);
            }
            let pl_urls = self.sidebar_pl_urls.borrow();
            for (idx, pl_url) in pl_urls.iter().enumerate() {
                if pl_url == url
                    && let Some(&(_, art_iv, _)) = self.sidebar_pl_rows.get(idx)
                {
                    Self::apply_image_bytes(art_iv, bytes);
                }
            }
        }
    }

    unsafe fn apply_image_bytes(image_view: *mut c_void, bytes: &[u8]) {
        unsafe {
            let f_data: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *const c_void,
                usize,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let ns_data = f_data(
                cls(c"NSData"),
                sel(c"dataWithBytes:length:"),
                bytes.as_ptr().cast(),
                bytes.len(),
            );
            if ns_data.is_null() {
                return;
            }
            let f_alloc: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let f_init_data: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const ());
            let img = f_init_data(
                f_alloc(cls(c"NSImage"), sel(c"alloc")),
                sel(c"initWithData:"),
                ns_data,
            );
            if !img.is_null() {
                let f_set_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                    std::mem::transmute(objc_msgSend as *const ());
                f_set_obj(image_view, sel(c"setImage:"), img);
            }
        }
    }

    fn relayout(&self) {
        let _ = self.parent_content_view;
        let win_w = self.win_w.get().max(320.0);
        let compact = win_w <= 640.0;
        let side_w = if compact { 0.0 } else { 220.0 };
        let avail = (win_w - side_w).max(280.0);
        let pill_w = if compact {
            (win_w - 20.0).max(280.0)
        } else {
            (avail - 32.0).clamp(380.0, 684.0)
        };
        let pill_h = 56.0;
        let pill_x = (side_w + (avail - pill_w) * 0.5).round();
        let pill_y = 14.0;

        unsafe {
            let f_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect) =
                std::mem::transmute(objc_msgSend as *const ());
            let f_set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, bool) =
                std::mem::transmute(objc_msgSend as *const ());

            f_set_frame(
                self.pill_glass,
                sel(c"setFrame:"),
                NSRect::new(pill_x, pill_y, pill_w, pill_h),
            );
            f_set_frame(
                self.pill_content,
                sel(c"setFrame:"),
                NSRect::new(0.0, 0.0, pill_w, pill_h),
            );

            // Left transport controls
            let left_x;
            if compact {
                f_set_bool(self.btn_shuffle, sel(c"setHidden:"), true);
                f_set_bool(self.btn_repeat, sel(c"setHidden:"), true);
                f_set_frame(self.btn_prev, sel(c"setFrame:"), NSRect::new(10.0, 14.0, 28.0, 28.0));
                f_set_frame(self.btn_play, sel(c"setFrame:"), NSRect::new(40.0, 12.0, 32.0, 32.0));
                f_set_frame(self.btn_next, sel(c"setFrame:"), NSRect::new(74.0, 14.0, 28.0, 28.0));
                left_x = 108.0;
            } else {
                f_set_bool(self.btn_shuffle, sel(c"setHidden:"), false);
                f_set_bool(self.btn_repeat, sel(c"setHidden:"), false);
                f_set_frame(self.btn_shuffle, sel(c"setFrame:"), NSRect::new(12.0, 14.0, 26.0, 28.0));
                f_set_frame(self.btn_prev, sel(c"setFrame:"), NSRect::new(40.0, 14.0, 28.0, 28.0));
                f_set_frame(self.btn_play, sel(c"setFrame:"), NSRect::new(70.0, 12.0, 32.0, 32.0));
                f_set_frame(self.btn_next, sel(c"setFrame:"), NSRect::new(104.0, 14.0, 28.0, 28.0));
                f_set_frame(self.btn_repeat, sel(c"setFrame:"), NSRect::new(134.0, 14.0, 26.0, 28.0));
                left_x = 168.0;
            }

            // Right utility buttons (Volume, optional Queue, optional Lyrics)
            let mut rx = pill_w - 12.0;
            rx -= 28.0;
            f_set_frame(self.btn_vol, sel(c"setFrame:"), NSRect::new(rx, 14.0, 28.0, 28.0));

            if !compact && self.queue_avail.get() {
                rx -= 32.0;
                f_set_frame(self.btn_queue, sel(c"setFrame:"), NSRect::new(rx, 14.0, 28.0, 28.0));
                f_set_bool(self.btn_queue, sel(c"setHidden:"), false);
            } else {
                f_set_bool(self.btn_queue, sel(c"setHidden:"), true);
            }

            f_set_frame(self.art_box, sel(c"setFrame:"), NSRect::new(left_x, 9.0, 38.0, 38.0));

            let center_x = left_x + 46.0;
            let center_w = (rx - 10.0 - center_x).max(96.0);
            f_set_frame(
                self.seek_hover_view,
                sel(c"setFrame:"),
                NSRect::new(center_x, 2.0, center_w, 52.0),
            );

            let time_w = if center_w >= 190.0 { 74.0 } else { 0.0 };
            f_set_bool(self.lbl_time, sel(c"setHidden:"), time_w == 0.0);
            let meta_w = (center_w - time_w - 4.0).max(60.0);

            // Keep track name, artist, time, and seeker stationary on hover
            f_set_frame(self.lbl_title, sel(c"setFrame:"), NSRect::new(0.0, 32.0, meta_w, 16.0));
            f_set_frame(self.lbl_artist, sel(c"setFrame:"), NSRect::new(0.0, 18.0, meta_w, 14.0));
            if time_w > 0.0 {
                f_set_frame(
                    self.lbl_time,
                    sel(c"setFrame:"),
                    NSRect::new(center_w - time_w, 23.0, time_w, 14.0),
                );
            }
            f_set_frame(self.seek_slider, sel(c"setFrame:"), NSRect::new(0.0, 3.0, center_w, 13.0));

            // Volume popover anchored above right end of Now Playing bar
            let vol_w = 236.0;
            let vol_x = (pill_x + pill_w - vol_w).max(12.0);
            let vol_y = pill_y + pill_h + 10.0;
            f_set_frame(
                self.vol_glass,
                sel(c"setFrame:"),
                NSRect::new(vol_x, vol_y, vol_w, 102.0),
            );

            // Centered Native Liquid Glass Settings Panel + Sidebars
            let win_h = self.win_h.get().max(360.0);
            let show_left_glass = self.visible.get() && !compact;
            f_set_bool(self.left_sidebar_container, sel(c"setHidden:"), !show_left_glass);
            if show_left_glass {
                f_set_frame(
                    self.left_sidebar_container,
                    sel(c"setFrame:"),
                    NSRect::new(0.0, 0.0, 220.0, win_h),
                );
                f_set_frame(
                    self.left_sidebar_content,
                    sel(c"setFrame:"),
                    NSRect::new(0.0, 0.0, 220.0, win_h),
                );
                f_set_frame(
                    self.sidebar_drag_view,
                    sel(c"setFrame:"),
                    NSRect::new(0.0, (win_h - 52.0).max(0.0), 220.0, 52.0),
                );
                f_set_frame(
                    self.sidebar_footer,
                    sel(c"setFrame:"),
                    NSRect::new(0.0, 0.0, 220.0, 48.0),
                );
                f_set_frame(
                    self.sidebar_scroll,
                    sel(c"setFrame:"),
                    NSRect::new(0.0, 48.0, 220.0, (win_h - 52.0 - 48.0).max(40.0)),
                );
            }
            let right_w = self.right_sidebar_w.get();
            let show_right_glass = self.visible.get() && !compact && right_w > 0.5;
            f_set_bool(self.right_sidebar_glass, sel(c"setHidden:"), !show_right_glass);
            if show_right_glass {
                f_set_frame(
                    self.right_sidebar_glass,
                    sel(c"setFrame:"),
                    NSRect::new((win_w - right_w).max(0.0), 0.0, right_w, win_h),
                );
            }

            let nav_x = if compact { 48.0 } else { 236.0 };
            let nav_y = (win_h - 44.0).max(16.0);
            f_set_frame(
                self.nav_glass,
                sel(c"setFrame:"),
                NSRect::new(nav_x, nav_y, 68.0, 32.0),
            );
            f_set_frame(
                self.settings_backdrop,
                sel(c"setFrame:"),
                NSRect::new(0.0, 0.0, win_w, win_h),
            );
            let set_w = 480.0;
            let set_h = 460.0;
            let set_x = if self.visible.get() && !compact {
                (side_w + (avail - set_w) * 0.5).max(16.0).round()
            } else {
                ((win_w - set_w) * 0.5).max(16.0).round()
            };
            let set_y = ((win_h - set_h) * 0.5).max(20.0).round();
            f_set_frame(
                self.settings_glass,
                sel(c"setFrame:"),
                NSRect::new(set_x, set_y, set_w, set_h),
            );
        }
    }
}

pub fn fetch_https_bytes(url: &str) -> Option<Vec<u8>> {
    if !url.starts_with("https://") {
        return None;
    }
    unsafe {
        let f_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let ns_url = f_obj(cls(c"NSURL"), sel(c"URLWithString:"), nsstring(url));
        if ns_url.is_null() {
            return None;
        }
        let ns_data = f_obj(cls(c"NSData"), sel(c"dataWithContentsOfURL:"), ns_url);
        if ns_data.is_null() {
            return None;
        }
        let f_len: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
            std::mem::transmute(objc_msgSend as *const ());
        let f_bytes: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *const u8 =
            std::mem::transmute(objc_msgSend as *const ());
        let len = f_len(ns_data, sel(c"length"));
        let ptr = f_bytes(ns_data, sel(c"bytes"));
        if ptr.is_null() || len == 0 || len > 8 * 1024 * 1024 {
            return None;
        }
        Some(std::slice::from_raw_parts(ptr, len).to_vec())
    }
}

/// Lightweight parser for compact `np:` IPC payload (`key=value\n` lines) so we need zero serde dependencies.
pub fn parse_now_playing_ipc(payload: &str) -> NowPlayingSync {
    let mut out = NowPlayingSync {
        visible: true,
        queue_avail: true,
        ..Default::default()
    };
    for line in payload.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k {
            "vis" => out.visible = v == "1",
            "t" => out.title = v.to_string(),
            "a" => out.artist = v.to_string(),
            "tm" => out.time = v.to_string(),
            "p" => out.progress = v.parse::<f64>().unwrap_or(0.0).clamp(0.0, 1.0),
            "pl" => out.playing = v == "1",
            "sh" => out.shuffle = v == "1",
            "rp" => out.repeat_mode = v.parse::<u8>().unwrap_or(0),
            "art" => out.art_url = v.to_string(),
            "la" => out.lyrics_avail = v == "1",
            "lo" => out.lyrics_on = v == "1",
            "qa" => out.queue_avail = v == "1",
            "qo" => out.queue_on = v == "1",
            _ => {}
        }
    }
    out
}

pub fn parse_sidebar_ipc(payload: &str) -> SidebarSync {
    let mut out = SidebarSync::default();
    for line in payload.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k {
            "nav" => out.active_nav = v.to_string(),
            "user" => out.user_name = v.to_string(),
            "ava" => out.user_ava_url = v.to_string(),
            "upd" => out.update_available = v == "1",
            "pl" if out.playlists.len() < 16 => {
                let (title, art_url) = v.split_once('\t').unwrap_or((v, ""));
                if !title.is_empty() {
                    out.playlists.push(SidebarPlaylistItem {
                        title: title.to_string(),
                        art_url: art_url.to_string(),
                    });
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::parse_now_playing_ipc;

    #[test]
    fn parses_now_playing_ipc_payload() {
        let p = parse_now_playing_ipc(
            "vis=1\nt=Best Time\na=Brent Faiyaz\ntm=0:12 / 1:22\np=0.146\npl=1\nsh=1\nrp=2\nart=https://i.scdn.co/image/abc\nla=1\nlo=0\nqa=1\nqo=1",
        );
        assert!(p.visible);
        assert_eq!(p.title, "Best Time");
        assert_eq!(p.artist, "Brent Faiyaz");
        assert_eq!(p.time, "0:12 / 1:22");
        assert!((p.progress - 0.146).abs() < 1e-6);
        assert!(p.playing);
        assert!(p.shuffle);
        assert_eq!(p.repeat_mode, 2);
        assert_eq!(p.art_url, "https://i.scdn.co/image/abc");
        assert!(p.lyrics_avail);
        assert!(!p.lyrics_on);
        assert!(p.queue_avail);
        assert!(p.queue_on);
    }
}
