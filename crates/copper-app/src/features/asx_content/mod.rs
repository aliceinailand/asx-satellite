//! Phase 3 content tools: View Source, Search All Tabs (side panel), Export As.
//! Search All Tabs mirrors Brave Tab Search: local-only, skips Incognito/private,
//! chrome side panel (overlay family) — not a blocking dialog and not an in-page overlay.
//!
//! Privacy pattern (overlay vs dialog): panel = Spotlight-style, low disruption, chrome-owned
//! so tab pages cannot frame the UI. Page-text snippets in results are a known tradeoff vs a
//! modal with inert background; promote to `adw::Dialog` if that threat model hardens.
//! See `agents/grok/notes/2026-11-28-search-all-tabs-overlay-vs-dialog.md`.

use crate::actions::{
    Command, Panel, register_action, register_command, register_panel,
};
use crate::features::asx_safety;
use crate::features::panels;
use crate::features::ui;
use crate::shell::{GtkShell, Shell};
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine::{PageView, World};
use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PANEL_ID: &str = "search-all-tabs";

pub fn register(shell: &Shell) {
    if asx_safety::feature_on(shell, keys::FEATURE_VIEW_SOURCE) {
        register_action(shell, "view-source", &["<Control>u"], view_source);
        register_command(
            shell,
            Command::new(
                "view-source",
                "View Source",
                "text-x-generic-symbolic",
                view_source,
            )
            .shortcut("Ctrl+U"),
        );
        // Page right-click owns View Source; skip prime-menu dump.
    }
    if asx_safety::feature_on(shell, keys::FEATURE_SEARCH_ALL_TABS) {
        register_search_panel(shell);
        register_action(shell, "search-all-tabs", &["<Control><Shift>f"], |s| {
            panels::toggle(s, PANEL_ID);
        });
        register_command(
            shell,
            Command::new(
                "search-all-tabs",
                "Search All Tabs",
                "edit-find-symbolic",
                |s| panels::toggle(s, PANEL_ID),
            )
            .shortcut("Ctrl+Shift+F"),
        );
    }
    if asx_safety::feature_on(shell, keys::FEATURE_EXPORT_AS) {
        register_action(shell, "export-html", &[], |s| export_active(s, ExportFmt::Html));
        register_action(shell, "export-mhtml", &[], |s| export_active(s, ExportFmt::Mhtml));
        register_action(shell, "export-pdf", &[], |s| export_active(s, ExportFmt::Pdf));
        register_action(shell, "export-md", &[], |s| export_active(s, ExportFmt::Md));
        register_action(shell, "export-txt", &[], |s| export_active(s, ExportFmt::Txt));
        register_command(
            shell,
            Command::new("export-html", "Download Tab as HTML", "text-html-symbolic", |s| {
                export_active(s, ExportFmt::Html)
            }),
        );
        register_command(
            shell,
            Command::new(
                "export-mhtml",
                "Download Tab as MHTML",
                "text-html-symbolic",
                |s| export_active(s, ExportFmt::Mhtml),
            ),
        );
        register_command(
            shell,
            Command::new(
                "export-pdf",
                "Download Tab as PDF",
                "x-office-document-symbolic",
                |s| export_active(s, ExportFmt::Pdf),
            ),
        );
        register_command(
            shell,
            Command::new("export-md", "Download Tab as MD", "text-markdown-symbolic", |s| {
                export_active(s, ExportFmt::Md)
            }),
        );
        register_command(
            shell,
            Command::new("export-txt", "Download Tab as TXT", "text-x-generic-symbolic", |s| {
                export_active(s, ExportFmt::Txt)
            }),
        );
        register_action(shell, "download-all-tabs", &[], download_all_tabs);
        register_command(
            shell,
            Command::new(
                "download-all-tabs",
                "Download All Tabs",
                "folder-download-symbolic",
                download_all_tabs,
            ),
        );
    }
    // Screenshot lives in `asx_screenshot` (Feature 20 popover).
}

