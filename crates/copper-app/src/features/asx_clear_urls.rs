//! ClearURLs: strip tracking query params on in-page navigations.
//! Shell `navigate` / `open` and `Browser::open_tab` already strip; this
//! catches link clicks that WebKit loads without going through the shell.

use crate::features::asx_safety;
use crate::shell::Shell;
use copper_core::clear_urls;
use copper_core::settings::keys;
use copper_engine_webkitgtk::WebKitPage;
use gtk4::prelude::*;
use webkit6::prelude::*;
use webkit6::{NavigationPolicyDecision, PolicyDecisionType};

pub fn register(_shell: &Shell) {
    // Feature is ON by default; no chrome needed — silent rewrite.
}

pub fn dress(shell: &Shell, page: &WebKitPage) {
    if !asx_safety::feature_on(shell, keys::FEATURE_CLEAR_URLS) {
        return;
    }
    let widget = page.widget();
    let Some(view) = widget.downcast_ref::<webkit6::WebView>() else {
        return;
    };
    view.connect_decide_policy(move |view, decision, kind| {
        if kind != PolicyDecisionType::NavigationAction {
            return false;
        }
        let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() else {
            return false;
        };
        let Some(action) = nav.navigation_action() else {
            return false;
        };
        // Leave middle-click / ctrl-click new-tab handling to the engine.
        let mods = gdk4::ModifierType::from_bits_truncate(action.modifiers());
        let new_tab = action.navigation_type() == webkit6::NavigationType::LinkClicked
            && (action.mouse_button() == 2
                || mods.intersects(
                    gdk4::ModifierType::CONTROL_MASK | gdk4::ModifierType::META_MASK,
                ));
        if new_tab {
            return false;
        }
        let Some(uri) = action.request().and_then(|r| r.uri()) else {
            return false;
        };
        let clean = clear_urls::strip_tracking(&uri);
        if clean == uri.as_str() {
            return false;
        }
        decision.ignore();
        view.load_uri(&clean);
        true
    });
}
