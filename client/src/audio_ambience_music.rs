//! AUDIO-AMBIENCE-MUSIC-1 -- zone-aware procedural ambience, musical mood beds,
//! weather-coupled layers, and event-driven SFX with mix controls.
//!
//! Pure client-side module (`client/src/**`, 0 external crates, 0 new audio files,
//! 0 `Mesh3d` entities). Synthesizes deterministic mono PCM loops and one-shot
//! cues in memory via Bevy's `Decodable` `AudioSource` trait (same proven path as
//! `sfx_core.rs`), guarded by `shared::peace_audio::audio_output_safe()` and
//! `AudioPlugin` presence so headless CI and Lavapipe captures never open an
//! audio device, panic, or spam logs.
//!
//! Zone identity & canon alignment:
//! - Sanctuary (`None | Some(0)`): warm sunlit courtyard harmonic pad + moat/fountain
//!   water murmur + breeze/rain-shimmer synced to `water_weather::WeatherControl`
//!   and `atmos_light_sky::AtmosState`.
//! - Heartwood (`Some(2)` / `PlaceId::Heartwood`): deep indigo-violet dusk forest
//!   drone, soft nocturnal wind, and warm resonant amber-lamp chime motif
//!   (`docs/ART_BIBLE.md:79`, `docs/AUDIO_DIRECTION.md`).
//! - Threshold (`Some(1) | Some(4)`): industrial pipe-air hum and muted metallic
//!   resonance.
//! - Depths (`Some(3)` / `PlaceId::Depths`): cavernous low stone reverb drone and
//!   sparse water-drip echoes.
//! - The Well (`Some(5)` / `PlaceId::TheWell`): Ambrosian Prism Choir warm
//!   prismatic choral pad, shimmering harmonic chords and gentle water-basin
//!   resonance.
//! - TAUN (`Some(6)` / `PlaceId::Taun`): Quellorian Auroral Unification Nexus
//!   luminous orbital-glass arpeggio pulse and clean telemetry shimmer.
//! - The Brood Spire (`Some(7)` / `PlaceId::BroodSpire`): Draek Dominion orbital
//!   command deck deep brass-bass hull drone and taut psionic pulse.
//! - Stalactite City (`Some(8)` / `PlaceId::StalactiteCity`): Cydruid machined
//!   hollows cavernous metallic echo and steady conduit hum (C0: no birds,
//!   wind-in-leaves or woodsy ambience).
//!
//! Mute honours `MasterMuteGain` and `LocalSettingsState.inner.mute`; the optional
//! keyboard toggle uses `KeyCode::AudioVolumeMute` (zero collision with gameplay
//! keys or F-row). Online stays grey.

use std::f32::consts::TAU;
use std::num::NonZero;

use bevy::audio::{
    AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, ChannelCount, Decodable, PlaybackSettings,
    SampleRate, Source, Volume,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use shared::hex_travel::PlaceId;
use shared::local_settings::GraphicsPreset;
use shared::peace_audio::audio_output_safe;

use crate::atmos_light_sky::{phase_for_mood, AtmosPhase, AtmosState};
use crate::combat_core::{CombatState, HEALTH as FOE_HEALTH};
use crate::companion_bond::CompanionBond;
use crate::droid::DroidState;
use crate::harvest_feel::SoftRbePool;
use crate::hex_travel::HexTravelState;
use crate::human_inventory::HumanInventory;
use crate::human_presence::{SoftPresence, STRIDE_SPEED};
use crate::hunt_skin::Materials;
use crate::level_up::LevelUpCount;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::{
    LocalFeedbackFeel, LocalMeshLodFeel, LocalSettingsState, MasterMuteGain,
};
use crate::starting_quests::{QuestPhase, StartingQuestState};
use crate::title_screen::LaunchDoor;
use crate::water_weather::{WeatherControl, WeatherState};

/// Synthesis sample rate (Hz), matching `sfx_core::SAMPLE_RATE`.
pub const SAMPLE_RATE: u32 = 22_050;
/// Hard non-clipping peak ceiling verified across every synthesized waveform.
pub const MAX_PEAK: f32 = 0.95;
/// Target normalized peak for synthesized buffers (headroom below `MAX_PEAK`).
pub const TARGET_PEAK: f32 = 0.88;
/// Duration (seconds) of each seamless looping ambience / music bed.
pub const LOOP_SECS: f32 = 4.0;
/// Default crossfade time (seconds) on zone transitions.
pub const CROSSFADE_SECS: f32 = 2.5;
/// Gentler crossfade time (seconds) under reduced motion / calm mode.
pub const CALM_CROSSFADE_SECS: f32 = 4.0;
/// Maximum simultaneous procedural SFX triggers inside `POLYPHONY_WINDOW_SECS`.
pub const MAX_POLYPHONY: usize = 6;
/// Sliding window (seconds) used to cap burst SFX polyphony.
pub const POLYPHONY_WINDOW_SECS: f32 = 0.35;
/// Base playback scale for looping musical beds (kept warm and unobtrusive).
pub const BASE_MUSIC_PLAYBACK_GAIN: f32 = 0.08;
/// Base playback scale for looping ambient soundscapes.
pub const BASE_AMBIENCE_PLAYBACK_GAIN: f32 = 0.07;
/// Base playback scale for Sanctuary rain-shimmer overlay.
pub const BASE_RAIN_PLAYBACK_GAIN: f32 = 0.065;
/// Base playback scale for layered event-driven SFX cues.
pub const BASE_SFX_PLAYBACK_GAIN: f32 = 0.045;
/// Comfort Low / Mobile scaling factor for background loops.
pub const COMFORT_LOW_BED_SCALE: f32 = 0.70;
/// Distance (metres) between soft zone-coloured footstep taps.
pub const FOOTSTEP_STRIDE_METRES: f32 = 1.65;

/// Distinct acoustic zones supported by the soundscape mixer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioZone {
    Sanctuary = 0,
    Heartwood = 1,
    Threshold = 2,
    Depths = 3,
    TheWell = 4,
    Taun = 5,
    BroodSpire = 6,
    StalactiteCity = 7,
}

/// Number of acoustic zones (sizes every per-zone mixer array).
pub const ZONE_COUNT: usize = 8;

/// Ordered list of all eight acoustic zones.
pub const ALL_ZONES: [AudioZone; ZONE_COUNT] = [
    AudioZone::Sanctuary,
    AudioZone::Heartwood,
    AudioZone::Threshold,
    AudioZone::Depths,
    AudioZone::TheWell,
    AudioZone::Taun,
    AudioZone::BroodSpire,
    AudioZone::StalactiteCity,
];

impl AudioZone {
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Clean canon display name of this zone.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sanctuary => "Sanctuary",
            Self::Heartwood => "Heartwood",
            Self::Threshold => "Threshold",
            Self::Depths => "Depths",
            Self::TheWell => "The Well",
            Self::Taun => "TAUN",
            Self::BroodSpire => "The Brood Spire",
            Self::StalactiteCity => "Stalactite City",
        }
    }
}

/// Map live realm mirror ID + local hex travel place to an `AudioZone`.
///
/// Realm IDs match `atmos_light_sky` and `water_weather`:
/// - `Some(0)` -> Sanctuary
/// - `Some(1) | Some(4)` -> Threshold
/// - `Some(2)` -> Heartwood
/// - `Some(3)` -> Depths
/// - `Some(5)` -> The Well, `Some(6)` -> TAUN, `Some(7)` -> The Brood Spire,
///   `Some(8)` -> Stalactite City (the `dress_realm_for_place` hub realms).
/// - `None` -> falls back to `HexTravelState` (`PlaceId`), defaulting to Sanctuary.
/// - Any unknown `Some(_)` defaults to Sanctuary (matching `atmos_light_sky::in_sanctuary`).
pub fn zone_from_world(realm: Option<u8>, place: Option<PlaceId>) -> AudioZone {
    match realm {
        Some(1) | Some(4) => AudioZone::Threshold,
        Some(2) => AudioZone::Heartwood,
        Some(3) => AudioZone::Depths,
        Some(0) => AudioZone::Sanctuary,
        Some(5) => AudioZone::TheWell,
        Some(6) => AudioZone::Taun,
        Some(7) => AudioZone::BroodSpire,
        Some(8) => AudioZone::StalactiteCity,
        None => match place {
            Some(PlaceId::Heartwood) => AudioZone::Heartwood,
            Some(PlaceId::Depths) => AudioZone::Depths,
            Some(PlaceId::TheWell) => AudioZone::TheWell,
            Some(PlaceId::Taun) => AudioZone::Taun,
            Some(PlaceId::BroodSpire) => AudioZone::BroodSpire,
            Some(PlaceId::StalactiteCity) => AudioZone::StalactiteCity,
            Some(PlaceId::Sanctuary) | None => AudioZone::Sanctuary,
        },
        Some(_) => AudioZone::Sanctuary,
    }
}

/// Harmonic & acoustic specification for one zone.
#[derive(Debug, Clone, Copy)]
pub struct ZoneAudioProfile {
    pub zone: AudioZone,
    /// Musical chord / drone fundamental partials (Hz).
    pub music_partials: &'static [f32],
    /// Secondary gentle chime / overtone frequencies (Hz).
    pub motif_notes: &'static [f32],
    /// Slow LFO breathing rate (cycles per `LOOP_SECS`, integer for seamless looping).
    pub breathe_cycles: f32,
    /// Low-pass coefficient for ambient noise bed (0.01 = deep rumble, 0.35 = airy).
    pub noise_lp: f32,
    /// Relative base level of the music layer in this zone.
    pub music_base: f32,
    /// Relative base level of the ambience layer in this zone.
    pub ambience_base: f32,
}

