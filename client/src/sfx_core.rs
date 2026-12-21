//! SFX-CORE-1 -- core action sound effects, synthesized in memory (no new audio files).
//!
//! REVIEW-11 (Merge 72) found mining, forging, skinning, salvage, +N combine, Bandage,
//! quests and the Mining Droid silent. This plugin watches the live game resources and
//! plays a distinct procedural cue on each action edge:
//! - melee strike lands (CombatState::strikes rise), kill confirm (a foe crosses to down)
//! - mining pick ticks while E is held on a vein, crystal pop when 1 Ore lands
//! - skinning on a Hide rise, salvage crunch, forge anvil strike, craft complete (droid)
//! - Temper +N chime on a combine, Bandage wrap
//! - quest accept, quest turn-in, level-up fanfare (beside the existing level chime)
//! - Inventory open / close, Mining Droid deploy / recall hum, droid mining beam
//!
//! Every cue honours the existing MasterMuteGain (Mute row / gain 0) and
//! `audio_output_safe()`, so headless CI never opens or plays audio. Clips are a custom
//! Bevy `Decodable` PCM asset, so the vorbis-only decoder set needs no WAV feature and
//! no file path can dangle. The first frame only snapshots state, so a loaded save never
//! plays a burst. Each cue has a short cooldown against spam. Online stays grey.

use std::num::NonZero;

use bevy::audio::{AddAudioSource, AudioPlayer, ChannelCount, Decodable, PlaybackSettings, SampleRate, Source, Volume};
use bevy::prelude::*;

use crate::local_settings::MasterMuteGain;

pub const SAMPLE_RATE: u32 = 22_050;
/// Peak ceiling for every synthesized clip (well under full scale; playback gain lowers it further).
pub const PEAK_CEILING: f32 = 0.8;
/// One-shot playback gain, the same quiet band as the existing step / UI click cues.
pub const CORE_GAIN: f32 = 0.05;
/// Seconds a vein hold sounds one pick tick.
pub const PICK_TICK_SECS: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SfxCue {
    StrikeHit,
    KillConfirm,
    MinePick,
    CrystalPop,
    Skinning,
    SalvageCrunch,
    AnvilStrike,
    CraftComplete,
    TemperChime,
    BandageWrap,
    QuestAccept,
    QuestTurnIn,
    LevelFanfare,
    InventoryOpen,
    InventoryClose,
    DroidDeploy,
    DroidRecall,
    DroidBeam,
}

pub const ALL_CUES: [SfxCue; 18] = [
    SfxCue::StrikeHit, SfxCue::KillConfirm, SfxCue::MinePick, SfxCue::CrystalPop, SfxCue::Skinning,
    SfxCue::SalvageCrunch, SfxCue::AnvilStrike, SfxCue::CraftComplete, SfxCue::TemperChime, SfxCue::BandageWrap,
    SfxCue::QuestAccept, SfxCue::QuestTurnIn, SfxCue::LevelFanfare, SfxCue::InventoryOpen, SfxCue::InventoryClose,
    SfxCue::DroidDeploy, SfxCue::DroidRecall, SfxCue::DroidBeam,
];

impl SfxCue {
    pub fn index(self) -> usize { ALL_CUES.iter().position(|c| *c == self).unwrap_or(0) }
    /// Anti-spam cooldown per cue, seconds.
    pub fn cooldown(self) -> f32 {
        match self {
            SfxCue::MinePick => 0.3,
            SfxCue::StrikeHit | SfxCue::DroidBeam => 0.12,
            SfxCue::InventoryOpen | SfxCue::InventoryClose => 0.1,
            _ => 0.2,
        }
    }
}

/// A synthesized mono clip played straight from memory.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct SynthClip { pub samples: Vec<f32> }

pub struct SynthDecoder { samples: std::vec::IntoIter<f32> }

impl Iterator for SynthDecoder {
    type Item = f32;
    fn next(&mut self) -> Option<f32> { self.samples.next() }
    fn size_hint(&self) -> (usize, Option<usize>) { self.samples.size_hint() }
}

