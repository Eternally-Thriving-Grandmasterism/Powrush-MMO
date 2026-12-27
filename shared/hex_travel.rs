//! U2 — local hex travel, disk only (no listen)
//!
//! After Settled + book, Places (Sanctuary / Heartwood) can confirm leave,
//! write the current hex climate into the U1 user dir, and load the other
//! place. Play (first hands) always boots Sanctuary Prime. Continue without
//! the book still boots Sanctuary only.
//!
//! Travel is another file in the user dir (`powrush_hex_<id>.json`), not a
//! server. Isolation: gamma = 0. No leak tick. Do not couple tons, seeds, or
//! declared_lethal across hexes. Heartwood is a stub (lamp disk empty, same
//! Peace E). U3 spatial refuse (water / lamp disk) lives in `heartwood_lamp` —
//! not house embassy persist. Do not drop a Heartwood save on default new-game.
//! F-book is not the stranger door.
//!
//! Contact: info@Rathor.ai. Independent of xAI.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::embassy::Embassy;
use crate::fabricator::Fabricator;
use crate::hour_two::HourTwoPack;
use crate::hex_listen::PowrushNet;
use crate::hex_protocol::default_client_listens;
use crate::pause_ledger_face::wait_line_before_settled;
use crate::shard_climate::{ShardClimate, SHARD_CLIMATE_V};
use crate::shard_standing::{ShardStanding, SHARD_STANDING_V};
use crate::space_law::HexFlag;
use crate::user_persist;
use crate::week_audit::WeekAudit;

/// Offline 1.0 isolation. Leak tick is a later named law (U3.5), not U2.
pub const ISOLATION_GAMMA: f32 = 0.0;

/// Places list / hex climate files live beside house JSON in the user dir.
pub const HEX_FILE_PREFIX: &str = "powrush_hex_";
pub const HEX_FILE_SUFFIX: &str = ".json";
pub const CURRENT_HEX_FILE: &str = "powrush_hex_current.json";
/// SAVE-VERSION-9. Stamp this build writes as `"v"`. No `"v"` on disk is v0 (written before stamping).
pub const CURRENT_HEX_V: u16 = 1;

/// Confirm copy on the Places plate (after a dest is chosen).
pub const LEAVE_CONFIRM: &str = "Leave this hex?";
/// Places plate title.
pub const PLACES_TITLE: &str = "Places";
/// Places pause-row label when Settled + book.
pub const PLACES_ROW: &str = "Places";

/// Disk-only hex / place. Not a shard on a wire.
/// Existing Sanctuary, Heartwood and Depths variants stay immutable in order
/// and save string; racial capital hubs append after them (PLACE-ID-HUBS-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceId {
    Sanctuary,
    Heartwood,
    /// One Peace landing. Own hex file. Not Market. Not a listen.
    Depths,
    /// Dedicated Ambrosian Prism Choir capital hub (canon name: "The Well").
    TheWell,
    /// Quellorian orbital mothership hub (The Auroral Unification Nexus).
    Taun,
    /// Draek orbital mothership hub (The Brood Spire / TBS).
    BroodSpire,
    /// Cydruid hollows capital hub (Orin Hollowell's upside-down stalactite city).
    StalactiteCity,
}

/// Every active Earth local hex the yard can stand on today.
/// Kept at the three original Earth hubs until per-hub geometry cards land.
pub const LOCAL_HEXES: [PlaceId; 3] = [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths];

/// All seven canonical PlaceId variants in append-only order (PLACE-ID-HUBS-1 / HUB-STALACTITE-1).
pub const ALL_PLACES: [PlaceId; 7] = [
    PlaceId::Sanctuary,
    PlaceId::Heartwood,
    PlaceId::Depths,
    PlaceId::TheWell,
    PlaceId::Taun,
    PlaceId::BroodSpire,
    PlaceId::StalactiteCity,
];

/// Orbital mothership hubs (Peace-only, empty wild resource belts and ore veins).
pub const ORBITAL_HUBS: [PlaceId; 2] = [PlaceId::Taun, PlaceId::BroodSpire];

impl Serialize for PlaceId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PlaceId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Ok(PlaceId::parse(&raw).unwrap_or(PlaceId::Sanctuary))
    }
}

impl PlaceId {
    pub const fn as_str(self) -> &'static str {
        match self {
            PlaceId::Sanctuary => "sanctuary",
            PlaceId::Heartwood => "heartwood",
            PlaceId::Depths => "depths",
            PlaceId::TheWell => "the_well",
            PlaceId::Taun => "taun",
            PlaceId::BroodSpire => "brood_spire",
            PlaceId::StalactiteCity => "stalactite_city",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            PlaceId::Sanctuary => "Sanctuary",
            PlaceId::Heartwood => "Heartwood",
            PlaceId::Depths => "Depths",
            PlaceId::TheWell => "The Well",
            PlaceId::Taun => "TAUN",
            PlaceId::BroodSpire => "The Brood Spire",
            PlaceId::StalactiteCity => "Stalactite City",
        }
    }

    /// Chip / yard name. Sanctuary keeps the Prime label.
    pub const fn chip_name(self) -> &'static str {
        match self {
            PlaceId::Sanctuary => "Sanctuary Prime",
            PlaceId::Heartwood => "Heartwood",
            PlaceId::Depths => "Depths",
            PlaceId::TheWell => "The Well",
            PlaceId::Taun => "TAUN",
            PlaceId::BroodSpire => "The Brood Spire",
            PlaceId::StalactiteCity => "Stalactite City",
        }
    }

    /// Full canon title for lore / transit banners.
    pub const fn full_title(self) -> &'static str {
        match self {
            PlaceId::Sanctuary => "Sanctuary Prime",
            PlaceId::Heartwood => "Heartwood",
            PlaceId::Depths => "Depths",
            PlaceId::TheWell => "The Well",
            PlaceId::Taun => "The Auroral Unification Nexus",
            PlaceId::BroodSpire => "The Brood Spire",
            PlaceId::StalactiteCity => "Stalactite City",
        }
    }

    /// True for the orbital mothership hubs (TAUN and The Brood Spire).
    pub const fn is_orbital(self) -> bool {
        matches!(self, PlaceId::Taun | PlaceId::BroodSpire)
    }

    /// True for the three original Earth local hexes.
    pub const fn is_earth_local_hex(self) -> bool {
        matches!(self, PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths)
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sanctuary" | "sanctuary-prime" | "sanctuary_prime" | "local-hex" => {
                Some(PlaceId::Sanctuary)
            }
            "heartwood" => Some(PlaceId::Heartwood),
            "depths" => Some(PlaceId::Depths),
            "the_well" | "the-well" | "thewell" | "the well" => Some(PlaceId::TheWell),
            "taun"
            | "the-auroral-unification-nexus"
            | "the_auroral_unification_nexus"
            | "the auroral unification nexus" => Some(PlaceId::Taun),
            "brood_spire"
            | "brood-spire"
            | "broodspire"
            | "the-brood-spire"
            | "the_brood_spire"
            | "the brood spire"
            | "tbs" => Some(PlaceId::BroodSpire),
            "stalactite_city"
            | "stalactite-city"
            | "stalactitecity"
            | "stalactite city"
            | "stalactite" => Some(PlaceId::StalactiteCity),
            _ => None,
        }
    }

    /// Both U2 places and orbital capital hubs teach Peace E.
    pub const fn peace_hex(self) -> HexFlag {
        HexFlag::Peace
    }
}

