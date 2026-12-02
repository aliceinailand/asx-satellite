//! File drag-and-drop into web content (Grok, ChatGPT, upload zones).
//!
//! WebKitGTK ≥ 2.50.3 (CVE-2025-13947) empties `dataTransfer.files` on all
//! non-Cocoa ports. Upstream restore (PR #73114) is not released. Workaround
//! (stemdeck / memry / meron pattern): GTK `DropTarget` in Capture phase →
//! Rust reads the file → JS `__asxFileDrop` feeds a synthetic paste / file
//! input into the page.
//!
//! Host WebKitGTK is 2.52.x — always needs this path until ≥ 2.55 ships the fix.

use crate::shell::Shell;
use copper_engine::{Frames, InjectionTime, PageView, UserScript, WeakPage, World};
use copper_engine_webkitgtk::WebKitPage;
use gtk4 as gtk;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use std::path::Path;
use std::sync::Once;

const MAX_BYTES: u64 = 50 * 1024 * 1024;

static LOGGED: Once = Once::new();

fn webkit_version() -> (u32, u32, u32) {
    (
        webkit6::functions::major_version(),
        webkit6::functions::minor_version(),
        webkit6::functions::micro_version(),
    )
}

/// CVE-2025-13947 break starts at 2.50.3; fix not in any release yet.
fn workaround_needed() -> bool {
    let (maj, min, _) = webkit_version();
    maj > 2 || (maj == 2 && min >= 50)
}

pub fn register(_shell: &Shell) {
    LOGGED.call_once(|| {
        let (maj, min, mic) = webkit_version();
        if workaround_needed() {
            eprintln!(
                "FileDrop: WebKitGTK={maj}.{min}.{mic} — GTK capture workaround ON (dataTransfer.files empty until PR #73114)"
            );
        } else {
            eprintln!(
                "FileDrop: WebKitGTK={maj}.{min}.{mic} — native HTML5 DnD assumed"
            );
        }
    });
}

/// Attach Capture-phase DropTarget + inject `__asxFileDrop` bridge.
pub fn dress(shell: &Shell, page: &WebKitPage) {
    if !workaround_needed() {
        return;
    }

    let script = UserScript::new(BRIDGE_JS)
        .at(InjectionTime::DocumentEnd)
        .frames(Frames::All);
    let _ = page.add_user_script(&script);

    let widget = page.widget();
    let Some(view) = widget.downcast_ref::<webkit6::WebView>() else {
        return;
    };

    let drop = gtk::DropTarget::new(
        gdk::FileList::static_type(),
        gdk::DragAction::COPY | gdk::DragAction::MOVE | gdk::DragAction::LINK,
    );
    drop.set_propagation_phase(gtk::PropagationPhase::Capture);

    let weak_shell = shell.downgrade();
    let weak_page = page.downgrade();
    drop.connect_drop(move |_target, value, _x, _y| {
        let Ok(list) = value.get::<gdk::FileList>() else {
            return false;
        };
        let files = list.files();
        if files.is_empty() {
            return false;
        }

        let Some(shell) = weak_shell.upgrade() else {
            return false;
        };
        let Some(page) = weak_page.upgrade() else {
            return false;
        };

        let mut handled = false;
        for file in files {
            let Some(path) = file.path() else {
                continue;
            };
            match prepare_drop(&path) {
                Ok(payload) => {
                    inject(&shell, &page, &payload);
                    handled = true;
                }
                Err(msg) => shell.toast(&msg),
            }
        }
        handled
    });

    view.add_controller(drop);
}

struct DropPayload {
    filename: String,
    mime: String,
    b64: String,
}

