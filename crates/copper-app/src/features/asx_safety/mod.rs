//! Phase 1 Safety Net: feature toggles, auto-save / crash recovery, Incognito.
//!
//! Cross-platform config root for ASX-owned files:
//! - Linux: `$XDG_CONFIG_HOME/asx-satellite` (default `~/.config/asx-satellite`)
//! - macOS: `~/Library/Application Support/ASX Satellite`
//! - Windows: `%LOCALAPPDATA%\ASX Satellite\Data`

mod auto_save;
pub mod features;
mod incognito;

pub use auto_save::{
    config_dir, default_path, mark_clean_shutdown, maybe_show_restore_bar,
    schedule_default_write, set_extra_flush, snapshot_now, write_default_now,
};
pub use features::{feature_on, set_feature};
pub use incognito::{
    foot_button as incognito_foot_button, menu_enabled as incognito_menu_enabled,
    refresh_foot as refresh_incognito_foot, toggle_incognito,
};

use crate::shell::Shell;

/// Register Phase 1 modules (called from `features::register`).
pub fn register(shell: &Shell) {
    features::ensure_defaults(shell);
    auto_save::start(shell);
    incognito::register(shell);
}