impl Source for SynthDecoder {
    fn current_span_len(&self) -> Option<usize> { None }
    fn channels(&self) -> ChannelCount { NonZero::new(1).unwrap_or(NonZero::<u16>::MIN) }
    fn sample_rate(&self) -> SampleRate { NonZero::new(SAMPLE_RATE).unwrap_or(NonZero::<u32>::MIN) }
    fn total_duration(&self) -> Option<std::time::Duration> { None }
}

impl Decodable for SynthClip {
    type Decoder = SynthDecoder;
    fn decoder(&self) -> Self::Decoder { SynthDecoder { samples: self.samples.clone().into_iter() } }
}

// ---------- synthesis ----------

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn tone(t: f32, hz: f32) -> f32 { (std::f32::consts::TAU * hz * t).sin() }

/// Recipe per cue: (length seconds, partial frequencies, decay rate, noise mix, noise low-pass, pitch glide).
fn recipe(cue: SfxCue) -> (f32, &'static [f32], f32, f32, f32, f32) {
    match cue {
        SfxCue::StrikeHit => (0.14, &[180.0, 95.0], 28.0, 0.55, 0.35, -0.4),
        SfxCue::KillConfirm => (0.42, &[140.0, 70.0, 210.0], 7.0, 0.25, 0.2, -0.55),
        SfxCue::MinePick => (0.16, &[1850.0, 2760.0, 3900.0], 26.0, 0.3, 0.8, 0.0),
        SfxCue::CrystalPop => (0.30, &[1320.0, 1980.0, 2640.0], 11.0, 0.05, 0.9, 0.25),
        SfxCue::Skinning => (0.26, &[420.0], 9.0, 0.7, 0.25, 0.3),
        SfxCue::SalvageCrunch => (0.28, &[260.0, 510.0], 10.0, 0.85, 0.45, -0.2),
        SfxCue::AnvilStrike => (0.55, &[1240.0, 1870.0, 2490.0, 3300.0], 6.0, 0.2, 0.9, 0.0),
        SfxCue::CraftComplete => (0.40, &[660.0, 990.0], 6.0, 0.05, 0.5, 0.0),
        SfxCue::TemperChime => (0.60, &[1568.0, 2093.0, 3136.0], 4.5, 0.0, 0.5, 0.0),
        SfxCue::BandageWrap => (0.30, &[300.0], 7.0, 0.6, 0.12, 0.1),
        SfxCue::QuestAccept => (0.34, &[587.0], 5.0, 0.0, 0.5, 0.0),
        SfxCue::QuestTurnIn => (0.55, &[523.0], 3.5, 0.0, 0.5, 0.0),
        SfxCue::LevelFanfare => (0.95, &[392.0], 2.2, 0.0, 0.5, 0.0),
        SfxCue::InventoryOpen => (0.12, &[740.0], 22.0, 0.1, 0.5, 0.5),
        SfxCue::InventoryClose => (0.12, &[740.0], 22.0, 0.1, 0.5, -0.35),
        SfxCue::DroidDeploy => (0.50, &[110.0, 220.0, 331.0], 2.0, 0.08, 0.3, 0.8),
        SfxCue::DroidRecall => (0.50, &[110.0, 220.0, 331.0], 2.0, 0.08, 0.3, -0.45),
        SfxCue::DroidBeam => (0.36, &[880.0, 917.0], 1.5, 0.12, 0.6, 0.0),
    }
}

