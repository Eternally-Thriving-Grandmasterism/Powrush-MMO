//! Powrush-MMO lived first hour.
//!
//! One human, one machine. Network, simulation crate, GPU-test spheres, and
//! Steam-as-blocker stay off this graph. Contact: info@Rathor.ai

use bevy::prelude::*;

pub mod lived_hour_support;
pub mod lived_hour_bind;
pub mod hour_sacred;
pub mod hour_two_resume;
pub mod ui_above_world;
pub mod hud_anchor_registry;
pub mod hud_presets;
pub mod hud_edit_mode;
pub mod title_screen;
pub mod age_gate;
pub mod licences_screen;
pub mod hex_travel;
pub mod depths_landing;
pub mod the_well_hub;
pub mod taun_hub;
pub mod brood_spire_hub;
pub mod stalactite_city_hub;
pub mod hub_liaisons;
pub mod unbound_camp; // UNBOUND-CAMP-1: canon Unbound camp and Camp Keeper in Abyssal Depths
pub mod salvage_compact; // SALVAGE-COMPACT-1: Rustgate outpost and Salvage Broker on the Threshold shelf fringe, Heartwood
pub mod bladehold; // BLADEHOLD-1: Bladehold stronghold of the Korrath Broken-Blade Warband in Abyssal Depths
pub mod hub_arrival_banner; // HUB-ARRIVAL-BANNER-1: zone entry banner for realms and capital hubs
pub mod quest_the_well; // QUEST-THE-WELL-1: Prism Choir Stations with the Prism Choir Liaison in The Well
pub mod quest_taun; // QUEST-TAUN-1: Nexus Relay Beacons with the Relay Captain in TAUN
pub mod quest_tbs; // QUEST-TBS-1: Psionic Relay Nodes with the Dominion Commander in TBS
pub mod quest_stalactite; // QUEST-STALACTITE-1: Conduit Relay Check with the Frame Steward in Stalactite City
pub mod quest_unbound; // UNBOUND-QUEST-1: Unbound Salvage with the Camp Keeper at the Unbound Camp in Depths
pub mod heartwood_lip;
pub mod heartwood_wards;
pub mod heartwood_plaque;
pub mod wellsworn;
pub mod local_settings;
pub mod vertical_factory;
pub mod coop_voice;
pub mod infra_spill;
pub mod ledger_bind;
pub mod fabricator;
pub mod embassy;
pub mod war_week;
pub mod crownstone;
pub mod species_redemption;
pub mod hybrid_matrix;
pub mod compass;
pub mod skirmish_well;
pub mod input;
pub mod touch_controls;
pub mod soft_play_bindings;
pub mod first_session_guidance;
pub mod first_hour_camera;
pub mod harvest_feel;
pub mod peace_audio;
pub mod move_sfx;
pub mod sfx_core; // SFX-CORE-1
pub mod feel_move;
pub mod first_harvest_epiphany;
pub mod mercy_harvest_nodes;
pub mod climate_visible;
pub mod shard_climate;
pub mod net_mode;
pub mod sim_tick; // SIM-TICK-1: shared fixed tick and seeded RNG resources
pub mod climate_script;
pub mod human_inventory;
pub mod item_link;
pub mod local_session_persist;
pub mod wood_expedition;
pub mod yard_regrowth;
pub mod lived_sim_bridge;
pub mod local_sovereign_session;
pub mod living_practice_loop;
pub mod rbe_allocate_choice;
pub mod thriving_moments;
pub mod human_soft_panels;
pub mod creator_preview;
pub mod hero_armour;
pub mod stone_foliage_clear;
pub mod hud_first_run; // HUD-FIRST-RUN-POLISH-1
pub mod hud_scale; // HUD-SCALE-1
pub mod human_presence;
pub mod first_whisper;
pub mod local_human_sim;
pub mod player_lineage;
pub mod living_ecology;
pub mod character_shapes;
pub mod prop_shapes;
pub mod painterly_mat;
pub mod painterly_shader;
pub mod sky_backdrop;
pub mod terrain;
pub mod collide;
pub mod vegetation;
pub mod water;
pub mod living_body;
pub mod skill_xp;
pub mod combat_core;
pub mod foe_body;
pub mod foe_plate;
pub mod combat_bars;
pub mod class_kits;
pub mod difficulty;
pub mod grazer;
pub mod droid;
pub mod combat_text;
pub mod run_ledger;
pub mod loot_drops;
pub mod loot_glow;
pub mod waypoint;
pub mod hit_xp; // HIT-XP-1: damage-scaled hit XP with anti-farm caps
pub mod level_up; // HIT-XP-1: the level-up chime, golden column and toast
pub mod fight_end; // FIGHT-END-1: the defeat beat and the find gem on the ground
pub mod find_label; // FIND-PICKUP-1: the find gems floating name and E Take
pub mod cell_rack; // CELL-RACK-1: the Power Cell Rack on the Threshold shelf fringe, Heartwood
pub mod ledge_ramps; // LEDGE-ESCAPE-1: stepped stone ramps through the Sanctuary court riser
pub mod hunt_skin; // HUNT-SKIN-1: a Prowler's body to skin for Hide, a Sentry's Scrap to take
pub mod ore_vein; // ORE-VEIN-1: ore veins to mine for Ore, the Mining skill
pub mod forge;
pub mod world_props; // WORLD-PROPS-GROUND-1: stylized Forge, Ore Vein and courtyard trim pads
pub mod loot_plus; // LOOT-PLUS-1: Conquer Online +1/+2 drops & Temper +N combine
pub mod combat_vfx; // COMBAT-VFX-WEAPON-1: held weapon, +N glow, slash arc and hit sparks
pub mod combat_feel_vfx; // COMBAT-FEEL-VFX-1: kinetic slash, impact hitstop/recoil, floaters & kill dissolve
pub mod cam_move_polish; // CAM-MOVE-POLISH-1: look-ahead, eased zoom + pitch coupling, footing & footstep dust
pub mod atmos_light_sky; // ATMOS-LIGHT-SKY-1: vivid sky dome, sun disc, 3-phase mood lighting & horizon fog
pub mod water_weather; // WATER-WEATHER-1: animated Sanctuary water shimmer, foam, glint & living weather
pub mod audio_ambience_music; // AUDIO-AMBIENCE-MUSIC-1: zone ambience, music beds, weather audio & SFX mix
pub mod anim_pipeline; // ANIM-PIPELINE-1: unified glTF & procedural animation pipeline + locomotion/combat state machine
pub mod ui_tooltip_compare; // UI-TOOLTIP-COMPARE-1: regal Inventory item tooltips & equipped comparison
pub mod keybind_remap; // KEYBIND-REMAP-1: regal Keybinds panel, live remapping + persistence
pub mod map_minimap;
pub mod resource_belts; // RESOURCE-BELTS-1: strategic resource belts overlay on the World Map
pub mod codex_bestiary; // CODEX-BESTIARY-1: regal Codex & Bestiary panel (X)
pub mod aim_assist; // AIM-ASSIST-1: smart aim assist and Titan Quest-style cast feel
pub mod guild_substyle; // GUILD-SUBSTYLE-1: racial sub-faction group styles
pub mod guild_group; // GUILD-GROUP-UNIFIED-1: unified group system and real-time diplomacy
pub mod guild_command_deck; // GUILD-COMMAND-DECK-1: earned Command Deck progression, rank-aware welcome & regional logistics
pub mod endgame_loop; // ENDGAME-LOOP-1: Weekly Guild War strongholds & Instanced Expeditions
pub mod endgame_arena; // ENDGAME-ARENA-1: Playable 3D Instanced Expeditions & Stronghold Skirmishes
pub mod world_stream_lod; // WORLD-STREAM-LOD-1: deterministic chunk streaming, hysteresis LOD & biome-logical clusters
pub mod ui_modal_esc; // UI-MODAL-ESC-1: one modal at a time, Esc closes only the open modal
pub mod net_predict_persist; // NET-PREDICT-PERSIST-1: loopback authoritative sim contract (no UI, no socket)
pub mod npc_dialogue_portrait; // NPC-DIALOGUE-PORTRAIT-1: regal NPC Dialogue & Portrait panel + living-hub greeting
pub mod racial_starters; // RACIAL-STARTERS-1: per-peoples starting flavour and narrated homeland flyover intro
pub mod salvage; // SALVAGE-1: Inventory salvage & distinct high-quality double-confirm
pub mod gear_power; // GEAR-FELT-1: felt combat power from equipped crafted gear and named finds
pub mod tend_feel; // TEND-FEEL-1: the tend's gold halo, rising motes and soft rising note
pub mod player_words; // JOURNEY-CLEAN-1: is_player_text, the seed of the plain-words guard
pub mod reveal; // GOALS-ALWAYS-1: the reveal-ladder table (G11) and its saved rung
pub mod homeland; // HOMELAND-PILOT-1 (co-direction card 3, Q12 c): the Human homeland dressed into the yard, with a four-step first chain
pub mod starting_quests; // QUEST-SANCTUARY-1: per-peoples starting-zone quest registry & Sanctuary 3-quest opening chain
pub mod worker_droid; // WORKER-DROID-1: earnable Sanctuary Mining Worker Droid crafted at the Forge
pub mod living_freshness;
pub mod living_day;
pub mod companion_bond;
pub mod flow_weather;
pub mod abundance_journey_echo;
pub mod goals_book;
pub mod world_answer;
pub mod lattice_flow_share;
pub mod climate_plane;
pub mod stone_ground;
pub mod ultra_env;
pub mod ultra_paint;
pub mod light_gen;
pub mod hands_memory;
pub mod foundation_lattice;
pub mod resonance_flavors;
pub mod mercy_transporters;
pub mod steam_abundance_mirror;
pub mod ui_font;
pub mod ui_kit;
pub mod race_ui_theme;
pub mod ui_theme;
pub mod ui_frame;
pub mod launch_menu;
pub mod loading_lines;
pub mod loading_screen;
pub mod frame_pace;
#[cfg(test)] mod entity_policy;
#[cfg(test)] mod world_rules_check;
#[cfg(test)] mod keys_namehouse_repro;
#[cfg(test)] mod menu_harness;
pub mod boot_splash;

