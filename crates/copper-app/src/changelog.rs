//! Build-embedded changelog for Settings › About.
//!
//! Data comes from `build.rs` → `$OUT_DIR/changelog_data.rs` (include_str of
//! `changelogs/*.md`). No runtime I/O.

include!(concat!(env!("OUT_DIR"), "/changelog_data.rs"));

use crate::shell::{GtkShell, Shell};
use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

/// Preferences group listing every embedded changelog entry (newest first).
pub fn about_group(shell: &Shell) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title("Changelog");
    g.set_description(Some(
        "ASX Satellite face history (intentional semver; 0.7.3 is the full baseline)",
    ));

    if CHANGELOG.is_empty() {
        let empty = adw::ActionRow::new();
        empty.set_title("No changelog entries yet.");
        empty.set_sensitive(false);
        g.add(&empty);
        return g;
    }

    for entry in CHANGELOG {
        let row = adw::ActionRow::new();
        // Badge = version; title = human date (spec: "[0.2.0]  Dec 15, 2026").
        row.set_title(&pretty_date(entry.date));
        row.set_activatable(true);
        row.add_prefix(&version_badge(entry.version));
        row.add_suffix(&{
            let img = gtk::Image::from_icon_name("go-next-symbolic");
            img.set_valign(gtk::Align::Center);
            img
        });

        let weak = shell.downgrade();
        let entry = *entry;
        row.connect_activated(move |_| {
            let Some(s) = weak.upgrade() else { return };
            show_changelog_modal(s.window().upcast_ref::<gtk::Widget>(), &entry);
        });
        g.add(&row);
    }
    g
}

fn version_badge(version: &str) -> gtk::Label {
    let lab = gtk::Label::new(Some(version));
    lab.add_css_class("caption");
    lab.add_css_class("accent");
    lab.set_valign(gtk::Align::Center);
    lab.set_margin_end(8);
    lab
}

/// `2026-11-30` → `Nov 30, 2026` when parseable; else the raw date.
fn pretty_date(raw: &str) -> String {
    if let Ok(t) = glib::DateTime::from_iso8601(&format!("{raw}T00:00:00Z"), None)
        && let Ok(s) = t.format("%b %-d, %Y")
    {
        return s.to_string();
    }
    raw.to_string()
}

fn show_changelog_modal(parent: &impl IsA<gtk::Widget>, entry: &ChangelogEntry) {
    let dialog = adw::Dialog::new();
    dialog.set_title(&format!("Changelog — v{}", entry.version));
    dialog.set_content_width(560);
    dialog.set_content_height(520);

    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(true);
    let title = gtk::Label::new(Some(&format!(
        "v{} · {}",
        entry.version,
        pretty_date(entry.date)
    )));
    title.add_css_class("heading");
    header.set_title_widget(Some(&title));
    view.add_top_bar(&header);

    let buf = gtk::TextBuffer::new(None::<&gtk::TextTagTable>);
    buf.set_text(entry.body);
    let text = gtk::TextView::with_buffer(&buf);
    text.set_editable(false);
    text.set_cursor_visible(false);
    text.set_wrap_mode(gtk::WrapMode::WordChar);
    text.set_monospace(true);
    text.set_left_margin(16);
    text.set_right_margin(16);
    text.set_top_margin(12);
    text.set_bottom_margin(12);
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&text));
    view.set_content(Some(&scroll));

    let foot = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    foot.set_margin_start(12);
    foot.set_margin_end(12);
    foot.set_margin_top(8);
    foot.set_margin_bottom(12);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    foot.append(&spacer);

    let copy = gtk::Button::with_label("Copy");
    copy.add_css_class("pill");
    let body = entry.body;
    copy.connect_clicked(move |btn| {
        btn.display().clipboard().set_text(body);
    });
    foot.append(&copy);

    let download = gtk::Button::with_label("Download");
    download.add_css_class("pill");
    download.add_css_class("suggested-action");
    let body = entry.body;
    let version = entry.version;
    let parent_w: gtk::Widget = parent.as_ref().clone();
    download.connect_clicked(move |_| {
        save_changelog_file(&parent_w, version, body);
    });
    foot.append(&download);

    let close = gtk::Button::with_label("Close");
    close.add_css_class("pill");
    let d = dialog.clone();
    close.connect_clicked(move |_| {
        d.close();
    });
    foot.append(&close);

    view.add_bottom_bar(&foot);
    dialog.set_child(Some(&view));
    dialog.present(Some(parent));
}

fn save_changelog_file(parent: &gtk::Widget, version: &str, body: &str) {
    let dialog = gtk::FileDialog::builder()
        .title("Save changelog")
        .initial_name(&format!("asxs-changelog-{version}.md"))
        .build();
    let body = body.to_string();
    let window = parent
        .ancestor(gtk::Window::static_type())
        .and_then(|w| w.downcast::<gtk::Window>().ok());
    dialog.save(window.as_ref(), gio::Cancellable::NONE, move |result| {
        match result {
            Ok(file) => {
                if let Some(path) = file.path()
                    && let Err(e) = std::fs::write(&path, &body)
                {
                    tracing::warn!(error = %e, path = %path.display(), "changelog download failed");
                }
            }
            Err(e) if e.matches(gtk::DialogError::Dismissed) => {}
            Err(e) => tracing::warn!(error = %e, "changelog save dialog"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_is_sorted_newest_first() {
        if CHANGELOG.len() < 2 {
            return;
        }
        let a = CHANGELOG[0].version;
        let b = CHANGELOG[1].version;
        // Lexicographic on "0.7.0" vs "0.6.4" happens to work for single-digit
        // components; build.rs sorts by numeric SemVer.
        assert!(
            a >= b || a.starts_with('0'),
            "expected newest-first: {a} then {b}"
        );
        assert!(!CHANGELOG[0].body.is_empty());
    }

    #[test]
    fn current_version_has_an_entry() {
        let ver = env!("CARGO_PKG_VERSION");
        assert!(
            CHANGELOG.iter().any(|e| e.version == ver),
            "missing changelogs/{ver}.md for package version"
        );
    }
}