/// Deterministic synthesis of one cue: finite, peak-normalized to `PEAK_CEILING`, faded ends.
pub fn synth(cue: SfxCue) -> Vec<f32> {
    let (secs, partials, decay, noise_mix, lp, glide) = recipe(cue);
    let n = (secs * SAMPLE_RATE as f32) as usize;
    let mut rng = Noise(0x9E37_79B9 ^ (cue.index() as u32 + 1).wrapping_mul(0x85EB_CA6B));
    let mut low = 0.0f32;
    let mut out = Vec::with_capacity(n);
    // Melodic cues: stepped note sequences.
    let seq: &[f32] = match cue {
        SfxCue::QuestAccept => &[587.0, 880.0],
        SfxCue::QuestTurnIn => &[523.0, 659.0, 784.0],
        SfxCue::LevelFanfare => &[392.0, 523.0, 659.0, 784.0, 1046.0],
        SfxCue::CraftComplete => &[660.0, 880.0, 1320.0],
        _ => &[],
    };
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = i as f32 / n.max(1) as f32;
        let raw = rng.next();
        low += lp * (raw - low);
        let mut s = if seq.is_empty() {
            let f_mul = (1.0 + glide * u).max(0.2);
            let mut v = 0.0;
            for (k, hz) in partials.iter().enumerate() {
                v += tone(t, hz * f_mul) / (k as f32 + 1.0);
            }
            let trem = if matches!(cue, SfxCue::DroidBeam) { 0.7 + 0.3 * tone(t, 18.0) } else { 1.0 };
            (v * (1.0 - noise_mix) + low * noise_mix * 1.6) * trem
        } else {
            let step = ((u * seq.len() as f32) as usize).min(seq.len() - 1);
            let local = (u * seq.len() as f32) - step as f32;
            let hz = seq[step];
            (tone(t, hz) + 0.35 * tone(t, hz * 2.0)) * (-3.0 * local).exp()
        };
        let env = (-decay * u).exp();
        let attack = (i as f32 / (0.003 * SAMPLE_RATE as f32)).min(1.0);
        let release = ((n - i) as f32 / (0.01 * SAMPLE_RATE as f32)).min(1.0);
        let sustain = if matches!(cue, SfxCue::DroidDeploy | SfxCue::DroidRecall | SfxCue::DroidBeam) { (std::f32::consts::PI * u).sin().max(0.0) } else { 1.0 };
        s *= env * attack * release * sustain;
        out.push(if s.is_finite() { s } else { 0.0 });
    }
    let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if peak > 0.0 {
        for v in &mut out { *v *= PEAK_CEILING / peak; }
    }
    out
}

/// 16-bit mono PCM WAV bytes of a clip (for validity checks and tooling; never written to disk).
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    b.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

// ---------- gating ----------

/// Playback gain for a cue, or None when muted / gain 0 (same rule as move_sfx::step_volume).
pub fn cue_volume(mute: Option<&MasterMuteGain>) -> Option<f32> {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * CORE_GAIN;
    (gain > 0.0).then_some(gain)
}

/// Per-cue cooldown clock.
#[derive(Resource, Debug)]
pub struct SfxCoreState {
    last: [Option<f32>; 18],
    pub played: Vec<SfxCue>,
    prev: Option<Snapshot>,
    pick_acc: f32,
}

impl Default for SfxCoreState {
    fn default() -> Self { Self { last: [None; 18], played: Vec::new(), prev: None, pick_acc: PICK_TICK_SECS } }
}