/// Return the canonical acoustic profile for a zone.
pub const fn zone_profile(zone: AudioZone) -> ZoneAudioProfile {
    match zone {
        AudioZone::Sanctuary => ZoneAudioProfile {
            zone,
            // Warm sunlit C-major9 / Lydian courtyard pad
            music_partials: &[130.75, 196.0, 246.75, 293.75, 329.5],
            motif_notes: &[523.25, 659.25, 784.0],
            breathe_cycles: 1.0,
            noise_lp: 0.16,
            music_base: 0.92,
            ambience_base: 0.85,
        },
        AudioZone::Heartwood => ZoneAudioProfile {
            zone,
            // Deep indigo-violet dusk D-minor9 forest drone (ART_BIBLE.md:79)
            music_partials: &[73.5, 110.0, 174.5, 220.0, 329.5],
            // Warm resonant amber-lamp chime motif
            motif_notes: &[440.0, 587.25, 659.25],
            breathe_cycles: 1.0,
            noise_lp: 0.09,
            music_base: 0.82,
            ambience_base: 0.88,
        },
        AudioZone::Threshold => ZoneAudioProfile {
            zone,
            // Industrial pipe-air hum + muted metallic fifth/tritone resonance
            music_partials: &[55.0, 82.5, 123.5, 311.25],
            motif_notes: &[466.25, 622.25],
            breathe_cycles: 2.0,
            noise_lp: 0.24,
            music_base: 0.78,
            ambience_base: 0.95,
        },
        AudioZone::Depths => ZoneAudioProfile {
            zone,
            // Cavernous low stone reverb drone (G1 / D2 / Bb2)
            music_partials: &[49.0, 73.5, 116.5, 147.0],
            // Sparse cavern water-drip ping harmonics
            motif_notes: &[1180.0, 1420.0],
            breathe_cycles: 1.0,
            noise_lp: 0.05,
            music_base: 0.72,
            ambience_base: 0.90,
        },
        AudioZone::TheWell => ZoneAudioProfile {
            zone,
            // Warm prismatic F-major9 choral pad (Ambrosian Prism Choir)
            music_partials: &[87.25, 174.5, 220.0, 261.5, 329.5, 392.0],
            // Shimmering prism harmonic chord tones
            motif_notes: &[698.5, 880.0, 1046.5],
            breathe_cycles: 1.0,
            noise_lp: 0.12,
            music_base: 0.90,
            ambience_base: 0.82,
        },
        AudioZone::Taun => ZoneAudioProfile {
            zone,
            // Luminous orbital-glass A-major pad (Auroral Unification Nexus)
            music_partials: &[110.0, 220.0, 277.25, 330.0, 440.0],
            // Clean telemetry harmonic shimmer
            motif_notes: &[1318.5, 1760.0, 1568.0],
            breathe_cycles: 2.0,
            noise_lp: 0.30,
            music_base: 0.86,
            ambience_base: 0.78,
        },
        AudioZone::BroodSpire => ZoneAudioProfile {
            zone,
            // Deep resonant brass-bass hull drone (E1 / B1 / E2 / G2)
            music_partials: &[41.25, 61.75, 82.5, 98.0, 123.5],
            // Taut psionic pulse tones
            motif_notes: &[311.25, 293.75, 233.0],
            breathe_cycles: 2.0,
            noise_lp: 0.06,
            music_base: 0.84,
            ambience_base: 0.92,
        },
        AudioZone::StalactiteCity => ZoneAudioProfile {
            zone,
            // Machined hollows conduit chord (C2 / G2 / C3 / D3)
            music_partials: &[65.5, 98.0, 130.75, 146.75, 196.0],
            // Cavernous metallic echo pings
            motif_notes: &[932.25, 1244.5, 1108.75],
            breathe_cycles: 1.0,
            noise_lp: 0.20,
            music_base: 0.80,
            ambience_base: 0.90,
        },
    }
}

/// Event-driven procedural SFX cues synthesized by this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AmbientSfxCue {
    CombatStrike = 0,
    CombatKillBurst = 1,
    FootstepSoft = 2,
    GatherChime = 3,
    QuestLevelChime = 4,
    UiToggle = 5,
}

/// All 6 event-driven SFX cue variants.
pub const ALL_SFX_CUES: [AmbientSfxCue; 6] = [
    AmbientSfxCue::CombatStrike,
    AmbientSfxCue::CombatKillBurst,
    AmbientSfxCue::FootstepSoft,
    AmbientSfxCue::GatherChime,
    AmbientSfxCue::QuestLevelChime,
    AmbientSfxCue::UiToggle,
];

impl AmbientSfxCue {
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Minimum seconds between repeated triggers of the same cue.
    pub const fn cooldown(self) -> f32 {
        match self {
            Self::CombatStrike => 0.09,
            Self::CombatKillBurst => 0.30,
            Self::FootstepSoft => 0.16,
            Self::GatherChime => 0.14,
            Self::QuestLevelChime => 0.35,
            Self::UiToggle => 0.08,
        }
    }
}

// ---------- Bevy Decodable PCM Asset ----------

/// In-memory mono PCM asset played directly by Bevy's audio mixer (no WAV feature needed).
#[derive(Asset, TypePath, Debug, Clone)]
pub struct PcmAudioAsset {
    pub samples: Vec<f32>,
}

/// Streaming iterator over a `PcmAudioAsset`.
pub struct PcmDecoder {
    samples: std::vec::IntoIter<f32>,
}

impl Iterator for PcmDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.samples.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.samples.size_hint()
    }
}

