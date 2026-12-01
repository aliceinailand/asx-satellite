//! Pure NMConnectivityState → indicator mapping and force-check trigger policy.
//! No D-Bus / HTTP I/O here — unit tests drive these functions directly.

/// NetworkManager `NMConnectivityState` (uint32).
pub const NM_UNKNOWN: u32 = 0;
pub const NM_NONE: u32 = 1;
pub const NM_PORTAL: u32 = 2;
pub const NM_LIMITED: u32 = 3;
pub const NM_FULL: u32 = 4;

/// CSS / chrome class for the connectivity indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndicatorClass {
    /// FULL or UNKNOWN — green (scorpion active mark); legacy network-door may hide.
    OnlineHidden,
    /// NONE — red offline.
    Offline,
    /// PORTAL or LIMITED — orange.
    Limited,
}

/// RGB tint for the scorpion active-container mark.
pub fn scorpion_rgb(class: IndicatorClass) -> (u8, u8, u8) {
    match class {
        IndicatorClass::OnlineHidden => (0x2E, 0xCC, 0x71), // green = online
        IndicatorClass::Offline => (0xE0, 0x5C, 0x5C),      // red = offline
        IndicatorClass::Limited => (0xE0, 0x9A, 0x3C),      // orange = portal/limited
    }
}

/// Why a force re-check was requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForceTrigger {
    /// User clicked the orange portal/limited dot.
    PortalClick,
    /// User clicked the red offline dot.
    OfflineClick,
    /// Tab navigation failed with a network error.
    NetworkError,
    /// Ordinary tab load / successful navigation — must NOT force.
    TabLoad,
    /// Successful navigation finished — must NOT force.
    NavigationSuccess,
}

/// Map NM connectivity uint → indicator class.
pub fn indicator_class(state: u32) -> IndicatorClass {
    match state {
        NM_NONE => IndicatorClass::Offline,
        NM_PORTAL | NM_LIMITED => IndicatorClass::Limited,
        // FULL and UNKNOWN (and any unexpected) → online/hidden
        _ => IndicatorClass::OnlineHidden,
    }
}

/// CSS suffix used by the chrome button (`connectivity-{suffix}`).
pub fn indicator_css_suffix(class: IndicatorClass) -> &'static str {
    match class {
        IndicatorClass::OnlineHidden => "online",
        IndicatorClass::Offline => "offline",
        IndicatorClass::Limited => "portal",
    }
}

/// Online/offline word for the scorpion tip (`Connection status: …`).
pub fn connection_status_word(state: u32) -> &'static str {
    match indicator_class(state) {
        IndicatorClass::OnlineHidden => "online",
        // Offline + portal/limited: not full internet.
        IndicatorClass::Offline | IndicatorClass::Limited => "offline",
    }
}

/// Human tooltip for the current state.
pub fn indicator_tooltip(state: u32) -> &'static str {
    match connection_status_word(state) {
        "online" => "Connection status: online",
        _ => "Connection status: offline",
    }
}

/// Whether this trigger may call `CheckConnectivity` / HTTP fallback.
pub fn may_force_check(trigger: ForceTrigger) -> bool {
    matches!(
        trigger,
        ForceTrigger::PortalClick | ForceTrigger::OfflineClick | ForceTrigger::NetworkError
    )
}

/// Click on the visible indicator: orange → portal click; red → offline click.
/// Online/hidden clicks do not force (nothing to confirm).
pub fn click_trigger_for_class(class: IndicatorClass) -> Option<ForceTrigger> {
    match class {
        IndicatorClass::Limited => Some(ForceTrigger::PortalClick),
        IndicatorClass::Offline => Some(ForceTrigger::OfflineClick),
        IndicatorClass::OnlineHidden => None,
    }
}

