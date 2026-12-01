//! Downloads: folder from Settings' `downloads` (default `~/Downloads`);
//! ask-every-time via `downloads.ask` (default **true**, Feature 25). Engine
//! events feed one [`copper_core::downloads::Downloads`] model — this
//! session's live rows on top of `downloads.json`.
//!
//! The Downloads panel (`Ctrl+Shift+Y`, `copper-app`'s `features::panels`)
//! reads the model and hears about every change through
//! [`Downloads::watch`]; raw engine events are still offered to
//! [`Downloads::subscribe`]rs.
//!
//! Feature 25b: on network/5xx failure, auto-retry up to 3 times (2/4/8 s).
//! WebKitDownload has no Range resume API — retries restart from scratch
//! (partial file removed). 4xx and user cancel never retry.

use crate::main_loop::MainLoop;
use crate::shell::Shell;
use crate::shell::host_of;
use crate::shell::pages::profile_key;
use crate::view::ShellView;
use crate::{Platform, ProfileOf};
use copper_core::downloads::{
    DownloadId as RowId, DownloadState as RowState, Downloads as Model, Keep,
};
use copper_engine::{DownloadEvent, DownloadId, DownloadState, Engine, Profile, ProfileId};
use std::cell::{Cell, Ref, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

type Listener = Rc<dyn Fn(&str, &DownloadEvent)>;
type Watcher = Rc<dyn Fn()>;

/// The engine side of one row: which download, in which profile, from where.
/// Kept while the row can still act (cancel while running, retry when failed).
struct Entry<P: Platform> {
    row: RowId,
    engine: DownloadId,
    profile: ProfileOf<P>,
    url: String,
    from: String,
    path: Option<PathBuf>,
    /// Auto-retry attempts so far (Feature 25b; max 3).
    attempt: u8,
    supports_range: bool,
    /// User cancelled while awaiting path or mid-flight — no auto-retry.
    user_cancel: bool,
}

const MAX_AUTO_RETRIES: u8 = 3;

/// Every profile's downloads, as one list.
pub struct Downloads<P: Platform> {
    /// Profiles listened to, by [`profile_key`].
    watched: RefCell<HashMap<String, (ProfileId, bool)>>,
    listeners: RefCell<Vec<Listener>>,
    watchers: RefCell<Vec<Watcher>>,
    model: RefCell<Model>,
    loaded: Cell<bool>,
    entries: RefCell<Vec<Entry<P>>>,
    /// The folder chosen this session (Settings › General), if changed.
    dir: RefCell<Option<PathBuf>>,
}

impl<P: Platform> Default for Downloads<P> {
    fn default() -> Self {
        Downloads {
            watched: RefCell::default(),
            listeners: RefCell::default(),
            watchers: RefCell::default(),
            model: RefCell::default(),
            loaded: Cell::default(),
            entries: RefCell::default(),
            dir: RefCell::default(),
        }
    }
}

impl<P: Platform> Downloads<P> {
    /// Hear every raw download event from now on: `(profile key, event)`.
    pub fn subscribe(&self, f: impl Fn(&str, &DownloadEvent) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }

    /// Hear that the list changed (a row came, moved on, or went).
    pub fn watch(&self, f: impl Fn() + 'static) {
        self.watchers.borrow_mut().push(Rc::new(f));
    }

    /// The list: this session's rows ([`Model::live`]) and the files kept
    /// from before ([`Model::kept`]). Never hold it across a call back in.
    pub fn model(&self, shell: &Shell<P>) -> Ref<'_, Model> {
        self.ensure_loaded(shell);
        self.model.borrow()
    }

    /// Read `downloads.json` once.
    fn ensure_loaded(&self, shell: &Shell<P>) {
        if self.loaded.replace(true) {
            return;
        }
        match shell.store().load::<Vec<Keep>>() {
            Ok(l) => {
                let live = std::mem::take(&mut *self.model.borrow_mut());
                let mut model = Model::new(l.value);
                // Rows that arrived before the file was read (none in practice).
                for d in live.live().iter().rev() {
                    let id = model.start(&d.name, &d.source_url, d.total);
                    if let Some(p) = &d.path {
                        model.set_destination(id, p, None);
                    }
                }
                *self.model.borrow_mut() = model;
            }
            Err(e) => tracing::warn!(error = %e, "downloads.json"),
        }
    }

    /// Where new downloads go.
    pub fn folder(&self, shell: &Shell<P>) -> PathBuf {
        self.dir
            .borrow()
            .clone()
            .unwrap_or_else(|| shell.engine().paths().downloads_dir.clone())
    }

    /// Save to `dir` from now on, in every profile.
    pub fn set_folder(&self, shell: &Shell<P>, dir: &Path) {
        self.dir.replace(Some(dir.to_path_buf()));
        let profiles: Vec<(ProfileId, bool)> = self.watched.borrow().values().cloned().collect();
        for (id, ephemeral) in profiles {
            if let Ok(p) = shell.engine().profile(&id, ephemeral) {
                p.set_download_dir(dir.to_path_buf());
            }
        }
    }

    /// Sync ask-every-time into every watched profile (and remember for attach).
    pub fn set_ask(&self, shell: &Shell<P>, ask: bool) {
        let profiles: Vec<(ProfileId, bool)> = self.watched.borrow().values().cloned().collect();
        for (id, ephemeral) in profiles {
            if let Ok(p) = shell.engine().profile(&id, ephemeral) {
                p.set_download_ask(ask);
            }
        }
    }

    /// Start listening to `profile`'s downloads (idempotent).
    pub fn attach(&self, shell: &Shell<P>, profile: &ProfileOf<P>) {
        self.ensure_loaded(shell);
        let key = profile_key(profile);
        if self.watched.borrow().contains_key(&key) {
            return;
        }
        self.watched
            .borrow_mut()
            .insert(key.clone(), (profile.id().clone(), profile.is_ephemeral()));
        if let Some(dir) = self.dir.borrow().clone() {
            profile.set_download_dir(dir);
        }
        profile.set_download_ask(shell.settings().downloads_ask());
        let mut stream = profile.downloads();
        let weak = shell.downgrade();
        P::Loop::spawn_local(async move {
            while let Some(ev) = stream.next().await {
                let Some(shell) = weak.upgrade() else { break };
                shell.downloads().dispatch(&shell, &key, &ev);
            }
            if let Some(shell) = weak.upgrade() {
                shell.downloads().watched.borrow_mut().remove(&key);
            }
        });
    }

    fn dispatch(&self, shell: &Shell<P>, key: &str, ev: &DownloadEvent) {
        let listeners: Vec<Listener> = self.listeners.borrow().clone();
        for l in &listeners {
            l(key, ev);
        }
        self.apply(shell, key, ev);
        self.changed();
    }

    fn row_of(&self, engine: DownloadId) -> Option<RowId> {
        self.entries
            .borrow()
            .iter()
            .find(|e| e.engine == engine)
            .map(|e| e.row)
    }

    fn apply(&self, shell: &Shell<P>, key: &str, ev: &DownloadEvent) {
        match &ev.state {
            DownloadState::Started { url } => {
                if self.row_of(ev.id).is_some() {
                    return;
                }
                let url = url.clone().unwrap_or_default();
                let Some(profile) = self.profile_for(shell, key) else {
                    return;
                };
                // Auto-retry: reuse the Retrying row for the same URL.
                let retry_row = self.model.borrow().live().iter().find_map(|d| {
                    if d.source_url == url && matches!(d.state, RowState::Retrying { .. }) {
                        Some(d.id)
                    } else {
                        None
                    }
                });
                if let Some(row) = retry_row {
                    if let Some(e) = self
                        .entries
                        .borrow_mut()
                        .iter_mut()
                        .find(|e| e.row == row)
                    {
                        e.engine = ev.id;
                        e.profile = profile;
                        e.path = None;
                        e.url = url;
                    }
                    self.model.borrow_mut().mark_active(row);
                    return;
                }
                let row = self
                    .model
                    .borrow_mut()
                    .start(&name_from_url(&url), &url, None);
                self.entries.borrow_mut().push(Entry {
                    row,
                    engine: ev.id,
                    profile,
                    from: host_of(&url),
                    url,
                    path: None,
                    attempt: 0,
                    supports_range: false,
                    user_cancel: false,
                });
            }
            DownloadState::AwaitingDestination {
                suggested_filename,
                url,
            } => {
                let Some(row) = self.row_of(ev.id) else {
                    return;
                };
                if let Some(u) = url.as_ref().filter(|u| !u.is_empty())
                    && let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row)
                {
                    e.url = u.clone();
                    e.from = host_of(u);
                }
                let suggested = suggested_filename
                    .clone()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| {
                        self.model
                            .borrow()
                            .get(row)
                            .map(|d| d.name.clone())
                            .unwrap_or_else(|| "download".into())
                    });
                {
                    let mut m = self.model.borrow_mut();
                    m.set_destination(row, "", Some(&suggested));
                    m.awaiting_path(row);
                }
                self.changed();
                let folder = self.folder(shell);
                let engine_id = ev.id;
                let weak = shell.downgrade();
                shell.view().pick_download_path(
                    shell,
                    &folder,
                    &suggested,
                    Box::new(move |picked| {
                        let Some(shell) = weak.upgrade() else { return };
                        shell.downloads().resolve_destination(&shell, engine_id, picked);
                    }),
                );
            }
            DownloadState::Destination {
                path,
                total,
                supports_range,
                ..
            } => {
                let Some(row) = self.row_of(ev.id) else {
                    return;
                };
                let name = file_name(path);
                {
                    let mut m = self.model.borrow_mut();
                    m.set_destination(row, &path.to_string_lossy(), Some(&name));
                    m.mark_active(row);
                    if total.is_some() {
                        m.progress(row, 0, *total);
                    }
                }
                if let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row) {
                    e.path = Some(path.clone());
                    e.supports_range = *supports_range;
                }
                shell.toast(&format!("Downloading {name}"));
            }
            DownloadState::Progress {
                received, total, ..
            } => {
                if let Some(row) = self.row_of(ev.id) {
                    self.model.borrow_mut().progress(row, *received, *total);
                }
            }
            DownloadState::Finished { path, bytes } => {
                let Some(row) = self.row_of(ev.id) else {
                    return;
                };
                let entry = {
                    let mut entries = self.entries.borrow_mut();
                    let at = entries.iter().position(|e| e.row == row);
                    at.map(|i| entries.remove(i))
                };
                let from = entry.as_ref().map(|e| e.from.clone()).unwrap_or_default();
                let name = file_name(path);
                {
                    let mut m = self.model.borrow_mut();
                    if !path.as_os_str().is_empty() {
                        m.set_destination(row, &path.to_string_lossy(), Some(&name));
                    }
                    let total = m.get(row).and_then(|d| d.total);
                    m.progress(row, *bytes, total.or(Some(*bytes)));
                    m.finish(row, &from);
                }
                self.save(shell);
                if !shell.view().showing_downloads() {
                    shell
                        .view()
                        .toast_download_saved(shell, &name, path);
                }
            }
            DownloadState::Failed {
                error,
                cancelled,
                status_code,
            } => {
                let Some(row) = self.row_of(ev.id) else {
                    return;
                };
                let (
                    path,
                    attempt,
                    url,
                    profile,
                    user_cancel,
                    _supports_range,
                ) = {
                    let entries = self.entries.borrow();
                    let Some(e) = entries.iter().find(|e| e.row == row) else {
                        return;
                    };
                    (
                        e.path.clone(),
                        e.attempt,
                        e.url.clone(),
                        e.profile.clone(),
                        e.user_cancel,
                        e.supports_range,
                    )
                };
                if let Some(p) = &path {
                    remove_partial(p);
                }
                if *cancelled || user_cancel {
                    if *cancelled {
                        shell.toast("Download cancelled.");
                    }
                    self.model.borrow_mut().cancel(row);
                    self.entries.borrow_mut().retain(|e| e.row != row);
                    return;
                }
                // 4xx: no auto-retry.
                if status_code.is_some_and(|c| (400..500).contains(&c))
                    || looks_like_client_error(error)
                {
                    tracing::warn!(%error, ?status_code, "download failed (no retry)");
                    self.model.borrow_mut().fail(row, &sentence(error));
                    if !shell.view().showing_downloads() {
                        let name = self.model.borrow().get(row).map(|d| d.name.clone());
                        shell.toast(&format!(
                            "{} failed",
                            name.unwrap_or_else(|| "A download".into())
                        ));
                    }
                    return;
                }
                let next = attempt.saturating_add(1);
                if next > MAX_AUTO_RETRIES {
                    tracing::warn!(%error, "download failed after retries");
                    self.model.borrow_mut().fail(
                        row,
                        &format!("Failed after {MAX_AUTO_RETRIES} attempts"),
                    );
                    if !shell.view().showing_downloads() {
                        let name = self.model.borrow().get(row).map(|d| d.name.clone());
                        shell.toast(&format!(
                            "{} failed after {MAX_AUTO_RETRIES} attempts",
                            name.unwrap_or_else(|| "A download".into())
                        ));
                    }
                    return;
                }
                if let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row) {
                    e.attempt = next;
                    e.path = None;
                }
                self.model.borrow_mut().retrying(row, next);
                self.changed();
                let delay = Duration::from_secs(2u64.pow(u32::from(next)));
                let weak = shell.downgrade();
                let old_engine = ev.id;
                P::Loop::spawn_local(async move {
                    P::Loop::sleep(delay).await;
                    let Some(shell) = weak.upgrade() else { return };
                    shell
                        .downloads()
                        .auto_retry_continue(&shell, row, old_engine, profile, url);
                });
            }
        }
    }

    fn resolve_destination(
        &self,
        shell: &Shell<P>,
        engine: DownloadId,
        picked: Option<PathBuf>,
    ) {
        let Some(row) = self.row_of(engine) else {
            return;
        };
        let Some(profile) = self
            .entries
            .borrow()
            .iter()
            .find(|e| e.engine == engine)
            .map(|e| e.profile.clone())
        else {
            return;
        };
        match picked {
            Some(path) => {
                if !profile.set_download_destination(engine, path) {
                    shell.toast("Couldn’t start the download");
                    self.model.borrow_mut().cancel(row);
                    self.entries.borrow_mut().retain(|e| e.row != row);
                    self.changed();
                }
            }
            None => {
                if let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row) {
                    e.user_cancel = true;
                }
                profile.cancel_download(engine);
                self.model.borrow_mut().cancel(row);
                self.entries.borrow_mut().retain(|e| e.row != row);
                shell.toast("Download cancelled.");
                self.changed();
            }
        }
    }

    fn auto_retry_continue(
        &self,
        shell: &Shell<P>,
        row: RowId,
        old_engine: DownloadId,
        profile: ProfileOf<P>,
        url: String,
    ) {
        let still = self.entries.borrow().iter().any(|e| {
            e.row == row
                && e.engine == old_engine
                && !e.user_cancel
                && matches!(
                    self.model.borrow().get(e.row).map(|d| &d.state),
                    Some(RowState::Retrying { .. })
                )
        });
        if !still {
            return;
        }
        // Keep the row; Started will retarget `engine` onto this entry.
        match profile.download(&url) {
            Ok(_) => {}
            Err(e) => {
                tracing::warn!(error = %e, "auto-retry");
                self.model
                    .borrow_mut()
                    .fail(row, &format!("Failed after {MAX_AUTO_RETRIES} attempts"));
                shell.toast("Couldn’t retry the download");
                self.changed();
            }
        }
    }

    /// Save Link/Image As… — always show the chooser (ignores ask setting).
    pub fn start_save_as(&self, shell: &Shell<P>, url: &str) -> bool {
        self.force_ask_on_active(shell);
        self.start(shell, url)
    }

    fn force_ask_on_active(&self, shell: &Shell<P>) {
        let profiles: Vec<(ProfileId, bool)> = self.watched.borrow().values().cloned().collect();
        for (id, ephemeral) in profiles {
            if let Ok(p) = shell.engine().profile(&id, ephemeral) {
                p.force_ask_next_download();
            }
        }
    }

    /// The profile a key names, alive while one of its pages is.
    fn profile_for(&self, shell: &Shell<P>, key: &str) -> Option<ProfileOf<P>> {
        let (id, ephemeral) = self.watched.borrow().get(key).cloned()?;
        shell.engine().profile(&id, ephemeral).ok()
    }

    fn changed(&self) {
        let watchers: Vec<Watcher> = self.watchers.borrow().clone();
        for w in &watchers {
            w();
        }
    }

    fn save(&self, shell: &Shell<P>) {
        let kept = self.model.borrow().kept().to_vec();
        shell.saver().schedule(kept);
    }

    /// Start downloading `url` in the selected tab's profile (or the
    /// default one).
    pub fn start(&self, shell: &Shell<P>, url: &str) -> bool {
        use copper_engine::PageView;
        let started = match shell.active_page() {
            Some(page) => page.download(url),
            None => match shell
                .engine()
                .profile(&crate::shell::pages::profile_id(None), false)
            {
                Ok(p) => {
                    self.attach(shell, &p);
                    p.download(url)
                }
                Err(e) => Err(e),
            },
        };
        if let Err(e) = &started {
            tracing::warn!(error = %e, "download");
        }
        started.is_ok()
    }

    /// × on a running row: stop it (its partial file goes with it).
    pub fn cancel(&self, row: RowId) {
        if let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row) {
            e.user_cancel = true;
        }
        let target = self
            .entries
            .borrow()
            .iter()
            .find(|e| e.row == row)
            .map(|e| (e.profile.clone(), e.engine));
        if let Some((profile, engine)) = target
            && !profile.cancel_download(engine)
        {
            // Already over on the engine side: just drop the row.
            self.model.borrow_mut().cancel(row);
            self.entries.borrow_mut().retain(|e| e.row != row);
            self.changed();
        }
    }

    /// Retry on a failed row: start over from the original address; the
    /// failed row is reused (attempt counter reset).
    pub fn retry(&self, shell: &Shell<P>, row: RowId) -> bool {
        let failed = matches!(
            self.model.borrow().get(row).map(|d| &d.state),
            Some(RowState::Failed { .. })
        );
        if !failed {
            return false;
        }
        let Some((profile, url)) = self
            .entries
            .borrow()
            .iter()
            .find(|e| e.row == row)
            .map(|e| (e.profile.clone(), e.url.clone()))
        else {
            return false;
        };
        if let Some(e) = self.entries.borrow_mut().iter_mut().find(|e| e.row == row) {
            e.attempt = 0;
            e.user_cancel = false;
            e.path = None;
        }
        self.model.borrow_mut().retrying(row, 1);
        match profile.download(&url) {
            Ok(_) => {
                // Started will retarget engine onto this row.
                self.changed();
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "retry");
                self.model.borrow_mut().fail(row, "Couldn’t start it again");
                shell.toast("Couldn’t start it again");
                false
            }
        }
    }

    /// Discard a failed row and its partial file.
    pub fn discard(&self, row: RowId) {
        let path = self
            .entries
            .borrow()
            .iter()
            .find(|e| e.row == row)
            .and_then(|e| e.path.clone());
        if let Some(p) = path {
            remove_partial(&p);
        }
        self.model.borrow_mut().cancel(row);
        self.entries.borrow_mut().retain(|e| e.row != row);
        self.changed();
    }

    /// × on a finished or failed row: off the list (never the file).
    pub fn remove(&self, row: RowId) {
        self.model.borrow_mut().cancel(row);
        self.entries.borrow_mut().retain(|e| e.row != row);
        self.changed();
    }

    /// × on a file kept from before: off the list (never the file).
    pub fn forget(&self, shell: &Shell<P>, path: &str) {
        self.model.borrow_mut().forget(path);
        self.save(shell);
        self.changed();
    }

    /// **Clear list**: finished and failed rows and the kept files go from
    /// the list; running downloads stay; no file is touched.
    pub fn clear(&self, shell: &Shell<P>) {
        {
            let mut m = self.model.borrow_mut();
            m.clear_finished();
            m.forget_all();
        }
        let live: Vec<RowId> = self.model.borrow().live().iter().map(|d| d.id).collect();
        self.entries.borrow_mut().retain(|e| live.contains(&e.row));
        self.save(shell);
        self.changed();
    }

    /// The panel was opened: nothing is unseen any more.
    pub fn seen(&self) {
        if self.model.borrow().live().iter().any(|d| d.unseen) {
            self.model.borrow_mut().mark_seen();
        }
    }
}