impl Source for PcmDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(1).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(SAMPLE_RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

impl Decodable for PcmAudioAsset {
    type Decoder = PcmDecoder;

    fn decoder(&self) -> Self::Decoder {
        PcmDecoder {
            samples: self.samples.clone().into_iter(),
        }
    }
}

// ---------- Deterministic Procedural PCM Synthesis ----------

struct XorShift32(u32);

impl XorShift32 {
    fn next_signed(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Quantize a frequency to an exact integer number of cycles over `secs` so looping is seamless.
#[inline]
fn loop_quantized_hz(hz: f32, secs: f32) -> f32 {
    (hz * secs).round().max(1.0) / secs
}

/// Clamp non-finite samples to 0 and peak-normalize so `max(|s|) <= TARGET_PEAK < MAX_PEAK`.
pub fn normalize_peak(samples: &mut [f32], target_peak: f32) {
    let ceiling = target_peak.clamp(0.05, MAX_PEAK);
    let mut peak = 0.0f32;
    for s in samples.iter_mut() {
        if !s.is_finite() {
            *s = 0.0;
        }
        peak = peak.max(s.abs());
    }
    if peak > 1e-6 {
        let scale = ceiling / peak;
        for s in samples.iter_mut() {
            *s = (*s * scale).clamp(-MAX_PEAK, MAX_PEAK);
        }
    }
}

/// Crossfade tail into head of a noise-containing loop so the loop seam has zero pop/click.
fn make_loop_seamless(samples: &mut [f32], fade_samples: usize) {
    let n = samples.len();
    let fade = fade_samples.min(n / 8);
    if fade < 2 {
        return;
    }
    let tail_start = n - fade;
    for i in 0..fade {
        let t = i as f32 / fade as f32;
        let head = samples[i];
        let tail = samples[tail_start + i];
        samples[i] = head * t + tail * (1.0 - t);
    }
}

/// Apply smooth linear attack & release fades on a one-shot cue to prevent clicks.
fn apply_edge_envelope(samples: &mut [f32], attack_samples: usize, release_samples: usize) {
    let n = samples.len();
    let atk = attack_samples.min(n / 3);
    let rel = release_samples.min(n / 2);
    for (i, s) in samples.iter_mut().take(atk).enumerate() {
        *s *= i as f32 / atk.max(1) as f32;
    }
    for i in 0..rel {
        let idx = n - 1 - i;
        samples[idx] *= i as f32 / rel.max(1) as f32;
    }
}

/// Synthesize a seamless 4-second looping musical mood pad for `zone`.
pub fn synth_zone_music(zone: AudioZone) -> Vec<f32> {
    let profile = zone_profile(zone);
    let n = (LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let breathe_hz = profile.breathe_cycles / LOOP_SECS;

    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let lfo = 0.78 + 0.22 * (TAU * breathe_hz * t).sin();
        let mut sum = 0.0f32;

        for (k, &raw_hz) in profile.music_partials.iter().enumerate() {
            let hz = loop_quantized_hz(raw_hz, LOOP_SECS);
            let weight = 1.0 / (1.0 + 0.45 * k as f32);
            let detune_hz = loop_quantized_hz(raw_hz * 1.003, LOOP_SECS);
            sum += weight * 0.65 * (TAU * hz * t).sin();
            sum += weight * 0.35 * (TAU * detune_hz * t).sin();
        }

        // Gentle zone-specific motif chime accent inside the loop
        for (m, &note_hz) in profile.motif_notes.iter().enumerate() {
            let onset = 0.45 + m as f32 * 1.05;
            if t >= onset && t < onset + 1.1 {
                let dt = t - onset;
                let env = (dt * 18.0).min(1.0) * (-dt * 3.4).exp();
                let chime_gain = match zone {
                    AudioZone::Heartwood => 0.30, // warm amber-lamp chime
                    AudioZone::Sanctuary => 0.22, // sunlit courtyard bell
                    AudioZone::Threshold => 0.14, // muted metallic resonance
                    AudioZone::Depths => 0.10,    // distant cavern shimmer
                    AudioZone::TheWell => 0.26,   // shimmering prism harmonic
                    AudioZone::Taun => 0.12,      // clean telemetry shimmer
                    AudioZone::BroodSpire => 0.16, // taut psionic pulse
                    AudioZone::StalactiteCity => 0.20, // metallic echo ping
                };
                sum += chime_gain * env * (TAU * note_hz * dt).sin();
            }
        }

        // TAUN: luminous orbital-glass arpeggio, 8 steps per loop (0.5 s each).
        if zone == AudioZone::Taun {
            const ARP: [f32; 8] = [
                440.0, 554.25, 659.25, 880.0, 830.5, 659.25, 554.25, 493.75,
            ];
            let step_secs = LOOP_SECS / 8.0;
            let step = ((t / step_secs) as usize).min(7);
            let local = t - step as f32 * step_secs;
            // sin(pi * x) is zero at both step edges, so steps never click.
            let env = (std::f32::consts::PI * local / step_secs).sin();
            let hz = loop_quantized_hz(ARP[step], LOOP_SECS);
            sum += 0.34 * env * env * (TAU * hz * t).sin();
            sum += 0.10 * env * env * (TAU * loop_quantized_hz(ARP[step] * 2.0, LOOP_SECS) * t).sin();
        }

        out.push(sum * lfo);
    }

    normalize_peak(&mut out, TARGET_PEAK);
    out
}

/// Synthesize a seamless 4-second looping environmental ambience bed for `zone`.
pub fn synth_zone_ambience(zone: AudioZone) -> Vec<f32> {
    let profile = zone_profile(zone);
    let n = (LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let hub = matches!(
        zone,
        AudioZone::TheWell | AudioZone::Taun | AudioZone::BroodSpire | AudioZone::StalactiteCity
    );
    // Hub beds generate one extra fade span past the loop so the tail can be
    // closed onto the natural continuation of the loop start.
    let fade = SAMPLE_RATE as usize / 6;
    let total = if hub { n + fade } else { n };
    let mut rng = XorShift32(0xA341_316C ^ ((zone.index() as u32 + 1).wrapping_mul(0x9E37_79B9)));
    let mut out = Vec::with_capacity(total);
    let mut lp_a = 0.0f32;
    let mut lp_b = 0.0f32;

    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let white = rng.next_signed();
        lp_a += profile.noise_lp * (white - lp_a);
        lp_b += (profile.noise_lp * 0.35) * (lp_a - lp_b);

        let sample = match zone {
            AudioZone::Sanctuary => {
                // Gentle moat/fountain murmur + warm sunlit breeze swell
                let swell = 0.65 + 0.35 * (TAU * (1.0 / LOOP_SECS) * t).sin();
                let trickle = (lp_a - lp_b) * (0.7 + 0.3 * (TAU * (3.0 / LOOP_SECS) * t).sin());
                lp_b * 0.65 * swell + trickle * 0.75
            }
            AudioZone::Heartwood => {
                // Soft nocturnal forest wind through canopy + low resonant hum
                let canopy = 0.60 + 0.40 * (TAU * (1.0 / LOOP_SECS) * t + 0.8).sin();
                let wood_hum = 0.12 * (TAU * loop_quantized_hz(98.0, LOOP_SECS) * t).sin();
                lp_b * 0.85 * canopy + wood_hum
            }
            AudioZone::Threshold => {
                // Industrial pipe-air rush + steady 60 Hz / 120 Hz conduit hum
                let pipe_hum = 0.28 * (TAU * loop_quantized_hz(60.0, LOOP_SECS) * t).sin()
                    + 0.14 * (TAU * loop_quantized_hz(120.0, LOOP_SECS) * t).sin();
                let pulse = 0.85 + 0.15 * (TAU * (4.0 / LOOP_SECS) * t).sin();
                (lp_a - lp_b * 0.5) * 0.70 * pulse + pipe_hum
            }
            AudioZone::Depths => {
                // Deep subterranean cavern air + sparse echoing water drips
                let cavern = lp_b * 0.75;
                let mut drip = 0.0f32;
                for &(onset, hz) in &[(0.65f32, 1180.0f32), (2.35, 1420.0), (2.68, 1390.0)] {
                    if t >= onset && t < onset + 0.32 {
                        let dt = t - onset;
                        let glide = 1.0 + 0.18 * (dt / 0.32);
                        let env = (dt * 90.0).min(1.0) * (-dt * 16.0).exp();
                        let echo_scale = if onset > 2.5 { 0.45 } else { 0.90 };
                        drip += echo_scale * env * (TAU * hz * glide * dt).sin();
                    }
                }
                cavern + drip * 0.55
            }
            AudioZone::TheWell => {
                // Gentle prism water-basin resonance + soft warm air swell
                let swell = 0.70 + 0.30 * (TAU * (1.0 / LOOP_SECS) * t).sin();
                let basin = 0.20 * (TAU * loop_quantized_hz(174.5, LOOP_SECS) * t).sin()
                    + 0.10 * (TAU * loop_quantized_hz(349.0, LOOP_SECS) * t).sin()
                    + 0.05 * (TAU * loop_quantized_hz(523.25, LOOP_SECS) * t).sin();
                let ripple = 0.06 * (TAU * loop_quantized_hz(261.5, LOOP_SECS) * t).sin()
                    * (0.5 + 0.5 * (TAU * (3.0 / LOOP_SECS) * t).sin());
                basin * swell + ripple
            }
            AudioZone::Taun => {
                // Clean orbital telemetry shimmer: airy band + slow glass pulse
                let glass = 0.70 + 0.30 * (TAU * (2.0 / LOOP_SECS) * t).sin();
                let telemetry = 0.10 * (TAU * loop_quantized_hz(1320.0, LOOP_SECS) * t).sin()
                    * (0.5 + 0.5 * (TAU * (4.0 / LOOP_SECS) * t).sin())
                    + 0.06 * (TAU * loop_quantized_hz(1760.0, LOOP_SECS) * t).sin()
                        * (0.5 + 0.5 * (TAU * (2.0 / LOOP_SECS) * t + 1.3).sin());
                (lp_a - lp_b) * 0.55 * glass + telemetry
            }
            AudioZone::BroodSpire => {
                // Deep hull drone + taut rhythmic psionic pulse
                let hull = 0.40 * (TAU * loop_quantized_hz(41.25, LOOP_SECS) * t).sin()
                    + 0.20 * (TAU * loop_quantized_hz(82.5, LOOP_SECS) * t).sin();
                let beat = (TAU * (2.0 / LOOP_SECS) * t).sin();
                let pulse = 0.55 + 0.45 * beat * beat;
                hull * pulse + lp_b * 0.45
            }
            AudioZone::StalactiteCity => {
                // Steady machined conduit hum + cavernous metallic echo pings
                let conduit = 0.30 * (TAU * loop_quantized_hz(50.0, LOOP_SECS) * t).sin()
                    + 0.15 * (TAU * loop_quantized_hz(100.0, LOOP_SECS) * t).sin()
                    + 0.06 * (TAU * loop_quantized_hz(150.0, LOOP_SECS) * t).sin();
                let cavern = lp_b * 0.40;
                let mut echo = 0.0f32;
                for &(onset, hz) in &[(0.40f32, 932.25f32), (1.70, 1244.5), (2.90, 1108.75)] {
                    for (delay, scale) in [(0.0f32, 1.0f32), (0.18, 0.50), (0.36, 0.25)] {
                        let dt = t - onset - delay;
                        if (0.0..0.40).contains(&dt) {
                            let env = (dt * 120.0).min(1.0) * (-dt * 11.0).exp();
                            echo += scale * env * (TAU * hz * dt).sin();
                        }
                    }
                }
                conduit + cavern + echo * 0.30
            }
        };

        out.push(sample);
    }

    if hub {
        close_loop_to_continuation(&mut out, n, fade);
    } else {
        make_loop_seamless(&mut out, fade);
    }
    normalize_peak(&mut out, TARGET_PEAK);
    out
}

/// Close a hub ambience loop of `n` samples (generated with `fade` extra
/// samples past the loop end) so the loop point has no click: the first
/// `fade` samples blend from the continuation generated right after sample
/// `n - 1` into the loop body, so sample `n - 1` is followed by the sample
/// that naturally follows it, and by the end of the fade the head is the
/// unmodified loop body. Truncates to `n`.
fn close_loop_to_continuation(samples: &mut Vec<f32>, n: usize, fade: usize) {
    if fade < 2 || samples.len() < n + fade {
        samples.truncate(n);
        return;
    }
    let continuation = samples[n..n + fade].to_vec();
    for i in 0..fade {
        let w = 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / fade as f32).cos();
        let body = samples[i];
        samples[i] = continuation[i] * (1.0 - w) + body * w;
    }
    samples.truncate(n);
}

/// Synthesize a seamless 4-second Sanctuary sun-shower rain-shimmer overlay.
pub fn synth_rain_shimmer() -> Vec<f32> {
    let n = (LOOP_SECS * SAMPLE_RATE as f32) as usize;
    let mut rng = XorShift32(0x517C_C1B7);
    let mut out = Vec::with_capacity(n);
    let mut lp = 0.0f32;
    let mut hp_prev = 0.0f32;

    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let white = rng.next_signed();
        // Band-shaped patter: remove DC rumble, tame harsh hiss
        lp += 0.32 * (white - lp);
        let band = lp - 0.55 * hp_prev;
        hp_prev = lp;
        let shimmer = 0.80 + 0.20 * (TAU * (2.0 / LOOP_SECS) * t).sin();
        out.push(band * shimmer);
    }

    make_loop_seamless(&mut out, SAMPLE_RATE as usize / 6);
    normalize_peak(&mut out, TARGET_PEAK);
    out
}

/// Synthesize a deterministic one-shot gameplay or UI feedback cue.
pub fn synth_sfx(cue: AmbientSfxCue, zone: AudioZone) -> Vec<f32> {
    let secs = match cue {
        AmbientSfxCue::CombatStrike => 0.14,
        AmbientSfxCue::CombatKillBurst => 0.38,
        AmbientSfxCue::FootstepSoft => 0.09,
        AmbientSfxCue::GatherChime => 0.28,
        AmbientSfxCue::QuestLevelChime => 0.52,
        AmbientSfxCue::UiToggle => 0.08,
    };
    let n = (secs * SAMPLE_RATE as f32) as usize;
    let seed = 0xD1B5_4A35u32
        ^ ((cue.index() as u32 + 1).wrapping_mul(0x9E37_79B9))
        ^ ((zone.index() as u32 + 1).wrapping_mul(0x85EB_CA6B));
    let mut rng = XorShift32(seed);
    let mut lp = 0.0f32;
    let mut out = Vec::with_capacity(n);

    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let white = rng.next_signed();
        let sample = match cue {
            AmbientSfxCue::CombatStrike => {
                lp += 0.38 * (white - lp);
                let env = (-t * 28.0).exp();
                let pitch = 195.0 * (1.0 - 0.45 * (t / secs));
                env * (0.55 * (TAU * pitch * t).sin() + 0.45 * lp)
            }
            AmbientSfxCue::CombatKillBurst => {
                let env = (-t * 6.5).exp();
                let chord = 0.45 * (TAU * 220.0 * t).sin()
                    + 0.35 * (TAU * 330.0 * t).sin()
                    + 0.30 * (TAU * 440.0 * t).sin();
                env * chord
            }
            AmbientSfxCue::FootstepSoft => {
                let (lp_alpha, body_hz) = match zone {
                    AudioZone::Sanctuary => (0.28, 160.0), // courtyard stone
                    AudioZone::Heartwood => (0.14, 110.0), // soft forest floor
                    AudioZone::Threshold => (0.42, 240.0), // metallic grate
                    AudioZone::Depths => (0.22, 130.0),    // damp cavern stone
                    AudioZone::TheWell => (0.26, 175.0),   // polished prism plaza
                    AudioZone::Taun => (0.46, 260.0),      // orbital glass deck
                    AudioZone::BroodSpire => (0.18, 90.0), // heavy hull plate
                    AudioZone::StalactiteCity => (0.40, 220.0), // machined metal floor
                };
                lp += lp_alpha * (white - lp);
                let env = (-t * 36.0).exp();
                env * (0.72 * lp + 0.28 * (TAU * body_hz * t).sin())
            }
            AmbientSfxCue::GatherChime => {
                let env = (-t * 9.5).exp();
                env * (0.60 * (TAU * 659.25 * t).sin() + 0.40 * (TAU * 987.77 * t).sin())
            }
            AmbientSfxCue::QuestLevelChime => {
                // Ascending 3-note warm resonance arpeggio
                let (hz, local_t) = if t < 0.14 {
                    (523.25, t)
                } else if t < 0.28 {
                    (659.25, t - 0.14)
                } else {
                    (783.99, t - 0.28)
                };
                let env = (-local_t * 6.0).exp();
                env * (0.70 * (TAU * hz * local_t).sin() + 0.30 * (TAU * hz * 2.0 * local_t).sin())
            }
            AmbientSfxCue::UiToggle => {
                let env = (-t * 42.0).exp();
                env * (TAU * 740.0 * t).sin()
            }
        };
        out.push(sample);
    }

    apply_edge_envelope(&mut out, 48, 160);
    normalize_peak(&mut out, TARGET_PEAK);
    out
}

