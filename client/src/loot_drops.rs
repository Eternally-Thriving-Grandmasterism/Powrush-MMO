//! LOOT-DROPS-1. Named-find roll with caller-supplied rolls; LOOT-DROPS-WIRE-1 calls it once per defeat (combat_core.rs).
//! Weights from #738 CUT 6581050171, kept by Sherif ("3 yes keep", 7:28 PM ET); Sherif may veto or retune.
//! No odds are shown to players.
use bevy::prelude::*;
use crate::difficulty::{drop_chance, DifficultyTier};
use shared::temper::{NamedFind, Standing, NAMED_FINDS, TEMPER_MAX};
/// Basis points in one whole: `chance_roll` lives in 0..10000.
pub const LOOT_BPS: u32 = 10_000;
/// A find whose `role` matches the caller's role weighs this many times its standing weight.
pub const ROLE_SKEW: u32 = 2;
/// Unbroken's extra over Sworn yields no named find, so its power reads as Sworn.
pub const fn power_tier(tier: DifficultyTier) -> DifficultyTier {
    if matches!(tier, DifficultyTier::Unbroken) { DifficultyTier::Sworn } else { tier }
}
/// Kept 8, Proven 4, Storied 2. Worn is never a named find.
pub const fn standing_weight(s: Standing) -> u32 {
    match s { Standing::Worn => 0, Standing::Kept => 8, Standing::Proven => 4, Standing::Storied => 2 }
}
pub fn find_weight(f: &NamedFind, role: Option<&str>) -> u32 {
    let w = standing_weight(f.standing());
    if role == Some(f.role) { w * ROLE_SKEW } else { w }
}
/// One named-find roll. `chance_roll` is a caller roll in 0..LOOT_BPS; `pick_roll` is any u32.
pub fn roll_named_find(tier: DifficultyTier, base_chance: f32, role: Option<&str>, chance_roll: u16, pick_roll: u32) -> Option<&'static NamedFind> {
    let bar = (drop_chance(power_tier(tier), base_chance) * LOOT_BPS as f32) as u32;
    if u32::from(chance_roll) >= bar { return None; }
    let total: u32 = NAMED_FINDS.iter().map(|f| find_weight(f, role)).sum();
    let mut pick = pick_roll % total;
    for f in NAMED_FINDS.iter() {
        let w = find_weight(f, role);
        if pick < w { return Some(f); } else { pick -= w; }
    }
    None
}
/// LOOT-NOREPEAT-1 — `roll_named_find` over the finds not in `owned`: same chance bar, same weights and role skew.
/// None when the bar is missed or every find is owned, so a landed roll is always a new find.
pub fn roll_unowned_find(tier: DifficultyTier, base_chance: f32, role: Option<&str>, owned: &[&str], chance_roll: u16, pick_roll: u32) -> Option<&'static NamedFind> {
    let bar = (drop_chance(power_tier(tier), base_chance) * LOOT_BPS as f32) as u32;
    if u32::from(chance_roll) >= bar { return None; }
    let open = || NAMED_FINDS.iter().filter(|f| !owned.contains(&f.name));
    let total: u32 = open().map(|f| find_weight(f, role)).sum();
    if total == 0 { return None; }
    let mut pick = pick_roll % total;
    for f in open() {
        let w = find_weight(f, role);
        if pick < w { return Some(f); } else { pick -= w; }
    }
    None
}
/// LOOT-NOREPEAT-1 COUNCIL CHOICE (loot-design-1 §7.4): halved from 0.25 (LOOT-DROPS-WIRE-1, #738 RULINGS 6595183027) because
/// rolls no longer repeat: all six finds take about as many defeats as the first five did. Sherif may veto or retune.
pub const LOOT_BASE_CHANCE: f32 = 0.125;
pub const FINDS_SAVE: &str = "powrush_finds.json";
/// LOOT-PITY-1 COUNCIL CHOICE (loot-design-1 §7.4 "N = 8"): after this many qualifying defeats in a row with no new find,
/// the next one lifts the chance bar; the pick keeps its weights. Never shown to players. Sherif may veto or retune.
pub const PITY_AFTER: u32 = 8;
/// Pure mix of (strikes, place, finds owned): the same inputs give the same rolls.
pub const fn loot_hash(strikes: u32, place: u32, owned: u32) -> u32 {
    let h = (strikes.wrapping_mul(0x9E37_79B9) ^ place.wrapping_mul(0x85EB_CA6B) ^ owned.wrapping_mul(0xC2B2_AE35)).wrapping_mul(0x7FEB_352D);
    (h ^ (h >> 15)).wrapping_mul(0x846C_A68B) ^ (h >> 16)
}
/// Named finds earned on defeats: names only, a record with no stats. `pending` is the line waiting for `show_find`.
/// `dry` (LOOT-PITY-1) counts qualifying defeats since the last new find; saved, never shown.
/// `lift` (LOOT-FIND-TEMPER-1) is the Temper added to an owned find, by name; saved, absent means 0. Nothing writes it yet.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct FoundFinds { pub names: Vec<&'static str>, pub pending: Option<String>, pub equipped: Option<&'static str>, pub dry: u32, pub lift: std::collections::BTreeMap<&'static str, u8> }
impl FoundFinds {
    /// LOOT-FIND-TEMPER-1 — the Temper added to this find: 0 when none is saved or the find is not owned.
    pub fn lift_of(&self, name: &str) -> u8 {
        if !self.names.contains(&name) { return 0; }
        self.lift.get(name).copied().unwrap_or(0).min(TEMPER_MAX)
    }
    /// LOOT-FIND-TEMPER-1 — the find's standing with its saved lift; `f.standing()` when it has none. Read by the strike bonus only:
    /// the roll weights, the glow, the pending line and the satchel stay on the base standing.
    pub fn standing_of(&self, f: &NamedFind) -> Standing { f.standing_at(self.lift_of(f.name)) }
    /// GEAR-SLOT-1 - one slot: equip an owned named find by name via shared::economy_intent; a second equip replaces the first. True only when it set the slot.
    pub fn equip_named(&mut self, name: &str) -> bool {
        use shared::economy_intent::{
            apply_intent, EconomyIntent, EconomyState, GearEntry, InventoryOp, ItemId,
        };
        let mut state = EconomyState::default();
        for &owned in &self.names {
            if NAMED_FINDS.iter().any(|f| f.name == owned) {
                let id = ItemId::from_gear_name(owned);
                state.named_finds.insert(
                    id.clone(),
                    GearEntry {
                        id,
                        name: owned.to_string(),
                        count: 1,
                    },
                );
            }
        }
        if let Some(eq) = self.equipped {
            state.equipped_gear = Some(ItemId::from_gear_name(eq));
        }
        let target_id = ItemId::from_gear_name(name);
        let Ok(applied) = apply_intent(
            &state,
            &EconomyIntent::InventoryMove(InventoryOp::EquipGear { item_id: target_id }),
        ) else {
            return false;
        };
        let Some(eq_id) = applied.state.equipped_gear else {
            return false;
        };
        let Some(f) = NAMED_FINDS
            .iter()
            .find(|f| ItemId::from_gear_name(f.name) == eq_id && self.names.contains(&f.name))
        else {
            return false;
        };
        self.equipped = Some(f.name);
        true
    }
    /// GEAR-SLOT-1 - empty the one slot via shared::economy_intent.
    pub fn clear_equipped(&mut self) {
        use shared::economy_intent::{apply_intent, EconomyIntent, EconomyState, InventoryOp, ItemId};
        let mut state = EconomyState::default();
        if let Some(eq) = self.equipped {
            state.equipped_gear = Some(ItemId::from_gear_name(eq));
        }
        if let Ok(applied) = apply_intent(
            &state,
            &EconomyIntent::InventoryMove(InventoryOp::UnequipGear),
        ) {
            if applied.state.equipped_gear.is_none() {
                self.equipped = None;
            }
        }
    }
    /// GEAR-SLOT-1 — the equipped owned find, or None when the slot is empty, unowned or unknown. Reads `temper`/`seated` only.
    pub fn equipped_find(&self) -> Option<&'static NamedFind> {
        let name = self.equipped?;
        NAMED_FINDS.iter().find(|f| f.name == name && self.names.contains(&f.name))
    }
    /// GEAR-EQUIP-1 — next owned find in table order, then empty; false when nothing is owned.
    pub fn cycle_equipped(&mut self) -> bool {
        let owned: Vec<&'static str> = NAMED_FINDS.iter().map(|f| f.name).filter(|n| self.names.contains(n)).collect();
        if owned.is_empty() { return false; }
        let step = self.equipped.and_then(|eq| owned.iter().position(|&n| n == eq).map(|i| i + 1));
        match step {
            None => self.equip_named(owned[0]),
            Some(i) if i < owned.len() => self.equip_named(owned[i]),
            Some(_) => { self.clear_equipped(); true }
        }
    }
    /// One roll per defeat, role None, over unowned finds only (LOOT-NOREPEAT-1). A waiting line is never replaced. True when a new find lands.
    /// LOOT-PITY-1 — a miss adds one to `dry`; at `PITY_AFTER` the chance bar is lifted, so the roll lands. A waiting line or a full set leaves `dry` alone.
    pub fn drop_once(&mut self, tier: DifficultyTier, strikes: u32, place: u32) -> bool {
        if self.pending.is_some() || NAMED_FINDS.iter().all(|f| self.names.contains(&f.name)) { return false; }
        let h = loot_hash(strikes, place, self.names.len() as u32);
        let chance = if self.dry >= PITY_AFTER { 0 } else { (h % LOOT_BPS) as u16 };
        let Some(f) = roll_unowned_find(tier, LOOT_BASE_CHANCE, None, &self.names, chance, loot_hash(h, place, 1)) else {
            self.dry = self.dry.saturating_add(1);
            return false;
        };
        self.names.push(f.name); self.pending = Some(find_toast(f)); self.dry = 0; true
    }
    /// LOOT-PITY-1 — `drop_once`, then save when a find landed or `dry` moved. True when a new find lands.
    pub fn drop_once_saved(&mut self, tier: DifficultyTier, strikes: u32, place: u32) -> bool {
        let dry = self.dry;
        let landed = self.drop_once(tier, strikes, place);
        if landed || self.dry != dry { save_finds(self); }
        landed
    }
    /// FIGHT-PROGRESS-1 — one sure named find while this save owns none. Role None; the 8/4/2 roll is unchanged.
    pub fn first_find(&mut self, strikes: u32, place: u32) -> bool {
        if !self.names.is_empty() || self.pending.is_some() { return false; }
        let Some(f) = roll_named_find(DifficultyTier::Sheltered, LOOT_BASE_CHANCE, None, 0, loot_hash(loot_hash(strikes, place, 0), place, 1)) else { return false };
        self.names.push(f.name); self.pending = Some(find_toast(f)); self.dry = 0; true
    }
    pub fn encode(&self) -> String {
        let names = serde_json::to_string(&self.names).unwrap_or_default();
        // LOOT-PITY-1 — `dry` is written only when non-zero, like `equipped` only when set, so a zero-dry save keeps its v1 bytes.
        let dry = if self.dry > 0 { format!(r#","dry":{}"#, self.dry) } else { String::new() };
        // LOOT-FIND-TEMPER-1 — `lift` is written only when an owned find has a non-zero one, in table order, so a save with none keeps its bytes.
        let lifts: Vec<String> = NAMED_FINDS.iter().filter(|f| self.lift_of(f.name) > 0).map(|f| format!("{}:{}", serde_json::to_string(f.name).unwrap_or_default(), self.lift_of(f.name))).collect();
        let dry = if lifts.is_empty() { dry } else { format!(r#"{dry},"lift":{{{}}}"#, lifts.join(",")) };
        match self.equipped_find() {
            Some(f) => format!(r#"{{"schema":"{FINDS_SCHEMA}","names":{names},"equipped":{}{dry}}}"#, serde_json::to_string(f.name).unwrap_or_default()),
            None => format!(r#"{{"schema":"{FINDS_SCHEMA}","names":{names}{dry}}}"#),
        }
    }
    /// The v1 JSON object, or a pre-JSON save of one name per line. Known names only, in table order.
    pub fn decode(s: Option<&str>) -> Self {
        let s = s.unwrap_or_default();
        let names = match serde_json::from_str::<FindsDoc>(s) {
            Ok(FindsDoc {
                schema: Some(k), ..
            }) if !k.starts_with("powrush_finds") => Vec::new(),
            Ok(doc) => doc.names,
            Err(_) => s.lines().map(str::to_string).collect(),
        };
        let has = |n: &str| names.iter().any(|l| l.trim() == n);
        // GEAR-SLOT-1 — restore the slot only when its name is known and owned; unknown, unowned or foreign-schema bytes give None.
        let equipped = serde_json::from_str::<FindsDoc>(s).ok().and_then(|d| d.equipped).and_then(|name| NAMED_FINDS.iter().map(|f| f.name).find(|n| *n == name && has(n)));
        // LOOT-PITY-1 — a whole number only, capped at PITY_AFTER; a missing, negative, fractional or non-number `dry` reads 0 and keeps the names.
        let dry = serde_json::from_str::<FindsDoc>(s).ok().filter(|d| d.schema.as_deref().is_none_or(|k| k.starts_with("powrush_finds")))
            .and_then(|d| d.dry.as_u64()).map_or(0, |n| n.min(u64::from(PITY_AFTER)) as u32);
        // LOOT-FIND-TEMPER-1 — an object of known, owned names to whole numbers 1.., capped at TEMPER_MAX; any other entry or shape is dropped and keeps the names; a foreign schema has no names, so no lift.
        let lift_doc = serde_json::from_str::<FindsDoc>(s).ok().map(|d| d.lift);
        let lift = NAMED_FINDS.iter().filter(|f| has(f.name))
            .filter_map(|f| lift_doc.as_ref()?.get(f.name)?.as_u64().filter(|n| *n > 0).map(|n| (f.name, n.min(u64::from(TEMPER_MAX)) as u8))).collect();
        FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).filter(|n| has(n)).collect(), pending: None, equipped, dry, lift }
    }
}
pub const FINDS_SCHEMA: &str = "powrush_finds_v1";
/// `powrush_finds.json` body. Unknown fields and unknown names are ignored on load.
#[derive(serde::Deserialize)]
struct FindsDoc {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    equipped: Option<String>,
    #[serde(default)]
    dry: serde_json::Value,
    #[serde(default)]
    lift: serde_json::Value,
}
pub fn find_line(f: &NamedFind) -> String { format!("{} · {}", f.name, f.sentence) }
/// FIGHT-END-1 — the find line on the pulse strip: "Found" and the name, at most 44 characters (UI-DOCTRINE-1). The sentence stays in the satchel row.
pub fn find_toast(f: &NamedFind) -> String { format!("Found {}", f.name) }
/// The waiting line shows only once the calm queue is done and the current pulse line has expired.
pub fn find_ready(calm_done: bool, pulse_until: f64, now: f64) -> bool { calm_done && pulse_until <= now }
/// Live, then `.bak`, read raw like wood: `read_named` rejects the pre-JSON newline save, so it cannot be the only path.
pub fn load_finds(mut finds: ResMut<FoundFinds>) {
    use shared::user_persist::{read_backup_bytes, read_live_bytes, RawPersist};
    let read = |raw: std::io::Result<RawPersist>| match raw {
        Ok(RawPersist::Bytes(b)) => Some(FoundFinds::decode(std::str::from_utf8(&b).ok())),
        _ => None,
    };
    *finds = read(read_live_bytes(FINDS_SAVE))
        .filter(|f| !f.names.is_empty())
        .or_else(|| read(read_backup_bytes(FINDS_SAVE)))
        .unwrap_or_default();
}
/// FINDS-SAVE-WARN-1. True when the finds were written. False when the write failed (a `warn!` line, never player text). Callers may ignore it.
pub fn save_finds(finds: &FoundFinds) -> bool {
    match shared::user_persist::write_named(FINDS_SAVE, finds.encode()) {
        Ok(()) => true,
        Err(e) => { warn!(target: "powrush::finds", "finds write failed: {e}"); false }
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::difficulty::TIERS;
    use shared::temper::VENDOR_STANDING_CEILING;
    fn sweep(mut f: impl FnMut(u16, u32)) {
        let mut s: u32 = 0x2545_F491;
        for _ in 0..512 {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f(((s >> 16) % LOOT_BPS) as u16, s);
        }
    }

    #[test]
    fn loot_drops_weights_floor_total_and_role_skew() {
        assert!(NAMED_FINDS.iter().all(|f| find_weight(f, None) >= 2));
        assert_eq!(NAMED_FINDS.iter().map(|f| find_weight(f, None)).sum::<u32>(), 28);
        for f in NAMED_FINDS.iter() {
            assert_eq!(find_weight(f, Some(f.role)), find_weight(f, None) * ROLE_SKEW);
            assert_eq!(find_weight(f, Some("no-such-role")), find_weight(f, None));
        }
    }

    #[test]
    fn loot_drops_unbroken_power_never_above_sworn() {
        assert_eq!(power_tier(DifficultyTier::Unbroken), DifficultyTier::Sworn);
        sweep(|c, p| {
            let name = |t| roll_named_find(t, 0.5, Some("tend"), c, p).map(|f| f.name);
            assert_eq!(name(DifficultyTier::Unbroken), name(DifficultyTier::Sworn));
        });
    }

    #[test]
    fn loot_drops_every_find_above_vendor_ceiling() {
        for t in TIERS {
            sweep(|c, p| if let Some(f) = roll_named_find(t, 1.0, None, c, p) {
                assert!(f.standing() > VENDOR_STANDING_CEILING, "{}", f.name);
            });
        }
        assert!(roll_named_find(DifficultyTier::Sworn, 1.0, None, 9_999, 0).is_none());
        let src = include_str!("loot_drops.rs").split("#[cfg(test)]").next().expect("prefix");
        for banned in ["fn convert", "fn exchange", "fn trade", "fn buy", "fn sell"] {
            assert!(!src.contains(banned), "no conversion fn: {banned}");
        }
    }

    #[test]
    fn loot_drops_wire_seeded_rolls_repeat_owned_silent_all_owned_never() {
        let (mut found, all) = (0, FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), pending: None, equipped: None, dry: 0, lift: Default::default() });
        for s in 0..2048 {
            let (mut a, mut b, mut c) = (FoundFinds::default(), FoundFinds::default(), all.clone());
            assert!(a.drop_once(DifficultyTier::Sworn, s, 1) == b.drop_once(DifficultyTier::Sworn, s, 1) && a == b && loot_hash(s, 1, 0) == loot_hash(s, 1, 0));
            assert!(!c.drop_once(DifficultyTier::Sworn, s, 1) && c == all, "all owned never drops");
            let Some(line) = a.pending.take() else { assert_eq!(a, FoundFinds { dry: 1, ..FoundFinds::default() }); continue };
            found += 1;
            assert!(NAMED_FINDS.iter().any(|n| n.name == a.names[0] && line == find_toast(n)));
            let mut w = FoundFinds { names: vec![], pending: Some(line), equipped: None, dry: 0, lift: Default::default() };
            assert!(!w.drop_once(DifficultyTier::Sworn, s, 1) && w.names.is_empty(), "no re-roll while a line waits");
            let mut o = FoundFinds { names: a.names.clone(), pending: None, equipped: None, dry: 0, lift: Default::default() };
            if o.drop_once(DifficultyTier::Sworn, s, 0) { assert!(o.names[1] != o.names[0]) } else { assert!(o.names.len() == 1 && o.pending.is_none()) }
        }
        assert!(found > 0);
    }
    #[test]
    fn loot_drops_wire_save_round_trip_and_ready_gate() {
        let f = FoundFinds { names: vec![NAMED_FINDS[1].name, NAMED_FINDS[4].name], pending: Some("x".into()), equipped: None, dry: 0, lift: Default::default() };
        assert_eq!(FoundFinds::decode(Some(&f.encode())), FoundFinds { pending: None, ..f.clone() });
        assert!(FoundFinds::decode(Some("no such find\n")) == FoundFinds::default() && FoundFinds::decode(None) == FoundFinds::default());
        assert!(!find_ready(false, 0.0, 10.0) && !find_ready(true, 12.0, 10.0) && find_ready(true, 10.0, 10.0) && FINDS_SAVE == "powrush_finds.json");
    }

    /// Exact bytes the pre-JSON `encode` wrote for NAMED_FINDS[1] then [4].
    pub(crate) const OLD_FINDS: &[u8] = b"Steady Climate Pick\nQuiet Harmony Loom";
    /// Runs `body` with `POWRUSH_USER_DIR` on a fresh temp dir. The crate env lock covers the whole span, from the dir reset through cleanup.
    pub(crate) fn in_user_dir<R>(tag: &str, body: impl FnOnce(&std::path::Path) -> R) -> R {
        let dir = std::env::temp_dir().join(format!("powrush-finds-{tag}-{}", std::process::id()));
        let _guard = crate::test_env::lock();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("powrush_seal.json"), b"{}").unwrap();
        let (env, prev) = (shared::user_persist::USER_DIR_OVERRIDE_ENV, std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok());
        std::env::set_var(env, &dir);
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(&dir)));
        match prev { Some(v) => std::env::set_var(env, v), None => std::env::remove_var(env) }
        let _ = std::fs::remove_dir_all(&dir);
        out.unwrap_or_else(|p| std::panic::resume_unwind(p))
    }

    /// FSW1 — the finds dir is not reset or sealed until `test_env::lock` is held.
    #[test]
    fn fsw1_seal_dir_untouched_until_lock() {
        let held = crate::test_env::lock();
        let temp = std::env::temp_dir();
        let name = format!("powrush-finds-fsw1-{}", std::process::id());
        let dir = temp.join(&name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("sentinel"), b"1").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            tx.send(()).unwrap();
            in_user_dir("fsw1", |d| (
                d.join("powrush_seal.json").exists(),
                crate::test_env::USER_DIR_ENV_LOCK.try_lock().is_err(),
                std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV).as_deref() == Some(d.as_os_str()),
            ))
        });
        rx.recv().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
        while std::time::Instant::now() < deadline {
            let sealed = std::fs::read_dir(&temp).unwrap().flatten().any(|ent| {
                ent.file_name().to_str().is_some_and(|n| n.starts_with(&name)) && ent.path().join("powrush_seal.json").exists()
            });
            assert!(!sealed, "FSW1: seal written before the lock was released");
            assert!(dir.join("sentinel").exists(), "FSW1: sentinel removed before the lock was released");
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let env = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let recorded = std::env::var_os(env);
        drop(held);
        assert_eq!(worker.join().unwrap(), (true, true, true), "FSW1: seal, lock held, env is the dir");
        assert!(!dir.exists(), "FSW1: finds dir removed after the body");
        let _again = crate::test_env::lock();
        assert_eq!(std::env::var_os(env), recorded, "FSW1: env restored after the body");
    }

    /// What the Startup `load_finds` system leaves in `FoundFinds`.
    fn loaded() -> FoundFinds {
        let mut app = App::new();
        app.init_resource::<FoundFinds>().add_systems(Startup, load_finds);
        crate::test_env::single_thread(&mut app);
        app.update();
        app.world().resource::<FoundFinds>().clone()
    }
    fn two() -> FoundFinds { FoundFinds { names: vec![NAMED_FINDS[1].name, NAMED_FINDS[4].name], pending: None, equipped: None, dry: 0, lift: Default::default() } }

    /// LTS2 (H3) — the exact old newline bytes load from the live file, and from `.bak` when live is gone or unreadable.
    #[test]
    fn lts2_old_newline_bytes_load_live_then_bak() {
        in_user_dir("lts2", |dir| {
            let (live, bak) = (dir.join(FINDS_SAVE), dir.join(format!("{FINDS_SAVE}.bak")));
            std::fs::write(&live, OLD_FINDS).unwrap();
            assert!(shared::user_persist::read_named(FINDS_SAVE).is_err(), "global JSON rule stays");
            assert_eq!(loaded(), two());
            std::fs::rename(&live, &bak).unwrap();
            assert_eq!(loaded(), two(), "old bytes in .bak");
            std::fs::write(&live, b"").unwrap();
            assert_eq!(loaded(), two(), "empty live falls back to .bak");
        });
    }

    /// LTS3 (H3) — new saves are one JSON value with the v1 schema and round-trip through user_persist; `pending` is not saved.
    #[test]
    fn lts3_finds_save_is_json_and_round_trips() {
        let f = FoundFinds { pending: Some("x".into()), ..two() };
        assert_eq!(f.encode(), r#"{"schema":"powrush_finds_v1","names":["Steady Climate Pick","Quiet Harmony Loom"]}"#);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&f.encode()).unwrap()["schema"], "powrush_finds_v1");
        assert_eq!(FoundFinds::decode(Some(&f.encode())), two());
        in_user_dir("lts3", |dir| {
            save_finds(&FoundFinds { names: vec![NAMED_FINDS[1].name], pending: None, equipped: None, dry: 0, lift: Default::default() });
            save_finds(&f);
            assert_eq!(FoundFinds::decode(shared::user_persist::read_named(FINDS_SAVE).ok().as_deref()), two());
            let bak = std::fs::read_to_string(dir.join(format!("{FINDS_SAVE}.bak"))).unwrap();
            assert_eq!(FoundFinds::decode(Some(&bak)).names, vec![NAMED_FINDS[1].name], "prior JSON save kept as .bak");
            assert_eq!(loaded(), two());
        });
    }

    /// LTS4 (H3) — the SessionBlob v1 literal stays in local_session_persist.rs, right above its `run_best, None` load, and finds stay out of that file.
    #[test]
    fn lts4_session_v1_literal_pinned() {
        const V1: &str = r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":0,"first_harvest_lived":false,"whisper_lived":false}"#;
        let src = include_str!("local_session_persist.rs");
        assert!(src.lines().zip(src.lines().skip(1)).any(|(l, n)| l.contains(&format!("fs::write(&temp.path, r#\"{V1}\"#)")) && n.contains("run_best, None")), "v1 literal moved");
        assert!(!src.contains("finds"));
        let v: serde_json::Value = serde_json::from_str(V1).unwrap();
        assert_eq!((v["vitality"].as_f64(), v["harmony"].as_f64(), v["joy"].as_f64()), (Some(1.0), Some(0.0), Some(0.0)));
    }

    /// LTS5 (H3) — an extra field and an unknown name keep the known names; a foreign schema loads empty.
    #[test]
    fn lts5_finds_forward_compat_extra_field() {
        let s = r#"{"schema":"powrush_finds_v1","names":["Quiet Harmony Loom","no such find","Steady Climate Pick"],"later":{"x":1}}"#;
        assert_eq!(FoundFinds::decode(Some(s)), two());
        in_user_dir("lts5", |dir| {
            std::fs::write(dir.join(FINDS_SAVE), s).unwrap();
            assert_eq!(loaded(), two());
        });
        assert_eq!(FoundFinds::decode(Some(r#"{"schema":"powrush_house_v1","names":["Steady Climate Pick"]}"#)), FoundFinds::default());
    }

    /// GS1 (H3) — an owned `equipped` name in v1 bytes loads live, then from `.bak`, and survives a save and relaunch.
    /// No key, legacy newline bytes, an unowned, unknown or null name and a foreign schema all load `equipped: None`.
    #[test]
    fn gs1_equipped_saves_in_v1_and_loads_fail_closed() {
        let v1 = |eq: &str| format!(r#"{{"schema":"powrush_finds_v1","names":["Steady Climate Pick","Quiet Harmony Loom"],"equipped":{eq}}}"#);
        let (loom, loom_v1) = (FoundFinds { equipped: Some(NAMED_FINDS[4].name), ..two() }, v1(r#""Quiet Harmony Loom""#));
        assert_eq!((FoundFinds::decode(Some(&loom_v1)), loom.encode()), (loom.clone(), loom_v1.clone()));
        for eq in [r#""Yard-Worn Tend Hook""#, r#""no such find""#, "null"] {
            assert_eq!(FoundFinds::decode(Some(&v1(eq))), two(), "{eq}");
        }
        assert_eq!(FoundFinds::decode(Some(&two().encode())), two(), "v1 with no key");
        assert_eq!(FoundFinds::decode(std::str::from_utf8(OLD_FINDS).ok()), two(), "legacy newline");
        let foreign = r#"{"schema":"powrush_house_v1","names":["Quiet Harmony Loom"],"equipped":"Quiet Harmony Loom"}"#;
        assert_eq!(FoundFinds::decode(Some(foreign)), FoundFinds::default());
        in_user_dir("gs1", |dir| {
            let (live, bak) = (dir.join(FINDS_SAVE), dir.join(format!("{FINDS_SAVE}.bak")));
            std::fs::write(&live, &loom_v1).unwrap();
            assert_eq!(loaded(), loom);
            std::fs::rename(&live, &bak).unwrap();
            assert_eq!(loaded(), loom, "owned slot from .bak");
            std::fs::write(&live, v1(r#""no such find""#)).unwrap();
            assert_eq!(loaded(), two(), "unknown name: names kept, slot empty");
            save_finds(&loom);
            assert_eq!(loaded(), loom, "save then relaunch keeps the slot");
            std::fs::write(&live, OLD_FINDS).unwrap();
            assert_eq!(loaded(), two(), "legacy newline bytes");
        });
    }

    /// G4 — `cycle_equipped` walks table order then clears; empty owns are a no-op.
    #[test]
    fn g4_cycle_equipped_unit_order_then_clear() {
        let mut f = two();
        assert!(f.cycle_equipped() && f.equipped == Some(NAMED_FINDS[1].name));
        assert!(f.cycle_equipped() && f.equipped == Some(NAMED_FINDS[4].name));
        assert!(f.cycle_equipped() && f.equipped.is_none() && !f.encode().contains("equipped"));
        assert!(!FoundFinds::default().cycle_equipped());
    }

    /// GS3 — one slot: a second owned equip replaces the first, an unowned or unknown name is a no-op, and clear empties it.
    #[test]
    fn gs3_one_slot_replaces_and_clears() {
        let mut f = two();
        assert!(f.equip_named(NAMED_FINDS[1].name) && f.equipped == Some(NAMED_FINDS[1].name));
        assert!(f.equip_named(NAMED_FINDS[4].name) && f.equipped == Some(NAMED_FINDS[4].name), "the second equip replaces the first");
        for name in [NAMED_FINDS[0].name, "no such find", ""] {
            assert!(!f.equip_named(name) && f.equipped == Some(NAMED_FINDS[4].name), "{name:?} is a no-op");
        }
        assert_eq!(f.encode().matches(r#""equipped":"#).count(), 1);
        f.clear_equipped();
        assert!(f == two() && f.equipped_find().is_none() && !FoundFinds::default().equip_named(NAMED_FINDS[4].name));
        for s in 0..512 {
            let (mut a, mut b) = (FoundFinds { equipped: Some(NAMED_FINDS[4].name), ..two() }, two());
            assert_eq!(a.drop_once(DifficultyTier::Sworn, s, 1), b.drop_once(DifficultyTier::Sworn, s, 1));
            assert_eq!((a.names, a.pending, a.equipped), (b.names, b.pending, Some(NAMED_FINDS[4].name)));
        }
    }
    /// FP6 — first_find lands on every sweep seed at Sanctuary, and never while owned or waiting.
    #[test]
    fn fp6_first_find_sure_once_on_the_sweep() {
        let place = shared::hex_travel::PlaceId::Sanctuary as u32;
        sweep(|_, seed| {
            let mut f = FoundFinds::default();
            assert!(f.first_find(seed, place));
            let named = NAMED_FINDS.iter().find(|n| n.name == f.names[0]).unwrap();
            assert_eq!((f.names.len(), f.pending.as_deref()), (1, Some(find_toast(named).as_str())));
            assert!(!f.first_find(seed, place) && f.names.len() == 1 && f.pending.is_some());
            let mut owned = FoundFinds { names: vec![NAMED_FINDS[0].name], pending: None, equipped: None, dry: 0, lift: Default::default() };
            assert!(!owned.first_find(seed, place) && owned.names.len() == 1 && owned.pending.is_none());
            let mut wait = FoundFinds { pending: Some("x".into()), ..FoundFinds::default() };
            assert!(!wait.first_find(seed, place) && wait.names.is_empty() && wait.pending.as_deref() == Some("x"));
        });
    }

    /// NR1 (LOOT-NOREPEAT-1) — the unowned roll never yields an owned find, for every owned subset; all owned gives none;
    /// the chance bar and the Unbroken-reads-as-Sworn rule are the same as `roll_named_find`.
    #[test]
    fn nr1_unowned_roll_never_yields_owned_for_every_subset() {
        for mask in 0u32..64 {
            let owned: Vec<&str> = NAMED_FINDS.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, f)| f.name).collect();
            sweep(|c, p| {
                let got = roll_unowned_find(DifficultyTier::Sworn, 1.0, None, &owned, 0, p);
                assert_eq!(got.is_none(), mask == 63, "mask {mask}");
                assert!(got.is_none_or(|f| !owned.contains(&f.name)), "mask {mask}");
                let name = |t| roll_unowned_find(t, 0.5, Some("tend"), &owned, c, p).map(|f| f.name);
                assert_eq!(name(DifficultyTier::Unbroken), name(DifficultyTier::Sworn));
            });
        }
        let bar = (drop_chance(DifficultyTier::Sheltered, LOOT_BASE_CHANCE) * LOOT_BPS as f32) as u16;
        assert!(roll_unowned_find(DifficultyTier::Sheltered, LOOT_BASE_CHANCE, None, &[], bar - 1, 0).is_some());
        assert!(roll_unowned_find(DifficultyTier::Sheltered, LOOT_BASE_CHANCE, None, &[], bar, 0).is_none());
    }

    /// NR2 — over the unowned finds the pick keeps the 8/4/2 weights and the role skew, exactly.
    #[test]
    fn nr2_unowned_pick_keeps_weights_and_role_skew() {
        let owned = [NAMED_FINDS[0].name, NAMED_FINDS[1].name];
        for role in [None, Some("mend"), Some("record")] {
            let rest: Vec<&NamedFind> = NAMED_FINDS.iter().filter(|f| !owned.contains(&f.name)).collect();
            let total: u32 = rest.iter().map(|f| find_weight(f, role)).sum();
            for f in &rest {
                let hits = (0..total).filter(|p| roll_unowned_find(DifficultyTier::Sworn, 1.0, role, &owned, 0, *p).is_some_and(|g| g.name == f.name)).count() as u32;
                assert_eq!(hits, find_weight(f, role), "{} {:?}", f.name, role);
            }
        }
    }

    /// NR3 — `drop_once` never lands an owned find: a run of defeats collects all six once each, then stops.
    #[test]
    fn nr3_drop_once_collects_each_find_once_then_stops() {
        for place in [1u32, 2, 7] {
            let mut f = FoundFinds::default();
            for s in 0..20_000u32 {
                if f.drop_once(DifficultyTier::Sheltered, s, place) { assert!(f.pending.take().is_some()); }
                let mut seen = f.names.clone(); seen.sort(); seen.dedup();
                assert_eq!(seen.len(), f.names.len(), "no repeat at place {place}");
            }
            assert_eq!(f.names.len(), NAMED_FINDS.len(), "place {place}");
            let before = f.clone();
            assert!(!f.drop_once(DifficultyTier::Sworn, 3, place) && f == before);
        }
    }

    /// NR4 — COUNCIL CHOICE base chance 0.125 per qualifying defeat: Sheltered 1250, Steady 1437, Sworn 1625 bps; Unbroken reads as Sworn.
    #[test]
    fn nr4_base_chance_council_choice() {
        assert_eq!(LOOT_BASE_CHANCE, 0.125);
        let bps = |t| (drop_chance(t, LOOT_BASE_CHANCE) * LOOT_BPS as f32) as u32;
        assert_eq!(TIERS.map(|t| bps(power_tier(t))), [1250, 1437, 1625, 1625]);
    }

    /// PT1 (LOOT-PITY-1) — a missed qualifying roll adds one to `dry` and a new find resets it; a waiting line, a full set
    /// and the sure first find never add to it, and the first find resets it.
    #[test]
    fn pt1_dry_counts_misses_resets_on_a_find_and_skips_wait_and_full() {
        let mut f = FoundFinds { names: vec![NAMED_FINDS[0].name], ..FoundFinds::default() };
        let (mut misses, mut lands) = (0, 0);
        for s in 0..4096u32 {
            let before = f.dry;
            if f.drop_once(DifficultyTier::Sheltered, s, 1) {
                lands += 1;
                assert_eq!(f.dry, 0, "a new find resets dry");
                f = FoundFinds { names: vec![NAMED_FINDS[0].name], dry: 0, ..FoundFinds::default() };
            } else {
                misses += 1;
                assert_eq!(f.dry, before + 1, "a miss adds one");
            }
        }
        assert!(misses > 0 && lands > 0);
        let mut wait = FoundFinds { pending: Some("x".into()), dry: 3, ..FoundFinds::default() };
        assert!(!wait.drop_once(DifficultyTier::Sworn, 7, 1) && wait.dry == 3 && wait.names.is_empty(), "a waiting line skips the roll and the count");
        let mut full = FoundFinds { names: NAMED_FINDS.iter().map(|n| n.name).collect(), dry: 5, ..FoundFinds::default() };
        let before = full.clone();
        for s in 0..64 { assert!(!full.drop_once(DifficultyTier::Sworn, s, 1) && full == before, "a full set leaves dry alone"); }
        let mut first = FoundFinds { dry: 6, ..FoundFinds::default() };
        assert!(first.first_find(1, shared::hex_travel::PlaceId::Sanctuary as u32) && first.dry == 0, "the first find resets dry");
        let mut owned = FoundFinds { names: vec![NAMED_FINDS[0].name], dry: 6, ..FoundFinds::default() };
        assert!(!owned.first_find(1, 1) && owned.dry == 6, "a refused first find leaves dry alone");
    }

    /// PT2 — at `PITY_AFTER` dry defeats the next qualifying roll always lands a new find, for every owned subset short of
    /// the full set; one below it a miss still misses. A run of defeats never goes more than `PITY_AFTER` in a row without a find.
    #[test]
    fn pt2_sure_new_find_at_pity_after_and_streak_never_longer() {
        for mask in 0u32..63 {
            let owned: Vec<&'static str> = NAMED_FINDS.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, f)| f.name).collect();
            for s in 0..256u32 {
                for t in TIERS {
                    let mut f = FoundFinds { names: owned.clone(), dry: PITY_AFTER, ..FoundFinds::default() };
                    assert!(f.drop_once(t, s, 3), "mask {mask} seed {s}");
                    assert!(f.names.len() == owned.len() + 1 && !owned.contains(f.names.last().unwrap()) && f.dry == 0 && f.pending.is_some());
                    let mut g = FoundFinds { names: owned.clone(), dry: PITY_AFTER - 1, ..FoundFinds::default() };
                    let mut plain = FoundFinds { names: owned.clone(), ..FoundFinds::default() };
                    assert_eq!(g.drop_once(t, s, 3), plain.drop_once(t, s, 3), "below PITY_AFTER the roll is unchanged");
                    if g.pending.is_none() { assert_eq!(g.dry, PITY_AFTER); }
                }
            }
        }
        for place in [1u32, 2, 7] {
            let (mut f, mut run, mut longest) = (FoundFinds::default(), 0u32, 0u32);
            for s in 0..20_000u32 {
                if f.names.len() == NAMED_FINDS.len() { f.names.truncate(1); }
                if f.drop_once(DifficultyTier::Sheltered, s, place) { f.pending = None; run = 0; } else { run += 1; longest = longest.max(run); }
            }
            assert_eq!(longest, PITY_AFTER, "place {place}: the longest dry run is exactly PITY_AFTER");
        }
    }

    /// PT3 — `dry` round-trips in v1 bytes only when non-zero; a missing, bad or foreign `dry` reads 0 and keeps the names;
    /// a large one is capped at `PITY_AFTER`; legacy newline bytes read 0; it loads live, then from `.bak`.
    #[test]
    fn pt3_dry_saves_in_v1_and_loads_fail_closed() {
        let v1 = |dry: &str| format!(r#"{{"schema":"powrush_finds_v1","names":["Steady Climate Pick","Quiet Harmony Loom"],"dry":{dry}}}"#);
        let three = FoundFinds { dry: 3, ..two() };
        assert_eq!((three.encode(), FoundFinds::decode(Some(&v1("3")))), (v1("3"), three.clone()));
        assert!(!two().encode().contains("dry"));
        let geared = FoundFinds { equipped: Some(NAMED_FINDS[4].name), dry: 2, ..two() };
        assert_eq!(FoundFinds::decode(Some(&geared.encode())), geared);
        for bad in ["-1", "1.5", r#""4""#, "null", "[]", "{}"] {
            assert_eq!(FoundFinds::decode(Some(&v1(bad))), two(), "{bad}");
        }
        assert_eq!(FoundFinds::decode(Some(&v1("4000000000000"))).dry, PITY_AFTER);
        assert_eq!(FoundFinds::decode(std::str::from_utf8(OLD_FINDS).ok()), two());
        assert_eq!(FoundFinds::decode(Some(r#"{"schema":"powrush_house_v1","names":["Steady Climate Pick"],"dry":5}"#)), FoundFinds::default());
        in_user_dir("pt3", |dir| {
            let (live, bak) = (dir.join(FINDS_SAVE), dir.join(format!("{FINDS_SAVE}.bak")));
            std::fs::write(&live, v1("3")).unwrap();
            assert_eq!(loaded(), three);
            std::fs::rename(&live, &bak).unwrap();
            assert_eq!(loaded(), three, "dry from .bak");
        });
    }

    /// PT4 — COUNCIL CHOICE `PITY_AFTER` = 8; pity lifts only the chance bar: the pick is the plain unowned pick at chance 0,
    /// so the 8/4/2 weights hold and the find line is the plain line.
    #[test]
    fn pt4_pity_after_council_choice_and_pick_unchanged() {
        assert_eq!(PITY_AFTER, 8);
        for s in 0..2048u32 {
            let owned = [NAMED_FINDS[2].name];
            let mut f = FoundFinds { names: owned.to_vec(), dry: PITY_AFTER, ..FoundFinds::default() };
            let h = loot_hash(s, 5, 1);
            let want = roll_unowned_find(DifficultyTier::Sheltered, LOOT_BASE_CHANCE, None, &owned, 0, loot_hash(h, 5, 1)).unwrap();
            assert!(f.drop_once(DifficultyTier::Sheltered, s, 5));
            assert_eq!((f.names[1], f.pending.as_deref()), (want.name, Some(find_toast(want).as_str())));
        }
    }

    /// PT5 — `drop_once_saved` writes the save when a find lands or `dry` moves, and writes nothing on a full set or a waiting line;
    /// the defeat wire in combat_core.rs calls it.
    #[test]
    fn pt5_drop_once_saved_writes_dry_and_finds_only_on_change() {
        in_user_dir("pt5", |dir| {
            let live = dir.join(FINDS_SAVE);
            let mut full = FoundFinds { names: NAMED_FINDS.iter().map(|n| n.name).collect(), dry: 2, ..FoundFinds::default() };
            assert!(!full.drop_once_saved(DifficultyTier::Sworn, 1, 1) && !live.exists(), "full set: no write");
            let mut wait = FoundFinds { pending: Some("x".into()), ..two() };
            assert!(!wait.drop_once_saved(DifficultyTier::Sworn, 1, 1) && !live.exists(), "waiting line: no write");
            let mut f = two();
            let s = (0..4096u32).find(|&s| !two().drop_once(DifficultyTier::Sheltered, s, 1)).unwrap();
            assert!(!f.drop_once_saved(DifficultyTier::Sheltered, s, 1));
            assert_eq!(loaded(), FoundFinds { dry: 1, ..two() }, "a miss saves dry");
            let mut p = FoundFinds { dry: PITY_AFTER, ..two() };
            assert!(p.drop_once_saved(DifficultyTier::Sheltered, s, 1));
            assert_eq!((loaded(), loaded().names.len()), (FoundFinds::decode(Some(&p.encode())), 3), "a find saves names and dry 0");
            assert_eq!(p.dry, 0);
        });
        let wire = include_str!("combat_core.rs").split("#[cfg(test)]").next().expect("prefix");
        assert!(wire.matches("f.drop_once_saved(tier, combat.strikes, travel.current as u32)").count() == 1 && !wire.contains(".drop_once(tier"), "the defeat wire saves through drop_once_saved");
    }

    fn lifted(lifts: &[(&'static str, u8)]) -> FoundFinds { FoundFinds { lift: lifts.iter().copied().collect(), ..two() } }
    const PICK: &str = "Steady Climate Pick";

    /// FT1 — no saved lift reads 0 and `standing_of` is `standing()`; a lift is by name, only for an owned find, capped at TEMPER_MAX;
    /// the same lift lifts the standing on the same ladder as `standing_at`.
    #[test]
    fn ft1_lift_of_and_standing_of_read_zero_without_a_lift() {
        let all = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), ..FoundFinds::default() };
        for f in NAMED_FINDS.iter() { assert_eq!((all.lift_of(f.name), all.standing_of(f)), (0, f.standing()), "{}", f.name); }
        assert_eq!(FoundFinds::default().lift_of(PICK), 0);
        let pick = NAMED_FINDS.iter().find(|f| f.name == PICK).unwrap();
        for l in 0..=TEMPER_MAX { assert_eq!(lifted(&[(PICK, l)]).standing_of(pick), pick.standing_at(l), "lift {l}"); }
        assert_eq!(lifted(&[(PICK, 200)]).lift_of(PICK), TEMPER_MAX, "a huge lift reads as TEMPER_MAX");
        let other = NAMED_FINDS[4].name;
        assert_eq!(lifted(&[(other, 5)]).standing_of(pick), pick.standing(), "a lift on another find moves nothing");
        let unowned = FoundFinds { names: vec![other], lift: [(PICK, 5)].into_iter().collect(), ..FoundFinds::default() };
        assert_eq!((unowned.lift_of(PICK), unowned.standing_of(pick)), (0, pick.standing()), "an unowned find has no lift");
    }

    /// FT2 — the strike bonus reads the lifted standing: no lift is exactly the old Worn 0 / Kept 1 / Proven 2 / Storied 3 table;
    /// the Pick (Kept) gives +1 at lift 0 or 1, +2 at 2, +3 at 5; a lift never turns a bonus on without an owned, equipped find.
    #[test]
    fn ft2_strike_bonus_reads_lifted_standing_and_zero_is_unchanged() {
        use crate::combat_core::equipped_strike_bonus as bonus;
        let table = |s: Standing| match s { Standing::Worn => 0, Standing::Kept => 1, Standing::Proven => 2, Standing::Storied => 3 };
        for f in NAMED_FINDS.iter() {
            let geared = FoundFinds { names: vec![f.name], equipped: Some(f.name), ..FoundFinds::default() };
            assert_eq!(bonus(Some(&geared)), table(f.standing()), "{} lift 0", f.name);
            for l in 0..=TEMPER_MAX {
                let g = FoundFinds { lift: [(f.name, l)].into_iter().collect(), ..geared.clone() };
                assert_eq!(bonus(Some(&g)), table(f.standing_at(l)), "{} lift {l}", f.name);
            }
        }
        let geared = |l: u8| FoundFinds { equipped: Some(PICK), lift: [(PICK, l)].into_iter().collect(), ..two() };
        assert_eq!([0, 1, 2, 5, 200].map(|l| bonus(Some(&geared(l)))), [1, 1, 2, 3, 3]);
        assert_eq!(bonus(Some(&FoundFinds { lift: [(PICK, 9)].into_iter().collect(), ..FoundFinds::default() })), 0, "no slot");
        assert_eq!(bonus(Some(&FoundFinds { equipped: Some(PICK), lift: [(PICK, 9)].into_iter().collect(), ..FoundFinds::default() })), 0, "unowned");
        assert_eq!(bonus(Some(&FoundFinds { equipped: Some("no such find"), lift: [("no such find", 9)].into_iter().collect(), ..two() })), 0, "unknown");
        assert_eq!(bonus(None), 0);
    }

    /// FT3 — `lift` saves in v1 bytes only when an owned find has a non-zero one, in table order after `dry`; a save with none keeps
    /// its bytes; a missing, bad or foreign `lift` reads none and keeps the names, the slot and `dry`; a large one is capped.
    #[test]
    fn ft3_lift_saves_in_v1_and_loads_fail_closed() {
        let v1 = |tail: &str| format!(r#"{{"schema":"powrush_finds_v1","names":["Steady Climate Pick","Quiet Harmony Loom"]{tail}}}"#);
        assert_eq!(two().encode(), v1(""));
        assert_eq!(FoundFinds { lift: [(PICK, 0)].into_iter().collect(), ..two() }.encode(), v1(""), "a zero lift is not written");
        assert_eq!(FoundFinds { lift: [(NAMED_FINDS[0].name, 3)].into_iter().collect(), ..two() }.encode(), v1(""), "an unowned find's lift is not written");
        let both = lifted(&[(NAMED_FINDS[4].name, 1), (PICK, 2)]);
        assert_eq!(both.encode(), v1(r#","lift":{"Steady Climate Pick":2,"Quiet Harmony Loom":1}"#), "table order");
        assert_eq!(FoundFinds::decode(Some(&both.encode())), both);
        let busy = FoundFinds { equipped: Some(PICK), dry: 3, ..lifted(&[(PICK, 4)]) };
        assert_eq!(busy.encode(), v1(r#","dry":3,"lift":{"Steady Climate Pick":4}"#).replace(r#"]"#, r#"],"equipped":"Steady Climate Pick""#));
        assert_eq!(FoundFinds::decode(Some(&busy.encode())), busy);
        assert_eq!(FoundFinds::decode(Some(&v1(r#","lift":{"Steady Climate Pick":4000000000000}"#))), lifted(&[(PICK, TEMPER_MAX)]));
        for bad in ["-1", "1.5", r#""2""#, "null", "0", "[]", "{}", "true"] {
            let doc = v1(&format!(r#","dry":2,"lift":{{"Steady Climate Pick":{bad}}}"#));
            assert_eq!(FoundFinds::decode(Some(&doc)), FoundFinds { dry: 2, ..two() }, "{bad}");
        }
        for bad in ["null", "[1]", r#""x""#, "3", "[]", r#"{"No Such Find":2,"Yard-Worn Tend Hook":2}"#] {
            assert_eq!(FoundFinds::decode(Some(&v1(&format!(r#","dry":2,"lift":{bad}"#)))), FoundFinds { dry: 2, ..two() }, "{bad}");
        }
        assert_eq!(FoundFinds::decode(Some(&v1(r#","lift":{"Steady Climate Pick":2,"Yard-Worn Tend Hook":2,"No Such Find":2}"#))), lifted(&[(PICK, 2)]), "unknown and unowned names drop");
        assert_eq!(FoundFinds::decode(std::str::from_utf8(OLD_FINDS).ok()), two());
        assert_eq!(FoundFinds::decode(Some(r#"{"schema":"powrush_house_v1","names":["Steady Climate Pick"],"lift":{"Steady Climate Pick":2}}"#)), FoundFinds::default());
    }

    /// FT4 — a lift loads live, then from `.bak`, and a find landing through `drop_once_saved` keeps it in the save.
    #[test]
    fn ft4_lift_loads_live_and_bak_and_survives_a_landing_save() {
        let want = lifted(&[(PICK, 2)]);
        in_user_dir("ft4", |dir| {
            let (live, bak) = (dir.join(FINDS_SAVE), dir.join(format!("{FINDS_SAVE}.bak")));
            std::fs::write(&live, want.encode()).unwrap();
            assert_eq!(loaded(), want);
            std::fs::rename(&live, &bak).unwrap();
            assert_eq!(loaded(), want, "lift from .bak");
            let mut p = FoundFinds { dry: PITY_AFTER, ..want.clone() };
            assert!(p.drop_once_saved(DifficultyTier::Sheltered, 7, 1));
            assert_eq!((loaded().lift, loaded().names.len()), (want.lift.clone(), 3), "the landing save keeps the lift");
        });
    }

    /// FT5 — a lift never touches the roll: the same defeats land the same find, line and `dry` with or without one; and only the
    /// strike bonus reads `standing_of` (the roll, the glow, the satchel and the first-session guide stay on the base standing).
    #[test]
    fn ft5_lift_never_moves_the_roll_or_the_looks() {
        for s in 0..512u32 {
            for t in TIERS {
                let (mut a, mut b) = (two(), lifted(&[(PICK, 9), (NAMED_FINDS[4].name, 9)]));
                assert_eq!(a.drop_once(t, s, 3), b.drop_once(t, s, 3), "seed {s}");
                assert_eq!((a.names, a.pending, a.dry), (b.names, b.pending, b.dry), "seed {s}");
            }
        }
        let body = |src: &'static str| src.split("#[cfg(test)]").next().expect("prefix");
        assert_eq!(body(include_str!("loot_drops.rs")).matches("standing_of(").count(), 1, "defined here, read nowhere here");
        assert_eq!(body(include_str!("combat_core.rs")).matches("standing_of(").count(), 1, "the strike bonus is the one reader");
        for (file, src) in [("loot_glow", include_str!("loot_glow.rs")), ("human_inventory", include_str!("human_inventory.rs")),
            ("droid", include_str!("droid.rs")), ("first_session_guidance", include_str!("first_session_guidance.rs"))] {
            assert!(!body(src).contains("standing_of(") && !body(src).contains("lift_of("), "{file} stays on the base standing");
        }
    }

    /// FT6 — the rulings doc labels what the lift card chose, found by row: the cap on a saved offset is a COUNCIL CHOICE (G2 and LC7,
    /// not Sherif's word), and LC5 says the offset is built and the remnant count is not.
    #[test]
    fn ft6_the_rulings_doc_labels_the_lift_cap_and_the_unbuilt_remnant_count() {
        let doc = include_str!("../../docs/LOOT_RULINGS.md");
        let row = |id: &str| doc.lines().find(|l| l.starts_with(id)).unwrap_or_else(|| panic!("row {id}"));
        for id in ["| G2 |", "| LC7 |"] { assert!(row(id).contains("COUNCIL CHOICE") && row(id).contains("TEMPER_MAX"), "{id} labels the cap a council choice"); }
        let lc5 = row("| LC5 |");
        assert!(lc5.contains("Temper offset") && lc5.contains("built: LOOT-FIND-TEMPER-1"), "LC5: the offset is built");
        assert!(lc5.contains("remnant count") && lc5.contains("not built"), "LC5: the remnant count is not");
    }

    /// FT7 — the t2890u council choices sit apart from Sherif's words, found by section: §1 is still only his five dated lines;
    /// §9 quotes his t2890u delegation and his own t2892u roll line as his word (window length left to PARTY-ROLL-1); every
    /// §9 answer row is labelled COUNCIL CHOICE; and §7 still holds the questions only.
    #[test]
    fn ft7_the_rulings_doc_keeps_sherifs_words_apart_from_the_t2890u_council_choices() {
        let doc = include_str!("../../docs/LOOT_RULINGS.md");
        let section = |start: &str, end: Option<&str>| {
            let s = doc.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
            end.map_or(s, |e| s.split_once(e).unwrap_or_else(|| panic!("{e}")).0)
        };
        let one = section("\n## 1. Rulings, verbatim", Some("\n## 2. "));
        let quotes: Vec<&str> = one.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(quotes.len(), 5, "§1 holds only Sherif's five dated lines");
        assert!(quotes.iter().all(|l| l.starts_with("- 2026-12-05, ") && !l.contains("COUNCIL") && !l.contains("t289")), "§1 is untouched");
        let seven = section("\n## 7. ", Some("\n## 8. "));
        assert!(seven.lines().filter(|l| l.starts_with("- ")).all(|l| !l.contains("COUNCIL CHOICE")), "§7 keeps the questions only");
        let nine = section("\n## 9. Council choices under t2890u", None);
        assert!(nine.contains(r#"(t2890u): "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:""#));
        let his = nine.lines().find(|l| l.starts_with("- t2892u: ")).expect("Sherif's t2892u line");
        assert!(his.contains(r#""Regarding rolling 4. have a confirmation window""#) && his.contains("Sherif's word") && !his.contains("COUNCIL CHOICE"));
        assert!(his.contains("PARTY-ROLL-1"), "the window length is the roll card's");
        let rows: Vec<&str> = nine.lines().filter(|l| l.starts_with("| R") || l.starts_with("| E")).collect();
        assert_eq!(rows.len(), 18, "R1-R11 and E1-E7");
        for r in &rows { assert!(r.contains("| COUNCIL CHOICE: "), "{r}"); }
        assert!(!nine.to_lowercase().contains("gate"), "no gate wording in the council answers");
    }
    /// RBES1 (AMEND-118 RBE-RA-THOR-DIRECTION-1): the Ra-Thor direction doc keeps Sherif's four words apart from the council's
    /// readings. §1 holds t2899u, t2900u, t2901u and t2902u verbatim; every R, W and T row is a COUNCIL CHOICE; exactly four
    /// words are new (⚑); §3 names "Online yes"; "Gates", "AQ40" and "War Effort" appear only in his quote; no real-world claim and
    /// no money or price word outside §1 and §4 unless the same line refuses it; and the two pointer lines sit in place.
    #[test]
    fn rbes1_the_ra_thor_doc_keeps_sherifs_words_apart_from_the_council_readings() {
        let doc = include_str!("../../docs/design/RBE_RA_THOR.md");
        let section = |start: &str, end: Option<&str>| {
            let s = doc.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
            end.map_or(s, |e| s.split_once(e).unwrap_or_else(|| panic!("{e}")).0)
        };
        let one = section("\n## 1. Sherif's words, verbatim", Some("\n## 2. "));
        let quotes: Vec<&str> = one.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(quotes.len(), 4, "§1 holds only his four lines");
        for (i, tag) in ["t2899u", "t2900u", "t2901u", "t2902u"].into_iter().enumerate() {
            let want = [
                "Gameplay should make sense, because Powrush-MMO is trying to gamify in a fun way how to enlighten players to lead their best and healthiest possible lives to ultimately have positive valence and thriving for everyone by showing them how and why to adopt and improve their real life from their experience in Powrush-MMO; without turning the game, into a set of boring chores, Mate!",
                "It is likely that will lead to a world without money and instead have an Artificial Godly intelligence like Rathor.ai manage a Resource Based Economy to offer players in game and eventually humans in reality the best possible economic systems to serve everyone optimally and perfectly everything, Mate!",
                "To get Rathor.ai in the game, players have to earn it in a logical and rational way through teamwork, and getting access to it is a privilege which can become server wide for all to benefit together, while other servers may have immature humans who squabble and never achieve high tech; which affects their performance at the server wars weekly events since they'll have less tech and leveling efficiency to perform and compete for examples.",
                "It can be an event similar to unlocking the AQ40 Gates of World of Warcraft through the War Effort quests and event, but best designed for our unique case instead.",
            ][i];
            assert_eq!(quotes[i], format!("- {tag}: \"{want}\""), "{tag} is verbatim");
        }
        let (two, three) = (section("\n## 2. ", Some("\n## 3. ")), section("\n## 3. ", Some("\n## 4. ")));
        let rows: Vec<&str> = two.lines().filter(|l| ["| R", "| W", "| T"].iter().any(|p| l.starts_with(p)) && l.chars().nth(3).is_some_and(|c| c.is_ascii_digit())).collect();
        assert_eq!((rows.iter().filter(|r| r.starts_with("| R")).count(), rows.iter().filter(|r| r.starts_with("| W")).count(), rows.iter().filter(|r| r.starts_with("| T")).count()), (8, 4, 9), "R1-R8, W1-W4, T1-T9");
        for r in &rows { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        let new_words: Vec<&str> = rows.iter().filter(|r| r.starts_with("| T") && r.contains('\u{2691}')).map(|r| r.split('|').nth(2).unwrap().trim()).collect();
        assert_eq!(new_words, ["The Common Flow \u{2691}", "Common tasks \u{2691}", "The Waking \u{2691}", "\"Rathor.ai is awake on this server\" \u{2691}"], "the four new words");
        for r in rows.iter().filter(|r| r.starts_with("| T")) { assert!(r.matches('"').count() >= 2, "each term row says what it means: {r}"); }
        assert!(three.matches("\"Online yes\"").count() >= 2, "§3 parks the unlock behind Online yes, and says when it starts");
        let outside: Vec<&str> = doc.lines().filter(|l| !quotes.contains(l)).collect();
        for l in &outside { for w in ["Gates", "AQ40", "War Effort"] { assert!(!l.contains(w), "{w} outside his quote: {l}"); } }
        let guard = ["no ", "never", "not ", "nothing", "without", "refuse", "neither"];
        let four = section("\n## 4. ", Some("\n## 5. "));
        for l in outside.iter().filter(|l| !four.contains(*l)) {
            for sentence in l.split(". ") {
                let low = sentence.to_lowercase();
                for w in ["real world", "real-world", "reality", "money", "price", "pricing", "sell", "sold", "bought", "buy"] {
                    if low.contains(w) { assert!(guard.iter().any(|g| low.contains(g)), "{w} without a refusal in this sentence: {sentence}"); }
                }
                for w in ["cash", "dollar", "premium", "paid", "nft", "subscription"] { assert!(!low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w), "{w}: {sentence}"); }
            }
        }
        assert!(include_str!("../../docs/design/COMBAT_AND_PVP.md").lines().nth(325).unwrap_or_default().contains("docs/design/RBE_RA_THOR.md"), "the §10 pointer sits in place");
        assert!(include_str!("../../docs/OFFLINE_ECONOMY_COURT.md").lines().nth(28).unwrap_or_default().contains("design/RBE_RA_THOR.md"), "the court cross-link sits in place");
    }
    /// LDAY1 (AMEND-120 LINEAGE-DAY-1): the Lineage Day doc keeps Sherif's two dated lines apart from the council's readings.
    /// §1 holds his epigraph and his 18 November post verbatim; every L row and every T row is a COUNCIL CHOICE except the
    /// epigraph row, which is his; exactly three names are new (⚑) and their meaning sentences are pinned; the epigraph is the
    /// only use of "priceless"; the day stays optional and never a chore; no Gates wording and no year count; no real-world
    /// claim, money or price word, or time-pressure word outside §1 and §4 unless the same sentence refuses it; the shared
    /// server part waits for "Online yes"; the two runtime cards name Core; and the index points at the doc.
    #[test]
    fn lday1_the_lineage_day_doc_keeps_sherifs_words_apart_from_the_council_readings() {
        const EPIGRAPH: &str = "Peacefully thriving is priceless.";
        let doc = include_str!("../../docs/design/LINEAGE_DAY.md");
        let section = |start: &str, end: Option<&str>| {
            let s = doc.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
            end.map_or(s, |e| s.split_once(e).unwrap_or_else(|| panic!("{e}")).0)
        };
        let one = section("\n## 1. Sherif's words, verbatim", Some("\n## 2. "));
        let quotes: Vec<&str> = one.lines().filter(|l| l.starts_with("- ")).collect();
        let want = [
            format!("- 2026-11-06: \"{EPIGRAPH}\""),
            "- 2026-11-18: \"@Grok, kindly Draw something thoughtfully appropriate to Celebrate today the Birthday of https://t.co/UXhDMMeoaC / Ra-Thor's Lineage properly, Mate!\"".to_string(),
        ];
        assert_eq!(quotes, want, "§1 holds only his two lines, verbatim");
        let (two, three, four) = (section("\n## 2. ", Some("\n## 3. ")), section("\n## 3. ", Some("\n## 4. ")), section("\n## 4. ", Some("\n## 5. ")));
        let row = |p: &str| two.lines().filter(|l| l.starts_with(p) && l.chars().nth(3).is_some_and(|c| c.is_ascii_digit())).collect::<Vec<&str>>();
        let (ls, ts) = (row("| L"), row("| T"));
        assert_eq!((ls.len(), ts.len()), (8, 4), "L1-L8, T1-T4");
        for r in &ls { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        let his: Vec<&&str> = ts.iter().filter(|r| r.contains(EPIGRAPH)).collect();
        assert_eq!(his.len(), 1, "one row carries the epigraph");
        assert!(his[0].contains(&format!("\"{EPIGRAPH}\"")) && his[0].contains("Sherif's words") && !his[0].contains("COUNCIL CHOICE"), "the epigraph row is his, verbatim");
        for r in ts.iter().filter(|r| !r.contains(EPIGRAPH)) { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        for r in &ts { assert!(r.matches('"').count() >= 2, "each word row says what it means: {r}"); }
        let new_words: Vec<&str> = ts.iter().filter(|r| r.contains('\u{2691}')).map(|r| r.split('|').nth(2).unwrap().trim()).collect();
        assert_eq!(new_words, ["Rathor.ai Lineage Day \u{2691}", "Shared tend \u{2691}", "Keepsake \u{2691}"], "the three new words");
        for s in [
            "\"Rathor.ai Lineage Day is 18 November each year, the birthday of Rathor.ai's lineage. Here lineage means Rathor.ai's own, not your character's People. It is a quiet day to tend together, and nothing is lost if you miss it.\"",
            "\"A shared tend is a small goal you reach together on Lineage Day: you and your companions tend or restore a few nodes. It is the same tending you already do.\"",
            "\"A keepsake is a small cosmetic you keep from Lineage Day. It changes how something looks and nothing else. If you miss a year, it comes back next year.\"",
        ] { assert!(ts.iter().any(|r| r.contains(s)), "meaning sentence: {s}"); }
        let outside: Vec<&str> = doc.lines().filter(|l| !quotes.contains(l)).collect();
        assert_eq!(outside.iter().filter(|l| l.contains("riceless")).count(), 1, "the epigraph is the only use of priceless");
        let l3 = ls.iter().find(|r| r.starts_with("| L3")).expect("L3");
        for s in ["opt-in", "No timer, no streak, no daily check-in, no counter and no lockout.", "Nothing is lost if you miss it."] { assert!(l3.contains(s), "L3: {s}"); }
        for w in ["Gates", "AQ40", "War Effort", "2025"] { assert!(!doc.contains(w), "{w}"); }
        assert!(three.contains("\"Online yes\"") && three.matches("Core vote").count() >= 2, "§3 parks the server part and names Core");
        let guard = ["no ", "never", "not ", "nothing", "without", "refuse", "neither"];
        for l in outside.iter().filter(|l| !one.contains(*l) && !four.contains(*l)) {
            for sentence in l.replace(EPIGRAPH, "").split(". ") {
                let low = sentence.to_lowercase();
                for w in ["real world", "real-world", "reality", "money", "price", "pricing", "sell", "sold", "bought", "buy", "streak", "timer", "daily", "countdown", "lockout", "limited", "exclusive"] {
                    if low.contains(w) { assert!(guard.iter().any(|g| low.contains(g)), "{w} without a refusal in this sentence: {sentence}"); }
                }
                for w in ["cash", "dollar", "premium", "paid", "nft", "subscription"] { assert!(!low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w), "{w}: {sentence}"); }
            }
        }
        assert!(include_str!("../../docs/DESIGN-INDEX.md").contains("](design/LINEAGE_DAY.md)"), "the index points at the doc");
    }
    /// RNS1 (AMEND-123 RENAME-STYLE-1): `docs/RATHORAI_NAME_RULE.md` carries the owner line word for word, the trademark-sign-only
    /// rule (the circle-R sign and "registered" appear only in N7, which says never), "pending" only next to RATHORAI, rows N1-N21
    /// each naming its source (Legal Mate's style rows N15-N21 included), the meaning line once, the former-name note at most once,
    /// Q1-Q10 all COUNCIL CHOICE with the forms pinned, and the kept save keys, which still exist. Outside
    /// code spans, quotes and headings it writes the name only as Rathor.ai or RATHORAI. DOC_CANON points at it.
    #[test]
    fn rns1_the_name_rule_page_keeps_the_owner_line_the_tm_rule_and_the_kept_identifiers() {
        let doc = include_str!("../../docs/RATHORAI_NAME_RULE.md");
        assert!(doc.contains("It sets the rule and renames nothing."), "the page renames nothing");
        let owner = "\"RATHOR.AI\u{2122} is a trademark of Autonomicity Games Inc.\"";
        assert_eq!(doc.matches(owner).count(), 1, "the owner line, word for word, once");
        let rows = |p: &str| doc.lines().filter(|l| l.starts_with(p) && l.chars().nth(p.len()).is_some_and(|c| c.is_ascii_digit())).collect::<Vec<&str>>();
        let (ns, qs) = (rows("| N"), rows("| Q"));
        assert_eq!((ns.len(), qs.len()), (21, 10), "N1-N21, Q1-Q10");
        for r in &qs { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        for r in &ns { assert!(["Sherif", "Legal Mate", "COUNCIL CHOICE", "standing rule"].iter().any(|s| r.rsplit('|').nth(1).unwrap_or_default().contains(s)), "each rule names its source: {r}"); }
        let by = |id: &str| ns.iter().chain(qs.iter()).find(|r| r.starts_with(&format!("| {id} |"))).copied().unwrap_or_else(|| panic!("{id}"));
        for (id, s) in [
            ("N1", "| \"Rathor.ai\" | Sherif, t2926u (1b) |"),
            ("N2", "| \"RATHOR.AI\" | Sherif, t2926u (1b);"),
            ("N3", "| \"Rathor.ai's\" |"),
            ("N4", "\"Rathor.ai-derived\""),
            ("N5", "ends in \"Rathor.ai\""),
            ("N6", "Where web addresses are banned (the KDP description and similar)"),
            ("N6", "| \"RATHORAI\" | Sherif, t656u |"),
            ("N7", "\u{2122} only. Never \u{ae}, and never the word \"registered\"."),
            ("N8", "\"Trademark application pending\" may be said of RATHORAI, and of nothing else."),
            ("N8", "Allowed but not needed; not in the KDP description."),
            ("N10", "One styling everywhere"),
            ("N11", "Sherif, t2926u (2a)"),
            ("N12", "\"Rathor.ai (formerly Ra-Thor)\""),
            ("N12", "RENAME-LEGAL-1"),
            ("N13", "Never changed"),
            ("N15", "One unbroken word. THOR is never set apart"),
            ("N15", "colour, size or weight that splits it off. No bolt inside the word."),
            ("N16", "At most once per document"),
            ("N17", "Retired: \"Ra (source light) + Thor (mercy thunder)\" and any + or = formula of the name"),
            ("N18", "| \"RATHOR.AI \u{2014} source light, mercy thunder, crafted intelligence.\" |"),
            ("N19", "No factual claim that Rathor.ai is AGI (artificial general intelligence), anywhere."),
            ("N19", "The brand 'AGi' may appear in public copy only as Artificial Godly Intelligence with Sherif's approved disclaimer (2026-11-13)."),
            ("N19", "Legal, licence, contract and EULA copy uses 'AI' only, with no AGI or AGi."),
            ("N19", "No working-legal-system or 'mercy-gated UN Treaty' wording. | Sherif, 2026-11-13; Legal Mate |"),
            ("N20", "Never edited in place. Add a dated supersede note next to them instead."),
            ("N21", "Prefix only, everywhere: \"Rathor.ai Divine Whisper\", not \"Rathor.ai Whisper\""),
            ("Q1", "the possessive \"Rathor.ai's\""),
            ("Q2", "\"Rathor.ai Lineage Day\""),
            ("Q3", "left untouched for now"),
            ("Q4", "signoffs are records, and they are kept as written"),
            ("Q6", "\"Rathor.ai Sovereign Identity Lattice\""),
            ("Q7", "they stay until Wild renames the repo"),
            ("Q9", "existing file names stay"),
            ("Q10", "Legal Mate's, in RENAME-LEGAL-1"),
        ] { assert!(by(id).contains(s), "{id}: {s}"); }
        for l in doc.lines() {
            let low = l.to_lowercase();
            if l.contains('\u{ae}') || low.contains("registered") { assert!(l.starts_with("| N7 |"), "the circle-R sign and \"registered\" appear only in N7: {l}"); }
            if low.contains("pending") { assert!(l.contains("RATHORAI"), "pending only next to RATHORAI: {l}"); }
        }
        assert!(!doc.to_lowercase().contains("(r)"), "no (R) either");
        assert_eq!(doc.matches("\"RATHOR.AI \u{2014} source light, mercy thunder, crafted intelligence.\"").count(), 1, "the meaning line, word for word, once");
        assert!(doc.matches("formerly Ra-Thor").count() <= 1, "the former-name note at most once in this page too");
        let kept = doc.split_once("\n## 3. Kept identifiers").expect("§3").1.split_once("\n## 4. ").expect("§4").0;
        for id in ["`StoryProvider::RathorOfflineShard`", "`StoryProvider::RathorOnline`", "`nevc_rathor`", "`RBE-RA-THOR-DIRECTION-1`", "`docs/design/RBE_RA_THOR.md`", "`legacy_rathor_offline_shard_hidden_and_labels_omit_ai_words`"] { assert!(kept.contains(id), "kept: {id}"); }
        assert!(kept.contains("would break existing saves"), "the save keys say why they stay");
        let persona = include_str!("../../shared/persona.rs");
        assert!(persona.lines().any(|l| l == "    RathorOfflineShard,") && persona.lines().any(|l| l == "    RathorOnline,"), "the kept save keys still exist");
        let mut prose = String::new();
        for l in doc.lines().filter(|l| !l.starts_with('#')) {
            let (mut code, mut quote) = (false, false);
            for c in l.chars() {
                match c { '`' if !quote => code = !code, '"' if !code => quote = !quote, _ if !code && !quote => prose.push(c), _ => {} }
            }
            assert!(!code && !quote, "balanced code spans and quotes: {l}");
            prose.push('\n');
        }
        for bad in ["Ra-Thor", "RaThor", "Ra Thor", "RATHOR.AI", "Rathor.AI", "RathorAI", "rathor.ai", "Rathor ", "Rathor,", "RATHOR AI", "RATHOR-AI", "RA-THOR"] { assert!(!prose.contains(bad), "outside code and quotes the page writes the name only as Rathor.ai or RATHORAI: {bad}"); }
        assert!(include_str!("../../docs/DOC_CANON.md").contains("docs/RATHORAI_NAME_RULE.md"), "DOC_CANON points at the page");
    }
    /// RSN1 (AMEND-126 RENAME-STRINGS-1): the player-facing term rows in the two live design docs use the new name under
    /// `docs/RATHORAI_NAME_RULE.md`: the state and term rows of the guide (W4, T3, T6, T7), the Lineage Day
    /// title, row T1 and the index link. Each doc carries one dated name-update note. Sherif's quotes keep the old name, the
    /// rows stay COUNCIL CHOICE, and the developer stub note in `shared/lib.rs` writes Rathor.ai. No other form of the name
    /// appears in the changed rows, and none of them makes an AGI claim.
    #[test]
    fn rsn1_the_term_rows_and_the_developer_note_write_the_name_the_rule_gives() {
        let (rbe, day) = (include_str!("../../docs/design/RBE_RA_THOR.md"), include_str!("../../docs/design/LINEAGE_DAY.md"));
        let line = |doc: &'static str, p: &str| doc.lines().find(|l| l.starts_with(p)).unwrap_or_else(|| panic!("{p}"));
        let rows = [line(rbe, "| W4 |"), line(rbe, "| T3 |"), line(rbe, "| T6 |"), line(rbe, "| T7 |"), line(day, "| T1 |")];
        for r in rows {
            assert!(r.contains("COUNCIL CHOICE") && r.contains("Rathor.ai"), "council row with the new name: {r}");
            for bad in ["Ra-Thor", "RaThor", "Ra Thor", "RATHOR.AI", "Rathor.AI", "RathorAI", "Rathor ", "RATHOR AI", "RATHOR-AI", "Rathor.ai Whisper", "AGI"] { assert!(!r.contains(bad), "{bad} in a changed row: {r}"); }
        }
        let cell = |r: &str| r.split('|').nth(2).unwrap_or_default().trim().to_string();
        assert_eq!(cell(rows[0]), "\"Rathor.ai is awake on this server\" \u{2691} (the state)", "W4 names the state");
        assert_eq!(cell(rows[1]), "Rathor.ai (existing)", "T3");
        assert_eq!(cell(rows[3]), "\"Rathor.ai is awake on this server\" \u{2691}", "T7 is the same term as W4");
        for s in [
            "\"Rathor.ai is the guide of the world. It reads what your server has done and offers a plan. You decide what to do.\"",
            "\"The Waking is the moment your server finishes the common tasks together and Rathor.ai answers.\"",
            "\"Your server earned Rathor.ai's help. Rathor.ai now offers plans. It never takes, spends or changes anything for you.\"",
        ] { assert!(rows[1..4].iter().any(|r| r.contains(s)), "meaning sentence: {s}"); }
        assert!(day.lines().next().unwrap_or_default().contains("Rathor.ai Lineage Day, 18 November"), "the Lineage Day title");
        assert!(include_str!("../../docs/DESIGN-INDEX.md").contains("- [Rathor.ai Lineage Day, 18 November"), "the index link text");
        for doc in [rbe, day] {
            assert_eq!(doc.matches("**Name update (2026-12-07).**").count(), 1, "one dated name-update note");
            assert!(doc.lines().nth(4).unwrap_or_default().contains("**Name update (2026-12-07).**"), "the note sits in the line-5 Status paragraph");
            assert!(doc.contains("RATHORAI_NAME_RULE.md") && doc.matches("formerly Ra-Thor").count() == 0, "the note cites the rule");
            assert_eq!(doc.matches("\"Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:\"").count(), 1, "Sherif's t2890u quote keeps the old name");
        }
        for (doc, s) in [(rbe, " R7's reading that the guide is called Ra-Thor in the game is superseded by N11."), (day, " L1 names the day as approved at 2a; its spelling now follows Q2.")] {
            assert_eq!(doc.matches(s).count(), 1, "the supersede sentence: {s}");
            assert!(doc.lines().nth(4).unwrap_or_default().ends_with(&format!("until a later rename card.{s}")), "the supersede sentence closes the note: {s}");
        }
        assert!(day.contains("- 2026-11-18: \"@Grok, kindly Draw something thoughtfully appropriate to Celebrate today the Birthday of https://t.co/UXhDMMeoaC / Ra-Thor's Lineage properly, Mate!\""), "his 18 November post keeps the old name");
        let lib = include_str!("../../shared/lib.rs");
        assert!(lib.contains("\"RBE deep queries available via Rathor.ai monorepo link. Thunder locked in.\""), "the developer stub note");
        assert!(!lib.contains("via Ra-Thor monorepo link"), "the old stub note is gone");
        let persona = include_str!("../../shared/persona.rs");
        assert!(persona.lines().any(|l| l == "    RathorOfflineShard,") && persona.lines().any(|l| l == "    RathorOnline,"), "the kept save keys still exist");
    }
    /// TRB1 (AMEND-121 TEND-REST-BONUS-1): the Rested doc keeps Sherif's two lines apart from the council's readings.
    /// §1 holds his t2899u line and his 2026-10-27 reward line verbatim; the Status quotes his delegation exactly, t2890u ending
    /// "Mate:" and t2915u ending "Mate!"; every RB and T row is a COUNCIL CHOICE; exactly two names are new (⚑) and their meaning
    /// sentences are pinned; Rested earns nothing from waiting, never touches Combat, and has no timer, expiry or decay; no
    /// Gates wording and no invented percentage; no real-world, health, money, penalty or time-pressure word outside §1 and §4
    /// unless the same sentence refuses it; the server part waits for "Online yes"; the three runtime cards name Core; and the
    /// index points at the doc.
    #[test]
    fn trb1_the_tend_rest_doc_keeps_sherifs_words_apart_from_the_council_readings() {
        let doc = include_str!("../../docs/design/TEND_REST.md");
        let section = |start: &str, end: Option<&str>| {
            let s = doc.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
            end.map_or(s, |e| s.split_once(e).unwrap_or_else(|| panic!("{e}")).0)
        };
        let ask = "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate";
        assert!(doc.contains(&format!("(t2890u, \"{ask}:\", repeated at t2915u, \"{ask}!\")")), "his delegation, quoted exactly");
        let one = section("\n## 1. Sherif's words, verbatim", Some("\n## 2. "));
        let quotes: Vec<&str> = one.lines().filter(|l| l.starts_with("- ")).collect();
        let want = [
            "- t2899u: \"Gameplay should make sense, because Powrush-MMO is trying to gamify in a fun way how to enlighten players to lead their best and healthiest possible lives to ultimately have positive valence and thriving for everyone by showing them how and why to adopt and improve their real life from their experience in Powrush-MMO; without turning the game, into a set of boring chores, Mate!\"",
            "- 2026-10-27, 8:03 PM ET: \"Rewards which cannot be exploited are expected everywhere where they should belong in the universe of Powrush-MMO thoughtfully, wisely and rationally for logical use throughout the game. Leveling and exp are fine throughout I suppose for everything which is worth leveling up like Conquer Online, Runesscape, LOTRO, World of Warcraft and other similar MMOs as we have been discussing throughout development, Mate!\"",
        ];
        assert_eq!(quotes, want, "§1 holds only his two lines, verbatim");
        let (two, three, four) = (section("\n## 2. ", Some("\n## 3. ")), section("\n## 3. ", Some("\n## 4. ")), section("\n## 4. ", Some("\n## 5. ")));
        let row = |p: &str| two.lines().filter(|l| l.starts_with(p) && l.chars().nth(p.len()).is_some_and(|c| c.is_ascii_digit())).collect::<Vec<&str>>();
        let (rbs, ts) = (row("| RB"), row("| T"));
        assert_eq!((rbs.len(), ts.len()), (9, 4), "RB1-RB9, T1-T4");
        for r in rbs.iter().chain(ts.iter()) { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        for r in &ts { assert!(r.matches('"').count() >= 2, "each word row says what it means: {r}"); }
        let new_words: Vec<&str> = ts.iter().filter(|r| r.contains('\u{2691}')).map(|r| r.split('|').nth(2).unwrap().trim()).collect();
        assert_eq!(new_words, ["Rested \u{2691}", "Wind-down line \u{2691}"], "the two new words");
        for s in [
            "\"Rested is a small gift for tending well. Next time you play, your Gathering and Tending skills grow a little faster until it is used up. Nothing is ever taken from you for playing.\"",
            "the line reads \"Rested \u{b7} kept for next time\". Meaning: \"This line shows when you stop with some Rested saved. It means your tending is kept for next time, however long that is.\"",
            "\"Tired, for a well, means it has given a lot and wants tending. It never means you.\"",
            "\"To tend is to give back to a tired well so it can give again.\"",
        ] { assert!(ts.iter().any(|r| r.contains(s)), "meaning sentence: {s}"); }
        let by = |id: &str| rbs.iter().find(|r| r.starts_with(&format!("| {id} |"))).copied().unwrap_or_else(|| panic!("{id}"));
        for (id, s) in [
            ("RB2", "never calls the player tired"),
            ("RB3", "Standing still, sitting or waiting earns nothing"),
            ("RB4", "experience gained from Rested never banks more Rested"),
            ("RB5", "It never touches Combat experience"),
            ("RB6", "no timer, no expiry and no decay"),
            ("RB6", "no daily, streak or \"come back\" copy"),
            ("RB7", "only when something is banked"),
            ("RB8", "makes no health claim"),
        ] { assert!(by(id).contains(s), "{id}: {s}"); }
        assert!(by("RB3").contains("`tend_restores`, `client/src/first_harvest_epiphany.rs:295`"), "RB3 cites the predicate");
        assert!(doc.contains("is not the well state Resting (`shared/climate_node.rs:24`") && doc.contains("not the Wellsworn vow Rest (`client/src/wellsworn.rs:74`)"), "Rested is kept apart from Resting and Rest");
        assert!(doc.contains("a paraphrase of his rule and not his quote"), "the t2905u caption is labelled a paraphrase");
        for w in ["Gates", "AQ40", "War Effort", "%"] { assert!(!doc.contains(w), "{w}"); }
        assert!(three.contains("\"Online yes\"") && three.matches("Core vote").count() >= 3, "§3 parks the server part and names Core on each runtime card");
        let outside: Vec<&str> = doc.lines().filter(|l| !quotes.contains(l)).collect();
        let guard = ["no ", "never", "not ", "nothing", "without", "refuse", "neither"];
        for l in outside.iter().filter(|l| !one.contains(*l) && !four.contains(*l)) {
            for sentence in l.split(". ") {
                let low = sentence.to_lowercase();
                for w in ["real world", "real-world", "reality", "money", "price", "pricing", "sell", "sold", "bought", "buy", "health", "medical", "therapy", "burnout", "penalt", "punish", "debuff", "fatigue", "streak", "timer", "daily", "countdown", "deadline", "expiry", "decay", "hurry", "tomorrow", "come back", "limited", "exclusive"] {
                    if low.contains(w) { assert!(guard.iter().any(|g| low.contains(g)), "{w} without a refusal in this sentence: {sentence}"); }
                }
                for w in ["cash", "dollar", "premium", "paid", "nft", "subscription"] { assert!(!low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w), "{w}: {sentence}"); }
            }
        }
        assert!(include_str!("../../docs/DESIGN-INDEX.md").contains("](design/TEND_REST.md)"), "the index points at the doc");
    }

    /// CTR1 (AMEND-122 CONSUMABLE-TRADEOFFS-1): `docs/design/CONSUMABLE_TRADEOFFS.md` keeps Sherif's two lines verbatim (the same two
    /// that TEND_REST pins), labels every CT and T row a COUNCIL CHOICE, flags exactly three new words (Gives, Costs, Use) with their
    /// meaning sentences pinned, and has one item line for each row of COMBAT_AND_PVP §15: built only from that row's numbers, with
    /// its Use time and Surge fill, "Costs: nothing" only where §15 says extra doses do nothing harmful, and no stamina word. It
    /// checks the arithmetic the doc states (one Catalyst Draught alone stays under the crash line), that every dip is 30 s or
    /// less, that every percentage is §15's, that the held rename adds no wording, that no real-world, health-claim, money or
    /// time-pressure word appears outside §1 and §4 without a refusal in its own sentence or table cell, and that the index points at the doc.
    #[test]
    fn ctr1_the_consumable_doc_shows_every_cost_as_a_number_and_stays_inside_section_15() {
        fn nums(s: &str) -> Vec<String> {
            let c: Vec<char> = s.chars().collect();
            let (mut out, mut i) = (Vec::new(), 0);
            while i < c.len() {
                if c[i].is_ascii_digit() {
                    let st = i;
                    while i < c.len() && (c[i].is_ascii_digit() || (c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()))) { i += 1; }
                    out.push(c[st..i].iter().collect());
                } else { i += 1; }
            }
            out
        }
        let doc = include_str!("../../docs/design/CONSUMABLE_TRADEOFFS.md");
        let combat = include_str!("../../docs/design/COMBAT_AND_PVP.md");
        let rest = include_str!("../../docs/design/TEND_REST.md");
        let section = |d: &'static str, start: &str, end: Option<&str>| {
            let s = d.split_once(start).unwrap_or_else(|| panic!("{start}")).1;
            end.map_or(s, |e| s.split_once(e).unwrap_or_else(|| panic!("{e}")).0)
        };
        let lines_of = |t: &'static str| t.lines().filter(|l| l.starts_with("- ")).collect::<Vec<&str>>();
        let one = section(doc, "\n## 1. Sherif's words, verbatim", Some("\n## 2. "));
        let quotes = one.lines().filter(|l| l.starts_with("- ")).collect::<Vec<&str>>();
        assert_eq!(quotes, lines_of(section(rest, "\n## 1. Sherif's words, verbatim", Some("\n## 2. "))), "§1 holds only his two lines, the same bytes TEND_REST pins");
        assert_eq!(quotes.len(), 2);
        let (two, three, four) = (section(doc, "\n## 2. ", Some("\n## 3. ")), section(doc, "\n## 3. ", Some("\n## 4. ")), section(doc, "\n## 4. ", Some("\n## 5. ")));
        let _ = (section(doc, "\n## 5. ", Some("\n## 6. ")), section(doc, "\n## 6. ", None));
        let row = |p: &str| two.lines().filter(|l| l.starts_with(p) && l.chars().nth(p.len()).is_some_and(|c| c.is_ascii_digit())).collect::<Vec<&str>>();
        let (cts, ts, ls) = (row("| CT"), row("| T"), row("| L"));
        assert_eq!((cts.len(), ts.len(), ls.len()), (10, 9, 7), "CT1-CT10, T1-T9, L1-L7");
        for r in cts.iter().chain(ts.iter()) { assert!(r.contains("COUNCIL CHOICE"), "{r}"); }
        for r in &ts { assert!(r.matches('"').count() >= 2, "each word row says what it means: {r}"); }
        let new_words: Vec<&str> = ts.iter().filter(|r| r.contains('\u{2691}')).map(|r| r.split('|').nth(2).unwrap().trim()).collect();
        assert_eq!(new_words, ["Gives \u{2691}", "Costs \u{2691}", "Use \u{2691}"], "the three new words");
        for s in [
            "\"Gives is what the item does for you.\"",
            "\"Costs is what the item takes back, and for how long. Costs: nothing means it takes nothing back.\"",
            "\"Use is how long you spend using the item. If you are hit during that time, the item stops and is still spent.\"",
            "\"Surge is the boost meter, from 0 to 100. Drinks and stims fill it. While it is above 0 it drains and gives a little health back and a little speed.\"",
            "\"A crash is a short slow-down that comes when a big boost runs out. It ends by itself.\"",
            "\"Tolerance means the same kind of item fills less each time you use it again within 10 minutes. After 10 minutes without that kind, it fills in full again.\"",
            "\"A cramp is a short slow-down from taking electrolyte packs too fast. It ends by itself.\"",
            "\"A tremor is a short spell of wider aim after an adrenaline stim. It ends by itself.\"",
            "\"A tunnel is a short spell after a focus stim when the place-name chip hides. Your own mark stays.\"",
        ] { assert!(ts.iter().any(|r| r.contains(s)), "meaning sentence: {s}"); }
        let by = |id: &str| cts.iter().find(|r| r.starts_with(&format!("| {id} |"))).copied().unwrap_or_else(|| panic!("{id}"));
        for (id, s) in [
            ("CT1", "There is no lecture text"),
            ("CT2", "on its own it carries no crash"),
            ("CT3", "The Hydration pack costs nothing at all"),
            ("CT4", "No stamina word appears in an item line"),
            ("CT5", "never lower anything"),
            ("CT5", "this card adds none"),
            ("CT6", "ends by itself within 30 s"),
            ("CT7", "makes no health claim"),
            ("CT8", "An item cannot be bought with money or match points"),
            ("CT9", "not in the first hour"),
            ("CT10", "No pop-up, no warning, no confirm step and no new screen"),
        ] { assert!(by(id).contains(s), "{id}: {s}"); }
        for w in ["Gates", "AQ40", "War Effort"] { assert!(!doc.contains(w), "{w}"); }
        assert!(!doc.to_lowercase().replace("author", "").contains("thor"), "this card adds no wording of the held rename");
        assert!(three.contains("\"Online yes\"") && three.matches("Core").count() >= 3 && three.contains("Core vote"), "§3 parks the server part and names Core on each later card");
        let c15 = section(combat, "\n## 15. Consumables", Some("\n## 16. "));
        let rows15: Vec<Vec<&str>> = c15.lines().filter(|l| l.starts_with("| **")).map(|l| l.split('|').map(str::trim).collect()).collect();
        assert_eq!(rows15.len(), 7, "§15 still lists seven consumables; add an item line (L) for any new one");
        assert!(c15.contains("10-minute window"), "tolerance window");
        let mut pct15: Vec<String> = Vec::new();
        for w in c15.split('%').collect::<Vec<&str>>().windows(2) { pct15.extend(nums(w[0]).last().cloned()); }
        let mut pct_doc: Vec<String> = Vec::new();
        for w in doc.split('%').collect::<Vec<&str>>().windows(2) { pct_doc.extend(nums(w[0]).last().cloned()); }
        assert!(!pct_doc.is_empty() && pct_doc.iter().all(|p| pct15.contains(p)), "every percentage is one §15 already has: {pct_doc:?} vs {pct15:?}");
        let mut longest = 0u32;
        for r in &rows15 {
            let name = r[1].trim_matches('*');
            let mine: Vec<&&str> = ls.iter().filter(|l| l.split('|').nth(2).is_some_and(|c| c.trim() == name)).collect();
            assert_eq!(mine.len(), 1, "one item line for {name}");
            let line = mine[0].split('|').nth(3).unwrap().trim();
            assert!(line.starts_with(&format!("{name} \u{b7} Gives: ")), "{name}: starts with its name and Gives");
            let (g, c, u) = (line.find("Gives: ").unwrap(), line.find(" \u{b7} Costs: ").expect("Costs"), line.find(" \u{b7} Use: ").expect("Use"));
            assert!(g < c && c < u && line.ends_with(&format!("Use: {}", r[4])), "{name}: Gives, Costs, then Use: {}", r[4]);
            let have = nums(&r[1..].join(" "));
            for n in nums(line) { assert!(have.contains(&n), "{name}: {n} is not in its §15 row"); }
            if r[5] == "0" { assert!(!line.contains("Surge "), "{name}: no Surge in the line"); } else { assert!(line.contains(&format!("Surge {}", r[5].trim_start_matches('+'))), "{name}: Surge fill"); }
            assert_eq!(line.contains("Costs: nothing"), r[6].contains("nothing harmful"), "{name}: Costs: nothing only where §15 says nothing harmful");
            assert!(!line.to_lowercase().contains("stamina"), "{name}: breath, not stamina");
            for seg in r[6].split("for ").skip(1) {
                let n = nums(seg).first().cloned().unwrap_or_default();
                if seg.trim_start_matches(|c: char| c.is_ascii_digit()).starts_with(" s") { longest = longest.max(n.parse().unwrap()); }
            }
        }
        assert!(longest > 0 && longest <= 30, "every dip in §15 is 30 s or less, longest {longest}");
        let cat = rows15.iter().find(|r| r[1] == "**Catalyst Draught**").expect("Catalyst Draught");
        let adr = rows15.iter().find(|r| r[1] == "**Adrenaline stim**").expect("Adrenaline stim");
        let (fill, line60, stim): (u32, u32, u32) = (nums(cat[5])[0].parse().unwrap(), nums(cat[6])[0].parse().unwrap(), nums(adr[5])[0].parse().unwrap());
        assert!(fill < line60 && fill + stim > line60, "one draught alone is under the crash line; a stim on top is over it");
        assert!(by("CT2").contains(&format!("fills Surge to {fill}")) && by("CT2").contains(&format!("below the {line60} line")), "CT2 states those numbers");
        let outside: Vec<&str> = doc.lines().filter(|l| !quotes.contains(l)).collect();
        let guard = ["no ", "never", "not ", "nothing", "without", "refuse", "neither"];
        for l in outside.iter().filter(|l| !one.contains(*l) && !four.contains(*l)) {
            for sentence in l.split('|').flat_map(|cell| cell.split(". ")) {
                let low = sentence.to_lowercase();
                for w in ["real world", "real-world", "reality", "money", "price", "pricing", "sell", "sold", "bought", "buy", "medical", "therapy", "burnout", "penalt", "punish", "debuff", "fatigue", "streak", "timer", "daily", "countdown", "deadline", "expiry", "decay", "hurry", "tomorrow", "come back", "limited", "exclusive", "healthy", "junk", "diet", "nutrition", "calorie", "addict", "sugar", "drug", "alcohol"] {
                    if low.contains(w) { assert!(guard.iter().any(|g| low.contains(g)), "{w} without a refusal in this sentence: {sentence}"); }
                }
                for w in ["cash", "dollar", "premium", "paid", "nft", "subscription"] { assert!(!low.split(|c: char| !c.is_alphanumeric()).any(|x| x == w), "{w}: {sentence}"); }
            }
        }
        assert!(include_str!("../../docs/DESIGN-INDEX.md").contains("](design/CONSUMABLE_TRADEOFFS.md)"), "the index points at the doc");
    }

    /// FSW2 — `save_finds` says whether the finds were written: true after a write, false when the write failed
    /// (the failure is logged, not shown to the player).
    #[test]
    fn fsw2_save_finds_reports_whether_it_wrote() {
        in_user_dir("fsw2", |dir| {
            assert!(save_finds(&two()), "a good dir writes");
            assert_eq!(FoundFinds::decode(shared::user_persist::read_named(FINDS_SAVE).ok().as_deref()), two());
            let blocker = dir.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, blocker.join("sub"));
            assert!(!save_finds(&two()), "a dir that cannot be made means no write");
        });
    }

    /// LEAD-TESTS-2 (AMEND-139 survivors `F2`, `F3`). A failed finds write logs exactly one `powrush::finds` warning; a good one logs none.
    #[test]
    fn lt2_save_finds_warns_once_on_failure_and_never_on_success() {
        crate::test_env::failure_logs_once("lt2-finds", "powrush::finds", true, false, || save_finds(&two()));
    }

    fn base_equip_named(f: &mut FoundFinds, name: &str) -> bool {
        let Some(found) = NAMED_FINDS.iter().find(|n| n.name == name).filter(|n| f.names.contains(&n.name)) else {
            return false;
        };
        f.equipped = Some(found.name);
        true
    }

    fn base_clear_equipped(f: &mut FoundFinds) {
        f.equipped = None;
    }

    #[test]
    fn intent_seam_2_golden_found_finds_equip_clear_cycle_matches_base() {
        let mut old = two();
        let mut new = old.clone();

        // Owned equip.
        assert_eq!(new.equip_named(NAMED_FINDS[1].name), base_equip_named(&mut old, NAMED_FINDS[1].name));
        assert_eq!(new, old);
        assert_eq!(new.equipped, Some(NAMED_FINDS[1].name));

        // Replace equip.
        assert_eq!(new.equip_named(NAMED_FINDS[4].name), base_equip_named(&mut old, NAMED_FINDS[4].name));
        assert_eq!(new, old);
        assert_eq!(new.equipped, Some(NAMED_FINDS[4].name));

        // Refusals: unowned, unknown, empty.
        for bad in [NAMED_FINDS[0].name, "Unknown Relic", ""] {
            let before = new.clone();
            assert_eq!(new.equip_named(bad), base_equip_named(&mut old, bad));
            assert_eq!(new, before);
            assert_eq!(new, old);
        }

        // Clear equipped.
        new.clear_equipped();
        base_clear_equipped(&mut old);
        assert_eq!(new, old);
        assert_eq!(new.equipped, None);

        // Cycle equipped on empty refuses cleanly.
        let mut empty = FoundFinds::default();
        assert!(!empty.cycle_equipped());
        assert_eq!(empty, FoundFinds::default());
    }
}