impl Default for PlaceId {
    fn default() -> Self {
        PlaceId::Sanctuary
    }
}

/// Title door boot kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootKind {
    /// First hands — always Sanctuary Prime.
    Play,
    /// Resume. Without the book, Sanctuary only.
    Continue,
}

/// Why travel / Places was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelRefuse {
    NotYourCharter,
    SamePlace,
}

/// On-disk hex climate (reuses ShardClimate / ShardStanding shapes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HexClimateFile {
    pub hex_id: String,
    pub climate: ShardClimate,
    #[serde(default)]
    pub standing: ShardStanding,
    /// Heartwood stub: lamp disk empty of structures (hex climate, not EmbassyYard).
    #[serde(default)]
    pub lamp_empty: bool,
}

impl HexClimateFile {
    pub fn from_parts(place: PlaceId, climate: ShardClimate, standing: ShardStanding) -> Self {
        let mut climate = climate;
        climate.hex_id = place.as_str().into();
        let mut standing = standing;
        standing.hex_id = place.as_str().into();
        Self {
            hex_id: place.as_str().into(),
            climate,
            standing,
            lamp_empty: place == PlaceId::Heartwood,
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// SAVE-VERSION-4, extended by SAVE-VERSION-6. The embedded standing and climate take their own v0 → v1 step; a newer stamp is refused.
    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        let mut file: Self = serde_json::from_str(raw)?;
        file.standing = file.standing.migrate()?;
        file.climate = file.climate.migrate()?;
        Ok(file)
    }

    /// SAVE-VERSION-4, extended by SAVE-VERSION-6. True when `raw` embeds a standing or climate stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        let Ok(j) = serde_json::from_str::<serde_json::Value>(raw) else { return false };
        let nested = |key: &str, now: u16| j.get(key).and_then(|n| n.get("v")?.as_u64()).is_some_and(|v| v > u64::from(now));
        nested("standing", SHARD_STANDING_V) || nested("climate", SHARD_CLIMATE_V)
    }
}

/// Last hex pointer (`powrush_hex_current.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrentHex {
    /// SAVE-VERSION-9. Absent reads as 0 (v0); `from_json` migrates it to `CURRENT_HEX_V`.
    #[serde(default)]
    pub v: u16,
    pub hex_id: String,
}

impl CurrentHex {
    pub fn new(place: PlaceId) -> Self {
        Self {
            v: CURRENT_HEX_V,
            hex_id: place.as_str().into(),
        }
    }

    pub fn place(&self) -> PlaceId {
        PlaceId::parse(&self.hex_id).unwrap_or(PlaceId::Sanctuary)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Self>(raw)?.migrate()
    }

    /// SAVE-VERSION-9. v0 → v1 is stamp-only: v1 is the v0 field plus `v`. A newer stamp is refused.
    fn migrate(mut self) -> Result<Self, serde_json::Error> {
        match self.v {
            0 => self.v = 1,
            CURRENT_HEX_V => {}
            _ => return Err(serde::de::Error::custom("current hex stamp is newer than this build")),
        }
        Ok(self)
    }

    /// SAVE-VERSION-9. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(CURRENT_HEX_V))
    }
}

/// Isolation law: no leak tick. gamma stays 0.
pub fn leak_tick_enabled() -> bool {
    ISOLATION_GAMMA != 0.0
}

/// Filename `powrush_hex_<id>.json` (user-dir basename).
pub fn hex_file_name(place: PlaceId) -> String {
    format!("{HEX_FILE_PREFIX}{}{HEX_FILE_SUFFIX}", place.as_str())
}

pub fn hex_file_path_in(dir: &Path, place: PlaceId) -> PathBuf {
    dir.join(hex_file_name(place))
}

/// Heartwood stub climate — empty tons/seeds, Peace defaults. Not a Sanctuary copy.
pub fn heartwood_stub_climate() -> ShardClimate {
    ShardClimate {
        hex_id: PlaceId::Heartwood.as_str().into(),
        tons_moved: 0,
        restored_count: 0,
        reserve_pool: 0,
        seed_u64: None,
        gen_epoch: None,
        ..ShardClimate::default()
    }
}

pub fn sanctuary_fresh_climate() -> ShardClimate {
    ShardClimate {
        hex_id: PlaceId::Sanctuary.as_str().into(),
        ..ShardClimate::default()
    }
}

/// Heartwood stub standing — lethal off, not copied from Sanctuary.
pub fn heartwood_stub_standing() -> ShardStanding {
    ShardStanding {
        hex_id: PlaceId::Heartwood.as_str().into(),
        declared_lethal: false,
        tariff_paid: 0,
        ..ShardStanding::default()
    }
}

pub fn sanctuary_fresh_standing() -> ShardStanding {
    ShardStanding {
        hex_id: PlaceId::Sanctuary.as_str().into(),
        ..ShardStanding::default()
    }
}

/// Display-only house cue. Spatial refuse is `heartwood_lamp::try_place_building`.
pub fn heartwood_lamp_empty(embassy: &Embassy) -> bool {
    !embassy.lamp_live
}

pub fn heartwood_stub_embassy() -> Embassy {
    Embassy {
        lamp_live: false,
        seated: false,
        ..Embassy::default()
    }
}

/// House embassy is house-level. Heartwood `lamp_empty` is hex climate, not a second seat.
pub fn house_embassy_on_place(house: &Embassy, place: PlaceId) -> Embassy {
    let _ = place;
    house.clone()
}

/// After confirm leave, keep the house HourTwoPack. Hex climate is a different file.
pub fn house_pack_after_leave(house: &HourTwoPack, dest: PlaceId) -> HourTwoPack {
    let _ = dest;
    house.clone()
}

/// Fresh stub disk for a place. Heartwood lamp empty; Sanctuary lamp not implied.
pub fn stub_hex_file(place: PlaceId) -> HexClimateFile {
    match place {
        PlaceId::Sanctuary => HexClimateFile::from_parts(
            place,
            sanctuary_fresh_climate(),
            sanctuary_fresh_standing(),
        ),
        PlaceId::Heartwood => {
            let mut file = HexClimateFile::from_parts(
                place,
                heartwood_stub_climate(),
                heartwood_stub_standing(),
            );
            file.lamp_empty = true;
            file
        }
        PlaceId::Depths => depths_stub_file(),
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => hub_stub_file(place),
    }
}

/// Fresh isolated Peace stub for a racial capital hub (empty stock, never a Sanctuary copy).
pub fn hub_stub_file(place: PlaceId) -> HexClimateFile {
    let climate = ShardClimate {
        hex_id: place.as_str().into(),
        tons_moved: 0,
        restored_count: 0,
        reserve_pool: 0,
        seed_u64: None,
        gen_epoch: None,
        ..ShardClimate::default()
    };
    let standing = ShardStanding {
        hex_id: place.as_str().into(),
        declared_lethal: false,
        tariff_paid: 0,
        ..ShardStanding::default()
    };
    HexClimateFile::from_parts(place, climate, standing)
}

