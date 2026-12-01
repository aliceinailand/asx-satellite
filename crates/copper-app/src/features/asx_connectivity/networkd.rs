//! systemd-networkd fallback when NetworkManager is absent.
//! Maps `OperationalState` only — no captive-portal detection.

use glib::prelude::*;

const DEST: &str = "org.freedesktop.network1";
const PATH: &str = "/org/freedesktop/network1";
const IFACE: &str = "org.freedesktop.network1.Manager";
const PROPS: &str = "org.freedesktop.DBus.Properties";
const DBUS: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";

fn system_bus() -> Result<gio::DBusConnection, String> {
    gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)
        .map_err(|e| format!("no system bus: {e}"))
}

fn call(
    bus: &gio::DBusConnection,
    dest: &str,
    path: &str,
    iface: &str,
    method: &str,
    args: glib::Variant,
) -> Result<glib::Variant, String> {
    bus.call_sync(
        Some(dest),
        path,
        iface,
        method,
        Some(&args),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        3000,
        gio::Cancellable::NONE,
    )
    .map_err(|e| e.to_string())
}

pub fn networkd_present() -> bool {
    let Ok(bus) = system_bus() else {
        return false;
    };
    call(
        &bus,
        DBUS,
        DBUS_PATH,
        DBUS,
        "NameHasOwner",
        (DEST,).to_variant(),
    )
    .ok()
    .and_then(|v| v.child_value(0).get::<bool>())
    .unwrap_or(false)
}

/// Read Manager `OperationalState` string.
pub fn operational_state() -> Result<String, String> {
    let bus = system_bus()?;
    let reply = call(
        &bus,
        DEST,
        PATH,
        PROPS,
        "Get",
        (IFACE, "OperationalState").to_variant(),
    )?;
    reply
        .child_value(0)
        .as_variant()
        .and_then(|v| v.get::<String>())
        .ok_or_else(|| "networkd OperationalState: not string".into())
}

/// Ambient subscribe to Manager `PropertiesChanged` for `OperationalState`.
/// Keep the returned subscription alive for the process lifetime.
pub fn subscribe_operational(
    on_change: impl Fn(String) + 'static,
) -> Option<gio::SignalSubscription> {
    let bus = system_bus().ok()?;
    let on_change = std::rc::Rc::new(on_change);
    let sub = bus.subscribe_to_signal(
        Some(DEST),
        Some(PROPS),
        Some("PropertiesChanged"),
        Some(PATH),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            let params = signal.parameters;
            let iface = params.child_value(0).str().unwrap_or("").to_string();
            if iface != IFACE {
                return;
            }
            let changed = params.child_value(1);
            let Some(map) =
                std::collections::HashMap::<String, glib::Variant>::from_variant(&changed)
            else {
                return;
            };
            let Some(state) = map.get("OperationalState").and_then(|v| v.get::<String>()) else {
                return;
            };
            let cb = on_change.clone();
            glib::idle_add_local_once(move || cb(state));
        },
    );
    Some(sub)
}