impl SfxCoreState {
    /// True when the cue is off cooldown; stamps it.
    pub fn admit(&mut self, cue: SfxCue, now: f32) -> bool {
        let i = cue.index();
        if self.last[i].is_some_and(|t| now - t < cue.cooldown() - 1e-4) { return false; }
        self.last[i] = Some(now);
        true
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Snapshot {
    strikes: u32,
    prowler_taken: u32,
    sentry_taken: u32,
    prowler_down: bool,
    sentry_down: bool,
    ore: u32,
    hide: u32,
    bandages: u32,
    crafted: usize,
    plus_drops: u32,
    droid_owned: bool,
    temper_sum: u32,
    quest_phase: Option<crate::starting_quests::QuestPhase>,
    completed: usize,
    level_ups: u32,
    inv_open: bool,
    deployed: bool,
    carrying: u32,
    mining: bool,
    vein_held: bool,
}

#[derive(bevy::ecs::system::SystemParam)]
struct Watched<'w, 's> {
    combat: Option<Res<'w, crate::combat_core::CombatState>>,
    sentry: Option<Res<'w, crate::droid::DroidState>>,
    mats: Option<Res<'w, crate::hunt_skin::Materials>>,
    crafted: Option<Res<'w, crate::forge::CraftedGear>>,
    plus: Option<Res<'w, crate::loot_plus::LootPlusState>>,
    quests: Option<Res<'w, crate::starting_quests::StartingQuestState>>,
    ups: Option<Res<'w, crate::level_up::LevelUpCount>>,
    inv: Option<Res<'w, crate::human_inventory::HumanInventory>>,
    droid: Option<Res<'w, crate::worker_droid::WorkerDroidState>>,
    veins: Query<'w, 's, &'static crate::ore_vein::OreVein>,
}

fn snapshot(w: &Watched) -> Snapshot {
    use crate::combat_core::HEALTH;
    let mats = w.mats.as_deref().copied().unwrap_or_default();
    Snapshot {
        strikes: w.combat.as_deref().map_or(0, |c| c.strikes),
        prowler_taken: w.combat.as_deref().map_or(0, |c| c.predator_taken),
        sentry_taken: w.sentry.as_deref().map_or(0, |d| d.taken),
        prowler_down: w.combat.as_deref().is_some_and(|c| c.predator_taken >= HEALTH),
        sentry_down: w.sentry.as_deref().is_some_and(|d| d.taken >= HEALTH),
        ore: mats.ore,
        hide: mats.hide,
        bandages: mats.bandages,
        crafted: w.crafted.as_deref().map_or(0, |c| c.items.len()),
        plus_drops: w.plus.as_deref().map_or(0, |p| p.plus1_drops + p.plus2_drops),
        droid_owned: w.droid.as_deref().is_some_and(|d| d.owned),
        temper_sum: w.plus.as_deref().map_or(0, |p| p.gear_temper.values().map(|v| u32::from(*v)).sum()),
        quest_phase: w.quests.as_deref().map(|q| q.phase),
        completed: w.quests.as_deref().map_or(0, |q| q.completed_ids.len()),
        level_ups: w.ups.as_deref().map_or(0, |u| u.0),
        inv_open: w.inv.as_deref().is_some_and(|i| i.open),
        deployed: w.droid.as_deref().is_some_and(|d| d.deployed),
        carrying: w.droid.as_deref().map_or(0, |d| d.carrying_ore),
        mining: w.droid.as_deref().is_some_and(|d| matches!(d.job, crate::worker_droid::DroidJob::MiningVein { .. })),
        vein_held: w.veins.iter().any(|v| v.mine > 0.0),
    }
}

/// Pure edge detection between two snapshots.
fn edges(p: &Snapshot, n: &Snapshot, dt: f32, pick_acc: &mut f32) -> Vec<SfxCue> {
    use crate::starting_quests::QuestPhase::{Active, Available};
    let mut out = Vec::new();
    // Clerk RETURN 7898892774: strikes rises on every allowed swing, so StrikeHit needs a landed hit
    // (the Prowler's predator_taken or the Sentry's taken rises). Misses and whiffs stay silent here.
    let landed = n.prowler_taken > p.prowler_taken || n.sentry_taken > p.sentry_taken;
    if n.strikes > p.strikes && landed { out.push(SfxCue::StrikeHit); }
    if (n.prowler_down && !p.prowler_down) || (n.sentry_down && !p.sentry_down) { out.push(SfxCue::KillConfirm); }
    let turned_in = n.completed == p.completed + 1;
    let deposited = n.ore > p.ore && n.carrying < p.carrying;
    if n.ore > p.ore && !turned_in && !deposited { out.push(SfxCue::CrystalPop); }
    if n.vein_held {
        *pick_acc += dt;
        if *pick_acc >= PICK_TICK_SECS { *pick_acc -= PICK_TICK_SECS; out.push(SfxCue::MinePick); }
    } else {
        *pick_acc = PICK_TICK_SECS; // the first tick sounds as soon as a hold starts
    }
    if n.hide > p.hide { out.push(SfxCue::Skinning); }
    let crafted_up = n.crafted > p.crafted;
    let droid_crafted = n.droid_owned && !p.droid_owned;
    // Salvage removes a crafted piece or a +1/+2 drop; a turn-in never salvages, and a Temper +N
    // combine (Clerk RETURN 7898892774) spends a +1/+2 drop but plays TemperChime only.
    let tempered = n.temper_sum > p.temper_sum;
    if !turned_in && !tempered && (n.crafted < p.crafted || n.plus_drops < p.plus_drops) { out.push(SfxCue::SalvageCrunch); }
    if crafted_up && !droid_crafted && !turned_in { out.push(SfxCue::AnvilStrike); }
    if droid_crafted { out.push(SfxCue::CraftComplete); }
    if n.temper_sum > p.temper_sum { out.push(SfxCue::TemperChime); }
    if n.bandages < p.bandages { out.push(SfxCue::BandageWrap); }
    if p.quest_phase == Some(Available) && n.quest_phase == Some(Active) { out.push(SfxCue::QuestAccept); }
    if n.completed == p.completed + 1 { out.push(SfxCue::QuestTurnIn); }
    if n.level_ups > p.level_ups { out.push(SfxCue::LevelFanfare); }
    if n.inv_open && !p.inv_open { out.push(SfxCue::InventoryOpen); }
    if !n.inv_open && p.inv_open { out.push(SfxCue::InventoryClose); }
    if n.deployed && !p.deployed { out.push(SfxCue::DroidDeploy); }
    if !n.deployed && p.deployed { out.push(SfxCue::DroidRecall); }
    if n.mining && (!p.mining || n.carrying > p.carrying) { out.push(SfxCue::DroidBeam); }
    out
}

#[derive(Resource, Default)]
struct SynthBank(Vec<(SfxCue, Handle<SynthClip>)>);

fn build_bank(mut clips: ResMut<Assets<SynthClip>>, mut bank: ResMut<SynthBank>) {
    if bank.0.is_empty() {
        bank.0 = ALL_CUES.iter().map(|c| (*c, clips.add(SynthClip { samples: synth(*c) }))).collect();
    }
}

fn sfx_core_watch(
    mut cmd: Commands,
    time: Res<Time>,
    w: Watched,
    mut state: ResMut<SfxCoreState>,
    bank: Res<SynthBank>,
    mute: Option<Res<MasterMuteGain>>,
) {
    let now_snap = snapshot(&w);
    let dt = time.delta_secs();
    let Some(prev) = state.prev.replace(now_snap.clone()) else { return };
    let mut acc = state.pick_acc;
    let cues = edges(&prev, &now_snap, dt, &mut acc);
    state.pick_acc = acc;
    let now = time.elapsed_secs();
    let device = shared::peace_audio::audio_output_safe();
    let gain = cue_volume(mute.as_deref());
    for cue in cues {
        if !state.admit(cue, now) { continue; }
        state.played.push(cue);
        if let (true, Some(gain)) = (device, gain) {
            if let Some((_, h)) = bank.0.iter().find(|(c, _)| *c == cue) {
                cmd.spawn((AudioPlayer::<SynthClip>(h.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain))));
            }
        }
    }
    if state.played.len() > 64 { state.played.drain(..32); }
}

pub struct SfxCorePlugin;
impl Plugin for SfxCorePlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<SynthClip>().init_resource::<SfxCoreState>().init_resource::<SynthBank>();
        // Playback systems need the AudioPlugin's output; main.rs skips AudioPlugin when no device is safe.
        if app.is_plugin_added::<bevy::audio::AudioPlugin>() {
            app.add_audio_source::<SynthClip>();
        }
        app.add_systems(Startup, build_bank).add_systems(Update, sfx_core_watch);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn snap() -> Snapshot { Snapshot { quest_phase: Some(crate::starting_quests::QuestPhase::Available), ..Default::default() } }
    fn ed(p: &Snapshot, n: &Snapshot) -> Vec<SfxCue> { let mut a = PICK_TICK_SECS; edges(p, n, 1.0 / 60.0, &mut a) }