/// Depths landing climate. Empty stock. Peace. Not a Sanctuary copy. Not Market.
pub fn depths_stub_climate() -> ShardClimate {
    ShardClimate {
        hex_id: PlaceId::Depths.as_str().into(),
        tons_moved: 0,
        restored_count: 0,
        reserve_pool: 0,
        seed_u64: None,
        gen_epoch: None,
        ..ShardClimate::default()
    }
}

pub fn depths_stub_standing() -> ShardStanding {
    ShardStanding {
        hex_id: PlaceId::Depths.as_str().into(),
        declared_lethal: false,
        tariff_paid: 0,
        ..ShardStanding::default()
    }
}

pub fn depths_stub_file() -> HexClimateFile {
    HexClimateFile::from_parts(
        PlaceId::Depths,
        depths_stub_climate(),
        depths_stub_standing(),
    )
}

/// One Peace turn. Not Market. Not a listen. Not a boot hex.
pub fn depths_is_one_turn() -> bool {
    true
}

pub fn depths_is_market() -> bool {
    false
}

pub fn depths_mesh_on_sanctuary() -> bool {
    false
}

pub fn new_game_writes_depths() -> bool {
    false
}

/// Dest climate for travel: existing disk, else stub. Never a copy of `from`.
pub fn load_or_stub_at(dir: &Path, dest: PlaceId) -> HexClimateFile {
    read_hex_at(dir, dest).unwrap_or_else(|| stub_hex_file(dest))
}

pub fn read_hex_at(dir: &Path, place: PlaceId) -> Option<HexClimateFile> {
    let raw = crate::cache_sandbox::read_bounded_file(
        &hex_file_path_in(dir, place),
        crate::cache_sandbox::SAVE_MAX_BYTES,
    )
    .ok()?;
    HexClimateFile::from_json(&raw).ok()
}

pub fn write_hex_at(dir: &Path, file: &HexClimateFile) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let place = PlaceId::parse(&file.hex_id).unwrap_or(PlaceId::Sanctuary);
    let json = file.to_json().unwrap_or_default();
    crate::cache_sandbox::atomic_bounded_write(
        &hex_file_path_in(dir, place),
        json.as_bytes(),
        crate::cache_sandbox::SAVE_MAX_BYTES,
    )
    .map_err(Into::into)
}

pub fn write_current_at(dir: &Path, place: PlaceId) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let json = CurrentHex::new(place).to_json().unwrap_or_default();
    crate::cache_sandbox::atomic_bounded_write(
        &dir.join(CURRENT_HEX_FILE),
        json.as_bytes(),
        crate::cache_sandbox::SAVE_MAX_BYTES,
    )
    .map_err(Into::into)
}

pub fn read_current_at(dir: &Path) -> Option<PlaceId> {
    let raw = crate::cache_sandbox::read_bounded_file(
        &dir.join(CURRENT_HEX_FILE),
        crate::cache_sandbox::SAVE_MAX_BYTES,
    )
    .ok()?;
    CurrentHex::from_json(&raw).ok().map(|c| c.place())
}

/// The error inside [`write_hex_named`]'s `Err` when a newer-stamped hex file on disk is kept (SAVE-VERSION-4/6).
#[derive(Debug)]
pub struct HexKeptNewer;

impl std::fmt::Display for HexKeptNewer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("newer hex standing stamp on disk; kept")
    }
}

impl std::error::Error for HexKeptNewer {}

/// True when `e` is the kept-newer case of [`write_hex_named`], not a failed write.
pub fn hex_write_kept_newer(e: &std::io::Error) -> bool {
    e.get_ref().is_some_and(|inner| inner.is::<HexKeptNewer>())
}

/// Write via U1 user-dir persist (`POWRUSH_USER_DIR` / OS user-data).
pub fn write_hex_named(file: &HexClimateFile) -> std::io::Result<()> {
    let place = PlaceId::parse(&file.hex_id).unwrap_or(PlaceId::Sanctuary);
    // SAVE-VERSION-4 — a hex file whose standing is stamped newer is not written over (live or `.bak`).
    // SAVE-VERSION-6 — the same guard covers a newer climate.
    if user_persist::read_named(&hex_file_name(place)).is_ok_and(|raw| HexClimateFile::stamp_is_newer(&raw)) {
        return Err(std::io::Error::other(HexKeptNewer));
    }
    let json = file
        .to_json()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    user_persist::write_named(&hex_file_name(place), json)
}

pub fn read_hex_named(place: PlaceId) -> Option<HexClimateFile> {
    let raw = user_persist::read_named(&hex_file_name(place)).ok()?;
    HexClimateFile::from_json(&raw).ok()
}

pub fn write_current_named(place: PlaceId) -> std::io::Result<()> {
    // SAVE-VERSION-9 — a pointer stamped newer than this build is not written over (live or `.bak`).
    if user_persist::read_named(CURRENT_HEX_FILE).is_ok_and(|raw| CurrentHex::stamp_is_newer(&raw)) {
        return Err(std::io::Error::other("newer current hex stamp on disk; kept"));
    }
    let json = CurrentHex::new(place)
        .to_json()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    user_persist::write_named(CURRENT_HEX_FILE, json)
}

pub fn read_current_named() -> Option<PlaceId> {
    let raw = user_persist::read_named(CURRENT_HEX_FILE).ok()?;
    CurrentHex::from_json(&raw).ok().map(|c| c.place())
}

/// Places list is live only after Settled + book.
pub fn places_eligible(settled: bool, book_held: bool) -> bool {
    settled && book_held
}

/// Hidden (`None`) without Settled+book. Callers may instead show *Not your charter*.
pub fn places_row_label(settled: bool, book_held: bool) -> Option<&'static str> {
    if places_eligible(settled, book_held) {
        Some(PLACES_ROW)
    } else {
        None
    }
}

/// Inert copy when a Places row is shown without the book.
pub fn places_inert_label(charter_live: bool) -> &'static str {
    wait_line_before_settled(charter_live)
}

pub fn places_row_or_inert(settled: bool, book_held: bool, charter_live: bool) -> &'static str {
    places_row_label(settled, book_held).unwrap_or_else(|| places_inert_label(charter_live))
}

/// Heartwood requires the book. Sanctuary is always the Peace yard.
pub fn may_enter(place: PlaceId, book_held: bool) -> bool {
    match place {
        PlaceId::Sanctuary => true,
        PlaceId::Heartwood => book_held,
        // One turn, after the book. Not a first-hour door.
        PlaceId::Depths => book_held,
        // Racial capital hubs require the book; interiors arrive in HUB-AMBROSIAN-1 / HUB-TAUN-1 / HUB-TBS-1.
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => book_held,
    }
}

/// Confirm leave. No-book / not Settled → *Not your charter*. Same place → no-op.
pub fn confirm_leave(
    settled: bool,
    book_held: bool,
    from: PlaceId,
    to: PlaceId,
) -> Result<PlaceId, TravelRefuse> {
    if !places_eligible(settled, book_held) || !may_enter(to, book_held) {
        return Err(TravelRefuse::NotYourCharter);
    }
    if from == to {
        return Err(TravelRefuse::SamePlace);
    }
    // Depths is one Peace landing. Leave only walks back to Sanctuary.
    if from == PlaceId::Depths && to != PlaceId::Sanctuary {
        return Err(TravelRefuse::NotYourCharter);
    }
    Ok(to)
}