/// Load failure → network-error force trigger?
/// Cancelled loads are ignored. Non-cancelled failures that look like
/// network problems (or any non-cancelled failure with empty detail) count.
pub fn network_error_force(cancelled: bool, error: &str) -> bool {
    if cancelled {
        return false;
    }
    if error.trim().is_empty() {
        return true;
    }
    let e = error.to_ascii_lowercase();
    const KEYS: &[&str] = &[
        "network",
        "dns",
        "resolve",
        "resolver",
        "connection",
        "connect",
        "host",
        "offline",
        "unreachable",
        "timed out",
        "timeout",
        "name or service",
        "temporary failure",
        "socket",
        "refused",
        "reset by peer",
        "no route",
    ];
    KEYS.iter().any(|k| e.contains(k))
}

/// Map a one-shot HTTP connectivity probe outcome → NMConnectivityState.
/// success (2xx/3xx or ok without status) → FULL; other HTTP status → LIMITED; transport error → NONE.
pub fn map_http_check_outcome(transport_ok: bool, status: Option<u16>) -> u32 {
    if !transport_ok {
        return NM_NONE;
    }
    match status {
        None => NM_FULL,
        Some(s) if (200..400).contains(&s) => NM_FULL,
        Some(_) => NM_LIMITED,
    }
}

/// systemd-networkd `OperationalState` → NM-shaped state (no portal detection).
pub fn networkd_operational_to_state(operational: &str) -> u32 {
    match operational {
        "routable" => NM_FULL,
        "degraded" => NM_LIMITED,
        "offline" | "off" | "no-carrier" | "dormant" => NM_NONE,
        _ => NM_UNKNOWN,
    }
}

/// Whether HTTP fallback may run for a forced check when NM portal checks are disabled.
pub fn may_http_fallback(
    force_allowed: bool,
    connectivity_check_enabled: bool,
    connectivity_check_available: bool,
) -> bool {
    force_allowed && (!connectivity_check_enabled || !connectivity_check_available)
}

/// Which I/O path a force re-check should take (never ambient).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcePath {
    /// Call NetworkManager `CheckConnectivity`.
    NmCheckConnectivity,
    /// One-shot HTTP HEAD/GET fallback (checks disabled, or NM absent).
    HttpFallback,
    /// Trigger not on the allowlist — do nothing.
    None,
}

