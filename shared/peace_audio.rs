//! U4 — Peace yard audio bed + well sting
//!
//! Quiet bed while the Peace yard is live. Depths (PlaceId::Depths) and
//! Heartwood (PlaceId::Heartwood) reuse the same bed asset at quieter
//! hush gains (wet-stone / lamp). Well sting on the existing well
//! Use (E take / hold-E tend — SoftRbePool harvests / tends). A1: soft
//! one-shot on the first successful E only. Mute is the existing
//! pause/Settings flag (`LocalSettings.mute` / MasterMute). No second mute,
//! no F-row, no new settings plate.
//!
//! Mute silences bed and sting (including Depths and Heartwood). Unmute
//! does not open a socket. No ALSA card: boot must not hang (lavapipe) —
//! probe is filesystem only, never cpal/rodio. Title Online stays grey.
//! Isolation gamma stays 0. Do not couple tons, seeds, or declared_lethal
//! across hexes.
//!
//! Contact: info@Rathor.ai. Independent of xAI. No certification / warranty.
//! Ra-Thor does not drive WASD.

use std::path::Path;

use crate::hex_listen::PowrushNet;
use crate::hex_protocol::default_client_listens;
use crate::local_settings::LocalSettings;
use crate::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

/// Bevy asset path (under `assets/`).
pub const BED_ASSET: &str = "audio/peace_yard_bed.ogg";
/// Bevy asset path (under `assets/`).
pub const STING_ASSET: &str = "audio/peace_well_sting.ogg";

/// Quiet yard bed — never a blast.
pub const BED_GAIN_OPEN: f32 = 0.12;
/// Depths bed — same asset, quieter than the yard bed (wet-stone hush).
pub const BED_GAIN_DEPTHS: f32 = 0.06;
/// Heartwood bed — same asset, lamp hush; quieter than the yard, same family as Depths.
pub const BED_GAIN_HEARTWOOD: f32 = 0.04;
/// Soft well sting — confirmation, not a fanfare.
pub const STING_GAIN_OPEN: f32 = 0.28;
/// Softer than the repeat sting — first successful E only (A1).
pub const FIRST_E_GAIN_OPEN: f32 = 0.18;

/// Lab override: `POWRUSH_AUDIO=off` never opens an output. `on` trusts the box.
pub const AUDIO_ENV: &str = "POWRUSH_AUDIO";

/// Mixer for the Peace yard bed + well sting. Pure — no socket, no hex climate.
#[derive(Debug, Clone, PartialEq)]
pub struct PeaceVoice {
    pub mute: bool,
    pub device_ok: bool,
    pub in_yard: bool,
    /// True while current place is PlaceId::Depths (Esc→Places→Depths).
    pub in_depths: bool,
    /// True while current place is PlaceId::Heartwood (Esc→Places→Heartwood).
    pub in_heartwood: bool,
    harvests_seen: u32,
    tends_seen: u32,
    sting_armed: bool,
    /// A1 — first successful E soft one-shot armed this frame.
    first_e_armed: bool,
    /// A1 — spent for this voice life (session).
    first_e_spent: bool,
}

impl Default for PeaceVoice {
    fn default() -> Self {
        Self::new(false, false)
    }
}

impl PeaceVoice {
    pub fn new(mute: bool, device_ok: bool) -> Self {
        Self {
            mute,
            device_ok,
            in_yard: false,
            in_depths: false,
            in_heartwood: false,
            harvests_seen: 0,
            tends_seen: 0,
            sting_armed: false,
            first_e_armed: false,
            first_e_spent: false,
        }
    }

    /// Seed from the existing settings plate. Device probe is the caller's job
    /// (`audio_output_safe`) so tests stay deterministic.
    pub fn from_settings(settings: &LocalSettings, device_ok: bool) -> Self {
        Self::new(settings.mute, device_ok)
    }

    pub fn set_mute(&mut self, mute: bool) {
        self.mute = mute;
    }

    pub fn set_in_yard(&mut self, in_yard: bool) {
        self.in_yard = in_yard;
    }

    pub fn set_in_depths(&mut self, in_depths: bool) {
        self.in_depths = in_depths;
    }