/// Play always Sanctuary. Continue without book: Sanctuary. Continue + book: last hex.
pub fn boot_place(kind: BootKind, book_held: bool, last: Option<PlaceId>) -> PlaceId {
    match kind {
        BootKind::Play => PlaceId::Sanctuary,
        BootKind::Continue => {
            if !book_held {
                PlaceId::Sanctuary
            } else {
                match last {
                    Some(PlaceId::Heartwood) if book_held => PlaceId::Heartwood,
                    Some(PlaceId::Depths) if book_held => PlaceId::Depths,
                    Some(p) => p,
                    None => PlaceId::Sanctuary,
                }
            }
        }
    }
}

/// Isolate dest from source: never copy tons, seeds, or declared_lethal.
pub fn isolate_from_source(source: &HexClimateFile, dest: &mut HexClimateFile) {
    let _ = ISOLATION_GAMMA;
    if dest.hex_id == source.hex_id {
        return;
    }
    // A copied source blob still wearing the source hex_id is not dest climate.
    if dest.climate.hex_id == source.climate.hex_id {
        dest.climate.hex_id = dest.hex_id.clone();
        dest.climate.tons_moved = 0;
        dest.climate.restored_count = 0;
        dest.climate.seed_u64 = None;
        dest.climate.gen_epoch = None;
    }
    if dest.standing.hex_id == source.standing.hex_id {
        dest.standing.hex_id = dest.hex_id.clone();
        dest.standing.declared_lethal = false;
        dest.standing.tariff_paid = 0;
    }
}

/// Travel plan: write `from` climate, load dest stub-or-disk. Isolation applied.
pub fn plan_travel(
    settled: bool,
    book_held: bool,
    from: PlaceId,
    to: PlaceId,
    from_climate: &ShardClimate,
    from_standing: &ShardStanding,
    dest_existing: Option<HexClimateFile>,
) -> Result<(HexClimateFile, HexClimateFile), TravelRefuse> {
    let dest = confirm_leave(settled, book_held, from, to)?;
    let write_from = HexClimateFile::from_parts(from, from_climate.clone(), from_standing.clone());
    let dest_was_missing = dest_existing.is_none();
    let mut load_to = dest_existing.unwrap_or_else(|| stub_hex_file(dest));
    isolate_from_source(&write_from, &mut load_to);
    // Hard law: do not copy Sanctuary tons into Heartwood.
    if dest == PlaceId::Heartwood && from == PlaceId::Sanctuary && dest_was_missing {
        load_to.climate.tons_moved = 0;
        load_to.climate.restored_count = 0;
        load_to.climate.seed_u64 = None;
        load_to.standing.declared_lethal = false;
        load_to.lamp_empty = true;
    }
    if matches!(
        dest,
        PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity
    ) && dest_was_missing
    {
        load_to.climate.tons_moved = 0;
        load_to.climate.restored_count = 0;
        load_to.climate.seed_u64 = None;
        load_to.standing.declared_lethal = false;
        load_to.lamp_empty = false;
    }
    Ok((write_from, load_to))
}

/// Apply travel against a directory (tests / lab). Writes from-hex + current pointer.
pub fn apply_travel_at(
    dir: &Path,
    settled: bool,
    book_held: bool,
    from: PlaceId,
    to: PlaceId,
    from_climate: &ShardClimate,
    from_standing: &ShardStanding,
) -> Result<HexClimateFile, TravelRefuse> {
    let existing = read_hex_at(dir, to);
    let (write_from, load_to) = plan_travel(
        settled,
        book_held,
        from,
        to,
        from_climate,
        from_standing,
        existing,
    )?;
    let _ = write_hex_at(dir, &write_from);
    let _ = write_hex_at(dir, &load_to);
    let _ = write_current_at(dir, to);
    Ok(load_to)
}

/// Apply travel into the U1 user dir.
pub fn apply_travel_named(
    settled: bool,
    book_held: bool,
    from: PlaceId,
    to: PlaceId,
    from_climate: &ShardClimate,
    from_standing: &ShardStanding,
) -> Result<HexClimateFile, TravelRefuse> {
    let existing = read_hex_named(to);
    let (write_from, load_to) = plan_travel(
        settled,
        book_held,
        from,
        to,
        from_climate,
        from_standing,
        existing,
    )?;
    let _ = write_hex_named(&write_from);
    let _ = write_hex_named(&load_to);
    let _ = write_current_named(to);
    Ok(load_to)
}

/// After Places confirm and travel isolation: one Sanctuary→Heartwood-or-Depths arrival
/// with stock spends one crate and writes one dest ton via `on_haul`. Same place,
/// dest Sanctuary, or stock 0 are no-ops.
pub fn deliver_haul(from: PlaceId, dest: &mut HexClimateFile, fab: &mut Fabricator) -> bool {
    let to = PlaceId::parse(&dest.hex_id).unwrap_or(PlaceId::Sanctuary);
    if from != PlaceId::Sanctuary || from == to || to == PlaceId::Sanctuary {
        return false;
    }
    match to {
        PlaceId::Heartwood | PlaceId::Depths => {}
        PlaceId::Sanctuary | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {
            return false
        }
    }
    if !fab.take_crate() {
        return false;
    }
    dest.climate.on_haul();
    true
}

/// House week footer may sum tons + restored across hexes. Does not write into a hex.
pub fn house_week_footer(climates: &[ShardClimate]) -> WeekAudit {
    let tons: u32 = climates.iter().map(|c| c.tons_moved).sum();
    let restored: u32 = climates.iter().map(|c| c.restored_count).sum();
    let mut week = WeekAudit::default();
    week.sync_from_climate(tons, restored);
    week
}

/// Default new-game must not drop a Heartwood save.
pub fn new_game_writes_heartwood() -> bool {
    false
}

pub fn heartwood_file_present_in(dir: &Path) -> bool {
    hex_file_path_in(dir, PlaceId::Heartwood).exists()
}