/// CARD CLIENT-ENV-LOCK-1 — one process-wide lock for `POWRUSH_USER_DIR` in `--lib` tests.
#[cfg(test)]
pub(crate) mod test_env {
    std::thread_local! {
        static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    pub(crate) static USER_DIR_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Held for the whole span where the user-dir override is set.
    /// Same-thread reentry lets `write_hour_set` run while the setter still holds it.
    #[must_use]
    pub(crate) struct UserDirEnvGuard {
        guard: Option<std::sync::MutexGuard<'static, ()>>,
    }

    pub(crate) fn lock() -> UserDirEnvGuard {
        debug_assert!(!std::thread::current().name().is_some_and(|n| n.contains("Task Pool") || n.starts_with("TaskPool (")),
            "CI-HANG-1: test_env::lock() on a Bevy pool worker; call crate::test_env::single_thread on this test App");
        DEPTH.with(|depth| {
            let n = depth.get();
            if n == 0 {
                let guard = USER_DIR_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                depth.set(1);
                UserDirEnvGuard { guard: Some(guard) }
            } else {
                depth.set(n + 1);
                UserDirEnvGuard { guard: None }
            }
        })
    }

    impl Drop for UserDirEnvGuard {
        fn drop(&mut self) {
            DEPTH.with(|depth| {
                let n = depth.get();
                if n > 0 {
                    depth.set(n - 1);
                }
            });
        }
    }

    pub(crate) static BEVY_ASSET_ROOT_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Set `BEVY_ASSET_ROOT` for the closure only; restores on return or panic. Serialized across tests.
    pub(crate) fn with_bevy_asset_root<R, F: FnOnce() -> R>(root: &std::path::Path, f: F) -> R {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let _hold = BEVY_ASSET_ROOT_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let save = std::env::var("BEVY_ASSET_ROOT").ok();
        std::env::set_var("BEVY_ASSET_ROOT", root);
        let out = catch_unwind(AssertUnwindSafe(f));
        match save {
            Some(v) => std::env::set_var("BEVY_ASSET_ROOT", v),
            None => std::env::remove_var("BEVY_ASSET_ROOT"),
        }
        match out {
            Ok(r) => r,
            Err(e) => std::panic::resume_unwind(e),
        }
    }

    /// LEAD-TESTS-2. Runs `f` on this thread under a scoped subscriber and counts WARN events whose target is `target`.
    /// One shared copy of the `Count` subscriber the LEAD-TESTS-1 tests used (it replaces the two private `lt1_warns`).
    pub(crate) fn warn_count<R>(target: &'static str, f: impl FnOnce() -> R) -> (R, usize) {
        struct Count(&'static str, std::sync::Arc<std::sync::atomic::AtomicUsize>);
        impl tracing::Subscriber for Count {
            fn enabled(&self, meta: &tracing::Metadata<'_>) -> bool {
                *meta.level() == tracing::Level::WARN && meta.target() == self.0
            }
            fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
                tracing::span::Id::from_u64(1)
            }
            fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
            fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
            fn event(&self, event: &tracing::Event<'_>) {
                if self.enabled(event.metadata()) {
                    self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            fn enter(&self, _span: &tracing::span::Id) {}
            fn exit(&self, _span: &tracing::span::Id) {}
        }
        let n = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let r = tracing::subscriber::with_default(Count(target, std::sync::Arc::clone(&n)), f);
        (r, n.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// LEAD-TESTS-2. A `POWRUSH_USER_DIR` scratch held under the env lock. `good()` points the override at a dir that can be made;
    /// `blocked()` at a path under a plain file, which cannot be made. Drop restores the override and removes the scratch,
    /// also when the test panics.
    #[must_use]
    pub(crate) struct UserDirScratch {
        root: std::path::PathBuf,
        prev: Option<std::ffi::OsString>,
        _lock: UserDirEnvGuard,
    }

    impl UserDirScratch {
        pub(crate) fn new(tag: &str) -> Self {
            let lock = lock();
            let root = std::env::temp_dir().join(format!("powrush-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            let prev = std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV);
            Self { root, prev, _lock: lock }
        }

        pub(crate) fn good(&self) -> std::path::PathBuf {
            let dir = self.root.join("ok");
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
            dir
        }

        pub(crate) fn blocked(&self) {
            let blocker = self.root.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, blocker.join("sub"));
        }
    }

    impl Drop for UserDirScratch {
        fn drop(&mut self) {
            match &self.prev {
                Some(v) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, v),
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// LEAD-TESTS-2. Runs `f` once with a good user dir and once with one that cannot be made, each under `warn_count(target)`.
    /// A good run must return `ok` and log nothing; a failed run must return `failed` and log exactly one warning.
    pub(crate) fn failure_logs_once<R: PartialEq + std::fmt::Debug>(tag: &str, target: &'static str, ok: R, failed: R, mut f: impl FnMut() -> R) {
        let scratch = UserDirScratch::new(tag);
        scratch.good();
        let good = warn_count(target, &mut f);
        scratch.blocked();
        let bad = warn_count(target, &mut f);
        assert_eq!(good, (ok, 0), "{target}: a good write is reported and logs nothing");
        assert_eq!(bad, (failed, 1), "{target}: a failed write is reported and logs exactly one warning");
    }

    /// LEAD-TESTS-2. The part of a source file above its `mod tests`: everything before the `#[cfg(test)]` that sits on, or above,
    /// the first line that opens `mod tests`. Tolerates `mod tests{`, `pub(crate) mod tests`, the attribute on the same line, and
    /// blank, comment or other attribute lines between the two. Panics when there is no such module.
    pub(crate) fn production_source(src: &str) -> &str {
        fn opens_tests(t: &str) -> bool {
            ["mod tests", "pub(crate) mod tests", "pub mod tests"].iter().any(|p| {
                t.strip_prefix(p).is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
            })
        }
        const ATTR: &str = "#[cfg(test)]";
        let (mut offset, mut attr_at) = (0usize, None::<usize>);
        for line in src.split_inclusive('\n') {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix(ATTR) {
                attr_at = Some(offset);
                if opens_tests(rest.trim_start()) {
                    return &src[..offset];
                }
            } else if opens_tests(t) {
                if let Some(at) = attr_at {
                    return &src[..at];
                }
            } else if !t.trim().is_empty() && !t.starts_with("#[") && !t.starts_with("//") {
                attr_at = None;
            }
            offset += line.len();
        }
        panic!("production_source: no `#[cfg(test)] mod tests` in the source");
    }

    /// LEAD-TESTS-2. `production_source` cuts at `mod tests` however it is spelled, and leaves other `#[cfg(test)]` items in place.
    #[test]
    fn lt2_production_source_cuts_at_mod_tests_however_it_is_spelled() {
        assert_eq!(production_source("a\n#[cfg(test)]\nmod tests {\nb\n}\n"), "a\n");
        assert_eq!(production_source("a\n#[cfg(test)]\nmod tests{\nb\n}\n"), "a\n");
        assert_eq!(production_source("a\n#[cfg(test)] mod tests {\nb\n}\n"), "a\n");
        assert_eq!(production_source("a\n#[cfg(test)]\npub(crate) mod tests {\nb\n}\n"), "a\n");
        assert_eq!(production_source("a\n#[cfg(test)]\n// why\n\n#[derive(Debug)]\nmod tests {\nb\n}\n"), "a\n");
        assert_eq!(production_source("a\n#[cfg(test)]\nfn helper() {}\nc\n#[cfg(test)]\nmod tests {\nb\n}\n"), "a\n#[cfg(test)]\nfn helper() {}\nc\n");
        assert_eq!(production_source("a\n#[cfg(test)]\nmod tests_extra {}\nc\n#[cfg(test)]\nmod tests {}\n"), "a\n#[cfg(test)]\nmod tests_extra {}\nc\n");
    }

    /// CARD CI-HANG-1 — every schedule of every sub-app on `SingleThreadedExecutor`, so a test App
    /// run while a test holds `USER_DIR_ENV_LOCK` (or `BEVY_ASSET_ROOT_ENV_LOCK`) never waits on, and
    /// never blocks, a Compute Task Pool worker. Call after the last `add_plugins` / `finish` /
    /// `cleanup` and before the first `update` / `run_schedule`. Main and Fixed order labels are
    /// created first, so later `add_systems` on them inherit this executor; custom schedules or
    /// sub-apps added after the call do not.
    pub(crate) fn single_thread(app: &mut bevy::app::App) {
        use bevy::app::{FixedMainScheduleOrder, MainScheduleOrder};
        use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
        for sub in app.sub_apps_mut().iter_mut() {
            let world = sub.world_mut();
            let mut labels: Vec<_> = world.get_resource::<MainScheduleOrder>().map_or_else(Vec::new, |o| o.startup_labels.iter().chain(&o.labels).copied().collect());
            labels.extend(world.get_resource::<FixedMainScheduleOrder>().map_or_else(Vec::new, |o| o.labels.clone()));
            let Some(mut schedules) = world.get_resource_mut::<Schedules>() else { continue };
            for label in labels {
                schedules.entry(label);
            }
            for (_, schedule) in schedules.iter_mut() {
                schedule.set_executor(SingleThreadedExecutor::new());
            }
        }
    }

    /// CARD HOME-WRITE-1 — before libtest runs any test, `HOME` points at a per-process scratch dir
    /// and `XDG_DATA_HOME` is unset, so no `--lib` test reads, creates or writes the real user dir.
    /// The scratch dir is removed at process exit. Holds no lock; runs before any test thread exists.
    #[cfg(target_os = "linux")]
    #[used]
    #[link_section = ".init_array"]
    static SCRATCH_HOME_INIT: extern "C" fn() = scratch_home_init;

    #[cfg(target_os = "linux")]
    extern "C" fn scratch_home_init() {
        extern "C" {
            fn atexit(f: extern "C" fn()) -> std::os::raw::c_int;
        }
        extern "C" fn scratch_home_drop() {
            let _ = std::fs::remove_dir_all(scratch_home());
        }
        let _ = std::fs::create_dir_all(scratch_home());
        std::env::set_var("HOME", scratch_home());
        std::env::remove_var("XDG_DATA_HOME");
        unsafe { atexit(scratch_home_drop) };
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn scratch_home() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("powrush-test-home-{}", std::process::id()))
    }

    /// HOME-WRITE-1 — the OS user dir and the Steam abundance stage both resolve under the scratch HOME.
    #[cfg(target_os = "linux")]
    #[test]
    fn home_write_1_user_dirs_resolve_under_scratch_home() {
        assert_eq!(std::env::var_os("HOME"), Some(scratch_home().into_os_string()));
        assert!(shared::user_persist::os_user_data_dir().starts_with(scratch_home()));
        assert!(crate::steam_abundance_mirror::preferred_abundance_stage_root().starts_with(scratch_home()));
    }
}

pub use first_session_guidance::{FirstSessionGuidancePlugin, FirstSessionGuidance};
pub use painterly_shader::{PainterlyExtension, PainterlyMaterial};
pub use input::InputPlugin;
pub use lived_hour_support::LivedHourEconomyPlugin;

/// Default lived-hour plugin graph. This is the player door.
pub struct PowrushClientBundle;

impl Default for PowrushClientBundle {
    fn default() -> Self {
        Self
    }
}

impl PowrushClientBundle {
    pub fn new() -> Self {
        Self
    }
}

impl Plugin for PowrushClientBundle {
    fn build(&self, app: &mut App) {
        app.add_plugins(ui_font::UiFontPlugin);
        app.add_plugins(ui_frame::UiFramePlugin);
        app.add_plugins(hour_sacred::HourSacredPlugin);
        app.add_plugins(ui_above_world::UiAboveWorldPlugin);
        app.add_plugins(title_screen::TitleScreenPlugin);
        app.add_plugins(ui_theme::UiThemePlugin);
        app.add_plugins(race_ui_theme::RaceUiThemePlugin);
        app.add_plugins(launch_menu::FirstRunCreatorPlugin);
        app.add_plugins(launch_menu::LaunchMenuPlugin);
        app.add_plugins(vertical_factory::VerticalFactoryPlugin);
        app.add_plugins(coop_voice::CoopVoicePlugin);
        app.add_plugins(infra_spill::InfraSpillPlugin);
        app.add_plugins(ledger_bind::LedgerBindPlugin);
        app.add_plugins(fabricator::FabricatorPlugin);
        app.add_plugins(embassy::EmbassyPlugin);
        app.add_plugins(war_week::WarWeekPlugin);
        app.add_plugins(crownstone::CrownstonePlugin);
        app.add_plugins(species_redemption::SpeciesRedemptionPlugin);
        app.add_plugins(hybrid_matrix::HybridMatrixPlugin);
        app.add_plugins(compass::CompassPlugin);
        app.add_plugins(skirmish_well::SkirmishWellPlugin);
        app.add_plugins(LivedHourEconomyPlugin);
        app.add_plugins(hex_travel::HexTravelPlugin);
        app.add_plugins(depths_landing::DepthsLandingPlugin);
        app.add_plugins(the_well_hub::TheWellHubPlugin);
        app.add_plugins(taun_hub::TaunHubPlugin);
        app.add_plugins(brood_spire_hub::BroodSpireHubPlugin);
        app.add_plugins(stalactite_city_hub::StalactiteCityHubPlugin);
        app.add_plugins(hub_arrival_banner::HubArrivalBannerPlugin);
        app.add_plugins(hub_liaisons::HubLiaisonsPlugin);
        app.add_plugins(unbound_camp::UnboundCampPlugin);
        app.add_plugins(salvage_compact::SalvageCompactPlugin);
        app.add_plugins(bladehold::BladeholdPlugin);
        app.add_plugins(quest_the_well::QuestTheWellPlugin);
        app.add_plugins(quest_taun::QuestTaunPlugin);
        app.add_plugins(quest_tbs::QuestTbsPlugin);
        app.add_plugins(quest_stalactite::QuestStalactitePlugin);
        app.add_plugins(quest_unbound::QuestUnboundPlugin);
        app.add_plugins(local_settings::LocalSettingsPlugin);
        app.add_plugins(age_gate::AgeGatePlugin);
        app.add_plugins(licences_screen::LicencesScreenPlugin);
        app.add_plugins(InputPlugin);
        app.add_plugins(touch_controls::TouchControlsPlugin);
        app.add_plugins(first_session_guidance::FirstSessionGuidancePlugin);
        app.add_plugins(reveal::RevealPlugin);
        app.add_plugins(thriving_moments::ThrivingMomentsPlugin);
        app.add_plugins(living_practice_loop::LivingPracticeLoopPlugin);
        app.add_plugins(rbe_allocate_choice::RbeAllocateChoicePlugin);
        app.add_plugins(abundance_journey_echo::AbundanceJourneyEchoPlugin);
        app.add_plugins(mercy_harvest_nodes::MercyHarvestNodesPlugin);
        app.add_plugins(climate_visible::ClimateVisiblePlugin);
        app.add_plugins(shard_climate::ShardClimatePlugin);
        app.add_plugins(net_mode::NetModePlugin);
        app.add_plugins(sim_tick::SimTickPlugin); // SIM-TICK-1
        app.add_plugins(climate_script::ClimateScriptPlugin);
        app.add_plugins(climate_plane::ClimatePlanePlugin);
        app.add_plugins(ultra_env::UltraEnvPlugin);
        app.add_plugins(painterly_mat::PainterlyPlugin);
        app.add_plugins(ultra_paint::UltraPaintPlugin);
        app.add_plugins(sky_backdrop::SkyBackdropPlugin);
        app.add_plugins(vegetation::VegetationPlugin);
        app.add_plugins(water::WaterPlugin);
        app.add_plugins(light_gen::LightGenPlugin);
        app.add_plugins(living_ecology::LivingEcologyPlugin);
        app.add_plugins(living_freshness::LivingFreshnessPlugin);
        app.add_plugins(living_body::LivingBodyPlugin);
        app.add_plugins(living_day::LivingDayPlugin);
        app.add_plugins(hands_memory::HandsMemoryPlugin);
        app.add_plugins(companion_bond::CompanionBondPlugin);
        app.add_plugins(harvest_feel::HarvestFeelPlugin);
        app.add_plugins(world_answer::WorldAnswerPlugin);
        app.add_plugins(first_harvest_epiphany::FirstHarvestEpiphanyPlugin);
        // After FirstHarvest so the same-frame well Use credits the sting.
        app.add_plugins(peace_audio::PeaceAudioPlugin);
        app.add_plugins(move_sfx::MoveSfxPlugin);
        app.add_plugins(sfx_core::SfxCorePlugin); // SFX-CORE-1
        app.add_plugins(feel_move::FeelMovePlugin);
        app.add_plugins(human_inventory::HumanInventoryPlugin);
        app.add_plugins(item_link::ItemLinkPlugin);
        app.add_plugins(local_session_persist::LocalSessionPersistPlugin);
        app.add_plugins(wood_expedition::WoodExpeditionPlugin);
        app.add_plugins(difficulty::DifficultyPlugin);
        app.add_plugins(skill_xp::SkillXpPlugin);
        app.add_plugins(combat_core::CombatCorePlugin);
        app.add_plugins(class_kits::ClassKitsPlugin); // CLASS-KIT-1
        app.add_plugins(grazer::GrazerPlugin);
        app.add_plugins(droid::DroidPlugin);
        app.add_plugins(combat_text::CombatTextPlugin);
        app.add_plugins(foe_plate::FoePlatePlugin); // FIRST-FIGHT-SIGNPOST-1
        app.add_plugins(combat_bars::CombatBarsPlugin); // COMBAT-BARS-1
        app.add_plugins(level_up::LevelUpPlugin);
        app.add_plugins(tend_feel::TendFeelPlugin);
        app.add_plugins(loot_glow::LootGlowPlugin);
        app.add_plugins(fight_end::FightEndPlugin); // FIGHT-END-1
        app.add_plugins(find_label::FindLabelPlugin); // FIND-PICKUP-1
        app.add_plugins(hunt_skin::HuntSkinPlugin); // HUNT-SKIN-1
        app.add_plugins(cell_rack::CellRackPlugin); // CELL-RACK-1
        app.add_plugins(ore_vein::OreVeinPlugin); // ORE-VEIN-1
        app.add_plugins(forge::ForgePlugin); // FORGE-1
        app.add_plugins(loot_plus::LootPlusPlugin); // LOOT-PLUS-1
        app.add_plugins(combat_vfx::CombatVfxPlugin); // COMBAT-VFX-WEAPON-1
        app.add_plugins(combat_feel_vfx::CombatFeelVfxPlugin); // COMBAT-FEEL-VFX-1
        app.add_plugins(cam_move_polish::CamMovePolishPlugin); // CAM-MOVE-POLISH-1
        app.add_plugins(atmos_light_sky::AtmosLightSkyPlugin); // ATMOS-LIGHT-SKY-1
        app.add_plugins(water_weather::WaterWeatherPlugin); // WATER-WEATHER-1
        app.add_plugins(audio_ambience_music::AudioAmbienceMusicPlugin); // AUDIO-AMBIENCE-MUSIC-1
        app.add_plugins(anim_pipeline::AnimPipelinePlugin); // ANIM-PIPELINE-1
        app.add_plugins(ui_tooltip_compare::UiTooltipComparePlugin); // UI-TOOLTIP-COMPARE-1
        app.add_plugins(keybind_remap::KeybindRemapPlugin); // KEYBIND-REMAP-1
        app.add_plugins(map_minimap::MapMinimapPlugin);
        app.add_plugins(resource_belts::ResourceBeltsPlugin); // RESOURCE-BELTS-1
        app.add_plugins(codex_bestiary::CodexBestiaryPlugin); // CODEX-BESTIARY-1
        app.add_plugins(aim_assist::AimAssistPlugin); // AIM-ASSIST-1
        app.add_plugins(guild_group::GuildGroupPlugin); // GUILD-GROUP-UNIFIED-1
        app.add_plugins(guild_command_deck::GuildCommandDeckPlugin); // GUILD-COMMAND-DECK-1
        app.add_plugins(endgame_loop::EndgameLoopPlugin); // ENDGAME-LOOP-1
        app.add_plugins(endgame_arena::EndgameArenaPlugin); // ENDGAME-ARENA-1
        app.add_plugins(world_stream_lod::WorldStreamLodPlugin); // WORLD-STREAM-LOD-1
        app.add_plugins(ui_modal_esc::UiModalEscPlugin); // UI-MODAL-ESC-1
        app.add_plugins(net_predict_persist::NetPredictPersistPlugin); // NET-PREDICT-PERSIST-1
        app.add_plugins(npc_dialogue_portrait::NpcDialoguePortraitPlugin); // NPC-DIALOGUE-PORTRAIT-1
        app.add_plugins(racial_starters::RacialStartersPlugin); // RACIAL-STARTERS-1
        app.add_plugins(waypoint::WaypointPlugin);
        app.add_plugins(homeland::HomelandPlugin);
        app.add_plugins(starting_quests::StartingQuestsPlugin); // QUEST-SANCTUARY-1
        app.add_plugins(worker_droid::WorkerDroidPlugin); // WORKER-DROID-1
        app.add_plugins(run_ledger::RunLedgerPlugin);
        app.add_plugins(first_whisper::FirstWhisperPlugin);
        app.add_plugins(first_hour_camera::FirstHourCameraPlugin);
        app.add_plugins(human_soft_panels::HumanSoftPanelsPlugin);
        app.add_plugins(lattice_flow_share::LatticeFlowSharePlugin);
        app.add_plugins(steam_abundance_mirror::SteamAbundanceMirrorPlugin);
        app.add_plugins(foundation_lattice::FoundationLatticePlugin);
        app.add_plugins(resonance_flavors::ResonanceFlavorsPlugin);
        app.add_plugins(mercy_transporters::MercyTransportersPlugin);
        app.add_plugins(human_presence::HumanPresencePlugin);
        app.add_plugins(hero_armour::HeroArmourPlugin); // WORLD-ART-HERO-1
        app.add_plugins(creator_preview::CreatorPreviewPlugin); // CREATOR-PREVIEW-1
        app.add_plugins(stone_foliage_clear::StoneFoliageClearPlugin); // STONE-FOLIAGE-CLEAR-1
        app.add_plugins(hud_first_run::HudFirstRunPlugin); // HUD-FIRST-RUN-POLISH-1
        app.add_plugins(collide::CreatureBodyPlugin);
        app.add_plugins(heartwood_lip::HeartwoodLipPlugin);
        app.add_plugins(heartwood_wards::HeartwoodWardsPlugin);
        app.add_plugins(heartwood_plaque::HeartwoodPlaquePlugin);
        app.add_plugins(wellsworn::WellswornPlugin);
        app.add_plugins(flow_weather::FlowWeatherPlugin);
        app.add_plugins(local_human_sim::LocalHumanSimPlugin);
        app.add_plugins(player_lineage::PlayerLineagePlugin);
        app.add_plugins(lived_sim_bridge::LivedSimBridgePlugin);
        app.add_plugins(local_sovereign_session::LocalSovereignSessionPlugin);
        app.add_plugins(hud_presets::HudLayoutPlugin);
        app.add_plugins(hud_edit_mode::HudEditModePlugin);
        app.add_plugins(loading_screen::LoadingScreenPlugin);
        app.add_plugins(boot_splash::BootSplashPlugin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_is_a_plugin() {
        let _ = PowrushClientBundle::new();
    }

    #[test]
    fn first_session_starts_on_move() {
        let g = first_session_guidance::FirstSessionGuidance::default();
        assert!(g.active);
        assert!(!g.dismissed);
    }

    // --- CARD Q0 MACHINE-BEATS ----------------------------------------------
    // Hands cook only. Compose existing pub helpers. 0 meshes · 0 new PlaceId
    // · 0 sockets · 0 new crates. Title Online stays grey.

    fn q0_online_stays_grey() {
        use shared::persona::{ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES};
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!shared::hex_protocol::default_client_listens());
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!online_row_is_honest_disabled(ONLINE_STUB_LABEL, true));
        let net = net_mode::SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off);
        assert!(!net.title_online_enabled());
        assert_eq!(net.mode, shared::net_mode::NetMode::Offline);
    }

    fn q0_place_id_stays_three() {
        use hour_sacred::four_place_landings_only;
        use shared::hex_travel::{PlaceId, LOCAL_HEXES};

        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert!(four_place_landings_only());
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
            assert_ne!(place.as_str(), "auction");
            assert_ne!(place.as_str(), "ah");
        }
    }

    /// CARD Q0 — Title Play / Continue / Settings · Online grey.
    #[test]
    fn q0_title_play_continue_settings_online_grey() {
        use title_screen::{
            f6_title_chrome_holds, l2_title_chrome_holds, s3_title_chrome_holds,
            title_has_portraits_grid, title_has_race_class_lobby, title_has_race_portraits,
            LaunchDoor, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };

        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
        assert!(l2_title_chrome_holds());
        assert!(s3_title_chrome_holds());
        assert!(f6_title_chrome_holds());
        assert!(!title_has_race_portraits());
        assert!(!title_has_race_class_lobby());
        assert!(!title_has_portraits_grid());
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — new soul = light · sealed Continue = dress.
    #[test]
    fn q0_new_soul_light_sealed_continue_dress() {
        use hour_sacred::{
            continue_body_line, continue_is_the_body, continue_sealed_souls_from_hour_two_json,
            doors_are_unsealed, merge_gate_seal_into_hour_two_json, play_new_light_soul,
            soul_is_light, GardenRosterSoul, HousePeople, PeopleLanding, HOUSE_PEOPLES,
        };
        use shared::hex_travel::PlaceId;
        use title_screen::s3_continue_roster_line;

        let play = play_new_light_soul();
        assert_eq!(play, GardenRosterSoul::LightUnsealed);
        assert!(play.is_light());
        assert!(play.is_unsealed());
        assert!(soul_is_light(play.sealed_pair()));
        assert!(doors_are_unsealed(play.sealed_pair()));
        assert_eq!(play.dress_line(), "light");
        assert!(play.last_place().is_none(), "garden is not a Place landing");
        assert_eq!(play.last_place_name(), "Garden");
        assert!(!continue_is_the_body(play));
        assert!(continue_body_line(play).is_none());
        assert!(continue_sealed_souls_from_hour_two_json("{}").is_empty());

        let json = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        let list = continue_sealed_souls_from_hour_two_json(&json);
        assert_eq!(list.len(), 1, "S2 keys are one sealed soul, not a portraits grid");
        assert_ne!(list.len(), HOUSE_PEOPLES.len());
        let soul = list[0];
        assert!(continue_is_the_body(soul));
        assert!(!soul.is_light());
        assert_eq!(soul.dress_line(), "Cydruid · human-in-frame");
        assert!(!soul.dress_line().contains("treant"));
        assert!(!soul.dress_line().contains("portrait"));
        assert_eq!(soul.last_place(), Some(PlaceId::Heartwood));
        assert_eq!(soul.last_place_name(), "Heartwood");
        assert_eq!(
            continue_body_line(soul).as_deref(),
            Some("Cydruid · human-in-frame · Heartwood")
        );
        assert_eq!(
            s3_continue_roster_line(soul),
            "Cydruid · human-in-frame · Heartwood"
        );
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — wrong door / decline = still light (S2).
    #[test]
    fn q0_wrong_door_decline_still_light() {
        use hour_sacred::{
            decline_or_wrong_door, doors_are_unsealed, play_new_light_soul, skip_house_stays_light,
            soul_is_light, still_unsealed_until_eq, HousePeople, PeopleLanding,
        };

        let mut crossed = Some(HousePeople::Draek);
        let mut pending = Some(PeopleLanding::DepthsTealWayHome);
        assert!(decline_or_wrong_door(&mut crossed, &mut pending, None));
        assert!(crossed.is_none());
        assert!(pending.is_none());
        assert!(soul_is_light(None));
        assert!(doors_are_unsealed(None));
        assert!(still_unsealed_until_eq(None));
        assert!(skip_house_stays_light(false));
        let play = play_new_light_soul();
        assert!(play.is_light());
        assert_eq!(play.dress_line(), "light");

        let sealed = Some((HousePeople::Human, PeopleLanding::SanctuaryYard));
        let mut crossed = Some(HousePeople::Human);
        let mut pending = Some(PeopleLanding::SanctuaryYard);
        assert!(!decline_or_wrong_door(&mut crossed, &mut pending, sealed));
        assert_eq!(crossed, Some(HousePeople::Human));
        assert!(!soul_is_light(sealed));
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — each People landing + S1/F7 aftermath line.
    #[test]
    fn q0_each_people_landing_s1_f7_aftermath_line() {
        use first_session_guidance::{
            aftermath_after_people_landing, f7_aftermath_variant_for_landing,
            f7_first_minutes_aftermath_line, first_minutes_aftermath_line, AMBROSIAN_AFTERMATH,
            AMBROSIAN_AFTERMATH_VARIANT, CYDRUID_AFTERMATH, CYDRUID_AFTERMATH_VARIANT,
            DRAEK_AFTERMATH, DRAEK_AFTERMATH_VARIANT, GARDEN_WANT, HUMAN_AFTERMATH,
            HUMAN_AFTERMATH_VARIANT, QUELLORIAN_AFTERMATH, QUELLORIAN_AFTERMATH_VARIANT,
        };
        use hour_sacred::{HousePeople, PeopleLanding, HOUSE_PEOPLES};

        assert_eq!(HOUSE_PEOPLES.len(), 5);
        assert_eq!(aftermath_after_people_landing(None), GARDEN_WANT);
        assert_eq!(
            f7_first_minutes_aftermath_line(None),
            first_minutes_aftermath_line(None)
        );

        let pairs = [
            (
                HousePeople::Human,
                PeopleLanding::SanctuaryYard,
                HUMAN_AFTERMATH,
                HUMAN_AFTERMATH_VARIANT,
            ),
            (
                HousePeople::Ambrosian,
                PeopleLanding::SanctuaryWellFromAbove,
                AMBROSIAN_AFTERMATH,
                AMBROSIAN_AFTERMATH_VARIANT,
            ),
            (
                HousePeople::Cydruid,
                PeopleLanding::Heartwood,
                CYDRUID_AFTERMATH,
                CYDRUID_AFTERMATH_VARIANT,
            ),
            (
                HousePeople::Quellorian,
                PeopleLanding::Threshold,
                QUELLORIAN_AFTERMATH,
                QUELLORIAN_AFTERMATH_VARIANT,
            ),
            (
                HousePeople::Draek,
                PeopleLanding::DepthsTealWayHome,
                DRAEK_AFTERMATH,
                DRAEK_AFTERMATH_VARIANT,
            ),
        ];
        assert_eq!(pairs.len(), HOUSE_PEOPLES.len());
        for (i, (people, landing, s1, variant)) in pairs.iter().enumerate() {
            assert_eq!(people.landing(), *landing);
            let land = Some(*landing);
            assert_eq!(aftermath_after_people_landing(land), *s1);
            assert_eq!(f7_aftermath_variant_for_landing(*landing), *variant);
            assert_ne!(*variant, *s1, "F7 extra line is not a rewrite of S1");
            let s1_plate = first_minutes_aftermath_line(land);
            let f7_plate = f7_first_minutes_aftermath_line(land);
            assert!(s1_plate.contains(*s1));
            assert!(!s1_plate.contains(variant), "S1 plate WRITE stays unread");
            assert_eq!(f7_plate, format!("{s1_plate} · {variant}"));
            assert_eq!(f7_plate.matches(variant).count(), 1);
            for (j, (_, _, other_s1, other_var)) in pairs.iter().enumerate() {
                if i == j {
                    continue;
                }
                assert_ne!(s1, other_s1, "five S1 reads must differ");
                assert_ne!(variant, other_var, "five F7 extras must differ");
            }
        }
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — F1 stance four values · garden = no stance.
    #[test]
    fn q0_f1_stance_four_values_garden_no_stance() {
        use hour_sacred::{
            garden_light_stance_from_hour_two_json, gate_seal_from_hour_two_json,
            merge_gate_seal_into_hour_two_json, play_new_light_soul,
            sealed_soul_stance_from_hour_two_json, set_sealed_soul_stance, soul_is_light,
            soul_may_trade_from_hour_two_json, HousePeople, PeopleLanding,
        };
        use shared::persona::SoulStance;

        assert_eq!(SoulStance::ALL.len(), 4);
        assert_eq!(SoulStance::OpenTrade.as_str(), "Open-trade");
        assert_eq!(SoulStance::Neutral.as_str(), "Neutral");
        assert_eq!(SoulStance::Closed.as_str(), "Closed");
        assert_eq!(SoulStance::Hostile.as_str(), "Hostile");

        let light = "{}";
        assert!(soul_is_light(gate_seal_from_hour_two_json(light)));
        assert!(garden_light_stance_from_hour_two_json(light).is_none());
        assert!(!soul_may_trade_from_hour_two_json(light));
        assert!(set_sealed_soul_stance(light, SoulStance::OpenTrade).is_none());
        let play = play_new_light_soul();
        assert!(play.is_light());
        assert_eq!(play.last_place_name(), "Garden");

        let sealed = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        for stance in SoulStance::ALL {
            let json = set_sealed_soul_stance(&sealed, stance).expect("sealed may set");
            assert_eq!(sealed_soul_stance_from_hour_two_json(&json), Some(stance));
        }
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — F2 window only if Open-trade · ghost lots offline.
    #[test]
    fn q0_f2_window_only_if_open_trade_ghost_lots_offline() {
        use hour_sacred::{
            ah_window_may_open_from_hour_two_json, garden_light_can_open_ah_window,
            merge_gate_seal_into_hour_two_json, set_sealed_soul_stance,
            sync_ah_window_to_hour_two_json, try_open_ah_window_from_hour_two_json, F2_AH_IS_PLACE,
            HousePeople, PeopleLanding,
        };
        use shared::ledger_bind::{GhostLot, LedgerBoard};
        use shared::persona::SoulStance;

        let light = "{}";
        let mut open = false;
        assert!(!try_open_ah_window_from_hour_two_json(light, &mut open));
        assert!(!open);
        assert!(!garden_light_can_open_ah_window(light));

        let sealed = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        for stance in [SoulStance::Neutral, SoulStance::Closed, SoulStance::Hostile] {
            let json = set_sealed_soul_stance(&sealed, stance).unwrap();
            let mut open = false;
            assert!(!ah_window_may_open_from_hour_two_json(&json));
            assert!(!try_open_ah_window_from_hour_two_json(&json, &mut open));
            assert!(!open);
        }

        let open_trade = set_sealed_soul_stance(&sealed, SoulStance::OpenTrade).unwrap();
        let mut open = false;
        assert!(ah_window_may_open_from_hour_two_json(&open_trade));
        assert!(try_open_ah_window_from_hour_two_json(&open_trade, &mut open));
        assert!(open);
        let closed = set_sealed_soul_stance(&open_trade, SoulStance::Closed).unwrap();
        sync_ah_window_to_hour_two_json(&closed, &mut open);
        assert!(!open);
        assert!(!F2_AH_IS_PLACE);

        let mut board = LedgerBoard::default();
        board.set_sealed_soul_stance(true, SoulStance::OpenTrade);
        assert!(board.try_open_ah_panel(true));
        assert!(!board.ghost_lots.is_empty());
        assert!(!GhostLot::is_place());
        let rows = board.ah_panel_rows();
        assert!(rows
            .iter()
            .any(|r| r.contains("Ghost lot") && r.contains("ledger row")));
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — F3 Hostile Take allowed · F9 NEVC label · no lockout.
    #[test]
    fn q0_f3_hostile_take_allowed_f9_nevc_label_no_lockout() {
        use hour_sacred::{
            ah_window_may_open_from_hour_two_json, hostile_take_ledger_rows_from_board,
            hostile_take_nevc_label_from_board, merge_gate_seal_into_hour_two_json,
            sealed_hostile_may_take_from_hour_two_json, set_sealed_soul_stance,
            soul_stays_playable_under_hostile_from_hour_two_json,
            try_hostile_take_ledger_from_hour_two_json, HousePeople, PeopleLanding,
        };
        use shared::ledger_bind::{HostilePracticeOutcome, LedgerBoard};
        use shared::persona::SoulStance;

        let light = "{}";
        assert!(!sealed_hostile_may_take_from_hour_two_json(light));

        let sealed = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        for stance in [SoulStance::OpenTrade, SoulStance::Neutral, SoulStance::Closed] {
            let json = set_sealed_soul_stance(&sealed, stance).unwrap();
            assert!(!sealed_hostile_may_take_from_hour_two_json(&json));
        }

        let hostile = set_sealed_soul_stance(&sealed, SoulStance::Hostile).unwrap();
        assert!(sealed_hostile_may_take_from_hour_two_json(&hostile));
        assert!(soul_stays_playable_under_hostile_from_hour_two_json(&hostile));
        assert!(!shared::persona::HOSTILE_LOCKOUT);
        assert!(!shared::persona::soul_is_locked_out(
            true,
            Some(SoulStance::Hostile)
        ));
        assert!(!ah_window_may_open_from_hour_two_json(&hostile));

        let mut board = LedgerBoard::default();
        board.set_sealed_soul_stance(true, SoulStance::Hostile);
        board.ensure_i2("q0-hostile-take");
        assert_eq!(
            try_hostile_take_ledger_from_hour_two_json(&hostile, &mut board),
            HostilePracticeOutcome::Taken
        );
        let rows = hostile_take_ledger_rows_from_board(&board);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains("Hostile Take"));
        assert!(rows[0].contains("not wages"));
        let label = hostile_take_nevc_label_from_board(&board).expect("F9 NEVC label");
        assert!(label.contains("NEVC:"));
        assert!(label.contains("display only"));
        assert!(label.contains("not wages"));
        assert!(!shared::nevc_visibility::nevc_line_invents_wages(label));
        assert!(!shared::persona::HOSTILE_PRACTICE_INVENTS_WAGES);
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    /// CARD Q0 — F4 dress stays · serve other well offline.
    #[test]
    fn q0_f4_dress_stays_serve_other_well_offline() {
        use hour_sacred::{
            continue_sealed_souls_from_hour_two_json, merge_gate_seal_into_hour_two_json,
            online_human_double_serve_from_hour_two_json, sealed_dress_from_hour_two_json,
            sealed_dress_unchanged_after_offline_double_serve,
            soul_stays_playable_under_double_serve_from_hour_two_json,
            try_offline_double_serve_from_hour_two_json, HousePeople, PeopleLanding,
        };
        use shared::ledger_bind::LedgerBoard;

        let sealed = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        assert_eq!(
            sealed_dress_from_hour_two_json(&sealed),
            Some(HousePeople::Cydruid)
        );
        let mut board = LedgerBoard::default();
        assert!(sealed_dress_unchanged_after_offline_double_serve(
            &sealed,
            HousePeople::Draek,
            &mut board
        ));
        assert!(try_offline_double_serve_from_hour_two_json(
            &sealed,
            HousePeople::Draek,
            &mut board
        ));
        assert_eq!(
            sealed_dress_from_hour_two_json(&sealed),
            Some(HousePeople::Cydruid)
        );
        assert_eq!(board.dress_after_offline_double_serve(), Some("Cydruid"));
        assert!(
            !try_offline_double_serve_from_hour_two_json(
                &sealed,
                HousePeople::Cydruid,
                &mut board
            ),
            "home well is not a double-serve"
        );
        assert!(!try_offline_double_serve_from_hour_two_json(
            "{}",
            HousePeople::Draek,
            &mut board
        ));
        let soul = continue_sealed_souls_from_hour_two_json(&sealed)
            .into_iter()
            .next()
            .expect("sealed body");
        assert_eq!(soul.dress_line(), "Cydruid · human-in-frame");
        assert!(!shared::persona::F4_DRESS_SWAP);
        assert!(!online_human_double_serve_from_hour_two_json(&sealed));
        assert!(shared::persona::online_human_double_serve_gated());
        assert!(soul_stays_playable_under_double_serve_from_hour_two_json(
            &sealed
        ));
        assert!(!shared::persona::F4_LOCKOUT);
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }

    // --- CARD Q1b STRANGER-HOUR-LIB ----------------------------------------
    // Hands cook only. Compose existing pub helpers. 0 meshes · 0 new PlaceId
    // · 0 new files · 0 AGENT_QA_TAPE. Title Online stays grey.
    // Cite: docs/AGENT_AUTONOMY_COURT_2026-09-22.md §2/§3 · docs/CURSOR_GROK_MODEL_SEAT.md

    fn q1_demo_bind() -> lived_hour_bind::LivedHourBind {
        use shared::climate_node::LivedHour;
        use shared::shard_climate::ShardClimate;
        use shared::shard_standing::ShardStanding;
        use shared::week_audit::WeekAudit;

        lived_hour_bind::LivedHourBind {
            hour: LivedHour::new_demo(),
            climate: ShardClimate::default(),
            standing: ShardStanding::default(),
            week: WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        }
    }

    /// CARD Q1 — tap-E take ≠ hold-E tend (distinct handlers / well speech).
    #[test]
    fn q1_tap_e_take_not_equal_hold_e_tend() {
        use first_harvest_epiphany::{
            hold_e_tend_blocked, is_hold_e_tend, tap_vs_hold_prompt, tend_breathe_answer,
            tend_harmony_pulse_line, TEND_HOLD,
        };
        use mercy_harvest_nodes::{apply_node_harvest, apply_node_tend, looks_like_tend_pulse};

        assert!(!is_hold_e_tend(0.20));
        assert!(!is_hold_e_tend(0.39));
        assert!(is_hold_e_tend(TEND_HOLD));
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        assert_ne!(tap_vs_hold_prompt(), "E tend the glow");

        let take_at = 10.0;
        let hold_at = take_at + TEND_HOLD;
        assert!(
            !hold_e_tend_blocked(1, 0, take_at, hold_at),
            "take cooldown must not eat hold-E tend"
        );

        let mut node = mercy_harvest_nodes::MercyHarvestNode {
            name: "Sanctuary ember",
            climate_id: 1,
            vitality: 1.0,
            harvests: 0,
            pulse: 0.0,
        };
        let before_take = (node.pulse, node.vitality);
        apply_node_harvest(&mut node);
        let after_take = (node.pulse, node.vitality);
        assert!(!looks_like_tend_pulse(
            before_take.0,
            after_take.0,
            before_take.1,
            after_take.1
        ));

        let mut tend_node = mercy_harvest_nodes::MercyHarvestNode {
            name: "Sanctuary ember",
            climate_id: 1,
            vitality: 0.50,
            harvests: 0,
            pulse: 0.0,
        };
        let before_tend = (tend_node.pulse, tend_node.vitality);
        apply_node_tend(&mut tend_node);
        assert!(looks_like_tend_pulse(
            before_tend.0,
            tend_node.pulse,
            before_tend.1,
            tend_node.vitality
        ));

        let take_speech = "Taken · +1.2 vitality · hold E to tend";
        let tend_speech = tend_harmony_pulse_line("Sanctuary ember", 0.4);
        assert!(tend_breathe_answer().contains("breathes"));
        assert!(tend_speech.contains("Tended") || tend_speech.contains("harmony"));
        assert_ne!(take_speech, tend_speech.as_str());
        q0_online_stays_grey();
    }

    /// CARD Q1 — I satchel non-empty after a successful take.
    #[test]
    fn q1_satchel_nonempty_after_take() {
        use shared::climate_node::TendResult;

        let mut bind = q1_demo_bind();
        assert_eq!(bind.satchel_count(), 0);
        assert!(matches!(bind.tend(1), TendResult::Taken { .. }));
        assert!(bind.satchel_count() > 0);
        assert_eq!(bind.satchel_count(), 1);
        q0_online_stays_grey();
    }

    /// CARD Q1 — R then 1 writes flow restore on a tired well.
    #[test]
    fn q1_r1_flow_restores_tired_well() {
        use rbe_allocate_choice::{try_commit_allocate, AllocatePath, RbeAllocateChoice};
        use shared::climate_node::{NodeState, TendResult};

        let mut a = RbeAllocateChoice::default();
        let mut bind = q1_demo_bind();
        a.note_surplus(1.0);
        assert!(matches!(bind.tend(1), TendResult::Taken { .. }));
        // Second extract leaves the node Resting/Stressed (tired).
        let second = bind.tend(1);
        assert!(matches!(second, TendResult::NoTake { .. }));
        assert!(matches!(
            bind.hour.nodes[0].state,
            NodeState::Resting | NodeState::Stressed
        ));
        let stress_before = bind.climate.stress;
        assert!(try_commit_allocate(
            &mut a,
            &mut bind,
            AllocatePath::FlowOutward
        ));
        assert_eq!(bind.hour.allocation.flow, 1);
        assert_eq!(bind.satchel_count(), 0);
        assert_eq!(bind.last_line, "flow restored the well");
        assert!(
            bind.climate.stress < stress_before,
            "R1 flow must lower climate stress on a tired well"
        );
        assert!(matches!(
            bind.hour.nodes[0].state,
            NodeState::Glowing | NodeState::Resting
        ));
        assert_eq!(
            AllocatePath::FlowOutward.title(),
            "Flow · field restore"
        );
        q0_online_stays_grey();
    }

    /// CARD Q1 — R then 2 banks non-zero reserve (allocation + climate pool).
    #[test]
    fn q1_r2_reserve_nonzero_confirm() {
        use rbe_allocate_choice::{try_commit_allocate, AllocatePath, RbeAllocateChoice};
        use shared::climate_node::TendResult;

        let mut a = RbeAllocateChoice::default();
        let mut bind = q1_demo_bind();
        a.note_surplus(1.0);
        assert!(matches!(bind.tend(1), TendResult::Taken { .. }));
        assert!(try_commit_allocate(
            &mut a,
            &mut bind,
            AllocatePath::StewardReserve
        ));
        assert_ne!(bind.hour.allocation.reserve, 0);
        assert_ne!(bind.climate.reserve_pool, 0);
        assert_eq!(bind.hour.allocation.reserve, 1);
        assert_eq!(bind.climate.reserve_pool, 1);
        assert!(a.reserve_total >= 1.0);
        let line = bind.hour.allocation.reserve_bank_line().expect("banked");
        assert!(line.contains("Reserve 1"));
        assert!(!line.contains("0.0"));
        assert!(bind.last_line.contains("repair-rights"));
        q0_online_stays_grey();
    }

    /// CARD Q1 — H hides guidance card; well words still exist.
    #[test]
    fn q1_h_hides_card_well_words_remain() {
        use first_harvest_epiphany::tap_vs_hold_prompt;
        use first_session_guidance::{
            first_minutes_people_want_line, FirstSessionGuidance, GARDEN_WANT, SANCTUARY_WANT,
        };

        let mut g = FirstSessionGuidance::default();
        assert!(g.active);
        assert!(!g.dismissed);
        g.dismiss();
        assert!(g.dismissed, "H dismisses the guidance card");

        let mut bind = q1_demo_bind();
        assert!(!bind.guidance_hidden);
        bind.toggle_guidance();
        assert!(bind.guidance_hidden);

        // World still owns well words — card hush does not erase them.
        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        assert!(GARDEN_WANT.contains("well") || GARDEN_WANT.contains("tending"));
        let spoken = first_minutes_people_want_line();
        assert!(spoken.contains("well") || spoken.contains("tending"));
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        q0_online_stays_grey();
    }

    /// CARD Q1 — quit/rerun lived tick round-trip (satchel + allocation).
    #[test]
    fn q1_lived_tick_roundtrip() {
        use lived_hour_bind::LIVED_TICK_PATH;
        use lived_sim_bridge::resumable_hour_from_tick_raw;
        use shared::climate_node::{AllocKind, LivedHour, TendResult};

        assert_eq!(LIVED_TICK_PATH, "data/powrush_lived_tick.json");

        let mut hour = LivedHour::new_demo();
        assert!(matches!(hour.tend(1), TendResult::Taken { .. }));
        assert_eq!(hour.satchel.count(), 1);
        let json = hour.to_json().expect("serialize");
        let loaded = resumable_hour_from_tick_raw(&json).expect("hour blob");
        assert_eq!(loaded.satchel.count(), 1);
        assert_eq!(loaded.allocation.flow, 0);
        assert_eq!(loaded.allocation.reserve, 0);

        let mut hour2 = LivedHour::new_demo();
        assert!(matches!(hour2.tend(1), TendResult::Taken { .. }));
        assert!(hour2.allocate(AllocKind::Reserve));
        let json2 = hour2.to_json().expect("serialize banked");
        let loaded2 = resumable_hour_from_tick_raw(&json2).expect("banked blob");
        assert_eq!(loaded2.allocation.reserve, 1);
        assert_eq!(loaded2.satchel.count(), 0);
        let line = loaded2.allocation.reserve_bank_line().expect("banked");
        assert!(line.contains("Reserve 1"));

        let again = LivedHour::from_json(&json2).expect("from_json");
        assert_eq!(again.allocation.reserve, loaded2.allocation.reserve);
        assert_eq!(again.satchel.count(), loaded2.satchel.count());
        q0_online_stays_grey();
    }

    /// CARD Q1 — dual HUD labels: stewardship / harm gate + stewardship quality.
    #[test]
    fn q1_dual_hud_labels_gate_and_quality() {
        use shared::contribution_events::{apply_event, ContributionEvent};
        use shared::contribution_ledger::ContributionLedger;
        use shared::nevc_visibility::{
            nevc_line_invents_wages, panel_fields_channels, status_line_for_event,
            stewardship_quality, summary_from_result,
        };

        let event = ContributionEvent::RbeAction {
            player_id: 21,
            abundance_alignment: 0.0,
            waste_or_harm: 0.0,
        };
        let mut ledger = ContributionLedger::new();
        let r = apply_event(&mut ledger, event.clone());
        let s = summary_from_result(&r);
        let line = status_line_for_event(&s, &event);
        assert!(line.contains("stewardship / harm gate"));
        assert!(line.contains("stewardship quality"));
        assert!(!line.to_lowercase().contains("gold"));
        assert!(!line.to_lowercase().contains("wages"));

        let fields = panel_fields_channels(&s, stewardship_quality(&event));
        assert_eq!(fields[1].0, "stewardship / harm gate");
        assert_eq!(fields[2].0, "stewardship quality");
        assert!(!nevc_line_invents_wages(&line));
        q0_online_stays_grey();
    }

    /// CARD Q1 — Title Online stays grey.
    #[test]
    fn q1_title_online_still_grey() {
        use title_screen::{
            f6_title_chrome_holds, l2_title_chrome_holds, s3_title_chrome_holds,
            TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };

        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(s3_title_chrome_holds());
        assert!(f6_title_chrome_holds());
        q0_online_stays_grey();
        q0_place_id_stays_three();
    }
}

