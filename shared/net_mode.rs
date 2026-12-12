//! Net mode foundations — Offline | LoopbackDev | Online(grey) (v23.2.60)
//!
//! Default remains one human / one machine. Net is an explicit option.
//! Never invent peer counts on Peace-hour boot. server/ stays parked until wired.
//! Title Online stays grey — the Online variant is a label only, never a bind.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// How this session meets other humans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NetMode {
    /// Lived hour. One human, one machine. Default binary.
    #[default]
    Offline,
    /// Loopback lab (127.0.0.1 / Settings LAN · loopback). Never a public bind.
    LoopbackDev,
    /// Title Online row — always grey. No listen. No public net.
    Online,
}

impl NetMode {
    pub fn label(self) -> &'static str {
        match self {
            NetMode::Offline => "offline · one human · one machine",
            NetMode::LoopbackDev => "loopback · 127.0.0.1 lab",
            NetMode::Online => "online · grey · no listen",
        }
    }

    /// Peace-hour boot must never show a fake population.
    pub fn peer_count_for_peace_boot(self) -> Option<u32> {
        match self {
            NetMode::Offline | NetMode::LoopbackDev | NetMode::Online => None,
        }
    }

    pub fn server_unparked(self) -> bool {
        // Constitution: do not unpark server/ in this slice.
        false
    }

    /// Title Online never lights from any foundation mode.
    pub fn title_online_enabled(self) -> bool {
        false
    }

    /// Default play path — no sockets.
    pub fn is_offline_default(self) -> bool {
        matches!(self, NetMode::Offline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_offline() {
        assert_eq!(NetMode::default(), NetMode::Offline);
        assert!(NetMode::Offline.is_offline_default());
        assert!(NetMode::Offline.peer_count_for_peace_boot().is_none());
        assert!(!NetMode::Offline.server_unparked());
        assert!(!NetMode::Offline.title_online_enabled());
    }

    #[test]
    fn loopback_dev_never_fakes_peers_or_public_bind() {
        assert!(NetMode::LoopbackDev.peer_count_for_peace_boot().is_none());
        assert!(!NetMode::LoopbackDev.server_unparked());
        assert!(!NetMode::LoopbackDev.title_online_enabled());
        assert!(NetMode::LoopbackDev.label().contains("loopback"));
        assert!(!NetMode::LoopbackDev.is_offline_default());
    }

    #[test]
    fn online_stays_grey_no_listen() {
        assert_eq!(NetMode::Online.label(), "online · grey · no listen");
        assert!(NetMode::Online.peer_count_for_peace_boot().is_none());
        assert!(!NetMode::Online.server_unparked());
        assert!(!NetMode::Online.title_online_enabled());
        assert!(!NetMode::Online.is_offline_default());
    }

    // NET-MODE-EDGE-TESTS-1 (Lane B, tests only): the exact labels, every predicate over all three modes, the wire
    // names and refusals, the default, and the Copy and Eq shape. This is the shared NetMode, not the client
    // SessionNetMode. The never-unpark and never-light rules are constitutional and pinned as they stand.

    const ALL: [NetMode; 3] = [NetMode::Offline, NetMode::LoopbackDev, NetMode::Online];

    #[test]
    fn nm1_exact_labels_are_distinct_and_never_claim_a_public_net() {
        assert_eq!(NetMode::Offline.label(), "offline · one human · one machine");
        assert_eq!(NetMode::LoopbackDev.label(), "loopback · 127.0.0.1 lab");
        assert_eq!(NetMode::Online.label(), "online · grey · no listen");
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] { assert_ne!(a.label(), b.label(), "{a:?} and {b:?}"); }
            let l = a.label().to_lowercase();
            for bad in ["public", "listening", "connected", "peers online", "players online", "0.0.0.0", "lan party"] { assert!(!l.contains(bad), "{l}: {bad}"); }
        }
        assert!(NetMode::LoopbackDev.label().contains("127.0.0.1") && !NetMode::Offline.label().contains("127.0.0.1"));
        assert!(NetMode::Online.label().contains("grey") && NetMode::Online.label().contains("no listen"));
    }

    #[test]
    fn nm2_the_constitutional_predicates_hold_for_every_mode() {
        for m in ALL {
            assert_eq!(m.peer_count_for_peace_boot(), None, "{m:?}: peace boot never shows a fake population");
            assert!(!m.server_unparked(), "{m:?}: server/ stays parked");
            assert!(!m.title_online_enabled(), "{m:?}: title Online never lights");
        }
    }

    #[test]
    fn nm3_only_offline_is_the_offline_default() {
        assert_eq!(ALL.iter().filter(|m| m.is_offline_default()).count(), 1);
        assert!(NetMode::Offline.is_offline_default());
        assert!(!NetMode::LoopbackDev.is_offline_default() && !NetMode::Online.is_offline_default());
        assert_eq!(NetMode::default(), NetMode::Offline);
        assert!(NetMode::default().is_offline_default());
        assert_eq!(<NetMode as Default>::default().label(), NetMode::Offline.label());
    }

    #[test]
    fn nm4_wire_names_round_trip_and_nothing_else_is_accepted() {
        for (m, name) in [(NetMode::Offline, "\"Offline\""), (NetMode::LoopbackDev, "\"LoopbackDev\""), (NetMode::Online, "\"Online\"")] {
            assert_eq!(serde_json::to_string(&m).unwrap(), name);
            assert_eq!(serde_json::from_str::<NetMode>(name).unwrap(), m);
        }
        for bad in ["\"offline\"", "\"OFFLINE\"", "\"Loopback\"", "\"loopback_dev\"", "\"loopback\"", "\"online\"", "\"Online \"", "\"\"", "\"Lan\"", "0", "1", "null", "true", "[\"Offline\"]"] {
            assert!(serde_json::from_str::<NetMode>(bad).is_err(), "{bad} must be refused");
        }
    }

    #[test]
    fn nm5_the_mode_is_a_small_copy_value_with_equality_and_no_surprises() {
        let a = NetMode::LoopbackDev;
        let b = a;
        assert_eq!((a, b), (NetMode::LoopbackDev, NetMode::LoopbackDev), "Copy: the original is still usable");
        assert_eq!(a, b);
        assert_ne!(NetMode::Offline, NetMode::LoopbackDev);
        assert_ne!(NetMode::LoopbackDev, NetMode::Online);
        assert_ne!(NetMode::Offline, NetMode::Online);
        assert_eq!(format!("{:?}", NetMode::Online), "Online");
        assert_eq!(std::mem::size_of::<NetMode>(), 1);
        assert_eq!(ALL.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>(), ["Offline", "LoopbackDev", "Online"]);
    }
}
