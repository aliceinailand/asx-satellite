//! Cross-process tab move rendezvous over the session bus.
//!
//! Each Satellite process owns `com.alison.ASX.Window{pid}` and exports
//! `com.alison.ASX.TabTransfer` on `/com/alison/ASX/Window` with:
//! - property `Title` (window title)
//! - method `ReceiveTab(s url, s title) → b`

use crate::shell::{GtkShell, Shell, WeakShell};
use crate::window::tab_transfer;
use glib::prelude::*;
use gtk4::prelude::*;
use std::cell::RefCell;

pub const NAME_PREFIX: &str = "com.alison.ASX.Window";
pub const OBJECT_PATH: &str = "/com/alison/ASX/Window";
pub const IFACE: &str = "com.alison.ASX.TabTransfer";

const INTROSPECTION_XML: &str = r#"
<node>
  <interface name="com.alison.ASX.TabTransfer">
    <property name="Title" type="s" access="read"/>
    <method name="ReceiveTab">
      <arg type="s" name="url" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="b" name="ok" direction="out"/>
    </method>
  </interface>
</node>
"#;

thread_local! {
    static OWNER: RefCell<Option<gio::OwnerId>> = const { RefCell::new(None) };
    static REG: RefCell<Option<(gio::DBusConnection, gio::RegistrationId)>> =
        const { RefCell::new(None) };
}

pub fn bus_name_for_pid(pid: u32) -> String {
    format!("{NAME_PREFIX}{pid}")
}

pub fn self_bus_name() -> String {
    bus_name_for_pid(std::process::id())
}

/// Own the per-window name and export ReceiveTab. Call once per process.
pub fn start(shell: &Shell) {
    if OWNER.with(|o| o.borrow().is_some()) {
        return;
    }
    let name = self_bus_name();
    let name_for_log = name.clone();
    let weak = shell.downgrade();
    let weak_recv = shell.downgrade();

    let owner = gio::bus_own_name(
        gio::BusType::Session,
        &name,
        gio::BusNameOwnerFlags::DO_NOT_QUEUE,
        move |conn, owned| {
            let Ok(node) = gio::DBusNodeInfo::for_xml(INTROSPECTION_XML) else {
                tracing::warn!("tab rendezvous: bad introspection xml");
                return;
            };
            let Some(iface) = node.lookup_interface(IFACE) else {
                tracing::warn!("tab rendezvous: interface missing");
                return;
            };
            let weak_title = weak.clone();
            let weak_method = weak_recv.clone();
            let built = conn
                .register_object(OBJECT_PATH, &iface)
                .property(move |_c, _sender, _path, _iface, prop| {
                    if prop != "Title" {
                        return "".to_variant();
                    }
                    title_of(&weak_title).to_variant()
                })
                .method_call(
                    move |_c, _sender, _path, _iface, method, params, invocation| {
                        if method != "ReceiveTab" {
                            invocation.return_dbus_error(
                                "org.freedesktop.DBus.Error.UnknownMethod",
                                &format!("unknown method {method}"),
                            );
                            return;
                        }
                        let (url, title) = params
                            .get::<(String, String)>()
                            .unwrap_or_else(|| (String::new(), String::new()));
                        let ok = receive_tab(&weak_method, &url, &title);
                        invocation.return_value(Some(&(ok,).to_variant()));
                    },
                )
                .build();
            match built {
                Ok(id) => {
                    REG.with(|r| *r.borrow_mut() = Some((conn, id)));
                    tracing::info!(name = %owned, "tab rendezvous: exported");
                }
                Err(e) => tracing::warn!(name = %name_for_log, "tab rendezvous: register failed: {e}"),
            }
        },
        |_conn, _name| {},
        |_conn, name| {
            tracing::warn!(%name, "tab rendezvous: name lost");
        },
    );
    OWNER.with(|o| *o.borrow_mut() = Some(owner));

    // Release on window close (process may linger briefly in NON_UNIQUE apps).
    let win = shell.window().clone();
    win.connect_close_request(move |_| {
        release();
        glib::Propagation::Proceed
    });
}

