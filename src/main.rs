#![cfg_attr(not(test), windows_subsystem = "windows")]

mod adblock_engine;
mod icon;
mod icon_math;
#[cfg(target_os = "macos")]
mod macos_glass;
mod platform;
mod scripts;
mod state;
mod updater;

use adblock_engine::{AdblockEngine, BlockAction, custom_filters_path};
use platform::{TaskbarCommand, TaskbarMediaBar};
use state::{AppSettings, WindowGeometry};
use updater::StagedUpdate;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
#[cfg(not(target_os = "macos"))]
use tao::dpi::LogicalPosition;
use tao::dpi::{LogicalSize, PhysicalPosition};
#[cfg(not(target_os = "macos"))]
use tao::dpi::PhysicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Theme as TaoTheme, WindowBuilder};
#[cfg(target_os = "macos")]
use tray_icon::menu::AboutMetadata;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
#[cfg(not(target_os = "macos"))]
use wry::Rect;
use wry::{
    NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse, WebContext,
    WebViewBuilder,
};

#[cfg(target_os = "macos")]
use tao::platform::macos::{WindowBuilderExtMacOS, WindowExtMacOS};

#[cfg(target_os = "linux")]
use gtk::prelude::*;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

#[cfg(target_os = "windows")]
use tao::platform::windows::{EventLoopBuilderExtWindows, WindowExtWindows};
#[cfg(target_os = "windows")]
use wry::{
    MemoryUsageLevel, ScrollBarStyle, Theme as WryTheme, WebViewBuilderExtWindows,
    WebViewExtWindows,
};

const FEEDBACK_ISSUE_URL: &str = "https://github.com/yvs1n/rustmyspotify/issues/new?template=feature_request.yml&title=%5BFeature%5D%3A+";
#[cfg(not(target_os = "macos"))]
const TITLEBAR_HEIGHT: u32 = 38;

#[cfg(not(target_os = "macos"))]
fn titlebar_bounds(logical_w: u32) -> Rect {
    Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: LogicalSize::new(logical_w.max(1), TITLEBAR_HEIGHT).into(),
    }
}

#[cfg(not(target_os = "macos"))]
fn spotify_bounds(logical_w: u32, logical_h: u32) -> Rect {
    Rect {
        position: LogicalPosition::new(0, TITLEBAR_HEIGHT as i32).into(),
        size: LogicalSize::new(logical_w.max(1), logical_h.saturating_sub(TITLEBAR_HEIGHT).max(1))
            .into(),
    }
}

#[cfg(not(target_os = "macos"))]
fn js_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
        .replace('\r', "");
    format!("\"{escaped}\"")
}

#[derive(Debug)]
enum UserEvent {
    TitleChanged(String),
    PageFinished(String),
    IpcMessage(String),
    BlockedIncremented,
    UpdateStaged(StagedUpdate),
    UpdateCheckedNone,
    Taskbar(TaskbarCommand),
    TrayClick(TrayIconEvent),
    TrayMenu(MenuEvent),
    #[cfg(target_os = "macos")]
    NativeBar(macos_glass::NativeBarAction),
    #[cfg(target_os = "macos")]
    ArtworkLoaded(String, Vec<u8>),
}

