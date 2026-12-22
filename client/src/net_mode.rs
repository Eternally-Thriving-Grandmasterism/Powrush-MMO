//! Client net mode resource — default Offline (v23.2.60 / F8)
//!
//! shared::NetMode: Offline (default) | LoopbackDev | Online (grey, never lit).
//! Outbound WS only when POWRUSH_NET=localhost **or** Settings LAN · loopback.
//! Title Online stays grey and does not bind. Never POWRUSH_NET=on from Title.
//! LAN off (default): no listen, no outbound — boot exactly as today.
//! Loopback: existing F8 door, 127.0.0.1 only; may carry L0 GenShare + climate.
//! Never invent peer counts. No second net stack. No listen server. Contact: info@Rathor.ai

use std::net::SocketAddr;

use bevy::prelude::*;
use shared::genshare::{load_genshare, GenShare};
use shared::hex_listen::{
    default_localhost_shard_url, loopback_share_payload, parse_powrush_net, resolve_powrush_net,
    settings_lan_listen_bind, PowrushNet,
};
use shared::net_mode::NetMode;
use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalSettingsState;

#[derive(Resource, Debug, Clone)]
pub struct SessionNetMode {
    pub mode: NetMode,
    /// Parsed POWRUSH_NET (off | localhost).
    pub powrush_net: PowrushNet,
    /// True only when POWRUSH_NET=localhost — intent to dial loopback shard.
    pub outbound_ws: bool,
    /// Hint URL; unused unless outbound_ws.
    pub shard_url: &'static str,
    /// Settings LAN permitted listen. None when LAN off. Never 0.0.0.0.
    /// Client does not open a second stack — F8 shard is the listen implementation.
    pub lan_listen: Option<SocketAddr>,
}

/// Prepared loopback lab payload (L0 GenShare line + climate). None when LAN off.
#[derive(Resource, Debug, Default, Clone)]
pub struct LanLoopbackShare {
    pub payload: Option<String>,
}

impl Default for SessionNetMode {
    fn default() -> Self {
        Self::from_powrush_net(parse_powrush_net())
    }
}

impl SessionNetMode {
    /// Build from an explicit net flag — tests must not race on process env.
    pub fn from_powrush_net(powrush_net: PowrushNet) -> Self {
        let outbound_ws = powrush_net.may_outbound_ws();
        // LoopbackDev when localhost door is open; still no peer count / no Online light.
        // Online variant exists in shared for Title grey label — never selected by default boot.
        let mode = if outbound_ws {
            NetMode::LoopbackDev
        } else {
            NetMode::Offline
        };
        Self {
            mode,
            powrush_net,
            outbound_ws,
            shard_url: default_localhost_shard_url(),
            lan_listen: None,
        }
    }

    /// Settings LAN + existing env flag. LAN off + env unset = today's Offline boot.
    /// LAN loopback → existing localhost door. Never sets POWRUSH_NET=on.
    /// Title Online stays disabled. Listen addr is 127.0.0.1 only when LAN loopback.
    pub fn from_lan_and_env(lan: &str, env: Option<&str>) -> Self {
        let powrush_net = resolve_powrush_net(lan, env);
        let mut s = Self::from_powrush_net(powrush_net);
        s.lan_listen = settings_lan_listen_bind(lan).ok();
        debug_assert!(!s.title_online_enabled());
        debug_assert!(s.lan_listen.map(|a| a.ip().is_loopback()).unwrap_or(true));
        s
    }

    /// Client never listens. Shard bin is the listen door.
    pub fn opens_listen_socket(&self) -> bool {
        self.powrush_net.opens_listen_socket()
    }

    /// Title Online stays disabled/grey even when localhost outbound is allowed.
    pub fn title_online_enabled(&self) -> bool {
        self.powrush_net.title_online_enabled()
    }
}

pub struct NetModePlugin;

impl Plugin for NetModePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionNetMode>()
            .init_resource::<LanLoopbackShare>()
            .add_systems(Update, sync_lan_door_from_settings);
    }
}

