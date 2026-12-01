//! Next-launch consent dialog (non-blocking).

use super::store::{Mode, list_pending_reports, mode, read_report, set_mode};
use super::submit::{self, SubmitOutcome};
use crate::shell::{GtkShell, Shell};
use gio::prelude::*;
use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::path::PathBuf;

/// Called once the shell window exists.
pub fn on_shell_ready(shell: &Shell) {
    submit::retry_outbox();

    let pending = list_pending_reports();
    if pending.is_empty() {
        return;
    }

    match mode(shell) {
        Mode::Never => {}
        Mode::Always => {
            auto_submit_all(shell, pending);
        }
        Mode::Ask => {
            let path = pending[0].clone();
            let weak = shell.downgrade();
            // Defer so the main window can map first (dialog must not block startup).
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                if let Some(s) = weak.upgrade() {
                    show_consent(&s, path);
                }
            });
        }
    }
}

fn open_browser(shell: &Shell, url: &str) {
    let launcher = gtk::UriLauncher::new(url);
    let weak = shell.downgrade();
    launcher.launch(Some(shell.window()), gio::Cancellable::NONE, move |r| {
        if let Err(e) = r {
            if let Some(s) = weak.upgrade() {
                s.toast(&format!("Could not open browser: {e}"));
            }
        }
    });
}

fn handle_outcome(shell: &Shell, result: Result<SubmitOutcome, String>) {
    match result {
        Ok(SubmitOutcome::Posted { number: n }) => {
            if n > 0 {
                shell.toast(&format!("Crash report submitted (#{n}). Thank you."));
            } else {
                shell.toast("Crash report submitted. Thank you.");
            }
        }
        Ok(SubmitOutcome::OpenBrowser { url }) => {
            open_browser(shell, &url);
            shell.toast("Opened GitHub to submit this crash report.");
        }
        Err(e) => shell.toast(&format!(
            "Could not submit (offline?). Report saved locally. ({e})"
        )),
    }
}

fn auto_submit_all(shell: &Shell, paths: Vec<PathBuf>) {
    let weak = shell.downgrade();
    glib::spawn_future_local(async move {
        for path in paths {
            let result = submit::submit_to_github(&path).await;
            let stop_browser = matches!(result, Ok(SubmitOutcome::OpenBrowser { .. }));
            if let Some(s) = weak.upgrade() {
                handle_outcome(&s, result);
            }
            // One browser open is enough when credentials are absent.
            if stop_browser {
                break;
            }
        }
    });
}

fn show_consent(shell: &Shell, report_path: PathBuf) {
    let dialog = adw::AlertDialog::new(
        Some("ASX Satellite Crashed"),
        Some(
            "The application closed unexpectedly. A crash report was saved on this computer. \
Submit sends it to the Alison Scorpion Satellite GitHub issues tracker. \
Nothing is sent until you choose Submit.",
        ),
    );

    // Always offer Submit — token, gh, or browser new-issue. No copy step.
    dialog.add_responses(&[
        ("view", "View Report"),
        ("submit", "Submit"),
        ("dismiss", "Dismiss"),
    ]);
    dialog.set_response_appearance("submit", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("submit"));
    dialog.set_close_response("dismiss");

    let extra = gtk::Box::new(gtk::Orientation::Vertical, 8);
    extra.set_margin_top(8);
    let never = gtk::CheckButton::with_label("Don't ask again");
    extra.append(&never);
    dialog.set_extra_child(Some(&extra));

    let weak = shell.downgrade();
    let path_c = report_path.clone();
    let never_c = never.clone();
    dialog.connect_response(None, move |_, response| {
        let Some(s) = weak.upgrade() else { return };
        if never_c.is_active() {
            set_mode(&s, Mode::Never);
        }
        match response {
            "view" => show_view(&s, path_c.clone()),
            "submit" => {
                let weak2 = s.downgrade();
                let p = path_c.clone();
                submit::submit_async(p, move |result| {
                    if let Some(shell) = weak2.upgrade() {
                        handle_outcome(&shell, result);
                    }
                });
            }
            _ => {}
        }
    });

    let parent = shell.window().clone().upcast::<gtk::Widget>();
    dialog.present(Some(&parent));
}

fn show_view(shell: &Shell, report_path: PathBuf) {
    let text = match read_report(&report_path) {
        Ok(r) => serde_json::to_string_pretty(&r).unwrap_or_else(|_| "{}".into()),
        Err(e) => format!("(could not read report: {e})"),
    };
    let name = report_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("crash.json")
        .to_string();
    let path = report_path;
    crate::features::asx_text_panel::show_with(
        shell,
        "Crash Report",
        &name,
        &text,
        true,
        false, // Alice: no Copy in crash report — Submit only
        Some((
            "Submit",
            std::rc::Rc::new(move |s: &Shell| {
                let weak = s.downgrade();
                let p = path.clone();
                submit::submit_async(p, move |result| {
                    if let Some(shell) = weak.upgrade() {
                        let posted = matches!(result, Ok(SubmitOutcome::Posted { .. }));
                        handle_outcome(&shell, result);
                        if posted {
                            crate::features::panels::close(&shell);
                        }
                    }
                });
            }) as std::rc::Rc<dyn Fn(&Shell)>,
        )),
    );
}