/// Travel is a file, not a listen. Title Online stays grey.
pub fn travel_is_disk_only() -> bool {
    !default_client_listens()
        && !PowrushNet::Off.title_online_enabled()
        && !leak_tick_enabled()
        && ISOLATION_GAMMA == 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f_book_fixture::{fixture_is_not_default_door, F_BOOK_DATA_REL};
    use crate::house_name::HOUSE_PATH;
    use crate::pause_ledger_face::NOT_YOUR_CHARTER;
    use crate::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};
    use crate::user_persist::{is_f_book_fixture_dir, persist_file_name};

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "powrush-u2-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            tag
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    #[test]
    fn play_first_hands_always_sanctuary() {
        assert_eq!(
            boot_place(BootKind::Play, false, None),
            PlaceId::Sanctuary
        );
        assert_eq!(
            boot_place(BootKind::Play, true, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
        assert_eq!(PlaceId::default(), PlaceId::Sanctuary);
    }

    #[test]
    fn continue_without_book_boots_sanctuary() {
        assert_eq!(
            boot_place(BootKind::Continue, false, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
        assert_eq!(
            boot_place(BootKind::Continue, false, None),
            PlaceId::Sanctuary
        );
        assert!(!may_enter(PlaceId::Heartwood, false));
        assert_eq!(
            confirm_leave(true, false, PlaceId::Sanctuary, PlaceId::Heartwood),
            Err(TravelRefuse::NotYourCharter)
        );
    }

    #[test]
    fn continue_with_book_may_load_last_hex() {
        assert_eq!(
            boot_place(BootKind::Continue, true, Some(PlaceId::Heartwood)),
            PlaceId::Heartwood
        );
        assert_eq!(
            boot_place(BootKind::Continue, true, Some(PlaceId::Sanctuary)),
            PlaceId::Sanctuary
        );
        assert!(may_enter(PlaceId::Heartwood, true));
    }

    #[test]
    fn places_hidden_or_inert_without_book() {
        assert!(!places_eligible(false, false));
        assert!(!places_eligible(true, false));
        assert!(!places_eligible(false, true));
        assert!(places_eligible(true, true));
        assert_eq!(places_row_label(false, false), None);
        assert_eq!(places_row_label(true, false), None);
        assert_eq!(places_row_or_inert(false, false, false), NOT_YOUR_CHARTER);
        assert_eq!(places_row_label(true, true), Some(PLACES_ROW));
    }

    #[test]
    fn no_book_cannot_enter_heartwood() {
        let dir = scratch("nobook");
        let mut climate = sanctuary_fresh_climate();
        climate.tons_moved = 4;
        let standing = sanctuary_fresh_standing();
        let err = apply_travel_at(
            &dir,
            false,
            false,
            PlaceId::Sanctuary,
            PlaceId::Heartwood,
            &climate,
            &standing,
        );
        assert_eq!(err, Err(TravelRefuse::NotYourCharter));
        assert!(!heartwood_file_present_in(&dir));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn book_path_writes_hex_and_loads_stub() {
        let dir = scratch("book");
        let mut climate = sanctuary_fresh_climate();
        climate.tons_moved = 5;
        climate.restored_count = 2;
        climate.seed_u64 = Some(99);
        let mut standing = sanctuary_fresh_standing();
        standing.declared_lethal = true;
        let loaded = apply_travel_at(
            &dir,
            true,
            true,
            PlaceId::Sanctuary,
            PlaceId::Heartwood,
            &climate,
            &standing,
        )
        .expect("travel");
        assert!(hex_file_path_in(&dir, PlaceId::Sanctuary).exists());
        assert!(hex_file_path_in(&dir, PlaceId::Heartwood).exists());
        assert_eq!(read_current_at(&dir), Some(PlaceId::Heartwood));
        let written = read_hex_at(&dir, PlaceId::Sanctuary).unwrap();
        assert_eq!(written.climate.tons_moved, 5);
        assert_eq!(loaded.climate.hex_id, "heartwood");
        assert_eq!(loaded.climate.tons_moved, 0, "do not copy Sanctuary tons");
        assert_eq!(loaded.climate.restored_count, 0);
        assert!(loaded.climate.seed_u64.is_none());
        assert!(!loaded.standing.declared_lethal);
        assert!(loaded.lamp_empty);
        assert_eq!(loaded.climate.hex_id, PlaceId::Heartwood.as_str());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn travel_writes_user_dir_hex_file_name() {
        assert_eq!(hex_file_name(PlaceId::Sanctuary), "powrush_hex_sanctuary.json");
        assert_eq!(hex_file_name(PlaceId::Heartwood), "powrush_hex_heartwood.json");
        assert_eq!(
            persist_file_name(&hex_file_name(PlaceId::Sanctuary)),
            "powrush_hex_sanctuary.json"
        );
        assert_eq!(
            persist_file_name("data/powrush_hex_heartwood.json"),
            "powrush_hex_heartwood.json"
        );
        assert_eq!(CURRENT_HEX_FILE, "powrush_hex_current.json");
    }

    #[test]
    fn gamma_stays_zero_no_leak_tick() {
        assert_eq!(ISOLATION_GAMMA, 0.0);
        assert!(!leak_tick_enabled());
        assert!(travel_is_disk_only());
    }

    #[test]
    fn f_book_fixture_is_not_the_default_door() {
        assert!(fixture_is_not_default_door());
        assert_ne!(F_BOOK_DATA_REL, "data");
        assert!(!HOUSE_PATH.contains("f-book"));
        let os = user_persist::os_user_data_dir();
        assert!(!is_f_book_fixture_dir(&os));
        assert!(!hex_file_name(PlaceId::Heartwood).contains("f-book"));
    }

    #[test]
    fn new_game_does_not_drop_heartwood_save() {
        assert!(!new_game_writes_heartwood());
        let dir = scratch("fresh");
        assert!(!heartwood_file_present_in(&dir));
        assert!(!persist_files_include_heartwood(&dir));
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repo root");
        assert!(
            !root.join("data").join(hex_file_name(PlaceId::Heartwood)).exists(),
            "repo data/ must not ship a Heartwood save"
        );
        assert!(!root.join("data").join(CURRENT_HEX_FILE).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    fn persist_files_include_heartwood(dir: &Path) -> bool {
        dir.join(hex_file_name(PlaceId::Heartwood)).exists()
    }

    #[test]
    fn house_week_footer_may_sum_without_copying_into_heartwood() {
        let mut sanctuary = sanctuary_fresh_climate();
        sanctuary.tons_moved = 3;
        sanctuary.restored_count = 1;
        let heartwood = heartwood_stub_climate();
        assert_eq!(heartwood.tons_moved, 0);
        let week = house_week_footer(&[sanctuary.clone(), heartwood.clone()]);
        assert_eq!(week.tons_moved, 3);
        assert_eq!(week.restored_count, 1);
        assert_eq!(heartwood.tons_moved, 0);
        assert!(week.slab_line().contains("3 tons"));
        assert!(week.slab_line().contains("1 restored"));
    }

    #[test]
    fn heartwood_stub_is_peace_e_lamp_empty() {
        assert_eq!(PlaceId::Heartwood.peace_hex(), HexFlag::Peace);
        assert_eq!(PlaceId::Sanctuary.peace_hex(), HexFlag::Peace);
        let embassy = heartwood_stub_embassy();
        assert!(heartwood_lamp_empty(&embassy));
        assert!(!embassy.lamp_live);
        let stub = stub_hex_file(PlaceId::Heartwood);
        assert!(stub.lamp_empty);
        assert_eq!(stub.climate.tons_moved, 0);
    }

    #[test]
    fn title_online_stays_grey() {
        assert!(!PowrushNet::Off.title_online_enabled());
        assert!(!PowrushNet::Localhost.title_online_enabled());
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!default_client_listens());
        assert!(travel_is_disk_only());
    }

    #[test]
    fn hex_file_roundtrip_reuses_climate_shape() {
        let mut climate = sanctuary_fresh_climate();
        climate.on_lane();
        climate.on_mend();
        let standing = sanctuary_fresh_standing();
        let file = HexClimateFile::from_parts(PlaceId::Sanctuary, climate.clone(), standing);
        let back = HexClimateFile::from_json(&file.to_json().unwrap()).unwrap();
        assert_eq!(back.climate.tons_moved, 1);
        assert_eq!(back.climate.restored_count, 1);
        assert_eq!(back.hex_id, "sanctuary");
        assert!(!back.standing.declared_lethal);
    }

    #[test]
    fn same_place_confirm_is_noop() {
        assert_eq!(
            confirm_leave(true, true, PlaceId::Sanctuary, PlaceId::Sanctuary),
            Err(TravelRefuse::SamePlace)
        );
    }

    #[test]
    fn depths_is_one_peace_landing_not_market_or_listen() {
        assert!(depths_is_one_turn());
        assert!(!depths_is_market());
        assert!(!depths_mesh_on_sanctuary());
        assert!(!new_game_writes_depths());
        assert_eq!(PlaceId::Depths.peace_hex(), HexFlag::Peace);
        assert_eq!(hex_file_name(PlaceId::Depths), "powrush_hex_depths.json");
        assert!(!may_enter(PlaceId::Depths, false));
        assert_eq!(
            confirm_leave(true, false, PlaceId::Sanctuary, PlaceId::Depths),
            Err(TravelRefuse::NotYourCharter)
        );
        assert_eq!(
            confirm_leave(true, true, PlaceId::Sanctuary, PlaceId::Depths),
            Ok(PlaceId::Depths)
        );
        assert_eq!(
            confirm_leave(true, true, PlaceId::Depths, PlaceId::Heartwood),
            Err(TravelRefuse::NotYourCharter)
        );
        assert_eq!(
            confirm_leave(true, true, PlaceId::Depths, PlaceId::Sanctuary),
            Ok(PlaceId::Sanctuary)
        );
        assert_eq!(
            boot_place(BootKind::Play, true, Some(PlaceId::Depths)),
            PlaceId::Sanctuary
        );
        let stub = depths_stub_file();
        assert_eq!(stub.climate.tons_moved, 0);
        assert!(!stub.standing.declared_lethal);
        assert!(travel_is_disk_only());
        assert_eq!(ISOLATION_GAMMA, 0.0);
    }

    #[test]
    fn depths_landing_does_not_copy_stock_or_drop_a_new_game_file() {
        let dir = scratch("depths");
        let mut climate = sanctuary_fresh_climate();
        climate.tons_moved = 7;
        climate.seed_u64 = Some(3);
        let mut standing = sanctuary_fresh_standing();
        standing.declared_lethal = true;
        let loaded = apply_travel_at(
            &dir,
            true,
            true,
            PlaceId::Sanctuary,
            PlaceId::Depths,
            &climate,
            &standing,
        )
        .expect("depths");
        assert_eq!(loaded.climate.hex_id, "depths");
        assert_eq!(loaded.climate.tons_moved, 0);
        assert!(loaded.climate.seed_u64.is_none());
        assert!(!loaded.standing.declared_lethal);
        assert_eq!(read_current_at(&dir), Some(PlaceId::Depths));
        let back = apply_travel_at(
            &dir,
            true,
            true,
            PlaceId::Depths,
            PlaceId::Sanctuary,
            &loaded.climate,
            &loaded.standing,
        )
        .expect("home");
        assert_eq!(back.hex_id, "sanctuary");
        assert!(!new_game_writes_depths());
        assert!(read_hex_at(&dir, PlaceId::Depths).is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn house_book_and_embassy_survive_heartwood_leave_and_sanctuary_return() {
        use crate::f_book_fixture::load_f_book_disk;

        let dir = scratch("book-survive");
        let (house, climate, standing, _week, _name) = load_f_book_disk();
        assert!(house.complete && house.hour_three_complete && house.embassy.seated);
        let house_embassy = house.embassy.clone();

        let loaded = apply_travel_at(
            &dir,
            house.complete,
            house.hour_three_complete,
            PlaceId::Sanctuary,
            PlaceId::Heartwood,
            &climate,
            &standing,
        )
        .expect("leave Heartwood");
        assert!(loaded.lamp_empty);
        assert!(!loaded.standing.declared_lethal);
        assert_eq!(loaded.climate.hex_id, PlaceId::Heartwood.as_str());

        // Fail beat: persist_pack used to swap the stub into the house pack
        // then mark_hour_three (requires seated) cleared the book.
        let mut persist = house.clone();
        persist.embassy = heartwood_stub_embassy();
        persist.keep_house_book_over_hex_stub(&house);
        persist.mark_hour_three();
        assert!(
            persist.hour_three_complete,
            "travel must not drop hour_three_complete"
        );
        assert!(
            persist.embassy.seated,
            "house embassy seat must survive the Heartwood stub"
        );
        assert_eq!(persist.embassy, house_embassy);
        assert!(places_eligible(persist.complete, persist.hour_three_complete));
        assert_eq!(
            house_embassy_on_place(&house_embassy, PlaceId::Heartwood),
            house_embassy
        );
        assert_eq!(
            house_pack_after_leave(&house, PlaceId::Heartwood).embassy,
            house_embassy
        );

        let hour_path = dir.join("powrush_hour_two.json");
        fs::write(
            &hour_path,
            serde_json::to_string_pretty(&persist).expect("house json"),
        )
        .expect("write house");
        let on_stub = HourTwoPack::from_json(&fs::read_to_string(&hour_path).expect("read house"));
        assert!(on_stub.hour_three_complete && on_stub.embassy.seated);
        assert!(places_eligible(on_stub.complete, on_stub.hour_three_complete));

        let back = apply_travel_at(
            &dir,
            persist.complete,
            persist.hour_three_complete,
            PlaceId::Heartwood,
            PlaceId::Sanctuary,
            &heartwood_stub_climate(),
            &heartwood_stub_standing(),
        )
        .expect("return Sanctuary");
        assert_eq!(back.hex_id, PlaceId::Sanctuary.as_str());
        assert!(!back.standing.declared_lethal);

        let mut persist_back = persist.clone();
        persist_back.embassy = house_embassy_on_place(&persist.embassy, PlaceId::Sanctuary);
        persist_back.keep_house_book_over_hex_stub(&persist);
        persist_back.mark_hour_three();
        assert!(persist_back.hour_three_complete);
        assert!(persist_back.embassy.seated);
        assert!(places_eligible(
            persist_back.complete,
            persist_back.hour_three_complete
        ));
        fs::write(
            &hour_path,
            serde_json::to_string_pretty(&persist_back).expect("house json"),
        )
        .expect("rewrite house");
        let returned = HourTwoPack::from_json(&fs::read_to_string(&hour_path).expect("reread"));
        assert!(returned.hour_three_complete && returned.embassy.seated);
        assert_eq!(returned.embassy, house_embassy);

        let hw = read_hex_at(&dir, PlaceId::Heartwood).expect("heartwood hex");
        assert!(hw.lamp_empty);
        assert!(!hw.standing.declared_lethal);
        assert_eq!(read_current_at(&dir), Some(PlaceId::Sanctuary));
        let _ = fs::remove_dir_all(&dir);
    }

    use crate::fabricator::Fabricator;

    /// HL1 — Sanctuary → Heartwood / Depths with stock delivers one dest ton via `on_haul`; refusals write nothing.
    #[test]
    fn hl1_sanctuary_arrival_delivers_one_crate_as_one_ton() {
        let mut home = sanctuary_fresh_climate();
        home.tons_moved = 3;
        for to in [PlaceId::Heartwood, PlaceId::Depths] {
            let copied = HexClimateFile { hex_id: to.as_str().into(), climate: home.clone(), ..stub_hex_file(to) };
            let (src, mut dest) = plan_travel(true, true, PlaceId::Sanctuary, to, &home, &sanctuary_fresh_standing(), Some(copied)).unwrap();
            let (stub, mut fab) = (dest.clone(), Fabricator { crate_stock: 1, ..Fabricator::default() });
            assert_eq!(stub.climate.tons_moved, 0);
            assert!(deliver_haul(PlaceId::Sanctuary, &mut dest, &mut fab));
            assert_eq!((&fab, src.climate.tons_moved), (&Fabricator::default(), 3));
            let climate = ShardClimate { tons_moved: 1, updated_at: stub.climate.updated_at + 1, ..stub.climate.clone() };
            assert_eq!(dest, HexClimateFile { climate, ..stub });
            let after = dest.clone();
            assert!(!deliver_haul(PlaceId::Sanctuary, &mut dest, &mut fab));
            assert_eq!(dest, after);
        }
        for (from, to) in [(PlaceId::Heartwood, PlaceId::Heartwood), (PlaceId::Heartwood, PlaceId::Depths), (PlaceId::Sanctuary, PlaceId::Sanctuary), (PlaceId::Depths, PlaceId::Sanctuary)] {
            let (mut dest, mut fab) = (stub_hex_file(to), Fabricator { crate_stock: 1, ..Fabricator::default() });
            assert!(!deliver_haul(from, &mut dest, &mut fab) && fab.crate_stock == 1);
        }
    }

    /// HL3 (H3) — dest hex, House sum and HourTwo `crate_stock: 0` round-trip after delivery.
    #[test]
    fn hl3_delivered_ton_round_trips_on_disk_and_in_hour_two() {
        let dir = scratch("haul");
        let mut home = sanctuary_fresh_climate();
        home.tons_moved = 1;
        let mut fab = Fabricator { crate_stock: 1, ..Fabricator::default() };
        let mut dest = apply_travel_at(&dir, true, true, PlaceId::Sanctuary, PlaceId::Heartwood, &home, &sanctuary_fresh_standing()).unwrap();
        assert!(deliver_haul(PlaceId::Sanctuary, &mut dest, &mut fab));
        write_hex_at(&dir, &dest).unwrap();
        let (hw, src) = (read_hex_at(&dir, PlaceId::Heartwood).unwrap(), read_hex_at(&dir, PlaceId::Sanctuary).unwrap());
        assert_eq!((hw.climate.tons_moved, src.climate.tons_moved, &hw), (1, 1, &dest));
        assert_eq!(house_week_footer(&[src.climate, hw.climate]).tons_and_restored(), (2, 0));
        let json = serde_json::to_string_pretty(&HourTwoPack { fabricator: fab.clone(), ..Default::default() }).unwrap();
        assert!(json.contains(r#""crate_stock": 0"#), "{json}");
        assert_eq!(HourTwoPack::from_json(&json).fabricator, fab);
        let _ = fs::remove_dir_all(&dir);
    }

    /// HL4 — hour with carried stock holds; travel alone never writes a dest ton on first stub land.
    #[test]
    fn hl4_hour_holds_and_travel_alone_writes_no_ton() {
        let (mut house, mut climate, standing, _, _) = crate::f_book_fixture::load_f_book_disk();
        house.fabricator.crate_stock = 2;
        house.mark_complete();
        house.mark_hour_three();
        let back = HourTwoPack::from_json(&serde_json::to_string(&house).unwrap());
        assert_eq!((back.complete, back.hour_three_complete, back.fabricator.crate_stock), (true, true, 2));
        climate.tons_moved = 4;
        let dir = scratch("hl4");
        for to in [PlaceId::Heartwood, PlaceId::Depths] {
            let landed = apply_travel_at(&dir, true, true, PlaceId::Sanctuary, to, &climate, &standing).unwrap();
            assert_eq!((landed.climate.tons_moved, landed.climate.restored_count), (0, 0));
            assert!(apply_travel_at(&dir, true, true, to, PlaceId::Sanctuary, &landed.climate, &landed.standing).is_ok());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// CARD SAVE-VERSION-9 — a pointer written before stamping (no `"v"`) is v0 and reads through the real
    /// reader; a save stamps v1; a newer stamp is refused, so the reader shows no pointer.
    #[test]
    fn save_version_9_current_hex_v0_migrates_and_newer_stamp_is_refused() {
        let v0 = "{\n  \"hex_id\": \"heartwood\"\n}";
        let raw: serde_json::Value = serde_json::from_str(v0).unwrap();
        raw.get("hex_id").expect("hex_id");
        assert!(raw.get("v").is_none(), "pre-stamp file is v0");
        let stamped = |v: u64| {
            let mut n = raw.clone();
            n["v"] = v.into();
            serde_json::to_string_pretty(&n).unwrap()
        };
        let place = |s: &str| CurrentHex::from_json(s).ok().map(|c| c.place());
        assert_eq!((place(v0), place(&stamped(0)), place(&stamped(1))), (Some(PlaceId::Heartwood), Some(PlaceId::Heartwood), Some(PlaceId::Heartwood)), "v0, v=0 and v=1 load");
        assert_eq!(place(&stamped(2)), None, "newer stamp is refused");
        assert!(CurrentHex::from_json(&stamped(2)).is_err());
        let out: serde_json::Value = serde_json::from_str(&CurrentHex::new(PlaceId::Depths).to_json().unwrap()).unwrap();
        assert_eq!((out.get("v").and_then(|v| v.as_u64()), out.get("hex_id").and_then(|h| h.as_str())), (Some(1), Some("depths")), "new pointer stamps v1");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&CurrentHex::from_json(v0).unwrap().to_json().unwrap()).unwrap()["v"], 1, "v0 round-trips as v1");
        let dir = scratch("sv9");
        let file = dir.join(CURRENT_HEX_FILE);
        fs::write(&file, v0).unwrap();
        assert_eq!(read_current_at(&dir), Some(PlaceId::Heartwood), "v0 file");
        write_current_at(&dir, PlaceId::Depths).unwrap();
        let live: serde_json::Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(live["v"], 1, "write stamps v1");
        assert_eq!(read_current_at(&dir), Some(PlaceId::Depths));
        fs::write(&file, stamped(2)).unwrap();
        assert_eq!(read_current_at(&dir), None, "newer file shows no pointer");
        let _ = fs::remove_dir_all(&dir);
    }

    /// HL5 / PLACE-ID-HUBS-1 - six PlaceId variants (3 Earth local hexes + TheWell, Taun, BroodSpire);
    /// the House bill still speaks tons and restored only.
    #[test]
    fn hl5_three_places_and_the_house_bill_stays_tons_and_restored() {
        let src = include_str!("hex_travel.rs").split("#[cfg(test)]").next().unwrap();
        let places = src.split("pub enum PlaceId {").nth(1).unwrap().split('}').next().unwrap();
        assert_eq!(
            (places.matches(',').count(), LOCAL_HEXES.len(), ALL_PLACES.len()),
            (7, 3, 7),
            "{places}"
        );
        let mut depths = depths_stub_climate();
        depths.tons_moved = 1;
        let line = crate::pause_ledger_face::house_week_line(&house_week_footer(&[sanctuary_fresh_climate(), depths]));
        assert_eq!(line, "House week · 1 tons · 0 restored");
    }

    #[test]
    fn scs2_hex_travel_rejects_symlink_and_oversize() {
        let dir = scratch("scs2-hex");
        let place = PlaceId::Sanctuary;
        let path = hex_file_path_in(&dir, place);
        let target = dir.join("real-hex.json");
        let file = stub_hex_file(place);
        fs::write(&target, file.to_json().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        assert!(read_hex_at(&dir, place).is_none(), "symlink hex file is refused");
        let err = write_hex_at(&dir, &file).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(&target).unwrap(), file.to_json().unwrap());
        let _ = fs::remove_file(&path);

        let big = dir.join("powrush_hex_current.json");
        fs::write(&big, vec![b'x'; (crate::cache_sandbox::SAVE_MAX_BYTES as usize) + 8]).unwrap();
        assert!(read_current_at(&dir).is_none(), "oversize current hex is refused");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pih1_six_place_ids_immutable_originals_and_canon_names() {
        assert_eq!(ALL_PLACES.len(), 7);
        assert_eq!(
            LOCAL_HEXES,
            [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths]
        );
        assert_eq!(ORBITAL_HUBS, [PlaceId::Taun, PlaceId::BroodSpire]);

        // Existing 3 Earth hubs keep immutable save strings, display names, and chip names.
        assert_eq!(
            (
                PlaceId::Sanctuary.as_str(),
                PlaceId::Sanctuary.display_name(),
                PlaceId::Sanctuary.chip_name(),
            ),
            ("sanctuary", "Sanctuary", "Sanctuary Prime")
        );
        assert_eq!(
            (
                PlaceId::Heartwood.as_str(),
                PlaceId::Heartwood.display_name(),
                PlaceId::Heartwood.chip_name(),
            ),
            ("heartwood", "Heartwood", "Heartwood")
        );
        assert_eq!(
            (
                PlaceId::Depths.as_str(),
                PlaceId::Depths.display_name(),
                PlaceId::Depths.chip_name(),
            ),
            ("depths", "Depths", "Depths")
        );

        // 3 new racial capital hubs match HUB-CANON-DOCS-1 canon names.
        assert_eq!(PlaceId::TheWell.as_str(), "the_well");
        assert_eq!(PlaceId::TheWell.display_name(), "The Well");
        assert_ne!(PlaceId::TheWell.display_name(), "Harmonic Well");
        assert_eq!(PlaceId::parse("Harmonic Well"), None);
        assert_eq!(PlaceId::parse("harmonic_well"), None);

        assert_eq!(PlaceId::Taun.as_str(), "taun");
        assert_eq!(PlaceId::Taun.display_name(), "TAUN");
        assert_eq!(PlaceId::Taun.full_title(), "The Auroral Unification Nexus");

        assert_eq!(PlaceId::BroodSpire.as_str(), "brood_spire");
        assert_eq!(PlaceId::BroodSpire.display_name(), "The Brood Spire");
        assert_eq!(PlaceId::parse("tbs"), Some(PlaceId::BroodSpire));

        for p in LOCAL_HEXES {
            assert!(p.is_earth_local_hex());
            assert!(!p.is_orbital());
        }
        assert!(!PlaceId::TheWell.is_orbital());
        assert!(PlaceId::Taun.is_orbital());
        assert!(PlaceId::BroodSpire.is_orbital());
        assert_eq!(PlaceId::StalactiteCity.as_str(), "stalactite_city");
        assert_eq!(PlaceId::StalactiteCity.display_name(), "Stalactite City");
        assert!(!PlaceId::StalactiteCity.is_orbital());
    }

    #[test]
    fn pih1_old_save_compat_and_lenient_unknown_fallback() {
        // Legacy v0 and v1 CurrentHex saves for the 3 original hubs load identically.
        for (raw, expected) in [
            (r#"{"hex_id":"sanctuary"}"#, PlaceId::Sanctuary),
            (r#"{"hex_id":"local-hex"}"#, PlaceId::Sanctuary),
            (r#"{"v":1,"hex_id":"heartwood"}"#, PlaceId::Heartwood),
            (r#"{"v":1,"hex_id":"depths"}"#, PlaceId::Depths),
        ] {
            let cur = CurrentHex::from_json(raw).expect("legacy current hex parses");
            assert_eq!(cur.place(), expected, "raw={raw}");
        }

        // Unknown / future PlaceId strings fall back safely to Sanctuary in both CurrentHex and serde.
        for unknown in ["crystal_spires_future", "unknown_future_hub", "Harmonic Well", ""] {
            let cur_json = format!(r#"{{"v":1,"hex_id":"{unknown}"}}"#);
            let cur = CurrentHex::from_json(&cur_json).expect("lenient current hex");
            assert_eq!(cur.place(), PlaceId::Sanctuary, "unknown={unknown}");

            let direct: PlaceId = serde_json::from_str(&format!(r#""{unknown}""#))
                .expect("lenient PlaceId serde");
            assert_eq!(direct, PlaceId::Sanctuary, "serde unknown={unknown}");
        }
    }

    #[test]
    fn pih1_new_hubs_save_load_round_trip_and_isolation() {
        let dir = scratch("pih1-hubs-rt");
        let mut from_climate = sanctuary_fresh_climate();
        from_climate.tons_moved = 42;
        from_climate.restored_count = 7;
        from_climate.seed_u64 = Some(999);
        let mut from_standing = sanctuary_fresh_standing();
        from_standing.declared_lethal = true;

        for hub in [PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            // Direct serde round-trip.
            let encoded = serde_json::to_string(&hub).expect("serialize PlaceId");
            let decoded: PlaceId = serde_json::from_str(&encoded).expect("deserialize PlaceId");
            assert_eq!(decoded, hub);

            // CurrentHex disk round-trip.
            write_current_at(&dir, hub).expect("write current hub");
            assert_eq!(read_current_at(&dir), Some(hub));

            // Travel plan + disk hex round-trip stays isolated from Sanctuary counters.
            let loaded = apply_travel_at(
                &dir,
                true,
                true,
                PlaceId::Sanctuary,
                hub,
                &from_climate,
                &from_standing,
            )
            .expect("travel to hub");
            assert_eq!(loaded.hex_id, hub.as_str());
            assert_eq!(loaded.climate.tons_moved, 0);
            assert_eq!(loaded.climate.restored_count, 0);
            assert_eq!(loaded.climate.seed_u64, None);
            assert!(!loaded.standing.declared_lethal);

            let disk = read_hex_at(&dir, hub).expect("read hub hex from disk");
            assert_eq!(disk.hex_id, hub.as_str());
            assert_eq!(disk.climate.tons_moved, 0);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}


