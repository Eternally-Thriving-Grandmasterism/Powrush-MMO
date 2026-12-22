//! NET-PREDICT-PERSIST-1 — client wiring for the shared authoritative sim.
//!
//! Registers the shared loopback sim module with the client. It adds no UI,
//! no keybind, no socket and no listener: Title Online stays grey and the
//! default boot is unchanged. The resource records the wire contract the
//! client would speak once Sherif authorizes live online.

use bevy::prelude::*;
use shared::net_predict_persist::{TICK_HZ, WIRE_PROTOCOL_ID, WIRE_REV};

/// The loopback contract this client build carries.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct NetPredictPersistContract {
    pub protocol_id: &'static str,
    pub wire_rev: u32,
    pub tick_hz: u32,
    /// Always false on this card: nothing goes online.
    pub online: bool,
}

impl Default for NetPredictPersistContract {
    fn default() -> Self {
        Self {
            protocol_id: WIRE_PROTOCOL_ID,
            wire_rev: WIRE_REV,
            tick_hz: TICK_HZ,
            online: false,
        }
    }
}

pub struct NetPredictPersistPlugin;

impl Plugin for NetPredictPersistPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NetPredictPersistContract::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npp1_client_contract_is_loopback_only_and_offline() {
        let c = NetPredictPersistContract::default();
        assert_eq!(c.protocol_id, "powrush.sim.v1");
        assert_eq!((c.wire_rev, c.tick_hz), (1, 20));
        assert!(!c.online);
        let mut app = App::new();
        app.add_plugins(NetPredictPersistPlugin);
        assert_eq!(
            app.world().resource::<NetPredictPersistContract>(),
            &NetPredictPersistContract::default()
        );
    }
}