// ---------- Player Audio Mix Controls & Comfort ----------

/// Player-configurable mix controls for the procedural audio system.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct AudioMixSettings {
    pub master: f32,
    pub music: f32,
    pub ambience: f32,
    pub sfx: f32,
    pub muted: bool,
    pub reduced_motion_calm: bool,
}

impl Default for AudioMixSettings {
    fn default() -> Self {
        Self {
            master: 0.85,
            music: 0.65,
            ambience: 0.75,
            sfx: 0.80,
            muted: false,
            reduced_motion_calm: false,
        }
    }
}

#[inline]
fn clean_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl AudioMixSettings {
    /// Toggle local mute state.
    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    /// Effective master gain in `[0.0, 1.0]`, honoring external mute sources.
    pub fn effective_master(
        &self,
        external_mute: Option<&MasterMuteGain>,
        settings_mute: bool,
    ) -> f32 {
        if self.muted || settings_mute {
            return 0.0;
        }
        let ext = match external_mute {
            Some(m) if m.muted => return 0.0,
            Some(m) => clean_unit(m.gain),
            None => 1.0,
        };
        clean_unit(self.master * ext)
    }

    /// Effective music bus gain in `[0.0, 1.0]`.
    pub fn effective_music_gain(
        &self,
        external_mute: Option<&MasterMuteGain>,
        settings_mute: bool,
    ) -> f32 {
        clean_unit(self.effective_master(external_mute, settings_mute) * clean_unit(self.music))
    }

    /// Effective ambience bus gain in `[0.0, 1.0]`.
    pub fn effective_ambience_gain(
        &self,
        external_mute: Option<&MasterMuteGain>,
        settings_mute: bool,
    ) -> f32 {
        clean_unit(self.effective_master(external_mute, settings_mute) * clean_unit(self.ambience))
    }

    /// Effective SFX bus gain in `[0.0, 1.0]`.
    pub fn effective_sfx_gain(
        &self,
        external_mute: Option<&MasterMuteGain>,
        settings_mute: bool,
    ) -> f32 {
        clean_unit(self.effective_master(external_mute, settings_mute) * clean_unit(self.sfx))
    }
}

/// Comfort graphics preset scaling for background loops.
pub const fn comfort_bed_scale(preset: GraphicsPreset) -> f32 {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => COMFORT_LOW_BED_SCALE,
        GraphicsPreset::Medium | GraphicsPreset::High | GraphicsPreset::Ultra => 1.0,
    }
}

/// Subtle musical mood multiplier driven by Sanctuary `AtmosPhase`.
pub fn mood_music_multiplier(mood: f32) -> f32 {
    match phase_for_mood(mood) {
        AtmosPhase::RadiantDay => 1.00,
        AtmosPhase::GoldenHour => 0.94,
        AtmosPhase::TwilightGlow => 0.86,
    }
}

/// Target rain-shimmer overlay weight `[0.0, 1.0]` for Sanctuary weather.
pub fn weather_rain_target(zone: AudioZone, weather: WeatherState, intensity: f32) -> f32 {
    if zone != AudioZone::Sanctuary {
        return 0.0;
    }
    let clamped = clean_unit(intensity);
    match weather {
        WeatherState::ClearBreeze => 0.0,
        WeatherState::PetalDrift => 0.12 * clamped,
        WeatherState::SunShower => 0.85 * clamped,
    }
}

// ---------- Smooth Zone Crossfader & Soundscape State ----------

/// Live soundscape mixer state (always updated, even in headless CI).
#[derive(Resource, Debug, Clone)]
pub struct ZoneSoundscapeState {
    pub active_zone: AudioZone,
    /// Per-zone crossfade weights in `[0.0, 1.0]`.
    pub weights: [f32; ZONE_COUNT],
    /// Smoothed Sanctuary rain-shimmer layer weight in `[0.0, 1.0]`.
    pub rain_weight: f32,
    /// Last computed final playback gains per zone music bed.
    pub music_gains: [f32; ZONE_COUNT],
    /// Last computed final playback gains per zone ambience bed.
    pub ambience_gains: [f32; ZONE_COUNT],
    /// Last computed final playback gain for Sanctuary rain-shimmer bed.
    pub rain_gain: f32,
    /// Last computed Sanctuary mood multiplier.
    pub mood_multiplier: f32,
    /// Last computed comfort preset scale.
    pub comfort_scale: f32,
}

impl Default for ZoneSoundscapeState {
    fn default() -> Self {
        Self {
            active_zone: AudioZone::Sanctuary,
            weights: {
                let mut w = [0.0; ZONE_COUNT];
                w[0] = 1.0;
                w
            },
            rain_weight: 0.0,
            music_gains: [0.0; ZONE_COUNT],
            ambience_gains: [0.0; ZONE_COUNT],
            rain_gain: 0.0,
            mood_multiplier: 1.0,
            comfort_scale: 1.0,
        }
    }
}

/// Advance per-zone crossfade weights smoothly toward `target`.
///
/// Guarantees every weight remains finite and in `[0.0, 1.0]`, and total weight
/// stays bounded `<= 1.0` (zero pops, zero NaN/Inf).
pub fn step_crossfade(weights: &mut [f32; ZONE_COUNT], target: AudioZone, dt: f32, fade_secs: f32) {
    let safe_dt = if dt.is_finite() {
        dt.clamp(0.0, 0.25)
    } else {
        0.0
    };
    let rate = if fade_secs.is_finite() && fade_secs > 0.05 {
        safe_dt / fade_secs
    } else {
        1.0
    };
    let target_idx = target.index();
    for (i, w) in weights.iter_mut().enumerate() {
        let cur = clean_unit(*w);
        let goal = if i == target_idx { 1.0 } else { 0.0 };
        *w = if cur < goal {
            (cur + rate).min(goal)
        } else {
            (cur - rate).max(goal)
        };
    }
    let sum: f32 = weights.iter().sum();
    if sum > 1.0 {
        for w in weights.iter_mut() {
            *w = (*w / sum).clamp(0.0, 1.0);
        }
    }
}

/// Smoothly ramp a scalar layer weight in `[0.0, 1.0]` toward `target`.
pub fn step_scalar_ramp(current: f32, target: f32, dt: f32, ramp_secs: f32) -> f32 {
    let cur = clean_unit(current);
    let goal = clean_unit(target);
    let safe_dt = if dt.is_finite() {
        dt.clamp(0.0, 0.25)
    } else {
        0.0
    };
    let step = if ramp_secs.is_finite() && ramp_secs > 0.05 {
        safe_dt / ramp_secs
    } else {
        1.0
    };
    if cur < goal {
        (cur + step).min(goal)
    } else {
        (cur - step).max(goal)
    }
}

// ---------- Event-Driven SFX Cooldown, Polyphony & Edge Detection ----------

/// Cooldown & polyphony tracker for procedural gameplay/UI SFX.
#[derive(Resource, Debug, Default)]
pub struct AmbientSfxState {
    last_played: [Option<f32>; 6],
    recent_timestamps: Vec<f32>,
    pub triggered_log: Vec<(AmbientSfxCue, AudioZone)>,
    prev_snapshot: Option<SfxWorldSnapshot>,
    footstep_acc: f32,
}

impl AmbientSfxState {
    /// Admit a cue if off cooldown and within `MAX_POLYPHONY` in the recent window.
    pub fn admit(&mut self, cue: AmbientSfxCue, now: f32) -> bool {
        if !now.is_finite() {
            return false;
        }
        let idx = cue.index();
        if let Some(prev) = self.last_played[idx] {
            if now - prev < cue.cooldown() - 1e-4 {
                return false;
            }
        }
        self.recent_timestamps
            .retain(|&ts| now - ts < POLYPHONY_WINDOW_SECS);
        if self.recent_timestamps.len() >= MAX_POLYPHONY {
            return false;
        }
        self.last_played[idx] = Some(now);
        self.recent_timestamps.push(now);
        true
    }
}

/// Pure footstep cadence accumulator synced with player ground movement.
pub fn step_footstep_cadence(
    acc: f32,
    speed_xz: f32,
    grounded: bool,
    mounted: bool,
    dt: f32,
) -> (f32, bool) {
    let safe_dt = if dt.is_finite() {
        dt.clamp(0.0, 0.25)
    } else {
        0.0
    };
    if !grounded || mounted || !speed_xz.is_finite() || speed_xz <= STRIDE_SPEED {
        return (
            clean_unit(acc / FOOTSTEP_STRIDE_METRES) * FOOTSTEP_STRIDE_METRES,
            false,
        );
    }
    let next = acc.max(0.0) + speed_xz * safe_dt;
    if next >= FOOTSTEP_STRIDE_METRES {
        (next - FOOTSTEP_STRIDE_METRES, true)
    } else {
        (next, false)
    }
}