/// Drop the bus name and object. Idempotent.
pub fn release() {
    REG.with(|r| {
        if let Some((conn, id)) = r.borrow_mut().take() {
            let _ = conn.unregister_object(id);
        }
    });
    OWNER.with(|o| {
        if let Some(id) = o.borrow_mut().take() {
            gio::bus_unown_name(id);
        }
    });
}

fn title_of(weak: &WeakShell) -> String {
    let Some(s) = weak.upgrade() else {
        return crate::PRODUCT_NAME.to_string();
    };
    if let Some(t) = s.window().title() {
        let t = t.as_str();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    s.browser()
        .active()
        .map(|t| t.label())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| crate::PRODUCT_NAME.to_string())
}

fn receive_tab(weak: &WeakShell, url: &str, title: &str) -> bool {
    if !tab_transfer::movable_url(url) {
        return false;
    }
    let Some(s) = weak.upgrade() else {
        return false;
    };
    tab_transfer::import_into(&s, url, title);
    s.window().present();
    true
}

/// Other live Satellite windows: `(bus_name, title)` for the Move-to menu.
pub fn list_peers() -> Vec<(String, String)> {
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return Vec::new();
    };
    let Ok(reply) = bus.call_sync(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "ListNames",
        Some(&().to_variant()),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        2000,
        gio::Cancellable::NONE,
    ) else {
        return Vec::new();
    };
    let names = reply
        .child_value(0)
        .get::<Vec<String>>()
        .unwrap_or_default();
    let self_name = self_bus_name();
    let mut out = Vec::new();
    for name in names {
        if !name.starts_with(NAME_PREFIX) || name == self_name {
            continue;
        }
        let title = peer_title(&bus, &name).unwrap_or_else(|| short_label(&name));
        out.push((name, title));
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

fn peer_title(bus: &gio::DBusConnection, name: &str) -> Option<String> {
    let reply = bus
        .call_sync(
            Some(name),
            OBJECT_PATH,
            "org.freedesktop.DBus.Properties",
            "Get",
            Some(&(IFACE, "Title").to_variant()),
            None,
            gio::DBusCallFlags::NO_AUTO_START,
            1500,
            gio::Cancellable::NONE,
        )
        .ok()?;
    reply
        .child_value(0)
        .as_variant()
        .and_then(|v| v.get::<String>())
        .filter(|s| !s.trim().is_empty())
}

fn short_label(bus_name: &str) -> String {
    let suffix = bus_name.strip_prefix(NAME_PREFIX).unwrap_or(bus_name);
    format!("Window {suffix}")
}

/// Send a tab to another window's ReceiveTab. Returns true on success.
pub fn send_tab(bus_name: &str, url: &str, title: &str) -> bool {
    if !tab_transfer::movable_url(url) {
        return false;
    }
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return false;
    };
    let Ok(reply) = bus.call_sync(
        Some(bus_name),
        OBJECT_PATH,
        IFACE,
        "ReceiveTab",
        Some(&(url, title).to_variant()),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        3000,
        gio::Cancellable::NONE,
    ) else {
        return false;
    };
    reply.child_value(0).get::<bool>().unwrap_or(false)
}

/// Truncate a window title for a menu row.
pub fn menu_label(title: &str) -> String {
    let t = title.trim();
    if t.is_empty() {
        return "Window".into();
    }
    // Strip " — Alison Scorpion Satellite" style suffix when present.
    let t = t
        .rsplit_once(" — ")
        .map(|(left, _)| left)
        .unwrap_or(t)
        .trim();
    const MAX: usize = 42;
    if t.chars().count() <= MAX {
        t.to_string()
    } else {
        let mut s: String = t.chars().take(MAX.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_name_includes_pid() {
        let n = bus_name_for_pid(4242);
        assert_eq!(n, "com.alison.ASX.Window4242");
        assert!(n.starts_with(NAME_PREFIX));
    }

    #[test]
    fn menu_label_strips_product_suffix() {
        let full = format!("Example — {}", "Alison Scorpion Satellite");
        assert_eq!(menu_label(&full), "Example");
        assert_eq!(menu_label("Short"), "Short");
    }
}