    #[test]
    fn sc1_every_cue_triggers_on_its_action_edge() {
        use crate::starting_quests::QuestPhase::{Active, ReadyToTurnIn};
        let p = snap();
        let cases: Vec<(Snapshot, Snapshot, SfxCue)> = vec![
            (p.clone(), Snapshot { strikes: 1, prowler_taken: 8, ..p.clone() }, SfxCue::StrikeHit),
            (p.clone(), Snapshot { prowler_down: true, ..p.clone() }, SfxCue::KillConfirm),
            (p.clone(), Snapshot { sentry_down: true, ..p.clone() }, SfxCue::KillConfirm),
            (p.clone(), Snapshot { ore: 1, ..p.clone() }, SfxCue::CrystalPop),
            (p.clone(), Snapshot { vein_held: true, ..p.clone() }, SfxCue::MinePick),
            (p.clone(), Snapshot { hide: 1, ..p.clone() }, SfxCue::Skinning),
            (Snapshot { crafted: 1, ..p.clone() }, Snapshot { ..p.clone() }, SfxCue::SalvageCrunch),
            (p.clone(), Snapshot { crafted: 1, ..p.clone() }, SfxCue::AnvilStrike),
            (p.clone(), Snapshot { droid_owned: true, ..p.clone() }, SfxCue::CraftComplete),
            (p.clone(), Snapshot { temper_sum: 1, ..p.clone() }, SfxCue::TemperChime),
            (Snapshot { bandages: 1, ..p.clone() }, p.clone(), SfxCue::BandageWrap),
            (p.clone(), Snapshot { quest_phase: Some(Active), ..p.clone() }, SfxCue::QuestAccept),
            (p.clone(), Snapshot { completed: 1, quest_phase: Some(ReadyToTurnIn), ..p.clone() }, SfxCue::QuestTurnIn),
            (p.clone(), Snapshot { level_ups: 1, ..p.clone() }, SfxCue::LevelFanfare),
            (p.clone(), Snapshot { inv_open: true, ..p.clone() }, SfxCue::InventoryOpen),
            (p.clone(), Snapshot { deployed: true, ..p.clone() }, SfxCue::DroidDeploy),
            (p.clone(), Snapshot { mining: true, ..p.clone() }, SfxCue::DroidBeam),
        ];
        for (before, n, cue) in cases { assert!(ed(&before, &n).contains(&cue), "{cue:?} in {:?}", ed(&before, &n)); }
        let open = Snapshot { inv_open: true, ..p.clone() };
        assert_eq!(ed(&open, &p), vec![SfxCue::InventoryClose]);
        let dep = Snapshot { deployed: true, ..p.clone() };
        assert_eq!(ed(&dep, &p), vec![SfxCue::DroidRecall]);
        let plus = Snapshot { plus_drops: 2, crafted: 1, bandages: 1, ..p.clone() };
        assert_eq!(ed(&plus, &Snapshot { plus_drops: 1, ..plus.clone() }), vec![SfxCue::SalvageCrunch]);
        assert!(ed(&p, &p).is_empty(), "no change, no cue");
        // Distinct index per cue, all 18 covered.
        let mut idx: Vec<usize> = ALL_CUES.iter().map(|c| c.index()).collect();
        idx.dedup();
        assert_eq!(idx.len(), 18);
    }