/// Persist already-loaded tabs in the current container (HTML). Not a crawler.
fn download_all_tabs(shell: &Shell) {
    let browser = shell.browser();
    let space_id = browser.current_space_id().to_string();
    let tabs: Vec<(copper_core::TabId, String, String)> = browser
        .row(&space_id)
        .iter()
        .filter(|t| !t.url.is_empty() && t.url != "about:blank")
        .map(|t| (t.id.clone(), t.title.clone(), t.url.clone()))
        .collect();
    if tabs.is_empty() {
        shell.toast("No tabs to download");
        return;
    }
    let n = tabs.len();
    if n > 20 {
        let alert = adw::AlertDialog::new(
            Some(&format!("Download {n} tabs?")),
            Some("Saves each already-loaded page as HTML into a folder you choose."),
        );
        alert.add_response("cancel", "Cancel");
        alert.add_response("download", "Download");
        alert.set_response_appearance("download", adw::ResponseAppearance::Suggested);
        alert.set_default_response(Some("cancel"));
        let weak = shell.downgrade();
        alert.connect_response(None, move |_, r| {
            if r != "download" {
                return;
            }
            if let Some(s) = weak.upgrade() {
                pick_folder_and_export_all(&s, tabs.clone());
            }
        });
        alert.present(Some(shell.window()));
    } else {
        pick_folder_and_export_all(shell, tabs);
    }
}

fn pick_folder_and_export_all(shell: &Shell, tabs: Vec<(copper_core::TabId, String, String)>) {
    let dialog = gtk::FileDialog::builder()
        .title("Download All Tabs — choose folder")
        .build();
    let folder = shell.downloads().folder(shell);
    let _ = std::fs::create_dir_all(&folder);
    dialog.set_initial_folder(Some(&gio::File::for_path(&folder)));
    let weak = shell.downgrade();
    let win = shell.window().clone();
    dialog.select_folder(Some(&win), None::<&gio::Cancellable>, move |result| {
        let Some(s) = weak.upgrade() else { return };
        let Ok(file) = result else { return };
        let Some(dir) = file.path() else { return };
        let _ = std::fs::create_dir_all(&dir);
        let weak = s.downgrade();
        let total = tabs.len();
        glib::spawn_future_local(async move {
            let mut ok = 0usize;
            let mut fail = 0usize;
            for (i, (id, title, _url)) in tabs.into_iter().enumerate() {
                let Some(s) = weak.upgrade() else { return };
                let Some(page) = s.ensure_page(&id) else {
                    fail += 1;
                    continue;
                };
                let body = match page
                    .eval("document.documentElement.outerHTML", &World::Page)
                    .await
                {
                    Ok(v) => v.as_str().unwrap_or("").to_string(),
                    Err(_) => {
                        fail += 1;
                        continue;
                    }
                };
                let safe: String = title
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .take(40)
                    .collect();
                let name = if safe.is_empty() {
                    format!("tab-{i}.html")
                } else {
                    format!("{safe}.html")
                };
                let path = unique_path(&dir, &name);
                match std::fs::write(&path, body) {
                    Ok(()) => ok += 1,
                    Err(_) => fail += 1,
                }
                if i + 1 < total {
                    glib::timeout_future(std::time::Duration::from_millis(50)).await;
                }
            }
            if let Some(s) = weak.upgrade() {
                s.toast(&format!(
                    "Download All Tabs: {ok} saved, {fail} failed → {}",
                    dir.display()
                ));
            }
        });
    });
}

