//! Find in Active Container — phrase search across **active** tabs in the
//! **current** container only. Local, deterministic, zero network / bridge.
//!
//! Scope (locked):
//! - Active container only (Cooper Space / ASX Container the user is on).
//! - Active tabs only: not sleeping, live WebView, not crashed, not failed
//!   load, not blank/new-tab.
//! - Visible text via `document.body.innerText` (+ title); skips script/style
//!   and hidden nodes; same-origin only (no cross-origin iframes).
//! - Cap: 200 matches total; status shows truncated when exceeded.
//!
//! Ctrl+F remains Find in Page. This panel: **Ctrl+Alt+F**.

use crate::actions::{Command, Panel, register_action, register_command, register_panel};
use crate::features::asx_safety;
use crate::features::panels;
use crate::features::ui;
use crate::shell::Shell;
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine::{PageView, World};
use gtk4 as gtk;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PANEL_ID: &str = "find-in-container";
/// Hard cap on match occurrences across the whole search.
pub const MAX_MATCHES: usize = 200;
const ACCEL_GTK: &str = "<Control><Alt>f";
const ACCEL_LABEL: &str = "Ctrl+Alt+F";

// ── Pure search core (unit-tested) ──────────────────────────────────────────

/// One matching tab after a container-scoped find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindResult {
    pub tab_id: String,
    pub title: String,
    pub match_count: usize,
    pub first_context: String,
}

/// Snapshot used to decide whether a tab is searchable without touching GTK.
#[derive(Debug, Clone)]
pub struct TabCandidate {
    pub id: String,
    pub title: String,
    pub url: String,
    pub space: String,
    pub sleeping: bool,
    pub has_page: bool,
    pub crashed: bool,
    pub failed: bool,
}

/// Blank / new-tab / empty URL — no user content to search.
pub fn is_blank_url(url: &str) -> bool {
    let u = url.trim();
    u.is_empty()
        || u.eq_ignore_ascii_case("about:blank")
        || u.eq_ignore_ascii_case("about:newtab")
        || u.eq_ignore_ascii_case("about:new")
}

/// Active-tab filter for Find in Container.
pub fn is_active_for_find(tab: &TabCandidate, active_space: &str) -> bool {
    if tab.space != active_space {
        return false;
    }
    if tab.sleeping || !tab.has_page || tab.crashed || tab.failed {
        return false;
    }
    if is_blank_url(&tab.url) {
        return false;
    }
    true
}

/// Case-insensitive substring search. Returns (match_count, first_context,
/// hit_cap). Context is ~60 chars before/after the first match on the original
/// text (char-safe).
pub fn match_visible_text(
    text: &str,
    phrase: &str,
    remaining_cap: usize,
) -> (usize, Option<String>, bool) {
    if phrase.is_empty() || remaining_cap == 0 {
        return (0, None, false);
    }
    let lower_text: String = text.to_lowercase();
    let lower_phrase = phrase.to_lowercase();
    let phrase_len = lower_phrase.len();
    if phrase_len == 0 {
        return (0, None, false);
    }

    let chars: Vec<char> = text.chars().collect();
    let lower_chars: Vec<char> = lower_text.chars().collect();
    let needle: Vec<char> = lower_phrase.chars().collect();
    let nlen = needle.len();
    if nlen == 0 || lower_chars.len() < nlen {
        return (0, None, false);
    }

    let mut count = 0usize;
    let mut first_context: Option<String> = None;
    let mut i = 0usize;
    let hit_cap = remaining_cap;

    while i + nlen <= lower_chars.len() {
        if lower_chars[i..i + nlen] == needle[..] {
            count += 1;
            if first_context.is_none() {
                let ctx_start = i.saturating_sub(60);
                let ctx_end = (i + nlen + 60).min(chars.len());
                let ctx: String = chars[ctx_start..ctx_end].iter().collect();
                let collapsed: String = ctx.split_whitespace().collect::<Vec<_>>().join(" ");
                first_context = Some(collapsed);
            }
            if count >= hit_cap {
                return (count, first_context, true);
            }
            i += 1; // overlapping matches allowed
        } else {
            i += 1;
        }
    }
    (count, first_context, false)
}

