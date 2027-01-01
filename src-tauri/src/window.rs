use crate::{Core, changed, model::*, settings};
use std::sync::atomic::Ordering;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use winreg::{RegKey, enums::*};
pub const SHORT: &str = "Ctrl+Alt+D";
const WIN: &str = "Window setting unavailable.";
pub fn main_window(app: &AppHandle) -> WebviewWindow {
    app.get_webview_window("main").expect("main window")
}
pub fn monitors(w: &WebviewWindow) -> Vec<String> {
    w.available_monitors()
        .unwrap_or_default()
        .iter()
        .filter_map(|m| m.name().cloned())
        .collect()
}
pub fn startup_enabled() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_QUERY_VALUE,
        )
        .and_then(|k| k.get_value::<String, _>("DevMonitor"))
        .is_ok_and(|s| {
            s.trim_matches('"')
                .eq_ignore_ascii_case(&exe.to_string_lossy())
        })
}
fn startup(on: bool) -> Result<()> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_SET_VALUE,
        )
        .map_err(|_| WIN)?;
    if on {
        let exe = std::env::current_exe().map_err(|_| WIN)?;
        key.set_value("DevMonitor", &format!("\"{}\"", exe.display()))
            .map_err(|_| WIN)
    } else {
        match key.delete_value("DevMonitor") {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(WIN),
            _ => Ok(()),
        }
    }
}
fn opacity(w: &WebviewWindow, percent: u8) -> Result<()> {
    let hwnd = w.hwnd().map_err(|_| WIN)?.0 as _;
    // The handle belongs to the live main window. Keep all unrelated extended style flags.
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        if percent == 100 && style & WS_EX_LAYERED as i32 == 0 {
            return Ok(());
        }
        SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
        if SetLayeredWindowAttributes(hwnd, 0, (percent as u32 * 255 / 100) as u8, LWA_ALPHA) == 0 {
            return Err(WIN);
        }
    }
    Ok(())
}
#[tauri::command]
pub fn webview_idle(window: WebviewWindow, idle: bool) {
    memory_target(&window, idle);
}
fn memory_target(w: &WebviewWindow, idle: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW as LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL as NORMAL, ICoreWebView2_19,
    };
    use windows_core::Interface;
    // Run on WebView2's UI thread. Older runtimes may lack this interface.
    let _ = w.with_webview(move |platform| unsafe {
        if let Ok(web) = platform
            .controller()
            .CoreWebView2()
            .and_then(|core| core.cast::<ICoreWebView2_19>())
        {
            let _ = web.SetMemoryUsageTargetLevel(if idle { LOW } else { NORMAL });
        }
    });
}
pub fn hide(app: &AppHandle) -> Result<()> {
    let w = main_window(app);
    w.hide().map_err(|_| WIN)?;
    app.state::<Core>().hidden.store(true, Ordering::Relaxed);
    memory_target(&w, true);
    Ok(())
}
pub fn recover(app: &AppHandle) {
    let w = main_window(app);
    let _ = w.set_ignore_cursor_events(false);
    let c = app.state::<Core>();
    c.hidden.store(false, Ordering::Relaxed);
    c.through.store(false, Ordering::Relaxed);
    memory_target(&w, false);
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
    changed(app);
}
pub fn through(app: &AppHandle) -> Result<()> {
    let c = app.state::<Core>();
    if !c.shortcut.load(Ordering::Relaxed) {
        return Err("Enable the recovery shortcut first.");
    }
    let enabled = !c.through.load(Ordering::Relaxed);
    main_window(app)
        .set_ignore_cursor_events(enabled)
        .map_err(|_| WIN)?;
    c.through.store(enabled, Ordering::Relaxed);
    Ok(())
}
pub fn apply(app: &AppHandle, s: &Settings, old: Option<&Settings>) -> Result<()> {
    let c = app.state::<Core>();
    let w = main_window(app);
    if old.is_none_or(|o| o.shadow != s.shadow) && (s.shadow || old.is_some()) {
        let _ = w.set_shadow(s.shadow);
    }
    if old.is_none_or(|o| o.backdrop != s.backdrop) {
        use tauri::window::{Effect, EffectsBuilder};
        if s.backdrop == "Mica" {
            let _ = w.set_effects(EffectsBuilder::new().effect(Effect::Mica).build());
        } else if old.is_some_and(|o| o.backdrop == "Mica") {
            let _ = w.set_effects(None);
        }
    }
    if old.is_none_or(|o| o.top != s.top) {
        w.set_always_on_top(s.top).map_err(|_| WIN)?
    }
    if old.is_none_or(|o| o.opacity != s.opacity) {
        opacity(&w, s.opacity)?
    }
    if old.is_some_and(|o| o.startup != s.startup) {
        startup(s.startup)?
    }
    if old.is_none_or(|o| o.shortcut != s.shortcut) {
        if s.shortcut {
            let ok = app
                .global_shortcut()
                .on_shortcut(SHORT, |a, _, ev| {
                    if ev.state == ShortcutState::Pressed {
                        recover(a)
                    }
                })
                .is_ok();
            c.shortcut.store(ok, Ordering::Relaxed);
        } else {
            if c.through.load(Ordering::Relaxed) {
                recover(app)
            }
            let _ = app.global_shortcut().unregister(SHORT);
            c.shortcut.store(false, Ordering::Relaxed)
        }
    }
    if old.is_some_and(|o| o.layout != s.layout) {
        let scale = w.scale_factor().map_err(|_| WIN)?;
        let z = w.inner_size().map_err(|_| WIN)?;
        let width = match s.layout.as_str() {
            "Narrow" => 280.,
            "Wide" => 540.,
            _ => 340.,
        };
        w.set_size(PhysicalSize::new((width * scale).round() as u32, z.height))
            .map_err(|_| WIN)?;
    }
    if old.is_some_and(|o| o.monitor != s.monitor || o.placement != s.placement) {
        place(&w, s, None, true)
    }
    Ok(())
}
#[cfg(test)]
pub fn clamp(pos: i32, start: i32, size: u32, available: u32, snap: bool) -> i32 {
    edge(pos, start, size, available, if snap { 12 } else { 0 })
}
fn edge(pos: i32, start: i32, size: u32, available: u32, distance: i32) -> i32 {
    let end = start + available.saturating_sub(size) as i32;
    if (pos - start).abs() <= distance {
        start
    } else if (pos - end).abs() <= distance {
        end
    } else {
        pos.clamp(start, end)
    }
}
fn anchor(label: &str, span: u32) -> i32 {
    match label {
        "left" | "Top" => 0,
        "center" | "Middle" => span as i32 / 2,
        _ => span as i32,
    }
}
pub fn reset(w: &WebviewWindow, s: &Settings) {
    let mut default = s.clone();
    default.layout = "Widget".into();
    default.placement = "Custom".into();
    place(w, &default, None, false)
}
fn place(w: &WebviewWindow, s: &Settings, saved: Option<[i32; 4]>, restore: bool) {
    let name = &s.monitor;
    let screens = w.available_monitors().unwrap_or_default();
    // set_size accepts client dimensions. Never feed the invisible Windows
    // resize frame back into the client width on the next content update.
    let saved = saved.filter(|[_, _, width, height]| {
        screens.iter().any(|m| {
            *width > 0
                && *height > 0
                && *width <= (720. * m.scale_factor()).ceil() as i32
                && *height <= (760. * m.scale_factor()).ceil() as i32
        })
    });
    let preferred = if let Some([x, y, width, height]) =
        saved.filter(|_| s.placement == "Custom" && (!restore || s.monitor == "Primary"))
    {
        screens.iter().find(|m| {
            let r = m.work_area();
            let cx = x + width / 2;
            let cy = y + height / 2;
            cx >= r.position.x
                && cy >= r.position.y
                && cx < r.position.x + r.size.width as i32
                && cy < r.position.y + r.size.height as i32
        })
    } else {
        None
    };
    let Some(m) = preferred
        .or_else(|| screens.iter().find(|m| m.name().is_some_and(|n| n == name)))
        .cloned()
        .or_else(|| w.primary_monitor().ok().flatten())
    else {
        return;
    };
    let r = m.work_area();
    let Ok(current) = w.inner_size() else { return };
    let scale = m.scale_factor();
    let preset_width = match s.layout.as_str() {
        "Narrow" => 280.,
        "Wide" => 540.,
        _ => 340.,
    };
    let (width, height) = saved
        .map(|b| (b[2] as u32, b[3] as u32))
        .unwrap_or(((preset_width * scale).round() as u32, current.height));
    let width = width
        .clamp((280. * scale) as u32, (720. * scale) as u32)
        .min(r.size.width);
    let height = height
        .clamp((138. * scale) as u32, (760. * scale) as u32)
        .min(r.size.height);
    let target = PhysicalSize::new(width, height);
    if current != target {
        let _ = w.set_size(target);
    }
    let [mut x, mut y, ..] = saved.filter(|_| preferred.is_some()).unwrap_or([
        r.position.x + (r.size.width - width) as i32 - 14,
        r.position.y + 14,
        0,
        0,
    ]);
    if let Some((vert, horiz)) = s.placement.split_once(' ') {
        x = r.position.x + anchor(horiz, r.size.width - width);
        y = r.position.y + anchor(vert, r.size.height - height);
    } else if restore
        && let Some((dx, dy)) = m
            .name()
            .and_then(|key| w.state::<Core>().db.lock().unwrap().location(key))
    {
        x = r.position.x + (dx * scale).round() as i32;
        y = r.position.y + (dy * scale).round() as i32;
    }
    let distance = if s.snap {
        (f64::from(s.magnet) * scale).round() as i32
    } else {
        0
    };
    let p = PhysicalPosition::new(
        edge(x, r.position.x, width, r.size.width, distance),
        edge(y, r.position.y, height, r.size.height, distance),
    );
    if w.outer_position().ok() != Some(p) {
        let _ = w.set_position(p);
    }
}
pub fn settle(app: &AppHandle) {
    let w = main_window(app);
    if w.is_minimized().unwrap_or(true)
        || unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(1) } < 0
    {
        return;
    }
    if let (Ok(p), Ok(z)) = (w.outer_position(), w.inner_size()) {
        let c = app.state::<Core>();
        let bounds = [p.x, p.y, z.width as i32, z.height as i32];
        let s = c.settings();
        place(&w, &s, Some(bounds), false);
        if let Ok(p) = w.outer_position() {
            let m = w.current_monitor().ok().flatten();
            let db = c.db.lock().unwrap();
            let _ = db.bounds_save([p.x, p.y, z.width as i32, z.height as i32]);
            if s.placement == "Custom"
                && let Some(m) = m
                && let Some(name) = m.name()
            {
                let origin = m.work_area().position;
                db.remember(
                    name,
                    f64::from(p.x - origin.x) / m.scale_factor(),
                    f64::from(p.y - origin.y) / m.scale_factor(),
                )
            }
        }
    }
}
#[tauri::command]
pub fn drag_widget(app: AppHandle, x: f64, y: f64) {
    // Accept only a pointer offset in the title bar. The OS supplies the
    // actual screen position, including on monitors with a negative origin.
    if !(0.0..=720.0).contains(&x) || !(0.0..=32.0).contains(&y) {
        return;
    }
    let w = main_window(&app);
    if let (Ok(cursor), Ok(scale)) = (w.cursor_position(), w.scale_factor()) {
        let pos = PhysicalPosition::new(
            (cursor.x - x * scale).round() as i32,
            (cursor.y - y * scale).round() as i32,
        );
        if w.outer_position().ok() != Some(pos) {
            let _ = w.set_position(pos);
        }
    }
}
#[tauri::command]
pub fn fit(app: AppHandle, height: u32) {
    if !app.state::<Core>().settings().fit {
        return;
    }
    let w = main_window(&app);
    if let (Ok(z), Ok(scale)) = (w.inner_size(), w.scale_factor()) {
        let h = ((height.clamp(138, 760) as f64 * scale).ceil() as u32).min(
            w.current_monitor()
                .ok()
                .flatten()
                .map(|m| m.work_area().size.height)
                .unwrap_or(u32::MAX),
        );
        let width = z.width.clamp((280. * scale) as u32, (720. * scale) as u32);
        if h != z.height || width != z.width {
            let _ = w.set_size(PhysicalSize::new(width, h));
        }
    }
}
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let w = main_window(app);
    let c = app.state::<Core>();
    let s = c.settings();
    let menu = MenuBuilder::new(app)
        .text("show", "Show DevMonitor")
        .text("hide", "Hide DevMonitor")
        .separator()
        .text("refresh", "Refresh all accounts")
        .text("top", "Always on top")
        .text("mode", "Toggle ultra-compact")
        .text("sync", "Pause / resume auto-sync")
        .text("reset", "Restore 340 px width")
        .text("through", "Click-through mode")
        .text("settings", "Settings")
        .separator()
        .text("exit", "Exit")
        .build()?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("DevMonitor")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|t, e| {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                recover(t.app_handle())
            }
        })
        .on_menu_event(|app, e| {
            let s = app.state::<Core>().settings();
            match e.id.as_ref() {
                "show" => recover(app),
                "hide" => {
                    let _ = hide(app);
                }
                "settings" => {
                    recover(app);
                    let _ = app.emit("settings", ());
                }
                "refresh" => return crate::scheduler::refresh(app),
                "sync" => {
                    let _ = settings(app, serde_json::json!({"auto":!s.auto}));
                }
                "reset" => {
                    reset(&main_window(app), &s);
                    recover(app);
                }
                "top" => {
                    let _ = settings(app, serde_json::json!({"top":!s.top}));
                }
                "mode" => {
                    let _ = settings(
                        app,
                        serde_json::json!({"mode":if s.mode=="Ultra"{"Standard"}else{"Ultra"}}),
                    );
                }
                "through" => {
                    if through(app).is_err() {
                        recover(app)
                    }
                }
                "exit" => app.exit(0),
                _ => (),
            }
            changed(app)
        })
        .build(app)?;
    let b = c.db.lock().unwrap().bounds();
    place(&w, &s, b, true);
    let _ = apply(app, &s, None);
    if !s.minimized {
        w.show()?
    } else {
        memory_target(&w, true);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpi_and_edges() {
        assert_eq!(edge(-1886, -1920, 340, 1920, 36), -1920);
        assert_eq!(anchor("center", 1580), 790);
        assert_eq!(anchor("Bottom", 822), 822);
    }
    #[test]
    fn work_areas() {
        assert_eq!(clamp(-1500, -1920, 340, 1920, true), -1500);
        assert_eq!(clamp(1573, 0, 340, 1920, true), 1580);
        assert_eq!(clamp(-2300, 0, 340, 1920, false), 0)
    }
}