fn unique_path(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    if !path.exists() {
        return path;
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("tab")
        .to_string();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("html")
        .to_string();
    for n in 2..10_000 {
        let candidate = dir.join(format!("{stem}-{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    path
}

fn register_search_panel(shell: &Shell) {
    register_panel(
        shell,
        Panel {
            id: PANEL_ID.into(),
            title: "Search All Tabs".into(),
            icon: "edit-find-symbolic".into(),
            build: Rc::new(|s| {
                let (w, refresh) = SearchPanel::build(s);
                let weak = s.downgrade();
                let r = refresh.clone();
                w.connect_map(move |_| {
                    if let Some(s) = weak.upgrade() {
                        r(&s);
                    }
                });
                w
            }),
        },
    );
}

struct SearchPanel {
    frame: ui::Frame,
    search: gtk::SearchEntry,
    content: gtk::Box,
    count: gtk::Label,
    generation: Cell<u64>,
    busy: Cell<bool>,
    last_query: RefCell<String>,
}

impl SearchPanel {
    fn build(shell: &Shell) -> (gtk::Widget, Rc<dyn Fn(&Shell)>) {
        let weak = shell.downgrade();
        let frame = ui::frame("Search All Tabs", move || {
            if let Some(s) = weak.upgrade() {
                panels::close(&s);
            }
        });
        frame.subtitle.set_text("Local · skips Incognito");
        frame.subtitle.set_visible(true);

        let search = ui::search("Find across open tabs…");
        frame.body.append(&search);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        frame.body.append(&ui::scroller(&content));
        let count = ui::count("Type and press Enter");
        count.set_hexpand(true);
        frame.foot.append(&count);
        panels::escape_closes(shell, &frame.root);

        let panel = Rc::new(SearchPanel {
            frame,
            search,
            content,
            count,
            generation: Cell::new(0),
            busy: Cell::new(false),
            last_query: RefCell::new(String::new()),
        });

        // Enter runs the search (page eval is async; avoid hammering on every keystroke).
        let weak = shell.downgrade();
        let p = panel.clone();
        panel.search.connect_activate(move |_| {
            if let Some(s) = weak.upgrade() {
                p.run_search(&s);
            }
        });
        // Empty query clears results immediately.
        let weak = shell.downgrade();
        let p = panel.clone();
        panel.search.connect_search_changed(move |_| {
            if let Some(s) = weak.upgrade() {
                let q = p.search.text().trim().to_string();
                if q.is_empty() {
                    p.show_idle();
                }
                let _ = s;
            }
        });

        let root = panel.frame.root.clone().upcast();
        let p = panel.clone();
        let refresh: Rc<dyn Fn(&Shell)> = Rc::new(move |s: &Shell| {
            p.search.grab_focus();
            if !p.last_query.borrow().is_empty() {
                p.run_search(s);
            } else {
                p.show_idle();
            }
        });
        (root, refresh)
    }

    fn show_idle(self: &Rc<Self>) {
        ui::clear(&self.content);
        self.content.append(&ui::empty(
            "Search titles and page text across open tabs.\nIncognito and private tabs are skipped.",
        ));
        self.count.set_text("Type and press Enter");
        self.busy.set(false);
        self.last_query.borrow_mut().clear();
    }

    fn run_search(self: &Rc<Self>, shell: &Shell) {
        let q = self.search.text().trim().to_string();
        if q.is_empty() {
            self.show_idle();
            return;
        }
        if self.busy.get() && *self.last_query.borrow() == q {
            return;
        }
        *self.last_query.borrow_mut() = q.clone();
        self.busy.set(true);
        let ticket = self.generation.get() + 1;
        self.generation.set(ticket);
        self.count.set_text("Searching…");
        ui::clear(&self.content);
        self.content.append(&ui::empty("Searching open tabs…"));

        let lower = q.to_lowercase();
        let targets: Vec<(TabId, String, String)> = shell
            .browser()
            .all_tabs()
            .filter(|t| !t.private && !t.incognito)
            .filter(|t| !t.url.is_empty() && t.url != "about:blank")
            .map(|t| (t.id.clone(), t.title.clone(), t.url.clone()))
            .collect();

        let weak = shell.downgrade();
        let p = Rc::clone(self);
        glib::spawn_future_local(async move {
            let mut hits = Vec::new();
            for (id, title, url) in targets {
                if p.generation.get() != ticket {
                    return; // newer search superseded this one
                }
                let Some(s) = weak.upgrade() else { return };
                // Title/URL match without waking the page.
                let title_hit = title.to_lowercase().contains(&lower);
                let url_hit = url.to_lowercase().contains(&lower);
                let mut snippet = String::new();
                if title_hit || url_hit {
                    snippet = if title_hit {
                        title.clone()
                    } else {
                        url.clone()
                    };
                }
                // Body text via page.eval when the page is already loaded.
                if let Some(page) = s.slot(&id).map(|slot| slot.page.clone()) {
                    let js = format!(
                        r#"( () => {{
                            const text = document.body ? (document.body.textContent || '') : '';
                            const lower = text.toLowerCase();
                            const needle = {};
                            const idx = lower.indexOf(needle);
                            if (idx === -1) return null;
                            const start = Math.max(0, idx - 60);
                            const end = Math.min(text.length, idx + needle.length + 60);
                            return text.slice(start, end).replace(/\s+/g, ' ').trim();
                        }} )()"#,
                        serde_json::to_string(&lower).unwrap_or_else(|_| "\"\"".into())
                    );
                    if let Ok(v) = page.eval(&js, &World::Page).await {
                        if let Some(sn) = v.as_str().filter(|s| !s.is_empty()) {
                            snippet = sn.to_string();
                        }
                    }
                }
                if !snippet.is_empty() || title_hit || url_hit {
                    if snippet.is_empty() {
                        snippet = title.clone();
                    }
                    hits.push(Hit {
                        tab_id: id,
                        title,
                        url,
                        snippet,
                    });
                }
            }
            if p.generation.get() != ticket {
                return;
            }
            let Some(s) = weak.upgrade() else { return };
            p.draw_hits(&s, &q, hits);
        });
    }

    fn draw_hits(self: &Rc<Self>, shell: &Shell, query: &str, hits: Vec<Hit>) {
        self.busy.set(false);
        ui::clear(&self.content);
        if hits.is_empty() {
            self.content
                .append(&ui::empty(&format!("No tabs contain “{query}”")));
            self.count.set_text("0 matches");
            return;
        }
        self.count
            .set_text(&format!("{} tab{}", hits.len(), if hits.len() == 1 { "" } else { "s" }));
        for hit in hits {
            let row = gtk::Box::new(gtk::Orientation::Vertical, 2);
            row.add_css_class("panel-row");
            row.set_margin_start(8);
            row.set_margin_end(8);
            row.set_margin_top(6);
            row.set_margin_bottom(6);

            let title = gtk::Label::new(Some(&hit.title));
            title.set_xalign(0.0);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title.add_css_class("heading");
            row.append(&title);

            let url = gtk::Label::new(Some(&hit.url));
            url.set_xalign(0.0);
            url.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            url.add_css_class("dim-label");
            row.append(&url);

            let sn = gtk::Label::new(Some(&format!("…{}…", hit.snippet)));
            sn.set_xalign(0.0);
            sn.set_wrap(true);
            sn.set_max_width_chars(40);
            sn.add_css_class("caption");
            row.append(&sn);

            let btn = gtk::Button::new();
            btn.set_child(Some(&row));
            btn.add_css_class("flat");
            btn.set_halign(gtk::Align::Fill);
            let weak = shell.downgrade();
            let id = hit.tab_id.clone();
            let needle = hit.snippet.chars().take(40).collect::<String>();
            btn.connect_clicked(move |_| {
                let Some(s) = weak.upgrade() else { return };
                s.select(&id);
                panels::close(&s);
                if let Some(page) = s.ensure_page(&id) {
                    let js = format!(
                        r#"( () => {{
                            const sel = window.getSelection();
                            const range = document.createRange();
                            const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
                            const needle = {};
                            let node;
                            while (node = walker.nextNode()) {{
                                const i = (node.textContent || '').toLowerCase().indexOf(needle.toLowerCase());
                                if (i >= 0) {{
                                    range.setStart(node, i);
                                    range.setEnd(node, Math.min(node.textContent.length, i + needle.length));
                                    sel.removeAllRanges();
                                    sel.addRange(range);
                                    node.parentElement && node.parentElement.scrollIntoView({{block:'center'}});
                                    break;
                                }}
                            }}
                            return true;
                        }} )()"#,
                        serde_json::to_string(&needle).unwrap_or_else(|_| "\"\"".into())
                    );
                    let page = page.clone();
                    glib::spawn_future_local(async move {
                        let _ = page.eval(&js, &World::Page).await;
                    });
                }
            });
            self.content.append(&btn);
        }
    }
}

