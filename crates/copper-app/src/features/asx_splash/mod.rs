//! ASX Satellite splash: undecorated GTK4 window with a local Three.js
//! animation (orbit → flyover → scorpion → text blast) in a WebKitWebView.
//!
//! Content is loaded with [`WebView::load_html`] (always `text/html`) and
//! Three.js + assets are inlined so WebKit never has to fetch sibling
//! `file://` scripts.
//!
//! Fallbacks:
//! - No WebGL / Three.js failure → HTML shows `launch-still` image.
//! - Settings `splash.animation` = false (or `ASX_SPLASH_STILL=1`) → still
//!   image only (GTK `Picture` when possible; shorter dwell ~1.5 s).
//! - `ASX_NO_SPLASH=1` → skip entirely.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gdk4;
use gio;
use glib;
use glib::object::IsA;
use gtk4::prelude::*;
use webkit6::prelude::*;

/// Animated splash dwell (orbit → scorpion → title hold).
/// Slightly over 5s so “Alison Scorpion Satellite” reads after the blast.
const SPLASH_MS: u64 = 5_600;
/// Still / skip-animation dwell (brand beat without the orbit).
const STILL_MS: u64 = 1_500;

/// Handle returned so `activate` can hide the main window until the splash ends.
#[derive(Clone)]
pub struct Splash {
    window: gtk4::Window,
    /// WebView used for progress JS (None for GTK Picture still).
    view: Option<webkit6::WebView>,
    /// How long before reveal (floor). Init can extend up to [`HARD_CAP_MS`].
    pub dwell_ms: u64,
}

impl Splash {
    pub fn window(&self) -> &gtk4::Window {
        &self.window
    }

    pub fn view(&self) -> Option<&webkit6::WebView> {
        self.view.as_ref()
    }
}

/// Hard cap: present main even if init is still running.
pub const HARD_CAP_MS: u64 = 15_000;

/// Resolve splash directory: system share → XDG data home → exe-relative →
/// cargo manifest `share/`.
pub fn splash_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    candidates.push(PathBuf::from("/usr/share/asx-satellite/splash"));
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".local/share/asx-satellite/splash"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            candidates.push(root.join("share/asx-satellite/splash"));
        }
    }
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../share/asx-satellite/splash"),
    );
    candidates.into_iter().find(|p| p.join("index.html").is_file())
}

pub fn splash_index() -> Option<PathBuf> {
    splash_dir().map(|d| d.join("index.html"))
}

fn splash_disabled() -> bool {
    matches!(
        std::env::var("ASX_NO_SPLASH").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes")
    )
}

/// True when the user wants the still (skip Three.js animation).
/// Reads env first, then `splash.animation` from the live settings file.
pub fn prefer_still() -> bool {
    if matches!(
        std::env::var("ASX_SPLASH_STILL").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes")
    ) {
        return true;
    }
    // Default ON (animate). Only skip when the setting is explicitly false.
    match peek_setting_bool(copper_core::settings::keys::SPLASH_ANIMATION) {
        Some(false) => true,
        _ => false,
    }
}

fn peek_setting_bool(key: &str) -> Option<bool> {
    for path in settings_candidates() {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if let Some(b) = v.get(key).and_then(|x| x.as_bool()) {
            return Some(b);
        }
        // Nested features-style: splash: { animation: false }
        if key == copper_core::settings::keys::SPLASH_ANIMATION
            && let Some(obj) = v.get("splash").and_then(|x| x.as_object())
            && let Some(b) = obj.get("animation").and_then(|x| x.as_bool())
        {
            return Some(b);
        }
    }
    None
}

fn settings_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let base = xdg.or_else(|| home.as_ref().map(|h| h.join(".config")));
    if let Some(base) = base {
        // ASX world uses copper-asx; also check asx-satellite + copper.
        for name in ["copper-asx", "asx-satellite", "copper"] {
            out.push(base.join(name).join("settings.json"));
        }
    }
    out
}

