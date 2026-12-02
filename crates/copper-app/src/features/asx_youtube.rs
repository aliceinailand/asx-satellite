//! YouTube Shorts / media autoplay for WebKitGTK.
//!
//! Brave pattern (2026-12-02): Shorts stall after the first clip because
//! cross-origin iframe autoplay is gated by **website policies** on the
//! navigation (WebKitGTK ≥ 2.30), not only by
//! `media-playback-requires-user-gesture`. This module:
//!
//! 1. Calls `use_with_policies(AutoplayPolicy::Allow)` for YouTube /
//!    googlevideo navigations (AllowWithoutSound elsewhere).
//! 2. Injects a Shorts force-play / stuck-play safety net when the runtime
//!    WebKitGTK is older than 2.54 (IntersectionObserver video-layer bug
//!    #320588). This machine ships 2.52.x.
//!
//! Respects Accessibility → "Block autoplay" (`asx_a11y::autoplay_off`).
//!
//! Strip media controls (Brave): Back 5s / Skip to end / Next Short — operate
//! on the active page `<video>` via `page.eval` (works on watch + Shorts).

use crate::actions::register_action;
use crate::features::asx_a11y;
use crate::shell::Shell;
use copper_engine::{Frames, InjectionTime, PageView, UserScript, World};
use copper_engine_webkitgtk::WebKitPage;
use gtk4 as gtk;
use gtk4::prelude::*;
use std::sync::Once;
use webkit6::prelude::*;
use webkit6::{
    AutoplayPolicy, NavigationPolicyDecision, PolicyDecisionType, WebsitePolicies,
};

static LOGGED: Once = Once::new();

fn webkit_version() -> (u32, u32, u32) {
    (
        webkit6::functions::major_version(),
        webkit6::functions::minor_version(),
        webkit6::functions::micro_version(),
    )
}

fn needs_shorts_js_workaround() -> bool {
    let (maj, min, _) = webkit_version();
    maj < 2 || (maj == 2 && min < 54)
}

fn autoplay_for_uri(uri: &str) -> AutoplayPolicy {
    if asx_a11y::autoplay_blocked() {
        return AutoplayPolicy::Deny;
    }
    let u = uri.to_ascii_lowercase();
    if u.contains("youtube.com")
        || u.contains("youtu.be")
        || u.contains("youtube-nocookie.com")
        || u.contains("googlevideo.com")
        || u.contains("ytimg.com")
    {
        AutoplayPolicy::Allow
    } else {
        AutoplayPolicy::AllowWithoutSound
    }
}

pub fn register(shell: &Shell) {
    LOGGED.call_once(|| {
        let (maj, min, mic) = webkit_version();
        let js = if needs_shorts_js_workaround() {
            "shorts-js=on"
        } else {
            "shorts-js=off"
        };
        eprintln!(
            "Media: WebKitGTK={maj}.{min}.{mic}, autoplay=website-policies, inline=allowed, {js}"
        );
        if needs_shorts_js_workaround() {
            eprintln!(
                "WARNING: WebKitGTK < 2.54 — Shorts IntersectionObserver workaround enabled (bug 320588)."
            );
        }
    });
    register_action(shell, "media-seek-back", &[], |s| seek_relative(s, -5));
    register_action(shell, "media-skip-end", &[], skip_to_end);
    register_action(shell, "media-next-short", &[], next_short);
}

fn run_on_active(shell: &Shell, js: &str) {
    let Some(page) = shell.active_page() else {
        shell.toast("No active tab");
        return;
    };
    let weak = shell.downgrade();
    let script = js.to_string();
    glib::spawn_future_local(async move {
        let _ = page.eval(&script, &World::Page).await;
        let _ = weak; // keep shell alive for the eval
    });
}

fn skip_to_end(shell: &Shell) {
    run_on_active(
        shell,
        r#"(function(){
  const v = document.querySelector('video');
  if (!v || !v.duration || v.duration === 0) return;
  v.currentTime = Math.max(0, v.duration - 0.5);
  v.play().catch(() => {});
})()"#,
    );
}

fn seek_relative(shell: &Shell, seconds: i32) {
    run_on_active(
        shell,
        &format!(
            r#"(function(){{
  const v = document.querySelector('video');
  if (!v) return;
  const d = (v.duration && isFinite(v.duration)) ? v.duration : 999999;
  v.currentTime = Math.max(0, Math.min(d, v.currentTime + ({seconds})));
}})()"#
        ),
    );
}

fn next_short(shell: &Shell) {
    // querySelector takes one selector string (comma-separated), not varargs.
    run_on_active(
        shell,
        r#"(function(){
  const feed = document.querySelector(
    '#shorts-container, [class*="shorts-feed"], ytd-reel-video-renderer, #contents'
  );
  if (feed) {
    const before = document.querySelector('video');
    feed.scrollBy({ top: window.innerHeight, behavior: 'instant' });
    setTimeout(() => {
      const after = document.querySelector('video');
      if (before && after && before === after) {
        after.dispatchEvent(new WheelEvent('wheel', { deltaY: 500, bubbles: true }));
      }
    }, 400);
    return;
  }
  const v = document.querySelector('video');
  if (v) {
    v.dispatchEvent(new WheelEvent('wheel', { deltaY: 500, bubbles: true }));
  }
})()"#,
    );
}