/// Snapshot of observable client resources used to detect SFX trigger edges.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SfxWorldSnapshot {
    pub strikes: u32,
    pub prowler_taken: u32,
    pub sentry_taken: u32,
    pub prowler_down: bool,
    pub sentry_down: bool,
    pub gather_total: u32,
    pub quest_phase: Option<QuestPhase>,
    pub quest_completed: usize,
    pub level_ups: u32,
    pub inventory_open: bool,
    pub muted: bool,
}

/// Pure edge detection between consecutive world snapshots.
pub fn detect_sfx_edges(prev: &SfxWorldSnapshot, next: &SfxWorldSnapshot) -> Vec<AmbientSfxCue> {
    let mut cues = Vec::new();
    let hit_landed = next.strikes != prev.strikes
        && (next.prowler_taken > prev.prowler_taken || next.sentry_taken > prev.sentry_taken);
    if hit_landed {
        cues.push(AmbientSfxCue::CombatStrike);
    }
    if (next.prowler_down && !prev.prowler_down) || (next.sentry_down && !prev.sentry_down) {
        cues.push(AmbientSfxCue::CombatKillBurst);
    }
    if next.gather_total > prev.gather_total {
        cues.push(AmbientSfxCue::GatherChime);
    }
    let quest_advanced = next.quest_completed > prev.quest_completed
        || (prev.quest_phase == Some(QuestPhase::Available)
            && next.quest_phase == Some(QuestPhase::Active));
    if quest_advanced || next.level_ups > prev.level_ups {
        cues.push(AmbientSfxCue::QuestLevelChime);
    }
    if next.inventory_open != prev.inventory_open || next.muted != prev.muted {
        cues.push(AmbientSfxCue::UiToggle);
    }
    cues
}

// ---------- In-Memory Audio Bank & Looping Sink Markers ----------

#[derive(Resource, Default)]
struct AudioBank {
    music: [Option<Handle<PcmAudioAsset>>; ZONE_COUNT],
    ambience: [Option<Handle<PcmAudioAsset>>; ZONE_COUNT],
    rain_shimmer: Option<Handle<PcmAudioAsset>>,
    sfx: [[Option<Handle<PcmAudioAsset>>; ZONE_COUNT]; 6],
}

#[derive(Component)]
struct ZoneMusicBed(AudioZone);

#[derive(Component)]
struct ZoneAmbienceBed(AudioZone);

#[derive(Component)]
struct SanctuaryRainBed;

fn build_audio_bank(mut bank: ResMut<AudioBank>, mut assets: ResMut<Assets<PcmAudioAsset>>) {
    for zone in ALL_ZONES {
        let i = zone.index();
        bank.music[i] = Some(assets.add(PcmAudioAsset {
            samples: synth_zone_music(zone),
        }));
        bank.ambience[i] = Some(assets.add(PcmAudioAsset {
            samples: synth_zone_ambience(zone),
        }));
        for cue in ALL_SFX_CUES {
            bank.sfx[cue.index()][i] = Some(assets.add(PcmAudioAsset {
                samples: synth_sfx(cue, zone),
            }));
        }
    }
    bank.rain_shimmer = Some(assets.add(PcmAudioAsset {
        samples: synth_rain_shimmer(),
    }));
}

fn sync_mix_and_mute_toggle(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    feedback: Option<Res<LocalFeedbackFeel>>,
    mut mix: ResMut<AudioMixSettings>,
) {
    if let Some(fb) = feedback {
        mix.reduced_motion_calm = fb.camera_punch_scale <= 0.0;
    }
    if let Some(kb) = keys {
        if kb.just_pressed(KeyCode::AudioVolumeMute) {
            mix.toggle_mute();
        }
    }
}

#[derive(SystemParam)]
struct SoundscapeInputs<'w> {
    time: Res<'w, Time>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
    travel: Option<Res<'w, HexTravelState>>,
    weather: Option<Res<'w, WeatherControl>>,
    atmos: Option<Res<'w, AtmosState>>,
    feel: Option<Res<'w, LocalMeshLodFeel>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    mute: Option<Res<'w, MasterMuteGain>>,
    door: Option<Res<'w, LaunchDoor>>,
    mix: Res<'w, AudioMixSettings>,
    bank: Res<'w, AudioBank>,
    state: ResMut<'w, ZoneSoundscapeState>,
}

type MusicSinkRow<'w> = (Entity, &'w ZoneMusicBed, Option<&'w mut AudioSink>);
type AmbienceSinkRow<'w> = (Entity, &'w ZoneAmbienceBed, Option<&'w mut AudioSink>);
type RainSinkRow<'w> = (Entity, Option<&'w mut AudioSink>);
type MusicSinkFilter = (Without<ZoneAmbienceBed>, Without<SanctuaryRainBed>);
type AmbienceSinkFilter = (Without<ZoneMusicBed>, Without<SanctuaryRainBed>);
type RainSinkFilter = (
    With<SanctuaryRainBed>,
    Without<ZoneMusicBed>,
    Without<ZoneAmbienceBed>,
);

#[derive(SystemParam)]
struct SoundscapeSinks<'w, 's> {
    music: Query<'w, 's, MusicSinkRow<'static>, MusicSinkFilter>,
    ambience: Query<'w, 's, AmbienceSinkRow<'static>, AmbienceSinkFilter>,
    rain: Query<'w, 's, RainSinkRow<'static>, RainSinkFilter>,
}

fn update_zone_soundscape(
    mut commands: Commands,
    mut inp: SoundscapeInputs,
    mut sinks: SoundscapeSinks,
) {
    let dt = inp.time.delta_secs();
    let realm_id = inp.realm.as_deref().and_then(|r| r.current);
    let place = inp.travel.as_deref().map(|t| t.current);
    let zone = zone_from_world(realm_id, place);
    inp.state.active_zone = zone;

    let fade_secs = if inp.mix.reduced_motion_calm {
        CALM_CROSSFADE_SECS
    } else {
        CROSSFADE_SECS
    };
    step_crossfade(&mut inp.state.weights, zone, dt, fade_secs);

    let (w_state, w_intensity) = inp
        .weather
        .as_deref()
        .map_or((WeatherState::ClearBreeze, 1.0), |w| (w.state, w.intensity));
    let rain_target = weather_rain_target(zone, w_state, w_intensity);
    inp.state.rain_weight = step_scalar_ramp(inp.state.rain_weight, rain_target, dt, fade_secs);

    let mood_mult = if zone == AudioZone::Sanctuary {
        inp.atmos
            .as_deref()
            .map_or(1.0, |a| mood_music_multiplier(a.mood))
    } else {
        1.0
    };
    inp.state.mood_multiplier = mood_mult;

    let preset = inp
        .feel
        .as_deref()
        .map(|f| f.preset)
        .or_else(|| inp.settings.as_deref().map(|s| s.inner.graphics_preset))
        .unwrap_or(GraphicsPreset::Medium);
    let comfort = comfort_bed_scale(preset);
    inp.state.comfort_scale = comfort;

    let settings_mute = inp.settings.as_deref().is_some_and(|s| s.inner.mute);
    let music_bus = inp
        .mix
        .effective_music_gain(inp.mute.as_deref(), settings_mute);
    let ambience_bus = inp
        .mix
        .effective_ambience_gain(inp.mute.as_deref(), settings_mute);

    for z in ALL_ZONES {
        let i = z.index();
        let prof = zone_profile(z);
        let w = inp.state.weights[i];
        let z_mood = if z == AudioZone::Sanctuary {
            mood_mult
        } else {
            1.0
        };
        inp.state.music_gains[i] = clean_unit(
            w * prof.music_base * z_mood * comfort * music_bus * BASE_MUSIC_PLAYBACK_GAIN,
        );
        inp.state.ambience_gains[i] = clean_unit(
            w * prof.ambience_base * comfort * ambience_bus * BASE_AMBIENCE_PLAYBACK_GAIN,
        );
    }
    inp.state.rain_gain =
        clean_unit(inp.state.rain_weight * comfort * ambience_bus * BASE_RAIN_PLAYBACK_GAIN);

    // Headless / no-audio-device safety: never spawn or drive sinks when unsafe or outside yard.
    let in_yard = inp.door.as_deref().is_none_or(|d| *d == LaunchDoor::InYard);
    if !audio_output_safe() || !in_yard {
        for (entity, _, sink) in &mut sinks.music {
            if let Some(mut s) = sink {
                s.set_volume(Volume::Linear(0.0));
                s.pause();
            }
            commands.entity(entity).despawn();
        }
        for (entity, _, sink) in &mut sinks.ambience {
            if let Some(mut s) = sink {
                s.set_volume(Volume::Linear(0.0));
                s.pause();
            }
            commands.entity(entity).despawn();
        }
        for (entity, sink) in &mut sinks.rain {
            if let Some(mut s) = sink {
                s.set_volume(Volume::Linear(0.0));
                s.pause();
            }
            commands.entity(entity).despawn();
        }
        return;
    }

    // Spawn missing music/ambience loop entities for each zone, or update their sink volumes.
    let mut music_present = [false; ZONE_COUNT];
    for (_, tag, sink) in &mut sinks.music {
        let i = tag.0.index();
        music_present[i] = true;
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(inp.state.music_gains[i]));
        }
    }
    for z in ALL_ZONES {
        let i = z.index();
        if !music_present[i] {
            if let Some(handle) = inp.bank.music[i].as_ref() {
                commands.spawn((
                    AudioPlayer::<PcmAudioAsset>(handle.clone()),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(inp.state.music_gains[i])),
                    ZoneMusicBed(z),
                ));
            }
        }
    }

    let mut amb_present = [false; ZONE_COUNT];
    for (_, tag, sink) in &mut sinks.ambience {
        let i = tag.0.index();
        amb_present[i] = true;
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(inp.state.ambience_gains[i]));
        }
    }
    for z in ALL_ZONES {
        let i = z.index();
        if !amb_present[i] {
            if let Some(handle) = inp.bank.ambience[i].as_ref() {
                commands.spawn((
                    AudioPlayer::<PcmAudioAsset>(handle.clone()),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(inp.state.ambience_gains[i])),
                    ZoneAmbienceBed(z),
                ));
            }
        }
    }

    let mut rain_present = false;
    for (_, sink) in &mut sinks.rain {
        rain_present = true;
        if let Some(mut s) = sink {
            s.set_volume(Volume::Linear(inp.state.rain_gain));
        }
    }
    if !rain_present {
        if let Some(handle) = inp.bank.rain_shimmer.as_ref() {
            commands.spawn((
                AudioPlayer::<PcmAudioAsset>(handle.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(inp.state.rain_gain)),
                SanctuaryRainBed,
            ));
        }
    }
}