fn main() {
    updater::cleanup_old_binary();
    let Some(_single_instance) = platform::acquire_single_instance() else {
        return;
    };
    platform::set_app_user_model_id();

    let enable_devtools = std::env::args().any(|arg| arg == "--devtools");
    #[cfg(target_os = "windows")]
    let enable_cdp = std::env::args().any(|arg| arg == "--cdp");

    let data_dir = state::app_data_dir();
    let profile_dir = data_dir.join("profile");
    let geom_path = data_dir.join("window.cfg");
    let app_cfg_path = data_dir.join("app.cfg");
    let filters_file = custom_filters_path(&data_dir);

    let mut geometry = WindowGeometry::load(&geom_path);
    let mut settings = AppSettings::load(&app_cfg_path);

    let adblock = Rc::new(RefCell::new(AdblockEngine::load_or_build(&data_dir)));
    let shield_enabled = Rc::new(Cell::new(settings.shield_enabled));
    let blocked_count = Rc::new(Cell::new(0u64));
    let current_url = Rc::new(RefCell::new(scripts::SPOTIFY_URL.to_string()));

    let mut event_loop_builder = EventLoopBuilder::<UserEvent>::with_user_event();
    #[cfg(target_os = "windows")]
    event_loop_builder.with_theme(Some(TaoTheme::Dark));
    let event_loop = event_loop_builder.build();
    #[cfg(target_os = "macos")]
    let _app_menu = init_macos_menu_bar();

    let tray_proxy = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        let _ = tray_proxy.send_event(UserEvent::TrayClick(event));
    }));

    let menu_proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = menu_proxy.send_event(UserEvent::TrayMenu(event));
    })));

    let win_icon = icon::window_icon();

    let mut window_builder = WindowBuilder::new()
        .with_title("RustMySpotify")
        .with_maximized(geometry.maximized)
        .with_window_icon(win_icon.clone())
        .with_visible(false);

    #[cfg(target_os = "macos")]
    {
        window_builder = window_builder
            .with_decorations(true)
            .with_inner_size(LogicalSize::new(
                f64::from(geometry.width.max(960)),
                f64::from(geometry.height.max(640)),
            ))
            .with_min_inner_size(LogicalSize::new(900.0, 600.0))
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true)
            .with_movable_by_window_background(false)
            .with_theme(None);
    }

    #[cfg(not(target_os = "macos"))]
    {
        window_builder = window_builder
            .with_decorations(false)
            .with_inner_size(PhysicalSize::new(geometry.width, geometry.height))
            .with_min_inner_size(LogicalSize::new(640.0, 480.0))
            .with_theme(Some(TaoTheme::Dark));
    }

    if let (Some(x), Some(y)) = (geometry.x, geometry.y) {
        window_builder = window_builder.with_position(PhysicalPosition::new(x, y));
    }

    let window = window_builder
        .build(&event_loop)
        .expect("Failed to create application window");

    #[cfg(target_os = "macos")]
    platform::configure_macos_unified_toolbar(window.ns_window());

    #[cfg(target_os = "windows")]
    let hwnd = window.hwnd();
    #[cfg(not(target_os = "windows"))]
    let hwnd = 0isize;

    #[cfg(target_os = "windows")]
    {
        platform::tag_main_window(hwnd);
        platform::apply_dark_titlebar(hwnd);
        window.set_taskbar_icon(win_icon);
        let tb_proxy = event_loop.create_proxy();
        platform::install_taskbar_hook(hwnd, move |cmd| {
            let _ = tb_proxy.send_event(UserEvent::Taskbar(cmd));
        });
    }

    let mut web_context = WebContext::new(Some(profile_dir));

    #[cfg(target_os = "linux")]
    let gtk_fixed = {
        let fixed = gtk::Fixed::new();
        if let Some(vbox) = window.default_vbox() {
            vbox.pack_start(&fixed, true, true, 0);
            fixed.show_all();
        }
        fixed
    };

    #[cfg(not(target_os = "macos"))]
    let init_logical = window.inner_size().to_logical::<u32>(window.scale_factor());

    #[cfg(not(target_os = "macos"))]
    let mut bar_web_context = WebContext::new(Some(data_dir.join("bar-profile")));

    #[cfg(not(target_os = "macos"))]
    let titlebar_webview = {
        let bar_ipc_proxy = event_loop.create_proxy();
        let mut bar_builder = WebViewBuilder::new_with_web_context(&mut bar_web_context)
            .with_background_color((12, 12, 14, 255))
            .with_devtools(enable_devtools)
            .with_hotkeys_zoom(false)
            .with_bounds(titlebar_bounds(init_logical.width))
            .with_html(scripts::TITLEBAR_HTML)
            .with_ipc_handler(move |req| {
                let _ = bar_ipc_proxy.send_event(UserEvent::IpcMessage(req.body().to_string()));
            });
        #[cfg(target_os = "windows")]
        {
            bar_builder = bar_builder
                .with_theme(WryTheme::Dark)
                .with_browser_accelerator_keys(enable_devtools)
                .with_default_context_menus(enable_devtools);
        }
        #[cfg(target_os = "windows")]
        let bar = bar_builder
            .build_as_child(&window)
            .expect("Failed to initialize separated titlebar WebView2");
        #[cfg(target_os = "linux")]
        let bar = bar_builder
            .build_gtk(&gtk_fixed)
            .expect("Failed to initialize separated titlebar WebKitGTK");
        bar
    };

    #[cfg(not(target_os = "macos"))]
    let spotify_init_script = format!("window.__rmsSeparateBar = true;\n{}", scripts::INIT_SCRIPT);
    #[cfg(target_os = "macos")]
    let spotify_init_script = scripts::INIT_SCRIPT.to_string();

    let title_proxy = event_loop.create_proxy();
    let load_proxy = event_loop.create_proxy();
    let ipc_proxy = event_loop.create_proxy();

    let mut webview_builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color((0, 0, 0, 255))
        .with_autoplay(true)
        .with_devtools(enable_devtools)
        .with_hotkeys_zoom(false)
        .with_back_forward_navigation_gestures(cfg!(target_os = "macos"))
        .with_general_autofill_enabled(false)
        .with_clipboard(true)
        .with_initialization_script(&spotify_init_script)
        .with_permission_handler(|kind| match kind {
            PermissionKind::Autoplay
            | PermissionKind::MediaKeySystemAccess
            | PermissionKind::ClipboardRead => PermissionResponse::Allow,
            _ => PermissionResponse::Deny,
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(UserEvent::TitleChanged(title));
        })
        .with_on_page_load_handler(move |event, url| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(UserEvent::PageFinished(url));
            }
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::IpcMessage(req.body().to_string()));
        })
        .with_navigation_handler(|url| {
            if scripts::is_allowed_in_app_url(&url) {
                true
            } else {
                platform::open_external_url(&url);
                false
            }
        })
        .with_new_window_req_handler(|url, _features| {
            if scripts::is_auth_popup_url(&url) {
                NewWindowResponse::Allow
            } else if scripts::is_google_recaptcha_url(&url) {
                NewWindowResponse::Deny
            } else {
                platform::open_external_url(&url);
                NewWindowResponse::Deny
            }
        });

    #[cfg(target_os = "macos")]
    {
        webview_builder = webview_builder.with_user_agent(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.4 Safari/605.1.15",
        );
    }

    #[cfg(target_os = "windows")]
    {
        let mut browser_args = String::from(
            "--autoplay-policy=no-user-gesture-required \
             --disable-background-timer-throttling \
             --disable-backgrounding-occluded-windows \
             --disable-renderer-backgrounding \
             --disable-domain-reliability \
             --no-pings \
             --disk-cache-size=67108864 \
             --disable-features=msWebOOUI,msPdfOOUI,Translate \
             --enable-gpu-rasterization",
        );
        if enable_cdp {
            browser_args.push_str(" --remote-debugging-port=9230");
        }
        webview_builder = webview_builder
            .with_theme(WryTheme::Dark)
            .with_scroll_bar_style(ScrollBarStyle::FluentOverlay)
            .with_browser_accelerator_keys(enable_devtools)
            .with_default_context_menus(enable_devtools)
            .with_additional_browser_args(&browser_args);
    }

    #[cfg(not(target_os = "macos"))]
    {
        webview_builder =
            webview_builder.with_bounds(spotify_bounds(init_logical.width, init_logical.height));
    }

    #[cfg(target_os = "macos")]
    let webview = webview_builder
        .build(&window)
        .expect("Failed to initialize embedded WebKit");
    #[cfg(target_os = "windows")]
    let webview = webview_builder
        .build_as_child(&window)
        .expect("Failed to initialize embedded WebView2");
    #[cfg(target_os = "linux")]
    let webview = webview_builder
        .build_gtk(&gtk_fixed)
        .expect("Failed to initialize embedded WebKitGTK");

    #[cfg(target_os = "macos")]
    let native_np_bar = {
        let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
        let np_proxy = event_loop.create_proxy();
        let bar = macos_glass::MacOsNowPlayingBar::new(
            window.ns_window(),
            logical.width,
            logical.height,
            settings.app_volume,
            settings.app_muted,
            move |action| {
                let _ = np_proxy.send_event(UserEvent::NativeBar(action));
            },
        );
        if let Some(ref b) = bar {
            b.set_visible(settings.redesign_enabled);
        }
        bar
    };

    #[cfg(target_os = "windows")]
    install_webview2_adblocker(
        &webview,
        Rc::clone(&adblock),
        Rc::clone(&shield_enabled),
        Rc::clone(&blocked_count),
        Rc::clone(&current_url),
        event_loop.create_proxy(),
    );

    let _ = webview.load_url(scripts::SPOTIFY_URL);

    // Tray menu setup
    let tray_menu = Menu::new();
    let item_toggle = MenuItem::new("Show / Hide Spotify", true, None);
    let item_play_pause = MenuItem::new("Play / Pause", true, None);
    let item_next = MenuItem::new("Next Track", true, None);
    let item_prev = MenuItem::new("Previous Track", true, None);

    let item_vol_mute = MenuItem::new(
        if settings.app_muted {
            "Unmute App"
        } else {
            "Mute App"
        },
        true,
        None,
    );
    let item_vol_100 = MenuItem::new("100%", true, None);
    let item_vol_75 = MenuItem::new("75%", true, None);
    let item_vol_50 = MenuItem::new("50%", true, None);
    let item_vol_25 = MenuItem::new("25%", true, None);
    let item_vol_10 = MenuItem::new("10%", true, None);
    let vol_submenu = Submenu::with_items(
        &format_volume_menu_label(settings.app_volume, settings.app_muted),
        true,
        &[
            &item_vol_mute,
            &PredefinedMenuItem::separator(),
            &item_vol_100,
            &item_vol_75,
            &item_vol_50,
            &item_vol_25,
            &item_vol_10,
        ],
    )
    .expect("Failed to create volume submenu");

    let item_shield = MenuItem::new(
        format_shield_menu_label(settings.shield_enabled, 0),
        true,
        None,
    );
    let item_layout = MenuItem::new(
        format_layout_menu_label(settings.redesign_enabled),
        true,
        None,
    );
    let item_edit_filters = MenuItem::new("Edit Custom Filters...", true, None);
    let item_reload_filters = MenuItem::new("Reload Filters", true, None);
    let item_update = MenuItem::new(
        format!("Check for Updates (v{})", updater::CURRENT_VERSION),
        true,
        None,
    );
    let item_reload = MenuItem::new("Reload Player", true, None);
    let item_feedback = MenuItem::new("Send Feedback / Feature Request...", true, None);
    let item_quit = MenuItem::new("Quit", true, None);

    let _ = tray_menu.append_items(&[
        &item_toggle,
        &PredefinedMenuItem::separator(),
        &item_play_pause,
        &item_next,
        &item_prev,
        &vol_submenu,
        &PredefinedMenuItem::separator(),
        &item_shield,
        &item_layout,
        &item_edit_filters,
        &item_reload_filters,
        &PredefinedMenuItem::separator(),
        &item_update,
        &item_feedback,
        &item_reload,
        &item_quit,
    ]);

    let toggle_id = item_toggle.id().clone();
    let play_pause_id = item_play_pause.id().clone();
    let next_id = item_next.id().clone();
    let prev_id = item_prev.id().clone();
    let vol_mute_id = item_vol_mute.id().clone();
    let vol_100_id = item_vol_100.id().clone();
    let vol_75_id = item_vol_75.id().clone();
    let vol_50_id = item_vol_50.id().clone();
    let vol_25_id = item_vol_25.id().clone();
    let vol_10_id = item_vol_10.id().clone();
    let shield_id = item_shield.id().clone();
    let layout_id = item_layout.id().clone();
    let edit_filters_id = item_edit_filters.id().clone();
    let reload_filters_id = item_reload_filters.id().clone();
    let update_id = item_update.id().clone();
    let reload_id = item_reload.id().clone();
    let feedback_id = item_feedback.id().clone();
    let quit_id = item_quit.id().clone();

    #[cfg(target_os = "macos")]
    let tray_icon: Option<tray_icon::TrayIcon> = {
        let _ = tray_menu;
        None
    };
    #[cfg(not(target_os = "macos"))]
    let tray_icon = icon::tray_icon().and_then(|ic| {
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("RustMySpotify")
            .with_icon(ic)
            .build()
            .ok()
    });

    window.set_visible(true);
    let _ = webview.focus();

    let mut taskbar_bar = TaskbarMediaBar::new(hwnd);
    if let Some(ref mut bar) = taskbar_bar {
        bar.ensure_buttons(false, settings.app_volume, settings.app_muted);
    }

    let mut is_hidden = false;
    let mut is_playing = false;
    let mut staged_update: Option<StagedUpdate> = None;
    let mut spotdl_available = platform::is_spotdl_installed();
    let mut account_tier = String::from("unknown");
    let mut manual_shield_override = false;
    #[cfg(not(target_os = "macos"))]
    let mut current_title = String::from("RustMySpotify");
    #[cfg(not(target_os = "macos"))]
    let mut last_dl_ready = false;
    let update_proxy = event_loop.create_proxy();

    spawn_update_check(update_proxy.clone(), true);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        #[cfg(not(target_os = "macos"))]
        let titlebar_opt: Option<&wry::WebView> = Some(&titlebar_webview);
        #[cfg(target_os = "macos")]
        let titlebar_opt: Option<&wry::WebView> = None;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                save_state_and_exit(
                    &window,
                    &mut geometry,
                    &geom_path,
                    &settings,
                    &app_cfg_path,
                    staged_update.take(),
                );
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                #[cfg(not(target_os = "macos"))]
                {
                    let logical = window.inner_size().to_logical::<u32>(window.scale_factor());
                    let _ = titlebar_webview.set_bounds(titlebar_bounds(logical.width));
                    let _ = webview.set_bounds(spotify_bounds(logical.width, logical.height));
                }
                #[cfg(target_os = "macos")]
                if let Some(ref b) = native_np_bar {
                    let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
                    b.resize_window(logical.width, logical.height);
                }
                #[cfg(target_os = "windows")]
                {
                    let level = if window.is_minimized() || is_hidden {
                        MemoryUsageLevel::Low
                    } else {
                        MemoryUsageLevel::Normal
                    };
                    let _ = webview.set_memory_usage_level(level);
                }
                sync_all_views(
                    &webview,
                    titlebar_opt,
                    shield_enabled.get(),
                    blocked_count.get(),
                    &settings,
                    window.is_maximized(),
                    staged_update.as_ref().map(|u| u.version.as_str()),
                    spotdl_available,
                    &account_tier,
                );
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::TitleChanged(raw_title) => {
                    let clean = raw_title.trim();
                    let clean_lower = clean.to_ascii_lowercase();
                    let display_title = if clean.is_empty()
                        || clean_lower == "spotify"
                        || clean_lower.starts_with("spotify – web player")
                        || clean_lower.starts_with("spotify - web player")
                    {
                        "RustMySpotify"
                    } else {
                        clean
                    };
                    window.set_title(display_title);
                    #[cfg(not(target_os = "macos"))]
                    {
                        current_title = display_title.to_string();
                        let _ = titlebar_webview.evaluate_script(&format!(
                            "window.__rmsBarTitle?.({});",
                            js_quote(display_title)
                        ));
                    }
                    if let Some(ref tray) = tray_icon {
                        let _ = tray.set_tooltip(Some(display_title));
                    }
                    platform::apply_app_volume(settings.app_volume, settings.app_muted);
                }
                UserEvent::PageFinished(url) => {
                    if url.starts_with("chrome-error://") {
                        let _ = webview.load_html(scripts::OFFLINE_HTML);
                        return;
                    }
                    *current_url.borrow_mut() = url.clone();
                    if shield_enabled.get() {
                        let css = adblock.borrow().cosmetic_css(&url);
                        if !css.is_empty() {
                            let _ = webview.evaluate_script(&scripts::build_cosmetic_css_script(&css));
                        }
                    }
                    sync_all_views(
                        &webview,
                        titlebar_opt,
                        shield_enabled.get(),
                        blocked_count.get(),
                        &settings,
                        window.is_maximized(),
                        staged_update.as_ref().map(|u| u.version.as_str()),
                        spotdl_available,
                        &account_tier,
                    );
                    platform::apply_app_volume(settings.app_volume, settings.app_muted);
                }
                UserEvent::BlockedIncremented => {
                    let count = blocked_count.get();
                    item_shield.set_text(format_shield_menu_label(shield_enabled.get(), count));
                    sync_all_views(
                        &webview,
                        titlebar_opt,
                        shield_enabled.get(),
                        count,
                        &settings,
                        window.is_maximized(),
                        staged_update.as_ref().map(|u| u.version.as_str()),
                        spotdl_available,
                        &account_tier,
                    );
                }
                UserEvent::UpdateStaged(update) => {
                    item_update.set_text(format!("Restart & Update to v{}", update.version));
                    let ver = update.version.clone();
                    staged_update = Some(update);
                    sync_all_views(
                        &webview,
                        titlebar_opt,
                        shield_enabled.get(),
                        blocked_count.get(),
                        &settings,
                        window.is_maximized(),
                        Some(&ver),
                        spotdl_available,
                        &account_tier,
                    );
                    send_toast(&webview, titlebar_opt, &format!("Update v{ver} ready"));
                }
                UserEvent::UpdateCheckedNone => {
                    send_toast(
                        &webview,
                        titlebar_opt,
                        &format!("Up to date (v{})", updater::CURRENT_VERSION),
                    );
                }
                UserEvent::IpcMessage(msg) => {
                    if msg == "retry" {
                        let _ = webview.load_url(scripts::SPOTIFY_URL);
                    } else if msg == "bar:ready" {
                        #[cfg(not(target_os = "macos"))]
                        {
                            sync_webview_state(
                                &titlebar_webview,
                                shield_enabled.get(),
                                blocked_count.get(),
                                &settings,
                                window.is_maximized(),
                                staged_update.as_ref().map(|u| u.version.as_str()),
                                spotdl_available,
                                &account_tier,
                            );
                            let _ = titlebar_webview.evaluate_script(&format!(
                                "window.__rmsSync?.({{canDownload:{last_dl_ready}}});window.__rmsBarTitle?.({});",
                                js_quote(&current_title)
                            ));
                        }
                    } else if msg == "bar:toggle_vol" {
                        let _ = webview.focus();
                        let _ = webview.evaluate_script("window.__rmsToggleBarPopover?.();");
                    } else if msg == "bar:dl_click" {
                        let _ = webview.evaluate_script("window.__rmsTriggerBarDownload?.();");
                    } else if msg == "nav:focus_spotify" {
                        let _ = webview.focus();
                    } else if msg == "nav:focus_bar" {
                        #[cfg(not(target_os = "macos"))]
                        {
                            let _ = titlebar_webview.focus();
                            let _ = titlebar_webview.evaluate_script("window.__rmsFocusBar?.();");
                        }
                    } else if msg == "kbd:play_pause" {
                        let _ = webview.evaluate_script("window.__rmsPlayPause?.();");
                    } else if msg == "kbd:next" {
                        let _ = webview.evaluate_script("window.__rmsNextTrack?.();");
                    } else if msg == "kbd:prev" {
                        let _ = webview.evaluate_script("window.__rmsPrevTrack?.();");
                    } else if msg == "kbd:seek_back" {
                        let _ = webview.evaluate_script("window.__rmsSeekDelta?.(-10);");
                    } else if msg == "kbd:seek_fwd" {
                        let _ = webview.evaluate_script("window.__rmsSeekDelta?.(10);");
                    } else if msg == "kbd:search" {
                        let _ = webview.focus();
                        let _ = webview.evaluate_script("window.__rmsOpenSearch?.();");
                    } else if msg == "kbd:help" {
                        let _ = webview.focus();
                        let _ = webview.evaluate_script("window.__rmsToggleShortcutsHelp?.();");
                    } else if msg == "nav:back" {
                        let _ = webview.evaluate_script("window.history.back();");
                    } else if msg == "nav:forward" {
                        let _ = webview.evaluate_script("window.history.forward();");
                    } else if msg == "dl:ready:1" || msg == "dl:ready:0" {
                        #[cfg(not(target_os = "macos"))]
                        {
                            last_dl_ready = msg == "dl:ready:1";
                            let _ = titlebar_webview.evaluate_script(&format!(
                                "window.__rmsSync?.({{canDownload:{last_dl_ready}}});"
                            ));
                        }
                    } else if msg == "ui:ready" {
                        spotdl_available = platform::is_spotdl_installed();
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if msg == "layout:toggle" {
                        settings.redesign_enabled = !settings.redesign_enabled;
                        settings.save(&app_cfg_path);
                        #[cfg(target_os = "macos")]
                        if let Some(ref b) = native_np_bar {
                            b.set_visible(settings.redesign_enabled);
                        }
                        item_layout.set_text(format_layout_menu_label(settings.redesign_enabled));
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                        send_toast(
                            &webview,
                            titlebar_opt,
                            if settings.redesign_enabled {
                                "Fusion UI enabled"
                            } else {
                                "Default Spotify UI restored"
                            },
                        );
                    } else if msg == "update:apply" {
                        if let Some(ref update) = staged_update
                            && updater::apply_staged_update(&update.staged_path, true)
                        {
                            staged_update = None;
                            save_state_and_exit(
                                &window,
                                &mut geometry,
                                &geom_path,
                                &settings,
                                &app_cfg_path,
                                None,
                            );
                            *control_flow = ControlFlow::Exit;
                        }
                    } else if msg == "win:drag" {
                        let _ = window.drag_window();
                    } else if msg == "win:minimize" {
                        window.set_minimized(true);
                        #[cfg(target_os = "windows")]
                        let _ = webview.set_memory_usage_level(MemoryUsageLevel::Low);
                    } else if msg == "ad:skipped" {
                        let count = blocked_count.get().saturating_add(1);
                        blocked_count.set(count);
                        item_shield.set_text(format_shield_menu_label(shield_enabled.get(), count));
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            count,
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if msg == "win:maximize" {
                        let next_max = !window.is_maximized();
                        window.set_maximized(next_max);
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            next_max,
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if msg == "win:close" {
                        save_state_and_exit(
                            &window,
                            &mut geometry,
                            &geom_path,
                            &settings,
                            &app_cfg_path,
                            staged_update.take(),
                        );
                        *control_flow = ControlFlow::Exit;
                    } else if let Some(raw_url) = msg.strip_prefix("spotdl:") {
                        if let Some(clean_url) = platform::sanitize_spotify_media_url(raw_url) {
                            if let Some(folder) =
                                platform::pick_download_folder(hwnd, settings.download_dir.as_deref())
                            {
                                settings.download_dir = Some(folder.clone());
                                settings.save(&app_cfg_path);
                                if platform::launch_spotdl_in_cmd(&clean_url, &folder) {
                                    send_toast(&webview, titlebar_opt, "Started spotdl in cmd");
                                } else {
                                    send_toast(&webview, titlebar_opt, "Failed to launch cmd");
                                }
                            }
                        } else {
                            send_toast(&webview, titlebar_opt, "Open a song, playlist, or album first");
                        }
                    } else if msg == "state:playing" {
                        is_playing = true;
                        if let Some(ref mut bar) = taskbar_bar {
                            bar.update_state(true, settings.app_volume, settings.app_muted);
                        }
                        platform::apply_app_volume(settings.app_volume, settings.app_muted);
                    } else if msg == "state:paused" {
                        is_playing = false;
                        if let Some(ref mut bar) = taskbar_bar {
                            bar.update_state(false, settings.app_volume, settings.app_muted);
                        }
                    } else if msg == "open:feedback" {
                        platform::open_external_url(FEEDBACK_ISSUE_URL);
                    } else if let Some(issue_url) = msg.strip_prefix("feedback_capture:") {
                        if issue_url.starts_with("https://github.com/yvs1n/rustmyspotify/issues/new") {
                            let snap_path = data_dir.join("bug-report-screenshot.png");
                            let captured = platform::capture_window_screenshot_to_clipboard(hwnd, &snap_path);
                            platform::open_external_url(issue_url);
                            let _ = webview.evaluate_script(&format!(
                                "window.__rmsAfterScreenshot?.({captured});"
                            ));
                            send_toast(
                                &webview,
                                titlebar_opt,
                                if captured {
                                    "GitHub opened • Screenshot copied (paste Ctrl+V)"
                                } else {
                                    "Opened GitHub issue template"
                                },
                            );
                        }
                    } else if let Some(issue_url) = msg.strip_prefix("feedback_open:") {
                        if issue_url.starts_with("https://github.com/yvs1n/rustmyspotify/issues/new") {
                            platform::open_external_url(issue_url);
                        }
                    } else if msg == "spotdl:disable" {
                        settings.spotdl_enabled = false;
                        settings.save(&app_cfg_path);
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                        send_toast(&webview, titlebar_opt, "Downloads disabled");
                    } else if msg == "spotdl:toggle" {
                        settings.spotdl_enabled = !settings.spotdl_enabled;
                        spotdl_available = platform::is_spotdl_installed();
                        settings.save(&app_cfg_path);
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                        send_toast(
                            &webview,
                            titlebar_opt,
                            if settings.spotdl_enabled {
                                "Downloads enabled"
                            } else {
                                "Downloads disabled"
                            },
                        );
                    } else if msg == "account:premium" || msg == "account:free" {
                        account_tier = msg.strip_prefix("account:").unwrap_or("unknown").to_string();
                        let desired_shield = account_tier == "free";
                        if !manual_shield_override && shield_enabled.get() != desired_shield {
                            set_shield_enabled(
                                &webview,
                                titlebar_opt,
                                &adblock.borrow(),
                                &shield_enabled,
                                &blocked_count,
                                &current_url.borrow(),
                                &mut settings,
                                &app_cfg_path,
                                &item_shield,
                                window.is_maximized(),
                                staged_update.as_ref().map(|u| u.version.as_str()),
                                spotdl_available,
                                &account_tier,
                                desired_shield,
                            );
                            send_toast(
                                &webview,
                                titlebar_opt,
                                if desired_shield {
                                    "Spotify Free — Ad Shield on"
                                } else {
                                    "Spotify Premium — Ad Shield off"
                                },
                            );
                        } else {
                            sync_all_views(
                                &webview,
                                titlebar_opt,
                                shield_enabled.get(),
                                blocked_count.get(),
                                &settings,
                                window.is_maximized(),
                                staged_update.as_ref().map(|u| u.version.as_str()),
                                spotdl_available,
                                &account_tier,
                            );
                        }
                    } else if msg == "shield:toggle" {
                        manual_shield_override = true;
                        let next = !shield_enabled.get();
                        set_shield_enabled(
                            &webview,
                            titlebar_opt,
                            &adblock.borrow(),
                            &shield_enabled,
                            &blocked_count,
                            &current_url.borrow(),
                            &mut settings,
                            &app_cfg_path,
                            &item_shield,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                            next,
                        );
                    } else if msg == "mute:toggle" {
                        settings.app_muted = !settings.app_muted;
                        #[cfg(target_os = "macos")]
                        if let Some(ref b) = native_np_bar {
                            b.sync_volume(settings.app_volume, settings.app_muted);
                        }
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if let Some(val_str) = msg.strip_prefix("volume:") {
                        if let Ok(v) = val_str.trim().parse::<u8>() {
                            settings.app_volume = v.min(100);
                            if settings.app_volume > 0 && settings.app_muted {
                                settings.app_muted = false;
                            }
                            #[cfg(target_os = "macos")]
                            if let Some(ref b) = native_np_bar {
                                b.sync_volume(settings.app_volume, settings.app_muted);
                            }
                            apply_and_sync_volume(
                                &webview,
                                titlebar_opt,
                                &mut settings,
                                &app_cfg_path,
                                shield_enabled.get(),
                                blocked_count.get(),
                                &vol_submenu,
                                &item_vol_mute,
                                &mut taskbar_bar,
                                is_playing,
                                window.is_maximized(),
                                staged_update.as_ref().map(|u| u.version.as_str()),
                                spotdl_available,
                                &account_tier,
                            );
                        }
                    } else if let Some(delta_str) = msg.strip_prefix("volume_delta:") {
                        if let Ok(delta) = delta_str.trim().parse::<i16>() {
                            let next = (i16::from(settings.app_volume) + delta).clamp(0, 100) as u8;
                            settings.app_volume = next;
                            if next > 0 && settings.app_muted {
                                settings.app_muted = false;
                            }
                            #[cfg(target_os = "macos")]
                            if let Some(ref b) = native_np_bar {
                                b.sync_volume(settings.app_volume, settings.app_muted);
                            }
                            apply_and_sync_volume(
                                &webview,
                                titlebar_opt,
                                &mut settings,
                                &app_cfg_path,
                                shield_enabled.get(),
                                blocked_count.get(),
                                &vol_submenu,
                                &item_vol_mute,
                                &mut taskbar_bar,
                                is_playing,
                                window.is_maximized(),
                                staged_update.as_ref().map(|u| u.version.as_str()),
                                spotdl_available,
                                &account_tier,
                            );
                        }
                    } else if msg == "ui:dismiss_popovers" {
                        #[cfg(target_os = "macos")]
                        if let Some(ref b) = native_np_bar {
                            b.dismiss_popovers();
                        }
                    } else if msg == "ui:toggle_settings" {
                        #[cfg(target_os = "macos")]
                        if let Some(ref b) = native_np_bar {
                            b.sync_settings(
                                shield_enabled.get(),
                                blocked_count.get(),
                                settings.redesign_enabled,
                                settings.spotdl_enabled,
                                &account_tier,
                                staged_update.as_ref().map(|u| u.version.as_str()),
                            );
                            b.toggle_settings_panel();
                        }
                    } else if let Some(toast_msg) = msg.strip_prefix("toast:") {
                        send_toast(&webview, titlebar_opt, toast_msg);
                    } else if let Some(np_payload) = msg.strip_prefix("np:") {
                        #[cfg(target_os = "macos")]
                        if let Some(ref b) = native_np_bar {
                            let mut parsed = macos_glass::parse_now_playing_ipc(np_payload);
                            parsed.visible = parsed.visible && settings.redesign_enabled;
                            if let Some(art_url) = b.sync_playback(&parsed) {
                                let art_proxy = update_proxy.clone();
                                std::thread::spawn(move || {
                                    if let Some(bytes) = macos_glass::fetch_https_bytes(&art_url) {
                                        let _ = art_proxy.send_event(UserEvent::ArtworkLoaded(art_url, bytes));
                                    }
                                });
                            }
                        }
                        #[cfg(not(target_os = "macos"))]
                        let _ = np_payload;
                    }
                }
                #[cfg(target_os = "macos")]
                UserEvent::ArtworkLoaded(url, bytes) => {
                    if let Some(ref b) = native_np_bar {
                        b.set_artwork_bytes(&url, &bytes);
                    }
                }
                #[cfg(target_os = "macos")]
                UserEvent::NativeBar(action) => match action {
                    macos_glass::NativeBarAction::PlayPause => {
                        let _ = webview.evaluate_script(scripts::JS_PLAY_PAUSE);
                    }
                    macos_glass::NativeBarAction::Prev => {
                        let _ = webview.evaluate_script(scripts::JS_PREV_TRACK);
                    }
                    macos_glass::NativeBarAction::Next => {
                        let _ = webview.evaluate_script(scripts::JS_NEXT_TRACK);
                    }
                    macos_glass::NativeBarAction::Shuffle => {
                        let _ = webview.evaluate_script("window.__rmsToggleShuffle?.();");
                    }
                    macos_glass::NativeBarAction::Repeat => {
                        let _ = webview.evaluate_script("window.__rmsToggleRepeat?.();");
                    }
                    macos_glass::NativeBarAction::ToggleQueue => {
                        let _ = webview.evaluate_script("window.__rmsToggleQueue?.();");
                    }
                    macos_glass::NativeBarAction::NavBack => {
                        let _ = webview.evaluate_script("window.history.back();");
                    }
                    macos_glass::NativeBarAction::NavForward => {
                        let _ = webview.evaluate_script("window.history.forward();");
                    }
                    macos_glass::NativeBarAction::ToggleShield => {
                        manual_shield_override = true;
                        let next = !shield_enabled.get();
                        set_shield_enabled(
                            &webview,
                            titlebar_opt,
                            &adblock.borrow(),
                            &shield_enabled,
                            &blocked_count,
                            &current_url.borrow(),
                            &mut settings,
                            &app_cfg_path,
                            &item_shield,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                            next,
                        );
                        if let Some(ref b) = native_np_bar {
                            b.sync_settings(
                                shield_enabled.get(),
                                blocked_count.get(),
                                settings.redesign_enabled,
                                settings.spotdl_enabled,
                                &account_tier,
                                staged_update.as_ref().map(|u| u.version.as_str()),
                            );
                        }
                    }
                    macos_glass::NativeBarAction::ToggleLayout => {
                        settings.redesign_enabled = !settings.redesign_enabled;
                        settings.save(&app_cfg_path);
                        if let Some(ref b) = native_np_bar {
                            b.set_visible(settings.redesign_enabled);
                            b.sync_settings(
                                shield_enabled.get(),
                                blocked_count.get(),
                                settings.redesign_enabled,
                                settings.spotdl_enabled,
                                &account_tier,
                                staged_update.as_ref().map(|u| u.version.as_str()),
                            );
                        }
                        item_layout.set_text(format_layout_menu_label(settings.redesign_enabled));
                        sync_webview_state(
                            &webview,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    macos_glass::NativeBarAction::ToggleSpotdl => {
                        settings.spotdl_enabled = !settings.spotdl_enabled;
                        spotdl_available = platform::is_spotdl_installed();
                        settings.save(&app_cfg_path);
                        if let Some(ref b) = native_np_bar {
                            b.sync_settings(
                                shield_enabled.get(),
                                blocked_count.get(),
                                settings.redesign_enabled,
                                settings.spotdl_enabled,
                                &account_tier,
                                staged_update.as_ref().map(|u| u.version.as_str()),
                            );
                        }
                        sync_webview_state(
                            &webview,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    macos_glass::NativeBarAction::DownloadCurrent => {
                        let _ = webview.evaluate_script("window.__rmsTriggerDownload?.();");
                    }
                    macos_glass::NativeBarAction::CheckOrApplyUpdate => {
                        if let Some(ref update) = staged_update {
                            if updater::apply_staged_update(&update.staged_path, true) {
                                staged_update = None;
                                save_state_and_exit(
                                    &window,
                                    &mut geometry,
                                    &geom_path,
                                    &settings,
                                    &app_cfg_path,
                                    None,
                                );
                                *control_flow = ControlFlow::Exit;
                            }
                        } else {
                            spawn_update_check(update_proxy.clone(), false);
                        }
                    }
                    macos_glass::NativeBarAction::OpenReportBug => {
                        let _ = webview.evaluate_script("window.__rmsOpenReportModal?.('bug');");
                    }
                    macos_glass::NativeBarAction::OpenFeedback => {
                        let _ = webview.evaluate_script("window.__rmsOpenReportModal?.('feature');");
                    }
                    macos_glass::NativeBarAction::Seek(ratio) => {
                        let _ = webview.evaluate_script(&format!("window.__rmsSeekRatio?.({ratio:.5});"));
                    }
                    macos_glass::NativeBarAction::ToggleMute => {
                        settings.app_muted = !settings.app_muted;
                        if let Some(ref b) = native_np_bar {
                            b.sync_volume(settings.app_volume, settings.app_muted);
                        }
                        let _ = webview.evaluate_script(&format!(
                            "window.__rmsSetDomVolume?.({}, {});",
                            settings.app_volume, settings.app_muted
                        ));
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    macos_glass::NativeBarAction::Volume(v) => {
                        settings.app_volume = v.min(100);
                        if settings.app_volume > 0 && settings.app_muted {
                            settings.app_muted = false;
                        }
                        if let Some(ref b) = native_np_bar {
                            b.sync_volume(settings.app_volume, settings.app_muted);
                        }
                        let _ = webview.evaluate_script(&format!(
                            "window.__rmsSetDomVolume?.({}, {});",
                            settings.app_volume, settings.app_muted
                        ));
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                },
                UserEvent::Taskbar(cmd) => match cmd {
                    TaskbarCommand::Prev => {
                        let _ = webview.evaluate_script(scripts::JS_PREV_TRACK);
                    }
                    TaskbarCommand::PlayPause => {
                        let _ = webview.evaluate_script(scripts::JS_PLAY_PAUSE);
                    }
                    TaskbarCommand::Next => {
                        let _ = webview.evaluate_script(scripts::JS_NEXT_TRACK);
                    }
                    TaskbarCommand::VolDown => {
                        settings.app_volume = settings.app_volume.saturating_sub(10);
                        if settings.app_volume == 0 {
                            settings.app_muted = true;
                        }
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    TaskbarCommand::VolMute => {
                        settings.app_muted = !settings.app_muted;
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    TaskbarCommand::VolUp => {
                        settings.app_volume = (settings.app_volume + 10).min(100);
                        settings.app_muted = false;
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    }
                    TaskbarCommand::Reinit => {
                        if let Some(ref mut bar) = taskbar_bar {
                            bar.readd_buttons(is_playing, settings.app_volume, settings.app_muted);
                        }
                    }
                },
                UserEvent::TrayClick(TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }) => {
                    toggle_window_visibility(&window, &webview, &mut is_hidden);
                }
                UserEvent::TrayMenu(menu_event) => {
                    let id = menu_event.id();
                    if *id == toggle_id {
                        toggle_window_visibility(&window, &webview, &mut is_hidden);
                    } else if *id == play_pause_id {
                        let _ = webview.evaluate_script(scripts::JS_PLAY_PAUSE);
                    } else if *id == next_id {
                        let _ = webview.evaluate_script(scripts::JS_NEXT_TRACK);
                    } else if *id == prev_id {
                        let _ = webview.evaluate_script(scripts::JS_PREV_TRACK);
                    } else if *id == vol_mute_id {
                        settings.app_muted = !settings.app_muted;
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if *id == vol_100_id
                        || *id == vol_75_id
                        || *id == vol_50_id
                        || *id == vol_25_id
                        || *id == vol_10_id
                    {
                        settings.app_volume = if *id == vol_100_id {
                            100
                        } else if *id == vol_75_id {
                            75
                        } else if *id == vol_50_id {
                            50
                        } else if *id == vol_25_id {
                            25
                        } else {
                            10
                        };
                        settings.app_muted = false;
                        apply_and_sync_volume(
                            &webview,
                            titlebar_opt,
                            &mut settings,
                            &app_cfg_path,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &vol_submenu,
                            &item_vol_mute,
                            &mut taskbar_bar,
                            is_playing,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if *id == shield_id {
                        manual_shield_override = true;
                        let next = !shield_enabled.get();
                        set_shield_enabled(
                            &webview,
                            titlebar_opt,
                            &adblock.borrow(),
                            &shield_enabled,
                            &blocked_count,
                            &current_url.borrow(),
                            &mut settings,
                            &app_cfg_path,
                            &item_shield,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                            next,
                        );
                    } else if *id == layout_id {
                        settings.redesign_enabled = !settings.redesign_enabled;
                        settings.save(&app_cfg_path);
                        item_layout.set_text(format_layout_menu_label(settings.redesign_enabled));
                        sync_all_views(
                            &webview,
                            titlebar_opt,
                            shield_enabled.get(),
                            blocked_count.get(),
                            &settings,
                            window.is_maximized(),
                            staged_update.as_ref().map(|u| u.version.as_str()),
                            spotdl_available,
                            &account_tier,
                        );
                    } else if *id == feedback_id {
                        platform::open_external_url(FEEDBACK_ISSUE_URL);
                    } else if *id == edit_filters_id {
                        platform::open_path_in_default_app(&filters_file);
                    } else if *id == reload_filters_id {
                        *adblock.borrow_mut() = AdblockEngine::load_or_build(&data_dir);
                        let css = if shield_enabled.get() {
                            adblock.borrow().cosmetic_css(&current_url.borrow())
                        } else {
                            String::new()
                        };
                        let _ = webview.evaluate_script(&scripts::build_cosmetic_css_script(&css));
                    } else if *id == update_id {
                        if let Some(ref update) = staged_update {
                            if updater::apply_staged_update(&update.staged_path, true) {
                                staged_update = None;
                                save_state_and_exit(
                                    &window,
                                    &mut geometry,
                                    &geom_path,
                                    &settings,
                                    &app_cfg_path,
                                    None,
                                );
                                *control_flow = ControlFlow::Exit;
                            }
                        } else {
                            spawn_update_check(update_proxy.clone(), false);
                        }
                    } else if *id == reload_id {
                        let _ = webview.load_url(scripts::SPOTIFY_URL);
                    } else if *id == quit_id {
                        save_state_and_exit(
                            &window,
                            &mut geometry,
                            &geom_path,
                            &settings,
                            &app_cfg_path,
                            staged_update.take(),
                        );
                        *control_flow = ControlFlow::Exit;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });
}

fn spawn_update_check(proxy: tao::event_loop::EventLoopProxy<UserEvent>, silent: bool) {
    std::thread::spawn(move || {
        if silent {
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
        if let Some(staged) = updater::check_and_stage_update() {
            let _ = proxy.send_event(UserEvent::UpdateStaged(staged));
        } else if !silent {
            let _ = proxy.send_event(UserEvent::UpdateCheckedNone);
        }
    });
}

fn save_state_and_exit(
    window: &tao::window::Window,
    geometry: &mut WindowGeometry,
    geom_path: &std::path::Path,
    settings: &AppSettings,
    app_cfg_path: &std::path::Path,
    staged_update: Option<StagedUpdate>,
) {
    geometry.maximized = window.is_maximized();
    if !geometry.maximized && !window.is_minimized() {
        #[cfg(target_os = "macos")]
        let (w, h) = {
            let logical = window.inner_size().to_logical::<u32>(window.scale_factor());
            (logical.width, logical.height)
        };
        #[cfg(not(target_os = "macos"))]
        let (w, h) = {
            let size = window.inner_size();
            (size.width, size.height)
        };
        if w >= 480 && h >= 360 {
            geometry.width = w;
            geometry.height = h;
        }
        if let Ok(pos) = window.outer_position() {
            geometry.x = Some(pos.x);
            geometry.y = Some(pos.y);
        }
    }
    geometry.save(geom_path);
    settings.save(app_cfg_path);

    if let Some(update) = staged_update {
        let _ = updater::apply_staged_update(&update.staged_path, false);
    }

    #[cfg(target_os = "macos")]
    std::process::exit(0);
}

#[cfg(target_os = "macos")]
fn init_macos_menu_bar() -> Menu {
    let menu_bar = Menu::new();

    let app_menu = Submenu::new("RustMySpotify", true);
    let _ = app_menu.append_items(&[
        &PredefinedMenuItem::about(
            Some("About RustMySpotify"),
            Some(AboutMetadata {
                name: Some("RustMySpotify".to_string()),
                version: Some(updater::CURRENT_VERSION.to_string()),
                ..Default::default()
            }),
        ),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::services(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(None),
    ]);

    let edit_menu = Submenu::new("Edit", true);
    let _ = edit_menu.append_items(&[
        &PredefinedMenuItem::undo(None),
        &PredefinedMenuItem::redo(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::select_all(None),
    ]);

    let view_menu = Submenu::new("View", true);
    let _ = view_menu.append_items(&[&PredefinedMenuItem::fullscreen(None)]);

    let window_menu = Submenu::new("Window", true);
    let _ = window_menu.append_items(&[
        &PredefinedMenuItem::minimize(None),
        &PredefinedMenuItem::maximize(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::close_window(None),
    ]);

    let _ = menu_bar.append_items(&[&app_menu, &edit_menu, &view_menu, &window_menu]);
    menu_bar.init_for_nsapp();
    menu_bar
}

#[cfg(target_os = "windows")]
fn install_webview2_adblocker(
    webview: &wry::WebView,
    adblock: Rc<RefCell<AdblockEngine>>,
    shield_enabled: Rc<Cell<bool>>,
    blocked_count: Rc<Cell<u64>>,
    current_url: Rc<RefCell<String>>,
    proxy: tao::event_loop::EventLoopProxy<UserEvent>,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL, ICoreWebView2_22,
    };
    use webview2_com::{WebResourceRequestedEventHandler, take_pwstr};
    use windows::core::{HSTRING, Interface, PWSTR};

    let icore = webview.webview();
    let env = webview.environment();

    unsafe {
        for pattern in ["https://*", "http://*"] {
            let filter = HSTRING::from(pattern);
            match icore.cast::<ICoreWebView2_22>() {
                Ok(icore22) => {
                    let _ = icore22.AddWebResourceRequestedFilterWithRequestSourceKinds(
                        &filter,
                        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
                    );
                }
                Err(_) => {
                    let _ = icore.AddWebResourceRequestedFilter(
                        &filter,
                        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                    );
                }
            }
        }

        let blocked_status = HSTRING::from("Blocked");
        let blocked_headers = HSTRING::from("Access-Control-Allow-Origin: *\r\n");
        let ok_status = HSTRING::from("OK");
        let json_headers = HSTRING::from(
            "Content-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\n",
        );
        let mut token = 0i64;

        let _ = icore.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                if !shield_enabled.get() {
                    return Ok(());
                }
                let Some(args) = args else {
                    return Ok(());
                };
                let request = args.Request()?;
                let uri = {
                    let mut raw = PWSTR::null();
                    request.Uri(&mut raw)?;
                    take_pwstr(raw)
                };
                let method = {
                    let mut raw = PWSTR::null();
                    if request.Method(&mut raw).is_ok() {
                        take_pwstr(raw)
                    } else {
                        "GET".to_string()
                    }
                };
                if method.eq_ignore_ascii_case("OPTIONS") {
                    return Ok(());
                }

                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                let _ = args.ResourceContext(&mut ctx);
                let req_type = map_resource_context(ctx);
                let source = current_url.borrow();

                let action = adblock
                    .borrow()
                    .evaluate_request(&uri, &source, req_type, &method);

                match action {
                    BlockAction::Allow => {}
                    BlockAction::EmptyJson => {
                        let stream = windows::Win32::UI::Shell::SHCreateMemStream(Some(b"{}"));
                        if let Ok(resp) =
                            env.CreateWebResourceResponse(stream.as_ref(), 200, &ok_status, &json_headers)
                        {
                            let _ = args.SetResponse(&resp);
                        }
                        blocked_count.set(blocked_count.get().saturating_add(1));
                        let _ = proxy.send_event(UserEvent::BlockedIncremented);
                    }
                    BlockAction::Deny => {
                        if let Ok(resp) =
                            env.CreateWebResourceResponse(None, 403, &blocked_status, &blocked_headers)
                        {
                            let _ = args.SetResponse(&resp);
                        }
                        blocked_count.set(blocked_count.get().saturating_add(1));
                        let _ = proxy.send_event(UserEvent::BlockedIncremented);
                    }
                }

                Ok(())
            })),
            &mut token,
        );
    }
}

#[cfg(target_os = "windows")]
fn map_resource_context(
    ctx: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
) -> &'static str {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xhr",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "fetch",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
        _ => "other",
    }
}

#[allow(clippy::too_many_arguments)]
fn set_shield_enabled(
    webview: &wry::WebView,
    bar: Option<&wry::WebView>,
    adblock: &AdblockEngine,
    shield_enabled: &Cell<bool>,
    blocked_count: &Cell<u64>,
    current_url: &str,
    settings: &mut AppSettings,
    cfg_path: &std::path::Path,
    menu_item: &MenuItem,
    maximized: bool,
    update_ver: Option<&str>,
    spotdl_available: bool,
    account_tier: &str,
    next: bool,
) {
    shield_enabled.set(next);
    settings.shield_enabled = next;
    settings.save(cfg_path);

    menu_item.set_text(format_shield_menu_label(next, blocked_count.get()));

    let css = if next {
        adblock.cosmetic_css(current_url)
    } else {
        String::new()
    };
    let _ = webview.evaluate_script(&scripts::build_cosmetic_css_script(&css));
    sync_all_views(
        webview,
        bar,
        next,
        blocked_count.get(),
        settings,
        maximized,
        update_ver,
        spotdl_available,
        account_tier,
    );
}

#[allow(clippy::too_many_arguments)]
fn sync_all_views(
    webview: &wry::WebView,
    bar: Option<&wry::WebView>,
    shield: bool,
    blocked: u64,
    settings: &AppSettings,
    maximized: bool,
    update_ver: Option<&str>,
    spotdl_available: bool,
    account_tier: &str,
) {
    sync_webview_state(
        webview,
        shield,
        blocked,
        settings,
        maximized,
        update_ver,
        spotdl_available,
        account_tier,
    );
    if let Some(b) = bar {
        sync_webview_state(
            b,
            shield,
            blocked,
            settings,
            maximized,
            update_ver,
            spotdl_available,
            account_tier,
        );
    }
}

fn send_toast(webview: &wry::WebView, bar: Option<&wry::WebView>, msg: &str) {
    let target = bar.unwrap_or(webview);
    let _ = target.evaluate_script(&scripts::build_toast_script(msg));
}

#[allow(clippy::too_many_arguments)]
fn sync_webview_state(
    webview: &wry::WebView,
    shield: bool,
    blocked: u64,
    settings: &AppSettings,
    maximized: bool,
    update_ver: Option<&str>,
    spotdl_available: bool,
    account_tier: &str,
) {
    let _ = webview.evaluate_script(&scripts::build_sync_state_script(
        shield,
        blocked,
        settings.app_volume,
        settings.app_muted,
        maximized,
        update_ver,
        settings.spotdl_enabled,
        spotdl_available,
        account_tier,
        settings.redesign_enabled,
    ));
}

#[allow(clippy::too_many_arguments)]
fn apply_and_sync_volume(
    webview: &wry::WebView,
    bar: Option<&wry::WebView>,
    settings: &mut AppSettings,
    cfg_path: &std::path::Path,
    shield: bool,
    blocked: u64,
    vol_submenu: &Submenu,
    mute_item: &MenuItem,
    taskbar_bar: &mut Option<TaskbarMediaBar>,
    is_playing: bool,
    maximized: bool,
    update_ver: Option<&str>,
    spotdl_available: bool,
    account_tier: &str,
) {
    platform::apply_app_volume(settings.app_volume, settings.app_muted);
    settings.save(cfg_path);

    if let Some(tbar) = taskbar_bar.as_mut() {
        tbar.update_state(is_playing, settings.app_volume, settings.app_muted);
    }

    vol_submenu.set_text(format_volume_menu_label(
        settings.app_volume,
        settings.app_muted,
    ));
    mute_item.set_text(if settings.app_muted {
        "Unmute App"
    } else {
        "Mute App"
    });
    sync_all_views(
        webview,
        bar,
        shield,
        blocked,
        settings,
        maximized,
        update_ver,
        spotdl_available,
        account_tier,
    );
}

fn format_layout_menu_label(enabled: bool) -> String {
    if enabled {
        "UI Layout: Fusion (Redesigned)".to_string()
    } else {
        "UI Layout: Default Spotify".to_string()
    }
}

fn format_shield_menu_label(enabled: bool, blocked: u64) -> String {
    if enabled {
        format!("Ad Shield: On ({blocked} blocked)")
    } else {
        "Ad Shield: Off".to_string()
    }
}

fn format_volume_menu_label(volume: u8, muted: bool) -> String {
    if muted {
        "App Volume (Muted)".to_string()
    } else {
        format!("App Volume ({volume}%)")
    }
}

fn toggle_window_visibility(
    window: &tao::window::Window,
    webview: &wry::WebView,
    is_hidden: &mut bool,
) {
    if *is_hidden || !window.is_visible() {
        window.set_visible(true);
        window.set_minimized(false);
        window.set_focus();
        *is_hidden = false;
        #[cfg(target_os = "windows")]
        let _ = webview.set_memory_usage_level(MemoryUsageLevel::Normal);
    } else {
        window.set_visible(false);
        *is_hidden = true;
        #[cfg(target_os = "windows")]
        let _ = webview.set_memory_usage_level(MemoryUsageLevel::Low);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = webview;
}