fn media_btn(icon: &str, tip: &str, action: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.add_css_class("foot-button");
    b.add_css_class("flat");
    b.set_valign(gtk::Align::Center);
    b.set_tooltip_text(Some(tip));
    b.update_property(&[gtk::accessible::Property::Label(tip)]);
    b.set_action_name(Some(action));
    b
}

/// Top / workspace strip: Back 5s · Skip to end · Next Short.
pub fn media_strip(_shell: &Shell) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    row.add_css_class("asx-media-strip");
    row.set_valign(gtk::Align::Center);
    row.append(&media_btn(
        "media-seek-backward-symbolic",
        "Back 5s",
        "win.media-seek-back",
    ));
    row.append(&media_btn(
        "media-skip-forward-symbolic",
        "Skip to end",
        "win.media-skip-end",
    ));
    row.append(&media_btn(
        "go-down-symbolic",
        "Next Short / next video",
        "win.media-next-short",
    ));
    row
}

/// Wire per-navigation autoplay + optional Shorts JS. Call after ClearURLs
/// so dirty-URL rewrites win first.
pub fn dress(_shell: &Shell, page: &WebKitPage) {
    let widget = page.widget();
    let Some(view) = widget.downcast_ref::<webkit6::WebView>() else {
        return;
    };

    view.connect_decide_policy(move |_view, decision, kind| {
        if kind != PolicyDecisionType::NavigationAction {
            return false;
        }
        let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() else {
            return false;
        };
        let Some(action) = nav.navigation_action() else {
            return false;
        };
        // Leave middle-click / ctrl-click new-tab handling to the engine.
        let mods = gdk4::ModifierType::from_bits_truncate(action.modifiers());
        let new_tab = action.navigation_type() == webkit6::NavigationType::LinkClicked
            && (action.mouse_button() == 2
                || mods.intersects(
                    gdk4::ModifierType::CONTROL_MASK | gdk4::ModifierType::META_MASK,
                ));
        if new_tab {
            return false;
        }
        let uri = action
            .request()
            .and_then(|r| r.uri())
            .unwrap_or_default();
        let policies = WebsitePolicies::builder()
            .autoplay(autoplay_for_uri(&uri))
            .build();
        decision.use_with_policies(&policies);
        true
    });

    if needs_shorts_js_workaround() {
        let script = UserScript::new(SHORTS_FORCE_PLAY_JS)
            .at(InjectionTime::DocumentEnd)
            .frames(Frames::All);
        let _ = page.add_user_script(&script);
    }
}

/// Force-play visible Shorts + reload stuck play clicks. Scoped to Shorts
/// selectors / readyState===0 so regular videos are untouched.
const SHORTS_FORCE_PLAY_JS: &str = r#"(function(){
  if (window.__asxShortsFix) return;
  window.__asxShortsFix = true;

  function isShortsHost(el) {
    return !!(el && el.closest && el.closest(
      'ytd-reel-video-renderer, ytd-reel-watch-model, ytd-shorts, [is-shorts], [class*="shorts"]'
    ));
  }

  let lastCheck = 0;
  function forcePlayVisibleVideos() {
    const now = Date.now();
    if (now - lastCheck < 800) return;
    lastCheck = now;
    const videos = document.querySelectorAll('video');
    for (const v of videos) {
      if (!isShortsHost(v)) continue;
      const rect = v.getBoundingClientRect();
      const inViewport = rect.top < window.innerHeight && rect.bottom > 0
        && rect.height > 40 && rect.width > 40;
      if (!inViewport) continue;
      if (!(v.paused || v.ended)) continue;
      const tryPlay = () => v.play().catch(() => {
        v.muted = true;
        v.play().catch(() => {});
      });
      tryPlay();
    }
  }

  let scrollTicking = false;
  window.addEventListener('scroll', () => {
    if (scrollTicking) return;
    scrollTicking = true;
    requestAnimationFrame(() => {
      forcePlayVisibleVideos();
      scrollTicking = false;
    });
  }, { passive: true });
  setInterval(forcePlayVisibleVideos, 2000);

  document.addEventListener('click', (e) => {
    const video = e.target && e.target.closest ? e.target.closest('video') : null;
    if (!video || !isShortsHost(video)) return;
    if (video.readyState !== 0 && !video.error) return;
    e.preventDefault();
    e.stopPropagation();
    const src = video.currentSrc || video.src;
    if (!src) return;
    video.src = src;
    video.load();
    video.muted = true;
    video.play().catch(() => {});
  }, true);
})();"#;