/// LAN off: session net follows env only (default no listen, no outbound).
/// LAN loopback: existing F8 localhost flag + 127.0.0.1 listen permit.
/// Prepares L0 GenShare line + climate only. No fake peers. Title Online untouched.
fn sync_lan_door_from_settings(
    settings: Res<LocalSettingsState>,
    bind: Option<Res<LivedHourBind>>,
    mut net: ResMut<SessionNetMode>,
    mut share: ResMut<LanLoopbackShare>,
) {
    let want = SessionNetMode::from_lan_and_env(
        settings.inner.lan.as_str(),
        std::env::var("POWRUSH_NET").ok().as_deref(),
    );
    if net.mode != want.mode
        || net.powrush_net != want.powrush_net
        || net.outbound_ws != want.outbound_ws
        || net.lan_listen != want.lan_listen
    {
        *net = want;
    }
    // Hard law: Title Online never binds from this door.
    debug_assert!(!net.title_online_enabled());

    if !settings.inner.lan_is_loopback() {
        if share.payload.is_some() {
            share.payload = None;
        }
        return;
    }

    let (genshare_line, climate_json) = match bind.as_ref() {
        Some(b) => {
            let hex = if b.climate.hex_id.trim().is_empty() {
                "local-hex"
            } else {
                b.climate.hex_id.as_str()
            };
            let line = load_genshare(hex, None)
                .and_then(|row| GenShare::to_json_line(&row).ok())
                .unwrap_or_default();
            let climate = b.climate.to_wire_json().unwrap_or_default();
            (line, climate)
        }
        None => (String::new(), String::new()),
    };
    let payload = loopback_share_payload(&genshare_line, &climate_json);
    if share.payload != payload {
        share.payload = payload;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_listen::parse_powrush_net_from;

    #[test]
    fn boot_is_offline_without_peer_count() {
        let s = SessionNetMode::from_powrush_net(PowrushNet::Off);
        assert_eq!(s.mode, NetMode::Offline);
        assert_eq!(s.powrush_net, PowrushNet::Off);
        assert!(!s.outbound_ws);
        assert!(!s.opens_listen_socket());
        assert!(s.mode.peer_count_for_peace_boot().is_none());
        assert!(!PowrushNet::Off.may_outbound_ws());
        assert!(!PowrushNet::Off.opens_listen_socket());
    }

    #[test]
    fn powrush_net_off_asserts_no_listen_no_outbound() {
        assert_eq!(parse_powrush_net_from(Some("off")), PowrushNet::Off);
        let s = SessionNetMode::from_powrush_net(PowrushNet::Off);
        assert!(!s.outbound_ws);
        assert!(!s.opens_listen_socket());
        assert!(!s.title_online_enabled());
        assert!(online_row_is_honest_disabled(
            ONLINE_STUB_LABEL,
            s.title_online_enabled()
        ));
    }

    #[test]
    fn powrush_net_localhost_gates_connect_title_stays_grey() {
        assert_eq!(
            parse_powrush_net_from(Some("localhost")),
            PowrushNet::Localhost
        );
        let s = SessionNetMode::from_powrush_net(PowrushNet::Localhost);
        assert!(s.outbound_ws);
        assert!(s.powrush_net.may_outbound_ws());
        assert!(!s.opens_listen_socket());
        assert!(!s.title_online_enabled());
        assert_eq!(s.mode, NetMode::LoopbackDev);
        assert!(s.mode.peer_count_for_peace_boot().is_none());
        assert!(!s.mode.title_online_enabled());
        assert!(!NetMode::Online.title_online_enabled());
        // Title Online row remains honest grey — Settings/env is the door.
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!online_row_is_honest_disabled(ONLINE_STUB_LABEL, true));
    }

    #[test]
    fn lan_off_boots_like_today_no_listen_no_outbound() {
        let s = SessionNetMode::from_lan_and_env("off", None);
        assert_eq!(s.mode, NetMode::Offline);
        assert!(!s.outbound_ws);
        assert!(s.lan_listen.is_none());
        assert!(!s.opens_listen_socket());
        assert!(!s.title_online_enabled());
        assert!(s.mode.peer_count_for_peace_boot().is_none());
        assert!(online_row_is_honest_disabled(
            ONLINE_STUB_LABEL,
            s.title_online_enabled()
        ));
    }

    #[test]
    fn lan_loopback_reuses_f8_localhost_title_online_does_not_bind() {
        let s = SessionNetMode::from_lan_and_env("loopback", None);
        assert_eq!(s.powrush_net, PowrushNet::Localhost);
        assert!(s.outbound_ws);
        assert!(!s.opens_listen_socket());
        assert!(!s.title_online_enabled());
        let addr = s.lan_listen.expect("127.0.0.1 listen permit");
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
        assert_eq!(addr.port(), 7788);
        assert_eq!(s.shard_url, "ws://127.0.0.1:7788");
        // Unknown / on does not open the door.
        let off = SessionNetMode::from_lan_and_env("on", Some("on"));
        assert!(!off.outbound_ws);
        assert!(off.lan_listen.is_none());
        assert!(!off.title_online_enabled());
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    // NET-MODE-EDGE-TESTS-1: `sync_lan_door_from_settings` and the constructors around it.
    // Tests only. The system reads `POWRUSH_NET` itself, so every expectation here is computed
    // from the same variable the system sees and no test sets or clears it.
    use bevy::ecs::system::RunSystemOnce;
    use shared::hex_listen::DEFAULT_LOCALHOST_LISTEN;

    fn nme1_env() -> Option<String> {
        std::env::var("POWRUSH_NET").ok()
    }

    fn nme1_settings(lan: &str) -> LocalSettingsState {
        let mut state = LocalSettingsState {
            inner: shared::local_settings::LocalSettings::default(),
            dirty: false,
        };
        state.inner.lan = lan.to_string();
        state
    }

    fn nme1_bind(hex_id: &str) -> LivedHourBind {
        let mut bind = LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        };
        bind.climate.hex_id = hex_id.to_string();
        bind
    }

    fn nme1_world(lan: &str, bind: Option<LivedHourBind>, net: SessionNetMode) -> World {
        let mut world = World::new();
        world.insert_resource(nme1_settings(lan));
        world.insert_resource(net);
        world.init_resource::<LanLoopbackShare>();
        if let Some(bind) = bind {
            world.insert_resource(bind);
        }
        world
    }

    fn nme1_once(world: &mut World) {
        world.run_system_once(sync_lan_door_from_settings).unwrap();
    }

    fn nme1_want(lan: &str) -> SessionNetMode {
        SessionNetMode::from_lan_and_env(lan, nme1_env().as_deref())
    }

    fn nme1_same(a: &SessionNetMode, b: &SessionNetMode) -> bool {
        a.mode == b.mode
            && a.powrush_net == b.powrush_net
            && a.outbound_ws == b.outbound_ws
            && a.lan_listen == b.lan_listen
    }

    #[test]
    fn nme1_constructors_follow_the_flag_and_the_lan_door_wins_over_env() {
        // The Default impl is the env-driven constructor.
        let default = SessionNetMode::default();
        let from_env = SessionNetMode::from_powrush_net(shared::hex_listen::parse_powrush_net());
        assert!(nme1_same(&default, &from_env));
        // Both constructors name the loopback shard url, never a public one.
        for net in [PowrushNet::Off, PowrushNet::Localhost] {
            let s = SessionNetMode::from_powrush_net(net);
            assert_eq!(s.shard_url, default_localhost_shard_url());
            assert!(s.shard_url.contains("127.0.0.1"));
            assert!(
                s.lan_listen.is_none(),
                "from a bare flag there is no listen permit"
            );
        }
        // LAN off: the env decides, and a listen permit never appears.
        for (env, outbound) in [
            (None, false),
            (Some("off"), false),
            (Some("on"), false),
            (Some("localhost"), true),
            (Some(" LocalHost "), true),
            (Some("127.0.0.1"), true),
        ] {
            let s = SessionNetMode::from_lan_and_env("off", env);
            assert_eq!(
                (s.outbound_ws, s.lan_listen.is_none()),
                (outbound, true),
                "{env:?}"
            );
            assert_eq!(
                s.mode,
                if outbound {
                    NetMode::LoopbackDev
                } else {
                    NetMode::Offline
                },
                "{env:?}"
            );
            assert!(!s.title_online_enabled() && !s.opens_listen_socket());
        }
        // LAN loopback beats an env of off, in any case or padding, and carries the permit.
        for lan in ["loopback", "LOOPBACK", "  Loopback  "] {
            let s = SessionNetMode::from_lan_and_env(lan, Some("off"));
            assert!(s.outbound_ws && s.mode == NetMode::LoopbackDev, "{lan:?}");
            let addr = s.lan_listen.expect("permit");
            assert!(addr.ip().is_loopback() && !addr.ip().is_unspecified());
            assert_eq!(addr, DEFAULT_LOCALHOST_LISTEN.parse().unwrap());
        }
        // Any other LAN value is off: no permit, and the env alone decides.
        for lan in ["", "on", "0.0.0.0", "lan", "public"] {
            let s = SessionNetMode::from_lan_and_env(lan, None);
            assert!(
                !s.outbound_ws && s.lan_listen.is_none() && s.mode == NetMode::Offline,
                "{lan:?}"
            );
        }
    }

    #[test]
    fn nme1_lan_off_clears_a_prepared_payload_and_leaves_none_alone() {
        let mut world = nme1_world(
            "off",
            Some(nme1_bind("nme1-hex")),
            SessionNetMode::default(),
        );
        world.resource_mut::<LanLoopbackShare>().payload = Some("{\"stale\":true}".into());
        nme1_once(&mut world);
        assert_eq!(world.resource::<LanLoopbackShare>().payload, None);
        nme1_once(&mut world);
        assert_eq!(world.resource::<LanLoopbackShare>().payload, None);
        assert!(nme1_same(
            world.resource::<SessionNetMode>(),
            &nme1_want("off")
        ));
    }

    #[test]
    fn nme1_loopback_prepares_the_payload_from_the_bound_climate() {
        // No lived-hour bind: nothing to share, so no payload, and the door is still set.
        let mut world = nme1_world(
            "loopback",
            None,
            SessionNetMode::from_powrush_net(PowrushNet::Off),
        );
        nme1_once(&mut world);
        assert_eq!(world.resource::<LanLoopbackShare>().payload, None);
        let net = world.resource::<SessionNetMode>();
        assert!(net.outbound_ws && net.mode == NetMode::LoopbackDev && net.lan_listen.is_some());
        assert!(!net.title_online_enabled());
        // With a bind: a JSON-shaped payload that carries the climate's hex id.
        let mut world = nme1_world(
            "loopback",
            Some(nme1_bind("nme1-hex")),
            SessionNetMode::default(),
        );
        nme1_once(&mut world);
        let payload = world
            .resource::<LanLoopbackShare>()
            .payload
            .clone()
            .expect("payload prepared");
        assert!(
            payload.trim_start().starts_with('{') && payload.contains("nme1-hex"),
            "{payload}"
        );
        let lower = payload.to_ascii_lowercase();
        assert!(
            !lower.contains("peer_count")
                && !lower.contains("player_count")
                && !lower.contains("0.0.0.0")
        );
        // A blank hex id falls back to the local hex rather than an empty name.
        let mut world = nme1_world("loopback", Some(nme1_bind("  ")), SessionNetMode::default());
        nme1_once(&mut world);
        let blank = world
            .resource::<LanLoopbackShare>()
            .payload
            .clone()
            .expect("payload prepared");
        assert!(blank.trim_start().starts_with('{'));
        // Leaving loopback drops it again.
        world.resource_mut::<LocalSettingsState>().inner.lan = "off".into();
        nme1_once(&mut world);
        assert_eq!(world.resource::<LanLoopbackShare>().payload, None);
        assert!(nme1_same(
            world.resource::<SessionNetMode>(),
            &nme1_want("off")
        ));
    }

    #[test]
    fn nme1_a_stale_net_is_corrected_whichever_field_is_off() {
        let want = nme1_want("loopback");
        let stale: [(&str, fn(&mut SessionNetMode)); 4] = [
            ("mode", |s| s.mode = NetMode::Offline),
            ("powrush_net", |s| s.powrush_net = PowrushNet::Off),
            ("outbound_ws", |s| s.outbound_ws = false),
            ("lan_listen", |s| s.lan_listen = None),
        ];
        for (field, break_it) in stale {
            let mut net = nme1_want("loopback");
            break_it(&mut net);
            assert!(!nme1_same(&net, &want), "{field}: fixture differs");
            let mut world = nme1_world("loopback", None, net);
            nme1_once(&mut world);
            assert!(
                nme1_same(world.resource::<SessionNetMode>(), &want),
                "{field}"
            );
        }
        // Going the other way: a loopback net with LAN now off falls back to the env result.
        let mut world = nme1_world("off", None, nme1_want("loopback"));
        nme1_once(&mut world);
        assert!(nme1_same(
            world.resource::<SessionNetMode>(),
            &nme1_want("off")
        ));
        assert!(world.resource::<SessionNetMode>().lan_listen.is_none());
    }

    #[test]
    fn nme1_the_door_and_payload_are_written_only_when_they_change() {
        #[derive(Resource, Default)]
        struct Seen(Vec<(bool, bool)>);
        fn probe(net: Res<SessionNetMode>, share: Res<LanLoopbackShare>, mut seen: ResMut<Seen>) {
            seen.0.push((net.is_changed(), share.is_changed()));
        }
        let mut world = nme1_world(
            "loopback",
            Some(nme1_bind("nme1-hex")),
            nme1_want("loopback"),
        );
        world.init_resource::<Seen>();
        let mut schedule = Schedule::default();
        schedule.add_systems((sync_lan_door_from_settings, probe).chain());
        for _ in 0..3 {
            schedule.run(&mut world);
        }
        let seen = &world.resource::<Seen>().0;
        // The net already matched, so it is never rewritten; the payload is written once.
        assert_eq!(
            seen.iter().map(|s| s.0).collect::<Vec<_>>(),
            [true, false, false],
            "{seen:?}"
        );
        assert_eq!(
            seen.iter().map(|s| s.1).collect::<Vec<_>>(),
            [true, false, false],
            "{seen:?}"
        );
        // LAN off with nothing prepared: no write at all after the first frame.
        let mut world = nme1_world("off", None, nme1_want("off"));
        world.init_resource::<Seen>();
        let mut schedule = Schedule::default();
        schedule.add_systems((sync_lan_door_from_settings, probe).chain());
        for _ in 0..3 {
            schedule.run(&mut world);
        }
        assert_eq!(
            world.resource::<Seen>().0[1..],
            [(false, false), (false, false)]
        );
    }

    #[test]
    fn nme1_the_plugin_registers_both_resources_and_the_system() {
        let mut app = App::new();
        app.insert_resource(nme1_settings("loopback"))
            .add_plugins(NetModePlugin);
        assert!(
            app.world().contains_resource::<SessionNetMode>()
                && app.world().contains_resource::<LanLoopbackShare>()
        );
        app.update();
        let net = app.world().resource::<SessionNetMode>();
        assert!(
            net.outbound_ws && net.lan_listen.is_some(),
            "the system ran and opened the loopback door"
        );
        assert!(!net.title_online_enabled());
    }

    /// LEAD-TESTS-1 (Lead add-on; AMEND-133 gap `net_mode.rs:46` and `:114`). With `POWRUSH_NET=localhost`, the
    /// env-driven Default and the LAN-off door both open the localhost door. No test sets the variable in this
    /// process: the check runs in a child copy of this test binary that gets the variable at spawn, so no other
    /// test can see it.
    #[test]
    fn lt1_powrush_net_localhost_reaches_default_and_the_lan_door() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["net_mode::tests::lt1_child_localhost_env", "--exact", "--test-threads=1"])
            .env("POWRUSH_NET", "localhost")
            .env("LT1_NET_CHILD", "1")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{text}{}", String::from_utf8_lossy(&out.stderr));
        assert!(text.contains("1 passed"), "the child test ran: {text}");
    }

    /// LEAD-TESTS-1, the child half. A no-op unless spawned by the test above (`LT1_NET_CHILD=1`).
    #[test]
    fn lt1_child_localhost_env() {
        if std::env::var("LT1_NET_CHILD").as_deref() != Ok("1") {
            return;
        }
        assert_eq!(SessionNetMode::default().powrush_net, PowrushNet::Localhost, "Default reads POWRUSH_NET");
        let mut world = nme1_world("off", None, SessionNetMode::from_powrush_net(PowrushNet::Off));
        nme1_once(&mut world);
        assert_eq!(world.resource::<SessionNetMode>().powrush_net, PowrushNet::Localhost, "the LAN-off door reads POWRUSH_NET");
    }
}