#[derive(SystemParam)]
struct SfxWatchInputs<'w> {
    time: Res<'w, Time>,
    combat: Option<Res<'w, CombatState>>,
    sentry: Option<Res<'w, DroidState>>,
    presence: Option<Res<'w, SoftPresence>>,
    bond: Option<Res<'w, CompanionBond>>,
    mats: Option<Res<'w, Materials>>,
    rbe: Option<Res<'w, SoftRbePool>>,
    quests: Option<Res<'w, StartingQuestState>>,
    ups: Option<Res<'w, LevelUpCount>>,
    inv: Option<Res<'w, HumanInventory>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    mute: Option<Res<'w, MasterMuteGain>>,
    mix: Res<'w, AudioMixSettings>,
    soundscape: Res<'w, ZoneSoundscapeState>,
    bank: Res<'w, AudioBank>,
    sfx_state: ResMut<'w, AmbientSfxState>,
}

fn watch_and_play_ambient_sfx(mut commands: Commands, mut inp: SfxWatchInputs) {
    let mats = inp.mats.as_deref().copied().unwrap_or_default();
    let rbe_total = inp
        .rbe
        .as_deref()
        .map_or(0, |r| r.harvests.saturating_add(r.tends));
    let snap = SfxWorldSnapshot {
        strikes: inp.combat.as_deref().map_or(0, |c| c.strikes),
        prowler_taken: inp.combat.as_deref().map_or(0, |c| c.predator_taken),
        sentry_taken: inp.sentry.as_deref().map_or(0, |d| d.taken),
        prowler_down: inp
            .combat
            .as_deref()
            .is_some_and(|c| c.predator_taken >= FOE_HEALTH),
        sentry_down: inp.sentry.as_deref().is_some_and(|d| d.taken >= FOE_HEALTH),
        gather_total: mats.ore.saturating_add(mats.hide).saturating_add(rbe_total),
        quest_phase: inp.quests.as_deref().map(|q| q.phase),
        quest_completed: inp.quests.as_deref().map_or(0, |q| q.completed_ids.len()),
        level_ups: inp.ups.as_deref().map_or(0, |u| u.0),
        inventory_open: inp.inv.as_deref().is_some_and(|i| i.open),
        muted: inp.mix.muted,
    };

    let Some(prev) = inp.sfx_state.prev_snapshot.replace(snap.clone()) else {
        return;
    };

    let now = inp.time.elapsed_secs();
    let dt = inp.time.delta_secs();
    let mut cues = detect_sfx_edges(&prev, &snap);

    if let Some(p) = inp.presence.as_deref() {
        let speed_xz = Vec2::new(p.velocity.x, p.velocity.z).length();
        let mounted = inp.bond.as_deref().is_some_and(|b| b.mounted);
        let (next_acc, due) = step_footstep_cadence(
            inp.sfx_state.footstep_acc,
            speed_xz,
            p.grounded,
            mounted,
            dt,
        );
        inp.sfx_state.footstep_acc = next_acc;
        if due {
            cues.push(AmbientSfxCue::FootstepSoft);
        }
    }

    let zone = inp.soundscape.active_zone;
    let settings_mute = inp.settings.as_deref().is_some_and(|s| s.inner.mute);
    let sfx_gain = inp
        .mix
        .effective_sfx_gain(inp.mute.as_deref(), settings_mute)
        * BASE_SFX_PLAYBACK_GAIN;

    for cue in cues {
        if !inp.sfx_state.admit(cue, now) {
            continue;
        }
        inp.sfx_state.triggered_log.push((cue, zone));
        if audio_output_safe() && sfx_gain > 0.0 {
            if let Some(handle) = inp.bank.sfx[cue.index()][zone.index()].as_ref() {
                commands.spawn((
                    AudioPlayer::<PcmAudioAsset>(handle.clone()),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(sfx_gain)),
                ));
            }
        }
    }

    if inp.sfx_state.triggered_log.len() > 64 {
        inp.sfx_state.triggered_log.drain(..32);
    }
}

/// Bevy plugin for Merge 81 (`AUDIO-AMBIENCE-MUSIC-1`).
pub struct AudioAmbienceMusicPlugin;