    #[test]
    fn sc1_turn_in_rewards_and_droid_deposit_do_not_fake_other_cues() {
        let p = Snapshot { completed: 0, quest_phase: Some(crate::starting_quests::QuestPhase::ReadyToTurnIn), ..snap() };
        let n = Snapshot { completed: 1, ore: 2, crafted: 1, ..p.clone() };
        assert_eq!(ed(&p, &n), vec![SfxCue::QuestTurnIn]);
        let d0 = Snapshot { carrying: 1, ore: 3, ..snap() };
        let d1 = Snapshot { carrying: 0, ore: 4, ..snap() };
        assert!(!ed(&d0, &d1).contains(&SfxCue::CrystalPop));
    }

    #[test]
    fn sc1_pick_ticks_repeat_while_held_and_restart_on_release() {
        let p = snap();
        let held = Snapshot { vein_held: true, ..p.clone() };
        let mut acc = PICK_TICK_SECS;
        assert_eq!(edges(&p, &held, 0.0, &mut acc), vec![SfxCue::MinePick]);
        let mut ticks = 0;
        for _ in 0..60 { ticks += edges(&held, &held, 1.0 / 60.0, &mut acc).len(); }
        assert_eq!(ticks, 2, "one tick per {PICK_TICK_SECS}s of hold");
        edges(&held, &p, 0.0, &mut acc);
        assert_eq!(edges(&p, &held, 0.0, &mut acc), vec![SfxCue::MinePick]);
    }

