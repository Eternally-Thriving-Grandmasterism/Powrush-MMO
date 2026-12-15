/*!
 * Living Freshness — v22.9.0
 *
 * ARK spoilage teaches order-of-operations. Here the unused vitality
 * composts back into the web and a nearby node. No health drain.
 *
 * Climate: Depths keep it (0.55×). Horizon lets it go (1.35×).
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::harvest_feel::SoftRbePool;
use crate::human_inventory::HumanInventory;
use crate::living_ecology::PersistentWeb;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::mercy_harvest_nodes::{apply_node_tend, MercyHarvestNode, NearbyMercyNode};

const AGE_BEFORE_RETURN: f32 = 48.0;
const RETURN_CHUNK: f32 = 0.35;

#[derive(Resource, Debug)]
pub struct LivingFreshness {
    pub age: f32,
    pub returns: u32,
    pub first_return_lived: bool,
}

impl Default for LivingFreshness {
    fn default() -> Self {
        Self {
            age: 0.0,
            returns: 0,
            first_return_lived: false,
        }
    }
}

pub struct LivingFreshnessPlugin;

impl Plugin for LivingFreshnessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LivingFreshness>()
            .add_systems(Update, compost_unused_vitality);
    }
}

fn climate_mul(realm: Option<u8>) -> f32 {
    match realm {
        Some(3) => 0.55,
        Some(4) | Some(1) => 1.35,
        Some(2) => 0.85,
        _ => 1.0,
    }
}

fn compost_line(in_range: bool, name: Option<&str>) -> String {
    match (in_range, name) {
        (true, Some(n)) => format!("vitality went home to the {}", crate::player_words::player_name(n)),
        _ => "vitality went home to the web".to_string(),
    }
}

fn compost_unused_vitality(
    time: Res<Time>,
    realm: Res<SoftPlayerRealm>,
    nearby: Res<NearbyMercyNode>,
    mut fresh: ResMut<LivingFreshness>,
    mut pool: ResMut<SoftRbePool>,
    mut web: ResMut<PersistentWeb>,
    mut inv: ResMut<HumanInventory>,
    mut nodes: Query<&mut MercyHarvestNode>,
) {
    if pool.vitality < 0.45 {
        fresh.age = (fresh.age - time.delta_secs() * 0.4).max(0.0);
        return;
    }
    fresh.age += time.delta_secs() * climate_mul(realm.current);
    if fresh.age < AGE_BEFORE_RETURN {
        return;
    }
    fresh.age = 0.0;
    let chunk = pool.vitality.min(RETURN_CHUNK);
    if chunk <= 0.0 {
        return;
    }
    pool.vitality -= chunk;
    web.thread_strength = (web.thread_strength + chunk * 0.08).min(1.0);
    if let Some(entity) = nearby.entity {
        if let Ok(mut node) = nodes.get_mut(entity) {
            if nearby.in_range {
                apply_node_tend(&mut node);
            }
        }
    }
    fresh.returns = fresh.returns.saturating_add(1);
    inv.pickup_until = time.elapsed_secs_f64() + 2.4;
    inv.pickup_line = compost_line(nearby.in_range, nearby.name.as_deref());
    if !fresh.first_return_lived {
        fresh.first_return_lived = true;
        info!(target: "powrush::freshness", "first compost — carry wants to move");
    }
}

#[cfg(test)]
mod tests {
    use super::compost_line;

    /// TEND-FEEL-1 — the compost line says the player's one name for a yard glow, never its internal name.
    #[test]
    fn tf8_compost_line_says_glow_for_the_yard_glows() {
        for internal in ["Sanctuary ember", "Horizon seed"] {
            assert_eq!(compost_line(true, Some(internal)), "vitality went home to the glow");
        }
        assert_eq!(compost_line(true, Some("Verdant well")), "vitality went home to the Verdant well");
    }

    #[test]
    fn compost_line_names_node_only_in_range() {
        assert_eq!(
            compost_line(true, Some("Verdant well")),
            "vitality went home to the Verdant well"
        );
        let far = compost_line(false, Some("Verdant well"));
        assert_eq!(far, "vitality went home to the web");
        assert!(!far.contains("Verdant"));
        assert!(!far.contains("grove"));
        assert_eq!(compost_line(true, None), "vitality went home to the web");
    }

    // LIVING-FRESHNESS-COMPOST-EDGE-TESTS-1: climate rate, wake-up edge, chunk, caps and the
    // in-range tend, driven through the real system. Tests only.
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    struct Run {
        realm: Option<u8>,
        vitality: f32,
        age: f32,
        secs: f32,
        in_range: bool,
        node_vitality: Option<f32>,
        web: f32,
        returns: u32,
        lived: bool,
    }

    impl Default for Run {
        fn default() -> Self {
            Run {
                realm: None,
                vitality: 1.0,
                age: 0.0,
                secs: 1.0,
                in_range: false,
                node_vitality: None,
                web: 0.5,
                returns: 0,
                lived: false,
            }
        }
    }

    fn run(r: Run) -> (World, Option<Entity>) {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(r.secs));
        world.insert_resource(time);
        world.insert_resource(SoftPlayerRealm { current: r.realm });
        world.insert_resource(SoftRbePool {
            vitality: r.vitality,
            ..Default::default()
        });
        world.insert_resource(PersistentWeb {
            thread_strength: r.web,
        });
        world.insert_resource(HumanInventory::default());
        world.insert_resource(LivingFreshness {
            age: r.age,
            returns: r.returns,
            first_return_lived: r.lived,
        });
        let node = r.node_vitality.map(|v| {
            world
                .spawn(MercyHarvestNode {
                    name: "Verdant well",
                    climate_id: 0,
                    vitality: v,
                    harvests: 0,
                    pulse: 0.0,
                })
                .id()
        });
        world.insert_resource(NearbyMercyNode {
            entity: node,
            name: node.map(|_| "Verdant well"),
            distance: 1.0,
            in_range: r.in_range,
            nodes_exist: node.is_some(),
            last_harvested: None,
        });
        world.run_system_once(compost_unused_vitality).unwrap();
        (world, node)
    }

    fn fresh(w: &World) -> &LivingFreshness {
        w.resource::<LivingFreshness>()
    }

    #[test]
    fn lfc1_climate_rates_are_pinned() {
        for (realm, mul) in [
            (Some(3), 0.55),
            (Some(4), 1.35),
            (Some(1), 1.35),
            (Some(2), 0.85),
            (None, 1.0),
            (Some(0), 1.0),
            (Some(5), 1.0),
            (Some(255), 1.0),
        ] {
            assert_eq!(climate_mul(realm), mul, "{realm:?}");
        }
        assert!(
            climate_mul(Some(3)) < climate_mul(Some(2))
                && climate_mul(Some(2)) < climate_mul(None)
                && climate_mul(None) < climate_mul(Some(4))
        );
    }

    #[test]
    fn lfc1_low_vitality_cools_age_and_never_composts() {
        let (w, _) = run(Run {
            vitality: 0.44,
            age: 10.0,
            secs: 5.0,
            realm: Some(4),
            ..Default::default()
        });
        assert!(
            (fresh(&w).age - 8.0).abs() < 1e-4,
            "cools by 0.4 per second, no climate: {}",
            fresh(&w).age
        );
        assert_eq!(fresh(&w).returns, 0);
        assert_eq!(w.resource::<SoftRbePool>().vitality, 0.44);
        assert_eq!(w.resource::<PersistentWeb>().thread_strength, 0.5);
        assert!(w.resource::<HumanInventory>().pickup_line.is_empty());
        let (w, _) = run(Run {
            vitality: 0.0,
            age: 1.0,
            secs: 5.0,
            ..Default::default()
        });
        assert_eq!(fresh(&w).age, 0.0, "age floors at zero");
        let (w, _) = run(Run {
            vitality: 0.1,
            age: 100.0,
            secs: 1.0,
            ..Default::default()
        });
        assert!(
            (fresh(&w).age - 99.6).abs() < 1e-3 && fresh(&w).returns == 0,
            "a cool hand never returns, even past the age"
        );
    }

    #[test]
    fn lfc1_vitality_gate_is_inclusive_at_045() {
        let (w, _) = run(Run {
            vitality: 0.45,
            age: 0.0,
            secs: 3.0,
            ..Default::default()
        });
        assert!(
            (fresh(&w).age - 3.0).abs() < 1e-5,
            "0.45 still ages: {}",
            fresh(&w).age
        );
        let (w, _) = run(Run {
            vitality: 0.4499,
            age: 0.0,
            secs: 3.0,
            ..Default::default()
        });
        assert_eq!(fresh(&w).age, 0.0);
    }

    #[test]
    fn lfc1_return_waits_for_the_age_and_climate_sets_the_pace() {
        // (realm, secs just short, secs just enough)
        for (realm, short, enough) in [
            (None, 47.0, 48.0),
            (Some(3), 80.0, 88.0),
            (Some(4), 35.0, 36.0),
            (Some(2), 56.0, 57.0),
        ] {
            let (w, _) = run(Run {
                realm,
                secs: short,
                ..Default::default()
            });
            assert_eq!(fresh(&w).returns, 0, "{realm:?} at {short}s");
            assert!(fresh(&w).age > 0.0);
            let (w, _) = run(Run {
                realm,
                secs: enough,
                ..Default::default()
            });
            assert_eq!(fresh(&w).returns, 1, "{realm:?} at {enough}s");
        }
        // The age is carried, not restarted, and the threshold is inclusive.
        let (w, _) = run(Run {
            age: 47.0,
            secs: 1.0,
            ..Default::default()
        });
        assert_eq!(fresh(&w).returns, 1);
    }

    #[test]
    fn lfc1_return_takes_one_chunk_and_resets() {
        let (w, node) = run(Run {
            vitality: 1.0,
            age: 47.5,
            secs: 1.0,
            ..Default::default()
        });
        assert!(node.is_none());
        let f = fresh(&w);
        assert_eq!((f.returns, f.age, f.first_return_lived), (1, 0.0, true));
        assert!(
            (w.resource::<SoftRbePool>().vitality - 0.65).abs() < 1e-5,
            "one 0.35 chunk"
        );
        assert!((w.resource::<PersistentWeb>().thread_strength - (0.5 + 0.35 * 0.08)).abs() < 1e-5);
        let inv = w.resource::<HumanInventory>();
        assert_eq!(inv.pickup_line, "vitality went home to the web");
        assert!(
            (inv.pickup_until - (1.0 + 2.4)).abs() < 1e-4,
            "line shows 2.4s from now: {}",
            inv.pickup_until
        );
        // The smallest hand that composts still gives a whole chunk and keeps the remainder.
        let (w, _) = run(Run {
            vitality: 0.45,
            age: 48.0,
            ..Default::default()
        });
        assert!((w.resource::<SoftRbePool>().vitality - 0.10).abs() < 1e-5);
        // The thread is capped at 1.0.
        let (w, _) = run(Run {
            web: 0.99,
            age: 48.0,
            ..Default::default()
        });
        assert_eq!(w.resource::<PersistentWeb>().thread_strength, 1.0);
        // The counter never wraps; a lived first return stays lived.
        let (w, _) = run(Run {
            returns: u32::MAX,
            lived: true,
            age: 48.0,
            ..Default::default()
        });
        assert_eq!(
            (fresh(&w).returns, fresh(&w).first_return_lived),
            (u32::MAX, true)
        );
    }

    #[test]
    fn lfc1_nearby_node_is_tended_only_in_range_and_never_panics() {
        let mut reference = MercyHarvestNode {
            name: "Verdant well",
            climate_id: 0,
            vitality: 0.5,
            harvests: 0,
            pulse: 0.0,
        };
        apply_node_tend(&mut reference);
        let (mut w, node) = run(Run {
            age: 48.0,
            in_range: true,
            node_vitality: Some(0.5),
            ..Default::default()
        });
        let n = w.get::<MercyHarvestNode>(node.unwrap()).unwrap();
        assert_eq!((n.vitality, n.pulse), (reference.vitality, reference.pulse));
        assert_eq!(
            w.resource::<HumanInventory>().pickup_line,
            "vitality went home to the Verdant well"
        );
        let (w2, node2) = run(Run {
            age: 48.0,
            in_range: false,
            node_vitality: Some(0.5),
            ..Default::default()
        });
        let n = w2.get::<MercyHarvestNode>(node2.unwrap()).unwrap();
        assert_eq!((n.vitality, n.pulse), (0.5, 0.0), "out of range: untouched");
        assert_eq!(
            w2.resource::<HumanInventory>().pickup_line,
            "vitality went home to the web"
        );
        assert_eq!(fresh(&w2).returns, 1, "the compost still happens");
        // A full node stays at 1.0.
        let (w3, node3) = run(Run {
            age: 48.0,
            in_range: true,
            node_vitality: Some(0.95),
            ..Default::default()
        });
        assert_eq!(
            w3.get::<MercyHarvestNode>(node3.unwrap()).unwrap().vitality,
            1.0
        );
        // A node that is gone (entity despawned) is skipped without a panic.
        let node = node.unwrap();
        w.despawn(node);
        w.insert_resource(LivingFreshness {
            age: 48.0,
            ..LivingFreshness::default()
        });
        w.insert_resource(SoftRbePool {
            vitality: 1.0,
            ..Default::default()
        });
        w.run_system_once(compost_unused_vitality).unwrap();
        assert_eq!(fresh(&w).returns, 1);
    }
}
