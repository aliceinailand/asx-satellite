//! Incognito tab flag — don't-record (distinct from Copper private / cookie isolation).
//!
//! Top icon-strip eye toggle (far right of Search / Notes):
//! `view-reveal-symbolic` when recording, `view-conceal-symbolic` when
//! Incognito is on for the active tab.

use super::features;
use crate::actions::register_action;
use crate::shell::Shell;
use copper_core::settings::keys;
use copper_core::TabId;
use gtk4 as gtk;
use gtk4::prelude::*;
use std::cell::RefCell;

const ICON_OFF: &str = "view-reveal-symbolic";
const ICON_ON: &str = "view-conceal-symbolic";

thread_local! {
    static BUTTONS: RefCell<Vec<glib::WeakRef<gtk::Button>>> = const { RefCell::new(Vec::new()) };
}

pub fn register(shell: &Shell) {
    // Active-tab toggle (menu item also uses win.tab-incognito::<id> from actions.rs).
    register_action(shell, "toggle-incognito", &[], |s| {
        if let Some(id) = s.active_id() {
            toggle_incognito(s, &id);
        }
    });
}

pub fn toggle_incognito(shell: &Shell, id: &TabId) {
    if !features::feature_on(shell, keys::FEATURE_INCOGNITO) {
        shell.toast("Incognito is off in Settings → Features");
        return;
    }
    let Some(was) = shell.browser().tab(id).map(|t| t.incognito) else {
        return;
    };
    if shell.browser().tab(id).is_some_and(|t| t.private) {
        shell.toast("Private tabs already isolate cookies");
        return;
    }
    if shell.browser().space_incognito_of(id) {
        shell.toast("Incognito");
        return;
    }
    let now = !was;
    shell.browser_mut().update_tab(id, |t| t.incognito = now);
    shell.flush();
    if now {
        shell.toast("Incognito on");
    } else {
        shell.toast("Incognito off");
    }
    // Immediate crash-recovery rewrite so the tab drops out of / into the file.
    super::auto_save::snapshot_now(shell);
    refresh_foot(shell);
}

/// Whether the tab menu should show Incognito.
pub fn menu_enabled(shell: &Shell) -> bool {
    features::feature_on(shell, keys::FEATURE_INCOGNITO)
}

/// Incognito eye button for the top icon strip (far right of tool icons).
pub fn foot_button(shell: &Shell) -> gtk::Widget {
    let button = gtk::Button::from_icon_name(ICON_OFF);
    button.add_css_class("foot-button");
    button.add_css_class("flat");
    button.add_css_class("asx-incognito-toggle");
    button.set_valign(gtk::Align::Center);
    button.set_action_name(Some("win.toggle-incognito"));
    button.update_property(&[gtk::accessible::Property::Label("Incognito")]);
    BUTTONS.with(|b| {
        b.borrow_mut()
            .retain(|w| w.upgrade().is_some());
        b.borrow_mut().push(button.downgrade());
    });
    refresh_foot(shell);
    button.upcast()
}

/// Sync foot eye icon / tooltip / sensitivity with the active tab.
pub fn refresh_foot(shell: &Shell) {
    let enabled = menu_enabled(shell);
    let state = shell.active_id().and_then(|id| {
        shell.browser().tab(&id).map(|t| {
            (
                t.incognito,
                t.private,
                shell.browser().space_incognito_of(&id),
            )
        })
    });
    let (on, private, container_locked, has) = match state {
        Some((incognito, private, locked)) => (incognito, private, locked, true),
        None => (false, false, false, false),
    };
    // Locked on for Incognito Containers — eye stays on but not clickable.
    let sensitive = enabled && has && !private && !container_locked;
    let icon = if on || container_locked {
        ICON_ON
    } else {
        ICON_OFF
    };
    let tip = "Incognito";

    BUTTONS.with(|b| {
        b.borrow_mut().retain(|w| w.upgrade().is_some());
        for w in b.borrow().iter() {
            let Some(btn) = w.upgrade() else { continue };
            btn.set_icon_name(icon);
            btn.set_tooltip_text(Some(tip));
            btn.set_sensitive(sensitive);
            if (on || container_locked) && enabled && has && !private {
                btn.add_css_class("incognito-on");
            } else {
                btn.remove_css_class("incognito-on");
            }
        }
    });
}