fn prepare_drop(path: &Path) -> Result<DropPayload, String> {
    if path.is_dir() {
        return Err("Folders not supported — drop a file".into());
    }
    let meta = std::fs::metadata(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    if meta.len() > MAX_BYTES {
        return Err(format!(
            "File too large for drag-drop (max {} MB). Use the attach button.",
            MAX_BYTES / (1024 * 1024)
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let mime = guess_mime(path);
    Ok(DropPayload {
        filename,
        mime,
        b64: base64_encode(&bytes),
    })
}

fn inject(shell: &Shell, page: &WebKitPage, payload: &DropPayload) {
    // Escape via JSON string literals so quotes / newlines in names are safe.
    let fname = serde_json::to_string(&payload.filename).unwrap_or_else(|_| "\"file\"".into());
    let mime = serde_json::to_string(&payload.mime).unwrap_or_else(|_| "\"application/octet-stream\"".into());
    let b64 = serde_json::to_string(&payload.b64).unwrap_or_else(|_| "\"\"".into());
    let js = format!(
        "(function(){{ if (typeof window.__asxFileDrop === 'function') {{ window.__asxFileDrop({fname}, {mime}, {b64}); }} else {{ console.warn('ASX FileDrop: bridge missing'); }} }})()"
    );
    let weak = shell.downgrade();
    let page = page.clone();
    let name = payload.filename.clone();
    glib::spawn_future_local(async move {
        match page.eval(&js, &World::Page).await {
            Ok(_) => {
                if let Some(s) = weak.upgrade() {
                    s.toast(&format!("Attached {name}"));
                }
            }
            Err(e) => {
                if let Some(s) = weak.upgrade() {
                    s.toast(&format!("File drop failed: {e}"));
                }
            }
        }
    });
}

fn guess_mime(path: &Path) -> String {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" | "csv" | "log" => "text/plain",
        "html" | "htm" => "text/html",
        "json" => "application/json",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
    .into()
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

/// Page bridge: paste-event primary (Grok/ChatGPT), file-input secondary.
const BRIDGE_JS: &str = r#"(function(){
  if (window.__asxFileDrop) return;
  window.__asxFileDrop = function(filename, mime, base64) {
    try {
      const byteCharacters = atob(base64);
      const byteNumbers = new Array(byteCharacters.length);
      for (let i = 0; i < byteCharacters.length; i++) {
        byteNumbers[i] = byteCharacters.charCodeAt(i);
      }
      const file = new File([new Uint8Array(byteNumbers)], filename, { type: mime || 'application/octet-stream' });

      // 1) Visible / composer-adjacent file input
      const inputs = Array.from(document.querySelectorAll('input[type="file"]'));
      const input = inputs.find(i => !i.disabled && (
        i.offsetParent !== null ||
        i.closest('[class*="composer"], [class*="chat"], [class*="prompt"], form')
      ));
      if (input) {
        try {
          const dt = new DataTransfer();
          dt.items.add(file);
          input.files = dt.files;
          input.dispatchEvent(new Event('change', { bubbles: true }));
          input.dispatchEvent(new Event('input', { bubbles: true }));
          return true;
        } catch (e) { /* DataTransfer missing or files read-only */ }
      }

      // 2) Synthetic paste on composer (ChatGPT / Grok)
      const composer = document.querySelector(
        '[contenteditable="true"], [role="textbox"], textarea, ' +
        '[class*="composer"] [contenteditable], [class*="ProseMirror"], ' +
        '[data-testid*="composer"], [class*="chat"] [contenteditable]'
      );
      if (composer) {
        const event = new Event('paste', { bubbles: true, cancelable: true });
        Object.defineProperty(event, 'clipboardData', {
          value: {
            files: [file],
            items: [{ kind: 'file', type: mime || 'application/octet-stream', getAsFile: () => file }],
            types: ['Files'],
            getData: () => '',
            setData: () => {},
            clearData: () => {}
          }
        });
        composer.focus();
        composer.dispatchEvent(event);
        document.dispatchEvent(new CustomEvent('asx:file-dropped', {
          detail: { filename: filename, mime: mime }
        }));
        return true;
      }

      document.dispatchEvent(new CustomEvent('asx:file-dropped', {
        detail: { filename: filename, mime: mime }
      }));
      return false;
    } catch (e) {
      console.warn('ASX FileDrop failed', e);
      return false;
    }
  };
})();"#;