    #[test]
    fn sc1_mute_or_zero_gain_is_silent() {
        assert_eq!(cue_volume(Some(&MasterMuteGain { gain: 1.0, muted: true })), None);
        assert_eq!(cue_volume(Some(&MasterMuteGain { gain: 0.0, muted: false })), None);
        assert_eq!(cue_volume(None), Some(CORE_GAIN));
        assert_eq!(cue_volume(Some(&MasterMuteGain { gain: 1.0, muted: false })), Some(CORE_GAIN));
        assert_eq!(cue_volume(Some(&MasterMuteGain { gain: 0.5, muted: false })), Some(CORE_GAIN * 0.5));
    }

    #[test]
    fn sc1_cooldown_blocks_spam_per_cue() {
        let mut s = SfxCoreState::default();
        assert!(s.admit(SfxCue::StrikeHit, 10.0));
        assert!(!s.admit(SfxCue::StrikeHit, 10.05));
        assert!(s.admit(SfxCue::KillConfirm, 10.05), "other cues keep their own clock");
        assert!(s.admit(SfxCue::StrikeHit, 10.0 + SfxCue::StrikeHit.cooldown()));
        for c in ALL_CUES { assert!(c.cooldown() >= 0.1 && c.cooldown() <= 0.3); }
    }

    #[test]
    fn sc1_clips_are_valid_distinct_and_never_clip() {
        let mut prints = Vec::new();
        for cue in ALL_CUES {
            let s = synth(cue);
            assert_eq!(s, synth(cue), "{cue:?} deterministic");
            assert!(s.len() > SAMPLE_RATE as usize / 20, "{cue:?} non-empty");
            assert!(s.iter().all(|v| v.is_finite() && v.abs() <= PEAK_CEILING + 1e-6), "{cue:?} finite and bounded");
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.3 && peak <= PEAK_CEILING + 1e-6, "{cue:?} audible peak {peak}");
            assert!(s[0].abs() < 0.05 && s[s.len() - 1].abs() < 0.05, "{cue:?} faded ends, no click");
            let wav = wav_bytes(&s);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(wav.len(), 44 + 2 * s.len());
            assert_eq!(u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize, 2 * s.len());
            let pcm: Vec<i16> = wav[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            assert!(pcm.iter().all(|v| v.unsigned_abs() < 32767), "{cue:?} WAV no clipping");
            assert!(pcm.iter().any(|v| *v != 0));
            let zc = s.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
            prints.push((s.len(), zc));
            let dec: Vec<f32> = SynthClip { samples: s.clone() }.decoder().collect();
            assert_eq!(dec, s);
        }
        for i in 0..prints.len() { for j in i + 1..prints.len() { assert_ne!(prints[i], prints[j], "{:?} vs {:?}", ALL_CUES[i], ALL_CUES[j]); } }
    }