    pub fn set_in_heartwood(&mut self, in_heartwood: bool) {
        self.in_heartwood = in_heartwood;
    }

    pub fn bed_gain(&self) -> f32 {
        if self.should_play_bed() {
            self.open_bed_gain()
        } else {
            0.0
        }
    }

    /// Hush family: Heartwood lamp, then Depths wet-stone, else yard open.
    fn open_bed_gain(&self) -> f32 {
        if self.in_heartwood {
            BED_GAIN_HEARTWOOD
        } else if self.in_depths {
            BED_GAIN_DEPTHS
        } else {
            BED_GAIN_OPEN
        }
    }

    pub fn sting_gain_if_used(&self, well_used: bool) -> f32 {
        if self.should_play_sting(well_used) {
            STING_GAIN_OPEN
        } else {
            0.0
        }
    }

    pub fn should_play_bed(&self) -> bool {
        self.device_ok && self.in_yard && !self.mute
    }

    pub fn should_play_sting(&self, well_used: bool) -> bool {
        well_used && self.device_ok && !self.mute
    }

    /// Existing well Use hook: harvests (tap E take) and tends (hold E).
    /// Returns true when a Use was noticed this call.
    /// First harvest (0 → ≥1) arms the A1 soft one-shot instead of the repeat sting.
    pub fn note_well_use(&mut self, harvests: u32, tends: u32) -> bool {
        let first_take = harvests > self.harvests_seen && self.harvests_seen == 0 && !self.first_e_spent;
        let used = harvests > self.harvests_seen || tends > self.tends_seen;
        self.harvests_seen = harvests;
        self.tends_seen = tends;
        if first_take {
            self.first_e_armed = true;
        } else if used {
            self.sting_armed = true;
        }
        used
    }

    /// A1 — soft one-shot on first successful E. 0 when muted, no device, or spent.
    pub fn take_first_e_oneshot(&mut self) -> f32 {
        if !self.first_e_armed {
            return 0.0;
        }
        self.first_e_armed = false;
        self.first_e_spent = true;
        if self.device_ok && !self.mute {
            FIRST_E_GAIN_OPEN
        } else {
            0.0
        }
    }

    /// Consume a pending repeat sting. 0 when muted, no device, or nothing armed.
    pub fn take_sting(&mut self) -> f32 {
        if !self.sting_armed {
            return 0.0;
        }
        self.sting_armed = false;
        self.sting_gain_if_used(true)
    }

    /// Audio never binds. Unmute is still not a listen.
    pub fn opens_socket(&self) -> bool {
        false
    }
}

/// Master gain after mute (0 muted, else 1). Same law as `LocalSettings::master_gain`.
pub fn voice_gain(mute: bool) -> f32 {
    if mute {
        0.0
    } else {
        1.0
    }
}

pub fn bed_gain(mute: bool) -> f32 {
    bed_gain_at(mute, false)
}

/// Yard vs Depths open gain after mute. Depths reuses the yard bed asset quieter.
pub fn bed_gain_at(mute: bool, in_depths: bool) -> f32 {
    bed_gain_place(mute, in_depths, false)
}

/// Yard / Depths / Heartwood open gain after mute. Same bed asset; hush family.
pub fn bed_gain_place(mute: bool, in_depths: bool, in_heartwood: bool) -> f32 {
    let open = if in_heartwood {
        BED_GAIN_HEARTWOOD
    } else if in_depths {
        BED_GAIN_DEPTHS
    } else {
        BED_GAIN_OPEN
    };
    open * voice_gain(mute)
}

pub fn sting_gain(mute: bool) -> f32 {
    STING_GAIN_OPEN * voice_gain(mute)
}

pub fn first_e_gain(mute: bool) -> f32 {
    FIRST_E_GAIN_OPEN * voice_gain(mute)
}

pub fn should_emit_bed(mute: bool, device_ok: bool, in_yard: bool) -> bool {
    device_ok && in_yard && !mute && bed_gain(mute) > 0.0
}

pub fn should_emit_sting(mute: bool, device_ok: bool, well_used: bool) -> bool {
    well_used && device_ok && !mute && sting_gain(mute) > 0.0
}