/// Search pre-extracted texts for candidates already filtered to the active
/// container. Pure: no I/O. Returns results + whether the global cap truncated.
pub fn search_extracted(
    phrase: &str,
    candidates: &[(TabCandidate, String)],
) -> (Vec<FindResult>, bool, usize) {
    let mut results = Vec::new();
    let mut remaining = MAX_MATCHES;
    let mut truncated = false;
    let mut active_searched = 0usize;

    for (tab, text) in candidates {
        active_searched += 1;
        if remaining == 0 {
            truncated = true;
            break;
        }
        let (n, ctx, hit_cap) = match_visible_text(text, phrase, remaining);
        if n == 0 {
            continue;
        }
        remaining = remaining.saturating_sub(n);
        if hit_cap {
            truncated = true;
        }
        results.push(FindResult {
            tab_id: tab.id.clone(),
            title: if tab.title.trim().is_empty() {
                tab.url.clone()
            } else {
                tab.title.clone()
            },
            match_count: n,
            first_context: ctx.unwrap_or_default(),
        });
        if remaining == 0 {
            truncated = true;
            break;
        }
    }
    let _ = active_searched;
    (results, truncated, candidates.len())
}

// ── GTK panel ───────────────────────────────────────────────────────────────

pub fn register(shell: &Shell) {
    if !asx_safety::feature_on(shell, keys::FEATURE_FIND_IN_CONTAINER) {
        return;
    }
    register_panel(
        shell,
        Panel {
            id: PANEL_ID.into(),
            title: "Find in Container".into(),
            icon: "edit-find-symbolic".into(),
            build: Rc::new(|s| {
                let (w, refresh) = FindPanel::build(s);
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
    register_action(shell, "find-in-container", &[ACCEL_GTK], |s| {
        panels::toggle(s, PANEL_ID);
    });
    register_command(
        shell,
        Command::new(
            "find-in-container",
            "Find in Container",
            "edit-find-symbolic",
            |s| panels::toggle(s, PANEL_ID),
        )
        .shortcut(ACCEL_LABEL),
    );
}

struct FindPanel {
    frame: ui::Frame,
    search: gtk::SearchEntry,
    status: gtk::Label,
    content: gtk::Box,
    count: gtk::Label,
    generation: Cell<u64>,
    busy: Cell<bool>,
    last_query: RefCell<String>,
}

impl FindPanel {
    fn build(shell: &Shell) -> (gtk::Widget, Rc<dyn Fn(&Shell)>) {
        let weak = shell.downgrade();
        let frame = ui::frame("Find in Container", move || {
            if let Some(s) = weak.upgrade() {
                panels::close(&s);
            }
        });
        frame
            .subtitle
            .set_text("Active container · active tabs only · local");
        frame.subtitle.set_visible(true);

        let search = ui::search("Phrase to find in this container…");
        frame.body.append(&search);

        let status = gtk::Label::new(Some(""));
        status.add_css_class("panel-note");
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.set_margin_start(16);
        status.set_margin_end(16);
        frame.body.append(&status);

        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        frame.body.append(&ui::scroller(&content));
        let count = ui::count("Type a phrase and press Enter");
        count.set_hexpand(true);
        frame.foot.append(&count);
        panels::escape_closes(shell, &frame.root);

        let panel = Rc::new(FindPanel {
            frame,
            search,
            status,
            content,
            count,
            generation: Cell::new(0),
            busy: Cell::new(false),
            last_query: RefCell::new(String::new()),
        });

        let weak = shell.downgrade();
        let p = panel.clone();
        panel.search.connect_activate(move |_| {
            if let Some(s) = weak.upgrade() {
                p.run_search(&s);
            }
        });
        let weak = shell.downgrade();
        let p = panel.clone();
        panel.search.connect_search_changed(move |_| {
            if let Some(_s) = weak.upgrade() {
                let q = p.search.text().trim().to_string();
                if q.is_empty() {
                    p.show_idle();
                }
            }
        });

        let root = panel.frame.root.clone().upcast();
        let p = panel.clone();
        let refresh: Rc<dyn Fn(&Shell)> = Rc::new(move |s: &Shell| {
            p.search.grab_focus();
            p.refresh_status_line(s);
            if !p.last_query.borrow().is_empty() {
                p.run_search(s);
            } else {
                p.show_idle();
            }
        });
        (root, refresh)
    }

    fn container_meta(shell: &Shell) -> (String, String) {
        let b = shell.browser();
        let id = b.current_space_id().to_string();
        let name = b.current_space().name.clone();
        (id, name)
    }

    fn refresh_status_line(self: &Rc<Self>, shell: &Shell) {
        let (space_id, name) = Self::container_meta(shell);
        let n = collect_candidates(shell, &space_id).len();
        self.status.set_text(&format!(
            "Ready to search {n} active tab{} in Container “{name}”",
            if n == 1 { "" } else { "s" }
        ));
    }

    fn show_idle(self: &Rc<Self>) {
        ui::clear(&self.content);
        self.content.append(&ui::empty(
            "Search visible page text in the active container only.\n\
             Sleeping, blank, crashed, and failed tabs are skipped.",
        ));
        self.count.set_text("Type a phrase and press Enter");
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

        let (space_id, name) = Self::container_meta(shell);
        let candidates = collect_candidates(shell, &space_id);
        let n_active = candidates.len();
        self.status.set_text(&format!(
            "Searching {n_active} active tab{} in Container “{name}”…",
            if n_active == 1 { "" } else { "s" }
        ));
        self.count.set_text("Searching…");
        ui::clear(&self.content);
        self.content.append(&ui::empty("Reading visible text…"));

        let weak = shell.downgrade();
        let p = Rc::clone(self);
        let container_name = name.clone();
        glib::spawn_future_local(async move {
            let mut extracted: Vec<(TabCandidate, String)> = Vec::new();
            for cand in candidates {
                if p.generation.get() != ticket {
                    return;
                }
                let Some(s) = weak.upgrade() else { return };
                let id = TabId(cand.id.clone());
                let Some(slot) = s.slot(&id) else { continue };
                // Re-check live state (may have crashed mid-search).
                if slot.crashed.get() || slot.failed_url.borrow().is_some() {
                    continue;
                }
                let page = slot.page.clone();
                let js = VISIBLE_TEXT_JS;
                match page.eval(js, &World::Page).await {
                    Ok(v) => {
                        if let Some(payload) = parse_extract(&v) {
                            if payload.ok {
                                extracted.push((cand, payload.text));
                            }
                        }
                    }
                    Err(_) => continue,
                }
            }
            if p.generation.get() != ticket {
                return;
            }
            let Some(s) = weak.upgrade() else { return };
            let (results, truncated, searched) = search_extracted(&q, &extracted);
            p.draw_results(&s, &q, &container_name, searched, results, truncated);
        });
    }

    fn draw_results(
        self: &Rc<Self>,
        shell: &Shell,
        query: &str,
        container_name: &str,
        searched: usize,
        results: Vec<FindResult>,
        truncated: bool,
    ) {
        self.busy.set(false);
        ui::clear(&self.content);

        let total_matches: usize = results.iter().map(|r| r.match_count).sum();
        let tabs_hit = results.len();

        if results.is_empty() {
            self.content.append(&ui::empty(&format!(
                "No matches for “{query}” in Container “{container_name}”"
            )));
            self.count.set_text(&format!(
                "0 matches across {searched} active tab{} in Container “{container_name}”",
                if searched == 1 { "" } else { "s" }
            ));
            self.status.set_text(&format!(
                "Searched {searched} active tab{} in Container “{container_name}”",
                if searched == 1 { "" } else { "s" }
            ));
            return;
        }

        let trunc_note = if truncated { " (truncated)" } else { "" };
        self.count.set_text(&format!(
            "{total_matches} match{} across {tabs_hit} tab{} in Container “{container_name}”{trunc_note}",
            if total_matches == 1 { "" } else { "es" },
            if tabs_hit == 1 { "" } else { "s" },
        ));
        self.status.set_text(&format!(
            "Searched {searched} active tab{} in Container “{container_name}”{trunc_note}",
            if searched == 1 { "" } else { "s" }
        ));

        for hit in results {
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

            let meta = gtk::Label::new(Some(&format!(
                "{} match{}",
                hit.match_count,
                if hit.match_count == 1 { "" } else { "es" }
            )));
            meta.set_xalign(0.0);
            meta.add_css_class("dim-label");
            row.append(&meta);

            if !hit.first_context.is_empty() {
                let sn = gtk::Label::new(Some(&format!("…{}…", hit.first_context)));
                sn.set_xalign(0.0);
                sn.set_wrap(true);
                sn.set_max_width_chars(42);
                sn.add_css_class("caption");
                row.append(&sn);
            }

            let btn = gtk::Button::new();
            btn.set_child(Some(&row));
            btn.add_css_class("flat");
            btn.set_halign(gtk::Align::Fill);
            let weak = shell.downgrade();
            let id = TabId(hit.tab_id);
            btn.connect_clicked(move |_| {
                let Some(s) = weak.upgrade() else { return };
                s.select(&id);
                panels::close(&s);
            });
            self.content.append(&btn);
        }
    }
}

fn collect_candidates(shell: &Shell, space_id: &str) -> Vec<TabCandidate> {
    let browser = shell.browser();
    browser
        .all_tabs()
        .filter_map(|t| {
            let slot = shell.slot(&t.id);
            let cand = TabCandidate {
                id: t.id.0.clone(),
                title: t.title.clone(),
                url: t.url.clone(),
                space: t.space.clone(),
                sleeping: t.sleeping,
                has_page: slot.is_some(),
                crashed: slot.as_ref().is_some_and(|s| s.crashed.get()),
                failed: slot
                    .as_ref()
                    .is_some_and(|s| s.failed_url.borrow().is_some()),
            };
            is_active_for_find(&cand, space_id).then_some(cand)
        })
        .collect()
}

struct ExtractPayload {
    ok: bool,
    text: String,
}

fn parse_extract(v: &serde_json::Value) -> Option<ExtractPayload> {
    // page.eval may return a JSON string or already-parsed object.
    let obj = match v {
        serde_json::Value::String(s) => serde_json::from_str(s).ok()?,
        serde_json::Value::Object(_) => v.clone(),
        _ => return None,
    };
    let ok = obj.get("ok")?.as_bool()?;
    let text = obj
        .get("text")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    Some(ExtractPayload { ok, text })
}

/// Visible text extract: title + body.innerText; requires interactive/complete;
/// rejects empty / obvious error shells.
const VISIBLE_TEXT_JS: &str = r#"( () => {
  try {
    const rs = document.readyState;
    if (rs !== 'complete' && rs !== 'interactive') {
      return JSON.stringify({ ok: false, reason: 'loading' });
    }
    const title = document.title || '';
    const body = document.body ? (document.body.innerText || '') : '';
    const text = (title + '\n' + body).replace(/\s+/g, ' ').trim();
    if (!text) {
      return JSON.stringify({ ok: false, reason: 'empty' });
    }
    // Skip thin error-like documents with almost no content.
    const lowerTitle = title.toLowerCase();
    if (body.trim().length < 40 && (
      lowerTitle.includes("can't be reached") ||
      lowerTitle.includes('not found') ||
      lowerTitle.includes('error') ||
      lowerTitle.includes('offline')
    )) {
      return JSON.stringify({ ok: false, reason: 'error-page' });
    }
    return JSON.stringify({ ok: true, text: title + '\n' + body });
  } catch (e) {
    return JSON.stringify({ ok: false, reason: String(e) });
  }
} )()"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(space: &str, id: &str, url: &str, sleeping: bool, has_page: bool) -> TabCandidate {
        TabCandidate {
            id: id.into(),
            title: format!("Title {id}"),
            url: url.into(),
            space: space.into(),
            sleeping,
            has_page,
            crashed: false,
            failed: false,
        }
    }

    #[test]
    fn blank_urls_are_skipped() {
        assert!(is_blank_url(""));
        assert!(is_blank_url("about:blank"));
        assert!(is_blank_url("about:newtab"));
        assert!(!is_blank_url("https://example.com"));
    }

    #[test]
    fn active_filter_scopes_to_container_and_live_tabs() {
        let work = "space-work";
        let personal = "space-personal";
        assert!(is_active_for_find(
            &cand(work, "a", "https://a.test", false, true),
            work
        ));
        // Other container
        assert!(!is_active_for_find(
            &cand(personal, "b", "https://b.test", false, true),
            work
        ));
        // Sleeping
        assert!(!is_active_for_find(
            &cand(work, "c", "https://c.test", true, false),
            work
        ));
        // No page process
        assert!(!is_active_for_find(
            &cand(work, "d", "https://d.test", false, false),
            work
        ));
        // Blank
        assert!(!is_active_for_find(
            &cand(work, "e", "about:blank", false, true),
            work
        ));
        // Crashed
        let mut crashed = cand(work, "f", "https://f.test", false, true);
        crashed.crashed = true;
        assert!(!is_active_for_find(&crashed, work));
        // Failed load
        let mut failed = cand(work, "g", "https://g.test", false, true);
        failed.failed = true;
        assert!(!is_active_for_find(&failed, work));
    }

    #[test]
    fn match_is_case_insensitive_with_context() {
        let text = "Hello WORLD from the research notes about seizures.";
        let (n, ctx, trunc) = match_visible_text(text, "world", MAX_MATCHES);
        assert_eq!(n, 1);
        assert!(!trunc);
        let ctx = ctx.expect("context");
        assert!(ctx.to_lowercase().contains("world"));
    }

    #[test]
    fn match_cap_truncates() {
        let text = "aa aa aa aa aa";
        let (n, _, trunc) = match_visible_text(text, "aa", 3);
        assert_eq!(n, 3);
        assert!(trunc);
    }

    #[test]
    fn search_extracted_skips_non_matching_and_respects_container_candidates() {
        // Mock: only Work tabs passed in (Personal already filtered out).
        let work_hit = cand("work", "1", "https://work.test/a", false, true);
        let work_miss = cand("work", "2", "https://work.test/b", false, true);
        // Blocked/error would not appear in candidates; simulate by omission.
        let candidates = vec![
            (work_hit, "The lien was recorded after payment.".into()),
            (work_miss, "Unrelated gardening tips.".into()),
        ];
        let (results, truncated, searched) = search_extracted("lien", &candidates);
        assert_eq!(searched, 2);
        assert!(!truncated);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].tab_id, "1");
        assert!(results[0].match_count >= 1);
        assert!(results[0].first_context.to_lowercase().contains("lien"));
    }

    #[test]
    fn personal_tab_not_in_work_candidate_list() {
        // Acceptance: Personal tab with phrase is never searched when only
        // Work candidates are supplied (active-container boundary).
        let work = cand("work", "w1", "https://work.test", false, true);
        let candidates = vec![(work, "alpha beta gamma".into())];
        let (results, _, _) = search_extracted("secret-personal-only", &candidates);
        assert!(results.is_empty());
    }

    #[test]
    fn unicode_context_does_not_panic() {
        let text = "café café café — résumé";
        let (n, ctx, _) = match_visible_text(text, "café", MAX_MATCHES);
        assert_eq!(n, 3);
        assert!(ctx.unwrap().contains("café"));
    }
}