#[derive(Clone)]
struct Hit {
    tab_id: TabId,
    title: String,
    url: String,
    snippet: String,
}

fn view_source(shell: &Shell) {
    let Some(id) = shell.active_id() else {
        shell.toast("No active tab");
        return;
    };
    view_source_tab(shell, &id);
}

/// View source for a specific tab (tab chrome menu: View Tab Source).
pub fn view_source_tab(shell: &Shell, id: &TabId) {
    if !asx_safety::feature_on(shell, keys::FEATURE_VIEW_SOURCE) {
        return;
    }
    shell.select(id);
    let Some(page) = shell.ensure_page(id) else {
        shell.toast("Page not ready");
        return;
    };
    let url = shell
        .browser()
        .tab(id)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    let title = shell
        .browser()
        .tab(id)
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "page".into());
    let weak = shell.downgrade();
    let page = page.clone();
    glib::spawn_future_local(async move {
        let js = "document.documentElement ? document.documentElement.outerHTML : ''";
        let html = match page.eval(js, &World::Page).await {
            Ok(v) => v.as_str().unwrap_or("").to_string(),
            Err(e) => format!("<!-- view-source failed: {e} -->\n<!-- url: {url} -->"),
        };
        let Some(s) = weak.upgrade() else { return };
        let body = view_source_display_body(&html, &url);
        show_text_dialog(&s, &format!("Source: {title}"), &body);
    });
}

