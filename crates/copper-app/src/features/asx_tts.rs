//! Read to Me — offline TTS via `espeak-ng` (system binary).
//!
//! One reading at a time. Cap 10_000 chars. No new crates.

use crate::actions::{Command, register_action, register_command};
use crate::shell::{GtkShell, Shell};
use copper_engine::{PageView, World};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::io::Write;
use std::process::{Child, Command as ProcCommand, Stdio};

const MAX_CHARS: usize = 10_000;

const EXTRACT_JS: &str = r#"(function(){
  let el = document.querySelector('article');
  if (!el) {
    let best = null, bestScore = 0;
    document.querySelectorAll('div, section, main').forEach(function(d){
      var text = d.innerText || '';
      var links = d.querySelectorAll('a').length;
      var score = text.length / Math.max(links, 1);
      if (text.length > 500 && score > bestScore) { bestScore = score; best = d; }
    });
    el = best || document.body;
  }
  var t = el ? (el.innerText || '') : '';
  return t.replace(/\s+/g, ' ').trim();
})()"#;

thread_local! {
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

fn espeak_available() -> bool {
    ProcCommand::new("which")
        .arg("espeak-ng")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn kill_current() {
    CHILD.with(|c| {
        if let Some(mut child) = c.borrow_mut().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    });
}

fn speak_text(shell: &Shell, text: &str) {
    let trimmed = text.trim();
    if trimmed.chars().count() < 50 {
        shell.toast("Not enough text to read");
        return;
    }
    if !espeak_available() {
        shell.toast("Text-to-speech requires espeak-ng. Install: sudo apt install espeak-ng");
        return;
    }
    kill_current();
    let mut body: String = trimmed.chars().take(MAX_CHARS).collect();
    // espeak-ng is happier with fewer newlines.
    body = body.replace('\n', " ");
    let mut child = match ProcCommand::new("espeak-ng")
        .args(["-v", "en-us", "-s", "160", "-p", "50"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            shell.toast(&format!("espeak-ng failed: {e}"));
            return;
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
    }
    CHILD.with(|c| {
        *c.borrow_mut() = Some(child);
    });
    let more = trimmed.chars().count() > MAX_CHARS;
    if more {
        shell.toast("Reading first portion");
    } else {
        shell.toast("Reading…");
    }
}

fn read_active(shell: &Shell) {
    let Some(page) = shell.active_page() else {
        shell.toast("No active tab");
        return;
    };
    let weak = shell.downgrade();
    glib::spawn_future_local(async move {
        let text = match page.eval(EXTRACT_JS, &World::Page).await {
            Ok(v) => v.as_str().unwrap_or("").to_string(),
            Err(e) => {
                if let Some(s) = weak.upgrade() {
                    s.toast(&format!("Read failed: {e}"));
                }
                return;
            }
        };
        let Some(s) = weak.upgrade() else { return };
        speak_text(&s, &text);
    });
}

fn stop_reading(shell: &Shell) {
    kill_current();
    shell.toast("Stopped");
}

pub fn register(shell: &Shell) {
    register_action(shell, "read-to-me", &["<Control><Alt>s"], read_active);
    register_action(shell, "stop-reading", &[], stop_reading);
    register_command(
        shell,
        Command::new(
            "read-to-me",
            "Read to Me",
            "audio-volume-high-symbolic",
            read_active,
        )
        .shortcut("Ctrl+Alt+S"),
    );
    register_command(
        shell,
        Command::new(
            "stop-reading",
            "Stop Reading",
            "media-playback-stop-symbolic",
            stop_reading,
        ),
    );
    shell.window().connect_close_request(|_| {
        kill_current();
        glib::Propagation::Proceed
    });
}