/// Fast output probe. Never enumerates cpal/rodio (that hang is the lavapipe fail).
///
/// - `POWRUSH_AUDIO=off` → false
/// - `POWRUSH_AUDIO=on` → true (human box; still not a socket)
/// - Linux: `/proc/asound/cards` must name a numbered card
/// - else `/dev/snd/pcm*`
/// - non-Linux without those paths: assume a device exists
pub fn audio_output_safe() -> bool {
    match std::env::var(AUDIO_ENV) {
        Ok(v) => {
            let t = v.trim().to_ascii_lowercase();
            if matches!(t.as_str(), "off" | "0" | "false" | "none" | "silent") {
                return false;
            }
            if matches!(t.as_str(), "on" | "1" | "true") {
                return true;
            }
        }
        Err(_) => {}
    }
    probe_host_output()
}

fn probe_host_output() -> bool {
    let cards = Path::new("/proc/asound/cards");
    if cards.exists() {
        return match std::fs::read_to_string(cards) {
            Ok(raw) => alsa_cards_named(&raw),
            Err(_) => false,
        };
    }
    let snd = Path::new("/dev/snd");
    if snd.exists() {
        return snd_pcm_present(snd);
    }
    !cfg!(target_os = "linux")
}

fn alsa_cards_named(raw: &str) -> bool {
    let t = raw.trim();
    if t.is_empty() || t.contains("no soundcards") {
        return false;
    }
    t.lines().any(|line| {
        let s = line.trim_start();
        s.chars().next().is_some_and(|c| c.is_ascii_digit())
    })
}

fn snd_pcm_present(dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    rd.filter_map(|e| e.ok())
        .any(|e| e.file_name().to_string_lossy().starts_with("pcm"))
}

/// Peace audio never listens. Title Online stays grey.
pub fn peace_audio_opens_socket(_voice: &PeaceVoice) -> bool {
    false
}