/// True when `outerHTML` is empty or only an empty document shell (no real markup).
pub(crate) fn is_empty_source_document(html: &str) -> bool {
    let compact: String = html.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return true;
    }
    let lower = compact.to_ascii_lowercase();
    // Drop an optional doctype so empty shells still match.
    let body = lower
        .strip_prefix("<!doctypehtml>")
        .unwrap_or(lower.as_str());
    matches!(
        body,
        "<html></html>"
            | "<html><head></head></html>"
            | "<html><body></body></html>"
            | "<html><head></head><body></body></html>"
            | "<html><head></head><body></html>"
    )
}

/// Body shown in the View Source dialog: real markup, or a clear failure message.
pub(crate) fn view_source_display_body(html: &str, url: &str) -> String {
    if is_empty_source_document(html) {
        let mut msg = String::from(
            "The page source could not be retrieved.\n\n\
             The document returned an empty shell with no content.",
        );
        if !url.is_empty() {
            msg.push_str("\n\nURL: ");
            msg.push_str(url);
        }
        msg
    } else {
        html.to_string()
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ExportFmt {
    Html,
    Mhtml,
    Pdf,
    Md,
    Txt,
}

impl ExportFmt {
    fn ext(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Mhtml => "mhtml",
            Self::Pdf => "pdf",
            Self::Md => "md",
            Self::Txt => "txt",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Html => "HTML",
            Self::Mhtml => "MHTML",
            Self::Pdf => "PDF",
            Self::Md => "MD",
            Self::Txt => "TXT",
        }
    }
}

/// Download Tab — save the active page as HTML / MHTML / PDF / MD / TXT.
pub(crate) fn export_active(shell: &Shell, fmt: ExportFmt) {
    let Some(id) = shell.active_id() else {
        shell.toast("No active tab");
        return;
    };
    let Some(page) = shell.ensure_page(&id) else {
        shell.toast("Page not ready");
        return;
    };
    let title = shell
        .browser()
        .tab(&id)
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "page".into());
    let ext = fmt.ext();
    let label = fmt.label();
    let weak = shell.downgrade();
    let page = page.clone();
    let safe_name: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(40)
        .collect();

    // File chooser first; then write by format.
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(label));
    filter.add_suffix(ext);
    let dialog = gtk::FileDialog::builder()
        .title(format!("Download Tab as {label}"))
        .initial_name(format!("{safe_name}.{ext}"))
        .default_filter(&filter)
        .build();
    let folder = shell.downloads().folder(shell);
    let _ = std::fs::create_dir_all(&folder);
    dialog.set_initial_folder(Some(&gtk::gio::File::for_path(&folder)));
    let win = shell.window().clone();
    dialog.save(Some(&win), None::<&gtk::gio::Cancellable>, move |result| {
        let Some(s) = weak.upgrade() else { return };
        let Ok(file) = result else { return };
        let path = file.path().unwrap_or_else(|| folder.join(format!("{safe_name}.{ext}")));
        match fmt {
            ExportFmt::Html | ExportFmt::Txt | ExportFmt::Md => {
                let js = match fmt {
                    ExportFmt::Html => "document.documentElement.outerHTML",
                    ExportFmt::Txt => "document.body ? document.body.innerText : ''",
                    ExportFmt::Md => MD_CONVERTER,
                    _ => unreachable!(),
                };
                let weak = s.downgrade();
                let page = page.clone();
                glib::spawn_future_local(async move {
                    let body = match page.eval(js, &World::Page).await {
                        Ok(v) => v.as_str().unwrap_or("").to_string(),
                        Err(e) => {
                            if let Some(s) = weak.upgrade() {
                                s.toast(&format!("Download failed: {e}"));
                            }
                            return;
                        }
                    };
                    let Some(s) = weak.upgrade() else { return };
                    match std::fs::write(&path, body) {
                        Ok(()) => s.toast(&format!("Saved: {}", path.display())),
                        Err(e) => s.toast(&format!("Write failed: {e}")),
                    }
                });
            }
            ExportFmt::Mhtml => save_mhtml(&s, &page, &path),
            ExportFmt::Pdf => save_pdf(&s, &page, &path),
        }
    });
}

