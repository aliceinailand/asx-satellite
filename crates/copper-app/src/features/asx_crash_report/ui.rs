//! Next-launch consent dialog (non-blocking).

use super::store::{Mode, list_pending_reports, mode, read_report, set_mode};
use super::submit::{self, token_available};
use crate::shell::{GtkShell, Shell};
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
            if token_available() {
                auto_submit_all(shell, pending);
            }
            // Without a token, Always still does not phone home — leave files.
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

fn auto_submit_all(shell: &Shell, paths: Vec<PathBuf>) {
    let weak = shell.downgrade();
    glib::spawn_future_local(async move {
        for path in paths {
            match submit::submit_to_github(&path).await {
                Ok(n) => {
                    if let Some(s) = weak.upgrade() {
                        s.toast(&format!("Crash report submitted (#{n}). Thank you."));
                    }
                }
                Err(e) => {
                    if let Some(s) = weak.upgrade() {
                        s.toast(&format!("Could not submit crash report: {e}"));
                    }
                    break;
                }
            }
        }
    });
}

fn show_consent(shell: &Shell, report_path: PathBuf) {
    let dialog = adw::AlertDialog::new(
        Some("ASX Satellite Crashed"),
        Some(
            "The application closed unexpectedly. A crash report was saved on this computer. \
You can review it and optionally submit it to the project's GitHub issue tracker. \
Nothing is sent unless you choose Submit.",
        ),
    );

    let can_submit = token_available();
    if can_submit {
        dialog.add_responses(&[
            ("view", "View Report"),
            ("submit", "Submit to GitHub"),
            ("dismiss", "Dismiss"),
        ]);
        dialog.set_response_appearance("submit", adw::ResponseAppearance::Suggested);
    } else {
        dialog.add_responses(&[("view", "View Report"), ("dismiss", "Dismiss")]);
    }
    dialog.set_default_response(Some("dismiss"));
    dialog.set_close_response("dismiss");

    // "Don't ask again" → Never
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
                        match result {
                            Ok(n) => shell.toast(&format!(
                                "Crash report submitted (#{n}). Thank you."
                            )),
                            Err(e) => shell.toast(&format!(
                                "Could not submit (offline?). Report saved locally. ({e})"
                            )),
                        }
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
    let action = if token_available() {
        let path = report_path;
        Some((
            "Submit to GitHub",
            std::rc::Rc::new(move |s: &Shell| {
                let weak = s.downgrade();
                let p = path.clone();
                submit::submit_async(p, move |result| {
                    if let Some(shell) = weak.upgrade() {
                        match result {
                            Ok(n) => {
                                shell.toast(&format!(
                                    "Crash report submitted (#{n}). Thank you."
                                ));
                                crate::features::panels::close(&shell);
                            }
                            Err(e) => shell.toast(&format!(
                                "Could not submit (offline?). Report saved locally. ({e})"
                            )),
                        }
                    }
                });
            }) as std::rc::Rc<dyn Fn(&Shell)>,
        ))
    } else {
        None
    };
    crate::features::asx_text_panel::show_with(
        shell,
        "Crash Report",
        &name,
        &text,
        true,
        action,
    );
}