    fn app_with_plugin() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<SynthClip>().add_plugins(SfxCorePlugin)
            .init_resource::<crate::hunt_skin::Materials>()
            .insert_resource(MasterMuteGain { gain: 1.0, muted: false });
        app.update(); // Startup builds the bank
        app.update(); // first frame snapshots
        app
    }

    #[test]
    fn sc1_plugin_wires_live_resources_and_respects_mute_and_headless() {
        let mut app = app_with_plugin();
        assert_eq!(app.world().resource::<SynthBank>().0.len(), 18);
        app.world_mut().resource_mut::<crate::hunt_skin::Materials>().ore = 1;
        app.update();
        assert_eq!(app.world().resource::<SfxCoreState>().played, vec![SfxCue::CrystalPop]);
        let spawned = app.world_mut().query::<&AudioPlayer<SynthClip>>().iter(app.world()).count();
        assert_eq!(spawned, usize::from(shared::peace_audio::audio_output_safe()), "headless never spawns audio");
        assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), 0, "existing AudioPlayer counts untouched");

        let mut m = app_with_plugin();
        m.insert_resource(MasterMuteGain { gain: 1.0, muted: true });
        m.world_mut().resource_mut::<crate::hunt_skin::Materials>().hide = 1;
        m.update();
        assert_eq!(m.world_mut().query::<&AudioPlayer<SynthClip>>().iter(m.world()).count(), 0, "muted spawns nothing");
    }

    #[test]
    fn sc1_first_frame_snapshot_keeps_loaded_state_silent() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<SynthClip>().add_plugins(SfxCorePlugin)
            .insert_resource(crate::hunt_skin::Materials { ore: 7, hide: 3, ..Default::default() });
        app.update();
        app.update();
        assert!(app.world().resource::<SfxCoreState>().played.is_empty());
        let _ = app.world_mut().run_system_once(sfx_core_watch);
    }

    #[test]
    fn sc1_plugin_registered_and_online_stays_grey() {
        let lib = include_str!("lib.rs");
        assert!(lib.contains("pub mod sfx_core;") && lib.contains("sfx_core::SfxCorePlugin"));
        let prod = include_str!("sfx_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(!prod.contains("TcpStream") && !prod.contains("UdpSocket") && !prod.contains("assets.load"));
        assert!(shared::peace_audio::title_online_stays_grey());
    }

    #[test]
    fn sc1_r2_temper_combine_plays_chime_only_not_salvage_crunch() {
        let p = Snapshot { plus_drops: 2, temper_sum: 1, ..snap() };
        let n = Snapshot { plus_drops: 1, temper_sum: 2, ..p.clone() };
        assert_eq!(ed(&p, &n), vec![SfxCue::TemperChime]);
        let n2 = Snapshot { plus_drops: 1, temper_sum: 3, ..p.clone() };
        assert_eq!(ed(&p, &n2), vec![SfxCue::TemperChime], "+2 drop combine");
        // A real +drop salvage (no Temper change) still crunches.
        assert_eq!(ed(&p, &Snapshot { plus_drops: 1, ..p.clone() }), vec![SfxCue::SalvageCrunch]);
    }

    #[test]
    fn sc1_r2_missed_strike_silent_landed_hit_plays_strike_hit() {
        let p = snap();
        let whiff = Snapshot { strikes: 1, ..p.clone() };
        assert!(ed(&p, &whiff).is_empty(), "out of reach / facing away: no StrikeHit");
        let hit = Snapshot { strikes: 1, prowler_taken: 8, ..p.clone() };
        assert_eq!(ed(&p, &hit), vec![SfxCue::StrikeHit]);
        let sentry_hit = Snapshot { strikes: 1, sentry_taken: 8, ..p.clone() };
        assert_eq!(ed(&p, &sentry_hit), vec![SfxCue::StrikeHit]);
        // Respawn resets taken to 0: a drop is never a landed hit.
        let down = Snapshot { strikes: 3, prowler_taken: 200, prowler_down: true, ..p.clone() };
        let risen = Snapshot { strikes: 4, prowler_taken: 0, ..p.clone() };
        assert!(!ed(&down, &risen).contains(&SfxCue::StrikeHit));
    }

    #[test]
    fn sc1_r2_live_whiff_and_combine_through_plugin() {
        let mut app = app_with_plugin();
        app.init_resource::<crate::combat_core::CombatState>().init_resource::<crate::loot_plus::LootPlusState>();
        app.update();
        { let mut c = app.world_mut().resource_mut::<crate::combat_core::CombatState>(); c.strikes += 1; }
        app.update();
        assert!(app.world().resource::<SfxCoreState>().played.is_empty(), "whiff plays nothing");
        { let mut c = app.world_mut().resource_mut::<crate::combat_core::CombatState>(); c.strikes += 1; c.predator_taken += 8; }
        app.update();
        assert_eq!(app.world().resource::<SfxCoreState>().played, vec![SfxCue::StrikeHit]);
        { let mut l = app.world_mut().resource_mut::<crate::loot_plus::LootPlusState>(); l.plus1_drops = 1; }
        app.update();
        { let mut l = app.world_mut().resource_mut::<crate::loot_plus::LootPlusState>(); l.plus1_drops = 0; l.gear_temper.insert("Forged Blade".into(), 1); }
        app.update();
        assert_eq!(app.world().resource::<SfxCoreState>().played, vec![SfxCue::StrikeHit, SfxCue::TemperChime]);
    }
}