fn still_path(dir: &Path) -> Option<PathBuf> {
    ["assets/launch-still.png", "assets/launch-still.jpg"]
        .iter()
        .map(|rel| dir.join(rel))
        .find(|p| p.is_file())
}

/// Build a single HTML document with Three.js + images inlined.
fn build_document(dir: &Path, force_still: bool) -> Option<String> {
    let index_path = dir.join("index.html");
    let three_path = dir.join("lib/three.min.js");
    let mut html = std::fs::read_to_string(&index_path)
        .map_err(|e| tracing::warn!(error=%e, path=%index_path.display(), "splash read index"))
        .ok()?;
    let three = std::fs::read_to_string(&three_path)
        .map_err(|e| tracing::warn!(error=%e, path=%three_path.display(), "splash read three"))
        .ok()?;

    let icon_bytes = ["assets/scorpion-icon.png", "assets/scorpion.png", "assets/scorpion-brand.png"]
        .iter()
        .find_map(|rel| std::fs::read(dir.join(rel)).ok());
    let data_uri = icon_bytes
        .as_ref()
        .map(|bytes| format!("data:image/png;base64,{}", base64_encode(bytes)));

    if let Some(path) = still_path(dir)
        && let Ok(still) = std::fs::read(&path)
    {
        let mime = match path.extension().and_then(|e| e.to_str()) {
            Some("png") => "image/png",
            _ => "image/jpeg",
        };
        let still_uri = format!("data:{mime};base64,{}", base64_encode(&still));
        html = html.replacen(
            "src=\"assets/launch-still.jpg\"",
            &format!("src=\"{still_uri}\""),
            1,
        );
    }

    if html.contains("src=\"lib/three.min.js\"") {
        html = html.replacen(
            "<script src=\"lib/three.min.js\"></script>",
            &format!("<script>\n{three}\n</script>"),
            1,
        );
    } else if let Some(pos) = html.find("<script>") {
        html.insert_str(pos, &format!("<script>\n{three}\n</script>\n"));
    } else {
        html.push_str(&format!("<script>\n{three}\n</script>"));
    }

    if let Some(uri) = data_uri {
        html = html.replacen(
            "const texCandidates = [\n    \"assets/scorpion-icon.png\",\n    \"assets/scorpion-brand.png\",\n    \"assets/scorpion.png\",\n  ];",
            &format!("const texCandidates = [\n    \"{uri}\",\n  ];"),
            1,
        );
    }

    if force_still {
        // Force still before Three.js / animation scripts run.
        html = html.replacen(
            "<body>",
            "<body><script>window.ASX_SPLASH_STILL=true;</script>",
            1,
        );
    }

    Some(html)
}

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    match bytes.len() - i {
        1 => {
            let n = (bytes[i] as u32) << 16;
            out.push(T[((n >> 18) & 63) as usize] as char);
            out.push(T[((n >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        }
        2 => {
            let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
            out.push(T[((n >> 18) & 63) as usize] as char);
            out.push(T[((n >> 12) & 63) as usize] as char);
            out.push(T[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

const SPLASH_W: i32 = 800;
const SPLASH_H: i32 = 600;

fn splash_window(app: &gtk4::Application) -> gtk4::Window {
    let win = gtk4::Window::builder()
        .application(app)
        .title("ASX Satellite")
        .default_width(SPLASH_W)
        .default_height(SPLASH_H)
        .decorated(false)
        .resizable(false)
        .deletable(false)
        .modal(true)
        .build();
    win.add_css_class("asx-splash");
    install_splash_css();
    // Invisible until we have placed it at monitor center — kills the
    // off-center “white form” glimpse before the first recenter.
    win.set_opacity(0.0);
    win
}

fn install_splash_css() {
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if DONE.with(|d| d.replace(true)) {
        return;
    }
    let Some(display) = gdk4::Display::default() else {
        return;
    };
    let provider = gtk4::CssProvider::new();
    // Cosmic canvas — avoid WebKit/GTK default white flash under the view.
    provider.load_from_string(
        "window.asx-splash, window.asx-splash > * { background-color: #0A0809; }",
    );
    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 20,
    );
}

/// Present splash invisible, flush the event loop, center on the monitor,
/// then fade in. First paint must already be mid-screen.
fn present_centered(splash: &gtk4::Window) {
    splash.set_opacity(0.0);
    splash.present();
    // Drain pending map/configure so wmctrl can see the window id.
    for _ in 0..24 {
        while glib::MainContext::default().pending() {
            let _ = glib::MainContext::default().iteration(false);
        }
        center_on_screen(splash);
        // Brief yield so the WM actually applies the move before we show.
        std::thread::sleep(Duration::from_millis(4));
    }
    center_on_screen(splash);
    splash.set_opacity(1.0);
}

/// Center the splash on the **monitor**, never on the restored main window.
/// Main-window geometry is ignored — the logo always lands mid-screen.
/// GTK4 has no `set_position`; on X11 we place via `wmctrl` / `xdotool`.
fn center_on_screen(_win: &gtk4::Window) {
    use gdk4::prelude::*;

    let Some(display) = gdk4::Display::default() else {
        return;
    };
    // Prefer the monitor under the pointer; else monitor 0.
    let mon = display
        .monitors()
        .item(0)
        .and_then(|o| o.downcast::<gdk4::Monitor>().ok());
    let Some(mon) = mon else {
        return;
    };
    let geo = mon.geometry();
    let x = geo.x() + (geo.width() - SPLASH_W).max(0) / 2;
    let y = geo.y() + (geo.height() - SPLASH_H).max(0) / 2;
    tracing::debug!(x, y, mon_w = geo.width(), mon_h = geo.height(), "asx splash center");

    let id = splash_x11_id();
    let geom = format!("0,{x},{y},{SPLASH_W},{SPLASH_H}");
    if let Some(id) = id.as_deref() {
        let ok = std::process::Command::new("wmctrl")
            .args(["-i", "-r", id, "-e", &geom])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return;
        }
        let _ = std::process::Command::new("xdotool")
            .args([
                "windowmove",
                id,
                &x.to_string(),
                &y.to_string(),
                "windowsize",
                id,
                &SPLASH_W.to_string(),
                &SPLASH_H.to_string(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        return;
    }
    // Title-only fallback: exact splash title, not "… — Alison Scorpion Satellite".
    let _ = std::process::Command::new("wmctrl")
        .args(["-F", "-r", "ASX Satellite", "-e", &geom])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// Hex window id for the undecorated splash only (exact title `ASX Satellite`).
fn splash_x11_id() -> Option<String> {
    let out = std::process::Command::new("wmctrl")
        .args(["-l"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        // Exact title — reject "page — Alison Scorpion Satellite" / emdash titles.
        let title = line.split_whitespace().skip(3).collect::<Vec<_>>().join(" ");
        if title == "ASX Satellite" {
            return line.split_whitespace().next().map(str::to_string);
        }
    }
    None
}

/// Keep re-centering for the whole dwell (WM may shove us after map / focus).
fn schedule_center_loop(win: &gtk4::Window, until_ms: u64) {
    for ms in [
        0_u64, 8, 16, 33, 50, 80, 120, 200, 350, 500, 800, 1200, 1800, 2500, 3500, 4500, 5500,
    ] {
        if ms > until_ms {
            break;
        }
        let w = win.clone();
        glib::timeout_add_local(Duration::from_millis(ms), move || {
            center_on_screen(&w);
            glib::ControlFlow::Break
        });
    }
}

/// Drain the main loop so splash WebView JS/paint can land between sync init steps.
fn flush_ui() {
    let ctx = glib::MainContext::default();
    for _ in 0..12 {
        let mut spun = false;
        while ctx.pending() {
            let _ = ctx.iteration(false);
            spun = true;
        }
        if !spun {
            break;
        }
    }
}

/// Push loading progress into the splash bar (no-op for Picture still).
/// Labels are unused — the bar is the only status surface.
pub fn update_progress(splash: &Splash, pct: f64) {
    let Some(view) = splash.view.as_ref() else {
        return;
    };
    let pct = pct.clamp(0.0, 100.0);
    let script = format!("window.__asxSetProgress && window.__asxSetProgress({pct});");
    // webkit6: script, world_name, source_uri, cancellable, callback
    view.evaluate_javascript(&script, None, None, gio::Cancellable::NONE, |_| {});
    flush_ui();
}

/// GTK still: no WebKit — used when animation is skipped.
fn show_still_picture(app: &gtk4::Application, dir: &Path) -> Option<Splash> {
    let path = still_path(dir)?;
    let splash = splash_window(app);
    let picture = gtk4::Picture::for_filename(&path);
    picture.set_content_fit(gtk4::ContentFit::Cover);
    picture.set_can_shrink(true);
    splash.set_child(Some(&picture));
    present_centered(&splash);
    schedule_center_loop(&splash, STILL_MS);
    tracing::info!(path=%path.display(), "asx splash shown (still picture)");
    Some(Splash {
        window: splash,
        view: None,
        dwell_ms: STILL_MS,
    })
}

fn show_webview(app: &gtk4::Application, dir: &Path, force_still: bool) -> Option<Splash> {
    let html = build_document(dir, force_still)?;
    let splash = splash_window(app);
    let session = webkit6::NetworkSession::new_ephemeral();
    let view = webkit6::WebView::builder()
        .network_session(&session)
        .build();
    if let Some(settings) = webkit6::prelude::WebViewExt::settings(&view) {
        settings.set_enable_javascript(true);
        settings.set_enable_webgl(!force_still);
        settings.set_allow_file_access_from_file_urls(true);
        settings.set_allow_universal_access_from_file_urls(true);
        settings.set_enable_developer_extras(false);
        settings.set_enable_write_console_messages_to_stdout(false);
        settings.set_javascript_can_access_clipboard(false);
    }
    view.set_can_focus(false);
    view.load_html(&html, None);
    splash.set_child(Some(&view));
    present_centered(&splash);
    let dwell = if force_still { STILL_MS } else { SPLASH_MS };
    schedule_center_loop(&splash, dwell);
    tracing::info!(
        dir=%dir.display(),
        bytes=html.len(),
        force_still,
        dwell,
        "asx splash shown (load_html)"
    );
    Some(Splash {
        window: splash,
        view: Some(view),
        dwell_ms: dwell,
    })
}

/// Present the splash. Caller should hide the main window until [`hold_then_reveal`].
pub fn show_splash(app: &gtk4::Application) -> Option<Splash> {
    if splash_disabled() {
        return None;
    }
    let dir = splash_dir()?;
    let still = prefer_still();
    if still {
        // Prefer native GTK picture (no WebKit) when skipping animation.
        if let Some(s) = show_still_picture(app, &dir) {
            return Some(s);
        }
        // Fall through to WebView still if the PNG/JPG is missing from Picture path.
        return show_webview(app, &dir, true);
    }
    show_webview(app, &dir, false)
}

/// After the main window exists: keep it hidden, raise splash, destroy splash
/// after the dwell and present `main`.
///
/// Do **not** call `set_transient_for(main)` — that makes the WM park the
/// splash relative to the restored main-window geometry. The logo must always
/// sit at monitor center for the whole dwell.
pub fn hold_then_reveal(splash: Splash, main: &impl IsA<gtk4::Window>) {
    let dwell = splash.dwell_ms.min(HARD_CAP_MS);
    let main = main.clone().upcast::<gtk4::Window>();
    main.set_opacity(0.0);
    main.set_visible(false);

    // Init already drove the bar; creep the last slice over the brand dwell
    // (animation / active-tab first paint), never a "Ready" label.
    update_progress(&splash, 94.0);
    let splash_win = splash.window.clone();
    let view = splash.view.clone();
    splash_win.set_transient_for(Option::<&gtk4::Window>::None);
    splash_win.set_opacity(0.0);
    splash_win.present();
    for _ in 0..12 {
        while glib::MainContext::default().pending() {
            let _ = glib::MainContext::default().iteration(false);
        }
        center_on_screen(&splash_win);
        std::thread::sleep(Duration::from_millis(3));
    }
    splash_win.set_opacity(1.0);
    schedule_center_loop(&splash_win, dwell);

    // Smooth fill 94 → 99 across the dwell so the bar keeps moving while we wait.
    let creep_steps: &[(u64, f64)] = &[
        (dwell / 5, 95.5),
        (dwell * 2 / 5, 97.0),
        (dwell * 3 / 5, 98.0),
        (dwell * 4 / 5, 99.0),
    ];
    for &(at_ms, pct) in creep_steps {
        if at_ms == 0 || at_ms >= dwell {
            continue;
        }
        let view_h = view.clone();
        glib::timeout_add_local(Duration::from_millis(at_ms), move || {
            if let Some(v) = view_h.as_ref() {
                let script = format!(
                    "window.__asxSetProgress && window.__asxSetProgress({pct});"
                );
                v.evaluate_javascript(&script, None, None, gio::Cancellable::NONE, |_| {});
            }
            glib::ControlFlow::Break
        });
    }

    for ms in [0_u64, 16, 50, 100, 250] {
        let main_h = main.clone();
        let splash_h = splash_win.clone();
        glib::timeout_add_local(Duration::from_millis(ms), move || {
            main_h.set_opacity(0.0);
            main_h.set_visible(false);
            center_on_screen(&splash_h);
            splash_h.set_opacity(1.0);
            glib::ControlFlow::Break
        });
    }

    let main2 = main.clone();
    let splash_weak = splash_win.downgrade();
    let view_end = view.clone();
    glib::timeout_add_local(Duration::from_millis(dwell), move || {
        if let Some(v) = view_end.as_ref() {
            let script = "window.__asxSetProgress && window.__asxSetProgress(100);";
            v.evaluate_javascript(script, None, None, gio::Cancellable::NONE, |_| {});
        }
        let main3 = main2.clone();
        let splash_weak2 = splash_weak.clone();
        glib::timeout_add_local(Duration::from_millis(80), move || {
            if let Some(w) = splash_weak2.upgrade() {
                w.destroy();
            }
            main3.set_opacity(1.0);
            main3.set_visible(true);
            main3.present();
            glib::ControlFlow::Break
        });
        glib::ControlFlow::Break
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_index_finds_tree_share_or_nothing() {
        let found = splash_index();
        if let Some(p) = found {
            assert!(p.ends_with("splash/index.html"), "{p:?}");
            assert!(p.is_file());
        }
    }

    #[test]
    fn build_document_inlines_three_when_share_exists() {
        let Some(dir) = splash_dir() else {
            return;
        };
        let doc = build_document(&dir, false).expect("build splash document");
        assert!(doc.contains("<html") || doc.contains("<!DOCTYPE html>") || doc.contains("<!doctype html>"));
        assert!(!doc.contains("src=\"lib/three.min.js\""), "three.js must be inlined");
        assert!(doc.contains("THREE") || doc.contains("WebGLRenderer"));
        assert!(doc.contains("Alison Scorpion Satellite"));
        assert!(doc.contains("texCandidates") || doc.contains("still-mode"));
        assert!(
            still_path(&dir).is_some(),
            "launch-still.png/jpg should ship in assets/"
        );
    }

    #[test]
    fn force_still_sets_flag() {
        let Some(dir) = splash_dir() else {
            return;
        };
        let doc = build_document(&dir, true).expect("still doc");
        assert!(doc.contains("ASX_SPLASH_STILL=true"));
    }

    #[test]
    fn base64_round_trip_tiny() {
        assert_eq!(base64_encode(b"hi"), "aGk=");
        assert_eq!(base64_encode(b"h"), "aA==");
        assert_eq!(base64_encode(b"cat"), "Y2F0");
    }
}