/// Decide the force I/O path from trigger + host capability flags.
pub fn force_path(
    trigger: ForceTrigger,
    nm_present: bool,
    connectivity_check_enabled: bool,
    connectivity_check_available: bool,
) -> ForcePath {
    if !may_force_check(trigger) {
        return ForcePath::None;
    }
    if nm_present
        && !may_http_fallback(true, connectivity_check_enabled, connectivity_check_available)
    {
        ForcePath::NmCheckConnectivity
    } else {
        // Checks disabled/unavailable, or no NM: user-forced HTTP only.
        ForcePath::HttpFallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_nm_states_to_indicator_classes() {
        assert_eq!(indicator_class(NM_FULL), IndicatorClass::OnlineHidden);
        assert_eq!(indicator_class(NM_UNKNOWN), IndicatorClass::OnlineHidden);
        assert_eq!(indicator_class(NM_NONE), IndicatorClass::Offline);
        assert_eq!(indicator_class(NM_PORTAL), IndicatorClass::Limited);
        assert_eq!(indicator_class(NM_LIMITED), IndicatorClass::Limited);
        assert_eq!(indicator_css_suffix(IndicatorClass::Limited), "portal");
        assert_eq!(indicator_css_suffix(IndicatorClass::Offline), "offline");
        assert_eq!(indicator_css_suffix(IndicatorClass::OnlineHidden), "online");
        assert_eq!(scorpion_rgb(IndicatorClass::OnlineHidden), (0x2E, 0xCC, 0x71));
        assert_eq!(scorpion_rgb(IndicatorClass::Offline), (0xE0, 0x5C, 0x5C));
        assert_eq!(scorpion_rgb(IndicatorClass::Limited), (0xE0, 0x9A, 0x3C));
        assert_eq!(indicator_tooltip(NM_FULL), "Connection status: online");
        assert_eq!(indicator_tooltip(NM_NONE), "Connection status: offline");
        assert_eq!(indicator_tooltip(NM_PORTAL), "Connection status: offline");
        assert_eq!(connection_status_word(NM_FULL), "online");
        assert_eq!(connection_status_word(NM_NONE), "offline");
    }

    #[test]
    fn force_trigger_allowlist() {
        assert!(may_force_check(ForceTrigger::PortalClick));
        assert!(may_force_check(ForceTrigger::OfflineClick));
        assert!(may_force_check(ForceTrigger::NetworkError));
        assert!(!may_force_check(ForceTrigger::TabLoad));
        assert!(!may_force_check(ForceTrigger::NavigationSuccess));
    }

    #[test]
    fn click_maps_from_visible_class() {
        assert_eq!(
            click_trigger_for_class(IndicatorClass::Limited),
            Some(ForceTrigger::PortalClick)
        );
        assert_eq!(
            click_trigger_for_class(IndicatorClass::Offline),
            Some(ForceTrigger::OfflineClick)
        );
        assert_eq!(click_trigger_for_class(IndicatorClass::OnlineHidden), None);
    }

    #[test]
    fn network_error_detection() {
        assert!(!network_error_force(true, "network unreachable"));
        assert!(network_error_force(false, "Network error: Connection refused"));
        assert!(network_error_force(false, "DNS resolve failed"));
        assert!(network_error_force(false, ""));
        assert!(!network_error_force(false, "HTTP 404 Not Found"));
        assert!(!network_error_force(false, "SSL handshake failed"));
    }

    #[test]
    fn http_fallback_outcome_mapping() {
        assert_eq!(map_http_check_outcome(true, Some(200)), NM_FULL);
        assert_eq!(map_http_check_outcome(true, Some(204)), NM_FULL);
        assert_eq!(map_http_check_outcome(true, Some(302)), NM_FULL);
        assert_eq!(map_http_check_outcome(true, None), NM_FULL);
        assert_eq!(map_http_check_outcome(true, Some(500)), NM_LIMITED);
        assert_eq!(map_http_check_outcome(false, None), NM_NONE);
        assert_eq!(map_http_check_outcome(false, Some(200)), NM_NONE);
    }

    #[test]
    fn http_fallback_only_on_forced_when_nm_checks_disabled() {
        assert!(may_http_fallback(true, false, false));
        assert!(may_http_fallback(true, false, true));
        assert!(may_http_fallback(true, true, false));
        assert!(!may_http_fallback(true, true, true));
        assert!(!may_http_fallback(false, false, false));
    }

    #[test]
    fn networkd_mapping_has_no_portal() {
        assert_eq!(networkd_operational_to_state("routable"), NM_FULL);
        assert_eq!(networkd_operational_to_state("degraded"), NM_LIMITED);
        assert_eq!(networkd_operational_to_state("offline"), NM_NONE);
        assert_eq!(networkd_operational_to_state("no-carrier"), NM_NONE);
        assert_eq!(networkd_operational_to_state("weird"), NM_UNKNOWN);
    }

    #[test]
    fn force_path_allowlist_and_fallback() {
        assert_eq!(
            force_path(ForceTrigger::TabLoad, true, true, true),
            ForcePath::None
        );
        assert_eq!(
            force_path(ForceTrigger::NavigationSuccess, true, false, false),
            ForcePath::None
        );
        assert_eq!(
            force_path(ForceTrigger::PortalClick, true, true, true),
            ForcePath::NmCheckConnectivity
        );
        assert_eq!(
            force_path(ForceTrigger::OfflineClick, true, false, false),
            ForcePath::HttpFallback
        );
        assert_eq!(
            force_path(ForceTrigger::NetworkError, true, true, false),
            ForcePath::HttpFallback
        );
        assert_eq!(
            force_path(ForceTrigger::PortalClick, false, true, true),
            ForcePath::HttpFallback
        );
    }
}
