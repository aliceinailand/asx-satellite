//! NetworkManager D-Bus I/O seam (system bus).
//! Ambient reads use the `Connectivity` property; forced re-checks call
//! `CheckConnectivity` only via [`check_connectivity`].

use glib::prelude::*;

const NM_DEST: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const NM_IFACE: &str = "org.freedesktop.NetworkManager";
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
    timeout_ms: i32,
) -> Result<glib::Variant, String> {
    bus.call_sync(
        Some(dest),
        path,
        iface,
        method,
        Some(&args),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        timeout_ms,
        gio::Cancellable::NONE,
    )
    .map_err(|e| e.to_string())
}

/// True when NetworkManager owns its well-known name on the system bus.
pub fn nm_present() -> bool {
    let Ok(bus) = system_bus() else {
        return false;
    };
    call(
        &bus,
        DBUS,
        DBUS_PATH,
        DBUS,
        "NameHasOwner",
        (NM_DEST,).to_variant(),
        2000,
    )
    .ok()
    .and_then(|v| v.child_value(0).get::<bool>())
    .unwrap_or(false)
}

fn get_prop(name: &str) -> Result<glib::Variant, String> {
    let bus = system_bus()?;
    let reply = call(
        &bus,
        NM_DEST,
        NM_PATH,
        PROPS,
        "Get",
        (NM_IFACE, name).to_variant(),
        3000,
    )?;
    reply
        .child_value(0)
        .as_variant()
        .ok_or_else(|| format!("NM property {name}: not a variant"))
}

fn get_bool(name: &str) -> Result<bool, String> {
    get_prop(name)?
        .get::<bool>()
        .ok_or_else(|| format!("NM property {name}: not bool"))
}

fn get_u32(name: &str) -> Result<u32, String> {
    get_prop(name)?
        .get::<u32>()
        .ok_or_else(|| format!("NM property {name}: not u32"))
}

/// Ambient cached connectivity (does **not** force a portal probe).
pub fn connectivity() -> Result<u32, String> {
    get_u32("Connectivity")
}

pub fn connectivity_check_enabled() -> Result<bool, String> {
    get_bool("ConnectivityCheckEnabled")
}

pub fn connectivity_check_available() -> Result<bool, String> {
    get_bool("ConnectivityCheckAvailable")
}

/// Forced re-check: `org.freedesktop.NetworkManager.CheckConnectivity()`.
/// Call only from the force-trigger allowlist path.
pub fn check_connectivity() -> Result<u32, String> {
    let bus = system_bus()?;
    let reply = call(
        &bus,
        NM_DEST,
        NM_PATH,
        NM_IFACE,
        "CheckConnectivity",
        ().to_variant(),
        15_000,
    )?;
    reply
        .child_value(0)
        .get::<u32>()
        .ok_or_else(|| "CheckConnectivity: not u32".into())
}

/// Subscribe to NM `PropertiesChanged` for `Connectivity` (ambient only).
/// Invokes `on_change(state)` on the GTK main loop via `idle_add_local`.
/// Keep the returned subscription alive for the process lifetime.
pub fn subscribe_connectivity(
    on_change: impl Fn(u32) + 'static,
) -> Option<gio::SignalSubscription> {
    let bus = system_bus().ok()?;
    let on_change = std::rc::Rc::new(on_change);
    let sub = bus.subscribe_to_signal(
        Some(NM_DEST),
        Some(PROPS),
        Some("PropertiesChanged"),
        Some(NM_PATH),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            // (s interface, a{sv} changed, as invalidated)
            let params = signal.parameters;
            let iface = params.child_value(0).str().unwrap_or("").to_string();
            if iface != NM_IFACE {
                return;
            }
            let changed = params.child_value(1);
            let Some(map) =
                std::collections::HashMap::<String, glib::Variant>::from_variant(&changed)
            else {
                return;
            };
            let Some(state) = map.get("Connectivity").and_then(|v| v.get::<u32>()) else {
                return;
            };
            let cb = on_change.clone();
            glib::idle_add_local_once(move || cb(state));
        },
    );
    Some(sub)
}