impl Plugin for AudioAmbienceMusicPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<PcmAudioAsset>()
            .init_resource::<AudioMixSettings>()
            .init_resource::<ZoneSoundscapeState>()
            .init_resource::<AmbientSfxState>()
            .init_resource::<AudioBank>();

        // Register custom PCM decoder only when AudioPlugin is live (main.rs omits it when headless).
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_audio_source::<PcmAudioAsset>();
        }

        app.add_systems(Startup, build_audio_bank).add_systems(
            Update,
            (
                sync_mix_and_mute_toggle,
                update_zone_soundscape,
                watch_and_play_ambient_sfx,
            )
                .chain(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waveform_stats(samples: &[f32]) -> (f32, f32) {
        let mut peak = 0.0f32;
        let mut sq_sum = 0.0f64;
        for &s in samples {
            assert!(s.is_finite(), "sample must be finite, got {s}");
            peak = peak.max(s.abs());
            sq_sum += (s as f64) * (s as f64);
        }
        let rms = (sq_sum / samples.len().max(1) as f64).sqrt() as f32;
        (peak, rms)
    }

    fn mean_abs_diff(a: &[f32], b: &[f32]) -> f32 {
        assert_eq!(a.len(), b.len());
        let sum: f64 = a
            .iter()
            .zip(b.iter())
            .map(|(&x, &y)| (x - y).abs() as f64)
            .sum();
        (sum / a.len().max(1) as f64) as f32
    }

    #[test]
    fn aam1_every_zone_profile_distinct_finite_non_silent_non_clipping() {
        let expected_len = (LOOP_SECS * SAMPLE_RATE as f32) as usize;
        let mut music_beds = Vec::new();
        let mut amb_beds = Vec::new();

        for zone in ALL_ZONES {
            let music = synth_zone_music(zone);
            let amb = synth_zone_ambience(zone);
            assert_eq!(music.len(), expected_len);
            assert_eq!(amb.len(), expected_len);

            let (m_peak, m_rms) = waveform_stats(&music);
            let (a_peak, a_rms) = waveform_stats(&amb);
            assert!(
                m_peak > 0.1 && m_peak <= MAX_PEAK,
                "{zone:?} music peak={m_peak}"
            );
            assert!(m_rms > 0.05, "{zone:?} music rms={m_rms}");
            assert!(
                a_peak > 0.1 && a_peak <= MAX_PEAK,
                "{zone:?} amb peak={a_peak}"
            );
            assert!(a_rms > 0.02, "{zone:?} amb rms={a_rms}");

            music_beds.push((zone, music));
            amb_beds.push((zone, amb));
        }

        // Verify every pair of zones produces audibly distinct music & ambience waveforms.
        for i in 0..ALL_ZONES.len() {
            for j in (i + 1)..ALL_ZONES.len() {
                let m_diff = mean_abs_diff(&music_beds[i].1, &music_beds[j].1);
                let a_diff = mean_abs_diff(&amb_beds[i].1, &amb_beds[j].1);
                assert!(
                    m_diff > 0.05,
                    "music beds for {:?} and {:?} too similar: {m_diff}",
                    music_beds[i].0,
                    music_beds[j].0
                );
                assert!(
                    a_diff > 0.05,
                    "ambience beds for {:?} and {:?} too similar: {a_diff}",
                    amb_beds[i].0,
                    amb_beds[j].0
                );
            }
        }
    }

    #[test]
    fn aam1_rain_shimmer_and_all_sfx_cues_finite_and_bounded() {
        let rain = synth_rain_shimmer();
        let (r_peak, r_rms) = waveform_stats(&rain);
        assert!(r_peak > 0.1 && r_peak <= MAX_PEAK);
        assert!(r_rms > 0.04);

        for cue in ALL_SFX_CUES {
            for zone in ALL_ZONES {
                let clip = synth_sfx(cue, zone);
                assert!(!clip.is_empty());
                let (peak, rms) = waveform_stats(&clip);
                assert!(
                    peak > 0.1 && peak <= MAX_PEAK,
                    "{cue:?}/{zone:?} peak={peak}"
                );
                assert!(rms > 0.01, "{cue:?}/{zone:?} rms={rms}");
                // Smooth attack/release ends stay near zero (no click at boundaries).
                assert!(clip[0].abs() < 0.02, "{cue:?} click at start");
                assert!(clip[clip.len() - 1].abs() < 0.02, "{cue:?} click at end");
            }
        }
    }

    #[test]
    fn aam1_zone_resolution_maps_all_realms_and_places() {
        assert_eq!(zone_from_world(None, None), AudioZone::Sanctuary);
        assert_eq!(zone_from_world(Some(0), None), AudioZone::Sanctuary);
        assert_eq!(zone_from_world(Some(1), None), AudioZone::Threshold);
        assert_eq!(zone_from_world(Some(4), None), AudioZone::Threshold);
        assert_eq!(zone_from_world(Some(2), None), AudioZone::Heartwood);
        assert_eq!(zone_from_world(Some(3), None), AudioZone::Depths);
        // HexTravel fallback when realm mirror is None.
        assert_eq!(
            zone_from_world(None, Some(PlaceId::Heartwood)),
            AudioZone::Heartwood
        );
        assert_eq!(
            zone_from_world(None, Some(PlaceId::Depths)),
            AudioZone::Depths
        );
        assert_eq!(
            zone_from_world(None, Some(PlaceId::Sanctuary)),
            AudioZone::Sanctuary
        );
    }

    #[test]
    fn aam1_smooth_crossfade_across_all_zone_transitions() {
        let mut weights = [0.0; ZONE_COUNT];
        weights[0] = 1.0;
        let sequence = [
            AudioZone::Heartwood,
            AudioZone::Threshold,
            AudioZone::Depths,
            AudioZone::Sanctuary,
        ];
        for target in sequence {
            let mut prev = weights;
            for _ in 0..80 {
                step_crossfade(&mut weights, target, 0.05, CROSSFADE_SECS);
                let sum: f32 = weights.iter().sum();
                assert!(sum <= 1.0001, "crossfade sum overflow: {sum}");
                for (k, &w) in weights.iter().enumerate() {
                    assert!(w.is_finite() && (0.0..=1.0).contains(&w));
                    // Per-step jump stays smooth (no abrupt click).
                    assert!((w - prev[k]).abs() <= 0.05, "abrupt jump on channel {k}");
                }
                prev = weights;
            }
            assert!(
                weights[target.index()] > 0.99,
                "did not converge to {target:?}"
            );
            for z in ALL_ZONES {
                if z != target {
                    assert!(weights[z.index()] < 0.01, "residual weight on {z:?}");
                }
            }
        }
    }

    #[test]
    fn aam1_weather_coupled_sanctuary_rain_bed_and_zone_isolation() {
        let clear = weather_rain_target(AudioZone::Sanctuary, WeatherState::ClearBreeze, 1.0);
        let petal = weather_rain_target(AudioZone::Sanctuary, WeatherState::PetalDrift, 1.0);
        let shower = weather_rain_target(AudioZone::Sanctuary, WeatherState::SunShower, 1.0);
        assert_eq!(clear, 0.0);
        assert!(petal > clear && petal < shower);
        assert!(shower > 0.75 && shower <= 1.0);

        // Non-Sanctuary zones never play Sanctuary rain overlay.
        for zone in [
            AudioZone::Heartwood,
            AudioZone::Threshold,
            AudioZone::Depths,
        ] {
            assert_eq!(weather_rain_target(zone, WeatherState::SunShower, 1.0), 0.0);
        }
    }

    #[test]
    fn aam1_atmos_mood_and_comfort_preset_modulation() {
        let day = mood_music_multiplier(0.0);
        let golden = mood_music_multiplier(1.0);
        let twilight = mood_music_multiplier(2.0);
        assert!(day > golden && golden > twilight && twilight > 0.5);

        assert!(comfort_bed_scale(GraphicsPreset::Low) < comfort_bed_scale(GraphicsPreset::Medium));
        assert_eq!(comfort_bed_scale(GraphicsPreset::Medium), 1.0);
        assert_eq!(comfort_bed_scale(GraphicsPreset::Ultra), 1.0);
    }

    #[test]
    fn aam1_mix_settings_clamping_nan_safety_and_mute_math() {
        let mut mix = AudioMixSettings::default();
        let unmuted = MasterMuteGain {
            gain: 1.0,
            muted: false,
        };
        let muted = MasterMuteGain {
            gain: 1.0,
            muted: true,
        };

        assert!(mix.effective_music_gain(Some(&unmuted), false) > 0.4);
        assert!(mix.effective_ambience_gain(Some(&unmuted), false) > 0.4);
        assert!(mix.effective_sfx_gain(Some(&unmuted), false) > 0.4);

        // External mute or settings mute zeros every bus.
        assert_eq!(mix.effective_music_gain(Some(&muted), false), 0.0);
        assert_eq!(mix.effective_ambience_gain(Some(&unmuted), true), 0.0);
        assert_eq!(mix.effective_sfx_gain(Some(&muted), true), 0.0);

        // Local toggle_mute zeros and restores cleanly.
        mix.toggle_mute();
        assert_eq!(mix.effective_master(Some(&unmuted), false), 0.0);
        mix.toggle_mute();
        assert!(mix.effective_master(Some(&unmuted), false) > 0.8);

        // NaN / Inf / out-of-range values clamp safely.
        mix.master = f32::NAN;
        assert_eq!(mix.effective_master(Some(&unmuted), false), 0.0);
        mix.master = 5.0;
        mix.music = f32::INFINITY;
        assert_eq!(mix.effective_master(Some(&unmuted), false), 1.0);
        assert_eq!(mix.effective_music_gain(Some(&unmuted), false), 0.0);
    }

    #[test]
    fn aam1_sfx_event_edges_cooldown_and_polyphony_cap() {
        let base = SfxWorldSnapshot {
            quest_phase: Some(QuestPhase::Available),
            ..Default::default()
        };
        let next = SfxWorldSnapshot {
            strikes: 1,
            prowler_taken: 8,
            prowler_down: true,
            gather_total: 1,
            quest_phase: Some(QuestPhase::Active),
            level_ups: 1,
            inventory_open: true,
            ..base.clone()
        };
        let cues = detect_sfx_edges(&base, &next);
        assert!(cues.contains(&AmbientSfxCue::CombatStrike));
        assert!(cues.contains(&AmbientSfxCue::CombatKillBurst));
        assert!(cues.contains(&AmbientSfxCue::GatherChime));
        assert!(cues.contains(&AmbientSfxCue::QuestLevelChime));
        assert!(cues.contains(&AmbientSfxCue::UiToggle));

        // Cooldown rejects immediate repeat; polyphony cap blocks > MAX_POLYPHONY inside window.
        let mut sfx = AmbientSfxState::default();
        assert!(sfx.admit(AmbientSfxCue::CombatStrike, 1.0));
        assert!(!sfx.admit(AmbientSfxCue::CombatStrike, 1.02));
        assert!(sfx.admit(AmbientSfxCue::CombatStrike, 1.15));

        let mut burst = AmbientSfxState::default();
        let mut admitted = 0usize;
        for (i, &cue) in ALL_SFX_CUES.iter().enumerate() {
            if burst.admit(cue, 2.0 + i as f32 * 0.01) {
                admitted += 1;
            }
        }
        assert_eq!(admitted, MAX_POLYPHONY);
        // 7th trigger inside POLYPHONY_WINDOW_SECS is rejected even when off per-cue cooldown.
        assert!(!burst.admit(AmbientSfxCue::UiToggle, 2.20));
        // Once window expires, triggers resume.
        assert!(burst.admit(AmbientSfxCue::UiToggle, 2.60));
    }

    #[test]
    fn aam1_footstep_cadence_respects_ground_mount_and_stride() {
        // Airborne or mounted never triggers footstep.
        assert!(!step_footstep_cadence(1.5, 4.0, false, false, 0.1).1);
        assert!(!step_footstep_cadence(1.5, 4.0, true, true, 0.1).1);
        // Grounded walking crosses stride threshold cleanly.
        let (acc, due) = step_footstep_cadence(1.4, 4.0, true, false, 0.1);
        assert!(due);
        assert!((0.0..FOOTSTEP_STRIDE_METRES).contains(&acc));
    }

    #[test]
    fn aam1_headless_bevy_app_boots_and_ticks_without_panic() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(SoftPlayerRealm { current: Some(0) })
            .insert_resource(WeatherControl {
                state: WeatherState::SunShower,
                intensity: 1.0,
                ..Default::default()
            })
            .insert_resource({
                let mut a = AtmosState::default();
                a.mood = 0.5;
                a
            })
            .insert_resource(MasterMuteGain {
                gain: 1.0,
                muted: false,
            })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(CombatState::default())
            .insert_resource(HumanInventory::default())
            .add_plugins(AudioAmbienceMusicPlugin);

        crate::test_env::single_thread(&mut app);

        // Tick several frames in Sanctuary with SunShower active.
        for _ in 0..5 {
            app.update();
        }
        {
            let sc = app.world().resource::<ZoneSoundscapeState>();
            assert_eq!(sc.active_zone, AudioZone::Sanctuary);
            assert!(sc.music_gains[AudioZone::Sanctuary.index()] > 0.0);
            assert!(sc.ambience_gains[AudioZone::Sanctuary.index()] > 0.0);
            assert!(sc.rain_gain >= 0.0);
        }

        // Transition to Heartwood and trigger an inventory toggle SFX edge.
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(2);
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        for _ in 0..5 {
            app.update();
        }
        let sc = app.world().resource::<ZoneSoundscapeState>();
        assert_eq!(sc.active_zone, AudioZone::Heartwood);
        let sfx = app.world().resource::<AmbientSfxState>();
        assert!(sfx
            .triggered_log
            .iter()
            .any(|(cue, _)| *cue == AmbientSfxCue::UiToggle));
    }

    // ---------- HUB-AUDIO-ZONES-1 ----------

    const HAZ1_HUBS: [(PlaceId, u8, AudioZone, &str); 4] = [
        (PlaceId::TheWell, 5, AudioZone::TheWell, "The Well"),
        (PlaceId::Taun, 6, AudioZone::Taun, "TAUN"),
        (PlaceId::BroodSpire, 7, AudioZone::BroodSpire, "The Brood Spire"),
        (
            PlaceId::StalactiteCity,
            8,
            AudioZone::StalactiteCity,
            "Stalactite City",
        ),
    ];

    fn haz1_seam_jump(samples: &[f32]) -> f32 {
        let n = samples.len();
        let mut max_step = 0.0f32;
        for i in 1..n {
            max_step = max_step.max((samples[i] - samples[i - 1]).abs());
        }
        let seam = (samples[0] - samples[n - 1]).abs();
        seam / max_step.max(1e-6)
    }

    #[test]
    fn haz1_place_and_realm_map_all_seven_places_to_distinct_hub_zones() {
        let table = [
            (PlaceId::Sanctuary, Some(0u8), AudioZone::Sanctuary),
            (PlaceId::Heartwood, Some(2), AudioZone::Heartwood),
            (PlaceId::Depths, Some(3), AudioZone::Depths),
            (PlaceId::TheWell, Some(5), AudioZone::TheWell),
            (PlaceId::Taun, Some(6), AudioZone::Taun),
            (PlaceId::BroodSpire, Some(7), AudioZone::BroodSpire),
            (PlaceId::StalactiteCity, Some(8), AudioZone::StalactiteCity),
        ];
        assert_eq!(table.len(), shared::hex_travel::ALL_PLACES.len());
        for (place, realm, zone) in table {
            assert!(shared::hex_travel::ALL_PLACES.contains(&place));
            // HexTravel fallback when the realm mirror is None.
            assert_eq!(zone_from_world(None, Some(place)), zone, "{place:?}");
            // Live path: sync_place_dress_from_travel writes the dress realm.
            assert_eq!(
                crate::climate_plane::dress_realm_for_place(place),
                realm,
                "{place:?} dress realm"
            );
            assert_eq!(zone_from_world(realm, Some(place)), zone, "{place:?} realm");
        }
        // The four capital hubs each own a distinct zone, never Sanctuary.
        let hubs: Vec<AudioZone> = HAZ1_HUBS.iter().map(|h| h.2).collect();
        for (i, a) in hubs.iter().enumerate() {
            assert_ne!(*a, AudioZone::Sanctuary);
            for b in hubs.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
        // Existing realm ids keep their zones; unknown ids stay Sanctuary.
        assert_eq!(zone_from_world(Some(0), None), AudioZone::Sanctuary);
        assert_eq!(zone_from_world(Some(1), None), AudioZone::Threshold);
        assert_eq!(zone_from_world(Some(4), None), AudioZone::Threshold);
        assert_eq!(zone_from_world(Some(2), None), AudioZone::Heartwood);
        assert_eq!(zone_from_world(Some(3), None), AudioZone::Depths);
        assert_eq!(zone_from_world(Some(9), None), AudioZone::Sanctuary);
        assert_eq!(zone_from_world(None, None), AudioZone::Sanctuary);
        // Indices are unique and inside the per-zone arrays.
        assert_eq!(ALL_ZONES.len(), ZONE_COUNT);
        for (i, z) in ALL_ZONES.iter().enumerate() {
            assert_eq!(z.index(), i);
        }
        // Canon display names.
        for (_, _, zone, name) in HAZ1_HUBS {
            assert_eq!(zone.label(), name);
        }
        assert_eq!(AudioZone::Sanctuary.label(), "Sanctuary");
        assert_eq!(AudioZone::Heartwood.label(), "Heartwood");
        assert_eq!(AudioZone::Depths.label(), "Depths");
    }

    #[test]
    fn haz1_hub_music_and_ambience_finite_bounded_distinct_and_seamless() {
        let expected_len = (LOOP_SECS * SAMPLE_RATE as f32) as usize;
        let mut beds = Vec::new();
        for zone in ALL_ZONES {
            let music = synth_zone_music(zone);
            let amb = synth_zone_ambience(zone);
            assert_eq!(music.len(), expected_len);
            assert_eq!(amb.len(), expected_len);
            beds.push((zone, music, amb));
        }
        for &(_, _, zone, _) in HAZ1_HUBS.iter() {
            let (_, music, amb) = beds.iter().find(|b| b.0 == zone).unwrap();
            let (m_peak, m_rms) = waveform_stats(music);
            let (a_peak, a_rms) = waveform_stats(amb);
            assert!(m_peak > 0.1 && m_peak <= MAX_PEAK, "{zone:?} music peak {m_peak}");
            assert!(m_peak <= 1.0 && a_peak <= 1.0);
            assert!(m_rms > 0.05, "{zone:?} music rms {m_rms}");
            assert!(a_peak > 0.1 && a_peak <= MAX_PEAK, "{zone:?} amb peak {a_peak}");
            assert!(a_rms > 0.02, "{zone:?} amb rms {a_rms}");
            // Deterministic.
            assert_eq!(synth_zone_music(zone), *music);
            assert_eq!(synth_zone_ambience(zone), *amb);
            // Loop seam is no larger than the biggest step inside the loop.
            let m_seam = haz1_seam_jump(music);
            let a_seam = haz1_seam_jump(amb);
            assert!(m_seam <= 1.5, "{zone:?} music loop seam ratio {m_seam}");
            assert!(a_seam <= 1.5, "{zone:?} ambience loop seam ratio {a_seam}");
            // Pairwise distinct from Sanctuary and every other zone.
            for (other, om, oa) in beds.iter() {
                if *other == zone {
                    continue;
                }
                let md = mean_abs_diff(music, om);
                let ad = mean_abs_diff(amb, oa);
                assert!(md > 0.05, "music {zone:?} vs {other:?} too similar: {md}");
                assert!(ad > 0.05, "ambience {zone:?} vs {other:?} too similar: {ad}");
            }
            // Sanctuary rain overlay never plays in a capital hub.
            assert_eq!(weather_rain_target(zone, WeatherState::SunShower, 1.0), 0.0);
            // Footstep cues in hubs stay finite and bounded.
            let step = synth_sfx(AmbientSfxCue::FootstepSoft, zone);
            let (s_peak, _) = waveform_stats(&step);
            assert!(s_peak > 0.1 && s_peak <= MAX_PEAK);
        }
    }

    #[test]
    fn haz1_hub_crossfade_converges_smoothly_for_every_hub() {
        for &(_, _, zone, _) in HAZ1_HUBS.iter() {
            let mut weights = [0.0; ZONE_COUNT];
            weights[AudioZone::Sanctuary.index()] = 1.0;
            for target in [zone, AudioZone::Sanctuary] {
                let mut prev = weights;
                for _ in 0..80 {
                    step_crossfade(&mut weights, target, 0.05, CROSSFADE_SECS);
                    let sum: f32 = weights.iter().sum();
                    assert!(sum <= 1.0001, "crossfade sum overflow: {sum}");
                    for (k, &w) in weights.iter().enumerate() {
                        assert!(w.is_finite() && (0.0..=1.0).contains(&w));
                        assert!((w - prev[k]).abs() <= 0.05, "abrupt jump on channel {k}");
                    }
                    prev = weights;
                }
                assert!(weights[target.index()] > 0.99, "did not converge to {target:?}");
            }
        }
    }

    fn haz1_hub_app(place: PlaceId, realm: u8, door: LaunchDoor) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(SoftPlayerRealm {
                current: Some(realm),
            })
            .insert_resource(crate::hex_travel::HexTravelState { current: place })
            .insert_resource(MasterMuteGain {
                gain: 1.0,
                muted: false,
            })
            .insert_resource(door)
            .insert_resource(CombatState::default())
            .insert_resource(HumanInventory::default())
            .add_plugins(AudioAmbienceMusicPlugin);
        crate::test_env::single_thread(&mut app);
        app
    }

    #[test]
    fn haz1_hub_mute_zero_volume_and_no_autoplay_gates_hold() {
        let unmuted = MasterMuteGain {
            gain: 1.0,
            muted: false,
        };
        for &(place, realm, zone, _) in HAZ1_HUBS.iter() {
            // Live in-yard hub: the hub zone is active and audible when unmuted.
            let mut app = haz1_hub_app(place, realm, LaunchDoor::InYard);
            for _ in 0..5 {
                app.update();
            }
            {
                let sc = app.world().resource::<ZoneSoundscapeState>();
                assert_eq!(sc.active_zone, zone, "{place:?}");
                assert!(sc.music_gains[zone.index()] > 0.0, "{place:?} music gain");
                assert!(sc.ambience_gains[zone.index()] > 0.0, "{place:?} amb gain");
                assert_eq!(sc.rain_gain, 0.0, "{place:?} no Sanctuary rain");
                for &g in sc.music_gains.iter().chain(sc.ambience_gains.iter()) {
                    assert!(g.is_finite() && (0.0..=1.0).contains(&g));
                }
            }

            // Mute (external MasterMuteGain) zeroes every hub bus.
            app.world_mut().resource_mut::<MasterMuteGain>().muted = true;
            app.update();
            {
                let sc = app.world().resource::<ZoneSoundscapeState>();
                assert!(sc.music_gains.iter().all(|&g| g == 0.0), "{place:?} muted music");
                assert!(sc.ambience_gains.iter().all(|&g| g == 0.0), "{place:?} muted amb");
            }
            app.world_mut().resource_mut::<MasterMuteGain>().muted = false;

            // Local mix mute zeroes every hub bus.
            app.world_mut().resource_mut::<AudioMixSettings>().muted = true;
            app.update();
            {
                let sc = app.world().resource::<ZoneSoundscapeState>();
                assert!(sc.music_gains.iter().all(|&g| g == 0.0), "{place:?} mix muted");
                assert!(sc.ambience_gains.iter().all(|&g| g == 0.0));
            }
            app.world_mut().resource_mut::<AudioMixSettings>().muted = false;

            // Zero volume on the music and ambience buses.
            {
                let mut mix = app.world_mut().resource_mut::<AudioMixSettings>();
                mix.music = 0.0;
                mix.ambience = 0.0;
            }
            app.update();
            {
                let sc = app.world().resource::<ZoneSoundscapeState>();
                assert!(sc.music_gains.iter().all(|&g| g == 0.0), "{place:?} zero music");
                assert!(sc.ambience_gains.iter().all(|&g| g == 0.0), "{place:?} zero amb");
            }
            // Zero master volume.
            {
                let mut mix = app.world_mut().resource_mut::<AudioMixSettings>();
                mix.music = 0.65;
                mix.ambience = 0.75;
                mix.master = 0.0;
            }
            app.update();
            {
                let sc = app.world().resource::<ZoneSoundscapeState>();
                assert!(sc.music_gains.iter().all(|&g| g == 0.0), "{place:?} zero master");
                assert!(sc.ambience_gains.iter().all(|&g| g == 0.0));
            }
            let mix = AudioMixSettings::default();
            assert!(mix.effective_music_gain(Some(&unmuted), false) > 0.0);

            // No autoplay on the title / boot door: no loop beds are spawned.
            for door in [LaunchDoor::Title, LaunchDoor::NameHouse] {
                let mut boot = haz1_hub_app(place, realm, door);
                for _ in 0..5 {
                    boot.update();
                }
                let music = boot
                    .world_mut()
                    .query::<&ZoneMusicBed>()
                    .iter(boot.world())
                    .count();
                let amb = boot
                    .world_mut()
                    .query::<&ZoneAmbienceBed>()
                    .iter(boot.world())
                    .count();
                let rain = boot
                    .world_mut()
                    .query::<&SanctuaryRainBed>()
                    .iter(boot.world())
                    .count();
                assert_eq!((music, amb, rain), (0, 0, 0), "{place:?} {door:?} autoplay");
            }
        }
        // Boot default door is the title, so nothing plays before the yard.
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
    }
}