fn save_mhtml(shell: &Shell, page: &copper_engine_webkitgtk::WebKitPage, path: &std::path::Path) {
    use webkit6::prelude::*;
    let widget = page.widget();
    let Some(view) = widget.downcast_ref::<webkit6::WebView>() else {
        shell.toast("Page not ready");
        return;
    };
    let file = gtk::gio::File::for_path(path);
    let weak = shell.downgrade();
    let path_disp = path.display().to_string();
    view.save_to_file(&file, webkit6::SaveMode::Mhtml, gtk::gio::Cancellable::NONE, move |r| {
        let Some(s) = weak.upgrade() else { return };
        match r {
            Ok(()) => s.toast(&format!("Saved: {path_disp}")),
            Err(e) => s.toast(&format!("MHTML failed: {e}")),
        }
    });
}

fn save_pdf(shell: &Shell, page: &copper_engine_webkitgtk::WebKitPage, path: &std::path::Path) {
    use webkit6::prelude::*;
    let widget = page.widget();
    let Some(view) = widget.downcast_ref::<webkit6::WebView>() else {
        shell.toast("Page not ready");
        return;
    };
    let op = webkit6::PrintOperation::new(view);
    let settings = gtk::PrintSettings::new();
    settings.set(gtk::PRINT_SETTINGS_PRINTER, Some("Print to File"));
    settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
    let uri = gtk::glib::filename_to_uri(path, None)
        .unwrap_or_else(|_| glib::GString::from(format!("file://{}", path.display())));
    settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(uri.as_str()));
    op.set_print_settings(&settings);
    let weak = shell.downgrade();
    let path_disp = path.display().to_string();
    op.connect_finished(move |_| {
        if let Some(s) = weak.upgrade() {
            s.toast(&format!("Saved: {path_disp}"));
        }
    });
    let weak = shell.downgrade();
    op.connect_failed(move |_, err| {
        if let Some(s) = weak.upgrade() {
            s.toast(&format!("PDF failed: {err}"));
        }
    });
    op.print();
}

fn show_text_dialog(shell: &Shell, title: &str, body: &str) {
    crate::features::asx_text_panel::show(shell, title, "Page export", body);
}

const MD_CONVERTER: &str = r#"( () => {
  const el = document.body;
  if (!el) return '';
  function walk(node) {
    if (node.nodeType === 3) return node.textContent;
    if (node.nodeType !== 1) return '';
    const tag = node.tagName.toLowerCase();
    const inner = [...node.childNodes].map(walk).join('');
    switch (tag) {
      case 'h1': return '# ' + inner + '\n';
      case 'h2': return '## ' + inner + '\n';
      case 'h3': return '### ' + inner + '\n';
      case 'p': return inner + '\n\n';
      case 'a': return '[' + inner + '](' + (node.href || '') + ')';
      case 'img': return '![' + (node.alt || '') + '](' + (node.src || '') + ')';
      case 'code': return '`' + inner + '`';
      case 'pre': return '```\n' + inner + '\n```\n';
      case 'li': return '- ' + inner + '\n';
      case 'ul': case 'ol': return inner + '\n';
      case 'br': return '\n';
      default: return inner;
    }
  }
  return walk(el);
} )()"#;

#[cfg(test)]
mod tests {
    use super::{is_empty_source_document, view_source_display_body};

    #[test]
    fn empty_shell_html_is_detected() {
        assert!(is_empty_source_document(
            "<html><head></head><body></body></html>"
        ));
        assert!(is_empty_source_document(
            "  <html>\n  <head></head>\n  <body></body>\n</html>  "
        ));
        assert!(is_empty_source_document(
            "<!DOCTYPE html><html><head></head><body></body></html>"
        ));
        assert!(is_empty_source_document(""));
        assert!(is_empty_source_document("   \n\t  "));
    }

    #[test]
    fn real_markup_is_not_empty() {
        assert!(!is_empty_source_document(
            "<html><head></head><body><p>hi</p></body></html>"
        ));
        assert!(!is_empty_source_document(
            "<html><head><title>x</title></head><body></body></html>"
        ));
    }

    #[test]
    fn empty_shell_shows_retrieval_message_not_shell() {
        let body = view_source_display_body(
            "<html><head></head><body></body></html>",
            "https://example.test/",
        );
        assert!(body.contains("could not be retrieved"));
        assert!(!body.contains("<html><head></head><body></body></html>"));
        assert!(body.contains("https://example.test/"));
    }

    #[test]
    fn real_source_is_passed_through() {
        let html = "<html><body><h1>ok</h1></body></html>";
        assert_eq!(view_source_display_body(html, "https://x"), html);
    }
}