pub fn title_online_stays_grey() -> bool {
    online_row_is_honest_disabled(ONLINE_STUB_LABEL, false)
        && !PowrushNet::Off.title_online_enabled()
        && !default_client_listens()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex_travel::{PlaceId, ISOLATION_GAMMA};
    use crate::local_settings::local_settings_opens_socket;
    use crate::shard_standing::ShardStanding;

    #[test]
    fn mute_silences_bed_and_well_sting() {
        let settings = LocalSettings {
            mute: true,
            ..LocalSettings::peace_defaults()
        };
        let mut voice = PeaceVoice::from_settings(&settings, true);
        voice.set_in_yard(true);
        assert!(settings.mute);
        assert!((settings.master_gain() - 0.0).abs() < f32::EPSILON);
        assert!((voice.bed_gain() - 0.0).abs() < f32::EPSILON);
        assert!((bed_gain(true) - 0.0).abs() < f32::EPSILON);
        assert!((sting_gain(true) - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_bed(true, true, true));
        assert!(!voice.should_play_bed());
        assert!(voice.note_well_use(1, 0));
        assert!((voice.take_sting() - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_sting(true, true, true));
        assert!((voice.sting_gain_if_used(true) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn first_successful_e_oneshot_is_soft_and_once() {
        let mut voice = PeaceVoice::new(false, true);
        voice.set_in_yard(true);
        assert!(voice.note_well_use(1, 0));
        let g = voice.take_first_e_oneshot();
        assert!((g - FIRST_E_GAIN_OPEN).abs() < f32::EPSILON);
        assert_eq!(voice.take_sting(), 0.0, "first E is the soft one-shot, not the repeat sting");
        assert_eq!(voice.take_first_e_oneshot(), 0.0, "one-shot spent");
        assert!(voice.note_well_use(2, 0));
        assert!((voice.take_sting() - STING_GAIN_OPEN).abs() < f32::EPSILON);
    }

    #[test]
    fn mute_silences_first_e_oneshot() {
        let mut voice = PeaceVoice::new(true, true);
        voice.set_in_yard(true);
        assert!(voice.note_well_use(1, 0));
        assert_eq!(voice.take_first_e_oneshot(), 0.0);
        assert!((first_e_gain(true) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn unmute_does_not_open_a_socket() {
        let mut settings = LocalSettings::peace_defaults();
        assert!(!settings.mute);
        settings.toggle_mute();
        assert!(settings.mute);
        settings.toggle_mute();
        assert!(!settings.mute);
        let mut voice = PeaceVoice::from_settings(&settings, true);
        voice.set_in_yard(true);
        voice.set_mute(false);
        assert!(voice.should_play_bed());
        assert!((voice.bed_gain() - BED_GAIN_OPEN).abs() < f32::EPSILON);
        assert!(voice.note_well_use(1, 1));
        assert!((voice.take_first_e_oneshot() - FIRST_E_GAIN_OPEN).abs() < f32::EPSILON);
        assert_eq!(voice.take_sting(), 0.0);
        assert!(voice.note_well_use(2, 1));
        assert!((voice.take_sting() - STING_GAIN_OPEN).abs() < f32::EPSILON);
        assert!(!voice.opens_socket());
        assert!(!peace_audio_opens_socket(&voice));
        assert!(!local_settings_opens_socket(&settings));
        assert!(title_online_stays_grey());
        assert!(!PowrushNet::Off.title_online_enabled());
        assert!(!default_client_listens());
    }

    #[test]
    fn no_device_stays_silent_even_unmuted() {
        let mut voice = PeaceVoice::new(false, false);
        voice.set_in_yard(true);
        assert!(!voice.should_play_bed());
        assert!((voice.bed_gain() - 0.0).abs() < f32::EPSILON);
        assert!(voice.note_well_use(2, 1));
        assert_eq!(voice.take_first_e_oneshot(), 0.0);
        assert!((voice.take_sting() - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_bed(false, false, true));
        assert!(!should_emit_sting(false, false, true));
        assert!(!voice.opens_socket());
    }

    #[test]
    fn title_is_not_the_yard_bed() {
        let mut voice = PeaceVoice::new(false, true);
        assert!(!voice.in_yard);
        assert!(!voice.should_play_bed());
        voice.set_in_yard(true);
        assert!(voice.should_play_bed());
        assert!(!should_emit_bed(false, true, false));
        assert!(should_emit_bed(false, true, true));
    }

    #[test]
    fn well_use_is_existing_harvest_or_tend() {
        let mut voice = PeaceVoice::new(false, true);
        assert!(!voice.note_well_use(0, 0));
        assert!((voice.take_sting() - 0.0).abs() < f32::EPSILON);
        assert!(voice.note_well_use(1, 0));
        assert!((voice.take_first_e_oneshot() - FIRST_E_GAIN_OPEN).abs() < f32::EPSILON);
        assert_eq!(voice.take_sting(), 0.0);
        assert!(!voice.note_well_use(1, 0));
        assert!(voice.note_well_use(1, 1));
        assert!((voice.take_sting() - STING_GAIN_OPEN).abs() < f32::EPSILON);
    }

    #[test]
    fn muted_boot_must_not_blast() {
        // Persisted Mute · on must seed zero gain before any emit.
        let mut s = LocalSettings::peace_defaults();
        s.mute = true;
        let voice = PeaceVoice::from_settings(&s, true);
        assert!((voice.bed_gain() - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_bed(s.mute, true, true));
        assert!(!should_emit_sting(s.mute, true, true));
    }

    #[test]
    fn alsa_probe_treats_empty_and_none_as_silent() {
        assert!(!alsa_cards_named(""));
        assert!(!alsa_cards_named("--- no soundcards ---\n"));
        assert!(alsa_cards_named(
            " 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n"
        ));
        // Probe itself is a read — must return without hanging.
        let _ = audio_output_safe();
    }

    #[test]
    fn isolation_and_lethal_stay_untouched() {
        assert_eq!(ISOLATION_GAMMA, 0.0);
        let standing = ShardStanding::default();
        assert!(!standing.declared_lethal);
        let mut loud = PeaceVoice::new(false, true);
        loud.set_in_yard(true);
        loud.note_well_use(3, 2);
        let _ = loud.take_sting();
        assert_eq!(ISOLATION_GAMMA, 0.0);
        assert!(!standing.declared_lethal);
        assert_eq!(PlaceId::default(), PlaceId::Sanctuary);
        assert!(!loud.opens_socket());
        assert!(title_online_stays_grey());
    }

    #[test]
    fn depths_bed_is_quieter_than_yard() {
        assert!(BED_GAIN_DEPTHS < BED_GAIN_OPEN);
        assert!(BED_GAIN_DEPTHS > 0.0);
        let mut yard = PeaceVoice::new(false, true);
        yard.set_in_yard(true);
        yard.set_in_depths(false);
        let mut depths = PeaceVoice::new(false, true);
        depths.set_in_yard(true);
        depths.set_in_depths(true);
        assert!((yard.bed_gain() - BED_GAIN_OPEN).abs() < f32::EPSILON);
        assert!((depths.bed_gain() - BED_GAIN_DEPTHS).abs() < f32::EPSILON);
        assert!(depths.bed_gain() < yard.bed_gain());
        assert!((bed_gain_at(false, true) - BED_GAIN_DEPTHS).abs() < f32::EPSILON);
        assert!((bed_gain_at(false, false) - BED_GAIN_OPEN).abs() < f32::EPSILON);
        // Same asset path — Depths only changes gain.
        assert_eq!(BED_ASSET, "audio/peace_yard_bed.ogg");
        assert_eq!(PlaceId::Depths.as_str(), "depths");
    }

    #[test]
    fn mute_kills_depths_bed() {
        let mut voice = PeaceVoice::new(true, true);
        voice.set_in_yard(true);
        voice.set_in_depths(true);
        assert!(!voice.should_play_bed());
        assert!((voice.bed_gain() - 0.0).abs() < f32::EPSILON);
        assert!((bed_gain_at(true, true) - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_bed(true, true, true));
        // Unmute restores Depths quiet gain, still no socket / no ALSA open.
        voice.set_mute(false);
        assert!(voice.should_play_bed());
        assert!((voice.bed_gain() - BED_GAIN_DEPTHS).abs() < f32::EPSILON);
        assert!(!voice.opens_socket());
        assert!(!peace_audio_opens_socket(&voice));
        // Probe stays filesystem-only (no cpal hang in tests).
        let _ = audio_output_safe();
    }

    #[test]
    fn heartwood_bed_is_quieter_than_yard() {
        assert!(BED_GAIN_HEARTWOOD < BED_GAIN_OPEN);
        assert!(BED_GAIN_HEARTWOOD > 0.0);
        // Same hush family as Depths (both quieter than the yard open bed).
        assert!(BED_GAIN_DEPTHS < BED_GAIN_OPEN);
        let mut yard = PeaceVoice::new(false, true);
        yard.set_in_yard(true);
        yard.set_in_heartwood(false);
        let mut heartwood = PeaceVoice::new(false, true);
        heartwood.set_in_yard(true);
        heartwood.set_in_heartwood(true);
        assert!((yard.bed_gain() - BED_GAIN_OPEN).abs() < f32::EPSILON);
        assert!((heartwood.bed_gain() - BED_GAIN_HEARTWOOD).abs() < f32::EPSILON);
        assert!(heartwood.bed_gain() < yard.bed_gain());
        assert!((bed_gain_place(false, false, true) - BED_GAIN_HEARTWOOD).abs() < f32::EPSILON);
        assert!((bed_gain_place(false, false, false) - BED_GAIN_OPEN).abs() < f32::EPSILON);
        // Depths path still works beside Heartwood.
        assert!((bed_gain_at(false, true) - BED_GAIN_DEPTHS).abs() < f32::EPSILON);
        assert!((bed_gain_place(false, true, false) - BED_GAIN_DEPTHS).abs() < f32::EPSILON);
        // Same asset path — Heartwood only changes gain.
        assert_eq!(BED_ASSET, "audio/peace_yard_bed.ogg");
        assert_eq!(PlaceId::Heartwood.as_str(), "heartwood");
        assert_eq!(PlaceId::Heartwood.display_name(), "Heartwood");
    }

    #[test]
    fn mute_kills_heartwood_bed() {
        let mut voice = PeaceVoice::new(true, true);
        voice.set_in_yard(true);
        voice.set_in_heartwood(true);
        assert!(!voice.should_play_bed());
        assert!((voice.bed_gain() - 0.0).abs() < f32::EPSILON);
        assert!((bed_gain_place(true, false, true) - 0.0).abs() < f32::EPSILON);
        assert!(!should_emit_bed(true, true, true));
        // Unmute restores Heartwood lamp hush, still no socket / no ALSA open.
        voice.set_mute(false);
        assert!(voice.should_play_bed());
        assert!((voice.bed_gain() - BED_GAIN_HEARTWOOD).abs() < f32::EPSILON);
        assert!(!voice.opens_socket());
        assert!(!peace_audio_opens_socket(&voice));
        // Probe stays filesystem-only (no cpal hang in tests).
        let _ = audio_output_safe();
    }

    // PEACE-AUDIO-EDGE-TESTS-1: exact gains and place precedence, the full on/off
    // truth tables, the well-use one-shot state machine, the filesystem probe helpers
    // and the no-socket flags. Tests only; no test reads or writes the process env,
    // and `audio_output_safe` is never called.

    fn voice(mute: bool, device: bool, yard: bool, depths: bool, heartwood: bool) -> PeaceVoice {
        let mut v = PeaceVoice::new(mute, device);
        v.set_in_yard(yard);
        v.set_in_depths(depths);
        v.set_in_heartwood(heartwood);
        v
    }

    /// PA1: constants, the free gain functions and the emit tables.
    #[test]
    fn pa1_constants_and_free_function_tables() {
        assert_eq!(
            (
                BED_GAIN_OPEN,
                BED_GAIN_DEPTHS,
                BED_GAIN_HEARTWOOD,
                STING_GAIN_OPEN,
                FIRST_E_GAIN_OPEN
            ),
            (0.12, 0.06, 0.04, 0.28, 0.18)
        );
        let bed_order = [BED_GAIN_HEARTWOOD, BED_GAIN_DEPTHS, BED_GAIN_OPEN];
        assert!(bed_order.windows(2).all(|w| w[0] < w[1]));
        let one_shot_order = [FIRST_E_GAIN_OPEN, STING_GAIN_OPEN];
        assert!(
            one_shot_order[0] < one_shot_order[1],
            "the first E is softer than the repeat"
        );
        assert_eq!(BED_ASSET, "audio/peace_yard_bed.ogg");
        assert_eq!(STING_ASSET, "audio/peace_well_sting.ogg");
        assert_eq!(AUDIO_ENV, "POWRUSH_AUDIO");
        assert_eq!((voice_gain(false), voice_gain(true)), (1.0, 0.0));
        assert_eq!(
            (sting_gain(false), sting_gain(true)),
            (STING_GAIN_OPEN, 0.0)
        );
        assert_eq!(
            (first_e_gain(false), first_e_gain(true)),
            (FIRST_E_GAIN_OPEN, 0.0)
        );
        assert_eq!((bed_gain(false), bed_gain(true)), (BED_GAIN_OPEN, 0.0));
        for mute in [false, true] {
            let on = if mute { 0.0 } else { 1.0 };
            assert_eq!(bed_gain_at(mute, false), BED_GAIN_OPEN * on);
            assert_eq!(bed_gain_at(mute, true), BED_GAIN_DEPTHS * on);
            // Heartwood outranks Depths when both are set.
            for (d, h, want) in [
                (false, false, BED_GAIN_OPEN),
                (true, false, BED_GAIN_DEPTHS),
                (false, true, BED_GAIN_HEARTWOOD),
                (true, true, BED_GAIN_HEARTWOOD),
            ] {
                assert_eq!(
                    bed_gain_place(mute, d, h),
                    want * on,
                    "mute {mute} depths {d} heartwood {h}"
                );
            }
        }
        for bits in 0u8..8 {
            let (m, d, y) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            assert_eq!(
                should_emit_bed(m, d, y),
                d && y && !m,
                "mute {m} device {d} yard {y}"
            );
            assert_eq!(
                should_emit_sting(m, d, y),
                y && d && !m,
                "mute {m} device {d} used {y}"
            );
        }
    }

    /// PA2: a new voice, the setters, and the play tables over every input.
    #[test]
    fn pa2_voice_defaults_setters_and_play_tables() {
        let d = PeaceVoice::default();
        assert_eq!(d, PeaceVoice::new(false, false));
        assert!(!d.mute && !d.device_ok && !d.in_yard && !d.in_depths && !d.in_heartwood);
        let m = PeaceVoice::new(true, true);
        assert!(m.mute && m.device_ok && !m.in_yard);
        for mute in [false, true] {
            let settings = LocalSettings {
                mute,
                ..LocalSettings::peace_defaults()
            };
            for dev in [false, true] {
                let v = PeaceVoice::from_settings(&settings, dev);
                assert_eq!((v.mute, v.device_ok), (mute, dev));
            }
        }
        let mut v = PeaceVoice::new(false, true);
        v.set_mute(true);
        v.set_in_yard(true);
        v.set_in_depths(true);
        v.set_in_heartwood(true);
        assert!(v.mute && v.in_yard && v.in_depths && v.in_heartwood);
        v.set_mute(false);
        v.set_in_yard(false);
        v.set_in_depths(false);
        v.set_in_heartwood(false);
        assert!(!v.mute && !v.in_yard && !v.in_depths && !v.in_heartwood);
        for bits in 0u8..32 {
            let (mute, dev, yard, depths, heart) = (
                bits & 1 != 0,
                bits & 2 != 0,
                bits & 4 != 0,
                bits & 8 != 0,
                bits & 16 != 0,
            );
            let v = voice(mute, dev, yard, depths, heart);
            let play = dev && yard && !mute;
            assert_eq!(v.should_play_bed(), play, "{bits:05b}");
            let want = if !play {
                0.0
            } else if heart {
                BED_GAIN_HEARTWOOD
            } else if depths {
                BED_GAIN_DEPTHS
            } else {
                BED_GAIN_OPEN
            };
            assert_eq!(v.bed_gain(), want, "{bits:05b}");
            // The bed only plays in a place that is "the yard": the flags alone do not play it.
            for used in [false, true] {
                assert_eq!(
                    v.should_play_sting(used),
                    used && dev && !mute,
                    "{bits:05b} used {used}"
                );
                assert_eq!(
                    v.sting_gain_if_used(used),
                    if used && dev && !mute {
                        STING_GAIN_OPEN
                    } else {
                        0.0
                    },
                    "{bits:05b} used {used}"
                );
            }
        }
    }

    /// PA3: note_well_use and the two one-shots as a state machine.
    #[test]
    fn pa3_well_use_state_machine() {
        // Nothing seen, nothing armed; asking to take an unarmed one-shot spends nothing.
        let mut v = PeaceVoice::new(false, true);
        assert!(!v.note_well_use(0, 0));
        assert_eq!((v.take_first_e_oneshot(), v.take_sting()), (0.0, 0.0));
        // A tend first arms the repeat sting, not the one-shot; the later first harvest still gets its one-shot.
        assert!(v.note_well_use(0, 1));
        assert_eq!(v.take_first_e_oneshot(), 0.0);
        assert!(v.note_well_use(1, 1));
        assert_eq!(v.take_first_e_oneshot(), FIRST_E_GAIN_OPEN);
        assert_eq!(
            v.take_sting(),
            STING_GAIN_OPEN,
            "the earlier tend sting was still pending"
        );
        assert_eq!(v.take_sting(), 0.0, "a sting is taken once");
        // Jumping 0 -> 3 harvests in one call is still one first take.
        let mut j = PeaceVoice::new(false, true);
        assert!(j.note_well_use(3, 0));
        assert_eq!(
            (j.take_first_e_oneshot(), j.take_sting()),
            (FIRST_E_GAIN_OPEN, 0.0)
        );
        // A second use before the one-shot is taken arms the sting too; both are taken once, separately.
        let mut k = PeaceVoice::new(false, true);
        assert!(k.note_well_use(1, 0));
        assert!(k.note_well_use(2, 0));
        assert_eq!(k.take_sting(), STING_GAIN_OPEN);
        assert_eq!(k.take_first_e_oneshot(), FIRST_E_GAIN_OPEN);
        assert_eq!((k.take_sting(), k.take_first_e_oneshot()), (0.0, 0.0));
        // Same counts again is not a use; counts going down is not a use but resets what is seen.
        assert!(!k.note_well_use(2, 0));
        assert!(!k.note_well_use(1, 0));
        assert!(k.note_well_use(2, 0));
        assert_eq!(k.take_sting(), STING_GAIN_OPEN);
        // Once the one-shot is spent, a reset to 0 and a new first harvest is a repeat sting.
        assert!(!k.note_well_use(0, 0));
        assert!(k.note_well_use(1, 0));
        assert_eq!(
            (k.take_first_e_oneshot(), k.take_sting()),
            (0.0, STING_GAIN_OPEN)
        );
        // Mute (or no device) eats the one-shot: it is spent even though it was silent.
        for (mute, dev) in [(true, true), (false, false)] {
            let mut m = PeaceVoice::new(mute, dev);
            assert!(m.note_well_use(1, 0));
            assert_eq!(m.take_first_e_oneshot(), 0.0);
            m.set_mute(false);
            m.device_ok = true;
            assert_eq!(
                m.take_first_e_oneshot(),
                0.0,
                "spent, not replayed after unmute"
            );
            assert!(m.note_well_use(2, 0));
            assert_eq!(m.take_sting(), STING_GAIN_OPEN);
            // The silent take spent the one-shot for good: after a reset a new first harvest is only a repeat sting.
            assert!(!m.note_well_use(0, 0));
            assert!(m.note_well_use(1, 0));
            assert_eq!(m.take_first_e_oneshot(), 0.0);
            assert_eq!(m.take_sting(), STING_GAIN_OPEN);
            // A muted sting is consumed too; it does not replay.
            let mut s = PeaceVoice::new(true, true);
            assert!(s.note_well_use(0, 1));
            assert_eq!(s.take_sting(), 0.0);
            s.set_mute(false);
            assert_eq!(s.take_sting(), 0.0);
        }
    }

    /// PA4: the ALSA card-list reader.
    #[test]
    fn pa4_alsa_cards_named_table() {
        for (raw, want) in [
            ("", false),
            ("   \n\t", false),
            ("--- no soundcards ---\n", false),
            ("no soundcards", false),
            (" 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n", true),
            ("0 [x]: y", true),
            ("\n\n  7 [USB]: USB-Audio\n", true),
            ("card0\n", false),
            ("x 0 [PCH]\n", false),
            ("HDA Intel PCH\n 1 [HDMI]: HDA-Intel\n", true),
            ("[0] none\n", false),
            // The phrase wins even when a numbered line is present.
            (" 0 [PCH]: HDA\n --- no soundcards ---\n", false),
        ] {
            assert_eq!(alsa_cards_named(raw), want, "{raw:?}");
        }
    }

    /// PA5: the /dev/snd reader on a real temp dir.
    #[test]
    fn pa5_snd_pcm_present_on_a_temp_dir() {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "powrush_pa5_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!snd_pcm_present(&dir), "empty dir");
        for name in ["controlC0", "timer", "xpcm", "seq", "Pcm0"] {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        assert!(!snd_pcm_present(&dir), "no name starts with pcm");
        std::fs::write(dir.join("pcmC0D0p"), b"").unwrap();
        assert!(snd_pcm_present(&dir));
        let bare = dir.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        std::fs::write(bare.join("pcm"), b"").unwrap();
        assert!(snd_pcm_present(&bare), "the bare name pcm counts");
        // Missing dir and a plain file are both a quiet false.
        assert!(!snd_pcm_present(&dir.join("missing")));
        assert!(!snd_pcm_present(&dir.join("timer")));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// PA6: no voice state ever opens a socket or lights Title Online.
    #[test]
    fn pa6_no_socket_and_title_online_grey_for_every_state() {
        for bits in 0u8..32 {
            let v = voice(
                bits & 1 != 0,
                bits & 2 != 0,
                bits & 4 != 0,
                bits & 8 != 0,
                bits & 16 != 0,
            );
            assert!(!v.opens_socket(), "{bits:05b}");
            assert!(!peace_audio_opens_socket(&v), "{bits:05b}");
        }
        assert!(title_online_stays_grey());
        // Gains never exceed the quiet ceiling the doc promises (a bed is never a blast).
        for g in [
            BED_GAIN_OPEN,
            BED_GAIN_DEPTHS,
            BED_GAIN_HEARTWOOD,
            STING_GAIN_OPEN,
            FIRST_E_GAIN_OPEN,
        ] {
            assert!(g > 0.0 && g < 0.5, "{g}");
        }
    }
}
