//! ASX new-tab page: Cosmic blank with clock + open-session hint.
//! Replaces about:blank when FEATURE_NEWTAB is on.
//! Empty Cosmic whitespace posts `asxWindowDrag` so the shell can
//! `gdk_toplevel_begin_move` — same drag affordance as the header.

use crate::features::asx_safety;
use crate::shell::{GtkShell, Shell};
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine::{InjectionTime, PageView, UserScript, World};
use copper_engine_webkitgtk::WebKitPage;
use gdk4::prelude::*;
use gtk4::prelude::*;
use serde_json::Value as JsonValue;

pub const HANDLER: &str = "asxWindowDrag";

pub fn register(_shell: &Shell) {}

/// If this tab is still a blank slate, load the ASX new-tab HTML.
pub fn maybe_fill(shell: &Shell, id: &TabId) {
    if !asx_safety::feature_on(shell, keys::FEATURE_NEWTAB) {
        return;
    }
    let browser = shell.browser();
    let Some(tab) = browser.tab(id) else { return };
    let url = tab.url.clone();
    drop(browser);
    if url != "about:blank" && !url.is_empty() && url != "about:newtab" {
        return;
    }
    let Some(page) = shell.page(id) else { return };
    page.load_html(&html(), Some("about:newtab"));
}

/// Register the drag message handler on every page (cheap; only newtab posts).
pub fn dress(_shell: &Shell, _id: &TabId, page: &WebKitPage) {
    page.add_message_handler(HANDLER, &World::Page);
}

/// Start an interactive window move from a newtab mousedown.
pub fn on_drag_message(shell: &Shell, body: &JsonValue) {
    let button = body
        .get("button")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32
        + 1; // DOM 0 = left → GDK button 1
    let x = body.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let y = body.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
    begin_window_move(shell, button, x, y);
}

fn begin_window_move(shell: &Shell, button: i32, x: f64, y: f64) {
    let window = shell.window();
    let Some(surface) = window.surface() else { return };
    let Ok(toplevel) = surface.downcast::<gdk4::Toplevel>() else {
        return;
    };
    let widget: gtk4::Widget = window.clone().upcast();
    let display = widget.display();
    let Some(seat) = display.default_seat() else { return };
    let Some(pointer) = seat.pointer() else { return };
    toplevel.begin_move(&pointer, button, x, y, gdk4::CURRENT_TIME as u32);
}

/// Optional: inject the same drag bridge on navigated about:newtab pages.
#[allow(dead_code)]
pub fn inject_drag_script(page: &impl PageView) {
    let _ = page.add_user_script(
        &UserScript::new(DRAG_BRIDGE_JS)
            .at(InjectionTime::DocumentStart)
            .world(World::Page),
    );
}

const DRAG_BRIDGE_JS: &str = r#"
(function(){
  if (window.__asxDragBound) return;
  window.__asxDragBound = true;
  document.addEventListener('mousedown', function(e){
    if (e.button !== 0) return;
    var t = e.target;
    if (t && t.closest && t.closest('a,button,input,textarea,select,kbd,[data-no-drag]')) return;
    try {
      window.webkit.messageHandlers.asxWindowDrag.postMessage({
        button: e.button,
        x: e.screenX,
        y: e.screenY
      });
    } catch (_) {}
  }, true);
})();
"#;

fn html() -> String {
    let sessions = crate::features::asx_sessions::list_sessions()
        .into_iter()
        .take(5)
        .map(|s| {
            format!(
                "<li><span class=\"row\" data-no-drag><b>{}</b> <span>{} tabs</span></span></li>",
                escape(&s.name),
                s.tabs.len()
            )
        })
        .collect::<String>();
    let list = if sessions.is_empty() {
        "<p class=\"dim\">No saved containers yet — Ctrl+Shift+O to open.</p>".into()
    } else {
        format!("<ul class=\"sessions\">{sessions}</ul>")
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<title>New Tab — ASX Satellite</title>
<style>
  :root {{ color-scheme: dark; }}
  html, body {{
    margin: 0; height: 100%;
    background: #0A0809;
    color: #F5F0FF;
    font: 16px/1.45 "IBM Plex Sans", system-ui, sans-serif;
    /* Chromium-class drag; WebKitGTK may ignore — JS bridge is the real path */
    -webkit-app-region: drag;
    app-region: drag;
    cursor: default;
  }}
  main {{
    max-width: 420px; margin: 0 auto; padding: 18vh 24px 48px;
    text-align: center;
  }}
  .mark {{ font-size: 42px; margin-bottom: 8px; }}
  h1 {{ font-size: 1.1rem; font-weight: 500; letter-spacing: 0.04em;
        color: #A78BFA; margin: 0 0 4px; }}
  #clock {{ font-size: 2.6rem; font-weight: 300; margin: 18px 0 6px;
            font-variant-numeric: tabular-nums; }}
  #date {{ color: #C8A35A; font-size: 0.9rem; margin-bottom: 28px; }}
  .dim {{ color: #8B7FA8; font-size: 0.9rem; }}
  ul.sessions {{ list-style: none; padding: 0; margin: 16px 0 0; text-align: left; }}
  ul.sessions .row {{
    display: flex; justify-content: space-between; gap: 12px;
    background: #13111A; color: #F5F0FF; border: 1px solid #2A2438;
    border-radius: 10px; padding: 10px 14px; margin: 6px 0;
    -webkit-app-region: no-drag;
    app-region: no-drag;
  }}
  ul.sessions span {{ color: #8B7FA8; font-size: 0.85rem; }}
  kbd {{ background: #1C1726; border-radius: 4px; padding: 1px 6px;
         font-size: 0.8rem; color: #C8A35A;
         -webkit-app-region: no-drag; app-region: no-drag; }}
</style>
</head>
<body>
<main>
  <div class="mark" aria-hidden="true">🦂</div>
  <h1>ASX SATELLITE</h1>
  <div id="clock">--:--</div>
  <div id="date"></div>
  <p class="dim">Type an address · <kbd>Ctrl+T</kbd> search · <kbd>Ctrl+Shift+O</kbd> sessions</p>
  {list}
</main>
<script>
function tick() {{
  const n = new Date();
  document.getElementById('clock').textContent =
    n.toLocaleTimeString([], {{ hour: '2-digit', minute: '2-digit' }});
  document.getElementById('date').textContent =
    n.toLocaleDateString([], {{ weekday: 'long', month: 'long', day: 'numeric' }});
}}
tick(); setInterval(tick, 15000);
{DRAG_BRIDGE_JS}
</script>
</body>
</html>"#
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