/// The last path segment of an address, or `download`.
fn name_from_url(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| {
            u.path_segments()
                .and_then(|mut s| s.next_back().map(str::to_string))
        })
        .filter(|s| !s.is_empty())
        .map(|s| {
            url::form_urlencoded::parse(format!("x={s}").as_bytes())
                .next()
                .map(|(_, v)| v.to_string())
                .unwrap_or(s)
        })
        .unwrap_or_else(|| "download".into())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".into())
}

fn folder_name(dir: &Path) -> String {
    file_name(dir)
}

fn looks_like_client_error(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    e.contains("404")
        || e.contains("403")
        || e.contains("401")
        || e.contains("not found")
        || e.contains("forbidden")
        || e.contains("unauthorized")
}

/// The partial file a failed download leaves (WebKit's intermediate file,
/// or the destination itself).
fn remove_partial(path: &Path) {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".wkdownload");
    for p in [PathBuf::from(tmp), path.to_path_buf()] {
        if p.is_file() {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// WebKit's error text as one sentence.
fn sentence(error: &str) -> String {
    let e = error.trim().trim_end_matches('.');
    if e.is_empty() {
        return "It stopped".into();
    }
    let mut c = e.chars();
    let first = c
        .next()
        .map(|f| f.to_uppercase().collect::<String>())
        .unwrap_or_default();
    format!("{first}{}", c.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_addresses() {
        assert_eq!(name_from_url("http://127.0.0.1:8766/big?mb=20"), "big");
        assert_eq!(name_from_url("https://x.test/a%20b.pdf"), "a b.pdf");
        assert_eq!(name_from_url("https://x.test/"), "download");
        assert_eq!(name_from_url("nonsense"), "download");
    }

    #[test]
    fn partial_files_go() {
        let dir = std::env::temp_dir().join(format!("copper-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.bin");
        std::fs::write(&p, b"x").unwrap();
        std::fs::write(dir.join("a.bin.wkdownload"), b"x").unwrap();
        remove_partial(&p);
        assert!(!p.exists());
        assert!(!dir.join("a.bin.wkdownload").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
