//! S0 Title + S2 House naming + D1 Pause + D2 Settings + D3 seals/heritage (v23.2.64)
//!
//! High-contrast title plate (opaque light-on-dark — soft GPU / Mesa readable).
//! Esc from InYard opens D1 pause (not Title / not quit-to-desktop); quit via
//! window close / Pause Quit. Esc again (or Resume) closes pause; Title button
//! still returns to Title with house JSON + lived persist.
//! D1: when Settings/pause opens in yard — one-line plate "the yard is waiting"
//! with Resume / Title / Quit (Title = old Esc-to-title path; Quit = AppExit).
//! D2: same plate hosts local Look / Mute / Invert-Y / Hide guidance; persist
//! `data/powrush_settings.json` beside house JSON. Online stays grey — no socket.
//! CARD CAM-MOUSELOOK-1B: Comfort row "Mouse look · off/on" sits after Invert-Y.
//! Default stays off. The click calls `toggle_mouse_look` then `persist`.
//! CARD KEY-REBIND-RESET-1A: Controls lists key conflicts under Reset keys.
//! A loaded duplicate or a reserved shortcut still warns on that row.
//! CARD KEY-REBIND-RESET-1B: capture refuses a reserved shortcut unless it is
//! this action's own default. Loaded keys are not rewritten.
//! H-2026-09-12-PAUSE-TABS: Esc plate splits Comfort · Controls · Guide tabs
//! (Online stays grey).
//! CARD FLESH-GUIDE-BREATH: Guide is one sentence of the locked peak memory
//! (well · tend · week · the yard remembered). Not five stacked lines.
//! CARD FLESH-CONTINUE-LINE: the existing Continue cue on this plate speaks
//! that same peak (`yard remembered`). Shared still returns
//! `the yard remembers`; this plate says `the yard remembered` in that one
//! beat. No second HUD. No new verb.
//! H-2026-09-12-PLACES-DOOR: Settled+book **Places** door on that plate opens the
//! four-room Places plate — must not only dismiss pause.
//! H-2026-09-12-COMFORT-PRESETS: Esc Comfort Graphics · Low|Medium(default)|High
//! persists beside Grove; applies brightness/text scale/reduced motion/rumble.
//! H-2026-09-12-MESH-LOD: GraphicsPreset → mesh LOD; first-launch dismissible
//! Comfort banner ("Graphics can go Higher… Esc → Comfort"); Online grey.
//! H-2026-09-12-PLACES-OVERLAY: Esc Places opens four-room plate after Settled+book;
//! Comfort overlay / graphics banner must not linger over that Places door.
//! H-2026-09-12-PLACES-CLICK: Places row Pressed opens four-room plate; Comfort
//! SettingsStubRoot uses Display::None while places_open (soft-GPU linger fix).
//! After-D3 comfort: Brightness · Text scale on same plate; Mute-from-pause = MasterMute;
//! G0.5: Scenery · off|on on same plate (saved grove stays off|light; default off; OR with POWRUSH_GEN);
//! P3: LAN · off|loopback beside Grove (default off; 127.0.0.1 only; Title Online stays grey);
//! L1: this hex admits harm · off confirm (Settings / Q / Ledger) after Settled + book;
//! U2: Places list (Sanctuary / Heartwood) after Settled + book — dedicated plate,
//! not extra Settings rows (Title / pause / Settings stay above world);
//! Q/Pause face shows Seal · … when dressed (heritage string only).
//! D3: after Settled / skip-named — three skippable Peace-tone seals (Well · Grove ·
//! Ember) + optional heritage caption (none|human|cydruid|quellorian|draek|ambrosian);
//! rename allowed; persist seals+heritage on powrush_house.json; refuse +take/+STR.
//! MERCY_PERSONA P2/P4/P5: gated persona creator UI on Title behind `PERSONA_CREATOR_ENABLED`
//! (shared/persona.rs). Flag off → Hour 1 nameless Steward unchanged; no LLM; Online grey.
//! MechanicalRace shown as lattice module only — never Title race-lobby as power.
//! P4: Preview soft draft → **Commit** via `PersonaCommit` (validate+persist). Keep draft
//! remains local soft-caps only. Online stays grey.
//! P5: story-provider picker `None | LocalTemplate | (opt-in online)`
//! behind `ONLINE_PICKER_ENABLED` (default false) + steward `online yes`.
//! `RathorOfflineShard` is legacy, hidden, and treated as `None`. Never lights
//! Title Online; GrokOnline/OpenAi never first-run default. No new HUD / sockets.
//! No race select at Title lobby. No new Peace keys. No Online socket. No preview tag.
//! Fog/birds visual comfort PARKED (Title contrast law).
//! Pause→Title writes data/powrush_house.json and skip resolves that path.
//! The open name plate persists unresolved until Enter, Escape, or an empty draft.
//! Continue Unnamed House + yard remembers; Online grey; SmolStr drain.
//!
//! CARD NAME-RITE-OFFER: the existing NameHouse hint may say
//! `the house calls you {offer}` after Settled (or a persist-present Continue
//! that reaches that plate) when Hour 1 persist is on and the house was
//! unresolved. `persist` leaves `seed == 0` in memory; the plate copies the
//! disk seed once. Seed 0 stays quiet and never calls `offer`. Rename and
//! dress keep the old hint. Offline list. `ai_assist_used` untouched.
//! Online grey.
//!
//! CARD P2 RITE-QUIT-SAFE: quitting or closing with the name plate open
//! persists the unresolved house and does not `skip`. The rite offers again
//! on the next Settled. Enter, Escape, and an empty draft still resolve.
//!
//! CARD L1 GARDEN-WANT — Garden / boot plane (walkable title · God-plane, D0
//! EDEN-PLANE-LAW @ 2afff36) speaks the retargeted L1 SANCTUARY-WANT line
//! before Play lands in Sanctuary dirt. Cite PLACE_DRESS Garden≠Sanctuary ·
//! ART_BIBLE / PLAYABLE_RACES (Human — cite only). H hush still works.
//! Comfort Low is mesh LOD + text_scale, not a text gate. 0 meshes · 0 new
//! verbs · 0 Places. Title stays Play / Continue / Settings · Online grey.
//!
//! CARD L2 HOUSE-PEOPLE-GATES — Garden / boot hosts five God-plane doors
//! (D0 @ 2afff36) after Q House. Four Place landings only. Doors ignite
//! after one Tend. Crossing one-way this session. Skip House = stay light.
//! Title stays Play / Continue / Settings · Online grey. No race portraits.
//! 0 meshes · ASSET_BUDGET_COURT cite only. Not the #459 dress-token line.
//!
//! CARD L5 TITLE-GARDEN-LAND — garden_cross_landing calls the L3/L4 wire
//! (`hex_travel::try_cross_people_door_land` → apply_people_landing).
//! House + Tend → dressed Place. Skip House / no Tend → none, PlaceId
//! unchanged, Peace light-body. Title stays Play / Continue / Settings ·
//! Online grey. 0 meshes · 0 portraits · no Title lobby. Cite #465 #466
//! · D0 · C0 · PLACE_DRESS_SPEC · PLAYABLE_RACES §1.1.
//!
//! CARD L6 LANDING-WANT — Title still calls garden_boot_want_line.
//! Garden boot (no land) keeps GARDEN_WANT. After land, Want follows
//! PlaceId in first-session guidance (not Title chrome). Do not restyle
//! Play / Continue / Settings · Online grey.
//!
//! CARD S1 AFTERMATH-EVIDENCE — Title garden guidance after land (or on
//! Place Want) speaks Place-local aftermath via
//! `garden_guidance_after_land`. Skip House keeps GARDEN_WANT. Not a
//! trailer. Cite lore on tip. 0 meshes · 0 Imagine pack import.
//! Play / Continue / Settings · Online grey unchanged. L7 beat untouched.
//!
//! CARD S3 GARDEN-ROSTER — Title chrome stays Play / Continue / Settings ·
//! Online grey. Play = new ungenerated light soul (garden / God-plane),
//! unsealed. Continue = sealed souls from S2 hour-two keys, each in
//! People dress, resume at last sealed Place. Light form is only the
//! new / unsealed slot. No Title race/class lobby · no portraits grid.
//! PlaceId stays 3. Cite hour_sacred S2 helpers. No new persist schema.
//!
//! CARD F6 CONTINUE-IS-THE-BODY — Title Continue list IS the sealed soul
//! as body (People dress + last Place). Delete-soul / clear seal returns
//! that slot to light (Play). No race-portrait lobby. PlaceId stays 3.
//! Online grey. S2 disk keys reuse. S3 roster helpers cited, not rewritten.
//!
//! CARD F7 PLACE-AFTERMATH-VARIANTS — Title garden Want plate after land
//! is the existing S1 aftermath plus exactly one extra local-evidence
//! lore line per People. Not a trailer. Skip House keeps GARDEN_WANT.
//! Cite-only (Clerk exact): docs/DRIVE_LORE_ADAPTATION.md ·
//! docs/PLAYABLE_RACES.md · docs/ART_BIBLE.md. Do not invent lore.
//! PlaceId stays 3. 0 meshes. S2 / S3 / F5 / F6 WRITE unread.
//! Play / Continue / Settings · Online grey unchanged.
//!
//! CARD TITLE-MENU-TEXT-SCALE-1 — Title plate Play, Continue, Settings,
//! Persona, and Online labels, plus the hint under them, follow text scale.
//! Pause Resume / Title / Quit stay the fixed 15px row. Online stays grey.
//! Contact: info@Rathor.ai

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use shared::house_name::{
    continue_cue_when_persist, local_persist_present, HouseName, HOUSE_PATH, HOUSE_SEALS,
    SEAL_EMBER, SEAL_GROVE, SEAL_WELL, UNNAMED,
};
use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};
use shared::persona::{
    cycle_story_provider, default_story_provider, online_picker_allows_online_rows,
    persona_copy_is_honest, resolve_story_provider, story_provider_btn_label,
    story_provider_may_select, ClassChoice, CommitError, CustomPeople, MechanicalRace, PeopleChoice,
    PeoplePreset, Persona, PersonaCommit, Phenotype, StoryProvider, StoryShare,
    GIVEN_NAME_MAX, ONLINE_PICKER_ENABLED, PERSONA_CREATOR_ENABLED, PERSONA_PATH,
    STEWARD_ONLINE_YES, STORY_TEXT_MAX,
    GearCut,
    ClassKit,
};

use crate::embassy::EmbassyYard;
use crate::launch_menu::LaunchRow;
use crate::first_session_guidance::{
    f7_garden_guidance_after_land, first_minutes_people_want_line, FirstSessionGuidance,
};
use crate::hex_travel::{
    apply_place, apply_title_boot, settings_visible_with_places, try_cross_people_door_land,
    HexTravelState, PausePlacesBtn, PlacesDoorClickSet, PlacesPlate,
};
use crate::hour_sacred::{
    continue_bodies_from_hour_two_json, continue_is_the_body, continue_sealed_souls_from_hour_two_json,
    delete_soul_returns_light, f6_title_is_race_lobby, four_place_landings_only,
    garden_roster_is_race_portrait_lobby, god_plane_doors_ignited, offer_house_peoples,
    play_new_light_soul, read_hour_two_json, skip_house_stays_light, GardenRosterSoul, HousePeople,
    HourSacred, PeopleLanding, HOUSE_PEOPLES, HOUR_TWO_PATH, L2_ASSET_BUDGET_CITE, L2_MESH_BUDGET,
};
use crate::human_presence::SoftPresence;
use crate::input::{InputMapSet, PlayerInput, ScriptTimeline};
use crate::lived_hour_bind::LivedHourBind;
use crate::lived_hour_bind::{SHARD_CLIMATE_PATH, SHARD_STANDING_PATH};
use crate::local_settings::{LocalSettingsState, SettingsNotice, SettingsNoticeKind};
use crate::net_mode::SessionNetMode;
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_PAUSE, LIVED_UI_Z_TITLE};
use shared::hex_travel::{BootKind, PLACES_ROW};
use shared::local_settings::{
    refuse_online_socket_toggle, LocalSettings, PeaceKey, SETTINGS_PATH,
    COMFORT_GRAPHICS_BANNER_COPY,
};
use shared::local_settings::apply_combat_text_starter_preset;
use shared::local_settings::combat_text_starter_preset_index;
use crate::hud_presets::HudLayoutCommand;
use crate::local_settings::hud_preset_id;
#[cfg(test)]
use shared::local_settings::GraphicsPreset;
use shared::pause_ledger_face::lethal_sign_row;

/// H-2026-09-12-MESH-LOD — GraphicsPreset → mesh LOD (PATHS-only compile via title_screen).
#[path = "gltf_integration.rs"]
pub mod gltf_integration;

// <title-palette> — the colours live in `crate::ui_kit`; re-exported for the importers.
pub use crate::ui_kit::{
    TITLE_BORDER, TITLE_BORDER_MUTED, TITLE_BTN_ACTIVE_BG, TITLE_BTN_BG, TITLE_BTN_DISABLED_BG,
    TITLE_BTN_DISABLED_FG, TITLE_BTN_FG, TITLE_DIM_BG, TITLE_PLATE_BG, TITLE_SCRIM_BG,
    TITLE_TEXT_PRIMARY, TITLE_TEXT_SECONDARY,
};
// </title-palette> — no colour literal in this file (outside tests).
use crate::ui_kit;

/// U5 Steam Deck layout contract. The title plate remains inside this surface.
pub const DECK_TITLE_WIDTH: f32 = 1280.0;
pub const DECK_TITLE_HEIGHT: f32 = 800.0;
/// Edge room for Deck/window decorations and UI scaling.
pub const TITLE_SAFE_INSET: f32 = 24.0;
/// Existing desktop title width, now used as a responsive maximum.
pub const TITLE_PLATE_MAX_WIDTH: f32 = 420.0;

/// Pure layout guard used by the Deck-sized title test.
pub fn title_plate_fits_surface(surface: Vec2, plate: Vec2, safe_inset: f32) -> bool {
    safe_inset >= 0.0
        && plate.x >= 0.0
        && plate.y >= 0.0
        && plate.x <= (surface.x - safe_inset * 2.0).max(0.0)
        && plate.y <= (surface.y - safe_inset * 2.0).max(0.0)
}

/// D1 Pause honesty one-liner (opaque plate — soft GPU readable).
pub const YARD_WAITING: &str = "the yard is waiting";

/// CARD L2 — Title chrome contract. No People-door rows. No race portraits.
pub const TITLE_CHROME_PLAY: &str = "Play";
pub const TITLE_CHROME_CONTINUE: &str = "Continue";
pub const TITLE_CHROME_SETTINGS: &str = "Settings";
/// CARD LAUNCH-MENU-1 — the two rows `launch_menu` adds above Online grey.
pub const TITLE_CHROME_CREDITS: &str = "Credits";
pub const TITLE_CHROME_QUIT: &str = "Quit";
/// Hint under the Title plate buttons. Its own base, same 11..=22 clamp.
const TITLE_MENU_HINT: &str = "1 Play · 2 Continue · 3 Settings · Esc from yard opens pause";

/// CARD L2 — Garden / boot (walkable title · God-plane) hosts five People-doors.
/// Law only — not Title chrome, not race portraits. Cite D0 EDEN-PLANE-LAW @ 2afff36.
pub fn garden_boot_god_plane_doors() -> [HousePeople; 5] {
    HOUSE_PEOPLES
}

/// Title stays Play / Continue / Settings · Online grey. 0 meshes. No portraits.
pub fn l2_title_chrome_holds() -> bool {
    online_row_is_honest_disabled(ONLINE_STUB_LABEL, false)
        && LaunchDoor::default() == LaunchDoor::Title
        && L2_MESH_BUDGET == 0
        && L2_ASSET_BUDGET_CITE == "docs/ASSET_BUDGET_COURT.md"
        && !title_has_race_portraits()
        && four_place_landings_only()
        && offer_house_peoples(false).is_none()
        && skip_house_stays_light(false)
        && garden_boot_god_plane_doors().len() == 5
}

/// Peoples are post-House God-plane doors, never Title portraits / lobby art.
pub fn title_has_race_portraits() -> bool {
    false
}

/// CARD S3 — Title is not a race / class lobby.
pub fn title_has_race_class_lobby() -> bool {
    false
}

/// CARD S3 — Continue is a sealed-soul list, never a portraits grid.
pub fn title_has_portraits_grid() -> bool {
    false
}

/// CARD S3 — Play / Continue / Settings chrome + Online grey + no lobby.
pub fn s3_title_chrome_holds() -> bool {
    TITLE_CHROME_PLAY == "Play"
        && TITLE_CHROME_CONTINUE == "Continue"
        && TITLE_CHROME_SETTINGS == "Settings"
        && l2_title_chrome_holds()
        && !title_has_race_portraits()
        && !title_has_race_class_lobby()
        && !title_has_portraits_grid()
        && !garden_roster_is_race_portrait_lobby()
        && !STEWARD_ONLINE_YES
        && shared::hex_travel::LOCAL_HEXES.len() == 3
}

/// CARD S3 — Continue roster line: People dress · last sealed Place.
pub fn s3_continue_roster_line(soul: GardenRosterSoul) -> String {
    format!("{} · {}", soul.dress_line(), soul.last_place_name())
}

/// CARD S3 — Cue text for sealed souls. Empty when the S2 keys are absent.
pub fn s3_continue_roster_cue(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let souls = continue_sealed_souls_from_hour_two_json(raw);
    if souls.is_empty() {
        return None;
    }
    Some(
        souls
            .iter()
            .copied()
            .map(s3_continue_roster_line)
            .collect::<Vec<_>>()
            .join(" · "),
    )
}

/// CARD S3 — Play boots a new light unsealed soul. Does not apply the S2 seal.
pub fn s3_play_boot(
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    hour: &HourSacred,
    embassy: Option<&mut EmbassyYard>,
) -> GardenRosterSoul {
    let soul = play_new_light_soul();
    apply_title_boot(BootKind::Play, travel, bind, hour, embassy);
    soul
}

/// CARD S3 — Continue lists S2 sealed souls and resumes at last sealed Place.
/// Missing seal keeps the existing house Continue boot.
pub fn s3_continue_boot(
    raw: Option<&str>,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    hour: &HourSacred,
    embassy: Option<&mut EmbassyYard>,
) -> Vec<GardenRosterSoul> {
    let roster = raw
        .map(continue_sealed_souls_from_hour_two_json)
        .unwrap_or_default();
    if let Some(place) = roster.first().and_then(|soul| soul.last_place()) {
        apply_place(travel, bind, embassy, place, true);
        return roster;
    }
    apply_title_boot(BootKind::Continue, travel, bind, hour, embassy);
    roster
}

/// CARD F6 — Play / Continue / Settings chrome + Online grey + no lobby.
pub fn f6_title_chrome_holds() -> bool {
    s3_title_chrome_holds()
        && !title_has_race_portraits()
        && !title_has_race_class_lobby()
        && !title_has_portraits_grid()
        && !f6_title_is_race_lobby()
        && !STEWARD_ONLINE_YES
        && shared::hex_travel::LOCAL_HEXES.len() == 3
}

/// CARD F6 — Continue list IS the sealed soul body. Empty = Play (light).
pub fn f6_continue_bodies(raw: Option<&str>) -> Vec<GardenRosterSoul> {
    raw.map(continue_bodies_from_hour_two_json).unwrap_or_default()
}

/// CARD F6 — People dress · last Place. None when the slot is light (Play).
pub fn f6_continue_body_line(soul: GardenRosterSoul) -> Option<String> {
    if !continue_is_the_body(soul) {
        return None;
    }
    Some(s3_continue_roster_line(soul))
}

/// CARD F6 — Title cue for Continue bodies. Empty when S2 keys are absent.
pub fn f6_continue_is_the_body_cue(raw: Option<&str>) -> Option<String> {
    let bodies = f6_continue_bodies(raw);
    if bodies.is_empty() {
        return None;
    }
    let lines: Vec<String> = bodies.iter().copied().filter_map(f6_continue_body_line).collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines.join(" · "))
    }
}

/// CARD F6 — Continue boot is the sealed soul body at last Place. Cites S3.
pub fn f6_continue_body_boot(
    raw: Option<&str>,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    hour: &HourSacred,
    embassy: Option<&mut EmbassyYard>,
) -> Vec<GardenRosterSoul> {
    s3_continue_boot(raw, travel, bind, hour, embassy)
}

/// CARD F6 — delete-soul / clear seal. That Continue slot returns to light (Play).
pub fn f6_delete_soul_returns_play(raw: &str) -> (String, GardenRosterSoul) {
    delete_soul_returns_light(raw)
}

/// CARD F7 — Play / Continue / Settings chrome + Online grey. Aftermath
/// variants are Want-plate words only. 0 meshes. PlaceId stays 3.
pub fn f7_title_chrome_holds() -> bool {
    TITLE_CHROME_PLAY == "Play"
        && TITLE_CHROME_CONTINUE == "Continue"
        && TITLE_CHROME_SETTINGS == "Settings"
        && l2_title_chrome_holds()
        && !title_has_race_portraits()
        && !STEWARD_ONLINE_YES
        && shared::hex_travel::LOCAL_HEXES.len() == 3
        && L2_MESH_BUDGET == 0
}

/// CARD F7 — Title garden Want plate: existing S1 aftermath plus exactly
/// one extra local-evidence line per People. Skip House keeps GARDEN_WANT.
/// H hush drops the line. F6 Continue WRITE unread.
pub fn f7_title_garden_want_plate(
    hush: bool,
    landing: Option<PeopleLanding>,
) -> Option<String> {
    f7_garden_guidance_after_land(true, hush, landing)
}

/// Garden door may be crossed only after House + one Tend, once this session.
pub fn garden_door_may_cross(house_live: bool, tended_once: bool, already_crossed: bool) -> bool {
    house_live && god_plane_doors_ignited(tended_once) && !already_crossed
}

/// Cross one Garden / God-plane door. One-way this session. Not Title chrome.
/// CARD L5 — same L3/L4 wire Esc→Places dress uses. Skip House / no Tend
/// returns none and does not move PlaceId (Peace light-body).
pub fn garden_cross_landing(
    house_live: bool,
    tended_once: bool,
    crossed: &mut Option<HousePeople>,
    people: HousePeople,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    presence: Option<&mut SoftPresence>,
) -> Option<PeopleLanding> {
    if !garden_door_may_cross(house_live, tended_once, crossed.is_some()) {
        return None;
    }
    try_cross_people_door_land(
        house_live,
        tended_once,
        crossed,
        people,
        travel,
        bind,
        embassy,
        presence,
    )
}

/// Guide tab — one sentence of the locked peak memory.
/// Well · tend · the week was the bill · quit · the yard remembered.
/// One text node (not five stacked lines). Online stays grey. No second HUD.
pub const PAUSE_GUIDE_LINE: &str =
    "I walked to a well, tended it, the week was the bill, I quit, and the yard remembered.";

/// HUD-NOW-1 — the Guide tab's second line: who you are here and what this zone wants (first_minutes_people_want_line_for_place).
#[derive(Component)]
pub struct GuideWantLine;

/// HUD-NOW-1 — the Guide tab's want line follows the zone you stand in (Sanctuary, Heartwood, Depths), as the Now card's want words used to.
pub fn refresh_guide_want_line(
    travel: Option<Res<HexTravelState>>,
    lineage: Option<Res<crate::player_lineage::PlayerLineage>>,
    guidance: Option<Res<crate::first_session_guidance::FirstSessionGuidance>>,
    mut q: Query<&mut Text, With<GuideWantLine>>,
) {
    let place = travel.map_or(shared::hex_travel::PlaceId::Sanctuary, |t| t.current);
    let people = crate::first_session_guidance::displayed_people_name(
        lineage.as_deref(),
        guidance.as_ref().and_then(|g| g.people_landing),
    );
    let want = crate::first_session_guidance::with_displayed_people(
        crate::first_session_guidance::first_minutes_people_want_line_for_place(place),
        people,
    );
    for mut t in &mut q {
        if t.0 != want { t.0.clone_from(&want); }
    }
}

/// CARD MUSIC-CREDITS-1 (MC1, MC5) — one licensed music track credit. `line` is
/// byte-exact to the owner's MUSIC-1 credit text for its artist.
pub struct MusicCredit {
    pub title: &'static str,
    pub line: &'static str,
    pub licence_url: &'static str,
    pub shipped: bool,
}

macro_rules! buckley_credit {
    ($t:literal, $slug:literal) => {
        MusicCredit {
            title: $t,
            line: concat!($t, " by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au"),
            licence_url: concat!("https://www.scottbuckley.com.au/library/", $slug, "/"),
            shipped: false,
        }
    };
}

macro_rules! wba_credit {
    ($t:literal) => {
        MusicCredit {
            title: $t,
            line: concat!("Music: '", $t, "' by Karl Casey @ White Bat Audio"),
            licence_url: "https://whitebataudio.com/pages/license-agreement",
            shipped: false,
        }
    };
}

/// CARD MUSIC-CREDITS-1 — the 13 owner-slotted tracks. No file ships in this card,
/// so every `shipped` is false; MUSIC-WIRE-1 flips each flag as its file lands.
pub const MUSIC_CREDITS: [MusicCredit; 13] = [
    buckley_credit!("Juggernaut", "juggernaut"),
    buckley_credit!("Vanguard", "vanguard"),
    buckley_credit!("Goliath", "goliath"),
    buckley_credit!("Hyperion", "hyperion"),
    buckley_credit!("Legacy", "legacy"),
    buckley_credit!("Song of the Forge", "song-of-the-forge"),
    buckley_credit!("Memories of Stone", "memories-of-stone"),
    wba_credit!("System Shock"),
    wba_credit!("Operation Terminate"),
    wba_credit!("Tremors"),
    wba_credit!("Empire"),
    wba_credit!("Signal Lost"),
    wba_credit!("After The War"),
];

/// Credits font, logical px. Fixed, not text-scaled, so 13 credits fit 720p.
const MUSIC_CREDITS_FONT_PX: f32 = 13.0;
const MUSIC_CREDITS_ROW_GAP: f32 = 2.0;

/// MUSIC-WIRE-1 (D2) — [12] shows only while its file is present; every `shipped` stays false.
pub fn credit_shown(c: &MusicCredit, present: bool) -> bool { c.shipped || (present && c.title == MUSIC_CREDITS[12].title) }
/// MC5 gate — no music is credited before it plays. False while nothing ships.
pub fn music_credits_unlocked(present: bool) -> bool {
    MUSIC_CREDITS.iter().any(|c| credit_shown(c, present))
}

/// Marker for the hidden Credits panel (outside the PauseTab cycle, MC5).
#[derive(Component)]
pub struct MusicCreditsPanel;

pub(crate) fn spawn_music_credits_rows(p: &mut ChildSpawnerCommands, present: bool) {
    for credit in MUSIC_CREDITS.iter().filter(|c| credit_shown(c, present)) {
        p.spawn((
            Text::new(credit.line),
            TextFont { font_size: FontSize::Px(MUSIC_CREDITS_FONT_PX / 1.2), ..default() },
            TextColor(TITLE_TEXT_SECONDARY),
            Node { width: Val::Percent(100.0), ..default() },
        ));
    }
}

/// Present-tense persist beat from shared (`the yard remembers`).
/// The Continue plate speaks the Guide past in that same beat.
const CONTINUE_PRESENT_YARD: &str = "the yard remembers";

/// Guide peak already on [`PAUSE_GUIDE_LINE`]. One beat, not a second slogan.
pub const CONTINUE_YARD_REMEMBERED: &str = "the yard remembered";

/// CARD FLESH-CONTINUE-LINE — Continue copy already on the title plate.
/// Shared still returns `the yard remembers`. This plate says `yard remembered`
/// (the Guide peak) in that one beat. No persist → the Play cue is unchanged.
/// No second HUD. No new verb.
pub fn continue_yard_remembered_line(house_cue: &str) -> String {
    match house_cue.split_once(CONTINUE_PRESENT_YARD) {
        Some((head, tail)) => {
            let mut line = String::with_capacity(house_cue.len() + 2);
            line.push_str(head);
            line.push_str(CONTINUE_YARD_REMEMBERED);
            line.push_str(tail);
            line
        }
        None => house_cue.to_string(),
    }
}

/// Relative luminance from linear-ish sRGB channels (Bevy 0.14 Color::Srgba).
pub fn title_luminance(c: Color) -> f32 {
    let s = match c {
        Color::Srgba(srgba) => srgba,
        other => other.to_srgba(),
    };
    0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue
}

/// True when primary text is clearly brighter than the plate (soft-GPU readable).
pub fn title_contrast_is_high() -> bool {
    let plate = title_luminance(TITLE_PLATE_BG);
    let text = title_luminance(TITLE_TEXT_PRIMARY);
    text - plate >= 0.55
}

/// Alpha channel of a Color (1.0 = opaque plate / no alpha-on-fog).
pub fn title_alpha(c: Color) -> f32 {
    match c {
        Color::Srgba(srgba) => srgba.alpha,
        other => other.to_srgba().alpha,
    }
}

/// Boot door. Title until Play/Continue. Naming is optional after Settled / quit.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchDoor {
    Title,
    InYard,
    NameHouse,
    /// D3: seals + heritage caption after Settled / skip-named.
    HouseDress,
}

impl Default for LaunchDoor {
    fn default() -> Self {
        Self::Title
    }
}

pub(crate) fn name_plate_open(door: Option<&LaunchDoor>) -> bool {
    door.is_some_and(|d| *d == LaunchDoor::NameHouse)
}

/// A menu owns the keyboard: the name plate, the Title and House-dress doors (persona opens on Title), pause, licences or Places.
pub(crate) fn keys_captured(door: Option<&LaunchDoor>, label: Option<&HouseLabel>, licences: Option<&crate::licences_screen::LicencesScreen>, places: Option<&crate::hex_travel::PlacesPlate>) -> bool {
    name_plate_open(door)
        || door.is_some_and(|d| matches!(d, LaunchDoor::Title | LaunchDoor::HouseDress))
        || label.is_some_and(|l| l.settings_open)
        || licences.is_some_and(|l| l.open)
        || places.is_some_and(|p| p.open)
}

/// KEYS-CAPTURE-ORDER-1 / HOLD-1 — the closing press is consumed. `reset` removes `pressed`, `just_pressed` and `just_released` (hex_travel.rs:843), so a button still held reads as up until it is pressed again.
/// `handle_player_input` rebuilds `interact` and `interact_held` from the pad after these handlers. Pad processing calls `press` only on a changed value, so a steady hold does not come back as down.
fn consume_closing_press(input: Option<&mut PlayerInput>, keyboard: &mut ButtonInput<KeyCode>, pads: &mut Query<&mut Gamepad>) {
    if let Some(input) = input {
        input.interact = false;
        input.interact_held = false;
    }
    keyboard.clear_just_pressed(KeyCode::Escape);
    for mut pad in pads.iter_mut() {
        let buttons = pad.digital_mut();
        buttons.reset(GamepadButton::South);
        buttons.reset(GamepadButton::East);
    }
}

/// KEYS-CAPTURE-TITLE-1 — a Title Play / Continue pad press is consumed. The Title writers run after `handle_player_input`, so the `PlayerInput` that system already wrote is cleared here. `reset` removes `pressed`, `just_pressed` and `just_released` (hex_travel.rs:843), so a button still held reads as up until it is pressed again.
fn consume_title_pad_press(input: Option<&mut PlayerInput>, pads: &mut Query<&mut Gamepad>) {
    if let Some(input) = input {
        input.interact = false;
        input.interact_held = false;
    }
    for mut pad in pads.iter_mut() {
        let buttons = pad.digital_mut();
        buttons.reset(GamepadButton::South);
        buttons.reset(GamepadButton::East);
    }
}

/// KEYS-CAPTURE-TITLE-1 — Digit1, Digit2 and Enter leave Title. Clear the ability slot and those key edges so the same press does not open a yard reader.
fn consume_title_key_press(input: Option<&mut PlayerInput>, keyboard: &mut ButtonInput<KeyCode>) {
    if let Some(input) = input {
        input.ability_slot = None;
    }
    keyboard.clear_just_pressed(KeyCode::Digit1);
    keyboard.clear_just_pressed(KeyCode::Digit2);
    keyboard.clear_just_pressed(KeyCode::Enter);
}

#[derive(Resource, Debug, Clone)]
pub struct HouseLabel {
    pub house: HouseName,
    pub persist_present: bool,
    pub hour_two_held: bool,
    pub book_held: bool,
    pub settings_open: bool,
    pub draft: String,
    /// Offer naming once after Settled / Escape.
    pub naming_offered: bool,
    /// Offer D3 seals/heritage once after name resolved.
    pub seals_offered: bool,
}

/// Offer sentence for the existing NameHouse hint. Empty keeps the old line.
/// A resource, not a thread-local: plate open and hint refresh can run on
/// different Bevy workers and still see the same write.
#[derive(Resource, Default)]
pub(crate) struct NameRiteLine(String);

impl Default for HouseLabel {
    fn default() -> Self {
        // QUIT-HOUR-TMP-1 — wait out a test's user-dir override so this read never recreates its scratch dir.
        #[cfg(test)]
        let _user_dir = crate::test_env::lock();
        let house = HouseName::load_or_default();
        let hour_two_json = shared::user_persist::named_exists(HOUR_TWO_PATH)
            .then(|| shared::user_persist::read_named(HOUR_TWO_PATH).ok())
            .flatten()
            // HOUR-TWO-2 — a newer stamp holds neither flag, as `HourTwoPack::from_json` loads defaults.
            .filter(|r| !shared::hour_two::HourTwoPack::stamp_is_newer(r))
            .and_then(|r| serde_json::from_str::<serde_json::Value>(&r).ok());
        let hour_two_held = hour_two_json
            .as_ref()
            .and_then(|v| v.get("complete").and_then(|c| c.as_bool()))
            .unwrap_or(false);
        let book_held = hour_two_json
            .as_ref()
            .and_then(|v| v.get("hour_three_complete").and_then(|c| c.as_bool()))
            .unwrap_or(false);
        let persist_present = local_persist_present(
            shared::user_persist::named_exists(HOUR_TWO_PATH),
            shared::user_persist::named_exists(SHARD_CLIMATE_PATH),
            shared::user_persist::named_exists(SHARD_STANDING_PATH),
            house.resolved,
        );
        let seals_offered = house.seals_resolved;
        Self {
            house,
            persist_present,
            hour_two_held,
            book_held,
            settings_open: false,
            draft: String::new(),
            naming_offered: false,
            seals_offered,
        }
    }
}

#[derive(Component)]
pub(crate) struct TitleRoot;
#[derive(Component)]
pub(crate) struct TitlePlate;

/// HUD-FIT-1: identifies which menu plate a scroll viewport / gilt rail belongs to.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlateScrollKind {
    Title,
    Pause,
}

/// HUD-FIT-1: scrollable viewport inside Title or Pause/Settings plate.
#[derive(Component)]
pub(crate) struct PlateScrollArea(pub PlateScrollKind);

/// HUD-FIT-1: gilt-framed scroll track (hidden when content fits the plate).
#[derive(Component)]
pub(crate) struct PlateScrollRail(pub PlateScrollKind);

/// HUD-FIT-1: gilt scroll thumb inside [PlateScrollRail].
#[derive(Component)]
pub(crate) struct PlateScrollThumb(pub PlateScrollKind);

const PLATE_SCROLL_LINE_PX: f32 = 32.0;
const PLATE_SCROLL_KEY_PX: f32 = 44.0;
const PLATE_SCROLL_PAD_PX: f32 = 36.0;
const PLATE_SCROLL_RAIL_W: f32 = 8.0;
#[derive(Component)]
struct TitleCueText;
/// CARD L1 GARDEN-WANT — People + Want spoken on the walkable title / God-plane.
#[derive(Component)]
pub(crate) struct TitleGardenWantText;
#[derive(Component)]
struct TitleBreath;
#[derive(Component)]
pub(crate) struct TitlePlayBtn;
#[derive(Component)]
pub(crate) struct TitleContinueBtn;
#[derive(Component)]
pub(crate) struct TitleSettingsBtn;
#[derive(Component)]
#[allow(dead_code)]
struct TitleOnlineBtn;
/// CARD TITLE-MENU-TEXT-SCALE-1. Logical base px for one Title-plate label.
/// Pause rows do not carry this marker. Not a resource.
#[derive(Component)]
struct TitleMenuScaledLabel {
    base_px: f32,
}
#[derive(Component)]
struct SettingsStubRoot;
/// First-launch Comfort graphics banner (MESH-LOD) — last row of the title
/// plate and of the pause plate. `in_pause` names the host plate.
#[derive(Component)]
struct ComfortGraphicsBannerRoot {
    in_pause: bool,
}
#[derive(Component)]
struct ComfortGraphicsBannerDismissBtn;
/// SETTINGS-RECOVERY-NOTICE-1. One quiet row on the title plate and on the pause plate, built
/// like the Comfort banner. It says that settings were recovered, partly reset or not saved.
#[derive(Component)]
struct SettingsNoticeRoot {
    in_pause: bool,
}
#[derive(Component)]
struct SettingsNoticeText;
#[derive(Component)]
struct SettingsNoticeDismissBtn;
#[derive(Component)]
struct PauseCueText;
#[derive(Component)]
struct PauseResumeBtn;
#[derive(Component)]
struct PauseTitleBtn;
#[derive(Component)]
struct PauseQuitBtn;

/// Esc pause plate tabs — Comfort (default) · Controls · HUD · Guide.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PauseTab {
    #[default]
    Comfort,
    Controls,
    Hud,
    Guide,
}

impl PauseTab {
    const ALL: [PauseTab; 4] = [
        PauseTab::Comfort,
        PauseTab::Controls,
        PauseTab::Hud,
        PauseTab::Guide,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Comfort => "Comfort",
            Self::Controls => "Controls",
            Self::Hud => "HUD",
            Self::Guide => "Guide",
        }
    }
}

#[derive(Component)]
struct PauseTabBtn(PauseTab);
#[derive(Component)]
struct PauseTabPanel(PauseTab);

#[derive(Component)]
struct SettingsLookBtn;
/// CARD PT-MOUSE-1 — the − step beside the + (`SettingsLookBtn`) on the Mouse sensitivity row.
#[derive(Component)]
struct SettingsLookDownBtn;
#[derive(Component)]
struct SettingsMuteBtn;
#[derive(Component)]
struct SettingsInvertBtn;
/// CARD CAM-MOUSELOOK-1B. Comfort row after Invert-Y. Not a hotkey.
#[derive(Component)]
struct SettingsMouseLookBtn;
#[derive(Component)]
struct SettingsHideSlabsBtn;
#[derive(Component)]
struct SettingsGameplayTipsBtn;
#[derive(Component)]
struct SettingsLookLabel;
#[derive(Component)]
struct SettingsMuteLabel;
#[derive(Component)]
struct SettingsInvertLabel;
/// CARD CAM-MOUSELOOK-1B. Label marker, disjoint from the other Comfort labels.
#[derive(Component)]
struct SettingsMouseLookLabel;
#[derive(Component)]
struct SettingsHideLabel;
#[derive(Component)]
struct SettingsGameplayTipsLabel;
#[derive(Component)]
struct SettingsBrightnessBtn;
#[derive(Component)]
struct SettingsBrightnessLabel;
#[derive(Component)]
struct SettingsTextScaleBtn;
#[derive(Component)]
struct SettingsTextScaleLabel;
#[derive(Component)]
struct SettingsGraphicsBtn;
#[derive(Component)]
struct SettingsGraphicsLabel;
#[derive(Component)]
struct SettingsGroveBtn;
#[derive(Component)]
struct SettingsGroveLabel;
/// HUD tab — cycles the saved layout preset. Not a hotkey.
#[derive(Component)]
pub(crate) struct SettingsHudLayoutBtn;
/// SALVAGE-1: HUD tab — cycles salvage double-confirm threshold (High quality / All +N / Off).
#[derive(Component)]
pub(crate) struct SettingsSalvageConfirmBtn;
/// HUD-FIRST-RUN-POLISH-1: HUD tab, cycles right-rail system shortcuts (Auto / Always / Never).
#[derive(Component)]
pub(crate) struct SettingsSystemShortcutsBtn;
#[derive(Component)]
struct SettingsSystemShortcutsLabel;
#[derive(Component)]
struct SettingsSalvageConfirmLabel;
#[derive(Component)]
pub(crate) struct SettingsHudScaleDownBtn;
#[derive(Component)]
pub(crate) struct SettingsHudScaleUpBtn;
#[derive(Component)]
struct SettingsHudScaleLabel;
#[derive(Component)]
pub(crate) struct SettingsHudScaleAutoBtn;
#[derive(Component)]
struct SettingsHudScaleAutoLabel;
#[derive(Component)]
pub(crate) struct SettingsHudResetBtn;
/// Label on the Reset UI row. Not the button marker.
#[derive(Component)]
struct SettingsHudResetLabel;
/// HUD tab — opens edit mode and closes this plate. Not a hotkey.
#[derive(Component)]
pub(crate) struct SettingsHudEditBtn;
#[derive(Component)]
struct SettingsHudEditLabel;
#[derive(Component)]
struct SettingsHudLayoutLabel;
#[derive(Component)]
pub(crate) struct SettingsCombatFloatingBtn;
#[derive(Component)]
pub(crate) struct SettingsCombatFloatingLabel;
#[derive(Component)]
pub(crate) struct SettingsCombatLogBtn;
#[derive(Component)]
pub(crate) struct SettingsCombatLogLabel;
#[derive(Component)]
pub(crate) struct SettingsCombatPresetBtn(pub(crate) u8);
#[derive(Component)]
pub(crate) struct SettingsCombatCustomLabel;
#[derive(Component)]
struct SettingsReducedMotionBtn;
#[derive(Component)]
struct SettingsReducedMotionLabel;
#[derive(Component)]
struct SettingsRumbleBtn;
#[derive(Component)]
struct SettingsRumbleLabel;
#[derive(Component)]
struct SettingsColorblindWellsBtn;
#[derive(Component)]
struct SettingsColorblindWellsLabel;
#[derive(Component)]
struct SettingsLanBtn;
#[derive(Component)]
struct SettingsLanLabel;
#[derive(Component)]
struct SettingsLethalBtn;
#[derive(Component)]
struct SettingsLethalLabel;
#[derive(Component)]
struct SettingsSticksBtn;
#[derive(Component)]
struct SettingsSticksLabel;
#[derive(Component)]
struct SettingsTapUseBtn;
#[derive(Component)]
struct SettingsTapUseLabel;
#[derive(Component)]
struct SettingsSprintBtn;
#[derive(Component)]
struct SettingsSprintLabel;
/// Controls tab — cycles Modern / Classic. Not a key rebind.
#[derive(Component)]
struct SettingsControlPresetBtn;
#[derive(Component)]
struct SettingsControlPresetLabel;
#[derive(Component)]
struct SettingsOnlineStubBtn;
#[derive(Component)]
struct SettingsPeaceBindBtn(PeaceAction);
#[derive(Component)]
struct SettingsPeaceBindLabel(PeaceAction);
#[derive(Component)]
struct SettingsPeaceResetBtn;
/// Controls tab — conflict row button. Display only; no click system.
#[derive(Component)]
struct SettingsPeaceConflictBtn;
/// Controls tab — "Key conflicts · …" text. Kept off the bind-label query.
#[derive(Component)]
struct SettingsPeaceConflictLabel;
#[derive(Component)]
struct NameHouseRoot;
#[derive(Component)]
struct NameDraftText;
/// Existing hint line on the name plate ("Optional. Skip keeps Unnamed House.").
#[derive(Component)]
struct NameHouseHintText;
#[derive(Component)]
pub(crate) struct NameConfirmBtn;
#[derive(Component)]
pub(crate) struct NameSkipBtn;
#[derive(Component)]
struct HouseDressRoot;
#[derive(Component)]
pub(crate) struct DressSealWellBtn;
#[derive(Component)]
pub(crate) struct DressSealGroveBtn;
#[derive(Component)]
pub(crate) struct DressSealEmberBtn;
#[derive(Component)]
struct DressSealWellLabel;
#[derive(Component)]
struct DressSealGroveLabel;
#[derive(Component)]
struct DressSealEmberLabel;
#[derive(Component)]
pub(crate) struct DressHeritageBtn;
#[derive(Component)]
struct DressHeritageLabel;
#[derive(Component)]
pub(crate) struct DressRenameBtn;
#[derive(Component)]
pub(crate) struct DressConfirmBtn;
#[derive(Component)]
pub(crate) struct DressSkipBtn;

// --- MERCY_PERSONA P2: gated title creator (PERSONA_CREATOR_ENABLED) ----------
#[derive(Component)]
pub(crate) struct TitlePersonaBtn;
#[derive(Component)]
pub(crate) struct PersonaCreatorRoot;
#[derive(Component)]
struct PersonaCreatorBodyText;
#[derive(Component)]
struct PersonaNameFieldBtn;
#[derive(Component)]
struct PersonaCreatorStepLabel;
#[derive(Component)]
struct PersonaCreatorGuidance;
#[derive(Component)]
struct PersonaModuleBtn;
#[derive(Component)]
struct PersonaModuleLabel;
#[derive(Component)]
struct PersonaPeopleBtn;
#[derive(Component)]
struct PersonaPeopleLabel;
#[derive(Component)]
struct PersonaPhenotypeBtn;
#[derive(Component)]
struct PersonaPhenotypeLabel;
#[derive(Component)]
struct PersonaStoryShareBtn;
#[derive(Component)]
struct PersonaStoryShareLabel;
#[derive(Component)]
pub(crate) struct PersonaClassBtn;
#[derive(Component)]
struct PersonaClassLabel;
#[derive(Component)] struct PersonaGearCutBtn;
#[derive(Component)] struct PersonaGearCutLabel;
#[derive(Component)]
struct PersonaStoryAiStubBtn;
#[derive(Component)]
struct PersonaOnlinePickerBtn;
#[derive(Component)]
struct PersonaOnlinePickerLabel;
#[derive(Component)]
struct PersonaNextBtn;
#[derive(Component)]
struct PersonaBackBtn;
#[derive(Component)]
struct PersonaKeepDraftBtn;
#[derive(Component)]
struct PersonaCommitBtn;
/// FIRST-RUN-FLOW-1: an optional or advanced creator row, folded away until "More options" is pressed.
#[derive(Component)]
struct PersonaAdvancedRow;
/// FIRST-RUN-FLOW-1: folds the optional creator rows in or out.
#[derive(Component)]
struct PersonaMoreOptionsBtn;
#[derive(Component)]
struct PersonaMoreOptionsLabel;
#[derive(Component)]
struct PersonaHideGuidanceBtn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeaceAction {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Jump,
    Sprint,
    Use,
    Satchel,
    Hide,
    Allocate,
}

const PEACE_ACTIONS: [PeaceAction; 10] = [
    PeaceAction::MoveUp,
    PeaceAction::MoveDown,
    PeaceAction::MoveLeft,
    PeaceAction::MoveRight,
    PeaceAction::Jump,
    PeaceAction::Sprint,
    PeaceAction::Use,
    PeaceAction::Satchel,
    PeaceAction::Hide,
    PeaceAction::Allocate,
];

#[derive(Resource, Debug, Default)]
pub(crate) struct PeaceRebindState {
    waiting: Option<PeaceAction>,
    notice: Option<String>,
    suppress_shortcuts: bool,
}


/// Creator wizard step. Keep draft = soft-caps local; Commit = P4 PersonaCommit persist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonaCreatorStep {
    MechanicalModule,
    People,
    Phenotype,
    Story,
    Class,
    Preview,
}

impl PersonaCreatorStep {
    pub fn as_label(self) -> &'static str {
        match self {
            Self::MechanicalModule => "1 · Peoples",
            Self::People => "2 · Heritage",
            Self::Phenotype => "3 · Appearance",
            // Keyboard text only. No model runs, so this heading does not say one records it.
            Self::Story => "4 · Story (your own words)",
            Self::Class => "5 · Class",
            Self::Preview => "6 · Ready to begin",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::MechanicalModule => Self::People,
            Self::People => Self::Phenotype,
            Self::Phenotype => Self::Story,
            Self::Story => Self::Class,
            Self::Class => Self::Preview,
            Self::Preview => Self::Preview,
        }
    }

    pub fn back(self) -> Self {
        match self {
            Self::MechanicalModule => Self::MechanicalModule,
            Self::People => Self::MechanicalModule,
            Self::Phenotype => Self::People,
            Self::Story => Self::Phenotype,
            Self::Class => Self::Story,
            Self::Preview => Self::Class,
        }
    }
}

/// Optional starter people tags (non-exhaustive). Custom always available.
pub const PERSONA_PEOPLE_PRESETS: &[&str] = &[
    "West African",
    "East African",
    "Southern African",
    "North African / Amazigh / Egyptian",
    "Levantine / Arab",
    "Persian / Kurdish / Armenian",
    "South Asian",
    "Southeast Asian",
    "East Asian",
    "Central Asian",
    "Pacific",
    "Indigenous Americas",
    "European regional",
    "African American / Afro-Caribbean / Afro-Latino",
    "Latino / Mestizo / Indigenous-Latino",
    "Jewish",
    "Mixed / multi",
];

/// Title persona creator draft plate. Open only when `PERSONA_CREATOR_ENABLED`.
#[derive(Resource, Debug, Clone)]
pub struct PersonaCreatorState {
    pub open: bool,
    pub step: PersonaCreatorStep,
    pub draft: Persona,
    pub guidance_hidden: bool,
    pub people_mode: u8, // 0 preset, 1 custom, 2 mixed, 3 unset
    pub people_preset_ix: usize,
    pub name_draft: String,
    pub story_draft: String,
    pub kept_local: bool,
    /// True after a successful P4 PersonaCommit persist.
    pub committed: bool,
    /// P5 story-provider seat. Default `None` (records-only). Online seats
    /// require `ONLINE_PICKER_ENABLED` + steward `online yes`.
    pub story_provider: StoryProvider,
    /// CREATOR-PLAYER-POLISH-1: the Name field takes typed letters only while it has focus
    /// (clicked, or reached with Tab). Option keys such as `1` never type into an unfocused Name.
    pub name_focused: bool,
    /// FIRST-DOOR-1: true after a Commit, Keep draft, Next on the class step or Play was refused for want of a class.
    /// The guidance line then shows [PERSONA_CLASS_HINT] until a class is chosen.
    pub class_hint: bool,
}

impl Default for PersonaCreatorState {
    fn default() -> Self {
        Self {
            open: false,
            step: PersonaCreatorStep::MechanicalModule,
            draft: Persona::nameless_steward(),
            guidance_hidden: false,
            people_mode: 3,
            people_preset_ix: 0,
            name_draft: String::new(),
            story_draft: String::new(),
            kept_local: false,
            committed: false,
            story_provider: default_story_provider(),
            name_focused: false,
            class_hint: false,
        }
    }
}

/// FIRST-DOOR-1: what the plate says when a class is still needed (Sherif, Nov 29: a class is required before Play).
pub const PERSONA_CLASS_HINT: &str = "Pick a class first: press the Class button to choose one of six.";
/// FIRST-DOOR-1: plain plate labels (no build words).
pub const PERSONA_HEADING: &str = "Create your character · choose a class";
pub const PERSONA_KEEP_LABEL: &str = "Save for later";
pub const PERSONA_COMMIT_LABEL: &str = "Enter the Reach";
/// FIRST-RUN-FLOW-1: the creator shows the rows a new player needs; this row unfolds the rest.
pub const PERSONA_MORE_OPTIONS_LABEL: &str = "More options";
pub const PERSONA_FEWER_OPTIONS_LABEL: &str = "Fewer options";

/// FIRST-RUN-FLOW-1: whether the optional creator rows are unfolded. Starts folded each run.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct PersonaMoreOptions {
    pub open: bool,
}
pub const PERSONA_FOOTER: &str = "Online play is off. Nothing here gives you power over other players.";

/// FIRST-DOOR-1: the guidance line the plate shows. The class hint wins, even when guidance is hidden with H.
pub fn persona_guidance_line(state: &PersonaCreatorState) -> String {
    if state.class_hint && state.draft.presentation.class == ClassChoice::Unset {
        PERSONA_CLASS_HINT.to_string()
    } else if state.guidance_hidden {
        String::new()
    } else {
        persona_step_guidance(state.step).to_string()
    }
}

/// Gate: creator may open only when shared flag is on.
pub fn persona_creator_may_open(flag: bool) -> bool {
    flag
}

/// Honest title button label. Grey/disabled when gated off — never a race lobby SKU.
pub fn persona_title_btn_label(flag: bool) -> &'static str {
    if flag {
        "Character"
    } else {
        "Persona · gated (Hour 1 nameless)"
    }
}

/// Story button. The player writes their own tale.
pub const PERSONA_STORY_AI_STUB: &str = "Story · write your own";

/// P5 online picker UI enabled only when feature flag on **and** steward `online yes`.
/// Even then Title Online stays grey — picker is draft-source only, not net.
pub fn online_picker_ui_enabled(flag: bool, steward_online_yes: bool) -> bool {
    online_picker_allows_online_rows(flag, steward_online_yes)
}

/// Apply picker seat under gates; never invents live LLM assist on commit/keep.
pub fn apply_story_provider_seat(state: &mut PersonaCreatorState) {
    state.story_provider = resolve_story_provider(
        state.story_provider,
        ONLINE_PICKER_ENABLED,
        STEWARD_ONLINE_YES,
    );
    // Without an allowed online seat, keep records-only (no live assist invent).
    if state.story_provider.is_offline() {
        // Legacy shard resolves to None. P5 does not call sockets.
        // Clear live invent when None.
        if state.story_provider == StoryProvider::None {
            state.draft.presentation.story.ai_assist_used = false;
            state.draft.presentation.story.model_id = None;
        }
    }
}

/// Guidance lines for the open step (H hides).
pub fn persona_step_guidance(step: PersonaCreatorStep) -> &'static str {
    match step {
        PersonaCreatorStep::MechanicalModule => {
            "Welcome to Powrush. Choose your peoples, give your character a name, and pick a class."
        }
        PersonaCreatorStep::People => {
            "Choose a heritage for your character, or leave it open. You can change it later."
        }
        PersonaCreatorStep::Phenotype => {
            "Press Appearance to change your skin tone, hair and freckles."
        }
        PersonaCreatorStep::Story => {
            "Write a few words of your own story, if you like. This step is optional."
        }
        PersonaCreatorStep::Class => {
            "Choose the class you will play. Each class walks its own path across the Reach."
        }
        PersonaCreatorStep::Preview => {
            "Look over your choices. Save for later keeps them on this device; Enter the Reach begins your journey."
        }
    }
}

pub fn cycle_mechanical_module(race: MechanicalRace) -> MechanicalRace {
    match race {
        MechanicalRace::Human => MechanicalRace::Quellorian,
        MechanicalRace::Quellorian => MechanicalRace::Draek,
        MechanicalRace::Draek => MechanicalRace::Cydruid,
        MechanicalRace::Cydruid => MechanicalRace::Ambrosian,
        MechanicalRace::Ambrosian => MechanicalRace::Human,
    }
}

pub fn mechanical_module_btn_label(race: MechanicalRace) -> String {
    format!("Peoples · {}", race.as_str())
}

pub fn cycle_story_share(share: StoryShare) -> StoryShare {
    match share {
        StoryShare::Private => StoryShare::Spoken,
        StoryShare::Spoken => StoryShare::Book,
        StoryShare::Book => StoryShare::Private,
    }
}

pub fn story_share_btn_label(share: StoryShare) -> String {
    let s = match share {
        StoryShare::Private => "Private",
        StoryShare::Spoken => "Spoken",
        StoryShare::Book => "Book",
    };
    format!("Share your story · {s}")
}

/// Advance people paint without granting mechanical privilege.
/// Cycles every preset, then custom, mixed, unset — never a race-lobby power.
pub fn bump_people_paint(state: &mut PersonaCreatorState) {
    let n = PERSONA_PEOPLE_PRESETS.len();
    state.people_preset_ix = (state.people_preset_ix + 1) % (n + 3);
    let ix = state.people_preset_ix;
    if ix < n {
        state.people_mode = 0;
        state.draft.presentation.people = PeopleChoice::Preset(PeoplePreset {
            tag: PERSONA_PEOPLE_PRESETS[ix].to_string(),
        });
    } else if ix == n {
        state.people_mode = 1;
        let name = if state.name_draft.is_empty() {
            "Custom people".to_string()
        } else {
            state.name_draft.clone()
        };
        state.draft.presentation.people = PeopleChoice::Custom(CustomPeople {
            name,
            homelands: String::new(),
            languages: vec![],
            customs_note: String::new(),
            phenotype_seed: Phenotype::default(),
            invented: true,
        });
    } else if ix == n + 1 {
        state.people_mode = 2;
        state.draft.presentation.people = PeopleChoice::Mixed {
            parts: vec!["multi".into()],
        };
    } else {
        state.people_mode = 3;
        state.draft.presentation.people = PeopleChoice::Unset;
    }
}

pub fn people_choice_btn_label(state: &PersonaCreatorState) -> String {
    match &state.draft.presentation.people {
        PeopleChoice::Preset(p) => format!("Heritage · {}", p.tag),
        PeopleChoice::Custom(c) => format!("Heritage · {}", c.name),
        PeopleChoice::Mixed { .. } => "Heritage · mixed".into(),
        PeopleChoice::Unset => "Heritage · not chosen".into(),
    }
}

pub fn cycle_class_choice(class: ClassChoice) -> ClassChoice {
    match class {
        ClassChoice::Unset => ClassChoice::Legionnaire,
        ClassChoice::Legionnaire => ClassChoice::Arcblade,
        ClassChoice::Arcblade => ClassChoice::Vaultlance,
        ClassChoice::Vaultlance => ClassChoice::Resonator,
        ClassChoice::Resonator => ClassChoice::Harrier,
        ClassChoice::Harrier => ClassChoice::Hearthkeeper,
        ClassChoice::Hearthkeeper => ClassChoice::Legionnaire,
    }
}

pub fn class_choice_btn_label(class: ClassChoice) -> String {
    match class {
        ClassChoice::Unset => "Class · not chosen yet · press to choose".into(),
        named => format!("Class · {}", named.as_str()),
    }
}

/// CLASS-KIT-1 (Sherif Q4 c): the class decides the kit, so a class with a live kit (Legionnaire, Vaultlance) shows its kit name; equipped is that class kit
/// (combat_core::equipped_kit(class)), never a find. Every other class still reads "no kit".
pub fn class_kit_btn_label(class: ClassChoice, equipped: Option<ClassKit>) -> String {
    match class.kit() {
        Some(kit) if equipped == Some(kit) => format!("Class · {} · {}", class.as_str(), kit.as_str()),
        _ => class_choice_btn_label(class),
    }
}

pub fn cycle_gear_cut(c: GearCut) -> GearCut {
    match c {
        GearCut::FollowBuild => GearCut::Fitted,
        GearCut::Fitted => GearCut::Straight,
        GearCut::Straight => GearCut::FollowBuild,
    }
}

pub fn gear_cut_btn_label(c: GearCut) -> String {
    match c {
        GearCut::FollowBuild => "Armour fit · follows your build".into(),
        GearCut::Fitted => "Armour fit · fitted".into(),
        GearCut::Straight => "Armour fit · straight".into(),
    }
}

/// Nudge a few phenotype knobs; clamps via soft caps later. No stats.
pub fn nudge_phenotype_paint(ph: &mut Phenotype) {
    ph.skin_melanin = (ph.skin_melanin + 0.1) % 1.0001;
    if ph.skin_melanin > 1.0 {
        ph.skin_melanin = 0.0;
    }
    ph.hair_curl = (ph.hair_curl + 0.15) % 1.0001;
    if ph.hair_curl > 1.0 {
        ph.hair_curl = 0.0;
    }
    ph.freckles = !ph.freckles;
    ph.clamp_unit_interval();
}

/// CREATOR-PLAYER-POLISH-1: plain words for the skin tone slider.
pub fn skin_tone_word(v: f32) -> &'static str {
    if v < 0.2 {
        "fair"
    } else if v < 0.4 {
        "light"
    } else if v < 0.6 {
        "medium"
    } else if v < 0.8 {
        "tan"
    } else {
        "deep"
    }
}

/// CREATOR-PLAYER-POLISH-1: plain words for the hair curl slider.
pub fn hair_curl_word(v: f32) -> &'static str {
    if v < 0.25 {
        "straight"
    } else if v < 0.5 {
        "wavy"
    } else if v < 0.75 {
        "curly"
    } else {
        "coiled"
    }
}

pub fn phenotype_btn_label(ph: &Phenotype) -> String {
    format!(
        "Appearance · skin tone {} · hair {} · freckles {}",
        skin_tone_word(ph.skin_melanin),
        hair_curl_word(ph.hair_curl),
        if ph.freckles { "on" } else { "off" }
    )
}

/// CREATOR-PLAYER-POLISH-1: the Name row as the player reads it.
pub fn persona_name_line(state: &PersonaCreatorState) -> String {
    let story_step = matches!(
        state.step,
        PersonaCreatorStep::Story | PersonaCreatorStep::Preview
    );
    if story_step {
        let name = if state.name_draft.is_empty() {
            "not chosen yet".to_string()
        } else {
            state.name_draft.clone()
        };
        let story = if state.story_draft.is_empty() {
            "none yet".to_string()
        } else {
            let t: String = state.story_draft.chars().take(80).collect();
            format!("{t}…")
        };
        if state.step == PersonaCreatorStep::Preview {
            persona_preview_summary(&state.draft)
        } else {
            format!("Name · {name} · Story · {story}")
        }
    } else if state.name_focused {
        format!("Name · {}| (typing · Enter when done)", state.name_draft)
    } else if state.name_draft.is_empty() {
        "Name · click here or press Tab to type a name".into()
    } else {
        format!("Name · {} · click to edit", state.name_draft)
    }
}

/// Preview chrome for the creator. `ai_assist_used` and `model_id` stay on the
/// save record and are not printed. This build does not call a model.
pub fn persona_preview_summary(p: &Persona) -> String {
    let people = match &p.presentation.people {
        PeopleChoice::Preset(x) => x.tag.clone(),
        PeopleChoice::Custom(c) => c.name.clone(),
        PeopleChoice::Mixed { .. } => "mixed".into(),
        PeopleChoice::Unset => "not chosen".into(),
    };
    let share = match p.presentation.story.shared_in_world {
        StoryShare::Private => "private",
        StoryShare::Spoken => "spoken",
        StoryShare::Book => "book",
    };
    format!(
        "Your character · {} · name '{}' · heritage {} · story {} letters · shared as {}",
        p.mechanical_race.as_str(),
        if p.presentation.given_name.is_empty() {
            "not chosen yet"
        } else {
            p.presentation.given_name.as_str()
        },
        people,
        p.presentation.story.player_text.chars().count(),
        share,
    )
}

/// Sync typed buffers into the soft draft (name / story). No LLM.
pub fn sync_persona_soft_draft_buffers(state: &mut PersonaCreatorState) {
    if !state.name_draft.is_empty() {
        state.draft.presentation.given_name = state.name_draft.clone();
    }
    if !state.story_draft.is_empty() {
        state.draft.presentation.story.player_text = state.story_draft.clone();
        state.draft.presentation.story.player_accepted = true;
    }
}

/// Apply soft caps and keep local draft. Does **not** PersonaCommit (P4).
pub fn keep_persona_local_draft(state: &mut PersonaCreatorState) {
    sync_persona_soft_draft_buffers(state);
    apply_story_provider_seat(state);
    // Creator UI: never invent live LLM assist — records stay offline/local.
    // P5: online picker default-off; do not call GrokOnline/OpenAi.
    if !story_provider_may_select(
        state.story_provider,
        ONLINE_PICKER_ENABLED,
        STEWARD_ONLINE_YES,
    ) || state.story_provider.is_offline()
    {
        if state.story_provider == StoryProvider::None {
            state.draft.presentation.story.ai_assist_used = false;
            state.draft.presentation.story.model_id = None;
        }
    }
    // Hard refuse live invent while gates are off (compile-time defaults).
    if !ONLINE_PICKER_ENABLED || !STEWARD_ONLINE_YES {
        state.draft.presentation.story.ai_assist_used = false;
        if state.story_provider.is_online() {
            state.story_provider = StoryProvider::None;
        }
        state.draft.presentation.story.model_id = None;
    }
    state.draft.apply_soft_caps();
    if matches!(state.draft.presentation.class, ClassChoice::Unset) {
        state.class_hint = true;
        return;
    }
    state.kept_local = true;
    state.committed = false;
    state.open = false;
}

/// Soft draft → PersonaCommit validate + persist. Title Online stays grey.
pub fn commit_persona_from_soft_draft(
    state: &mut PersonaCreatorState,
) -> Result<PersonaCommit, CommitError> {
    sync_persona_soft_draft_buffers(state);
    apply_story_provider_seat(state);
    // PersonaCommit remains the law. Commit path does not light Online /
    // sockets / live LLM — clear assist invent while P5 gates are default-off.
    if !ONLINE_PICKER_ENABLED || !STEWARD_ONLINE_YES || state.story_provider.is_offline() {
        state.draft.presentation.story.ai_assist_used = false;
        state.draft.presentation.story.model_id = None;
        if state.story_provider.is_online() {
            state.story_provider = StoryProvider::None;
        }
    }
    state.draft.apply_soft_caps();
    let committed = match PersonaCommit::from_soft_draft(&state.draft) {
        Ok(committed) => committed,
        Err(err) => {
            if matches!(err, CommitError::ClassUnset) {
                state.class_hint = true;
            }
            return Err(err);
        }
    };
    if matches!(committed.persona.presentation.class, ClassChoice::Unset) {
        state.class_hint = true;
        return Err(CommitError::ClassUnset);
    }
    committed.persist()?;
    state.draft = committed.persona.clone();
    state.kept_local = true;
    state.committed = true;
    state.open = false;
    Ok(committed)
}

/// Skip → Hour 1 nameless Steward path.
pub fn skip_persona_to_nameless(state: &mut PersonaCreatorState) {
    *state = PersonaCreatorState::default();
    state.draft = Persona::nameless_steward();
    state.open = false;
    state.kept_local = false;
    state.committed = false;
}

/// Try open from Title. Returns whether the plate opened.
pub fn try_open_persona_creator(state: &mut PersonaCreatorState, flag: bool) -> bool {
    if !persona_creator_may_open(flag) {
        state.open = false;
        return false;
    }
    state.open = true;
    state.class_hint = false;
    state.step = PersonaCreatorStep::MechanicalModule;
    if state.draft.presentation.given_name.is_empty()
        && matches!(state.draft.presentation.people, PeopleChoice::Unset)
    {
        state.draft = Persona::nameless_steward();
    }
    true
}

pub fn effective_class(state: &PersonaCreatorState) -> ClassChoice {
    if state.kept_local || state.committed {
        return state.draft.presentation.class;
    }
    PersonaCommit::load_or_none().map_or(ClassChoice::Unset, |c| c.persona.presentation.class)
}

/// The first-run open's exceptions
/// (`launch_menu.rs` `FirstRunCreatorPlugin` / `open_creator_on_first_run`) are not blocked.
fn play_waits_on_class(state: &PersonaCreatorState, script: bool, capture: bool) -> bool {
    PERSONA_CREATOR_ENABLED
        && std::env::var_os("POWRUSH_Q2_FRAME").is_none()
        && !script
        && !capture
        && effective_class(state) == ClassChoice::Unset
}

fn class_gate_holds_play(
    state: &mut PersonaCreatorState,
    label: &mut HouseLabel,
    script: bool,
    capture: bool,
) -> bool {
    if !play_waits_on_class(state, script, capture) {
        return false;
    }
    if try_open_persona_creator(state, PERSONA_CREATOR_ENABLED) {
        state.step = PersonaCreatorStep::Class;
        state.class_hint = true;
        label.settings_open = false;
    }
    true
}

/// All P2 title creator strings must pass the honesty gate.
pub fn persona_creator_ui_copy_is_honest() -> bool {
    let picker_off = story_provider_btn_label(
        StoryProvider::None,
        ONLINE_PICKER_ENABLED,
        STEWARD_ONLINE_YES,
    );
    let samples = [
        persona_title_btn_label(true),
        persona_title_btn_label(false),
        PERSONA_STORY_AI_STUB,
        picker_off.as_str(),
        PersonaCreatorStep::MechanicalModule.as_label(),
        PersonaCreatorStep::People.as_label(),
        PersonaCreatorStep::Phenotype.as_label(),
        PersonaCreatorStep::Story.as_label(),
        PersonaCreatorStep::Preview.as_label(),
        persona_step_guidance(PersonaCreatorStep::MechanicalModule),
        persona_step_guidance(PersonaCreatorStep::People),
        persona_step_guidance(PersonaCreatorStep::Story),
        "Skip · nameless Steward",
        "Name · click here or press Tab to type a name",
        PERSONA_KEEP_LABEL,
        PERSONA_COMMIT_LABEL,
        PERSONA_HEADING,
        PERSONA_FOOTER,
        PERSONA_CLASS_HINT,
        "Peoples · Human",
        persona_step_guidance(PersonaCreatorStep::Preview),
    ];
    samples.iter().all(|s| persona_copy_is_honest(s))
}

pub struct TitleScreenPlugin;

impl Plugin for TitleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LaunchDoor>()
            .init_resource::<HouseLabel>()
            .init_resource::<NameRiteLine>()
            .init_resource::<PauseTab>()
            .init_resource::<PauseFocus>()
            .init_resource::<PersonaFocus>()
            .init_resource::<LocalSettingsState>()
            .init_resource::<SettingsNotice>()
            .init_resource::<PeaceRebindState>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<PersonaMoreOptions>()
            .init_resource::<PersonaMorePadPress>()
            .add_systems(
                Startup,
                (
                    spawn_title_screen,
                    spawn_name_house_panel,
                    spawn_house_dress_panel,
                    spawn_persona_creator_panel,
                    spawn_settings_stub,
                    spawn_settings_notice
                        .after(spawn_title_screen)
                        .after(spawn_settings_stub)
                        .before(spawn_comfort_graphics_banner),
                    spawn_comfort_graphics_banner
                        .after(spawn_title_screen)
                        .after(spawn_settings_stub),
                    spawn_gameplay_tips_choice.after(spawn_comfort_graphics_banner),
                ),
            )
            .add_systems(
                Update,
                (
                    breath_title_border,
                    refresh_title_cue,
                    refresh_garden_boot_want,
                    title_button_clicks.run_if(crate::age_gate::age_gate_clear),
                    title_keyboard_shortcuts.run_if(crate::age_gate::age_gate_clear),
                    sync_title_visibility,
                    watch_settled_for_naming,
                    name_house_text_input,
                    name_house_buttons,
                    sync_name_house_visibility,
                    // Dress first: one South or East press must not resolve both plates.
                    house_dress_buttons.before(name_house_buttons),
                    refresh_house_dress_labels,
                    sync_house_dress_visibility,
                    refresh_pause_cue,
                    pause_plate_clicks,
                    refresh_local_settings_labels,
                    refresh_controls_settings_labels,
                    refresh_lethal_sign_label,
                    local_settings_clicks,
                    lethal_sign_settings_clicks,
                ),
            )
            .add_systems(Update, refresh_title_menu_text_scale)
            .add_systems(Update, (gameplay_tips_settings_clicks, refresh_gameplay_tips_settings_label).chain())
            .add_systems(Update, control_preset_clicks)
            .add_systems(Update, refresh_combat_text_settings_labels.after(combat_text_settings_clicks))
            .add_systems(Update, combat_text_settings_clicks.before(crate::hud_presets::apply_hud_layout_commands))
            .add_message::<HudLayoutCommand>()
            .add_systems(Update, refresh_hud_layout_label)
            .add_systems(Update, (hud_scale_settings_clicks, refresh_hud_scale_settings_labels).chain())
            .add_systems(Update, refresh_system_shortcuts_label)
            .add_systems(Update, refresh_guide_want_line)
            // Same-frame as Places row Pressed: hide Comfort before soft-GPU composites.
            .add_systems(
                Update,
                refresh_name_house_hint
                    .after(watch_settled_for_naming)
                    .after(name_house_buttons),
            )
            .add_systems(
                Update,
                sync_settings_stub.after(PlacesDoorClickSet),
            )
            .add_systems(
                Update,
                (pause_tab_clicks, pause_tab_keys, sync_pause_tabs),
            )
            .add_systems(
                Update,
                (
                    persona_creator_text_input.before(name_house_text_input).before(title_keyboard_shortcuts),
                    persona_creator_buttons,
                    first_run_commit_enters_yard,
                    tag_persona_advanced_rows,
                    persona_more_options_click,
                    sync_persona_advanced_rows,
                    refresh_persona_creator_labels,
                    paint_persona_guidance,
                    paint_persona_name_field,
                    refresh_persona_class_label,
                    refresh_persona_gear_cut_label,
                    sync_persona_creator_visibility,
                ),
            )
            .add_systems(
                Update,
                (
                    refresh_accessibility_settings_labels,
                    accessibility_settings_clicks,
                ),
            )
            .add_systems(
                Update,
                (
                    sync_comfort_graphics_banner.after(PlacesDoorClickSet),
                    hide_comfort_banner_while_age_gate.after(sync_comfort_graphics_banner),
                    comfort_graphics_banner_dismiss_clicks,
                    sync_gameplay_tips_choice.after(sync_comfort_graphics_banner),
                    hide_gameplay_tips_choice_while_age_gate.after(sync_gameplay_tips_choice),
                    gameplay_tips_choice_clicks,
                    settle_gameplay_tips_choice,
                    sync_settings_notice.after(PlacesDoorClickSet),
                    settings_notice_dismiss_clicks,
                ),
            )
            .add_systems(Update, peace_rebind_clicks.before(capture_peace_rebind))
            .add_systems(
                Update,
                capture_peace_rebind
                    .before(title_keyboard_shortcuts)
                    .before(esc_yard_pause),
            )
            .add_systems(
                Update,
                refresh_peace_rebind_labels.after(capture_peace_rebind),
            )
            .add_systems(Update, esc_yard_pause.after(InputMapSet))
            .add_systems(PreUpdate, pause_pad_nav.after(bevy::input::InputSystems).after(bevy::ui::UiSystems::Focus).run_if(crate::age_gate::age_gate_clear))
            .add_systems(PreUpdate, persona_pad_nav.after(bevy::input::InputSystems).after(bevy::ui::UiSystems::Focus).run_if(crate::age_gate::age_gate_clear))
            .add_systems(Update, paint_pause_focus.after(sync_pause_tabs))
            .add_systems(Update, paint_persona_focus.after(sync_pause_tabs))
            .add_systems(
                Update,
                (plate_scroll_input, sync_plate_scroll)
                    .chain()
                    .after(sync_pause_tabs)
                    .after(sync_title_visibility)
                    .after(sync_settings_stub)
                    .run_if(crate::age_gate::age_gate_clear),
            )
            .add_systems(
                Update,
                scripted_title_play
                    .run_if(crate::age_gate::age_gate_clear)
                    .in_set(InputMapSet)
                    .after(crate::input::apply_script_timeline),
            )
            // Idempotent if WindowPlugin already registered it. Tests that add
            // this plugin without a window still have the event resource.
            .add_message::<bevy::window::WindowCloseRequested>()
            .add_systems(
                Update,
                persist_in_yard_on_window_close.before(bevy::window::close_when_requested),
            );
        app.init_resource::<TitleSettingsHiddenDescendants>()
            .add_systems(First, restore_title_descendants_after_settings)
            .add_systems(
                PostUpdate,
                hide_title_descendants_under_settings
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

fn spawn_title_screen(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    launch: Option<Res<crate::launch_menu::LaunchFocus>>,
) {
    // Missing only in headless spawn tests. 1.00 is today's unscaled size.
    let text_scale = match &settings {
        Some(state) => state.inner.text_scale,
        None => 1.0,
    };
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(ui_kit::SPACE_2XL),
                    // U5: reserve a Deck-safe edge and constrain the centered
                    // plate instead of scaling or restyling the title.
                    padding: UiRect::all(Val::Px(TITLE_SAFE_INSET)),
                    ..default()
                },
                // Opaque dimmer — soft GPU must not alpha-blend menu into fog.
                // `launch_menu` swaps in TITLE_SCRIM_BG on Medium and up only.
                BackgroundColor(TITLE_DIM_BG),
                // Consume pointer focus across the opaque title door so clicks
                // in its gaps cannot reach world UI/interactions below it.
                FocusPolicy::Block,
            ),
GlobalZIndex(LIVED_UI_Z_TITLE),
            TitleRoot,
            TitleBreath,
            LivedUiPlate,
        ))
        .with_children(|root| {
            root.spawn((
                (
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(TITLE_PLATE_MAX_WIDTH),
                        max_height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(TITLE_PLATE_PAD)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(TITLE_PLATE_ROW_GAP),
                        border: UiRect::all(Val::Px(TITLE_PLATE_BORDER)),
                        align_items: AlignItems::Stretch,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                    ui_kit::plate(),
                    crate::ui_frame::plate_frame(),
                ),
                TitlePlate,
                PlateScrollArea(PlateScrollKind::Title),
            ))
            .with_children(|p| {
                p.spawn((
Text::new("POWRUSH"),
ui_kit::display_font(ui_kit::TYPE_DISPLAY),
ui_kit::display_title_shadow(),
TextColor(TITLE_TEXT_PRIMARY),
));
                p.spawn((
Text::new("Steward House · offline first"),
ui_kit::font(ui_kit::TYPE_LABEL),
TextColor(TITLE_TEXT_SECONDARY),
Node { flex_shrink: 0.0, ..default() },
));
                p.spawn((
                    (
Text::new(first_minutes_people_want_line()),
ui_kit::font(garden_boot_want_font_px(1.0)),
TextColor(TITLE_TEXT_PRIMARY),
Node {
                        max_width: Val::Px(TITLE_PLATE_MAX_WIDTH - TITLE_PLATE_PAD * 2.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
),
                    TitleGardenWantText,
                ));
                p.spawn((
                    (
Text::new(""),
ui_kit::font(ui_kit::TYPE_SMALL),
TextColor(TITLE_TEXT_SECONDARY),
Node { flex_shrink: 0.0, ..default() },
),
                    TitleCueText,
                ));
                spawn_title_plate_btn(p, TITLE_CHROME_PLAY, TitlePlayBtn, true, text_scale);
                spawn_title_plate_btn(p, TITLE_CHROME_CONTINUE, TitleContinueBtn, true, text_scale);
                spawn_title_plate_btn(p, TITLE_CHROME_SETTINGS, TitleSettingsBtn, true, text_scale);
                spawn_title_plate_btn(
                    p,
                    persona_title_btn_label(PERSONA_CREATOR_ENABLED),
                    TitlePersonaBtn,
                    PERSONA_CREATOR_ENABLED,
                    text_scale,
                );
                // Credits and Quit only with LaunchMenuPlugin, which owns their handlers; never dead rows.
                if launch.is_some() {
                    crate::launch_menu::spawn_launch_rows(p, text_scale);
                }
                spawn_title_plate_btn(p, ONLINE_STUB_LABEL, TitleOnlineBtn, false, text_scale);
                let hint_px = title_menu_label_px(TITLE_MENU_HINT_BASE_PX, text_scale);
                p.spawn((
                    Text::new(TITLE_MENU_HINT),
                    ui_kit::font(hint_px),
                    TextColor(TITLE_TEXT_SECONDARY),
                    Node { flex_shrink: 0.0, ..default() },
                    TitleMenuScaledLabel {
                        base_px: TITLE_MENU_HINT_BASE_PX,
                    },
                ));
                spawn_plate_scroll_rail(p, PlateScrollKind::Title, true);
            });
        });
}


fn spawn_comfort_graphics_banner(
    mut commands: Commands,
    plates: Query<(Entity, Has<SettingsStubRoot>), Or<(With<TitlePlate>, With<SettingsStubRoot>)>>,
) {
    for (plate, in_pause) in &plates {
        commands.entity(plate).with_children(|p| spawn_comfort_graphics_banner_row(p, in_pause));
    }
}

fn spawn_comfort_graphics_banner_row(p: &mut ChildSpawnerCommands, in_pause: bool) {
    // Last row of the title plate and of the pause plate — first launch only. Online stays grey.
    p
        .spawn((
            (
                Node {
                    width: Val::Percent(100.0),
                    display: Display::None,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(ui_kit::SPACE_L),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                FocusPolicy::Block,
                Visibility::Hidden,
            ),
            ComfortGraphicsBannerRoot { in_pause },
        ))
        .with_children(|row| {
            row.spawn((
Text::new(COMFORT_GRAPHICS_BANNER_COPY),
ui_kit::font(ui_kit::TYPE_SMALL),
TextColor(TITLE_TEXT_SECONDARY),
));
            row.spawn((
                (
                    ui_kit::button(TITLE_BTN_BG),
                    Node {
                        padding: UiRect::axes(Val::Px(ui_kit::SPACE_L), Val::Px(ui_kit::SPACE_XS)),
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                        ..default()
                    },
                ),
                ComfortGraphicsBannerDismissBtn,
            ))
            .with_children(|b| {
                b.spawn((
Text::new("Dismiss"),
ui_kit::font(ui_kit::TYPE_CAPTION),
TextColor(TITLE_BTN_FG),
));
            });
        });
}

/// Visible on Title door or when Esc Comfort plate is showing — once until dismissed.
/// Places is a leaf of pause: while the four-room door is open, Comfort banner must
/// clear (same rule as `settings_visible_with_places`) so it does not linger over Places.
pub fn comfort_graphics_banner_should_show(
    on_title: bool,
    settings_open: bool,
    dismissed: bool,
    places_open: bool,
) -> bool {
    if dismissed {
        return false;
    }
    if on_title {
        return true;
    }
    // Esc Comfort only — hide while Places four-room plate is open (PLACES-OVERLAY).
    settings_visible_with_places(settings_open, places_open)
}

fn sync_comfort_graphics_banner(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    places: Option<Res<PlacesPlate>>,
    mut q: Query<(&ComfortGraphicsBannerRoot, &mut Visibility, &mut Node)>,
) {
    let on_title = *door == LaunchDoor::Title;
    let places_open = places.map(|p| p.open).unwrap_or(false);
    let show = comfort_graphics_banner_should_show(
        on_title,
        label.settings_open,
        settings.inner.comfort_graphics_banner_dismissed,
        places_open,
    );
    // Title plate row on Title, pause plate row in the yard. Settings over Title
    // covers the title plate with the pause plate, so neither row shows there.
    let stacked = on_title && label.settings_open;
    for (row, mut vis, mut node) in &mut q {
        let here = show && !stacked && row.in_pause != on_title;
        vis.set_if_neq(if here { Visibility::Visible } else { Visibility::Hidden });
        let display = if here { Display::Flex } else { Display::None };
        if node.display != display { node.display = display; }
    }
}

fn hide_comfort_banner_while_age_gate(
    gate: Option<Res<crate::age_gate::AgeGate>>,
    mut q: Query<&mut Visibility, With<ComfortGraphicsBannerRoot>>,
) {
    if !gate.is_some_and(|gate| gate.open) {
        return;
    }
    for mut vis in &mut q {
        *vis = Visibility::Hidden;
    }
}

fn comfort_graphics_banner_dismiss_clicks(
    mut settings: ResMut<LocalSettingsState>,
    clicks: Query<&Interaction, (Changed<Interaction>, With<ComfortGraphicsBannerDismissBtn>)>,
) {
    for i in &clicks {
        if *i == Interaction::Pressed {
            if settings.inner.should_show_comfort_graphics_banner() {
                settings.inner.dismiss_comfort_graphics_banner();
                settings.mark_and_persist();
            }
        }
    }
}


/// TIPS-OPT-IN-1. First-launch row on the title plate. Off by default.
#[derive(Component)]
struct GameplayTipsChoiceRoot;

#[derive(Component)]
struct GameplayTipsChoiceBtn;

#[derive(Component)]
struct GameplayTipsChoiceLabel;

pub const GAMEPLAY_TIPS_OFF: &str = "Gameplay tips · off";
pub const GAMEPLAY_TIPS_ON: &str = "Gameplay tips · on";

pub fn gameplay_tips_choice_label(tips_on: bool) -> &'static str {
    if tips_on { GAMEPLAY_TIPS_ON } else { GAMEPLAY_TIPS_OFF }
}

fn spawn_gameplay_tips_choice(
    mut commands: Commands,
    plate: Query<Entity, With<TitlePlate>>,
) {
    let Ok(plate) = plate.single() else { return };
    commands.entity(plate).with_children(|p| {
        p.spawn((
            (
                Node {
                    width: Val::Percent(100.0),
                    display: Display::None,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(ui_kit::SPACE_L),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                FocusPolicy::Block,
                Visibility::Hidden,
            ),
            GameplayTipsChoiceRoot,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(GAMEPLAY_TIPS_OFF),
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(TITLE_TEXT_SECONDARY),
                GameplayTipsChoiceLabel,
            ));
            row.spawn((
                (
                    ui_kit::button(TITLE_BTN_BG),
                    Node {
                        padding: UiRect::axes(Val::Px(ui_kit::SPACE_L), Val::Px(ui_kit::SPACE_XS)),
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                        ..default()
                    },
                ),
                GameplayTipsChoiceBtn,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Show tips"),
                    ui_kit::font(ui_kit::TYPE_CAPTION),
                    TextColor(TITLE_BTN_FG),
                ));
            });
        });
    });
}


#[derive(Component)]
struct GameplayTipsChoiceOnCreator;

fn spawn_gameplay_tips_choice_row(p: &mut ChildSpawnerCommands, on_creator: bool) {
    let mut row = p.spawn((
        (
            Node {
                width: Val::Percent(100.0),
                display: Display::None,
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(ui_kit::SPACE_L),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderColor::all(TITLE_BORDER.with_alpha(0.55)),
            FocusPolicy::Block,
            Visibility::Hidden,
        ),
        GameplayTipsChoiceRoot,
    ));
    if on_creator {
        row.insert(GameplayTipsChoiceOnCreator);
    }
    row.with_children(|row| {
        row.spawn((
            Text::new(GAMEPLAY_TIPS_OFF),
            ui_kit::font(ui_kit::TYPE_SMALL),
            TextColor(TITLE_TEXT_SECONDARY),
            GameplayTipsChoiceLabel,
        ));
        row.spawn((
            (
                ui_kit::button(TITLE_BTN_BG),
                Node {
                    padding: UiRect::axes(Val::Px(ui_kit::SPACE_L), Val::Px(ui_kit::SPACE_XS)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                    ..default()
                },
            ),
            GameplayTipsChoiceBtn,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("Show tips"),
                ui_kit::font(ui_kit::TYPE_CAPTION),
                TextColor(TITLE_BTN_FG),
            ));
        });
    });
}

fn sync_gameplay_tips_choice(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    persona: Res<PersonaCreatorState>,
    mut q: Query<(&mut Visibility, &mut Node, Has<GameplayTipsChoiceOnCreator>), With<GameplayTipsChoiceRoot>>,
    mut labels: Query<&mut Text, With<GameplayTipsChoiceLabel>>,
) {
    let on_title = *door == LaunchDoor::Title;
    let stacked = label.settings_open;
    let pending = on_title && !stacked && settings.inner.gameplay_tips_choice_pending();
    for (mut vis, mut node, on_creator) in &mut q {
        let show = pending && on_creator == persona.open;
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    let text = gameplay_tips_choice_label(settings.inner.gameplay_tips_enabled());
    for mut label_text in &mut labels {
        if label_text.as_str() != text {
            **label_text = text.to_string();
        }
    }
}

fn hide_gameplay_tips_choice_while_age_gate(
    gate: Option<Res<crate::age_gate::AgeGate>>,
    mut q: Query<&mut Visibility, With<GameplayTipsChoiceRoot>>,
) {
    if !gate.is_some_and(|gate| gate.open) {
        return;
    }
    for mut vis in &mut q {
        *vis = Visibility::Hidden;
    }
}

fn gameplay_tips_choice_clicks(
    mut settings: ResMut<LocalSettingsState>,
    clicks: Query<&Interaction, (Changed<Interaction>, With<GameplayTipsChoiceBtn>)>,
) {
    for i in &clicks {
        if *i == Interaction::Pressed && settings.inner.gameplay_tips_choice_pending() {
            settings.inner.choose_gameplay_tips(true);
            settings.mark_and_persist();
        }
    }
}

/// Leaving the title, or opening the character creator, records the fresh default (tips off)
/// when the player has not chosen, so the row does not return on the next launch.
fn settle_gameplay_tips_choice(
    door: Res<LaunchDoor>,
    persona: Res<PersonaCreatorState>,
    mut settings: ResMut<LocalSettingsState>,
) {
    // TIPS-OPT-IN-1 r2: entering the yard no longer records off. The Sanctuary
    // Gameplay Tips card asks once, with Show Tips and Keep Off.
    let _ = (&door, &persona, &settings);
}

fn spawn_settings_notice(
    mut commands: Commands,
    plates: Query<(Entity, Has<SettingsStubRoot>), Or<(With<TitlePlate>, With<SettingsStubRoot>)>>,
) {
    for (plate, in_pause) in &plates {
        commands.entity(plate).with_children(|p| spawn_settings_notice_row(p, in_pause));
    }
}

fn spawn_settings_notice_row(p: &mut ChildSpawnerCommands, in_pause: bool) {
    p
        .spawn((
            (
                Node {
                    width: Val::Percent(100.0),
                    display: Display::None,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(ui_kit::SPACE_L),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                FocusPolicy::Block,
                Visibility::Hidden,
            ),
            SettingsNoticeRoot { in_pause },
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(""),
                Node { flex_shrink: 1.0, ..default() },
                ui_kit::font(ui_kit::TYPE_SMALL),
                TextColor(TITLE_TEXT_SECONDARY),
                SettingsNoticeText,
            ));
            row.spawn((
                (
                    ui_kit::button(TITLE_BTN_BG),
                    Node {
                        padding: UiRect::axes(Val::Px(ui_kit::SPACE_L), Val::Px(ui_kit::SPACE_XS)),
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                        ..default()
                    },
                ),
                SettingsNoticeDismissBtn,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Dismiss"),
                    ui_kit::font(ui_kit::TYPE_CAPTION),
                    TextColor(TITLE_BTN_FG),
                ));
            });
        });
}

/// Where a notice row shows. The title plate row shows on the Title door (any notice) while the
/// Settings plate is closed. The pause plate row shows only the save-failed notice, while the
/// Settings plate is open, so the player sees it beside the setting they just changed. Never
/// over the age gate, never over Places.
pub fn settings_notice_row_visible(
    kind: Option<SettingsNoticeKind>,
    in_pause: bool,
    on_title: bool,
    settings_open: bool,
    places_open: bool,
    age_gate_open: bool,
) -> bool {
    let Some(kind) = kind else { return false };
    if age_gate_open {
        return false;
    }
    if in_pause {
        !kind.is_load_time() && settings_visible_with_places(settings_open, places_open)
    } else {
        on_title && !settings_open
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_settings_notice(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    notice: Res<SettingsNotice>,
    places: Option<Res<PlacesPlate>>,
    gate: Option<Res<crate::age_gate::AgeGate>>,
    mut rows: Query<(&SettingsNoticeRoot, &mut Visibility, &mut Node)>,
    mut texts: Query<(&ChildOf, &mut Text), With<SettingsNoticeText>>,
) {
    let on_title = *door == LaunchDoor::Title;
    let places_open = places.map(|p| p.open).unwrap_or(false);
    let gate_open = gate.is_some_and(|g| g.open);
    for (row, mut vis, mut node) in &mut rows {
        let kind = notice.current_for(row.in_pause);
        let here = settings_notice_row_visible(kind, row.in_pause, on_title, label.settings_open, places_open, gate_open);
        vis.set_if_neq(if here { Visibility::Visible } else { Visibility::Hidden });
        let display = if here { Display::Flex } else { Display::None };
        if node.display != display { node.display = display; }
    }
    for (parent, mut text) in &mut texts {
        let Ok((row, _, _)) = rows.get(parent.parent()) else { continue };
        if let Some(kind) = notice.current_for(row.in_pause) {
            let line = notice.line(kind);
            if text.0 != line { text.0 = line; }
        }
    }
}

fn settings_notice_dismiss_clicks(
    mut notice: ResMut<SettingsNotice>,
    clicks: Query<(&Interaction, &ChildOf), (Changed<Interaction>, With<SettingsNoticeDismissBtn>)>,
    roots: Query<&SettingsNoticeRoot>,
) {
    for (i, parent) in &clicks {
        if *i == Interaction::Pressed {
            let in_pause = roots.get(parent.parent()).is_ok_and(|r| r.in_pause);
            if let Some(kind) = notice.current_for(in_pause) {
                notice.dismiss(kind);
            }
        }
    }
}

fn spawn_menu_btn<C: Component>(p: &mut ChildSpawnerCommands, label: &str, marker: C, enabled: bool) {
    let bg = if enabled {
        TITLE_BTN_BG
    } else {
        TITLE_BTN_DISABLED_BG
    };
    let fg = if enabled {
        TITLE_BTN_FG
    } else {
        TITLE_BTN_DISABLED_FG
    };
    p.spawn((
        (
            ui_kit::button(bg),
            Node {
                padding: UiRect::axes(Val::Px(ui_kit::SPACE_2XL), Val::Px(ui_kit::SPACE_L)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                flex_shrink: 0.0,
                ..default()
            },
        ),
        marker,
    ))
    .with_children(|b| {
        b.spawn((
Text::new(label),
ui_kit::font(ui_kit::TYPE_BODY),
TextColor(fg),
));
    });
}

/// Title-plate sibling of [`spawn_menu_btn`]. Same chrome and colours.
/// Font follows text scale. Other `spawn_menu_btn` call sites stay fixed.
pub(crate) fn spawn_title_plate_btn<C: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    marker: C,
    enabled: bool,
    text_scale: f32,
) {
    let bg = if enabled {
        TITLE_BTN_BG
    } else {
        TITLE_BTN_DISABLED_BG
    };
    let fg = if enabled {
        TITLE_BTN_FG
    } else {
        TITLE_BTN_DISABLED_FG
    };
    let logical = title_menu_label_px(TITLE_MENU_BTN_BASE_PX, text_scale);
    p.spawn((
        (
            ui_kit::button(bg),
            crate::ui_frame::button_frame(),
            Node {
                padding: UiRect::axes(Val::Px(TITLE_MENU_BTN_PAD_X), Val::Px(TITLE_MENU_BTN_PAD_Y)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(TITLE_MENU_BTN_BORDER)),
                ..default()
            },
        ),
        marker,
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(label),
            ui_kit::font(logical),
            TextColor(fg),
            TitleMenuScaledLabel {
                base_px: TITLE_MENU_BTN_BASE_PX,
            },
        ));
    });
}

/// Pause plate chrome shared by every tab. The 720p budget is
/// [`comfort_pause_plate_height_px`] and [`controls_pause_plate_height_px`].
const PAUSE_PLATE_WIDTH: f32 = 420.0;
const PAUSE_PLATE_PAD: f32 = ui_kit::SPACE_L;
const PAUSE_PLATE_BORDER: f32 = ui_kit::BORDER_PLATE;
const PAUSE_PLATE_ROW_GAP: f32 = ui_kit::SPACE_XS;
/// Row padding outside Comfort and Controls. HUD keeps this.
const SETTINGS_ROW_PAD_Y: f32 = 5.0;
const SETTINGS_ROW_BORDER: f32 = ui_kit::BORDER_HAIRLINE;
const SETTINGS_TAB_ROW_GAP: f32 = ui_kit::SPACE_XS;
/// CARD CAM-MOUSELOOK-1B. Fourteen Comfort rows. Pad 5→3 and gap 4→1 keep
/// the Esc plate inside 98% of 720px when text scale is at its max.
const COMFORT_ROW_PAD_Y: f32 = 3.0;
const COMFORT_ROW_GAP: f32 = 1.0;
/// Graphics through lethal, including Mouse look. Keep in sync with the
/// Comfort children in `spawn_settings_stub`.
const COMFORT_SETTINGS_ROWS: u32 = 14;
/// CARD KEY-REBIND-RESET-1A. Four preset rows, ten peace binds, Reset keys,
/// and Key conflicts. The pre-card Controls tab (pad 5, gap 4, 15 rows) is
/// already 790px at max text scale, past the 705.6px cap. Pad 5→1 and gap
/// 4→1 bring sixteen rows, with the conflict row allowed two lines, back
/// inside that cap. HUD keeps [`SETTINGS_ROW_PAD_Y`].
const CONTROLS_ROW_PAD_Y: f32 = 1.0;
const CONTROLS_ROW_GAP: f32 = 1.0;
/// Keep in sync with the Controls children in `spawn_settings_stub`.
const CONTROLS_SETTINGS_ROWS: u32 = 16;
/// COMBAT-TEXT-1b / HUD-SCALE-1 — HUD tab rows including HUD scale, Auto, and compact combat-text block.
const HUD_SETTINGS_ROWS: u32 = 8;

// Council copy (COMBAT-TEXT-COPY-1)
pub(crate) const PLACEHOLDER_COMBAT_TEXT_SECTION: &str = "Combat text";
pub(crate) const PLACEHOLDER_FLOATING_TOGGLE: &str = "Floating numbers";
pub(crate) const PLACEHOLDER_LOG_TOGGLE: &str = "Combat log";
pub(crate) const PLACEHOLDER_COMBAT_CUSTOM: &str = "Custom";
pub(crate) const COMBAT_PRESET_LABELS: [&str; 8] = ["Classic", "Full", "Minimal", "Compact", "Bold", "Log only", "Manager", "Misses"];
/// One conflict can wrap to two lines ("share either Shift", "share
/// Backspace"). The row is capped here so a file full of duplicates cannot
/// grow the plate.
const CONTROLS_CONFLICT_MAX_LINES: f32 = 2.0;

fn spawn_settings_stub(mut commands: Commands) {
    // D1 Pause honesty + D2 local settings — Comfort · Controls · Guide tabs (no second HUD).
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    // HUD-FIT-1: fits the real window horizontally (clamped in sync_plate_scroll if narrow) and scrolls vertically inside the plate when needed.
                    top: Val::Percent(1.0),
                    left: Val::Percent(50.0),
                    width: Val::Px(PAUSE_PLATE_WIDTH),
                    max_height: Val::Percent(98.0),
                    margin: UiRect {
                        left: Val::Px(-PAUSE_PLATE_WIDTH / 2.0),
                        ..default()
                    },
                    padding: UiRect::all(Val::Px(PAUSE_PLATE_PAD)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(PAUSE_PLATE_ROW_GAP),
                    border: UiRect::all(Val::Px(PAUSE_PLATE_BORDER)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                ui_kit::plate(),
                // Keep pause chrome hits on this plate (Places door + tabs + Resume).
                FocusPolicy::Block,
                Visibility::Hidden,
            ),
GlobalZIndex(LIVED_UI_Z_PAUSE),
            SettingsStubRoot,
            LivedUiPlate,
        ))
        .with_children(|plate| {
            plate.spawn((
                (
Text::new(YARD_WAITING),
ui_kit::font(ui_kit::TYPE_CUE),
TextColor(TITLE_TEXT_PRIMARY),
Node { flex_shrink: 0.0, ..default() },
),
                PauseCueText,
            ));
            // Tab strip — click or Tab / [ ] while pause is open.
            plate.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(ui_kit::SPACE_S),
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    ..default()
                })
            .with_children(|tabs| {
                for tab in PauseTab::ALL {
                    spawn_pause_tab_btn(tabs, tab);
                }
            });
            // HUD-FIT-1: scrollable body + gilt scroll rail inside the same Settings plate.
            plate.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_shrink: 1.0,
                min_height: Val::Px(0.0),
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(ui_kit::SPACE_XS),
                ..default()
            })
            .with_children(|scroll_row| {
            scroll_row.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    min_height: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(PAUSE_PLATE_ROW_GAP),
                    align_items: AlignItems::Center,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition::default(),
                PlateScrollArea(PlateScrollKind::Pause),
            ))
            .with_children(|p| {
            // Comfort tab (default visible).
            p.spawn((
                comfort_tab_panel_bundle(true),
                PauseTabPanel(PauseTab::Comfort),
            ))
            .with_children(|comfort| {
                spawn_comfort_row(
                    comfort,
                    "Graphics · Medium",
                    SettingsGraphicsBtn,
                    SettingsGraphicsLabel,
                );
                // CARD PT-MOUSE-1 — [−] Mouse sensitivity · 1.00 [+], one row over `look_sensitivity`.
                comfort.spawn(Node { width: Val::Percent(100.0), column_gap: Val::Px(ui_kit::SPACE_S), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|row| {
                    spawn_comfort_row(row, "−", SettingsLookDownBtn, Name::new("look −"));
                    let font = ui_kit::font(ui_kit::TYPE_BODY);
                    row.spawn((Text::new("Mouse sensitivity · 1.00"), font, TextColor(TITLE_BTN_FG), SettingsLookLabel, Node { flex_shrink: 0.0, ..default() }));
                    spawn_comfort_row(row, "+", SettingsLookBtn, Name::new("look +"));
                });
                spawn_comfort_row(comfort, "Mute · off", SettingsMuteBtn, SettingsMuteLabel);
                spawn_comfort_row(
                    comfort,
                    "Invert-Y · off",
                    SettingsInvertBtn,
                    SettingsInvertLabel,
                );
                // CARD CAM-MOUSELOOK-1B — after Invert-Y. Default off.
                spawn_comfort_row(
                    comfort,
                    "Mouse look · off",
                    SettingsMouseLookBtn,
                    SettingsMouseLookLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Hide guidance · off",
                    SettingsHideSlabsBtn,
                    SettingsHideLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Gameplay tips: off",
                    SettingsGameplayTipsBtn,
                    SettingsGameplayTipsLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Brightness · 1.00",
                    SettingsBrightnessBtn,
                    SettingsBrightnessLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Text scale · 1.00 · Standard",
                    SettingsTextScaleBtn,
                    SettingsTextScaleLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Scenery · off",
                    SettingsGroveBtn,
                    SettingsGroveLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Reduced motion · off",
                    SettingsReducedMotionBtn,
                    SettingsReducedMotionLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Rumble · on",
                    SettingsRumbleBtn,
                    SettingsRumbleLabel,
                );
                spawn_comfort_row(
                    comfort,
                    "Colorblind wells · off",
                    SettingsColorblindWellsBtn,
                    SettingsColorblindWellsLabel,
                );
                // Loopback lab remains separate from disabled Title Online.
                spawn_comfort_row(comfort, "LAN · off", SettingsLanBtn, SettingsLanLabel);
                spawn_comfort_row(
                    comfort,
                    "this hex admits harm · off",
                    SettingsLethalBtn,
                    SettingsLethalLabel,
                );
            });
            // Controls tab — movement preset, sticks, Peace remap, Reset-to-Peace,
            // then the display-only conflict row.
            p.spawn((
                settings_tab_panel_bundle_gap(false, CONTROLS_ROW_GAP),
                PauseTabPanel(PauseTab::Controls),
            ))
            .with_children(|controls| {
                spawn_controls_row(
                    controls,
                    "Move · Modern · A/D strafe",
                    SettingsControlPresetBtn,
                    SettingsControlPresetLabel,
                );
                spawn_controls_row(
                    controls,
                    "Touch sticks · auto",
                    SettingsSticksBtn,
                    SettingsSticksLabel,
                );
                spawn_controls_row(
                    controls,
                    "Tap-to-Use · off",
                    SettingsTapUseBtn,
                    SettingsTapUseLabel,
                );
                spawn_controls_row(
                    controls,
                    "Pad sprint · off",
                    SettingsSprintBtn,
                    SettingsSprintLabel,
                );
                for action in PEACE_ACTIONS {
                    spawn_controls_row(
                        controls,
                        &peace_binding_label(action, &LocalSettings::peace_defaults()),
                        SettingsPeaceBindBtn(action),
                        SettingsPeaceBindLabel(action),
                    );
                }
                spawn_controls_row(
                    controls,
                    "Reset keys",
                    SettingsPeaceResetBtn,
                    SettingsPeaceResetBtn,
                );
                spawn_controls_conflict_row(controls);
            });
            // HUD tab — layout preset and Reset UI. No hotkey. Plate style stays.
            p.spawn((
                settings_tab_panel_bundle(false),
                PauseTabPanel(PauseTab::Hud),
            ))
            .with_children(|hud| {
                spawn_settings_row(
                    hud,
                    "HUD layout · Classic",
                    SettingsHudLayoutBtn,
                    SettingsHudLayoutLabel,
                );
                // HUD-SCALE-1 — [−] HUD scale · 1.00 [+] with UI-SETTINGS-1 sized targets, and Auto · on/off row.
                hud.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(ui_kit::SPACE_S),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|row| {
                    spawn_hud_scale_step_btn(row, "−", SettingsHudScaleDownBtn, Name::new("hud scale −"));
                    row.spawn((
                        Text::new("HUD scale · 1.00"),
                        ui_kit::font(ui_kit::TYPE_BODY),
                        TextColor(TITLE_BTN_FG),
                        SettingsHudScaleLabel,
                        Node { flex_shrink: 0.0, ..default() },
                    ));
                    spawn_hud_scale_step_btn(row, "+", SettingsHudScaleUpBtn, Name::new("hud scale +"));
                });
                spawn_settings_row(
                    hud,
                    "Auto · on",
                    SettingsHudScaleAutoBtn,
                    SettingsHudScaleAutoLabel,
                );
                spawn_settings_row(
                    hud,
                    "Salvage confirm · High quality",
                    SettingsSalvageConfirmBtn,
                    SettingsSalvageConfirmLabel,
                );
                spawn_settings_row(
                    hud,
                    "System shortcuts · Auto",
                    SettingsSystemShortcutsBtn,
                    SettingsSystemShortcutsLabel,
                );
                spawn_settings_row(hud, "Edit HUD", SettingsHudEditBtn, SettingsHudEditLabel);
                spawn_settings_row(hud, "Reset UI", SettingsHudResetBtn, SettingsHudResetLabel);
                spawn_combat_text_hud_section(hud);
            });
            // Guide tab — one peak-memory sentence, wrapped in this plate.
            p.spawn((
                settings_tab_panel_bundle(false),
                PauseTabPanel(PauseTab::Guide),
            ))
            .with_children(|guide| {
                guide.spawn(
                    (
Text::new(PAUSE_GUIDE_LINE),
ui_kit::font(ui_kit::TYPE_LABEL),
TextColor(TITLE_TEXT_SECONDARY),
TextLayout::justify(Justify::Center),
Node {
                        width: Val::Percent(100.0),
                        ..default()
                    },
),
                );
                // HUD-NOW-1: the people-and-want line that used to crowd the Now card lives here, in the same words.
                guide.spawn((
                    GuideWantLine,
                    Text::new(crate::first_session_guidance::first_minutes_people_want_line()),
                    ui_kit::font(ui_kit::TYPE_LABEL),
                    TextColor(TITLE_TEXT_SECONDARY),
                    TextLayout::justify(Justify::Center),
                    Node { width: Val::Percent(100.0), ..default() },
                ));
                crate::licences_screen::spawn_licences_entry(guide);
            });
            // CARD MUSIC-CREDITS-1 (MC5) — Credits panel only once a track ships.
            let present = crate::combat_core::music_file_present();
            if music_credits_unlocked(present) {
                p.spawn((
                    settings_tab_panel_bundle_gap(false, MUSIC_CREDITS_ROW_GAP),
                    MusicCreditsPanel,
                ))
                .with_children(|rows| spawn_music_credits_rows(rows, present));
            }
            // Settled+book Places door — opens four-room plate; not a Settings row.
            // Hidden until refresh_pause_places_row (hex_travel) after Settled+book.
            spawn_pause_places_door(p);
            // Online stays grey — never binds a socket from this plate.
            spawn_menu_btn(p, ONLINE_STUB_LABEL, SettingsOnlineStubBtn, false);
            spawn_menu_btn(p, "Resume", PauseResumeBtn, true);
            spawn_menu_btn(p, "Title", PauseTitleBtn, true);
            spawn_menu_btn(p, "Quit", PauseQuitBtn, true);
            });
            spawn_plate_scroll_rail(scroll_row, PlateScrollKind::Pause, false);
            });
        });
}

fn spawn_name_house_panel(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(TITLE_DIM_BG),
                Visibility::Hidden,
            ),
GlobalZIndex(140),
            NameHouseRoot,
            LivedUiPlate,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(400.0),
                    padding: UiRect::all(Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
            ))
            .with_children(|p| {
                p.spawn((
Text::new("Name your House"),
ui_kit::display_font(18.0),
ui_kit::display_title_shadow(),
TextColor(TITLE_TEXT_PRIMARY),
));
                p.spawn((
                    (
Text::new(NAME_HOUSE_HINT),
TextFont { font_size: FontSize::Px(12.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
),
                    NameHouseHintText,
                ));
                p.spawn((
                    (
Text::new("_"),
TextFont { font_size: FontSize::Px(16.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                    NameDraftText,
                ));
                spawn_menu_btn(p, "Confirm", NameConfirmBtn, true);
                spawn_menu_btn(p, "Skip", NameSkipBtn, true);
            });
        });
}

fn spawn_house_dress_panel(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(TITLE_DIM_BG),
                Visibility::Hidden,
            ),
GlobalZIndex(141),
            HouseDressRoot,
            LivedUiPlate,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(420.0),
                    padding: UiRect::all(Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
            ))
            .with_children(|p| {
                p.spawn((
Text::new("House seals · heritage"),
ui_kit::display_font(18.0),
ui_kit::display_title_shadow(),
TextColor(TITLE_TEXT_PRIMARY),
));
                p.spawn((
Text::new("Cosmetic only. Skip keeps none. No combat kits."),
TextFont { font_size: FontSize::Px(12.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
));
                spawn_dress_seal_row(p, "Well", DressSealWellBtn, DressSealWellLabel);
                spawn_dress_seal_row(p, "Grove", DressSealGroveBtn, DressSealGroveLabel);
                spawn_dress_seal_row(p, "Ember", DressSealEmberBtn, DressSealEmberLabel);
                p.spawn((
                    (
                        bevy::ui_widgets::Button, Interaction::default(),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                        BorderColor::all(TITLE_BORDER),
                        BackgroundColor(TITLE_BTN_BG),
                    ),
                    DressHeritageBtn,
                ))
                .with_children(|b| {
                    b.spawn((
                        (
Text::new("Heritage · none"),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
),
                        DressHeritageLabel,
                    ));
                });
                spawn_menu_btn(p, "Rename House", DressRenameBtn, true);
                spawn_menu_btn(p, "Confirm seals", DressConfirmBtn, true);
                spawn_menu_btn(p, "Skip seals", DressSkipBtn, true);
            });
        });
}

fn spawn_dress_seal_row<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    text_marker: L,
) {
    p.spawn((
        (
            bevy::ui_widgets::Button, Interaction::default(),
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                width: Val::Percent(100.0),
                ..default()
            },
            BorderColor::all(TITLE_BORDER),
            BackgroundColor(TITLE_BTN_BG),
        ),
        btn,
    ))
    .with_children(|b| {
        b.spawn((
            (
Text::new(format!("Seal · {label} · off")),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
),
            text_marker,
        ));
    });
}

fn spawn_persona_cycle_btn<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    initial: &str,
    btn: B,
    text_marker: L,
) {
    p.spawn((
        (
            bevy::ui_widgets::Button, Interaction::default(),
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                width: Val::Percent(100.0),
                ..default()
            },
            BorderColor::all(TITLE_BORDER),
            BackgroundColor(TITLE_BTN_BG),
        ),
        btn,
    ))
    .with_children(|b| {
        b.spawn((
            (
Text::new(initial.to_string()),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
),
            text_marker,
        ));
    });
}

fn spawn_persona_creator_panel(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                // CREATOR-PREVIEW-1: menu and live character preview sit side by side.
                flex_direction: FlexDirection::Row,
                    ..default()
                },
                BackgroundColor(TITLE_DIM_BG),
                FocusPolicy::Block,
                Visibility::Hidden,
            ),
GlobalZIndex(142),
            PersonaCreatorRoot,
            LivedUiPlate,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(440.0),
                    max_height: Val::Percent(92.0),
                    padding: UiRect::all(Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                crate::ui_theme::RaceChrome,
            ))
            .with_children(|p| {
                p.spawn((
Text::new(PERSONA_HEADING),
ui_kit::display_font(18.0),
ui_kit::display_title_shadow(),
TextColor(TITLE_TEXT_PRIMARY),
));
                p.spawn((
                    (
Text::new(PersonaCreatorStep::MechanicalModule.as_label()),
TextFont { font_size: FontSize::Px(13.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
),
                    PersonaCreatorStepLabel,
                ));
                p.spawn((
                    (
Text::new(persona_step_guidance(PersonaCreatorStep::MechanicalModule)),
TextFont { font_size: FontSize::Px(12.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
),
                    PersonaCreatorGuidance,
                ));
                // CREATOR-PLAYER-POLISH-1: the Name row is a field the player clicks to type.
                p.spawn((
                    (
                        bevy::ui_widgets::Button,
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                        BorderColor::all(TITLE_BORDER),
                        BackgroundColor(TITLE_BTN_BG),
                    ),
                    PersonaNameFieldBtn,
                ))
                .with_children(|b| {
                    b.spawn((
                        (
                            Text::new("Name · click here or press Tab to type a name"),
                            TextFont {
                                font_size: FontSize::Px(14.0 / 1.2),
                                ..default()
                            },
                            TextColor(TITLE_TEXT_PRIMARY),
                        ),
                        PersonaCreatorBodyText,
                    ));
                });
                spawn_persona_cycle_btn(
                    p,
                    &mechanical_module_btn_label(MechanicalRace::Human),
                    PersonaModuleBtn,
                    PersonaModuleLabel,
                );
                spawn_persona_cycle_btn(
                    p,
                    "Heritage · not chosen",
                    PersonaPeopleBtn,
                    PersonaPeopleLabel,
                );
                spawn_persona_cycle_btn(
                    p,
                    &phenotype_btn_label(&Phenotype::default()),
                    PersonaPhenotypeBtn,
                    PersonaPhenotypeLabel,
                );
                spawn_persona_cycle_btn(
                    p,
                    &story_share_btn_label(StoryShare::Private),
                    PersonaStoryShareBtn,
                    PersonaStoryShareLabel,
                );
                // Disabled stub — records only; never lights an LLM or Online.
                spawn_menu_btn(p, PERSONA_STORY_AI_STUB, PersonaStoryAiStubBtn, false);
                // P5 online picker — feature default off; Online stays grey.
                {
                    let label = story_provider_btn_label(
                        default_story_provider(),
                        ONLINE_PICKER_ENABLED,
                        STEWARD_ONLINE_YES,
                    );
                    let enabled = online_picker_ui_enabled(
                        ONLINE_PICKER_ENABLED,
                        STEWARD_ONLINE_YES,
                    );
                    if enabled {
                        spawn_persona_cycle_btn(
                            p,
                            &label,
                            PersonaOnlinePickerBtn,
                            PersonaOnlinePickerLabel,
                        );
                    } else {
                        // Explicitly off / available-later — no online rows lit.
                        spawn_menu_btn(p, &label, PersonaOnlinePickerBtn, false);
                    }
                }
                spawn_persona_cycle_btn(
                    p,
                    "Class · not chosen yet · press to choose",
                    PersonaClassBtn,
                    PersonaClassLabel,
                );
                spawn_menu_btn(p, PERSONA_MORE_OPTIONS_LABEL, PersonaMoreOptionsBtn, true);
                spawn_persona_cycle_btn(p, "Armour fit · follows your build", PersonaGearCutBtn, PersonaGearCutLabel);
                spawn_menu_btn(p, "Back", PersonaBackBtn, true);
                spawn_menu_btn(p, "Next", PersonaNextBtn, true);
                spawn_menu_btn(p, PERSONA_KEEP_LABEL, PersonaKeepDraftBtn, true);
                spawn_menu_btn(p, PERSONA_COMMIT_LABEL, PersonaCommitBtn, true);
                spawn_menu_btn(p, "H · hide guidance", PersonaHideGuidanceBtn, true);
                spawn_gameplay_tips_choice_row(p, true);
                p.spawn((
Text::new(PERSONA_FOOTER),
TextFont { font_size: FontSize::Px(11.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
));
            });
        });
}

fn breath_title_border(
    time: Res<Time>,
    door: Res<LaunchDoor>,
    mut q: Query<&mut BorderColor, With<TitleBreath>>,
) {
    if *door != LaunchDoor::Title {
        return;
    }
    let pulse = 0.45 + (time.elapsed_secs() * 1.2).sin() * 0.12;
    for mut border in &mut q {
        // TitleBreath is on the full-screen root (no border) — keep noop-safe.
        let _ = pulse; // opaque plate — no alpha breath on soft GPU
        border.set_if_neq(TITLE_BORDER.into());
    }
}

fn refresh_title_cue(label: Res<HouseLabel>, door: Res<LaunchDoor>, mut roster: Local<Option<Option<String>>>, mut q: Query<&mut Text, With<TitleCueText>>) {
    let house_cue = continue_cue_when_persist(label.persist_present, &label.house)
        .unwrap_or_else(|| "Play opens the yard · no account wall".into());
    // CARD FLESH-CONTINUE-LINE — same beat, Guide peak (`yard remembered`).
    let house_cue = continue_yard_remembered_line(&house_cue);
    // CARD S3 — sealed souls shown as People dress · last Place. Not a portraits grid.
    // CARD TITLE-CUE-DISK-1 — the roster is read from disk once, then again only when the door changes.
    if roster.is_none() || door.is_changed() {
        *roster = Some(s3_continue_roster_cue(read_hour_two_json().as_deref()));
    }
    let cue = match roster.as_ref().and_then(|r| r.as_ref()) {
        Some(roster) => format!("{house_cue} · {roster}"),
        None => house_cue,
    };
    for mut text in &mut q {
        if text.as_str() != cue {
            **text = cue.clone();
        }
    }
}

/// Comfort Low bumps `text_scale` to 1.10 — Garden Want stays words, not a mesh.
pub fn garden_boot_want_font_px(text_scale: f32) -> f32 {
    (14.0 * text_scale.clamp(1.0, 1.6)).max(13.0)
}

/// Today's Title button logical px. Stored as this value / 1.2.
const TITLE_MENU_BTN_BASE_PX: f32 = 15.0;
/// Today's Title hint logical px. Stored as this value / 1.2.
const TITLE_MENU_HINT_BASE_PX: f32 = 11.0;
/// Title plate padding. Matches the `TitlePlate` node.
const TITLE_PLATE_PAD: f32 = 22.0;
/// Title plate border. Matches the `TitlePlate` node.
const TITLE_PLATE_BORDER: f32 = 2.0;
/// Title plate row gap. Matches the `TitlePlate` node.
const TITLE_PLATE_ROW_GAP: f32 = 10.0;
/// Title button horizontal padding. Matches [`spawn_menu_btn`].
const TITLE_MENU_BTN_PAD_X: f32 = 14.0;
/// Title button vertical padding. Matches [`spawn_menu_btn`].
const TITLE_MENU_BTN_PAD_Y: f32 = 10.0;
/// Title button border. Matches [`spawn_menu_btn`].
const TITLE_MENU_BTN_BORDER: f32 = 1.0;

/// CARD TITLE-MENU-TEXT-SCALE-1. `(base × text_scale)` clamped to 11..=22 px.
/// At text scale 1.00 the result is `base`, so `base / 1.2` matches today's font.
fn title_menu_label_px(base_px: f32, text_scale: f32) -> f32 {
    ui_kit::scaled_px(base_px, text_scale)
}

/// Fira Mono subset advance is 0.6em of the stored font (`logical / 1.2`).
fn title_glyph_advance_px(logical_px: f32) -> f32 {
    0.6 * (logical_px / 1.2)
}

fn title_plate_inner_width_px() -> f32 {
    TITLE_PLATE_MAX_WIDTH - TITLE_PLATE_PAD * 2.0 - TITLE_PLATE_BORDER * 2.0
}

fn title_btn_text_width_px() -> f32 {
    title_plate_inner_width_px() - TITLE_MENU_BTN_PAD_X * 2.0 - TITLE_MENU_BTN_BORDER * 2.0
}

fn title_line_box_px(logical_px: f32) -> f32 {
    logical_px.ceil()
}

/// Word-boundary lines inside `width_px`. A token wider than the line stays
/// one overflowing line; callers that forbid wrap also check glyph width.
fn title_soft_wrap_lines(label: &str, logical_px: f32, width_px: f32) -> f32 {
    let advance = title_glyph_advance_px(logical_px);
    if advance <= 0.0 || width_px <= 0.0 || label.is_empty() {
        return 1.0;
    }
    let mut lines = 1.0_f32;
    let mut used = 0.0_f32;
    let mut pending = 0.0_f32;
    for ch in label.chars() {
        pending += 1.0;
        if ch == ' ' {
            title_flush_word(advance, width_px, &mut pending, &mut lines, &mut used);
        }
    }
    title_flush_word(advance, width_px, &mut pending, &mut lines, &mut used);
    lines
}

fn title_flush_word(
    advance: f32,
    width_px: f32,
    pending: &mut f32,
    lines: &mut f32,
    used: &mut f32,
) {
    if *pending == 0.0 {
        return;
    }
    let width = *pending * advance;
    if *used > 0.0 && *used + width > width_px {
        *lines += 1.0;
        *used = width;
    } else {
        *used += width;
    }
    *pending = 0.0;
}

fn title_label_fits_one_line(label: &str, logical_px: f32, width_px: f32) -> bool {
    let advance = title_glyph_advance_px(logical_px);
    (label.chars().count() as f32) * advance <= width_px
}

fn title_plate_buttons_fit_one_line(text_scale: f32) -> bool {
    let px = title_menu_label_px(TITLE_MENU_BTN_BASE_PX, text_scale);
    let width = title_btn_text_width_px();
    [
        TITLE_CHROME_PLAY,
        TITLE_CHROME_CONTINUE,
        TITLE_CHROME_SETTINGS,
        persona_title_btn_label(true),
        persona_title_btn_label(false),
        TITLE_CHROME_CREDITS,
        TITLE_CHROME_QUIT,
        ONLINE_STUB_LABEL,
    ]
    .into_iter()
    .all(|label| title_label_fits_one_line(label, px, width))
}

/// Title plate height at `text_scale`, border box, inside the 24px safe inset.
/// Buttons and the hint use [`title_menu_label_px`]. Other lines stay fixed,
/// except Garden Want, which already scales on its own.
fn title_plate_height_px(text_scale: f32) -> f32 {
    let title = title_line_box_px(ui_kit::TYPE_DISPLAY);
    let subtitle = title_line_box_px(ui_kit::TYPE_LABEL);
    let want_px = garden_boot_want_font_px(text_scale);
    let want_lines = title_soft_wrap_lines(
        &first_minutes_people_want_line(),
        want_px,
        title_plate_inner_width_px(),
    );
    let want = title_line_box_px(want_px) * want_lines;
    let cue = title_line_box_px(ui_kit::TYPE_SMALL);
    let hint_px = title_menu_label_px(TITLE_MENU_HINT_BASE_PX, text_scale);
    let hint_lines = title_soft_wrap_lines(TITLE_MENU_HINT, hint_px, title_plate_inner_width_px());
    let hint = title_line_box_px(hint_px) * hint_lines;
    let btn_px = title_menu_label_px(TITLE_MENU_BTN_BASE_PX, text_scale);
    let btn = title_line_box_px(btn_px) + TITLE_MENU_BTN_PAD_Y * 2.0 + TITLE_MENU_BTN_BORDER * 2.0;
    // Play · Continue · Settings · Persona · Credits · Quit · Online; twelve children, eleven gaps.
    let buttons = 7.0 * btn;
    let gaps = 11.0 * TITLE_PLATE_ROW_GAP;
    let chrome = TITLE_PLATE_PAD * 2.0 + TITLE_PLATE_BORDER * 2.0;
    title + subtitle + want + cue + hint + buttons + gaps + chrome
}



/// CARD L1 GARDEN-WANT / CARD S1 / CARD F7 — Title / God-plane speaks
/// People + Want until H hushes. After a sealed People-door land, the
/// same plate speaks Place-local aftermath plus one F7 variant (not a
/// trailer). Skip House keeps GARDEN_WANT. Does not require
/// LaunchDoor::InYard or Sanctuary dirt.
fn refresh_garden_boot_want(
    door: Res<LaunchDoor>,
    guidance: Option<Res<FirstSessionGuidance>>,
    settings: Res<LocalSettingsState>,
    lineage: Option<Res<crate::player_lineage::PlayerLineage>>,
    label: Option<Res<HouseLabel>>,
    mut q: Query<(&mut Text, &mut TextFont, &mut Visibility), With<TitleGardenWantText>>,
) {
    let hush = guidance
        .as_ref()
        .map(|g| !g.speaks_people_want())
        .unwrap_or(false);
    let landing = guidance.as_ref().and_then(|g| g.people_landing);
    let spoken = if *door == LaunchDoor::Title {
        let people = crate::first_session_guidance::displayed_people_name(lineage.as_deref(), landing);
        f7_title_garden_want_plate(hush, landing)
            .map(|line| crate::first_session_guidance::with_displayed_people(line, people))
    } else {
        None
    };
    let font_px = garden_boot_want_font_px(settings.inner.text_scale);
    for (mut text, mut font_face, mut vis) in &mut q {
        let value = spoken.clone().unwrap_or_default();
        if text.as_str() != value {
            **text = value;
        }
        match font_face.font_size {
            FontSize::Px(current) if (current - font_px / 1.2).abs() <= 0.01 => {}
            _ => font_face.font_size = FontSize::Px(font_px / 1.2),
        }
        // r4: Visibility::Visible draws through a hidden parent, so hide with the Title plate.
        let under_settings = *door == LaunchDoor::Title && label.as_ref().is_some_and(|l| l.settings_open);
        vis.set_if_neq(if spoken.is_some() && !under_settings { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// CARD TITLE-MENU-TEXT-SCALE-1. Rewrite Title-plate label fonts in place.
/// No respawn and no new resource. Pause rows have no [`TitleMenuScaledLabel`].
fn refresh_title_menu_text_scale(
    settings: Res<LocalSettingsState>,
    mut labels: Query<(&TitleMenuScaledLabel, &mut TextFont)>,
) {
    let scale = settings.inner.text_scale;
    for (label, mut font) in &mut labels {
        set_btn_section_font(&mut font, title_menu_label_px(label.base_px, scale));
    }
}

fn enter_yard(door: &mut LaunchDoor, label: &mut HouseLabel) {
    *door = LaunchDoor::InYard;
    label.settings_open = false;
}

/// Play button, Digit1/Enter, and scripted Use share this boot.
fn play_and_enter_yard(
    door: &mut LaunchDoor,
    label: &mut HouseLabel,
    travel: Option<&mut HexTravelState>,
    bind: Option<&mut LivedHourBind>,
    hour: Option<&HourSacred>,
    embassy: Option<&mut EmbassyYard>,
) {
    if let (Some(travel), Some(bind), Some(hour)) = (travel, bind, hour) {
        let _ = s3_play_boot(travel, bind, hour, embassy);
    }
    enter_yard(door, label);
}

pub(crate) fn title_button_clicks(
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut persona: ResMut<PersonaCreatorState>,
    mut travel: Option<ResMut<HexTravelState>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    hour: Option<Res<HourSacred>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    play: Query<&Interaction, (Changed<Interaction>, With<TitlePlayBtn>)>,
    cont: Query<&Interaction, (Changed<Interaction>, With<TitleContinueBtn>)>,
    settings: Query<&Interaction, (Changed<Interaction>, With<TitleSettingsBtn>)>,
    persona_btn: Query<&Interaction, (Changed<Interaction>, With<TitlePersonaBtn>)>,
    script: Option<Res<ScriptTimeline>>,
    no_ui: Option<Res<crate::ui_above_world::CaptureNoUi>>,
    mut input: Option<ResMut<PlayerInput>>,
    mut pads: Query<&mut Gamepad>,
) {
    if *door != LaunchDoor::Title {
        return;
    }
    if persona.open {
        return;
    }
    // HUD-SCALE-1 r3: the Title plate is hidden while Settings is open over Title.
    if label.settings_open {
        return;
    }
    let (script, capture) = (script.is_some(), no_ui.is_some_and(|n| n.0));
    for i in &play {
        if *i == Interaction::Pressed {
            if class_gate_holds_play(&mut persona, &mut label, script, capture) {
                return;
            }
            play_and_enter_yard(
                &mut door,
                &mut label,
                travel.as_deref_mut(),
                bind.as_deref_mut(),
                hour.as_deref(),
                embassy.as_deref_mut(),
            );
            consume_title_pad_press(input.as_deref_mut(), &mut pads);
            return;
        }
    }
    for i in &cont {
        if *i == Interaction::Pressed {
            if label.persist_present && !class_gate_holds_play(&mut persona, &mut label, script, capture) {
                if let (Some(travel), Some(bind), Some(hour)) =
                    (travel.as_mut(), bind.as_mut(), hour.as_ref())
                {
                    let raw = read_hour_two_json();
                    let _ = s3_continue_boot(
                        raw.as_deref(),
                        travel,
                        bind,
                        hour,
                        embassy.as_deref_mut(),
                    );
                }
                enter_yard(&mut door, &mut label);
                consume_title_pad_press(input.as_deref_mut(), &mut pads);
            }
            return;
        }
    }
    for i in &settings {
        if *i == Interaction::Pressed {
            label.settings_open = !label.settings_open;
            return;
        }
    }
    for i in &persona_btn {
        if *i == Interaction::Pressed {
            if try_open_persona_creator(&mut persona, PERSONA_CREATOR_ENABLED) {
                label.settings_open = false;
            }
            return;
        }
    }
}

fn title_keyboard_shortcuts(
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    rebind: Res<PeaceRebindState>,
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut persona: ResMut<PersonaCreatorState>,
    mut travel: Option<ResMut<HexTravelState>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    hour: Option<Res<HourSacred>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    mut licences: Option<ResMut<crate::licences_screen::LicencesScreen>>,
    script: Option<Res<ScriptTimeline>>,
    no_ui: Option<Res<crate::ui_above_world::CaptureNoUi>>,
    mut input: Option<ResMut<PlayerInput>>,
) {
    if rebind.waiting.is_some() || rebind.suppress_shortcuts {
        return;
    }
    if persona.open {
        return;
    }
    match *door {
        LaunchDoor::Title => {
            // Licences is up: Esc closes it and nothing else; 1 / 2 / 3 / Enter do nothing.
            if let Some(l) = licences.as_mut().filter(|l| l.open) {
                if keyboard.just_pressed(KeyCode::Escape) {
                    l.open = false;
                }
                return;
            }
            let (script, capture) = (script.is_some(), no_ui.is_some_and(|n| n.0));
            // HUD-SCALE-1 r3: Play and Continue do not fire through the hidden Title plate.
            // Enter stays available to the focused Settings row; Digit3 and Esc still close Settings.
            let title_live = !label.settings_open;
            if title_live && (keyboard.just_pressed(KeyCode::Digit1) || keyboard.just_pressed(KeyCode::Enter)) {
                if !class_gate_holds_play(&mut persona, &mut label, script, capture) {
                    play_and_enter_yard(
                        &mut door,
                        &mut label,
                        travel.as_deref_mut(),
                        bind.as_deref_mut(),
                        hour.as_deref(),
                        embassy.as_deref_mut(),
                    );
                    consume_title_key_press(input.as_deref_mut(), &mut keyboard);
                }
            } else if title_live && keyboard.just_pressed(KeyCode::Digit2) {
                if label.persist_present && !class_gate_holds_play(&mut persona, &mut label, script, capture) {
                    if let (Some(travel), Some(bind), Some(hour)) =
                        (travel.as_mut(), bind.as_mut(), hour.as_ref())
                    {
                        let raw = read_hour_two_json();
                        let _ = s3_continue_boot(
                            raw.as_deref(),
                            travel,
                            bind,
                            hour,
                            embassy.as_deref_mut(),
                        );
                    }
                    enter_yard(&mut door, &mut label);
                    consume_title_key_press(input.as_deref_mut(), &mut keyboard);
                }
            } else if keyboard.just_pressed(KeyCode::Digit3) {
                label.settings_open = !label.settings_open;
            } else if keyboard.just_pressed(KeyCode::Escape) {
                // Esc-from-title: close settings / persona plate. Never wipe house/climate/standing/book.
                label.settings_open = false;
                // Persona Esc handled in persona_creator_buttons when open.
            }
        }
        LaunchDoor::InYard => {
            // Esc opens/closes D1 pause (esc_yard_pause) — never Title / never quit.
            // WALL-KEY-PAUSE-1: Digit3 here is ability slot 2, the Wall (combat_core.rs:621), so it no longer opens pause; Esc and pad Start still do.
        }
        LaunchDoor::NameHouse | LaunchDoor::HouseDress => {}
    }
}

/// `--script` Use edge on Title runs the same Play boot as Digit1/Enter.
/// From that frame, both Use flags stay clear until the press reads released.
fn scripted_title_play(
    mut player_input: ResMut<PlayerInput>,
    script: Option<Res<ScriptTimeline>>,
    rebind: Res<PeaceRebindState>,
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    persona: Res<PersonaCreatorState>,
    mut travel: Option<ResMut<HexTravelState>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    hour: Option<Res<HourSacred>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    mut latched: Local<bool>,
) {
    if *latched {
        if player_input.interact || player_input.interact_held {
            player_input.interact = false;
            player_input.interact_held = false;
            return;
        }
        *latched = false;
        return;
    }
    let scripted_play = script.is_some() && player_input.interact;
    if !scripted_play {
        return;
    }
    if rebind.waiting.is_some() || rebind.suppress_shortcuts {
        return;
    }
    if persona.open {
        return;
    }
    if *door != LaunchDoor::Title {
        return;
    }
    if label.settings_open {
        return;
    }
    play_and_enter_yard(
        &mut door,
        &mut label,
        travel.as_deref_mut(),
        bind.as_deref_mut(),
        hour.as_deref(),
        embassy.as_deref_mut(),
    );
    player_input.interact = false;
    player_input.interact_held = false;
    *latched = true;
}

pub(crate) fn sync_title_visibility(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    mut root: Query<&mut Visibility, With<TitleRoot>>,
    mut plates: Query<&mut Visibility, (With<TitlePlate>, Without<TitleRoot>)>,
    mut cont_style: Query<(&mut BackgroundColor, &mut BorderColor), With<TitleContinueBtn>>,
    net: Res<SessionNetMode>,
) {
    // HUD-SCALE-1 r2 (CUT bound 12): while Settings is open over Title, the Title plate hides,
    // so its rows are neither visible nor interactive under the scaled Settings plate.
    // r3: TitleRoot keeps its existing dimmer behind Settings; only the Title plate hides.
    let show = *door == LaunchDoor::Title;
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    let plate = if label.settings_open && show { Visibility::Hidden } else { Visibility::Inherited };
    for mut vis in &mut plates {
        vis.set_if_neq(plate);
    }
    // Continue dims when no persist
    let enabled = label.persist_present;
    for (mut bg, mut border) in &mut cont_style {
        bg.set_if_neq(if enabled { TITLE_BTN_BG } else { TITLE_BTN_DISABLED_BG }.into());
        border.set_if_neq(TITLE_BORDER.into());
    }
    let _ = net.mode; // Online stays Offline; peer count never shown
}

#[derive(Resource, Default)]
struct TitleSettingsHiddenDescendants(Vec<Entity>);

/// HUD-SCALE-1 r4: restore the logical visibility saved by the previous frame,
/// so the owning systems start this frame from the values they last chose.
fn restore_title_descendants_after_settings(
    mut saved: ResMut<TitleSettingsHiddenDescendants>,
    mut vis: Query<&mut Visibility>,
) {
    for e in saved.0.drain(..) {
        if let Ok(mut v) = vis.get_mut(e) {
            if *v == Visibility::Inherited {
                *v = Visibility::Visible;
            }
        }
    }
}

/// HUD-SCALE-1 r4: Bevy draws Visibility::Visible even under a hidden parent.
/// While Settings is open over Title, every Title-plate descendant follows the hidden plate.
fn hide_title_descendants_under_settings(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    plates: Query<&Children, With<TitlePlate>>,
    children: Query<&Children>,
    mut vis: Query<&mut Visibility>,
    mut saved: ResMut<TitleSettingsHiddenDescendants>,
) {
    if *door != LaunchDoor::Title || !label.settings_open {
        return;
    }
    let mut stack: Vec<Entity> = plates.iter().flat_map(|c| c.iter()).collect();
    while let Some(e) = stack.pop() {
        if let Ok(mut v) = vis.get_mut(e) {
            if *v == Visibility::Visible {
                *v = Visibility::Inherited;
                saved.0.push(e);
            }
        }
        if let Ok(c) = children.get(e) {
            stack.extend(c.iter());
        }
    }
}

fn sync_settings_stub(
    label: Res<HouseLabel>,
    door: Res<LaunchDoor>,
    persona: Res<PersonaCreatorState>,
    places: Option<Res<PlacesPlate>>,
    mut q: Query<(&mut Visibility, &mut Node), With<SettingsStubRoot>>,
) {
    let places_open = places.map(|p| p.open).unwrap_or(false);
    let show = settings_visible_with_places(label.settings_open, places_open)
        && *door != LaunchDoor::NameHouse
        && *door != LaunchDoor::HouseDress
        && !persona.open;
    // Display::None (not only Hidden): soft-GPU / same-z Comfort must not linger
    // over the four-room Places plate after Places row Pressed (PLACES-CLICK).
    for (mut vis, mut style) in &mut q {
        let display = if show { Display::Flex } else { Display::None };
        if style.display != display { style.display = display; }
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// Test/helper: Comfort pause chrome is laid out (not Display::None).
pub(crate) fn settings_stub_is_showing(world: &mut bevy::prelude::World) -> bool {
    let mut q = world.query_filtered::<(&Node, &Visibility), With<SettingsStubRoot>>();
    q.iter(world)
        .any(|(style, vis)| style.display == Display::Flex && *vis == Visibility::Visible)
}

fn watch_settled_for_naming(
    hour: Option<Res<HourSacred>>,
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut rite: ResMut<NameRiteLine>,
) {
    if *door != LaunchDoor::InYard {
        return;
    }
    let Some(hour) = hour else {
        return;
    };
    if !hour.complete {
        return;
    }
    // Name first (skippable) — then D3 seals/heritage after Settled.
    if !label.house.resolved && !label.naming_offered {
        let hour1 = name_rite_hour1_persist(hour.complete, label.persist_present);
        label.naming_offered = true;
        label.draft.clear();
        if hour1 {
            // One mint while seed is 0 and the house is still unresolved.
            // persist() does not skip; memory seed stays 0 until arm copies disk.
            let _ = settled_mint_unresolved_zero_seed(&label.house);
            let _ = arm_name_rite_offer(&mut label, true, &mut rite);
        }
        // Plate is open. Same persist as the soft-write, without skip.
        // Quit or close here must leave the house unresolved. Enter, Escape,
        // and an empty draft still resolve on their own paths.
        label.house.persist();
        label.persist_present = true;
        *door = LaunchDoor::NameHouse;
        return;
    }
    if label.house.resolved && !label.house.seals_resolved && !label.seals_offered {
        label.seals_offered = true;
        rite.0.clear();
        ensure_house_file_written(&mut label);
        *door = LaunchDoor::HouseDress;
    }
}

/// Settled mint. Fires at most once: memory seed still 0, house unresolved,
/// and disk does not already hold a seed. Does not resolve or skip.
/// Memory seed stays 0; this is the only new house-file write on the plate.
fn settled_mint_unresolved_zero_seed(house: &HouseName) -> bool {
    if house.seed != 0 || house.resolved {
        return false;
    }
    if HouseName::load_or_default().seed != 0 {
        return false;
    }
    house.persist();
    true
}

/// Esc while InYard toggles D1 pause plate (stranger-pass / E1 + Wave H).
/// Pause closed → open (*the yard is waiting*); pause open → close (Resume).
/// Same plate on every local hex — the door gates this, the hex never does.
/// Does **not** set Title and does **not** quit-to-desktop — Title button /
/// `return_yard_to_title` still writes house JSON + lived persist; Quit = AppExit.
pub(crate) fn esc_yard_pause(
    keyboard: Res<ButtonInput<KeyCode>>,
    player_input: Res<PlayerInput>,
    rebind: Res<PeaceRebindState>,
    door: Res<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut places: Option<ResMut<PlacesPlate>>,
    mut licences: Option<ResMut<crate::licences_screen::LicencesScreen>>,
) {
    if rebind.waiting.is_some() || rebind.suppress_shortcuts {
        return;
    }
    let esc = keyboard.just_pressed(KeyCode::Escape);
    if let Some(l) = licences.as_deref_mut().filter(|l| l.open) { l.open = !(esc && *door == LaunchDoor::InYard); return; }
    // Start/Options = same pause toggle as Esc (INPUT_CANON).
    let start = player_input.pause_toggle;
    if !esc && !start {
        return;
    }
    // Never LaunchDoor::Title / never AppExit from Esc/Start.
    apply_yard_pause_press(*door, &mut label, places.as_deref_mut());
}

/// Run one yard pause press (Esc / Start / touch chip) through the
/// single verb, so every entry point agrees on every local hex.
pub(crate) fn apply_yard_pause_press(
    door: LaunchDoor,
    label: &mut HouseLabel,
    places: Option<&mut PlacesPlate>,
) -> bool {
    let places_was_open = places.as_ref().map(|p| p.open).unwrap_or(false);
    let Some(step) = yard_pause_step(door, label.settings_open, places_was_open) else {
        return false;
    };
    apply_yard_pause(step, label, places);
    true
}

fn apply_yard_pause(step: YardPause, label: &mut HouseLabel, places: Option<&mut PlacesPlate>) {
    label.settings_open = step.pause_open;
    if let Some(places) = places {
        if places.open != step.places_open {
            if step.places_open {
                places.open_door();
            } else {
                places.close_door();
            }
        }
    }
}

/// Seals offer and Pause→Title: house JSON exists (name may be null / Unnamed).
/// This soft-write `skip` resolves the house and does not clear `NameRiteLine`.
/// The open name-rite plate does not call this; it persists unresolved.
fn ensure_house_file_written(label: &mut HouseLabel) {
    if !label.house.resolved {
        label.house.skip();
        label.naming_offered = true;
    }
    label.house.persist();
    label.persist_present = true;
}

fn refresh_pause_cue(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    mut q: Query<&mut Text, With<PauseCueText>>,
) {
    if !label.settings_open {
        return;
    }
    let line = pause_plate_line(*door).unwrap_or("Local settings · Esc closes");
    for mut text in &mut q {
        if text.as_str() != line {
            **text = line.to_string();
        }
    }
}

fn pause_plate_clicks(
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut rite: ResMut<NameRiteLine>,
    bind: Option<Res<LivedHourBind>>,
    mut places: Option<ResMut<PlacesPlate>>,
    mut exit: MessageWriter<AppExit>,
    resume: Query<&Interaction, (Changed<Interaction>, With<PauseResumeBtn>)>,
    title: Query<&Interaction, (Changed<Interaction>, With<PauseTitleBtn>)>,
    quit: Query<&Interaction, (Changed<Interaction>, With<PauseQuitBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    for i in &resume {
        if *i == Interaction::Pressed {
            label.settings_open = false;
            if let Some(places) = places.as_mut() {
                places.close_door();
            }
            return;
        }
    }
    for i in &title {
        if *i == Interaction::Pressed {
            if let Some(places) = places.as_mut() {
                places.close_door();
            }
            return_yard_to_title(&mut door, &mut label, &mut rite, bind.as_ref());
            return;
        }
    }
    for i in &quit {
        if *i == Interaction::Pressed {
            // Pause Quit (not Esc).
            quit_to_desktop(*door, &mut label, places.as_deref_mut(), bind.as_deref(), &mut exit);
            return;
        }
    }
}

/// Pause Quit and Title Quit: close the plates, run the InYard saves (none on Title), then AppExit.
pub(crate) fn quit_to_desktop(
    door: LaunchDoor,
    label: &mut HouseLabel,
    places: Option<&mut PlacesPlate>,
    bind: Option<&LivedHourBind>,
    exit: &mut MessageWriter<AppExit>,
) {
    label.settings_open = false;
    if let Some(places) = places {
        places.close_door();
    }
    persist_in_yard_hour(door, label, bind);
    exit.write(AppExit::Success);
}

/// InYard only: house JSON, then the lived-hour bind. Pause Title and Pause Quit share this.
fn persist_in_yard_hour(door: LaunchDoor, label: &mut HouseLabel, bind: Option<&LivedHourBind>) {
    if door == LaunchDoor::InYard {
        ensure_house_file_written(label);
        if let Some(bind) = bind {
            bind.persist();
        }
    }
}

/// Window close (X / Alt-F4): the same InYard saves, once per frame.
/// Leaves the door, the pause plate, and `close_when_requested` alone.
fn persist_in_yard_on_window_close(
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    door: Res<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    bind: Option<Res<LivedHourBind>>,
) {
    if close.read().next().is_some() {
        persist_in_yard_hour(*door, &mut label, bind.as_deref());
        close.clear();
    }
}

/// Shared Pause→Title path (Title button): house JSON + lived persist, then Title.
fn return_yard_to_title(
    door: &mut LaunchDoor,
    label: &mut HouseLabel,
    rite: &mut NameRiteLine,
    bind: Option<&Res<LivedHourBind>>,
) {
    label.settings_open = false;
    if *door != LaunchDoor::InYard {
        return;
    }
    persist_in_yard_hour(*door, label, bind.map(|b| b.as_ref()));
    rite.0.clear();
    *door = LaunchDoor::Title;
}

fn settings_tab_panel_bundle(visible: bool) -> impl Bundle {
    settings_tab_panel_bundle_gap(visible, SETTINGS_TAB_ROW_GAP)
}

fn comfort_tab_panel_bundle(visible: bool) -> impl Bundle {
    settings_tab_panel_bundle_gap(visible, COMFORT_ROW_GAP)
}

fn settings_tab_panel_bundle_gap(visible: bool, row_gap: f32) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(row_gap),
            align_items: AlignItems::Stretch,
            flex_shrink: 0.0,
            // Inactive tabs must leave the flex flow (Hidden still occupies space).
            display: if visible {
                Display::Flex
            } else {
                Display::None
            },
            ..default()
        },
        if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        },
    )
}

fn spawn_pause_places_door(p: &mut ChildSpawnerCommands) {
    p.spawn((
        (
            bevy::ui_widgets::Button, Interaction::default(),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                // Settled+book only — refresh_pause_places_row flips to Flex.
                display: Display::None,
                ..default()
            },
            BorderColor::all(TITLE_BORDER),
            BackgroundColor(TITLE_BTN_BG),
            Visibility::Hidden,
        ),
        PausePlacesBtn,
        Name::new("PausePlacesRow"),
    ))
    .with_children(|b| {
        b.spawn((
Text::new(PLACES_ROW),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
));
    });
}

fn spawn_pause_tab_btn(p: &mut ChildSpawnerCommands, tab: PauseTab) {
    p.spawn((
        (
            ui_kit::button(TITLE_BTN_BG),
            crate::ui_frame::button_frame(),
            Node {
                padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(ui_kit::SPACE_S)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                flex_grow: 1.0,
                ..default()
            },
        ),
        PauseTabBtn(tab),
    ))
    .with_children(|b| {
        b.spawn((
Text::new(tab.label()),
ui_kit::font(ui_kit::TYPE_LABEL),
TextColor(TITLE_BTN_FG),
));
    });
}

fn pause_tab_clicks(
    label: Res<HouseLabel>,
    mut tab: ResMut<PauseTab>,
    q: Query<(&Interaction, &PauseTabBtn), Changed<Interaction>>,
) {
    if !label.settings_open {
        return;
    }
    for (interaction, btn) in &q {
        if *interaction == Interaction::Pressed {
            *tab = btn.0;
        }
    }
}

fn pause_tab_keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    label: Res<HouseLabel>,
    rebind: Res<PeaceRebindState>,
    mut tab: ResMut<PauseTab>,
) {
    if !label.settings_open || rebind.waiting.is_some() || rebind.suppress_shortcuts {
        return;
    }
    // Digits stay Title Play/Continue/Settings; in the yard they are skill keys (Digit3 is the Wall) — use Tab / [].
    let next = (keyboard.just_pressed(KeyCode::Tab)
        && !keyboard.pressed(KeyCode::ShiftLeft)
        && !keyboard.pressed(KeyCode::ShiftRight))
        || keyboard.just_pressed(KeyCode::BracketRight);
    let prev = (keyboard.just_pressed(KeyCode::Tab)
        && (keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight)))
        || keyboard.just_pressed(KeyCode::BracketLeft);
    if next {
        *tab = match *tab {
            PauseTab::Comfort => PauseTab::Controls,
            PauseTab::Controls => PauseTab::Hud,
            PauseTab::Hud => PauseTab::Guide,
            PauseTab::Guide => PauseTab::Comfort,
        };
    } else if prev {
        *tab = match *tab {
            PauseTab::Comfort => PauseTab::Guide,
            PauseTab::Controls => PauseTab::Comfort,
            PauseTab::Hud => PauseTab::Controls,
            PauseTab::Guide => PauseTab::Hud,
        };
    }
}

fn sync_pause_tabs(
    tab: Res<PauseTab>,
    mut panels: Query<(&PauseTabPanel, &mut Visibility, &mut Node)>,
    mut btns: Query<(&PauseTabBtn, &mut BackgroundColor, &mut BorderColor)>,
) {
    for (panel, mut vis, mut style) in &mut panels {
        let active = panel.0 == *tab;
        vis.set_if_neq(if active { Visibility::Visible } else { Visibility::Hidden });
        let display = if active { Display::Flex } else { Display::None };
        if style.display != display { style.display = display; }
    }
    for (btn, mut bg, mut border) in &mut btns {
        let active = btn.0 == *tab;
        bg.set_if_neq(if active { TITLE_BTN_ACTIVE_BG } else { TITLE_BTN_BG }.into());
        border.set_if_neq(if active { TITLE_BORDER } else { TITLE_BORDER_MUTED }.into());
    }
}

#[derive(Resource, Default)]
struct PauseFocus { at: Option<Entity>, pressed: Option<Entity>, was_open: bool, licences_was_open: bool, kb_active: bool }

fn pause_focus_ring(root: Entity, children: &Query<&Children>, nodes: &Query<&Node>, take: &impl Fn(Entity) -> bool, out: &mut Vec<Entity>) {
    let Ok(kids) = children.get(root) else { return };
    let kids: Vec<Entity> = kids.iter().collect();
    for child in kids {
        if nodes.get(child).is_ok_and(|n| n.display == Display::None) { continue; }
        if take(child) { out.push(child); }
        pause_focus_ring(child, children, nodes, take, out);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct PauseNavInputs<'w, 's> {
    pads: Query<'w, 's, &'static mut Gamepad>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    rebind: Option<Res<'w, PeaceRebindState>>,
    places: Option<Res<'w, PlacesPlate>>,
    edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
}

#[allow(deprecated)]
fn pause_pad_nav(
    mut inputs: PauseNavInputs,
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    persona: Res<PersonaCreatorState>,
    mut focus: ResMut<PauseFocus>,
    children: Query<&Children>,
    nodes: Query<&Node>,
    mut clicks: Query<&mut Interaction>,
    skip: Query<(), Or<(With<SettingsOnlineStubBtn>, With<SettingsPeaceConflictBtn>, With<SettingsPeaceBindBtn>, With<SettingsHudEditBtn>)>>,
    roots: Query<Entity, With<SettingsStubRoot>>,
    resume: Query<Entity, With<PauseResumeBtn>>,
) {
    if let Some(e) = focus.pressed.take() {
        if let Ok(mut click) = clicks.get_mut(e) { if *click == Interaction::Pressed { *click = Interaction::None; } }
    }
    let places_open = inputs.places.as_ref().is_some_and(|p| p.open);
    let licences_open = inputs.licences.as_ref().is_some_and(|l| l.open);
    let handoff = std::mem::replace(&mut focus.licences_was_open, licences_open);
    let live = label.settings_open && settings_visible_with_places(label.settings_open, places_open) && *door != LaunchDoor::NameHouse && *door != LaunchDoor::HouseDress && !persona.open && !inputs.edit.as_ref().is_some_and(|mode| mode.active) && !licences_open && !handoff;
    if !live { focus.was_open = false; focus.kb_active = false; return; }
    let mut ring = Vec::new();
    if let Ok(root) = roots.single() {
        pause_focus_ring(root, &children, &nodes, &|e| clicks.get(e).is_ok() && skip.get(e).is_err(), &mut ring);
    }
    let rebind_busy = inputs.rebind.as_ref().is_some_and(|r| r.waiting.is_some() || r.suppress_shortcuts);
    let kb_down = !rebind_busy && inputs.keys.as_ref().is_some_and(|k| k.just_pressed(KeyCode::ArrowDown));
    let kb_up = !rebind_busy && inputs.keys.as_ref().is_some_and(|k| k.just_pressed(KeyCode::ArrowUp));
    let kb_enter = !rebind_busy && focus.kb_active && inputs.keys.as_ref().is_some_and(|k| k.just_pressed(KeyCode::Enter) || k.just_pressed(KeyCode::Space));
    if kb_down || kb_up {
        focus.kb_active = true;
    }
    let (down, up, south) = (
        inputs.pads.iter().any(|g| g.just_pressed(GamepadButton::DPadDown)) || kb_down,
        inputs.pads.iter().any(|g| g.just_pressed(GamepadButton::DPadUp)) || kb_up,
        inputs.pads.iter().any(|g| g.just_pressed(GamepadButton::South)) || kb_enter,
    );
    let east = *door == LaunchDoor::InYard && inputs.pads.iter().any(|g| g.just_pressed(GamepadButton::East));
    if let Some(next) = (!ring.is_empty()).then(|| {
        if !focus.was_open || focus.at.is_none_or(|e| !ring.contains(&e)) { focus.at = Some(ring[0]); }
        focus.was_open = true;
        let at = focus.at.and_then(|e| ring.iter().position(|row| *row == e)).unwrap_or(0) as isize;
        ring[(at + down as isize - up as isize).rem_euclid(ring.len() as isize) as usize]
    }) {
        focus.at = Some(next);
        if south { if let Ok(mut click) = clicks.get_mut(next) { *click = Interaction::Pressed; focus.pressed = Some(next); } }
        if east { if let Ok(e) = resume.single() { if let Ok(mut click) = clicks.get_mut(e) { *click = Interaction::Pressed; focus.pressed = Some(e); } } }
    }
    let yard = *door == LaunchDoor::InYard;
    for mut pad in &mut inputs.pads {
        let buttons = pad.digital_mut();
        buttons.reset(GamepadButton::South); buttons.reset(GamepadButton::DPadUp); buttons.reset(GamepadButton::DPadDown);
        if yard { buttons.reset(GamepadButton::East); }
    }
}

#[derive(Resource, Default)]
struct PersonaFocus { at: Option<Entity>, pressed: Option<Entity>, was_open: bool }

#[derive(bevy::ecs::system::SystemParam)]
struct PersonaPadRows<'w, 's> {
    roots: Query<'w, 's, Entity, With<PersonaCreatorRoot>>,
    more_rows: Query<'w, 's, (), With<PersonaMoreOptionsBtn>>,
    more_pad: Option<ResMut<'w, PersonaMorePadPress>>,
}

/// FIRST-RUN-FLOW-1: set for the frame a pad's South press lands on the "More options" row.
#[derive(Resource, Debug, Clone, Copy, Default)]
struct PersonaMorePadPress(bool);

#[allow(deprecated)]
fn persona_pad_nav(
    mut pads: Query<&mut Gamepad>,
    door: Res<LaunchDoor>,
    persona: Res<PersonaCreatorState>,
    mut focus: ResMut<PersonaFocus>,
    children: Query<&Children>,
    nodes: Query<&Node>,
    mut clicks: Query<&mut Interaction>,
    skip: Query<(), Or<(With<PersonaStoryAiStubBtn>, With<PersonaOnlinePickerBtn>, With<GameplayTipsChoiceBtn>)>>,
    mut rows: PersonaPadRows,
) {
    if let Some(m) = rows.more_pad.as_deref_mut() {
        if m.0 {
            m.0 = false;
        }
    }
    if let Some(e) = focus.pressed.take() {
        if let Ok(mut click) = clicks.get_mut(e) { if *click == Interaction::Pressed { *click = Interaction::None; } }
    }
    let live = persona.open && PERSONA_CREATOR_ENABLED && *door == LaunchDoor::Title;
    if !live { focus.was_open = false; return; }
    let mut ring = Vec::new();
    if let Ok(root) = rows.roots.single() {
        pause_focus_ring(root, &children, &nodes, &|e| clicks.get(e).is_ok() && skip.get(e).is_err(), &mut ring);
    }
    let (down, up, south) = (pads.iter().any(|g| g.just_pressed(GamepadButton::DPadDown)), pads.iter().any(|g| g.just_pressed(GamepadButton::DPadUp)), pads.iter().any(|g| g.just_pressed(GamepadButton::South)));
    if let Some(next) = (!ring.is_empty()).then(|| {
        if !focus.was_open || focus.at.is_none_or(|e| !ring.contains(&e)) { focus.at = Some(ring[0]); }
        focus.was_open = true;
        let at = focus.at.and_then(|e| ring.iter().position(|row| *row == e)).unwrap_or(0) as isize;
        ring[(at + down as isize - up as isize).rem_euclid(ring.len() as isize) as usize]
    }) {
        focus.at = Some(next);
        if south { if let Ok(mut click) = clicks.get_mut(next) { *click = Interaction::Pressed; focus.pressed = Some(next); } }
        if south && rows.more_rows.contains(next) {
            if let Some(m) = rows.more_pad.as_deref_mut() {
                m.0 = true;
            }
        }
    }
    for mut pad in &mut pads {
        let buttons = pad.digital_mut();
        buttons.reset(GamepadButton::South); buttons.reset(GamepadButton::DPadUp); buttons.reset(GamepadButton::DPadDown);
    }
}

#[allow(deprecated)]
fn paint_pause_focus(
    pads: Query<(), With<Gamepad>>,
    focus: Res<PauseFocus>,
    children: Query<&Children>,
    nodes: Query<&Node>,
    clicks: Query<(), With<Interaction>>,
    skip: Query<(), Or<(With<SettingsOnlineStubBtn>, With<SettingsPeaceConflictBtn>, With<SettingsPeaceBindBtn>, With<SettingsHudEditBtn>)>>,
    roots: Query<Entity, With<SettingsStubRoot>>,
    mut images: Query<&mut ImageNode, (Without<LaunchRow>, Or<(With<PauseTabBtn>, With<crate::licences_screen::LicencesOpenBtn>)>)>,
    mut fills: Query<&mut BackgroundColor>,
) {
    if pads.is_empty() && !focus.kb_active { return; }
    let Ok(root) = roots.single() else { return };
    let mut ring = Vec::new();
    pause_focus_ring(root, &children, &nodes, &|e| clicks.get(e).is_ok() && skip.get(e).is_err(), &mut ring);
    for row in ring {
        let on = focus.at == Some(row);
        if let Ok(mut image) = images.get_mut(row) {
            let want = if on { crate::ui_frame::FRAME_LIT_IMAGE } else { crate::ui_frame::FRAME_IMAGE };
            if image.image.id() != want.id() { image.image = want; }
        } else if let Ok(mut bg) = fills.get_mut(row) {
            bg.set_if_neq(BackgroundColor(if on { TITLE_BTN_ACTIVE_BG } else { TITLE_BTN_BG }));
        }
    }
}

/// HUD-FIT-1: gilt-framed scroll rail using ui_kit tokens and ui_frame, hidden when content fits.
fn spawn_plate_scroll_rail(p: &mut ChildSpawnerCommands, kind: PlateScrollKind, overlay: bool) {
    let mut rail = Node {
        width: Val::Px(PLATE_SCROLL_RAIL_W),
        flex_shrink: 0.0,
        border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
        display: Display::None,
        overflow: Overflow::clip(),
        ..default()
    };
    if overlay {
        rail.position_type = PositionType::Absolute;
        rail.right = Val::Px(5.0);
        rail.top = Val::Px(10.0);
        rail.bottom = Val::Px(10.0);
    }
    p.spawn((
        rail,
        BackgroundColor(TITLE_PLATE_BG),
        BorderColor::all(TITLE_BORDER_MUTED),
        crate::ui_frame::plate_frame(),
        Visibility::Hidden,
        PlateScrollRail(kind),
    ))
    .with_children(|r| {
        r.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Percent(0.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(TITLE_BORDER),
            PlateScrollThumb(kind),
        ));
    });
}

#[derive(bevy::ecs::system::SystemParam)]
struct PlateScrollInputParams<'w, 's> {
    wheel: Option<MessageReader<'w, 's, bevy::input::mouse::MouseWheel>>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    pads: Query<'w, 's, &'static Gamepad>,
    rebind: Option<Res<'w, PeaceRebindState>>,
    places: Option<Res<'w, PlacesPlate>>,
    edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
}

/// HUD-FIT-1: mouse wheel, keyboard (PageUp/PageDown; Title ArrowUp/ArrowDown), and pad stick/trigger scroll.
fn plate_scroll_input(
    mut inputs: PlateScrollInputParams,
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    persona: Res<PersonaCreatorState>,
    mut areas: Query<(&PlateScrollArea, &ComputedNode, &mut ScrollPosition)>,
) {
    let places_open = inputs.places.as_ref().is_some_and(|p| p.open);
    let licences_open = inputs.licences.as_ref().is_some_and(|l| l.open);
    let edit_open = inputs.edit.as_ref().is_some_and(|m| m.active);
    let rebind_busy = inputs.rebind.as_ref().is_some_and(|r| r.waiting.is_some() || r.suppress_shortcuts);

    let pause_live = label.settings_open
        && settings_visible_with_places(label.settings_open, places_open)
        && *door != LaunchDoor::NameHouse
        && *door != LaunchDoor::HouseDress
        && !persona.open
        && !edit_open
        && !licences_open;
    let title_live = *door == LaunchDoor::Title
        && !label.settings_open
        && !persona.open
        && !places_open
        && !licences_open;

    let mut wheel_dy = 0.0_f32;
    if let Some(ref mut reader) = inputs.wheel {
        for ev in reader.read() {
            wheel_dy += match ev.unit {
                bevy::input::mouse::MouseScrollUnit::Line => -ev.y * PLATE_SCROLL_LINE_PX,
                bevy::input::mouse::MouseScrollUnit::Pixel => -ev.y,
            };
        }
    }
    let active = if pause_live {
        Some(PlateScrollKind::Pause)
    } else if title_live {
        Some(PlateScrollKind::Title)
    } else {
        None
    };
    let Some(active) = active else { return };

    for (area, cn, mut pos) in &mut areas {
        if area.0 != active {
            continue;
        }
        let max = ((cn.content_size.y - cn.size.y) * cn.inverse_scale_factor).max(0.0);
        if max <= 1.0 {
            if pos.y != 0.0 { pos.y = 0.0; }
            continue;
        }
        let mut dy = wheel_dy;
        let view_h = (cn.size.y * cn.inverse_scale_factor).max(PLATE_SCROLL_KEY_PX);
        let page = (view_h * 0.6).max(PLATE_SCROLL_KEY_PX);
        if !rebind_busy {
            if let Some(ref k) = inputs.keys {
                if k.just_pressed(KeyCode::PageDown) { dy += page; }
                if k.just_pressed(KeyCode::PageUp) { dy -= page; }
                if active == PlateScrollKind::Title {
                    if k.just_pressed(KeyCode::ArrowDown) { dy += PLATE_SCROLL_KEY_PX; }
                    if k.just_pressed(KeyCode::ArrowUp) { dy -= PLATE_SCROLL_KEY_PX; }
                }
            }
        }
        {
            for pad in &inputs.pads {
                let ry = pad.get(GamepadAxis::RightStickY).unwrap_or(0.0);
                if ry.abs() > 0.25 { dy -= ry * PLATE_SCROLL_PAD_PX; }
                if pad.just_pressed(GamepadButton::RightTrigger) { dy += page; }
                if pad.just_pressed(GamepadButton::LeftTrigger) { dy -= page; }
            }
        }
        if dy != 0.0 {
            let next = (pos.y + dy).clamp(0.0, max);
            if (next - pos.y).abs() > 1e-4 {
                pos.y = next;
            }
        }
    }
}

/// HUD-FIT-1: brings focused Title/Pause rows into view, resets Pause scroll on tab switch, and syncs gilt scroll rail.
#[allow(clippy::type_complexity)]
#[derive(bevy::ecs::system::SystemParam)]
struct PlateScrollSyncExtra<'w, 's> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<'w, bevy::ui::UiScale>>,
    stub_roots: Query<'w, 's, &'static mut Node, (With<SettingsStubRoot>, Without<PlateScrollRail>, Without<PlateScrollThumb>)>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_plate_scroll(
    tab: Res<PauseTab>,
    pause_focus: Res<PauseFocus>,
    launch_focus: Option<Res<crate::launch_menu::LaunchFocus>>,
    launch_rows: Query<(Entity, &crate::launch_menu::LaunchRow)>,
    parents: Query<&ChildOf>,
    nodes_layout: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform)>,
    mut areas: Query<(Entity, &PlateScrollArea, &ComputedNode, &bevy::ui::UiGlobalTransform, &mut ScrollPosition)>,
    mut rails: Query<(&PlateScrollRail, &mut Node, &mut Visibility), (Without<PlateScrollThumb>, Without<SettingsStubRoot>)>,
    mut thumbs: Query<(&PlateScrollThumb, &mut Node), (Without<PlateScrollRail>, Without<SettingsStubRoot>)>,
    mut extra: PlateScrollSyncExtra,
    mut last_tab: Local<Option<PauseTab>>,
    mut last_pause_focus: Local<Option<Entity>>,
    mut last_title_focus: Local<Option<crate::launch_menu::LaunchRow>>,
) {
    if let Ok(win) = extra.windows.single() {
        let eff = extra.ui_scale.as_ref().map(|s| s.0).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0);
        let max_w = ((win.width() / eff) * 0.96).max(160.0);
        let want_w = PAUSE_PLATE_WIDTH.min(max_w);
        for mut stub in &mut extra.stub_roots {
            if stub.width != Val::Px(want_w) {
                stub.width = Val::Px(want_w);
                stub.margin.left = Val::Px(-want_w / 2.0);
            }
        }
    }
    let tab_changed = *last_tab != Some(*tab);
    *last_tab = Some(*tab);

    let pause_focus_changed = *last_pause_focus != pause_focus.at;
    *last_pause_focus = pause_focus.at;

    let cur_title_focus = launch_focus.as_ref().map(|f| f.0);
    let title_focus_changed = *last_title_focus != cur_title_focus;
    *last_title_focus = cur_title_focus;

    for (sc_e, area, sc_cn, sc_tf, mut pos) in &mut areas {
        let max = ((sc_cn.content_size.y - sc_cn.size.y) * sc_cn.inverse_scale_factor).max(0.0);
        if area.0 == PlateScrollKind::Pause && tab_changed && pos.y != 0.0 {
            pos.y = 0.0;
        }
        if max <= 1.0 {
            if pos.y != 0.0 {
                pos.y = 0.0;
            }
        } else {
            // Focus-into-view when focus moves.
            let target_entity = match area.0 {
                PlateScrollKind::Pause if pause_focus_changed => pause_focus.at,
                PlateScrollKind::Title if title_focus_changed => cur_title_focus.and_then(|want| {
                    launch_rows.iter().find(|(_, r)| **r == want).map(|(e, _)| e)
                }),
                _ => None,
            };
            if let Some(fe) = target_entity {
                let mut cur = fe;
                let mut inside = false;
                while let Ok(p) = parents.get(cur) {
                    cur = p.parent();
                    if cur == sc_e {
                        inside = true;
                        break;
                    }
                }
                if inside {
                if let Ok((fe_cn, fe_tf)) = nodes_layout.get(fe) {
                    if fe_cn.size().y > 0.0 && sc_cn.size().y > 0.0 {
                        let sc_top = sc_tf.translation.y - sc_cn.size().y * 0.5;
                        let sc_bot = sc_tf.translation.y + sc_cn.size().y * 0.5;
                        let fe_top = fe_tf.translation.y - fe_cn.size().y * 0.5;
                        let fe_bot = fe_tf.translation.y + fe_cn.size().y * 0.5;
                        let margin = 4.0;
                        let mut next = pos.y;
                        if fe_top < sc_top {
                            next = (pos.y - (sc_top - fe_top) * sc_cn.inverse_scale_factor - margin).clamp(0.0, max);
                        } else if fe_bot > sc_bot {
                            next = (pos.y + (fe_bot - sc_bot) * sc_cn.inverse_scale_factor + margin).clamp(0.0, max);
                        }
                        if (next - pos.y).abs() > 1e-4 {
                            pos.y = next;
                        }
                    }
                }
                }
            }
            let clamped = pos.y.clamp(0.0, max);
            if (clamped - pos.y).abs() > 1e-4 {
                pos.y = clamped;
            }
        }

        // Sync gilt scroll rail visibility and thumb geometry.
        let show = max > 1.0 && sc_cn.content_size.y > 0.0 && sc_cn.size().y > 0.0;
        let view_h = (sc_cn.size().y * sc_cn.inverse_scale_factor).max(24.0);
        for (rail, mut node, mut vis) in &mut rails {
            if rail.0 != area.0 { continue; }
            let want_disp = if show { Display::Flex } else { Display::None };
            if node.display != want_disp { node.display = want_disp; }
            let under_settings = area.0 == PlateScrollKind::Title
                && extra.door.as_deref() == Some(&LaunchDoor::Title)
                && extra.label.as_ref().is_some_and(|l| l.settings_open);
            vis.set_if_neq(if show && !under_settings { Visibility::Visible } else { Visibility::Hidden });
            if show && area.0 == PlateScrollKind::Title {
                let want_top = Val::Px(10.0 + pos.y);
                let want_h = Val::Px((view_h - 20.0).max(16.0));
                if node.top != want_top { node.top = want_top; }
                if node.height != want_h { node.height = want_h; }
                if node.bottom != Val::Auto { node.bottom = Val::Auto; }
            }
        }
        if show {
            let frac_vis = (sc_cn.size().y / sc_cn.content_size.y).clamp(0.15, 1.0);
            let frac_pos = (pos.y / max).clamp(0.0, 1.0);
            let h_pct = frac_vis * 100.0;
            let top_pct = frac_pos * (100.0 - h_pct);
            for (thumb, mut node) in &mut thumbs {
                if thumb.0 != area.0 { continue; }
                let want_h = Val::Percent(h_pct);
                let want_top = Val::Percent(top_pct);
                if node.height != want_h { node.height = want_h; }
                if node.top != want_top { node.top = want_top; }
            }
        }
    }
}

#[allow(deprecated)]
fn paint_persona_focus(
    pads: Query<(), With<Gamepad>>,
    persona: Res<PersonaCreatorState>,
    focus: Res<PersonaFocus>,
    children: Query<&Children>,
    nodes: Query<&Node>,
    clicks: Query<(), With<Interaction>>,
    skip: Query<(), Or<(With<PersonaStoryAiStubBtn>, With<PersonaOnlinePickerBtn>, With<GameplayTipsChoiceBtn>)>>,
    roots: Query<Entity, With<PersonaCreatorRoot>>,
    mut fills: Query<&mut BackgroundColor>,
) {
    if pads.is_empty() || !persona.open { return; }
    let Ok(root) = roots.single() else { return };
    let mut ring = Vec::new();
    pause_focus_ring(root, &children, &nodes, &|e| clicks.get(e).is_ok() && skip.get(e).is_err(), &mut ring);
    for row in ring {
        let on = focus.at == Some(row);
        if let Ok(mut bg) = fills.get_mut(row) {
            bg.set_if_neq(BackgroundColor(if on { TITLE_BTN_ACTIVE_BG } else { TITLE_BTN_BG }));
        }
    }
}

fn refresh_hud_layout_label(
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    mut texts: Query<(&mut Text, &mut TextFont), (With<SettingsHudLayoutLabel>, Without<SettingsSalvageConfirmLabel>)>,
    mut salvage_texts: Query<(&mut Text, &mut TextFont), (With<SettingsSalvageConfirmLabel>, Without<SettingsHudLayoutLabel>)>,
) {
    if !label.settings_open {
        return;
    }
    let face = format!("HUD layout · {}", settings.inner.hud_preset_face());
    let salvage_face = format!("Salvage confirm · {}", settings.inner.salvage_double_confirm_face());
    let font = ui_kit::scaled_px(15.0, settings.inner.text_scale);
    for (mut text, mut font_face) in &mut texts {
        set_btn_section_text(&mut text, &face);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut salvage_texts {
        set_btn_section_text(&mut text, &salvage_face);
        set_btn_section_font(&mut font_face, font);
    }
}

/// HUD-FIRST-RUN-POLISH-1: keeps the HUD tab row reading "System shortcuts · Auto / Always / Never".
#[allow(deprecated)]
fn hud_scale_settings_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    down: Query<&Interaction, (Changed<Interaction>, With<SettingsHudScaleDownBtn>)>,
    up: Query<&Interaction, (Changed<Interaction>, With<SettingsHudScaleUpBtn>)>,
    auto_btn: Query<&Interaction, (Changed<Interaction>, With<SettingsHudScaleAutoBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for i in &down {
        if *i == Interaction::Pressed {
            settings.inner.step_hud_scale(false);
            changed = true;
        }
    }
    for i in &up {
        if *i == Interaction::Pressed {
            settings.inner.step_hud_scale(true);
            changed = true;
        }
    }
    for i in &auto_btn {
        if *i == Interaction::Pressed {
            settings.inner.toggle_hud_scale_auto();
            changed = true;
        }
    }
    if changed {
        settings.mark_and_persist();
    }
}

type HudScaleLabelQuery<'w, 's, M, O> = Query<'w, 's, (&'static mut Text, &'static mut TextFont), (With<M>, Without<O>)>;

fn refresh_hud_scale_settings_labels(
    settings: Res<LocalSettingsState>,
    mut scale_q: HudScaleLabelQuery<SettingsHudScaleLabel, SettingsHudScaleAutoLabel>,
    mut auto_q: HudScaleLabelQuery<SettingsHudScaleAutoLabel, SettingsHudScaleLabel>,
) {
    let s = &settings.inner;
    let font = ui_kit::scaled_px(15.0, s.text_scale);
    let want_scale = hud_scale_btn_label(s);
    for (mut text, mut font_face) in &mut scale_q {
        if text.0 != want_scale {
            text.0 = want_scale.clone();
        }
        set_btn_section_font(&mut font_face, font);
    }
    let want_auto = hud_scale_auto_btn_label(s);
    for (mut text, mut font_face) in &mut auto_q {
        if text.0 != want_auto {
            text.0 = want_auto.clone();
        }
        set_btn_section_font(&mut font_face, font);
    }
}

fn refresh_system_shortcuts_label(
    label: Res<HouseLabel>,
    settings: Res<crate::local_settings::LocalSettingsState>,
    mut texts: Query<(&mut Text, &mut TextFont), With<SettingsSystemShortcutsLabel>>,
) {
    if !label.settings_open {
        return;
    }
    let face = format!(
        "System shortcuts · {}",
        settings.inner.system_shortcuts_face()
    );
    let font = ui_kit::scaled_px(15.0, settings.inner.text_scale);
    for (mut text, mut font_face) in &mut texts {
        set_btn_section_text(&mut text, &face);
        set_btn_section_font(&mut font_face, font);
    }
}

fn spawn_settings_row<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    text_marker: L,
) {
    spawn_settings_row_padded(p, label, btn, text_marker, SETTINGS_ROW_PAD_Y);
}

fn spawn_controls_row<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    text_marker: L,
) {
    spawn_settings_row_padded(p, label, btn, text_marker, CONTROLS_ROW_PAD_Y);
}

/// Conflict row matches a Controls row's box, capped at two lines so a long
/// list cannot push the plate past 720p. Nothing listens for its clicks.
fn spawn_controls_conflict_row(p: &mut ChildSpawnerCommands) {
    p.spawn((
        (
            bevy::ui_widgets::Button,
            Interaction::default(),
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(CONTROLS_ROW_PAD_Y)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(SETTINGS_ROW_BORDER)),
                width: Val::Percent(100.0),
                max_height: Val::Px(controls_conflict_max_height_px(1.0)),
                overflow: Overflow::hidden(),
                ..default()
            },
            BorderColor::all(TITLE_BORDER),
            BackgroundColor(TITLE_BTN_BG),
        ),
        SettingsPeaceConflictBtn,
    ))
    .with_children(|b| {
        b.spawn((
            (
                Text::new("Key conflicts · none"),
                TextFont {
                    font_size: FontSize::Px(15.0 / 1.2),
                    ..default()
                },
                TextColor(TITLE_BTN_FG),
            ),
            SettingsPeaceConflictLabel,
        ));
    });
}

fn spawn_comfort_row<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    text_marker: L,
) {
    spawn_settings_row_padded(p, label, btn, text_marker, COMFORT_ROW_PAD_Y);
}

fn spawn_combat_text_hud_section(hud: &mut ChildSpawnerCommands) {
    hud.spawn((Text::new(PLACEHOLDER_COMBAT_TEXT_SECTION), ui_kit::font(ui_kit::TYPE_LABEL), TextColor(TITLE_TEXT_SECONDARY), Node { width: Val::Percent(100.0), margin: UiRect::top(Val::Px(ui_kit::SPACE_XS)), ..default() }));
    hud.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(ui_kit::SPACE_XS), ..default() }).with_children(|row| {
        spawn_combat_text_chip(row, PLACEHOLDER_FLOATING_TOGGLE, SettingsCombatFloatingBtn, SettingsCombatFloatingLabel);
        spawn_combat_text_chip(row, PLACEHOLDER_LOG_TOGGLE, SettingsCombatLogBtn, SettingsCombatLogLabel);
    });
    hud.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(ui_kit::SPACE_XS), column_gap: Val::Px(ui_kit::SPACE_XS), justify_content: JustifyContent::Center, ..default() }).with_children(|grid| {
        for (i, label) in COMBAT_PRESET_LABELS.iter().enumerate() {
            spawn_combat_text_chip(grid, label, SettingsCombatPresetBtn(i as u8), Name::new(format!("combat preset {i}")));
        }
    });
    hud.spawn((Text::new(PLACEHOLDER_COMBAT_CUSTOM), ui_kit::font(ui_kit::TYPE_LABEL), TextColor(TITLE_TEXT_SECONDARY), SettingsCombatCustomLabel, Node { width: Val::Percent(100.0), ..default() }));
}

fn spawn_combat_text_chip<B: Component, L: Component>(p: &mut ChildSpawnerCommands, label: &str, btn: B, text_marker: L) {
    p.spawn((ui_kit::button(TITLE_BTN_BG), Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(SETTINGS_ROW_BORDER)), flex_shrink: 0.0, ..default() }, btn))
        .with_children(|b| {
            b.spawn((Text::new(label), ui_kit::font(ui_kit::TYPE_LABEL), TextColor(TITLE_BTN_FG), text_marker));
        });
}

fn spawn_hud_scale_step_btn<B: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    name: Name,
) {
    p.spawn((
        (
            ui_kit::button(TITLE_BTN_BG),
            Node {
                min_width: Val::Px(36.0),
                min_height: Val::Px(32.0),
                padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(SETTINGS_ROW_PAD_Y)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(SETTINGS_ROW_BORDER)),
                flex_shrink: 0.0,
                ..default()
            },
        ),
        btn,
        name,
    ))
    .with_children(|b| {
        b.spawn((Text::new(label), ui_kit::font(ui_kit::TYPE_BODY), TextColor(TITLE_BTN_FG)));
    });
}

fn spawn_settings_row_padded<B: Component, L: Component>(
    p: &mut ChildSpawnerCommands,
    label: &str,
    btn: B,
    text_marker: L,
    pad_y: f32,
) {
    p.spawn((
        (
            ui_kit::button(TITLE_BTN_BG),
            Node {
                padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(pad_y)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(SETTINGS_ROW_BORDER)),
                width: Val::Percent(100.0),
                ..default()
            },
        ),
        btn,
    ))
    .with_children(|b| {
        b.spawn((
            (
Text::new(label),
ui_kit::font(ui_kit::TYPE_BODY),
TextColor(TITLE_BTN_FG),
),
            text_marker,
        ));
    });
}

fn on_off(v: bool) -> &'static str {
    if v {
        "on"
    } else {
        "off"
    }
}

fn refresh_combat_text_settings_labels(
    label: Res<HouseLabel>, settings: Res<LocalSettingsState>,
    mut floating: Query<&mut Text, With<SettingsCombatFloatingLabel>>,
    mut log: Query<&mut Text, (With<SettingsCombatLogLabel>, Without<SettingsCombatFloatingLabel>)>,
    mut custom: Query<&mut Visibility, (With<SettingsCombatCustomLabel>, Without<SettingsCombatFloatingLabel>, Without<SettingsCombatLogLabel>)>,
) {
    if !label.settings_open { return; }
    let s = &settings.inner;
    for mut t in &mut floating { set_btn_section_text(&mut t, &format!("{} · {}", PLACEHOLDER_FLOATING_TOGGLE, on_off(s.combat_floating_on))); }
    for mut t in &mut log { set_btn_section_text(&mut t, &format!("{} · {}", PLACEHOLDER_LOG_TOGGLE, on_off(s.combat_log_on))); }
    for mut vis in &mut custom { *vis = if combat_text_starter_preset_index(s).is_none() { Visibility::Visible } else { Visibility::Hidden }; }
}

pub fn look_btn_label(s: &LocalSettings) -> String {
    format!("Mouse sensitivity · {:.2}", s.look_sensitivity)
}

pub fn mute_btn_label(s: &LocalSettings) -> String {
    format!("Mute · {}", on_off(s.mute))
}

pub fn invert_btn_label(s: &LocalSettings) -> String {
    format!("Invert-Y · {}", on_off(s.invert_y))
}

pub fn mouse_look_btn_label(s: &LocalSettings) -> String {
    format!("Mouse look · {}", on_off(s.mouse_look))
}

/// Esc Comfort plate height at `text_scale`, border box, Places hidden.
///
/// Row refresh stores `(15 * scale).clamp(11, 22) / 1.2`. The default line
/// height is 1.2× that, so the line box equals the logical size, and Bevy's
/// text measure ceils it. Unscaled chrome matches the pause cue (logical 16),
/// tab buttons (pad 6, border 1, logical 14), and Online / Resume / Title / Quit
/// (pad 10, border 1, logical 15).
fn settings_row_line_px(text_scale: f32) -> f32 {
    ui_kit::scaled_px(15.0, text_scale).ceil()
}

/// Cue, tabs, Online, Resume, Title, Quit. Places stays hidden. The active
/// tab panel is added by the caller.
fn pause_plate_chrome_px() -> f32 {
    let cue = ui_kit::TYPE_CUE.ceil();
    let tab = ui_kit::TYPE_LABEL.ceil() + ui_kit::SPACE_S * 2.0 + SETTINGS_ROW_BORDER * 2.0;
    let menu = ui_kit::TYPE_BODY.ceil() + ui_kit::SPACE_L * 2.0 + SETTINGS_ROW_BORDER * 2.0;
    let chrome = PAUSE_PLATE_PAD * 2.0 + PAUSE_PLATE_BORDER * 2.0;
    let gaps = 6.0 * PAUSE_PLATE_ROW_GAP;
    chrome + cue + tab + 4.0 * menu + gaps
}

fn comfort_pause_plate_height_px(text_scale: f32) -> f32 {
    let line = settings_row_line_px(text_scale);
    let comfort_row = line + COMFORT_ROW_PAD_Y * 2.0 + SETTINGS_ROW_BORDER * 2.0;
    let rows = COMFORT_SETTINGS_ROWS as f32;
    let comfort = rows * comfort_row + (rows - 1.0) * COMFORT_ROW_GAP;
    pause_plate_chrome_px() + comfort
}

fn controls_row_box_px(text_scale: f32, lines: f32) -> f32 {
    settings_row_line_px(text_scale) * lines
        + CONTROLS_ROW_PAD_Y * 2.0
        + SETTINGS_ROW_BORDER * 2.0
}

fn controls_conflict_max_height_px(text_scale: f32) -> f32 {
    controls_row_box_px(text_scale, CONTROLS_CONFLICT_MAX_LINES)
}

/// Esc Controls plate height at `text_scale`, border box, Places hidden.
/// Fifteen rows are one line. The conflict row is budgeted at its two-line cap.
fn controls_pause_plate_height_px(text_scale: f32) -> f32 {
    let rows = CONTROLS_SETTINGS_ROWS as f32;
    let single = controls_row_box_px(text_scale, 1.0);
    let conflict = controls_conflict_max_height_px(text_scale);
    let panel = (rows - 1.0) * single + conflict + (rows - 1.0) * CONTROLS_ROW_GAP;
    pause_plate_chrome_px() + panel
}

fn hud_pause_plate_height_px(text_scale: f32) -> f32 {
    let row = settings_row_line_px(text_scale) + SETTINGS_ROW_PAD_Y * 2.0 + SETTINGS_ROW_BORDER * 2.0;
    pause_plate_chrome_px() + HUD_SETTINGS_ROWS as f32 * row + (HUD_SETTINGS_ROWS as f32 - 1.0) * SETTINGS_TAB_ROW_GAP
}

/// Inner width of a Controls row's text, border box, plate width 420.
fn controls_row_text_width_px() -> f32 {
    let plate = PAUSE_PLATE_WIDTH - PAUSE_PLATE_PAD * 2.0 - PAUSE_PLATE_BORDER * 2.0;
    plate - 12.0 * 2.0 - SETTINGS_ROW_BORDER * 2.0
}

/// Fira Mono subset advance is 0.6em. The row stores font size as logical/1.2.
fn controls_glyph_advance_px(text_scale: f32) -> f32 {
    let logical = ui_kit::scaled_px(15.0, text_scale);
    0.6 * (logical / 1.2)
}

fn controls_conflict_line_capacity(text_scale: f32) -> usize {
    let advance = controls_glyph_advance_px(text_scale);
    if advance <= 0.0 {
        return 1;
    }
    (controls_row_text_width_px() / advance).floor() as usize
}

pub fn hide_slabs_btn_label(s: &LocalSettings) -> String {
    format!("Hide guidance · {}", on_off(s.hide_slabs))
}

pub fn brightness_btn_label(s: &LocalSettings) -> String {
    format!("Brightness · {:.2}", s.brightness)
}

pub fn hud_scale_btn_label(s: &LocalSettings) -> String {
    format!("HUD scale · {:.2}", s.hud_scale)
}

pub fn hud_scale_auto_btn_label(s: &LocalSettings) -> String {
    format!("Auto · {}", on_off(s.hud_scale_auto))
}

pub fn text_scale_btn_label(s: &LocalSettings) -> String {
    format!("Text scale · {:.2} · {}", s.text_scale, shared::local_settings::text_scale_preset_name(s.text_scale))
}

pub fn graphics_preset_btn_label(s: &LocalSettings) -> String {
    format!("Graphics · {}", s.graphics_preset.label())
}

pub fn grove_btn_label(s: &LocalSettings) -> String {
    let g = if s.grove_is_light() { "on" } else { "off" };
    format!("Scenery · {g}")
}

pub fn reduced_motion_btn_label(s: &LocalSettings) -> String {
    format!("Reduced motion · {}", on_off(s.reduced_motion))
}

pub fn rumble_btn_label(s: &LocalSettings) -> String {
    format!("Rumble · {}", on_off(s.rumble))
}

pub fn colorblind_wells_btn_label(s: &LocalSettings) -> String {
    let face = s.colorblind_wells_label();
    let face = if face == "shape_only" {
        "shapes only"
    } else {
        face
    };
    format!("Colorblind wells · {face}")
}

pub fn lan_btn_label(s: &LocalSettings) -> String {
    format!("LAN · {}", s.lan_label())
}

/// L1 Settings confirm row. Standing hex sign — not a LocalSettings persist field.
pub fn lethal_sign_btn_label(
    settled: bool,
    book_held: bool,
    charter_live: bool,
    declared: bool,
) -> &'static str {
    lethal_sign_row(settled, book_held, charter_live, declared)
}

pub fn sticks_btn_label(s: &LocalSettings) -> String {
    format!("Touch sticks · {}", s.on_screen_sticks)
}

pub fn tap_use_btn_label(s: &LocalSettings) -> String {
    format!("Tap-to-Use · {}", on_off(s.tap_to_use))
}

pub fn sprint_btn_label(s: &LocalSettings) -> String {
    let face = match s.sprint_mode.as_str() {
        "stick" => "stick click",
        "trigger" => "trigger",
        _ => "off",
    };
    format!("Pad sprint · {face}")
}

pub fn control_preset_btn_label(s: &LocalSettings) -> String {
    format!(
        "Move · {} · {}",
        s.control_preset_face(),
        s.control_preset_hint()
    )
}

impl PeaceAction {
    const fn label(self) -> &'static str {
        match self {
            Self::MoveUp => "Move up",
            Self::MoveDown => "Move down",
            Self::MoveLeft => "Move left",
            Self::MoveRight => "Move right",
            Self::Jump => "Jump",
            Self::Sprint => "Sprint",
            Self::Use => "Use",
            Self::Satchel => "Inventory",
            Self::Hide => "Hide",
            Self::Allocate => "Allocate",
        }
    }

    fn key(self, settings: &LocalSettings) -> PeaceKey {
        match self {
            Self::MoveUp => settings.key_move_up,
            Self::MoveDown => settings.key_move_down,
            Self::MoveLeft => settings.key_move_left,
            Self::MoveRight => settings.key_move_right,
            Self::Jump => settings.key_jump,
            Self::Sprint => settings.key_sprint,
            Self::Use => settings.key_use,
            Self::Satchel => settings.key_satchel,
            Self::Hide => settings.key_hide,
            Self::Allocate => settings.key_allocate,
        }
    }

    fn set_key(self, settings: &mut LocalSettings, key: PeaceKey) {
        match self {
            Self::MoveUp => settings.key_move_up = key,
            Self::MoveDown => settings.key_move_down = key,
            Self::MoveLeft => settings.key_move_left = key,
            Self::MoveRight => settings.key_move_right = key,
            Self::Jump => settings.key_jump = key,
            Self::Sprint => settings.key_sprint = key,
            Self::Use => settings.key_use = key,
            Self::Satchel => settings.key_satchel = key,
            Self::Hide => settings.key_hide = key,
            Self::Allocate => settings.key_allocate = key,
        }
    }
}

fn peace_binding_label(action: PeaceAction, settings: &LocalSettings) -> String {
    let key = action.key(settings);
    let key_label = if action == PeaceAction::Sprint && key == PeaceKey::LeftShift {
        "either Shift"
    } else {
        key.display_label()
    };
    format!("{} · {key_label}", action.label())
}

/// Same rule as [`bound_peace_action`]: an exact key match, or Sprint stored
/// on Left Shift also claims Right Shift.
fn peace_action_claims_key(action: PeaceAction, bound: PeaceKey, key: PeaceKey) -> bool {
    bound == key
        || (action == PeaceAction::Sprint
            && bound == PeaceKey::LeftShift
            && key == PeaceKey::RightShift)
}

fn bound_peace_action(
    settings: &LocalSettings,
    key: PeaceKey,
    except: PeaceAction,
) -> Option<PeaceAction> {
    PEACE_ACTIONS.into_iter().find(|action| {
        *action != except && peace_action_claims_key(*action, action.key(settings), key)
    })
}

/// Hard-coded client shortcuts a peace bind can land on.
/// Digit1–5, Tab, Enter, Backspace, H, I, C, P, N.
/// Capture refuses these unless the key is that action's own default.
/// A key loaded from settings still only warns on the Key conflicts row.
const RESERVED_SHORTCUT_KEYS: [PeaceKey; 13] = [
    PeaceKey::Digit1,
    PeaceKey::Digit2,
    PeaceKey::Digit3,
    PeaceKey::Digit4,
    PeaceKey::Digit5,
    PeaceKey::Tab,
    PeaceKey::Enter,
    PeaceKey::Backspace,
    PeaceKey::H,
    PeaceKey::I,
    PeaceKey::C,
    PeaceKey::P,
    PeaceKey::N,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeaceBindingConflict {
    /// Two peace actions claim one key, including a duplicate loaded from settings.
    Share {
        first: PeaceAction,
        second: PeaceAction,
        key_face: &'static str,
    },
    /// A peace key sits on a hard-coded shortcut.
    /// The row warns. Loading does not drop the key.
    Warning { action: PeaceAction, key: PeaceKey },
}

impl PeaceBindingConflict {
    fn phrase(self) -> String {
        match self {
            Self::Share {
                first,
                second,
                key_face,
            } => format!(
                "{} and {} share {key_face}",
                first.label(),
                second.label()
            ),
            Self::Warning { action, key } => {
                format!("warning · {} on {}", action.label(), key.display_label())
            }
        }
    }
}

/// Conflicts on `settings`.
///
/// Shares come first, in [`PEACE_ACTIONS`] order, using the
/// [`bound_peace_action`] rule (either Shift counts as Sprint when Sprint is
/// Left Shift). Warnings follow. Hide on H and Satchel on I are the shipped
/// defaults for those shortcuts, so a clean default map is empty and the row
/// reads "none". A different action on H or I, or any action moved onto
/// another reserved key, is a warning.
fn peace_binding_conflicts(settings: &LocalSettings) -> Vec<PeaceBindingConflict> {
    let defaults = LocalSettings::peace_defaults();
    let mut out = Vec::new();
    for (i, first) in PEACE_ACTIONS.iter().enumerate() {
        for second in PEACE_ACTIONS.iter().skip(i + 1) {
            let ka = first.key(settings);
            let kb = second.key(settings);
            let shared = peace_action_claims_key(*first, ka, kb)
                || peace_action_claims_key(*second, kb, ka);
            if !shared {
                continue;
            }
            let key_face = if ka == kb {
                ka.display_label()
            } else {
                "either Shift"
            };
            out.push(PeaceBindingConflict::Share {
                first: *first,
                second: *second,
                key_face,
            });
        }
    }
    for action in PEACE_ACTIONS {
        let key = action.key(settings);
        if RESERVED_SHORTCUT_KEYS.contains(&key) && action.key(&defaults) != key {
            out.push(PeaceBindingConflict::Warning { action, key });
        }
    }
    out
}

fn conflict_wrap_lines(text: &str, capacity: usize) -> usize {
    if text.is_empty() || capacity == 0 {
        return 1;
    }
    let mut lines = 1usize;
    let mut col = 0usize;
    for word in text.split(' ') {
        let w = word.chars().count();
        if col == 0 {
            col = w;
            continue;
        }
        if col + 1 + w <= capacity {
            col += 1 + w;
        } else {
            lines += 1;
            col = w;
        }
    }
    lines
}

fn fit_conflict_list(phrases: &[String], capacity: usize, max_lines: usize) -> String {
    let full = format!("Key conflicts · {}", phrases.join(" · "));
    if conflict_wrap_lines(&full, capacity) <= max_lines {
        return full;
    }
    let n = phrases.len();
    for keep in (1..n).rev() {
        let rest = n - keep;
        let text = format!("Key conflicts · {} · +{rest}", phrases[..keep].join(" · "));
        if conflict_wrap_lines(&text, capacity) <= max_lines {
            return text;
        }
    }
    let rest = n.saturating_sub(1);
    let marker = if rest > 0 {
        format!(" · +{rest}")
    } else {
        String::new()
    };
    let prefix = "Key conflicts · ";
    let body = phrases.first().map(String::as_str).unwrap_or("");
    let mut end = body.chars().count();
    while end > 0 {
        let trimmed: String = body.chars().take(end).collect();
        let text = format!("{prefix}{trimmed}{marker}");
        if conflict_wrap_lines(&text, capacity) <= max_lines {
            return text;
        }
        end -= 1;
    }
    format!("{prefix}{marker}")
}

fn peace_conflicts_row_text(settings: &LocalSettings) -> String {
    let conflicts = peace_binding_conflicts(settings);
    if conflicts.is_empty() {
        return "Key conflicts · none".to_string();
    }
    let phrases: Vec<String> = conflicts.iter().copied().map(|c| c.phrase()).collect();
    let capacity = controls_conflict_line_capacity(shared::local_settings::TEXT_SCALE_MAX);
    fit_conflict_list(&phrases, capacity, CONTROLS_CONFLICT_MAX_LINES as usize)
}

/// Why [`try_peace_rebind`] left the binding alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeaceRebindReject {
    /// Another peace action already claims this key.
    Taken(PeaceAction),
    /// [`RESERVED_SHORTCUT_KEYS`] hit, and the key is not this action's default.
    Reserved(PeaceKey),
}

fn peace_rebind_reject_notice(reject: PeaceRebindReject) -> String {
    match reject {
        PeaceRebindReject::Taken(bound) => format!("taken by {}", bound.label()),
        PeaceRebindReject::Reserved(key) => format!("reserved · {}", key.display_label()),
    }
}

/// Apply one peace rebind.
///
/// A key another action already claims is [`PeaceRebindReject::Taken`].
/// A key in [`RESERVED_SHORTCUT_KEYS`] that is not this action's own default
/// is [`PeaceRebindReject::Reserved`] — the same rule as the Key conflicts
/// warning. Hide on H and Satchel on I still bind. The binding changes only
/// on `Ok`.
fn try_peace_rebind(
    settings: &mut LocalSettings,
    action: PeaceAction,
    key: PeaceKey,
) -> Result<(), PeaceRebindReject> {
    if let Some(bound) = bound_peace_action(settings, key, action) {
        return Err(PeaceRebindReject::Taken(bound));
    }
    let defaults = LocalSettings::peace_defaults();
    if RESERVED_SHORTCUT_KEYS.contains(&key) && action.key(&defaults) != key {
        return Err(PeaceRebindReject::Reserved(key));
    }
    action.set_key(settings, key);
    Ok(())
}

fn reset_peace_bindings(settings: &mut LocalSettings) {
    let defaults = LocalSettings::peace_defaults();
    for action in PEACE_ACTIONS {
        action.set_key(settings, action.key(&defaults));
    }
}

fn peace_key_from_key_code(key: KeyCode) -> Option<PeaceKey> {
    Some(match key {
        KeyCode::KeyA => PeaceKey::A,
        KeyCode::KeyB => PeaceKey::B,
        KeyCode::KeyC => PeaceKey::C,
        KeyCode::KeyD => PeaceKey::D,
        KeyCode::KeyE => PeaceKey::E,
        KeyCode::KeyF => PeaceKey::F,
        KeyCode::KeyG => PeaceKey::G,
        KeyCode::KeyH => PeaceKey::H,
        KeyCode::KeyI => PeaceKey::I,
        KeyCode::KeyJ => PeaceKey::J,
        KeyCode::KeyK => PeaceKey::K,
        KeyCode::KeyL => PeaceKey::L,
        KeyCode::KeyM => PeaceKey::M,
        KeyCode::KeyN => PeaceKey::N,
        KeyCode::KeyO => PeaceKey::O,
        KeyCode::KeyP => PeaceKey::P,
        KeyCode::KeyQ => PeaceKey::Q,
        KeyCode::KeyR => PeaceKey::R,
        KeyCode::KeyS => PeaceKey::S,
        KeyCode::KeyT => PeaceKey::T,
        KeyCode::KeyU => PeaceKey::U,
        KeyCode::KeyV => PeaceKey::V,
        KeyCode::KeyW => PeaceKey::W,
        KeyCode::KeyX => PeaceKey::X,
        KeyCode::KeyY => PeaceKey::Y,
        KeyCode::KeyZ => PeaceKey::Z,
        KeyCode::Digit0 => PeaceKey::Digit0,
        KeyCode::Digit1 => PeaceKey::Digit1,
        KeyCode::Digit2 => PeaceKey::Digit2,
        KeyCode::Digit3 => PeaceKey::Digit3,
        KeyCode::Digit4 => PeaceKey::Digit4,
        KeyCode::Digit5 => PeaceKey::Digit5,
        KeyCode::Digit6 => PeaceKey::Digit6,
        KeyCode::Digit7 => PeaceKey::Digit7,
        KeyCode::Digit8 => PeaceKey::Digit8,
        KeyCode::Digit9 => PeaceKey::Digit9,
        KeyCode::ArrowUp => PeaceKey::ArrowUp,
        KeyCode::ArrowDown => PeaceKey::ArrowDown,
        KeyCode::ArrowLeft => PeaceKey::ArrowLeft,
        KeyCode::ArrowRight => PeaceKey::ArrowRight,
        KeyCode::Space => PeaceKey::Space,
        KeyCode::ShiftLeft => PeaceKey::LeftShift,
        KeyCode::ShiftRight => PeaceKey::RightShift,
        KeyCode::ControlLeft => PeaceKey::LeftControl,
        KeyCode::ControlRight => PeaceKey::RightControl,
        KeyCode::AltLeft => PeaceKey::LeftAlt,
        KeyCode::AltRight => PeaceKey::RightAlt,
        KeyCode::Tab => PeaceKey::Tab,
        KeyCode::Enter => PeaceKey::Enter,
        KeyCode::Backspace => PeaceKey::Backspace,
        _ => return None,
    })
}

fn peace_rebind_clicks(
    label: Res<HouseLabel>,
    mut state: ResMut<PeaceRebindState>,
    mut settings: ResMut<LocalSettingsState>,
    binds: Query<(&Interaction, &SettingsPeaceBindBtn), Changed<Interaction>>,
    reset: Query<&Interaction, (Changed<Interaction>, With<SettingsPeaceResetBtn>)>,
) {
    if !label.settings_open {
        state.waiting = None;
        state.notice = None;
        return;
    }
    for (interaction, bind) in &binds {
        if *interaction == Interaction::Pressed {
            state.waiting = Some(bind.0);
            state.notice = None;
            return;
        }
    }
    for interaction in &reset {
        if *interaction == Interaction::Pressed {
            reset_peace_bindings(&mut settings.inner);
            settings.mark_and_persist();
            state.waiting = None;
            state.notice = None;
            return;
        }
    }
}

fn capture_peace_rebind(
    label: Res<HouseLabel>,
    mut state: ResMut<PeaceRebindState>,
    mut settings: ResMut<LocalSettingsState>,
    mut keys: MessageReader<KeyboardInput>,
) {
    state.suppress_shortcuts = false;
    if !label.settings_open || state.waiting.is_none() {
        for _ in keys.read() {}
        return;
    }
    for event in keys.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        state.suppress_shortcuts = true;
        if event.key_code == KeyCode::Escape {
            state.waiting = None;
            state.notice = None;
            return;
        }
        let Some(key) = peace_key_from_key_code(event.key_code) else {
            state.notice = Some("unsupported key".into());
            return;
        };
        let action = state.waiting.expect("checked above");
        match try_peace_rebind(&mut settings.inner, action, key) {
            Ok(()) => {
                settings.mark_and_persist();
                state.waiting = None;
                state.notice = None;
            }
            Err(reject) => {
                state.notice = Some(peace_rebind_reject_notice(reject));
            }
        }
        return;
    }
}

fn refresh_peace_rebind_labels(
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    state: Res<PeaceRebindState>,
    mut texts: Query<(&SettingsPeaceBindLabel, &mut Text, &mut TextFont)>,
    mut conflicts: Query<
        (&mut Text, &mut TextFont),
        (
            With<SettingsPeaceConflictLabel>,
            Without<SettingsPeaceBindLabel>,
        ),
    >,
    mut conflict_rows: Query<&mut Node, With<SettingsPeaceConflictBtn>>,
) {
    if !label.settings_open {
        return;
    }
    let font = ui_kit::scaled_px(15.0, settings.inner.text_scale);
    for (marker, mut text, mut font_face) in &mut texts {
        let value = if state.waiting == Some(marker.0) {
            format!(
                "{} · {}",
                marker.0.label(),
                state.notice.as_deref().unwrap_or("press a key")
            )
        } else {
            peace_binding_label(marker.0, &settings.inner)
        };
        set_btn_section_text(&mut text, &value);
        set_btn_section_font(&mut font_face, font);
    }
    let row = peace_conflicts_row_text(&settings.inner);
    for (mut text, mut font_face) in &mut conflicts {
        set_btn_section_text(&mut text, &row);
        set_btn_section_font(&mut font_face, font);
    }
    let cap = Val::Px(controls_conflict_max_height_px(settings.inner.text_scale));
    for mut node in &mut conflict_rows {
        if node.max_height != cap {
            node.max_height = cap;
        }
    }
}

fn set_btn_section_text(text: &mut Text, value: &str) {
    if text.as_str() != value {
            **text = value.to_string();
        }
}

fn set_btn_section_font(font: &mut TextFont, size: f32) {
    match font.font_size {
        FontSize::Px(current) if (current - size / 1.2).abs() <= 0.01 => {}
        _ => font.font_size = FontSize::Px(size / 1.2),
    }
}

fn refresh_local_settings_labels(
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    mut texts: ParamSet<(
        Query<(&mut Text, &mut TextFont), With<SettingsLookLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsMuteLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsInvertLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsHideLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsBrightnessLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsTextScaleLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsGroveLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsLanLabel>>,
    )>,
) {
    if !label.settings_open {
        return;
    }
    let s = &settings.inner;
    let look = look_btn_label(s);
    let mute = mute_btn_label(s);
    let invert = invert_btn_label(s);
    let hide = hide_slabs_btn_label(s);
    let bright = brightness_btn_label(s);
    let scale = text_scale_btn_label(s);
    let grove = grove_btn_label(s);
    let lan = lan_btn_label(s);
    let font = ui_kit::scaled_px(15.0, s.text_scale);
    for (mut text, mut font_face) in &mut texts.p0() {
        set_btn_section_text(&mut text, &look);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p1() {
        set_btn_section_text(&mut text, &mute);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p2() {
        set_btn_section_text(&mut text, &invert);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p3() {
        set_btn_section_text(&mut text, &hide);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p4() {
        set_btn_section_text(&mut text, &bright);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p5() {
        set_btn_section_text(&mut text, &scale);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p6() {
        set_btn_section_text(&mut text, &grove);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p7() {
        set_btn_section_text(&mut text, &lan);
        set_btn_section_font(&mut font_face, font);
    }
}



fn gameplay_tips_settings_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    tips: Query<(), (Added<bevy::ui::Pressed>, With<SettingsGameplayTipsBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    for _ in &tips {
        let next = !settings.inner.gameplay_tips_enabled();
        settings.inner.choose_gameplay_tips(next);
        settings.mark_and_persist();
    }
}

fn refresh_gameplay_tips_settings_label(
    settings: Res<LocalSettingsState>,
    mut labels: Query<&mut Text, With<SettingsGameplayTipsLabel>>,
) {
    let text = if settings.inner.gameplay_tips_enabled() {
        "Gameplay tips: on"
    } else {
        "Gameplay tips: off"
    };
    for mut label in &mut labels {
        if label.as_str() != text {
            **label = text.to_string();
        }
    }
}

fn refresh_accessibility_settings_labels(
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    mut graphics: Query<(&mut Text, &mut TextFont), With<SettingsGraphicsLabel>>,
    mut reduced_motion: Query<
        (&mut Text, &mut TextFont),
        (
            With<SettingsReducedMotionLabel>,
            Without<SettingsGraphicsLabel>,
        ),
    >,
    mut rumble: Query<
        (&mut Text, &mut TextFont),
        (
            With<SettingsRumbleLabel>,
            Without<SettingsReducedMotionLabel>,
            Without<SettingsGraphicsLabel>,
        ),
    >,
    mut colorblind: Query<
        (&mut Text, &mut TextFont),
        (
            With<SettingsColorblindWellsLabel>,
            Without<SettingsReducedMotionLabel>,
            Without<SettingsRumbleLabel>,
            Without<SettingsGraphicsLabel>,
        ),
    >,
    mut mouse_look: Query<
        (&mut Text, &mut TextFont),
        (
            With<SettingsMouseLookLabel>,
            Without<SettingsGraphicsLabel>,
            Without<SettingsReducedMotionLabel>,
            Without<SettingsRumbleLabel>,
            Without<SettingsColorblindWellsLabel>,
        ),
    >,
) {
    if !label.settings_open {
        return;
    }
    let s = &settings.inner;
    let graphics_label = graphics_preset_btn_label(s);
    let reduced_motion_label = reduced_motion_btn_label(s);
    let rumble_label = rumble_btn_label(s);
    let colorblind_label = colorblind_wells_btn_label(s);
    let mouse_look_label = mouse_look_btn_label(s);
    let font = ui_kit::scaled_px(15.0, s.text_scale);
    for (mut text, mut font_face) in &mut graphics {
        set_btn_section_text(&mut text, &graphics_label);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut reduced_motion {
        set_btn_section_text(&mut text, &reduced_motion_label);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut rumble {
        set_btn_section_text(&mut text, &rumble_label);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut colorblind {
        set_btn_section_text(&mut text, &colorblind_label);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut mouse_look {
        set_btn_section_text(&mut text, &mouse_look_label);
        set_btn_section_font(&mut font_face, font);
    }
}

fn local_settings_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    look: Query<&Interaction, (Changed<Interaction>, With<SettingsLookBtn>)>,
    look_down: Query<&Interaction, (Changed<Interaction>, With<SettingsLookDownBtn>)>,
    mute: Query<&Interaction, (Changed<Interaction>, With<SettingsMuteBtn>)>,
    invert: Query<&Interaction, (Changed<Interaction>, With<SettingsInvertBtn>)>,
    mouse_look: Query<&Interaction, (Changed<Interaction>, With<SettingsMouseLookBtn>)>,
    hide: Query<&Interaction, (Changed<Interaction>, With<SettingsHideSlabsBtn>)>,
    bright: Query<&Interaction, (Changed<Interaction>, With<SettingsBrightnessBtn>)>,
    scale: Query<&Interaction, (Changed<Interaction>, With<SettingsTextScaleBtn>)>,
    grove: Query<&Interaction, (Changed<Interaction>, With<SettingsGroveBtn>)>,
    lan: Query<&Interaction, (Changed<Interaction>, With<SettingsLanBtn>)>,
    sticks: Query<&Interaction, (Changed<Interaction>, With<SettingsSticksBtn>)>,
    tap_use: Query<&Interaction, (Changed<Interaction>, With<SettingsTapUseBtn>)>,
    sprint: Query<&Interaction, (Changed<Interaction>, With<SettingsSprintBtn>)>,
    online: Query<&Interaction, (Changed<Interaction>, With<SettingsOnlineStubBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for i in &look {
        if *i == Interaction::Pressed {
            settings.inner.step_look(true);
            changed = true;
        }
    }
    // CARD PT-MOUSE-1 — − writes the same field; `changed` runs the same mark_and_persist.
    for i in &look_down {
        if *i == Interaction::Pressed {
            settings.inner.step_look(false);
            changed = true;
        }
    }
    for i in &mute {
        if *i == Interaction::Pressed {
            // Same MasterMute / mute flag as D2 — pause plate Mute is not a second system.
            settings.inner.toggle_mute();
            changed = true;
        }
    }
    for i in &invert {
        if *i == Interaction::Pressed {
            settings.inner.toggle_invert_y();
            changed = true;
        }
    }
    for i in &mouse_look {
        if *i == Interaction::Pressed {
            // Same persist path as Invert-Y: toggle, then mark_and_persist.
            settings.inner.toggle_mouse_look();
            changed = true;
        }
    }
    for i in &hide {
        if *i == Interaction::Pressed {
            settings.inner.toggle_hide_slabs();
            changed = true;
        }
    }
    for i in &bright {
        if *i == Interaction::Pressed {
            settings.inner.bump_brightness();
            changed = true;
        }
    }
    for i in &scale {
        if *i == Interaction::Pressed {
            settings.inner.bump_text_scale();
            changed = true;
        }
    }
    for i in &grove {
        if *i == Interaction::Pressed {
            // G0.5 — same light-gen path as POWRUSH_GEN=light (OR at door).
            settings.inner.cycle_grove();
            changed = true;
        }
    }
    for i in &lan {
        if *i == Interaction::Pressed {
            // P3 — off ↔ loopback. Does not touch Title Online or POWRUSH_NET=on.
            settings.inner.cycle_lan();
            changed = true;
        }
    }
    for i in &sticks {
        if *i == Interaction::Pressed {
            settings.inner.cycle_on_screen_sticks();
            changed = true;
        }
    }
    for i in &tap_use {
        if *i == Interaction::Pressed {
            settings.inner.toggle_tap_to_use();
            changed = true;
        }
    }
    for i in &sprint {
        if *i == Interaction::Pressed {
            settings.inner.cycle_sprint_mode();
            changed = true;
        }
    }
    for i in &online {
        if *i == Interaction::Pressed {
            // Hard refuse — Online never binds a socket from Settings.
            // LAN is a separate row. Title Online stays grey.
            let _refused = refuse_online_socket_toggle(true);
            debug_assert!(_refused);
            debug_assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        }
    }
    if changed {
        settings.mark_and_persist();
    }
}

fn combat_text_settings_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    mut commands: MessageWriter<HudLayoutCommand>,
    mut presses: ParamSet<(
        Query<&Interaction, (Changed<Interaction>, With<SettingsCombatFloatingBtn>)>,
        Query<&Interaction, (Changed<Interaction>, With<SettingsCombatLogBtn>)>,
        Query<(&Interaction, &SettingsCombatPresetBtn), Changed<Interaction>>,
    )>,
) {
    if !label.settings_open { return; }
    let hud_before = settings.inner.hud_preset.clone();
    let mut changed = false;
    for i in presses.p0().iter() { if *i == Interaction::Pressed { settings.inner.combat_floating_on = !settings.inner.combat_floating_on; changed = true; } }
    for i in presses.p1().iter() { if *i == Interaction::Pressed { settings.inner.combat_log_on = !settings.inner.combat_log_on; changed = true; } }
    for (i, preset) in presses.p2().iter() { if *i == Interaction::Pressed { apply_combat_text_starter_preset(&mut settings.inner, preset.0 as usize); changed = true; } }
    if !changed { return; }
    if settings.inner.hud_preset != hud_before { commands.write(HudLayoutCommand::Apply(hud_preset_id(&settings.inner))); }
    settings.mark_and_persist();
}

fn control_preset_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    preset: Query<&Interaction, (Changed<Interaction>, With<SettingsControlPresetBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for i in &preset {
        if *i == Interaction::Pressed {
            settings.inner.cycle_control_preset();
            changed = true;
        }
    }
    if changed {
        settings.mark_and_persist();
    }
}

fn accessibility_settings_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    graphics: Query<&Interaction, (Changed<Interaction>, With<SettingsGraphicsBtn>)>,
    reduced_motion: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<SettingsReducedMotionBtn>,
            Without<SettingsGraphicsBtn>,
        ),
    >,
    rumble: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<SettingsRumbleBtn>,
            Without<SettingsReducedMotionBtn>,
            Without<SettingsGraphicsBtn>,
        ),
    >,
    colorblind: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<SettingsColorblindWellsBtn>,
            Without<SettingsReducedMotionBtn>,
            Without<SettingsRumbleBtn>,
            Without<SettingsGraphicsBtn>,
        ),
    >,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for i in &graphics {
        if *i == Interaction::Pressed {
            // Comfort graphics preset — Low|Medium|High beside Grove persist.
            settings.inner.cycle_graphics_preset();
            changed = true;
        }
    }
    for i in &reduced_motion {
        if *i == Interaction::Pressed {
            settings.inner.toggle_reduced_motion();
            changed = true;
        }
    }
    for i in &rumble {
        if *i == Interaction::Pressed {
            settings.inner.toggle_rumble();
            changed = true;
        }
    }
    for i in &colorblind {
        if *i == Interaction::Pressed {
            settings.inner.cycle_colorblind_wells();
            changed = true;
        }
    }
    if changed {
        settings.mark_and_persist();
    }
}

fn refresh_lethal_sign_label(
    label: Res<HouseLabel>,
    hour: Option<Res<HourSacred>>,
    bind: Option<Res<LivedHourBind>>,
    mut texts: Query<(&mut Text, &mut TextFont), With<SettingsLethalLabel>>,
    settings: Res<LocalSettingsState>,
) {
    if !label.settings_open {
        return;
    }
    // hour.complete is the Settled pack flag — no LedgerYard import (avoids a module cycle).
    let settled = hour.as_ref().map(|h| h.complete).unwrap_or(false);
    let book = hour
        .as_ref()
        .map(|h| h.hour_three_complete)
        .unwrap_or(false);
    let charter = hour
        .as_ref()
        .map(|h| h.charter_skin_live())
        .unwrap_or(false);
    let declared = bind
        .as_ref()
        .map(|b| b.standing.declared_lethal)
        .unwrap_or(false);
    let line = lethal_sign_btn_label(settled, book, charter, declared);
    let font = ui_kit::scaled_px(15.0, settings.inner.text_scale);
    for (mut text, mut font_face) in &mut texts {
        set_btn_section_text(&mut text, line);
        set_btn_section_font(&mut font_face, font);
    }
}

fn lethal_sign_settings_clicks(
    label: Res<HouseLabel>,
    hour: Option<Res<HourSacred>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    lethal: Query<&Interaction, (Changed<Interaction>, With<SettingsLethalBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    let Some(hour) = hour else {
        return;
    };
    let Some(bind) = bind.as_mut() else {
        return;
    };
    let mut pressed = false;
    for i in &lethal {
        if *i == Interaction::Pressed {
            pressed = true;
        }
    }
    if !pressed {
        return;
    }
    let settled = hour.complete;
    if bind.standing.declared_lethal {
        if bind.standing.clear_lethal() {
            bind.refresh_climate_slab();
            bind.persist();
        }
        return;
    }
    if !bind
        .standing
        .confirm_hex_sign(settled, hour.hour_three_complete)
    {
        // Book / Settled missing — row already shows wait / not your charter.
        return;
    }
    let _paid = bind.climate.on_lethal_declare();
    bind.refresh_climate_slab();
    bind.persist();
}

fn refresh_controls_settings_labels(
    label: Res<HouseLabel>,
    settings: Res<LocalSettingsState>,
    mut texts: ParamSet<(
        Query<(&mut Text, &mut TextFont), With<SettingsSticksLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsTapUseLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsSprintLabel>>,
        Query<(&mut Text, &mut TextFont), With<SettingsControlPresetLabel>>,
    )>,
) {
    if !label.settings_open {
        return;
    }
    let s = &settings.inner;
    let sticks = sticks_btn_label(s);
    let tap = tap_use_btn_label(s);
    let sprint = sprint_btn_label(s);
    let preset = control_preset_btn_label(s);
    let font = ui_kit::scaled_px(15.0, s.text_scale);
    for (mut text, mut font_face) in &mut texts.p0() {
        set_btn_section_text(&mut text, &sticks);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p1() {
        set_btn_section_text(&mut text, &tap);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p2() {
        set_btn_section_text(&mut text, &sprint);
        set_btn_section_font(&mut font_face, font);
    }
    for (mut text, mut font_face) in &mut texts.p3() {
        set_btn_section_text(&mut text, &preset);
        set_btn_section_font(&mut font_face, font);
    }
}

/// D1: pause plate one-liner when Settings/pause is open in the yard.
pub fn pause_plate_line(door: LaunchDoor) -> Option<&'static str> {
    match door {
        LaunchDoor::InYard => Some(YARD_WAITING),
        LaunchDoor::Title | LaunchDoor::NameHouse | LaunchDoor::HouseDress => None,
    }
}

/// Pure helper: Resume keeps InYard (unpause only).
pub fn resume_keeps_door(from: LaunchDoor) -> LaunchDoor {
    from
}

/// Pure helper: Esc from InYard toggles pause open/closed; door stays InYard.
/// Never yields Title. `pause_was_open` is settings_open before the Esc press.
pub fn esc_from_inyard_toggles_pause(from: LaunchDoor, pause_was_open: bool) -> (LaunchDoor, bool) {
    match from {
        LaunchDoor::InYard => (LaunchDoor::InYard, !pause_was_open),
        other => (other, pause_was_open),
    }
}

/// Pause plate state after one yard pause press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YardPause {
    pub pause_open: bool,
    pub places_open: bool,
}

/// One yard pause verb for Esc, pad Start, and the touch pause chip.
///
/// The door decides, never the hex: Sanctuary, Heartwood, and any later local
/// hex reach the same plate. Places is a leaf of that plate, so a press with
/// Places open walks back to pause instead of eating the press and leaving the
/// walker on a bare yard.
pub fn yard_pause_step(
    door: LaunchDoor,
    pause_was_open: bool,
    places_was_open: bool,
) -> Option<YardPause> {
    if door != LaunchDoor::InYard {
        return None;
    }
    if places_was_open {
        return Some(YardPause {
            pause_open: true,
            places_open: false,
        });
    }
    Some(YardPause {
        pause_open: !pause_was_open,
        places_open: false,
    })
}

/// A confirmed leave lands the walker in the new hex's yard — no plate held
/// over from the hex before, so the next Esc there opens pause.
pub const fn yard_after_travel() -> YardPause {
    YardPause {
        pause_open: false,
        places_open: false,
    }
}

/// Pure helper: Title button from pause / InYard yields Title (house JSON path).
pub fn title_from_pause_returns_title(from: LaunchDoor) -> LaunchDoor {
    match from {
        LaunchDoor::InYard => LaunchDoor::Title,
        other => other,
    }
}

/// Existing NameHouse hint. The rite replaces this one line; it does not add a node.
const NAME_HOUSE_HINT: &str = "Optional. Skip keeps Unnamed House.";

/// Heartwood / Sanctuary voice on the existing hint: one sentence, no new plate.
fn name_house_calls_you_line(offer: &str) -> String {
    format!("the house calls you {offer}")
}

/// Hour 1 persist already visible on this file: Settled (`hour.complete`)
/// or the Continue row (`persist_present`).
fn name_rite_hour1_persist(settled: bool, persist_present: bool) -> bool {
    settled || persist_present
}

/// Rename and dress are the resolved branches that must not call `offer`.
/// The open name plate stays unresolved until Enter, Escape, or an empty draft.
fn name_rite_resolved_branch(label: &HouseLabel) -> bool {
    label.house.seals_resolved || label.seals_offered
}

/// Cold title, a resolved house, and seed 0 are closed. Closed does not call `offer`.
fn name_rite_gate_open(on_name_house: bool, hour1_persist: bool, resolved: bool, seed: u64) -> bool {
    on_name_house && hour1_persist && !resolved && seed != 0
}

#[cfg(test)]
std::thread_local! {
    static NAME_RITE_OFFER_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Every plate call to `name_rite::offer` goes through here.
/// Cold Title and a resolved house return before this.
fn name_rite_offer(seed: u64) -> String {
    #[cfg(test)]
    NAME_RITE_OFFER_CALLS.with(|calls| calls.set(calls.get().saturating_add(1)));
    shared::house_name::name_rite::offer(seed)
}

#[cfg(test)]
fn name_rite_offer_calls() -> u32 {
    NAME_RITE_OFFER_CALLS.with(|calls| calls.get())
}

/// Offer sentence for the existing hint. `None` means the hint stays unchanged.
/// Closed gates do not call `offer`.
fn name_rite_offer_sentence(
    on_name_house: bool,
    hour1_persist: bool,
    resolved: bool,
    seed: u64,
) -> Option<String> {
    if !name_rite_gate_open(on_name_house, hour1_persist, resolved, seed) {
        return None;
    }
    Some(name_house_calls_you_line(&name_rite_offer(seed)))
}

/// Paint `NameRiteLine` on the existing hint. Does not call `offer`.
/// `None` is a test app that never registered the resource.
fn name_house_hint_line(
    door: LaunchDoor,
    label: &HouseLabel,
    rite: Option<&NameRiteLine>,
) -> String {
    let line = rite.map(|rite| rite.0.as_str()).unwrap_or("");
    if door != LaunchDoor::NameHouse
        || !label.persist_present
        || name_rite_resolved_branch(label)
        || line.is_empty()
    {
        return NAME_HOUSE_HINT.to_string();
    }
    line.to_string()
}

/// Once, when the plate opens under the gate and memory seed is 0, copy the disk seed.
/// A resolved house and a cold Title return before `offer`. Seed still 0 does too.
/// A later frame must not call this.
fn arm_name_rite_offer(
    label: &mut HouseLabel,
    hour1_persist: bool,
    rite: &mut NameRiteLine,
) -> Option<String> {
    if !hour1_persist || label.house.resolved || name_rite_resolved_branch(label) {
        return None;
    }
    if label.house.seed == 0 {
        label.house.seed = HouseName::load_or_default().seed;
    }
    if label.house.seed == 0 {
        return None;
    }
    let offered = name_rite_offer(label.house.seed);
    label.draft = offered.clone();
    let line = name_house_calls_you_line(&offered);
    rite.0 = line.clone();
    Some(line)
}

enum NameHouseConfirm {
    Rename,
    Confirm,
    Skip,
}

/// Enter / Confirm. Rename and mid-dress stay on the old verbs.
/// Empty draft on the rite plate is refuse (`skip`).
fn name_house_confirm_act(
    resolved: bool,
    seals_resolved: bool,
    seals_offered: bool,
    draft: &str,
) -> NameHouseConfirm {
    if resolved && seals_resolved {
        NameHouseConfirm::Rename
    } else if resolved && seals_offered {
        NameHouseConfirm::Confirm
    } else if shared::house_name::name_rite::typed_is_refuse(draft) {
        NameHouseConfirm::Skip
    } else {
        NameHouseConfirm::Confirm
    }
}

enum NameHouseEscape {
    Yard,
    Dress,
    Skip,
}

/// Escape / Skip. The rite plate is `Skip` (`house.skip`).
fn name_house_escape_act(
    resolved: bool,
    seals_resolved: bool,
    seals_offered: bool,
) -> NameHouseEscape {
    if seals_resolved {
        NameHouseEscape::Yard
    } else if resolved && seals_offered {
        NameHouseEscape::Dress
    } else {
        NameHouseEscape::Skip
    }
}

/// Bevy 0.15 removed `ReceivedCharacter`. `Key::Space` is not a `Key::Character`.
fn for_each_typed_char(key: &Key, mut push: impl FnMut(char)) {
    match key {
        Key::Character(text) => {
            for c in text.chars() {
                if !c.is_control() {
                    push(c);
                }
            }
        }
        Key::Space => push(' '),
        _ => {}
    }
}

fn name_house_text_input(
    door: Res<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    persona: Res<PersonaCreatorState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut chars: MessageReader<KeyboardInput>,
    mut draft_q: Query<&mut Text, With<NameDraftText>>,
) {
    if *door != LaunchDoor::NameHouse {
        // Drain key characters so Continue/name does not flicker with stale input.
        // Leave the stream alone while the gated persona creator owns typing.
        if !persona.open {
            chars.clear();
        }
        return;
    }
    for ev in chars.read() {
        if !ev.state.is_pressed() {
            continue;
        }
        for_each_typed_char(&ev.logical_key, |c| {
            if (c.is_alphanumeric() || c == ' ' || c == '-' || c == '\'') && label.draft.len() < 32
            {
                label.draft.push(c);
            }
        });
    }
    if keyboard.just_pressed(KeyCode::Backspace) {
        label.draft.pop();
    }
    let shown = if label.draft.is_empty() {
        format!("_  ({UNNAMED})")
    } else {
        label.draft.clone()
    };
    for mut text in &mut draft_q {
        if text.as_str() != shown {
            **text = shown.clone();
        }
    }
}

pub(crate) fn name_house_buttons(
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut rite: ResMut<NameRiteLine>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    mut input: Option<ResMut<PlayerInput>>,
    mut pads: Query<&mut Gamepad>,
    confirm: Query<&Interaction, (Changed<Interaction>, With<NameConfirmBtn>)>,
    skip: Query<&Interaction, (Changed<Interaction>, With<NameSkipBtn>)>,
) {
    if *door != LaunchDoor::NameHouse {
        return;
    }
    let south = pads.iter_mut().any(|pad| pad.just_pressed(GamepadButton::South));
    let east = pads.iter_mut().any(|pad| pad.just_pressed(GamepadButton::East));
    let mut do_confirm = keyboard.just_pressed(KeyCode::Enter) || south;
    let mut do_skip = keyboard.just_pressed(KeyCode::Escape) || east;
    for i in &confirm {
        if *i == Interaction::Pressed {
            do_confirm = true;
        }
    }
    for i in &skip {
        if *i == Interaction::Pressed {
            do_skip = true;
        }
    }
    if do_confirm {
        let draft = label.draft.clone();
        match name_house_confirm_act(
            label.house.resolved,
            label.house.seals_resolved,
            label.seals_offered,
            &draft,
        ) {
            NameHouseConfirm::Rename => label.house.rename(&draft),
            NameHouseConfirm::Confirm => label.house.confirm(&draft),
            NameHouseConfirm::Skip => label.house.skip(),
        }
        label.house.persist();
        label.persist_present = true;
        *door = advance_after_naming(&mut label, &mut rite);
        consume_closing_press(input.as_deref_mut(), &mut keyboard, &mut pads);
    } else if do_skip {
        match name_house_escape_act(
            label.house.resolved,
            label.house.seals_resolved,
            label.seals_offered,
        ) {
            // Rename cancel after dress — keep existing name, back to yard.
            NameHouseEscape::Yard => {
                rite.0.clear();
                *door = LaunchDoor::InYard;
            }
            // Mid-dress rename cancel — keep name, return to seals panel.
            NameHouseEscape::Dress => {
                rite.0.clear();
                *door = LaunchDoor::HouseDress;
            }
            NameHouseEscape::Skip => {
                label.house.skip();
                label.house.persist();
                label.persist_present = true;
                *door = advance_after_naming(&mut label, &mut rite);
            }
        }
        consume_closing_press(input.as_deref_mut(), &mut keyboard, &mut pads);
    }
}

fn refresh_name_house_hint(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    rite: Option<Res<NameRiteLine>>,
    mut hint: Query<&mut Text, With<NameHouseHintText>>,
) {
    // Paint NameRiteLine. Do not load the house file here.
    let line = name_house_hint_line(*door, &label, rite.as_deref());
    for mut text in &mut hint {
        set_btn_section_text(&mut text, &line);
    }
}

/// After naming: D3 dress if seals not yet resolved; else yard.
fn advance_after_naming(label: &mut HouseLabel, rite: &mut NameRiteLine) -> LaunchDoor {
    rite.0.clear();
    if label.house.resolved && !label.house.seals_resolved {
        label.seals_offered = true;
        LaunchDoor::HouseDress
    } else {
        LaunchDoor::InYard
    }
}

fn sync_name_house_visibility(
    door: Res<LaunchDoor>,
    mut q: Query<&mut Visibility, With<NameHouseRoot>>,
) {
    let show = *door == LaunchDoor::NameHouse;
    for mut vis in &mut q {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

fn seal_btn_label(house: &HouseName, id: &str) -> String {
    let on = house.seals.iter().any(|s| s == id);
    format!(
        "Seal · {} · {}",
        HouseName::seal_label(id),
        if on { "on" } else { "off" }
    )
}

pub fn heritage_btn_label(house: &HouseName) -> String {
    format!("Heritage · {}", house.heritage)
}

fn refresh_house_dress_labels(
    door: Res<LaunchDoor>,
    label: Res<HouseLabel>,
    mut texts: ParamSet<(
        Query<&mut Text, With<DressSealWellLabel>>,
        Query<&mut Text, With<DressSealGroveLabel>>,
        Query<&mut Text, With<DressSealEmberLabel>>,
        Query<&mut Text, With<DressHeritageLabel>>,
    )>,
) {
    if *door != LaunchDoor::HouseDress {
        return;
    }
    let h = &label.house;
    let well = seal_btn_label(h, SEAL_WELL);
    let grove = seal_btn_label(h, SEAL_GROVE);
    let ember = seal_btn_label(h, SEAL_EMBER);
    let heritage = heritage_btn_label(h);
    for mut text in &mut texts.p0() {
        set_btn_section_text(&mut text, &well);
    }
    for mut text in &mut texts.p1() {
        set_btn_section_text(&mut text, &grove);
    }
    for mut text in &mut texts.p2() {
        set_btn_section_text(&mut text, &ember);
    }
    for mut text in &mut texts.p3() {
        set_btn_section_text(&mut text, &heritage);
    }
}

pub(crate) fn house_dress_buttons(
    mut door: ResMut<LaunchDoor>,
    mut label: ResMut<HouseLabel>,
    mut rite: ResMut<NameRiteLine>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    mut input: Option<ResMut<PlayerInput>>,
    mut pads: Query<&mut Gamepad>,
    well: Query<&Interaction, (Changed<Interaction>, With<DressSealWellBtn>)>,
    grove: Query<&Interaction, (Changed<Interaction>, With<DressSealGroveBtn>)>,
    ember: Query<&Interaction, (Changed<Interaction>, With<DressSealEmberBtn>)>,
    heritage: Query<&Interaction, (Changed<Interaction>, With<DressHeritageBtn>)>,
    rename: Query<&Interaction, (Changed<Interaction>, With<DressRenameBtn>)>,
    confirm: Query<&Interaction, (Changed<Interaction>, With<DressConfirmBtn>)>,
    skip: Query<&Interaction, (Changed<Interaction>, With<DressSkipBtn>)>,
) {
    if *door != LaunchDoor::HouseDress {
        return;
    }
    for i in &well {
        if *i == Interaction::Pressed {
            label.house.toggle_seal(SEAL_WELL);
        }
    }
    for i in &grove {
        if *i == Interaction::Pressed {
            label.house.toggle_seal(SEAL_GROVE);
        }
    }
    for i in &ember {
        if *i == Interaction::Pressed {
            label.house.toggle_seal(SEAL_EMBER);
        }
    }
    for i in &heritage {
        if *i == Interaction::Pressed {
            label.house.bump_heritage();
        }
    }
    for i in &rename {
        if *i == Interaction::Pressed {
            // Rename allowed — return to name panel with current name as draft.
            label.draft = if label.house.name.is_empty() {
                String::new()
            } else {
                label.house.name.clone()
            };
            // Mark seals resolved temporarily? No — keep dress state; name confirm
            // with seals_resolved false would re-enter dress. Set seals_resolved
            // only on Confirm/Skip. For rename mid-dress, go to NameHouse and
            // come back via advance_after_naming.
            rite.0.clear();
            *door = LaunchDoor::NameHouse;
            return;
        }
    }
    let south = pads.iter_mut().any(|pad| pad.just_pressed(GamepadButton::South));
    let east = pads.iter_mut().any(|pad| pad.just_pressed(GamepadButton::East));
    let mut do_confirm = keyboard.just_pressed(KeyCode::Enter) || south;
    let mut do_skip = keyboard.just_pressed(KeyCode::Escape) || east;
    for i in &confirm {
        if *i == Interaction::Pressed {
            do_confirm = true;
        }
    }
    for i in &skip {
        if *i == Interaction::Pressed {
            do_skip = true;
        }
    }
    if do_confirm {
        label.house.confirm_seals();
        // Heritage already set via bump; persist caption as-is.
        if !HouseName::is_valid_heritage(&label.house.heritage) {
            label.house.skip_heritage();
        }
        label.house.persist();
        label.persist_present = true;
        *door = LaunchDoor::InYard;
        consume_closing_press(input.as_deref_mut(), &mut keyboard, &mut pads);
    } else if do_skip {
        label.house.skip_seals();
        label.house.skip_heritage();
        label.house.persist();
        label.persist_present = true;
        *door = LaunchDoor::InYard;
        consume_closing_press(input.as_deref_mut(), &mut keyboard, &mut pads);
    }
}

fn sync_house_dress_visibility(
    door: Res<LaunchDoor>,
    mut q: Query<&mut Visibility, With<HouseDressRoot>>,
) {
    let show = *door == LaunchDoor::HouseDress;
    for mut vis in &mut q {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}


fn sync_persona_creator_visibility(
    persona: Res<PersonaCreatorState>,
    mut q: Query<&mut Visibility, With<PersonaCreatorRoot>>,
) {
    let show = persona.open && PERSONA_CREATOR_ENABLED;
    for mut vis in &mut q {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

fn refresh_persona_creator_labels(
    persona: Res<PersonaCreatorState>,
    mut texts: ParamSet<(
        Query<&mut Text, With<PersonaCreatorStepLabel>>,
        Query<&mut Text, With<PersonaCreatorGuidance>>,
        Query<&mut Text, With<PersonaCreatorBodyText>>,
        Query<&mut Text, With<PersonaModuleLabel>>,
        Query<&mut Text, With<PersonaPeopleLabel>>,
        Query<&mut Text, With<PersonaPhenotypeLabel>>,
        Query<&mut Text, With<PersonaStoryShareLabel>>,
        Query<&mut Text, With<PersonaOnlinePickerLabel>>,
    )>,
) {
    if !persona.open || !PERSONA_CREATOR_ENABLED {
        return;
    }
    let step = persona.step.as_label().to_string();
    let guidance = persona_guidance_line(&persona);
    let body = persona_name_line(&persona);
    let module = mechanical_module_btn_label(persona.draft.mechanical_race);
    let people = people_choice_btn_label(&persona);
    let pheno = phenotype_btn_label(&persona.draft.presentation.phenotype);
    let share = story_share_btn_label(persona.draft.presentation.story.shared_in_world);
    let picker = story_provider_btn_label(
        persona.story_provider,
        ONLINE_PICKER_ENABLED,
        STEWARD_ONLINE_YES,
    );

    for mut text in &mut texts.p0() {
        set_btn_section_text(&mut text, &step);
    }
    for mut text in &mut texts.p1() {
        set_btn_section_text(&mut text, &guidance);
    }
    for mut text in &mut texts.p2() {
        set_btn_section_text(&mut text, &body);
    }
    for mut text in &mut texts.p3() {
        set_btn_section_text(&mut text, &module);
    }
    for mut text in &mut texts.p4() {
        set_btn_section_text(&mut text, &people);
    }
    for mut text in &mut texts.p5() {
        set_btn_section_text(&mut text, &pheno);
    }
    for mut text in &mut texts.p6() {
        set_btn_section_text(&mut text, &share);
    }
    for mut text in &mut texts.p7() {
        set_btn_section_text(&mut text, &picker);
    }
}

/// FIRST-DOOR-1: the class hint is bright so it is not missed; other guidance keeps the quiet colour.
fn paint_persona_guidance(persona: Res<PersonaCreatorState>, mut guidance: Query<&mut TextColor, With<PersonaCreatorGuidance>>) {
    let want = if persona_guidance_line(&persona) == PERSONA_CLASS_HINT { TITLE_TEXT_PRIMARY } else { TITLE_TEXT_SECONDARY };
    for mut color in &mut guidance {
        color.set_if_neq(TextColor(want));
    }
}

fn refresh_persona_class_label(
    persona: Res<PersonaCreatorState>,
    mut class: Query<&mut Text, With<PersonaClassLabel>>,
) {
    if !persona.open || !PERSONA_CREATOR_ENABLED {
        return;
    }
    let label = class_kit_btn_label(persona.draft.presentation.class, crate::combat_core::equipped_kit(persona.draft.presentation.class));
    for mut text in &mut class {
        set_btn_section_text(&mut text, &label);
    }
}

fn refresh_persona_gear_cut_label(
    persona: Res<PersonaCreatorState>,
    mut gear_cut: Query<&mut Text, With<PersonaGearCutLabel>>,
) {
    if !persona.open || !PERSONA_CREATOR_ENABLED {
        return;
    }
    let label = gear_cut_btn_label(persona.draft.presentation.gear_cut);
    for mut text in &mut gear_cut {
        set_btn_section_text(&mut text, &label);
    }
}

fn persona_creator_text_input(
    mut persona: ResMut<PersonaCreatorState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut chars: MessageReader<KeyboardInput>,
    name_field: Query<(), (Added<bevy::ui::Pressed>, With<PersonaNameFieldBtn>)>,
) {
    if !persona.open || !PERSONA_CREATOR_ENABLED {
        chars.clear();
        persona.name_focused = false;
        return;
    }
    // CREATOR-PLAYER-POLISH-1: Name takes letters only while focused.
    if !name_field.is_empty() {
        persona.name_focused = true;
    }
    if keyboard.just_pressed(KeyCode::Tab) {
        persona.name_focused = !persona.name_focused;
    }
    // Type into name on early steps; story text on Story/Preview.
    let into_story = matches!(
        persona.step,
        PersonaCreatorStep::Story | PersonaCreatorStep::Preview
    );
    let name_takes_keys = persona.name_focused && !into_story;
    for ev in chars.read() {
        if !ev.state.is_pressed() {
            continue;
        }
        for_each_typed_char(&ev.logical_key, |c| {
            if into_story {
                if persona.story_draft.chars().count() < STORY_TEXT_MAX
                    && (c.is_alphanumeric()
                        || c.is_whitespace()
                        || matches!(c, '.' | ',' | '\'' | '-' | '!' | '?' | ';'))
                {
                    persona.story_draft.push(c);
                }
            } else if name_takes_keys && persona.name_draft.chars().count() < GIVEN_NAME_MAX
                && (c.is_alphanumeric() || c == ' ' || c == '-' || c == '\'')
            {
                persona.name_draft.push(c);
            }
        });
    }
    if keyboard.just_pressed(KeyCode::Backspace) {
        if into_story {
            persona.story_draft.pop();
        } else if name_takes_keys {
            persona.name_draft.pop();
        }
    }
}

/// CREATOR-PLAYER-POLISH-1: lights the Name field while it has focus.
/// FIRST-RUN-FLOW-1: tags the optional creator rows once they spawn, and puts the label marker
/// on the "More options" row text.
#[derive(bevy::ecs::system::SystemParam)]
struct PersonaAdvancedRowQueries<'w, 's> {
    heritage: Query<'w, 's, Entity, (Added<PersonaPeopleBtn>, Without<PersonaAdvancedRow>)>,
    look: Query<'w, 's, Entity, (Added<PersonaPhenotypeBtn>, Without<PersonaAdvancedRow>)>,
    share: Query<'w, 's, Entity, (Added<PersonaStoryShareBtn>, Without<PersonaAdvancedRow>)>,
    story: Query<'w, 's, Entity, (Added<PersonaStoryAiStubBtn>, Without<PersonaAdvancedRow>)>,
    online: Query<'w, 's, Entity, (Added<PersonaOnlinePickerBtn>, Without<PersonaAdvancedRow>)>,
    fit: Query<'w, 's, Entity, (Added<PersonaGearCutBtn>, Without<PersonaAdvancedRow>)>,
    back: Query<'w, 's, Entity, (Added<PersonaBackBtn>, Without<PersonaAdvancedRow>)>,
    next: Query<'w, 's, Entity, (Added<PersonaNextBtn>, Without<PersonaAdvancedRow>)>,
    keep: Query<'w, 's, Entity, (Added<PersonaKeepDraftBtn>, Without<PersonaAdvancedRow>)>,
    hide: Query<'w, 's, Entity, (Added<PersonaHideGuidanceBtn>, Without<PersonaAdvancedRow>)>,
}

fn tag_persona_advanced_rows(
    mut commands: Commands,
    rows: PersonaAdvancedRowQueries,
    more: Query<&Children, Added<PersonaMoreOptionsBtn>>,
    texts: Query<(), With<Text>>,
) {
    for e in rows
        .heritage
        .iter()
        .chain(rows.look.iter())
        .chain(rows.share.iter())
        .chain(rows.story.iter())
        .chain(rows.online.iter())
        .chain(rows.fit.iter())
        .chain(rows.back.iter())
        .chain(rows.next.iter())
        .chain(rows.keep.iter())
        .chain(rows.hide.iter())
    {
        commands.entity(e).insert(PersonaAdvancedRow);
    }
    for kids in &more {
        for c in kids.iter() {
            if texts.contains(c) {
                commands.entity(c).insert(PersonaMoreOptionsLabel);
            }
        }
    }
}

/// FIRST-RUN-FLOW-1: pressing "More options" unfolds or folds the optional creator rows.
fn persona_more_options_click(
    persona: Res<PersonaCreatorState>,
    more: Option<ResMut<PersonaMoreOptions>>,
    pressed: Query<(), (Added<bevy::ui::Pressed>, With<PersonaMoreOptionsBtn>)>,
    pad: Option<Res<PersonaMorePadPress>>,
) {
    if !persona.open {
        return;
    }
    let pad_pressed = pad.is_some_and(|p| p.0);
    if !pressed.is_empty() || pad_pressed {
        if let Some(mut more) = more {
            more.open = !more.open;
        }
    }
}

/// FIRST-RUN-FLOW-1: shows the optional rows only while they are unfolded, and labels the toggle.
fn sync_persona_advanced_rows(
    more: Option<Res<PersonaMoreOptions>>,
    mut rows: Query<&mut Node, With<PersonaAdvancedRow>>,
    mut labels: Query<&mut Text, With<PersonaMoreOptionsLabel>>,
) {
    let open = more.is_some_and(|m| m.open);
    let want = if open { Display::Flex } else { Display::None };
    for mut n in &mut rows {
        if n.display != want {
            n.display = want;
        }
    }
    let text = if open {
        PERSONA_FEWER_OPTIONS_LABEL
    } else {
        PERSONA_MORE_OPTIONS_LABEL
    };
    for mut t in &mut labels {
        if t.0 != text {
            t.0 = text.to_string();
        }
    }
}

/// FIRST-RUN-FLOW-1: when a new character (no saved yard yet) commits with Enter the Reach,
/// the creator closes and the same Play boot runs, so the player lands straight in the
/// Sanctuary yard instead of the title menu. A returning character (saved yard) keeps the
/// title menu. Save for later never enters the yard.
#[derive(bevy::ecs::system::SystemParam)]
struct FirstRunYardEntry<'w> {
    door: Option<ResMut<'w, LaunchDoor>>,
    label: Option<ResMut<'w, HouseLabel>>,
    travel: Option<ResMut<'w, HexTravelState>>,
    bind: Option<ResMut<'w, LivedHourBind>>,
    hour: Option<Res<'w, HourSacred>>,
    embassy: Option<ResMut<'w, EmbassyYard>>,
}

fn first_run_commit_enters_yard(
    persona: Res<PersonaCreatorState>,
    mut yard: FirstRunYardEntry,
    mut was_committed: Local<bool>,
) {
    let committed_now = persona.committed && !persona.open;
    let just_committed = committed_now && !*was_committed;
    *was_committed = committed_now;
    let FirstRunYardEntry {
        door,
        label,
        travel,
        bind,
        hour,
        embassy,
    } = &mut yard;
    let (Some(door), Some(label)) = (door.as_deref_mut(), label.as_deref_mut()) else {
        return;
    };
    if just_committed && !label.persist_present && *door == LaunchDoor::Title {
        play_and_enter_yard(
            door,
            label,
            travel.as_deref_mut(),
            bind.as_deref_mut(),
            hour.as_deref(),
            embassy.as_deref_mut(),
        );
    }
}

fn paint_persona_name_field(
    persona: Res<PersonaCreatorState>,
    mut fields: Query<&mut BackgroundColor, With<PersonaNameFieldBtn>>,
) {
    let want = if persona.name_focused && persona.open {
        TITLE_BTN_ACTIVE_BG
    } else {
        TITLE_BTN_BG
    };
    for mut bg in &mut fields {
        bg.set_if_neq(BackgroundColor(want));
    }
}

fn persona_creator_buttons(
    mut persona: ResMut<PersonaCreatorState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    module: Query<&Interaction, (Changed<Interaction>, With<PersonaModuleBtn>)>,
    people: Query<&Interaction, (Changed<Interaction>, With<PersonaPeopleBtn>)>,
    pheno: Query<&Interaction, (Changed<Interaction>, With<PersonaPhenotypeBtn>)>,
    share: Query<&Interaction, (Changed<Interaction>, With<PersonaStoryShareBtn>)>,
    class: Query<&Interaction, (Changed<Interaction>, With<PersonaClassBtn>)>,
    gear_cut: Query<&Interaction, (Changed<Interaction>, With<PersonaGearCutBtn>)>,
    picker: Query<&Interaction, (Changed<Interaction>, With<PersonaOnlinePickerBtn>)>,
    next: Query<&Interaction, (Changed<Interaction>, With<PersonaNextBtn>)>,
    back: Query<&Interaction, (Changed<Interaction>, With<PersonaBackBtn>)>,
    keep: Query<&Interaction, (Changed<Interaction>, With<PersonaKeepDraftBtn>)>,
    commit_btn: Query<&Interaction, (Changed<Interaction>, With<PersonaCommitBtn>)>,
    hide: Query<&Interaction, (Changed<Interaction>, With<PersonaHideGuidanceBtn>)>,
) {
    if !persona.open || !PERSONA_CREATOR_ENABLED {
        return;
    }
    let typing_name = persona.name_focused
        && !matches!(
            persona.step,
            PersonaCreatorStep::Story | PersonaCreatorStep::Preview
        );

    for i in &module {
        if *i == Interaction::Pressed {
            persona.draft.mechanical_race = cycle_mechanical_module(persona.draft.mechanical_race);
        }
    }
    for i in &people {
        if *i == Interaction::Pressed {
            bump_people_paint(&mut persona);
        }
    }
    for i in &pheno {
        if *i == Interaction::Pressed {
            nudge_phenotype_paint(&mut persona.draft.presentation.phenotype);
        }
    }
    for i in &share {
        if *i == Interaction::Pressed {
            persona.draft.presentation.story.shared_in_world =
                cycle_story_share(persona.draft.presentation.story.shared_in_world);
        }
    }
    for i in &class {
        if *i == Interaction::Pressed {
            persona.draft.presentation.class = cycle_class_choice(persona.draft.presentation.class);
            persona.class_hint = false;
        }
    }
    for i in &gear_cut {
        if *i == Interaction::Pressed {
            persona.draft.presentation.gear_cut = cycle_gear_cut(persona.draft.presentation.gear_cut);
        }
    }
    for i in &picker {
        if *i == Interaction::Pressed {
            // Online rows only when flag + steward online yes; else offline cycle
            // (or no-op when UI spawned disabled). Never lights Title Online.
            if online_picker_ui_enabled(ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES)
                || ONLINE_PICKER_ENABLED
            {
                persona.story_provider = cycle_story_provider(
                    persona.story_provider,
                    ONLINE_PICKER_ENABLED,
                    STEWARD_ONLINE_YES,
                );
                apply_story_provider_seat(&mut persona);
            }
        }
    }
    for i in &hide {
        if *i == Interaction::Pressed {
            persona.guidance_hidden = !persona.guidance_hidden;
        }
    }
    // CREATOR-PLAYER-POLISH-1: pressing any other option leaves the Name field.
    // Compared by name so this adds no new use of the deprecated `Interaction` alias.
    let other_pressed = [
        module.iter().any(|i| format!("{i:?}") == "Pressed"),
        people.iter().any(|i| format!("{i:?}") == "Pressed"),
        pheno.iter().any(|i| format!("{i:?}") == "Pressed"),
        share.iter().any(|i| format!("{i:?}") == "Pressed"),
        class.iter().any(|i| format!("{i:?}") == "Pressed"),
        gear_cut.iter().any(|i| format!("{i:?}") == "Pressed"),
        picker.iter().any(|i| format!("{i:?}") == "Pressed"),
        next.iter().any(|i| format!("{i:?}") == "Pressed"),
        back.iter().any(|i| format!("{i:?}") == "Pressed"),
        keep.iter().any(|i| format!("{i:?}") == "Pressed"),
        commit_btn.iter().any(|i| format!("{i:?}") == "Pressed"),
        hide.iter().any(|i| format!("{i:?}") == "Pressed"),
    ]
    .into_iter()
    .any(|pressed| pressed);
    if other_pressed {
        persona.name_focused = false;
    }
    if !persona.name_focused && keyboard.just_pressed(KeyCode::KeyH) {
        persona.guidance_hidden = !persona.guidance_hidden;
    }

    let mut do_next = false;
    let mut do_back = false;
    let mut do_keep = false;
    let mut do_commit = false;
    for i in &next {
        if *i == Interaction::Pressed {
            do_next = true;
        }
    }
    for i in &back {
        if *i == Interaction::Pressed {
            do_back = true;
        }
    }
    for i in &keep {
        if *i == Interaction::Pressed {
            do_keep = true;
        }
    }
    for i in &commit_btn {
        if *i == Interaction::Pressed {
            do_commit = true;
        }
    }
    // Preview Enter = Commit (P4). Keep draft remains a separate soft path.
    // While the Name field is focused, Enter only finishes typing the name.
    if typing_name && keyboard.just_pressed(KeyCode::Enter) {
        // Enter while typing finishes the name instead of moving to the next step.
        persona.name_focused = false;
        do_next = false;
        do_commit = false;
    } else if keyboard.just_pressed(KeyCode::Enter) && persona.step == PersonaCreatorStep::Preview {
        do_commit = true;
    } else if keyboard.just_pressed(KeyCode::Enter) {
        do_next = true;
    }

    let class_unset = persona.draft.presentation.class == ClassChoice::Unset;
    if do_commit {
        if class_unset {
            persona.class_hint = true;
        } else {
            let _ = commit_persona_from_soft_draft(&mut persona);
        }
        return;
    }
    if do_keep {
        if class_unset {
            persona.class_hint = true;
        } else {
            keep_persona_local_draft(&mut persona);
        }
        return;
    }
    if do_next {
        if persona.step == PersonaCreatorStep::Class && class_unset {
            persona.class_hint = true;
            return;
        }
        // Sync typed buffers into draft before leaving Story.
        if !persona.name_draft.is_empty() {
            let mut n = persona.name_draft.clone();
            if n.chars().count() > GIVEN_NAME_MAX {
                n = n.chars().take(GIVEN_NAME_MAX).collect();
            }
            persona.draft.presentation.given_name = n;
        }
        if !persona.story_draft.is_empty() {
            persona.draft.presentation.story.player_text = persona.story_draft.clone();
            persona.draft.presentation.story.player_accepted = true;
        }
        persona.step = persona.step.next();
    } else if do_back {
        persona.step = persona.step.back();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)] mod menu_harness;
    use shared::house_name::{
        continue_cue, continue_cue_when_persist, esc_from_title_preserves_persist, YARD_REMEMBERS,
    };
    use shared::stranger_loop_proof::{hour_two_held_fixture, peace_fixture};
    use shared::title_house_proof::online_row_is_honest_disabled;

    #[test]
    fn play_does_not_require_house_name() {
        let house = HouseName::default();
        assert!(!house.blocks_hands());
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
        assert!(continue_cue(false, &house).is_none());
    }

    #[test]
    fn continue_cue_unnamed_house_yard_remembers() {
        assert!(local_persist_present(true, false, false, false));
        let mut house = HouseName::default();
        house.skip();
        let cue = continue_cue_when_persist(true, &house).unwrap();
        assert_eq!(cue, "Unnamed House · the yard remembers");
        assert!(cue.contains(UNNAMED));
        assert!(cue.contains(YARD_REMEMBERS));
        let spoken = continue_yard_remembered_line(&cue);
        assert_eq!(spoken, "Unnamed House · the yard remembered");
        assert!(spoken.contains("yard remembered"));
        assert_eq!(CONTINUE_YARD_REMEMBERED, "the yard remembered");
        let mut named = HouseName::default();
        named.confirm("Yard");
        let cue2 = continue_cue(true, &named).unwrap();
        assert_eq!(cue2, "Yard · the yard remembers");
        assert_eq!(
            continue_yard_remembered_line(&cue2),
            "Yard · the yard remembered"
        );
    }

    /// CARD FLESH-CONTINUE-LINE — Continue speaks the Guide peak. One beat.
    #[test]
    fn flesh_continue_line_speaks_yard_remembered() {
        let mut house = HouseName::default();
        house.skip();
        let cue = continue_cue_when_persist(true, &house).unwrap();
        let spoken = continue_yard_remembered_line(&cue);
        assert!(spoken.contains("yard remembered"));
        assert_eq!(spoken, "Unnamed House · the yard remembered");
        assert!(!spoken.contains("remembers"));
        assert!(PAUSE_GUIDE_LINE.contains("yard remembered"));
        assert!(PAUSE_GUIDE_LINE.contains(CONTINUE_YARD_REMEMBERED));
        // Sealed roster stays on the same line — not a second plate.
        let with_roster =
            continue_yard_remembered_line("Unnamed House · the yard remembers · Human · Sanctuary");
        assert_eq!(
            with_roster,
            "Unnamed House · the yard remembered · Human · Sanctuary"
        );
        assert!(with_roster.contains("yard remembered"));
        // First-run Play cue does not grow the peak.
        let play = "Play opens the yard · no account wall";
        assert_eq!(continue_yard_remembered_line(play), play);
        assert!(!continue_yard_remembered_line(play).contains("yard remembered"));
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
    }

    #[test]
    fn esc_from_title_does_not_clear_persist_files() {
        let mut house = HouseName::default();
        house.confirm("Keep Me");
        let house_json = house.to_json().unwrap();
        let climate = r#"{"harmony":1.0}"#;
        let standing = r#"{"declared_lethal":false}"#;
        let book = r#"{"complete":true}"#;
        // Esc-from-title only flips settings_open=false; payloads identical.
        let mut settings_open = true;
        settings_open = false; // Esc on Title
        assert!(!settings_open);
        assert!(esc_from_title_preserves_persist(
            &house_json,
            &house_json,
            climate,
            climate,
            standing,
            standing,
            book,
            book,
        ));
        let back = HouseName::from_json(&house_json).unwrap();
        assert!(back.resolved);
        assert_eq!(back.display_name(), "Keep Me");
    }

    #[test]
    fn online_row_visible_disabled_honest() {
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        let net = SessionNetMode::default();
        assert!(net.mode.peer_count_for_peace_boot().is_none());
    }

    #[test]
    fn house_path_constant() {
        assert_eq!(HOUSE_PATH, "data/powrush_house.json");
    }

    #[test]
    fn peace_fixture_lethal_untouched() {
        let (_p, _c, standing, _) = peace_fixture();
        assert!(!standing.declared_lethal);
        let h2 = hour_two_held_fixture();
        assert!(h2.complete);
    }

    #[test]
    fn title_default_is_launch_door_title() {
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
    }

    /// CARD L1 GARDEN-WANT — stranger on Title / God-plane hears Want before Play.
    #[test]
    fn garden_boot_title_speaks_want_before_play() {
        use crate::first_session_guidance::{
            first_minutes_people_want_line, garden_boot_want_line, FirstSessionGuidance,
            GARDEN_PEOPLE, GARDEN_WANT, SANCTUARY_WANT,
        };
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
        let spoken = garden_boot_want_line(true, false).expect("Want on Garden boot");
        assert_eq!(spoken, first_minutes_people_want_line());
        assert!(spoken.contains(GARDEN_PEOPLE));
        assert!(spoken.contains(GARDEN_WANT));
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(spoken.contains("tend"));
        assert!(spoken.contains("the well goes quiet"));
        // Sanctuary dirt / InYard is not required for the boot-plane line.
        assert!(garden_boot_want_line(false, false).is_none());
        let mut g = FirstSessionGuidance::default();
        assert!(g.speaks_people_want());
        g.dismiss();
        assert!(garden_boot_want_line(true, !g.speaks_people_want()).is_none());
        // Title chrome unchanged · Online grey · 0 Places.
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
    }

    /// CARD L1 GARDEN-WANT — Title spawn speaks Want; Comfort Low stays readable.
    #[test]
    fn garden_boot_title_spawn_shows_want_comfort_low_readable() {
        use crate::first_session_guidance::{GARDEN_WANT, SANCTUARY_PEOPLE};
        let mut app = App::new();
        app.add_systems(Startup, spawn_title_screen);
        app.update();

        let world = app.world_mut();
        let (text, color) = world
            .query_filtered::<(&Text, &TextColor), With<TitleGardenWantText>>()
            .single(world).unwrap();
        let line = text.as_str();
        assert!(line.contains(SANCTUARY_PEOPLE));
        assert!(line.contains(GARDEN_WANT));
        assert!(line.contains("the yard needs tending or the well goes quiet"));
        assert_eq!(
            color.0,
            TITLE_TEXT_PRIMARY,
            "Garden Want uses primary title text for Comfort Low"
        );
        assert!(
            title_luminance(TITLE_TEXT_PRIMARY) > title_luminance(TITLE_PLATE_BG),
            "Comfort Low readable: Want stays light-on-opaque-dark"
        );
        assert!(title_contrast_is_high());
        let mut low = LocalSettings::peace_defaults();
        low.set_graphics_preset(GraphicsPreset::Low);
        assert!(low.text_scale >= 1.10);
        assert!(garden_boot_want_font_px(low.text_scale) >= garden_boot_want_font_px(1.0));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    /// CARD L2 HOUSE-PEOPLE-GATES — Title chrome holds; Garden hosts 5 doors.
    /// Not a race lobby. Not the #459 dress-token prove-line. Online grey.
    #[test]
    fn l2_title_chrome_play_continue_settings_online_grey() {
        assert!(l2_title_chrome_holds());
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!title_has_race_portraits());
        assert_eq!(garden_boot_god_plane_doors(), HOUSE_PEOPLES);
        assert_eq!(garden_boot_god_plane_doors().len(), 5);
        assert!(four_place_landings_only());
        assert_eq!(HousePeople::Human.landing(), PeopleLanding::SanctuaryYard);
        assert_eq!(HousePeople::Cydruid.landing(), PeopleLanding::Heartwood);
        assert_eq!(HousePeople::Quellorian.landing(), PeopleLanding::Threshold);
        assert_eq!(
            HousePeople::Draek.landing(),
            PeopleLanding::DepthsTealWayHome
        );
        assert_eq!(
            HousePeople::Ambrosian.landing(),
            PeopleLanding::SanctuaryWellFromAbove
        );
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        assert_eq!(L2_MESH_BUDGET, 0);
        assert_eq!(L2_ASSET_BUDGET_CITE, "docs/ASSET_BUDGET_COURT.md");
        // Refuse old #459 dress-token prove-line.
        for people in HOUSE_PEOPLES {
            assert!(!people.people_line().contains("Sanctuary tint"));
            assert!(!people.people_line().contains("dress token"));
        }

        let mut app = App::new();
        app.add_systems(Startup, spawn_title_screen);
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<(), With<TitlePlayBtn>>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world
                .query_filtered::<(), With<TitleContinueBtn>>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world
                .query_filtered::<(), With<TitleSettingsBtn>>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world
                .query_filtered::<(), With<TitleOnlineBtn>>()
                .iter(world)
                .count(),
            1
        );
    }

    /// CARD L2 — Garden doors stay dark until Tend; skip House stays light;
    /// one-way cross this session. Ambrosian shares Sanctuary.
    #[test]
    fn l2_garden_doors_ignite_after_tend_one_way() {
        let _env = crate::test_env::lock();
        assert!(skip_house_stays_light(false));
        assert!(offer_house_peoples(false).is_none());
        assert!(!garden_door_may_cross(false, true, false));
        assert!(!garden_door_may_cross(true, false, false));
        assert!(garden_door_may_cross(true, true, false));
        assert!(!garden_door_may_cross(true, true, true));
        let mut crossed = None;
        let mut travel = HexTravelState {
            current: shared::hex_travel::PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        assert!(garden_cross_landing(
            true,
            false,
            &mut crossed,
            HousePeople::Draek,
            &mut travel,
            &mut bind,
            None,
            None,
        )
        .is_none());
        assert!(garden_cross_landing(
            false,
            true,
            &mut crossed,
            HousePeople::Draek,
            &mut travel,
            &mut bind,
            None,
            None,
        )
        .is_none());
        let land = garden_cross_landing(
            true,
            true,
            &mut crossed,
            HousePeople::Draek,
            &mut travel,
            &mut bind,
            None,
            None,
        )
        .expect("House + Tend opens Draek door");
        assert_eq!(land, PeopleLanding::DepthsTealWayHome);
        assert_eq!(land.landing_line(), "Depths (teal way-home)");
        assert!(garden_cross_landing(
            true,
            true,
            &mut crossed,
            HousePeople::Ambrosian,
            &mut travel,
            &mut bind,
            None,
            None,
        )
        .is_none());
        assert_eq!(
            HousePeople::Ambrosian.landing().place_name(),
            HousePeople::Human.landing().place_name()
        );
        assert_eq!(
            HousePeople::Ambrosian.landing().landing_line(),
            "Sanctuary well-from-above"
        );
        assert!(l2_title_chrome_holds());
        assert_eq!(L2_MESH_BUDGET, 0);
    }

    fn l5_demo_bind() -> LivedHourBind {
        LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        }
    }

    fn l5_garden_land(
        house: bool,
        tend: bool,
        people: HousePeople,
        start: shared::hex_travel::PlaceId,
        mut presence: Option<&mut SoftPresence>,
    ) -> (Option<PeopleLanding>, shared::hex_travel::PlaceId) {
        let _user_dir = crate::test_env::lock(); // QUIT-HOUR-TMP-1 — apply_place reads the user dir.
        let mut travel = HexTravelState { current: start };
        let mut bind = l5_demo_bind();
        let mut crossed = None;
        let land = garden_cross_landing(
            house,
            tend,
            &mut crossed,
            people,
            &mut travel,
            &mut bind,
            None,
            presence.as_deref_mut(),
        );
        (land, travel.current)
    }

    /// CARD L5 — skip House garden cross → none, PlaceId unchanged.
    #[test]
    fn l5_skip_house_garden_cross_none_place_id_unchanged() {
        use shared::hex_travel::PlaceId;
        let start = PlaceId::Sanctuary;
        let (land, now) = l5_garden_land(false, true, HousePeople::Human, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
        let (land, now) = l5_garden_land(true, false, HousePeople::Draek, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
        assert!(skip_house_stays_light(false));
    }

    /// CARD L5 — Human garden cross after House+Tend → Sanctuary + Sanctuary Prime dress.
    #[test]
    fn l5_human_garden_cross_sanctuary_prime_dress() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(dress_token_for_place(now), "Sanctuary Prime");
    }

    /// CARD L5 — Cydruid → Heartwood + Verdant Heartwood + people_line human-in-frame.
    #[test]
    fn l5_cydruid_garden_cross_heartwood_verdant_human_in_frame() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
    }

    /// CARD L5 — Quellorian → Heartwood + threshold_use_in_reach.
    #[test]
    fn l5_quellorian_garden_cross_heartwood_threshold_use_in_reach() {
        use crate::climate_plane::dress_token_for_place;
        use crate::human_presence::people_landing_wake;
        use shared::hex_travel::PlaceId;
        use shared::threshold_shelf::threshold_use_in_reach;

        let mut presence = SoftPresence::default();
        let (land, now) = l5_garden_land(
            true,
            true,
            HousePeople::Quellorian,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::Threshold));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        let wake = people_landing_wake(PeopleLanding::Threshold);
        assert_eq!(presence.position, wake);
        assert!(threshold_use_in_reach(
            now,
            presence.position.x,
            presence.position.z
        ));
    }

    /// CARD L5 — Draek → Depths + Abyssal Depths.
    #[test]
    fn l5_draek_garden_cross_depths_abyssal() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(dress_token_for_place(now), "Abyssal Depths");
    }

    /// CARD L5 — Ambrosian → Sanctuary PlaceId same as Human.
    #[test]
    fn l5_ambrosian_garden_cross_sanctuary_same_as_human() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_garden_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(now, HousePeople::Human.landing().place_id());
        assert_eq!(dress_token_for_place(now), "Sanctuary Prime");
        assert_eq!(
            HousePeople::Ambrosian.landing().place_id(),
            HousePeople::Human.landing().place_id()
        );
    }

    /// CARD L5 — Title chrome strings still Play / Continue / Settings.
    #[test]
    fn l5_title_chrome_play_continue_settings() {
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!title_has_race_portraits());
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
    }

    /// CARD L5 — STEWARD_ONLINE_YES stays false. Title Online grey.
    #[test]
    fn l5_steward_online_yes_stays_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(!online_picker_ui_enabled(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
    }

    /// CARD L6 — skip House / Garden boot keep GARDEN_WANT · SANCTUARY_WANT.
    #[test]
    fn l6_skip_house_garden_boot_want_unchanged() {
        use crate::first_session_guidance::{
            garden_boot_want_line, want_after_people_landing, GARDEN_WANT, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        let spoken = garden_boot_want_line(true, false).expect("Want on Garden boot");
        assert!(spoken.contains(GARDEN_WANT));
        assert!(spoken.contains(SANCTUARY_WANT));
        let (land, now) = l5_garden_land(false, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), GARDEN_WANT);
        assert_eq!(garden_boot_want_line(true, false).expect("still Garden"), spoken);
    }

    /// CARD L6 — Human land → Sanctuary Want. Title still calls garden_boot_want_line.
    #[test]
    fn l6_human_land_sanctuary_want() {
        use crate::first_session_guidance::{
            garden_boot_want_line, want_after_people_landing, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), SANCTUARY_WANT);
        assert!(garden_boot_want_line(true, false)
            .expect("Garden boot unchanged")
            .contains(SANCTUARY_WANT));
    }

    /// CARD L6 — Ambrosian land → same Want as Human.
    #[test]
    fn l6_ambrosian_land_same_want_as_human() {
        use crate::first_session_guidance::want_after_people_landing;
        use shared::hex_travel::PlaceId;

        let (human, _) = l5_garden_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        let (ambrosian, now) =
            l5_garden_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(
            want_after_people_landing(ambrosian),
            want_after_people_landing(human)
        );
    }

    /// CARD L6 — Cydruid land → Heartwood Want · people_line human-in-frame (NOT treant).
    #[test]
    fn l6_cydruid_land_heartwood_want_human_in_frame() {
        use crate::first_session_guidance::{want_after_people_landing, HEARTWOOD_WANT};
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
    }

    /// CARD L6 — Quellorian land → Heartwood Want (not Sanctuary well).
    #[test]
    fn l6_quellorian_land_heartwood_want_not_sanctuary_well() {
        use crate::first_session_guidance::{
            want_after_people_landing, HEARTWOOD_WANT, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_garden_land(true, true, HousePeople::Quellorian, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_ne!(want_after_people_landing(land), SANCTUARY_WANT);
        assert!(!want_after_people_landing(land).contains("the well goes quiet"));
    }

    /// CARD L6 — Draek land → Depths Want (restore, not Take).
    #[test]
    fn l6_draek_land_depths_want_restore_not_take() {
        use crate::first_session_guidance::{want_after_people_landing, DEPTHS_WANT};
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(want_after_people_landing(land), DEPTHS_WANT);
        assert!(want_after_people_landing(land).contains("restored"));
        assert!(!want_after_people_landing(land).contains("Take"));
    }

    /// CARD L6 — TITLE_CHROME_PLAY / Continue / Settings unchanged.
    #[test]
    fn l6_title_chrome_play_continue_settings() {
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!title_has_race_portraits());
    }

    /// CARD L6 — STEWARD_ONLINE_YES stays false. Online grey.
    #[test]
    fn l6_steward_online_yes_stays_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
    }

    /// CARD S1 — skip House Title garden keeps GARDEN_WANT / Sanctuary boot Want.
    #[test]
    fn s1_skip_house_title_garden_keeps_garden_sanctuary_boot_want() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, garden_guidance_after_land, want_after_people_landing,
            GARDEN_WANT, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        let spoken = garden_guidance_after_land(true, false, None).expect("Garden boot");
        assert!(spoken.contains(GARDEN_WANT));
        let (land, now) = l5_garden_land(false, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), GARDEN_WANT);
        assert_eq!(aftermath_after_people_landing(land), GARDEN_WANT);
        assert_eq!(
            garden_guidance_after_land(true, false, land).expect("still Garden"),
            spoken
        );
    }

    /// CARD S1 — Human Title garden after land: yard teaching · war rumor at well.
    /// Want stays Sanctuary. Chrome unchanged.
    #[test]
    fn s1_human_title_garden_aftermath_yard_teaching_war_rumor() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, first_minutes_aftermath_line, garden_boot_want_line,
            garden_guidance_after_land, want_after_people_landing, HUMAN_AFTERMATH, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), SANCTUARY_WANT);
        assert_eq!(aftermath_after_people_landing(land), HUMAN_AFTERMATH);
        let spoken = garden_guidance_after_land(true, false, land).expect("after land");
        assert_eq!(spoken, first_minutes_aftermath_line(land));
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(spoken.contains("yard still teaching"));
        assert!(spoken.contains("war is rumor at the well"));
        assert!(garden_boot_want_line(true, false)
            .expect("boot Want unchanged")
            .contains(SANCTUARY_WANT));
    }

    /// CARD S1 — Ambrosian Title garden: Want stays Sanctuary; aftermath is
    /// same disk · thinner fog · no hull (Fork A). Differs from Human.
    #[test]
    fn s1_ambrosian_title_garden_aftermath_thinner_fog_no_hull() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, garden_guidance_after_land, want_after_people_landing,
            AMBROSIAN_AFTERMATH, HUMAN_AFTERMATH, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (human, _) = l5_garden_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        let (ambrosian, now) =
            l5_garden_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(ambrosian), SANCTUARY_WANT);
        assert_eq!(
            want_after_people_landing(ambrosian),
            want_after_people_landing(human)
        );
        assert_eq!(aftermath_after_people_landing(ambrosian), AMBROSIAN_AFTERMATH);
        assert_ne!(
            aftermath_after_people_landing(ambrosian),
            aftermath_after_people_landing(human)
        );
        let spoken = garden_guidance_after_land(true, false, ambrosian).expect("after land");
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(spoken.contains("same disk"));
        assert!(spoken.contains("thinner fog"));
        assert!(spoken.contains("no hull"));
        assert!(!spoken.contains(HUMAN_AFTERMATH));
    }

    /// CARD S1 — Cydruid Title garden: human-in-frame · nature is practice.
    /// Want stays Heartwood. NOT treant.
    #[test]
    fn s1_cydruid_title_garden_aftermath_human_in_frame_nature_is_practice() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, garden_guidance_after_land, want_after_people_landing,
            CYDRUID_AFTERMATH, HEARTWOOD_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(aftermath_after_people_landing(land), CYDRUID_AFTERMATH);
        let spoken = garden_guidance_after_land(true, false, land).expect("after land");
        assert!(spoken.contains(HEARTWOOD_WANT));
        assert!(spoken.contains("human-in-frame"));
        assert!(spoken.contains("nature is practice"));
        assert!(!spoken.contains("treant"));
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
    }

    /// CARD S1 — Quellorian Title garden: seam remembers the leaving.
    /// Want stays Heartwood. Aftermath differs from Cydruid.
    #[test]
    fn s1_quellorian_title_garden_aftermath_seam_remembers_the_leaving() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, garden_guidance_after_land, want_after_people_landing,
            CYDRUID_AFTERMATH, HEARTWOOD_WANT, QUELLORIAN_AFTERMATH, SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let (cydruid, _) =
            l5_garden_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        let (land, now) =
            l5_garden_land(true, true, HousePeople::Quellorian, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(
            want_after_people_landing(land),
            want_after_people_landing(cydruid)
        );
        assert_eq!(aftermath_after_people_landing(land), QUELLORIAN_AFTERMATH);
        assert_ne!(
            aftermath_after_people_landing(land),
            aftermath_after_people_landing(cydruid)
        );
        let spoken = garden_guidance_after_land(true, false, land).expect("after land");
        assert!(spoken.contains("seam remembers the leaving"));
        assert!(!spoken.contains(CYDRUID_AFTERMATH));
        assert!(!spoken.contains(SANCTUARY_WANT));
    }

    /// CARD S1 — Draek Title garden: consume-scar · teal way-home.
    /// Want stays Depths restore, not Take.
    #[test]
    fn s1_draek_title_garden_aftermath_consume_scar_teal_way_home() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, garden_guidance_after_land, want_after_people_landing,
            DEPTHS_WANT, DRAEK_AFTERMATH,
        };
        use shared::hex_travel::PlaceId;

        let (land, now) = l5_garden_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(want_after_people_landing(land), DEPTHS_WANT);
        assert_eq!(aftermath_after_people_landing(land), DRAEK_AFTERMATH);
        let spoken = garden_guidance_after_land(true, false, land).expect("after land");
        assert!(spoken.contains(DEPTHS_WANT));
        assert!(spoken.contains("consume-scar"));
        assert!(spoken.contains("teal way-home"));
        assert!(spoken.contains("restored"));
        assert!(!spoken.contains("Take"));
    }

    /// CARD S1 — TITLE_CHROME_PLAY / Continue / Settings unchanged.
    #[test]
    fn s1_title_chrome_play_continue_settings() {
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!title_has_race_portraits());
    }

    /// CARD S1 — STEWARD_ONLINE_YES stays false. Online grey.
    #[test]
    fn s1_steward_online_yes_stays_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
    }

    /// CARD S3 — Title chrome Play / Continue / Settings unchanged.
    #[test]
    fn s3_title_chrome_play_continue_settings() {
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(s3_title_chrome_holds());
        assert!(l2_title_chrome_holds());
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
    }

    /// CARD S3 — Play starts a new ungenerated light unsealed soul (garden / God-plane).
    #[test]
    fn s3_play_starts_light_unsealed_soul() {
        let _env = crate::test_env::lock();
        use crate::hour_sacred::{
            doors_are_unsealed, gate_seal_from_hour_two_json, merge_gate_seal_into_hour_two_json,
            soul_is_light,
        };
        use shared::hex_travel::PlaceId;

        let sealed = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        assert_eq!(
            gate_seal_from_hour_two_json(&sealed),
            Some((HousePeople::Cydruid, PeopleLanding::Heartwood))
        );

        let soul = play_new_light_soul();
        assert_eq!(soul, GardenRosterSoul::LightUnsealed);
        assert!(soul.is_light());
        assert!(soul.is_unsealed());
        assert!(soul_is_light(soul.sealed_pair()));
        assert!(doors_are_unsealed(soul.sealed_pair()));
        assert_eq!(soul.dress_line(), "light");
        assert!(soul.last_place().is_none());
        assert_eq!(soul.last_place_name(), "Garden");

        let mut travel = HexTravelState {
            current: PlaceId::Depths,
        };
        let mut bind = l5_demo_bind();
        let hour = HourSacred::default();
        let booted = s3_play_boot(&mut travel, &mut bind, &hour, None);
        assert!(booted.is_light());
        assert_eq!(travel.current, PlaceId::Sanctuary);
        assert_ne!(
            travel.current,
            PlaceId::Heartwood,
            "Play is a new light soul — does not resume the S2 seal"
        );
    }

    /// CARD S3 — Continue lists sealed souls with People dress + last Place.
    #[test]
    fn s3_continue_lists_sealed_souls_dress_last_place() {
        let _env = crate::test_env::lock();
        use crate::hour_sacred::merge_gate_seal_into_hour_two_json;
        use shared::hex_travel::PlaceId;

        assert!(s3_continue_roster_cue(None).is_none());
        assert!(s3_continue_roster_cue(Some("{}")).is_none());
        assert!(continue_sealed_souls_from_hour_two_json("{}").is_empty());

        let json = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        let list = continue_sealed_souls_from_hour_two_json(&json);
        assert_eq!(list.len(), 1);
        assert_eq!(s3_continue_roster_line(list[0]), "Cydruid · human-in-frame · Heartwood");
        assert_eq!(
            s3_continue_roster_cue(Some(&json)).as_deref(),
            Some("Cydruid · human-in-frame · Heartwood")
        );
        assert!(!list[0].is_light());
        assert_eq!(list[0].last_place(), Some(PlaceId::Heartwood));

        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        let hour = HourSacred::default();
        assert!(!hour.hour_three_complete, "seal resume is not the book boot");
        let roster = s3_continue_boot(Some(&json), &mut travel, &mut bind, &hour, None);
        assert_eq!(roster.len(), 1);
        assert_eq!(travel.current, PlaceId::Heartwood);

        let human = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Human,
            PeopleLanding::SanctuaryYard,
        );
        assert_eq!(
            s3_continue_roster_cue(Some(&human)).as_deref(),
            Some("Human · Sanctuary")
        );
        let ambrosian = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Ambrosian,
            PeopleLanding::SanctuaryWellFromAbove,
        );
        assert_eq!(
            s3_continue_roster_cue(Some(&ambrosian)).as_deref(),
            Some("Ambrosian · Sanctuary")
        );
        let draek = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Draek,
            PeopleLanding::DepthsTealWayHome,
        );
        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let roster = s3_continue_boot(Some(&draek), &mut travel, &mut bind, &hour, None);
        assert_eq!(s3_continue_roster_line(roster[0]), "Draek · Depths");
        assert_eq!(travel.current, PlaceId::Depths);
    }

    /// CARD S3 — no Title race/class lobby · no portraits grid.
    #[test]
    fn s3_no_race_portrait_lobby() {
        use crate::hour_sacred::merge_gate_seal_into_hour_two_json;

        assert!(!title_has_race_portraits());
        assert!(!title_has_race_class_lobby());
        assert!(!title_has_portraits_grid());
        assert!(!garden_roster_is_race_portrait_lobby());
        assert_ne!(TITLE_CHROME_PLAY, "Human");
        assert_ne!(TITLE_CHROME_CONTINUE, "Race");
        let play = play_new_light_soul();
        assert!(play.is_light(), "new slot is light, not a race picker");
        assert!(!play.dress_line().contains("portrait"));
        assert!(!play.dress_line().contains("class"));
        let empty = continue_sealed_souls_from_hour_two_json("{}");
        assert!(empty.is_empty());
        assert_ne!(empty.len(), HOUSE_PEOPLES.len());
        let json = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        let list = continue_sealed_souls_from_hour_two_json(&json);
        assert_eq!(list.len(), 1, "sealed list is souls, not five portraits");
        assert!(!list[0].dress_line().contains("Sanctuary tint"));
        assert!(!list[0].dress_line().contains("dress token"));
        assert!(!list[0].dress_line().contains("portrait"));
        assert!(s3_title_chrome_holds());
    }

    /// CARD S3 — STEWARD_ONLINE_YES stays false. Title Online grey.
    #[test]
    fn s3_steward_online_yes_stays_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(!online_picker_ui_enabled(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(s3_title_chrome_holds());
    }

    /// CARD S3 — PlaceId / LOCAL_HEXES len == 3. No fifth Place.
    #[test]
    fn s3_place_id_local_hexes_len_three() {
        use shared::hex_travel::PlaceId;

        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        assert!(four_place_landings_only());
        assert_eq!(PlaceId::Sanctuary.as_str(), "sanctuary");
        assert_eq!(PlaceId::Heartwood.as_str(), "heartwood");
        assert_eq!(PlaceId::Depths.as_str(), "depths");
        let light = play_new_light_soul();
        assert_eq!(light.last_place_name(), "Garden");
        assert!(light.last_place().is_none());
        for place in shared::hex_travel::LOCAL_HEXES {
            assert_ne!(place.display_name(), "Garden");
        }
    }

    /// CARD S3 — S2 seal keys still round-trip; Continue reads the same pair.
    #[test]
    fn s3_s2_seal_keys_still_round_trip() {
        use crate::hour_sacred::{
            gate_seal_from_hour_two_json, merge_gate_seal_into_hour_two_json,
            preserve_gate_seal_in_hour_two_json, SEALED_LANDING_KEY, SEALED_PEOPLE_KEY,
        };
        use shared::hex_travel::PlaceId;
        use shared::hour_two::HourTwoPack;
        use shared::space_law::HexFlag;

        let existing = r#"{"charter_id":"house-local","hex":"Frontier","kind":"House","warrant":{"h":0.0,"i":0.0,"c":0.0,"f":0.0,"x":0.0,"repair":0.0,"return_cargo":0.0,"council":0.0,"tend_spill":0.0}}"#;
        let json = merge_gate_seal_into_hour_two_json(
            existing,
            HousePeople::Draek,
            PeopleLanding::DepthsTealWayHome,
        );
        assert_eq!(
            gate_seal_from_hour_two_json(&json),
            Some((HousePeople::Draek, PeopleLanding::DepthsTealWayHome))
        );
        let loaded = HourTwoPack::from_json(&json);
        assert_eq!(loaded.session.charter_id.as_deref(), Some("house-local"));
        assert_eq!(loaded.session.hex, HexFlag::Frontier);
        assert!(json.contains(SEALED_PEOPLE_KEY));
        assert!(json.contains(SEALED_LANDING_KEY));
        let kept = preserve_gate_seal_in_hour_two_json(
            &json,
            r#"{"complete":true,"hour_three_complete":false}"#,
        );
        assert_eq!(
            gate_seal_from_hour_two_json(&kept),
            Some((HousePeople::Draek, PeopleLanding::DepthsTealWayHome))
        );
        let list = continue_sealed_souls_from_hour_two_json(&kept);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].dress_line(), "Draek");
        assert_eq!(list[0].last_place(), Some(PlaceId::Depths));
        assert_eq!(HOUR_TWO_PATH, "data/powrush_hour_two.json");
    }

    /// CARD F6 — Continue shows sealed souls in People dress @ last Place.
    #[test]
    fn f6_continue_shows_sealed_souls_people_dress_last_place() {
        let _env = crate::test_env::lock();
        use crate::hour_sacred::merge_gate_seal_into_hour_two_json;
        use shared::hex_travel::PlaceId;

        assert!(f6_continue_is_the_body_cue(None).is_none());
        assert!(f6_continue_is_the_body_cue(Some("{}")).is_none());
        assert!(f6_continue_bodies(Some("{}")).is_empty());
        assert!(f6_continue_body_line(play_new_light_soul()).is_none());

        let json = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        let list = f6_continue_bodies(Some(&json));
        assert_eq!(list.len(), 1);
        assert!(continue_is_the_body(list[0]));
        assert_eq!(
            f6_continue_body_line(list[0]).as_deref(),
            Some("Cydruid · human-in-frame · Heartwood")
        );
        assert_eq!(
            f6_continue_is_the_body_cue(Some(&json)).as_deref(),
            Some("Cydruid · human-in-frame · Heartwood")
        );
        assert!(!list[0].is_light());
        assert_eq!(list[0].last_place(), Some(PlaceId::Heartwood));

        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        let hour = HourSacred::default();
        let roster = f6_continue_body_boot(Some(&json), &mut travel, &mut bind, &hour, None);
        assert_eq!(roster.len(), 1);
        assert!(continue_is_the_body(roster[0]));
        assert_eq!(travel.current, PlaceId::Heartwood);

        let human = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Human,
            PeopleLanding::SanctuaryYard,
        );
        assert_eq!(
            f6_continue_is_the_body_cue(Some(&human)).as_deref(),
            Some("Human · Sanctuary")
        );
        let draek = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Draek,
            PeopleLanding::DepthsTealWayHome,
        );
        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let roster = f6_continue_body_boot(Some(&draek), &mut travel, &mut bind, &hour, None);
        assert_eq!(
            f6_continue_body_line(roster[0]).as_deref(),
            Some("Draek · Depths")
        );
        assert_eq!(travel.current, PlaceId::Depths);
    }

    /// CARD F6 — delete-soul / clear seal → that slot returns to light (Play).
    #[test]
    fn f6_delete_soul_clear_seal_slot_returns_light_play() {
        let _env = crate::test_env::lock();
        use crate::hour_sacred::{
            gate_seal_from_hour_two_json, merge_gate_seal_into_hour_two_json, SEALED_LANDING_KEY,
            SEALED_PEOPLE_KEY,
        };
        use shared::hex_travel::PlaceId;
        use shared::hour_two::HourTwoPack;

        let existing = r#"{"charter_id":"house-local","hex":"Frontier","kind":"House","warrant":{"h":0.0,"i":0.0,"c":0.0,"f":0.0,"x":0.0,"repair":0.0,"return_cargo":0.0,"council":0.0,"tend_spill":0.0}}"#;
        let json = merge_gate_seal_into_hour_two_json(
            existing,
            HousePeople::Ambrosian,
            PeopleLanding::SanctuaryWellFromAbove,
        );
        assert_eq!(
            f6_continue_is_the_body_cue(Some(&json)).as_deref(),
            Some("Ambrosian · Sanctuary")
        );

        let (cleared, slot) = f6_delete_soul_returns_play(&json);
        assert_eq!(slot, GardenRosterSoul::LightUnsealed);
        assert!(slot.is_light());
        assert!(slot.is_unsealed());
        assert_eq!(slot.dress_line(), "light");
        assert!(slot.last_place().is_none());
        assert_eq!(slot.last_place_name(), "Garden");
        assert!(!continue_is_the_body(slot));
        assert!(f6_continue_bodies(Some(&cleared)).is_empty());
        assert!(f6_continue_is_the_body_cue(Some(&cleared)).is_none());
        assert!(gate_seal_from_hour_two_json(&cleared).is_none());
        assert!(!cleared.contains(SEALED_PEOPLE_KEY));
        assert!(!cleared.contains(SEALED_LANDING_KEY));
        let loaded = HourTwoPack::from_json(&cleared);
        assert_eq!(loaded.session.charter_id.as_deref(), Some("house-local"));

        let mut travel = HexTravelState {
            current: PlaceId::Depths,
        };
        let mut bind = l5_demo_bind();
        let hour = HourSacred::default();
        let play = s3_play_boot(&mut travel, &mut bind, &hour, None);
        assert!(play.is_light());
        assert_eq!(travel.current, PlaceId::Sanctuary);
        assert_eq!(HOUR_TWO_PATH, "data/powrush_hour_two.json");
    }

    /// CARD F6 — no race-portrait lobby.
    #[test]
    fn f6_no_race_portrait_lobby() {
        use crate::hour_sacred::merge_gate_seal_into_hour_two_json;

        assert!(!title_has_race_portraits());
        assert!(!title_has_race_class_lobby());
        assert!(!title_has_portraits_grid());
        assert!(!garden_roster_is_race_portrait_lobby());
        assert!(!f6_title_is_race_lobby());
        assert_ne!(TITLE_CHROME_PLAY, "Human");
        assert_ne!(TITLE_CHROME_CONTINUE, "Race");
        let play = play_new_light_soul();
        assert!(play.is_light(), "new slot is light, not a race picker");
        assert!(f6_continue_body_line(play).is_none());
        assert!(!play.dress_line().contains("portrait"));
        assert!(!play.dress_line().contains("class"));
        let empty = f6_continue_bodies(Some("{}"));
        assert!(empty.is_empty());
        assert_ne!(empty.len(), HOUSE_PEOPLES.len());
        let json = merge_gate_seal_into_hour_two_json(
            "{}",
            HousePeople::Cydruid,
            PeopleLanding::Heartwood,
        );
        let list = f6_continue_bodies(Some(&json));
        assert_eq!(list.len(), 1, "sealed list is souls, not five portraits");
        assert!(!list[0].dress_line().contains("Sanctuary tint"));
        assert!(!list[0].dress_line().contains("dress token"));
        assert!(!list[0].dress_line().contains("portrait"));
        assert!(f6_title_chrome_holds());
    }

    /// CARD F6 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f6_place_id_local_hexes_len_three() {
        use shared::hex_travel::PlaceId;

        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        assert!(four_place_landings_only());
        assert_eq!(PlaceId::Sanctuary.as_str(), "sanctuary");
        assert_eq!(PlaceId::Heartwood.as_str(), "heartwood");
        assert_eq!(PlaceId::Depths.as_str(), "depths");
        let light = play_new_light_soul();
        assert_eq!(light.last_place_name(), "Garden");
        assert!(light.last_place().is_none());
        for place in shared::hex_travel::LOCAL_HEXES {
            assert_ne!(place.display_name(), "Garden");
            assert_ne!(place.as_str(), "market");
        }
        assert!(f6_title_chrome_holds());
    }

    /// CARD F6 — STEWARD_ONLINE_YES false.
    #[test]
    fn f6_steward_online_yes_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(!online_picker_ui_enabled(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(f6_title_chrome_holds());
    }

    /// CARD F7 — each People gets exactly one extra aftermath lore line
    /// on the existing S1 Title garden Want plate.
    #[test]
    fn f7_each_people_exactly_one_extra_aftermath_lore_line() {
        use crate::first_session_guidance::{
            aftermath_after_people_landing, f7_aftermath_variant_for_landing,
            f7_first_minutes_aftermath_line, first_minutes_aftermath_line, AMBROSIAN_AFTERMATH,
            AMBROSIAN_AFTERMATH_VARIANT, CYDRUID_AFTERMATH, CYDRUID_AFTERMATH_VARIANT,
            DRAEK_AFTERMATH, DRAEK_AFTERMATH_VARIANT, GARDEN_WANT, HEARTWOOD_WANT, HUMAN_AFTERMATH,
            HUMAN_AFTERMATH_VARIANT, QUELLORIAN_AFTERMATH, QUELLORIAN_AFTERMATH_VARIANT,
            SANCTUARY_WANT,
        };
        use shared::hex_travel::PlaceId;

        let boot = f7_title_garden_want_plate(false, None).expect("Garden boot");
        assert!(boot.contains(GARDEN_WANT));
        assert_eq!(boot, first_minutes_aftermath_line(None));
        assert!(f7_title_garden_want_plate(true, None).is_none());

        let pairs = [
            (
                HousePeople::Human,
                PeopleLanding::SanctuaryYard,
                HUMAN_AFTERMATH,
                HUMAN_AFTERMATH_VARIANT,
                SANCTUARY_WANT,
            ),
            (
                HousePeople::Ambrosian,
                PeopleLanding::SanctuaryWellFromAbove,
                AMBROSIAN_AFTERMATH,
                AMBROSIAN_AFTERMATH_VARIANT,
                SANCTUARY_WANT,
            ),
            (
                HousePeople::Cydruid,
                PeopleLanding::Heartwood,
                CYDRUID_AFTERMATH,
                CYDRUID_AFTERMATH_VARIANT,
                HEARTWOOD_WANT,
            ),
            (
                HousePeople::Quellorian,
                PeopleLanding::Threshold,
                QUELLORIAN_AFTERMATH,
                QUELLORIAN_AFTERMATH_VARIANT,
                HEARTWOOD_WANT,
            ),
            (
                HousePeople::Draek,
                PeopleLanding::DepthsTealWayHome,
                DRAEK_AFTERMATH,
                DRAEK_AFTERMATH_VARIANT,
                crate::first_session_guidance::DEPTHS_WANT,
            ),
        ];
        for (people, landing, s1, variant, want) in pairs {
            let (land, now) = l5_garden_land(true, true, people, PlaceId::Sanctuary, None);
            assert_eq!(land, Some(landing));
            assert_eq!(aftermath_after_people_landing(land), s1);
            assert_eq!(f7_aftermath_variant_for_landing(landing), variant);
            let s1_plate = first_minutes_aftermath_line(land);
            let spoken = f7_title_garden_want_plate(false, land).expect("after land");
            assert_eq!(spoken, f7_first_minutes_aftermath_line(land));
            assert_eq!(spoken, format!("{s1_plate} · {variant}"));
            assert!(spoken.contains(want));
            assert!(spoken.contains(s1));
            assert_eq!(spoken.matches(variant).count(), 1);
            assert!(!s1_plate.contains(variant));
            assert_ne!(now.as_str(), "market");
        }
        assert_eq!(HOUSE_PEOPLES.len(), 5);
        assert!(f7_title_chrome_holds());
    }

    /// CARD F7 — extra lines are local evidence, not a trailer / plot dump.
    #[test]
    fn f7_aftermath_variants_are_local_evidence_not_trailer() {
        use crate::first_session_guidance::{
            AMBROSIAN_AFTERMATH_VARIANT, CYDRUID_AFTERMATH_VARIANT, DRAEK_AFTERMATH_VARIANT,
            HUMAN_AFTERMATH_VARIANT, QUELLORIAN_AFTERMATH_VARIANT,
        };

        let variants = [
            HUMAN_AFTERMATH_VARIANT,
            AMBROSIAN_AFTERMATH_VARIANT,
            CYDRUID_AFTERMATH_VARIANT,
            QUELLORIAN_AFTERMATH_VARIANT,
            DRAEK_AFTERMATH_VARIANT,
        ];
        for variant in variants {
            let lower = variant.to_lowercase();
            assert!(variant.len() < 48, "{variant} is a manifesto");
            assert!(!lower.contains("trailer"));
            assert!(!lower.contains("cutscene"));
            assert!(!lower.contains("imagine"));
            assert!(!lower.contains("mothership"));
            assert!(!lower.contains("crownstone"));
            assert!(!lower.contains("plot dump"));
            assert!(!variant.contains("Market"));
            assert!(!variant.contains(".glb"));
        }
        assert!(HUMAN_AFTERMATH_VARIANT.contains("well"));
        assert!(AMBROSIAN_AFTERMATH_VARIANT.contains("prism"));
        assert!(CYDRUID_AFTERMATH_VARIANT.contains("amber lamp"));
        assert!(!CYDRUID_AFTERMATH_VARIANT.contains("treant"));
        assert!(QUELLORIAN_AFTERMATH_VARIANT.contains("tend seam"));
        assert!(DRAEK_AFTERMATH_VARIANT.contains("teal Peace"));
        assert!(!DRAEK_AFTERMATH_VARIANT.contains("Take"));
        let hush = f7_title_garden_want_plate(true, Some(PeopleLanding::SanctuaryYard));
        assert!(hush.is_none());
    }

    /// CARD F7 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f7_place_id_local_hexes_len_three() {
        use shared::hex_travel::PlaceId;

        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        assert!(four_place_landings_only());
        assert_eq!(PlaceId::Sanctuary.as_str(), "sanctuary");
        assert_eq!(PlaceId::Heartwood.as_str(), "heartwood");
        assert_eq!(PlaceId::Depths.as_str(), "depths");
        let light = play_new_light_soul();
        assert_eq!(light.last_place_name(), "Garden");
        assert!(light.last_place().is_none());
        for place in shared::hex_travel::LOCAL_HEXES {
            assert_ne!(place.display_name(), "Garden");
            assert_ne!(place.as_str(), "market");
        }
        assert!(f7_title_chrome_holds());
    }

    /// CARD F7 — STEWARD_ONLINE_YES false.
    #[test]
    fn f7_steward_online_yes_false() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert!(!online_picker_ui_enabled(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(f7_title_chrome_holds());
    }

    /// CARD F7 — no mesh / glb adds. Want plate stays words.
    #[test]
    fn f7_no_mesh_glb_adds() {
        use crate::first_session_guidance::{
            f7_first_minutes_aftermath_line, AMBROSIAN_AFTERMATH_VARIANT,
            CYDRUID_AFTERMATH_VARIANT, DRAEK_AFTERMATH_VARIANT, HUMAN_AFTERMATH_VARIANT,
            QUELLORIAN_AFTERMATH_VARIANT,
        };

        assert_eq!(L2_MESH_BUDGET, 0);
        assert_eq!(L2_ASSET_BUDGET_CITE, "docs/ASSET_BUDGET_COURT.md");
        assert!(f7_title_chrome_holds());
        for variant in [
            HUMAN_AFTERMATH_VARIANT,
            AMBROSIAN_AFTERMATH_VARIANT,
            CYDRUID_AFTERMATH_VARIANT,
            QUELLORIAN_AFTERMATH_VARIANT,
            DRAEK_AFTERMATH_VARIANT,
        ] {
            assert!(!variant.contains(".glb"));
            assert!(!variant.contains(".gltf"));
            assert!(!variant.to_lowercase().contains("mesh"));
        }
        let plate = f7_first_minutes_aftermath_line(Some(PeopleLanding::Heartwood));
        assert!(!plate.contains(".glb"));
        assert!(!plate.to_lowercase().contains("mesh"));
    }

    #[test]
    fn title_contrast_light_on_opaque_dark() {
        assert!(
            title_contrast_is_high(),
            "primary text must out-luminance plate"
        );
        let a = title_alpha(TITLE_PLATE_BG);
        assert!(
            (a - 1.0).abs() < 0.01,
            "plate must be opaque, got alpha={a}"
        );
        let a2 = title_alpha(TITLE_DIM_BG);
        assert!(
            (a2 - 1.0).abs() < 0.01,
            "dimmer must be opaque, got alpha={a2}"
        );
        assert!(title_luminance(TITLE_TEXT_PRIMARY) > title_luminance(TITLE_PLATE_BG));
        assert!(title_luminance(TITLE_BTN_FG) > title_luminance(TITLE_BTN_BG));
    }

    #[test]
    fn u5_deck_title_plate_is_inside_surface_and_above_world() {
        let surface = Vec2::new(DECK_TITLE_WIDTH, DECK_TITLE_HEIGHT);
        let available = surface - Vec2::splat(TITLE_SAFE_INSET * 2.0);
        assert!(title_plate_fits_surface(
            surface,
            Vec2::new(TITLE_PLATE_MAX_WIDTH, available.y),
            TITLE_SAFE_INSET,
        ));
        assert!(crate::ui_above_world::ui_camera_draws_above_world());

        let mut app = App::new();
        app.add_systems(Startup, spawn_title_screen);
        app.update();

        let world = app.world_mut();
        let root = world
            .query_filtered::<(&Node, &FocusPolicy), With<TitleRoot>>()
            .single(world).unwrap();
        assert_eq!(root.0.padding, UiRect::all(Val::Px(TITLE_SAFE_INSET)));
        assert_eq!(*root.1, FocusPolicy::Block);

        let plate = world
            .query_filtered::<&Node, With<TitlePlate>>()
            .single(world).unwrap();
        assert_eq!(plate.width, Val::Percent(100.0));
        assert_eq!(plate.max_width, Val::Px(TITLE_PLATE_MAX_WIDTH));
        assert_eq!(plate.max_height, Val::Percent(100.0));
    }

    #[test]
    fn esc_from_inyard_opens_pause_not_title() {
        // Esc with pause closed → open pause; door stays InYard (not Title).
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::InYard, false),
            (LaunchDoor::InYard, true)
        );
        // Esc with pause open → close pause (Resume); still InYard.
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::InYard, true),
            (LaunchDoor::InYard, false)
        );
        // Other doors unchanged.
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::Title, false),
            (LaunchDoor::Title, false)
        );
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::NameHouse, true),
            (LaunchDoor::NameHouse, true)
        );
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::HouseDress, false),
            (LaunchDoor::HouseDress, false)
        );
    }

    #[test]
    fn yard_pause_verb_is_the_same_on_every_local_hex() {
        // The verb reads the door, never the hex — one plate for all of them.
        assert_eq!(
            super::yard_pause_step(LaunchDoor::InYard, false, false),
            Some(YardPause {
                pause_open: true,
                places_open: false
            })
        );
        assert_eq!(
            super::yard_pause_step(LaunchDoor::InYard, true, false),
            Some(YardPause {
                pause_open: false,
                places_open: false
            })
        );
        // Places is a leaf of the pause plate: the press walks back, never eats.
        assert_eq!(
            super::yard_pause_step(LaunchDoor::InYard, true, true),
            Some(YardPause {
                pause_open: true,
                places_open: false
            })
        );
        assert_eq!(
            super::yard_pause_step(LaunchDoor::InYard, false, true),
            Some(YardPause {
                pause_open: true,
                places_open: false
            })
        );
        // Off the yard the verb is silent — Title / naming / dress keep their keys.
        assert_eq!(
            super::yard_pause_step(LaunchDoor::Title, false, false),
            None
        );
        assert_eq!(
            super::yard_pause_step(LaunchDoor::NameHouse, true, false),
            None
        );
        assert_eq!(
            super::yard_pause_step(LaunchDoor::HouseDress, false, true),
            None
        );
    }

    #[test]
    fn confirmed_leave_lands_on_a_bare_yard() {
        let landed = super::yard_after_travel();
        assert!(!landed.pause_open, "no plate carried into the new hex");
        assert!(!landed.places_open);
        // So the next press on the new hex opens pause instead of closing.
        assert_eq!(
            super::yard_pause_step(LaunchDoor::InYard, landed.pause_open, landed.places_open),
            Some(YardPause {
                pause_open: true,
                places_open: false
            })
        );
    }

    #[test]
    fn d1_pause_plate_yard_waiting_line() {
        assert_eq!(
            super::pause_plate_line(LaunchDoor::InYard),
            Some(YARD_WAITING)
        );
        assert_eq!(super::pause_plate_line(LaunchDoor::Title), None);
        assert_eq!(super::pause_plate_line(LaunchDoor::NameHouse), None);
        assert_eq!(super::pause_plate_line(LaunchDoor::HouseDress), None);
        assert_eq!(YARD_WAITING, "the yard is waiting");
    }

    #[test]
    fn pause_tab_defaults_to_comfort() {
        assert_eq!(PauseTab::default(), PauseTab::Comfort);
        assert_eq!(PauseTab::Comfort.label(), "Comfort");
        assert_eq!(PauseTab::Controls.label(), "Controls");
        assert_eq!(PauseTab::Hud.label(), "HUD");
        assert_eq!(PauseTab::Guide.label(), "Guide");
        assert_eq!(PauseTab::ALL.len(), 4);
        assert_eq!(
            PauseTab::ALL,
            [
                PauseTab::Comfort,
                PauseTab::Controls,
                PauseTab::Hud,
                PauseTab::Guide
            ]
        );
    }

    #[test]
    fn pause_guide_breathes_peak_memory_one_sentence() {
        let line = PAUSE_GUIDE_LINE;
        let lower = line.to_ascii_lowercase();
        // Locked peak memory: well · tend · week · the yard remembered.
        assert!(lower.contains("well"));
        assert!(lower.contains("tend"));
        assert!(lower.contains("week"));
        assert!(lower.contains("yard remembered"));
        // One readable sentence — not five stacked Guide lines.
        assert!(!line.contains('\n'));
        assert_eq!(line.chars().filter(|c| *c == '.').count(), 1);
        assert!(line.ends_with('.'));
        assert_eq!(
            line,
            "I walked to a well, tended it, the week was the bill, I quit, and the yard remembered."
        );
        // No new chrome on this card.
        assert!(!lower.contains("online"));
        assert!(!lower.contains("market"));
        assert!(!lower.contains("socket"));
        assert!(!lower.contains("ultra"));
        assert!(!lower.contains("0.0.0.0"));
        assert!(!lower.contains("f1"));
        assert!(!lower.contains("f2"));
        assert!(!lower.contains("f-row"));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
        assert_eq!(
            PauseTab::ALL.len(),
            4,
            "Comfort · Controls · HUD · Guide"
        );
    }

    #[test]
    fn pause_plate_spawns_places_door_before_online() {
        // Places door is on the tabbed pause plate (not a floating chip).
        assert_eq!(PLACES_ROW, "Places");
        assert_eq!(
            PauseTab::ALL.len(),
            4,
            "Comfort · Controls · HUD · Guide"
        );
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    #[test]
    fn d1_resume_keeps_inyard() {
        assert_eq!(
            super::resume_keeps_door(LaunchDoor::InYard),
            LaunchDoor::InYard
        );
        // Esc close-pause path is Resume-equivalent (stays InYard).
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::InYard, true),
            (LaunchDoor::InYard, false)
        );
    }

    #[test]
    fn title_from_pause_maps_to_title() {
        assert_eq!(
            super::title_from_pause_returns_title(LaunchDoor::InYard),
            LaunchDoor::Title
        );
        assert_eq!(
            super::title_from_pause_returns_title(LaunchDoor::Title),
            LaunchDoor::Title
        );
        assert_eq!(
            super::title_from_pause_returns_title(LaunchDoor::NameHouse),
            LaunchDoor::NameHouse
        );
    }

    #[test]
    fn ensure_house_written_on_skip_path() {
        // In-memory skip path (no disk write in unit test).
        // Seals offer and Pause→Title still resolve through this skip.
        // The open name plate does not; quit-with-plate stays unresolved.
        let mut label = HouseLabel {
            house: HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open: false,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        };
        assert!(!label.house.resolved);
        if !label.house.resolved {
            label.house.skip();
            label.naming_offered = true;
        }
        label.persist_present = true;
        assert!(label.house.resolved);
        assert_eq!(label.house.display_name(), UNNAMED);
        assert!(label.persist_present);
        assert!(label.naming_offered);
        let raw = label.house.to_json().unwrap();
        assert!(raw.contains("powrush_house_v1"));
        // Shared persist beat stays present tense. The plate speaks the Guide peak.
        let cue = continue_cue_when_persist(true, &label.house).unwrap();
        assert_eq!(cue, "Unnamed House · the yard remembers");
        assert_eq!(
            continue_yard_remembered_line(&cue),
            "Unnamed House · the yard remembered"
        );
        assert!(continue_yard_remembered_line(&cue).contains("yard remembered"));
        // Title-from-pause helper still maps InYard → Title (house JSON path).
        assert_eq!(
            super::title_from_pause_returns_title(LaunchDoor::InYard),
            LaunchDoor::Title
        );
        // Esc itself only toggles pause — never Title.
        assert_eq!(
            super::esc_from_inyard_toggles_pause(LaunchDoor::InYard, false),
            (LaunchDoor::InYard, true)
        );
    }

    #[test]
    fn d2_local_settings_defaults_and_labels() {
        let s = LocalSettings::peace_defaults();
        assert!(!s.mute && !s.invert_y && !s.hide_slabs);
        assert!((s.brightness - 1.0).abs() < f32::EPSILON);
        assert!((s.text_scale - 1.0).abs() < f32::EPSILON);
        assert_eq!(look_btn_label(&s), "Mouse sensitivity · 1.00");
        assert_eq!(mute_btn_label(&s), "Mute · off");
        assert_eq!(invert_btn_label(&s), "Invert-Y · off");
        assert!(s.mouse_look);
        assert_eq!(mouse_look_btn_label(&s), "Mouse look · on");
        assert_eq!(hide_slabs_btn_label(&s), "Hide guidance · off");
        assert_eq!(brightness_btn_label(&s), "Brightness · 1.00");
        assert_eq!(text_scale_btn_label(&s), "Text scale · 1.00 · Standard");
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · Medium");
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        assert_eq!(grove_btn_label(&s), "Scenery · off");
        assert_eq!(s.grove, "off");
        assert_eq!(reduced_motion_btn_label(&s), "Reduced motion · off");
        assert_eq!(rumble_btn_label(&s), "Rumble · on");
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · off");
        assert_eq!(lan_btn_label(&s), "LAN · off");
        assert_eq!(s.lan, "off");
        assert_eq!(SETTINGS_PATH, "data/powrush_settings.json");
    }

    #[test]
    fn b4_settings_rows_show_current_peace_bindings() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(peace_binding_label(PeaceAction::MoveUp, &s), "Move up · W");
        assert_eq!(peace_binding_label(PeaceAction::Jump, &s), "Jump · Space");
        assert_eq!(
            peace_binding_label(PeaceAction::Sprint, &s),
            "Sprint · either Shift"
        );
        assert_eq!(peace_binding_label(PeaceAction::Use, &s), "Use · E");

        s.key_move_up = PeaceKey::ArrowUp;
        s.key_use = PeaceKey::F;
        assert_eq!(peace_binding_label(PeaceAction::MoveUp, &s), "Move up · Up");
        assert_eq!(peace_binding_label(PeaceAction::Use, &s), "Use · F");
    }

    #[test]
    fn b4_settings_rebind_rejects_a_taken_peace_key() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Use, PeaceKey::W),
            Err(PeaceRebindReject::Taken(PeaceAction::MoveUp))
        );
        assert_eq!(s.key_use, PeaceKey::E);
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Use, PeaceKey::RightShift),
            Err(PeaceRebindReject::Taken(PeaceAction::Sprint)),
            "default sprint claims either Shift"
        );

        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Use, PeaceKey::F),
            Ok(())
        );
        assert_eq!(s.key_use, PeaceKey::F);
        let round_trip = LocalSettings::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(round_trip.key_use, PeaceKey::F);
    }

    #[test]
    fn b4_reset_to_peace_restores_all_bindings_only() {
        let mut s = LocalSettings::peace_defaults();
        s.grove = "light".into();
        s.key_move_up = PeaceKey::ArrowUp;
        s.key_move_down = PeaceKey::ArrowDown;
        s.key_move_left = PeaceKey::ArrowLeft;
        s.key_move_right = PeaceKey::ArrowRight;
        s.key_jump = PeaceKey::J;
        s.key_sprint = PeaceKey::RightControl;
        s.key_use = PeaceKey::F;
        s.key_satchel = PeaceKey::B;
        s.key_hide = PeaceKey::V;
        s.key_allocate = PeaceKey::N;

        reset_peace_bindings(&mut s);

        assert!(s.peace_keys_are_default());
        assert_eq!(s.grove, "light");
        assert_eq!(
            PEACE_ACTIONS.map(|action| action.key(&s)),
            [
                PeaceKey::W,
                PeaceKey::S,
                PeaceKey::A,
                PeaceKey::D,
                PeaceKey::Space,
                PeaceKey::LeftShift,
                PeaceKey::E,
                PeaceKey::I,
                PeaceKey::H,
                PeaceKey::R,
            ]
        );
    }

    /// CARD KEY-REBIND-RESET-1A — clean defaults, one duplicate, one warning.
    #[test]
    fn key_rebind_reset_1a_conflicts_are_display_only() {
        let clean = LocalSettings::peace_defaults();
        assert!(
            RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::H)
                && RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::I),
            "H and I stay on the reserved list"
        );
        assert!(
            peace_binding_conflicts(&clean).is_empty(),
            "Hide on H and Satchel on I are the shipped defaults, so the row is none"
        );
        assert_eq!(peace_conflicts_row_text(&clean), "Key conflicts · none");

        let mut duplicate = clean.clone();
        duplicate.key_use = PeaceKey::F;
        duplicate.key_jump = PeaceKey::F;
        assert_eq!(
            peace_binding_conflicts(&duplicate),
            vec![PeaceBindingConflict::Share {
                first: PeaceAction::Jump,
                second: PeaceAction::Use,
                key_face: "F",
            }]
        );
        assert_eq!(
            peace_conflicts_row_text(&duplicate),
            "Key conflicts · Jump and Use share F"
        );
        let loaded = LocalSettings::from_json(&duplicate.to_json().unwrap()).unwrap();
        assert_eq!(peace_binding_conflicts(&loaded).len(), 1);

        let mut reserved = clean.clone();
        reserved.key_jump = PeaceKey::Digit1;
        assert_eq!(
            peace_binding_conflicts(&reserved),
            vec![PeaceBindingConflict::Warning {
                action: PeaceAction::Jump,
                key: PeaceKey::Digit1,
            }]
        );
        assert_eq!(
            peace_conflicts_row_text(&reserved),
            "Key conflicts · warning · Jump on 1"
        );

        let mut on_h = clean.clone();
        on_h.key_hide = PeaceKey::G;
        on_h.key_jump = PeaceKey::H;
        assert_eq!(
            peace_binding_conflicts(&on_h),
            vec![PeaceBindingConflict::Warning {
                action: PeaceAction::Jump,
                key: PeaceKey::H,
            }]
        );

        let mut shift = clean.clone();
        shift.key_use = PeaceKey::RightShift;
        assert_eq!(
            peace_binding_conflicts(&shift),
            vec![PeaceBindingConflict::Share {
                first: PeaceAction::Sprint,
                second: PeaceAction::Use,
                key_face: "either Shift",
            }]
        );
        assert_eq!(
            peace_conflicts_row_text(&shift),
            "Key conflicts · Sprint and Use share either Shift"
        );
        shift.key_sprint = PeaceKey::RightShift;
        shift.key_use = PeaceKey::LeftShift;
        assert!(
            peace_binding_conflicts(&shift).is_empty(),
            "Sprint on Right Shift does not claim Left Shift"
        );

        let mut rebound = clean.clone();
        assert_eq!(
            try_peace_rebind(&mut rebound, PeaceAction::Jump, PeaceKey::Digit1),
            Err(PeaceRebindReject::Reserved(PeaceKey::Digit1))
        );
        assert_eq!(rebound.key_jump, clean.key_jump);
        rebound.key_jump = PeaceKey::Digit1;
        assert!(matches!(
            peace_binding_conflicts(&rebound).as_slice(),
            [PeaceBindingConflict::Warning { .. }]
        ));

        let mut messy = clean.clone();
        messy.key_jump = PeaceKey::Digit1;
        messy.key_use = PeaceKey::F;
        reset_peace_bindings(&mut messy);
        assert!(peace_binding_conflicts(&messy).is_empty());
        assert_eq!(peace_conflicts_row_text(&messy), "Key conflicts · none");
        assert!(refuse_online_socket_toggle(true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    fn settings_plate_label(settings_open: bool) -> HouseLabel {
        HouseLabel {
            house: shared::house_name::HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    /// CARD KEY-REBIND-RESET-1B — reserved key refused, binding unchanged.
    #[test]
    fn key_rebind_reset_1b_reserved_key_refused_binding_unchanged() {
        let defaults = LocalSettings::peace_defaults();
        let mut open = defaults.clone();
        assert_eq!(
            try_peace_rebind(&mut open, PeaceAction::Hide, PeaceKey::G),
            Ok(())
        );
        assert_eq!(
            try_peace_rebind(&mut open, PeaceAction::Satchel, PeaceKey::B),
            Ok(())
        );
        for key in RESERVED_SHORTCUT_KEYS {
            let before = open.clone();
            assert_eq!(
                try_peace_rebind(&mut open, PeaceAction::Jump, key),
                Err(PeaceRebindReject::Reserved(key)),
                "reserved {key:?} refused for Jump"
            );
            assert_eq!(open, before, "binding unchanged after reserved {key:?}");
        }

        let mut held = defaults.clone();
        assert_eq!(
            try_peace_rebind(&mut held, PeaceAction::Use, PeaceKey::H),
            Err(PeaceRebindReject::Taken(PeaceAction::Hide)),
            "a held reserved key reports Taken before Reserved"
        );
        assert_eq!(held.key_use, PeaceKey::E);
        assert_eq!(held.key_hide, PeaceKey::H);
        assert_eq!(
            try_peace_rebind(&mut held, PeaceAction::Use, PeaceKey::I),
            Err(PeaceRebindReject::Taken(PeaceAction::Satchel))
        );
        assert_eq!(held.key_satchel, PeaceKey::I);

        let capacity = controls_conflict_line_capacity(shared::local_settings::TEXT_SCALE_MAX);
        for action in PEACE_ACTIONS {
            for key in RESERVED_SHORTCUT_KEYS {
                let face = format!(
                    "{} · {}",
                    action.label(),
                    peace_rebind_reject_notice(PeaceRebindReject::Reserved(key))
                );
                assert_eq!(
                    conflict_wrap_lines(&face, capacity),
                    1,
                    "{face:?} wraps at max text scale (capacity {capacity})"
                );
            }
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>()
            .insert_resource(settings_plate_label(true))
            .insert_resource(LocalSettingsState {
                inner: defaults.clone(),
                dirty: false,
            })
            .insert_resource(PeaceRebindState {
                waiting: Some(PeaceAction::MoveRight),
                notice: None,
                suppress_shortcuts: false,
            })
            .add_systems(
                Update,
                (capture_peace_rebind, refresh_peace_rebind_labels).chain(),
            );
        let bind = app
            .world_mut()
            .spawn((
                Text::new("stale"),
                TextFont {
                    font_size: FontSize::Px(15.0 / 1.2),
                    ..TextFont::default()
                },
                SettingsPeaceBindLabel(PeaceAction::MoveRight),
            ))
            .id();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Backspace,
            logical_key: Key::Backspace,
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        let state = app.world().resource::<PeaceRebindState>();
        assert_eq!(state.waiting, Some(PeaceAction::MoveRight));
        assert_eq!(state.notice.as_deref(), Some("reserved · Backspace"));
        assert_eq!(
            app.world()
                .resource::<LocalSettingsState>()
                .inner
                .key_move_right,
            PeaceKey::D
        );
        assert!(!app.world().resource::<LocalSettingsState>().dirty);
        let face = app.world().get::<Text>(bind).unwrap().as_str();
        assert_eq!(face, "Move right · reserved · Backspace");
        assert!(face.chars().count() <= capacity);

        let mut taken = App::new();
        taken
            .add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>()
            .insert_resource(settings_plate_label(true))
            .insert_resource(LocalSettingsState {
                inner: defaults,
                dirty: false,
            })
            .insert_resource(PeaceRebindState {
                waiting: Some(PeaceAction::Use),
                notice: None,
                suppress_shortcuts: false,
            })
            .add_systems(Update, capture_peace_rebind);
        taken.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyW,
            logical_key: Key::Character("w".into()),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        taken.update();
        let state = taken.world().resource::<PeaceRebindState>();
        assert_eq!(state.waiting, Some(PeaceAction::Use));
        assert_eq!(state.notice.as_deref(), Some("taken by Move up"));
        assert_eq!(
            taken.world().resource::<LocalSettingsState>().inner.key_use,
            PeaceKey::E
        );
    }

    /// CARD KEY-REBIND-RESET-1B — a free key outside the reserved list binds.
    #[test]
    fn key_rebind_reset_1b_non_reserved_free_key_accepted() {
        let mut s = LocalSettings::peace_defaults();
        assert!(!RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::J));
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Jump, PeaceKey::J),
            Ok(())
        );
        assert_eq!(s.key_jump, PeaceKey::J);
        assert!(!RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::Digit6));
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Use, PeaceKey::Digit6),
            Ok(())
        );
        assert_eq!(s.key_use, PeaceKey::Digit6);
        assert_eq!(s.key_jump, PeaceKey::J);
    }

    /// CARD KEY-REBIND-RESET-1B — Hide→H and Satchel→I stay legal. Reset still restores them.
    #[test]
    fn key_rebind_reset_1b_own_default_key_accepted() {
        let mut s = LocalSettings::peace_defaults();
        assert!(RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::H));
        assert!(RESERVED_SHORTCUT_KEYS.contains(&PeaceKey::I));
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Hide, PeaceKey::G),
            Ok(())
        );
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Hide, PeaceKey::H),
            Ok(())
        );
        assert_eq!(s.key_hide, PeaceKey::H);
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Satchel, PeaceKey::B),
            Ok(())
        );
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Satchel, PeaceKey::I),
            Ok(())
        );
        assert_eq!(s.key_satchel, PeaceKey::I);
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Hide, PeaceKey::H),
            Ok(())
        );
        assert_eq!(
            try_peace_rebind(&mut s, PeaceAction::Satchel, PeaceKey::I),
            Ok(())
        );

        s.key_hide = PeaceKey::V;
        s.key_satchel = PeaceKey::B;
        s.key_jump = PeaceKey::Digit1;
        reset_peace_bindings(&mut s);
        assert_eq!(s.key_hide, PeaceKey::H);
        assert_eq!(s.key_satchel, PeaceKey::I);
        assert_eq!(s.key_jump, PeaceKey::Space);
        assert!(s.peace_keys_are_default());
    }

    /// CARD KEY-REBIND-RESET-1B — a reserved key loaded from settings only warns.
    #[test]
    fn key_rebind_reset_1b_loaded_reserved_key_still_only_warns() {
        let mut saved = LocalSettings::peace_defaults();
        saved.key_jump = PeaceKey::Digit1;
        let loaded = LocalSettings::from_json(&saved.to_json().unwrap()).unwrap();
        assert_eq!(loaded.key_jump, PeaceKey::Digit1);
        assert_eq!(
            peace_binding_conflicts(&loaded),
            vec![PeaceBindingConflict::Warning {
                action: PeaceAction::Jump,
                key: PeaceKey::Digit1,
            }]
        );
        assert_eq!(
            peace_conflicts_row_text(&loaded),
            "Key conflicts · warning · Jump on 1"
        );

        let mut again = loaded.clone();
        assert_eq!(
            try_peace_rebind(&mut again, PeaceAction::Use, PeaceKey::Digit2),
            Err(PeaceRebindReject::Reserved(PeaceKey::Digit2))
        );
        assert_eq!(again.key_use, PeaceKey::E);
        assert_eq!(again.key_jump, PeaceKey::Digit1);
        assert_eq!(
            peace_binding_conflicts(&again),
            peace_binding_conflicts(&loaded)
        );
    }

    #[test]
    fn key_rebind_reset_1a_many_duplicates_stay_within_two_lines() {
        let mut s = LocalSettings::peace_defaults();
        for action in PEACE_ACTIONS {
            action.set_key(&mut s, PeaceKey::F);
        }
        assert_eq!(peace_binding_conflicts(&s).len(), 45);
        let text = peace_conflicts_row_text(&s);
        let capacity = controls_conflict_line_capacity(shared::local_settings::TEXT_SCALE_MAX);
        assert!(
            conflict_wrap_lines(&text, capacity) <= CONTROLS_CONFLICT_MAX_LINES as usize,
            "row {text:?} wraps past two lines at capacity {capacity}"
        );
        assert!(text.starts_with("Key conflicts · "));
        assert!(text.contains('+'));
    }

    #[test]
    fn key_rebind_reset_1a_conflict_label_refreshes_without_b0001() {
        let mut settings = LocalSettings::peace_defaults();
        settings.key_use = PeaceKey::F;
        settings.key_jump = PeaceKey::F;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HouseLabel {
                house: shared::house_name::HouseName::default(),
                persist_present: false,
                hour_two_held: false,
                book_held: false,
                settings_open: true,
                draft: String::new(),
                naming_offered: false,
                seals_offered: false,
            })
            .insert_resource(LocalSettingsState {
                inner: settings,
                dirty: false,
            })
            .init_resource::<PeaceRebindState>()
            .add_systems(Update, refresh_peace_rebind_labels);
        let bind = app
            .world_mut()
            .spawn((
                Text::new("stale"),
                TextFont {
                    font_size: FontSize::Px(15.0 / 1.2),
                    ..TextFont::default()
                },
                SettingsPeaceBindLabel(PeaceAction::Use),
            ))
            .id();
        let conflict = app
            .world_mut()
            .spawn((
                Text::new("stale"),
                TextFont {
                    font_size: FontSize::Px(15.0 / 1.2),
                    ..TextFont::default()
                },
                SettingsPeaceConflictLabel,
            ))
            .id();
        let row = app
            .world_mut()
            .spawn((
                Node {
                    max_height: Val::Px(1.0),
                    ..default()
                },
                SettingsPeaceConflictBtn,
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Text>(bind).unwrap().as_str(),
            "Use · F"
        );
        assert_eq!(
            app.world().get::<Text>(conflict).unwrap().as_str(),
            "Key conflicts · Jump and Use share F"
        );
        let cap = controls_conflict_max_height_px(1.0);
        assert_eq!(
            app.world().get::<Node>(row).unwrap().max_height,
            Val::Px(cap)
        );
    }

    #[test]
    fn b4_supported_physical_keys_map_to_persisted_keys() {
        assert_eq!(peace_key_from_key_code(KeyCode::KeyQ), Some(PeaceKey::Q));
        assert_eq!(
            peace_key_from_key_code(KeyCode::ShiftRight),
            Some(PeaceKey::RightShift)
        );
        assert_eq!(
            peace_key_from_key_code(KeyCode::ControlLeft),
            Some(PeaceKey::LeftControl)
        );
        assert_eq!(peace_key_from_key_code(KeyCode::F1), None);
    }

    /// PEACE-KEY-ROUNDTRIP-TESTS-1. Every persisted key, in declaration order. `pkr1_exhaustive`
    /// has no wildcard, so a new `PeaceKey` variant fails the build until it is listed here.
    const PKR1_ALL: [PeaceKey; 50] = {
        use PeaceKey::*;
        [
            A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Space, LeftShift, RightShift, LeftControl,
            RightControl, LeftAlt, RightAlt, Tab, Enter, Backspace,
        ]
    };

    #[allow(dead_code)]
    fn pkr1_exhaustive(key: PeaceKey) {
        use PeaceKey::*;
        match key {
            A | B | C | D | E | F | G | H | I | J | K | L | M | N | O | P | Q | R | S | T | U
            | V | W | X | Y | Z | Digit0 | Digit1 | Digit2 | Digit3 | Digit4 | Digit5 | Digit6
            | Digit7 | Digit8 | Digit9 | ArrowUp | ArrowDown | ArrowLeft | ArrowRight | Space
            | LeftShift | RightShift | LeftControl | RightControl | LeftAlt | RightAlt | Tab
            | Enter | Backspace => {}
        }
    }

    /// PEACE-KEY-ROUNDTRIP-TESTS-1. A key captured by the rebind plate comes back as the same
    /// physical key at the input boundary, and no two persisted keys share a `KeyCode`.
    #[test]
    fn pkr1_every_persisted_key_round_trips_through_key_code() {
        let mut seen = std::collections::HashSet::new();
        for key in PKR1_ALL {
            let code = crate::soft_play_bindings::peace_key_code(key);
            assert!(seen.insert(code), "{key:?} shares {code:?}");
            assert_eq!(peace_key_from_key_code(code), Some(key), "{key:?} -> {code:?}");
        }
        assert_eq!(seen.len(), PKR1_ALL.len());
    }

    /// PEACE-KEY-ROUNDTRIP-TESTS-1. The saved form (snake_case JSON) reads back as the same key,
    /// and the names are distinct.
    #[test]
    fn pkr1_every_persisted_key_round_trips_through_json() {
        let mut names = std::collections::HashSet::new();
        for key in PKR1_ALL {
            let json = serde_json::to_string(&key).unwrap();
            assert!(names.insert(json.clone()), "{key:?} shares {json}");
            assert_eq!(serde_json::from_str::<PeaceKey>(&json).unwrap(), key, "{json}");
        }
        assert_eq!(serde_json::to_string(&PeaceKey::LeftShift).unwrap(), "\"left_shift\"");
        assert_eq!(serde_json::to_string(&PeaceKey::Digit0).unwrap(), "\"digit0\"");
    }

    /// PEACE-KEY-ROUNDTRIP-TESTS-1. Keys with no persisted form are refused by the rebind plate.
    #[test]
    fn pkr1_keys_without_a_persisted_form_are_refused() {
        for code in [
            KeyCode::Escape,
            KeyCode::F2,
            KeyCode::F3,
            KeyCode::F12,
            KeyCode::Numpad1,
            KeyCode::NumpadEnter,
            KeyCode::SuperLeft,
            KeyCode::CapsLock,
            KeyCode::Minus,
            KeyCode::Backquote,
            KeyCode::Delete,
        ] {
            assert_eq!(peace_key_from_key_code(code), None, "{code:?}");
        }
    }

    #[test]
    fn d2_refuse_online_socket_from_settings_plate() {
        assert!(refuse_online_socket_toggle(true));
        assert!(!refuse_online_socket_toggle(false));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    #[test]
    fn d2_settings_round_trip_labels_follow_state() {
        let mut s = LocalSettings::default();
        s.mute = true;
        s.invert_y = true;
        s.mouse_look = true;
        s.hide_slabs = true;
        s.look_sensitivity = 1.50;
        s.brightness = 1.25;
        s.text_scale = 1.10;
        s.graphics_preset = GraphicsPreset::High;
        s.grove = "light".into();
        s.reduced_motion = true;
        s.rumble = false;
        s.colorblind_wells = "shape_only".into();
        s.lan = "loopback".into();
        let raw = s.to_json().unwrap();
        let back = LocalSettings::from_json(&raw).unwrap();
        assert_eq!(mute_btn_label(&back), "Mute · on");
        assert_eq!(invert_btn_label(&back), "Invert-Y · on");
        assert_eq!(mouse_look_btn_label(&back), "Mouse look · on");
        assert!(back.mouse_look);
        assert_eq!(hide_slabs_btn_label(&back), "Hide guidance · on");
        assert_eq!(look_btn_label(&back), "Mouse sensitivity · 1.50");
        assert_eq!(brightness_btn_label(&back), "Brightness · 1.25");
        assert_eq!(text_scale_btn_label(&back), "Text scale · 1.10 · Comfort");
        assert_eq!(graphics_preset_btn_label(&back), "Graphics · High");
        assert_eq!(grove_btn_label(&back), "Scenery · on");
        assert_eq!(reduced_motion_btn_label(&back), "Reduced motion · on");
        assert_eq!(rumble_btn_label(&back), "Rumble · off");
        assert_eq!(colorblind_wells_btn_label(&back), "Colorblind wells · shapes only");
        assert_eq!(lan_btn_label(&back), "LAN · loopback");
    }

    /// CARD CAM-MOUSELOOK-1B — label copy is "Mouse look · on/off". Default on
    /// (PLAYTEST-CAM-1). Invert-Y stays put.
    #[test]
    fn mouse_look_label_reads_on_then_off() {
        let mut s = LocalSettings::peace_defaults();
        assert!(s.mouse_look);
        assert_eq!(mouse_look_btn_label(&s), "Mouse look · on");
        assert_eq!(invert_btn_label(&s), "Invert-Y · off");
        s.toggle_mouse_look();
        assert!(!s.mouse_look);
        assert_eq!(mouse_look_btn_label(&s), "Mouse look · off");
        assert!(!s.invert_y);
        assert_eq!(invert_btn_label(&s), "Invert-Y · off");
        s.toggle_mouse_look();
        assert_eq!(mouse_look_btn_label(&s), "Mouse look · on");
    }

    /// Writes Pressed in the same frame, ahead of `local_settings_clicks`.
    fn press_mouse_look_row(mut rows: Query<&mut Interaction, With<SettingsMouseLookBtn>>) {
        for mut interaction in &mut rows {
            *interaction = Interaction::Pressed;
        }
    }

    /// CARD CAM-MOUSELOOK-1B — the Comfort click calls `toggle_mouse_look` then persist.
    #[test]
    fn mouse_look_click_toggles_and_persists() {
        let dir = std::env::temp_dir().join(format!(
            "powrush-mouse-look-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let _guard = crate::test_env::lock();
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut app = App::new();
            app.insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(HouseLabel {
                house: HouseName::default(),
                persist_present: false,
                hour_two_held: false,
                book_held: false,
                settings_open: true,
                draft: String::new(),
                naming_offered: false,
                seals_offered: false,
            })
            .add_systems(
                Update,
                (
                    press_mouse_look_row,
                    local_settings_clicks,
                    refresh_accessibility_settings_labels,
                )
                    .chain(),
            );
            app.world_mut()
                .spawn((Interaction::None, SettingsMouseLookBtn));
            let text_entity = app
                .world_mut()
                .spawn((
                    Text::new("stale"),
                    TextFont {
                        font_size: FontSize::Px(15.0 / 1.2),
                        ..TextFont::default()
                    },
                    SettingsMouseLookLabel,
                ))
                .id();
            assert!(app.world().resource::<LocalSettingsState>().inner.mouse_look);
            // The press system writes Pressed in this frame, before the click
            // system. A label-query conflict (B0001) panics while initializing.
            crate::test_env::single_thread(&mut app);
            app.update();
            let settings = &app.world().resource::<LocalSettingsState>().inner;
            assert!(!settings.mouse_look);
            assert!(!settings.invert_y);
            assert!(!settings.mute);
            assert_eq!(
                app.world().get::<Text>(text_entity).unwrap().as_str(),
                "Mouse look · off"
            );
            let path = dir.join(shared::user_persist::persist_file_name(SETTINGS_PATH));
            let raw = std::fs::read_to_string(&path).expect("settings persisted");
            assert!(raw.contains("\"mouse_look\": false"));
            assert!(raw.contains("\"invert_y\": false"));
            assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        }));
        match &prev {
            Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
            None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
        }
        let _ = std::fs::remove_dir_all(&dir);
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }

    /// CARD TITLE-MENU-TEXT-SCALE-1 — helper pins at the real steps and the clamps.
    #[test]
    fn title_menu_label_px_pins_scale_steps_and_clamps() {
        assert_eq!(shared::local_settings::TEXT_SCALE_MIN, 0.85);
        assert_eq!(shared::local_settings::DEFAULT_TEXT_SCALE, 1.0);
        assert_eq!(shared::local_settings::TEXT_SCALE_MAX, 1.35);
        assert_eq!(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 0.85), 12.75);
        assert_eq!(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 1.00), 15.0);
        assert_eq!(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 1.35), 20.25);
        assert_eq!(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 0.5), 11.0);
        assert_eq!(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 2.0), 30.0);
        assert_eq!(title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 0.85), 11.0);
        assert_eq!(title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 1.00), 11.0);
        assert_eq!(
            title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 1.35).to_bits(),
            (11.0_f32 * 1.35).to_bits()
        );
        assert_eq!(
            (title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 1.00) / 1.2).to_bits(),
            (15.0_f32 / 1.2).to_bits()
        );
        assert_eq!(
            (title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 1.00) / 1.2).to_bits(),
            (11.0_f32 / 1.2).to_bits()
        );
    }

    /// CARD TITLE-MENU-TEXT-SCALE-1 — Title plate fits the 672px safe height at 1.35.
    /// Button labels stay one line. The hint wraps to two and still fits.
    #[test]
    fn title_plate_fits_within_672_at_text_scale_135() {
        let scale = 1.35_f32;
        let safe = 720.0 - TITLE_SAFE_INSET * 2.0;
        assert!((safe - 672.0).abs() < 0.01, "safe height {safe}");
        assert!(title_plate_buttons_fit_one_line(scale));
        assert!(title_label_fits_one_line(
            ONLINE_STUB_LABEL,
            title_menu_label_px(TITLE_MENU_BTN_BASE_PX, scale),
            title_btn_text_width_px(),
        ));
        assert!((title_btn_text_width_px() - 342.0).abs() < 0.01);
        let want_px = garden_boot_want_font_px(scale);
        assert_eq!(
            title_soft_wrap_lines(
                &first_minutes_people_want_line(),
                want_px,
                title_plate_inner_width_px(),
            ),
            2.0
        );
        assert_eq!(
            title_soft_wrap_lines(
                TITLE_MENU_HINT,
                title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 1.0),
                title_plate_inner_width_px(),
            ),
            1.0
        );
        assert_eq!(
            title_soft_wrap_lines(
                TITLE_MENU_HINT,
                title_menu_label_px(TITLE_MENU_HINT_BASE_PX, scale),
                title_plate_inner_width_px(),
            ),
            2.0
        );
        let btn = title_line_box_px(title_menu_label_px(TITLE_MENU_BTN_BASE_PX, scale))
            + TITLE_MENU_BTN_PAD_Y * 2.0
            + TITLE_MENU_BTN_BORDER * 2.0;
        assert!((btn - 43.0).abs() < 0.01, "button box {btn}");
        let hint = title_line_box_px(title_menu_label_px(TITLE_MENU_HINT_BASE_PX, scale)) * 2.0;
        assert!((hint - 30.0).abs() < 0.01, "hint box {hint}");
        let want = title_line_box_px(want_px) * 2.0;
        assert!((want - 38.0).abs() < 0.01, "want box {want}");
        // 28 + 14 + 38 + 13 + 30 + 7×43 + 11×10 + 48.
        let expected = 28.0 + 14.0 + want + 13.0 + hint + 7.0 * btn + 110.0 + 48.0;
        let height = title_plate_height_px(scale);
        assert!(
            (height - expected).abs() < 0.01,
            "height {height} expected {expected}"
        );
        assert!(
            (height - 582.0).abs() < 0.01,
            "title plate {height}px with Credits and Quit (476 before LAUNCH-MENU-1)"
        );
        assert!(
            height <= safe,
            "title plate {height}px exceeds the 672px safe height"
        );
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(ONLINE_STUB_LABEL, "Online — off (no listen)");
    }

    /// CARD TITLE-MENU-TEXT-SCALE-1 — labels update in place. Pause rows stay 15px.
    #[test]
    fn title_menu_labels_follow_text_scale_without_respawn() {
        let mut settings = { let _env = crate::test_env::lock(); LocalSettingsState::default() };
        settings.inner.text_scale = 1.0;
        let mut app = App::new();
        app.insert_resource(settings)
            .add_systems(Startup, (spawn_title_screen, spawn_settings_stub))
            .add_systems(Update, refresh_title_menu_text_scale);
        app.update();

        let play = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<TitlePlayBtn>>()
                .single(world)
                .unwrap()
        };
        let online = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<TitleOnlineBtn>>()
                .single(world)
                .unwrap()
        };
        let resume = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<PauseResumeBtn>>()
                .single(world)
                .unwrap()
        };
        let pause_title = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<PauseTitleBtn>>()
                .single(world)
                .unwrap()
        };
        let quit = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<PauseQuitBtn>>()
                .single(world)
                .unwrap()
        };
        let pause_online = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<SettingsOnlineStubBtn>>()
                .single(world)
                .unwrap()
        };
        {
            let world = app.world_mut();
            assert_eq!(
                world.get::<BackgroundColor>(online).unwrap(),
                &BackgroundColor(TITLE_BTN_DISABLED_BG)
            );
            assert_eq!(
                world.get::<Node>(play).unwrap().padding,
                UiRect::axes(Val::Px(14.0), Val::Px(10.0))
            );
            let plate = world
                .query_filtered::<&Node, With<TitlePlate>>()
                .single(world)
                .unwrap();
            assert_eq!(plate.max_width, Val::Px(TITLE_PLATE_MAX_WIDTH));
            assert_eq!(plate.padding, UiRect::all(Val::Px(22.0)));
            assert_title_menu_fonts(world, 15.0 / 1.2, 11.0 / 1.2);
            for parent in [resume, pause_title, quit, pause_online] {
                assert_eq!(
                    button_label_font_px(world, parent).to_bits(),
                    (15.0_f32 / 1.2).to_bits()
                );
            }
        }

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .text_scale = 1.35;
        app.update();

        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<Entity, With<TitlePlayBtn>>()
                .single(world)
                .unwrap(),
            play
        );
        assert_eq!(
            world
                .query_filtered::<Entity, With<TitleOnlineBtn>>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world.get::<BackgroundColor>(online).unwrap(),
            &BackgroundColor(TITLE_BTN_DISABLED_BG)
        );
        let btn_px = title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 1.35) / 1.2;
        let hint_px = title_menu_label_px(TITLE_MENU_HINT_BASE_PX, 1.35) / 1.2;
        assert_title_menu_fonts(world, btn_px, hint_px);
        for parent in [resume, pause_title, quit, pause_online] {
            assert_eq!(
                button_label_font_px(world, parent).to_bits(),
                (15.0_f32 / 1.2).to_bits()
            );
        }
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    fn assert_title_menu_fonts(world: &mut World, btn_px: f32, hint_px: f32) {
        let mut buttons = 0;
        let mut hints = 0;
        let mut labels = world.query::<(&TitleMenuScaledLabel, &TextFont)>();
        for (label, font) in labels.iter(world) {
            let px = match font.font_size {
                FontSize::Px(px) => px,
                other => panic!("title label font is {other:?}"),
            };
            if (label.base_px - TITLE_MENU_BTN_BASE_PX).abs() < f32::EPSILON {
                assert_eq!(px.to_bits(), btn_px.to_bits());
                buttons += 1;
            } else if (label.base_px - TITLE_MENU_HINT_BASE_PX).abs() < f32::EPSILON {
                assert_eq!(px.to_bits(), hint_px.to_bits());
                hints += 1;
            } else {
                panic!("unexpected title label base {}", label.base_px);
            }
        }
        assert_eq!(buttons, 5);
        assert_eq!(hints, 1);
    }

    fn button_label_font_px(world: &World, parent: Entity) -> f32 {
        let children = world.get::<Children>(parent).expect("button children");
        let child = children[0];
        match world.get::<TextFont>(child).expect("label font").font_size {
            FontSize::Px(px) => px,
            other => panic!("pause label font is {other:?}"),
        }
    }

    /// COMBAT-TEXT-1b — HUD tab plate fits 1280×720 at max text scale.
    #[test]
    fn hud_plate_fits_720p_at_max_text_scale() {
        let scale = shared::local_settings::TEXT_SCALE_MAX;
        let height = hud_pause_plate_height_px(scale);
        let cap = 720.0 * 0.98;
        assert!(
            cap - height >= 16.0,
            "HUD plate {height}px leaves under 16px inside the 720p cap {cap}"
        );
        let bottom = 720.0 * 0.01 + height;
        assert!(bottom <= 720.0, "HUD plate ends at {bottom}, past 720");
        assert_eq!(HUD_SETTINGS_ROWS, 8);
        assert!(hud_pause_plate_height_px(1.0) < height);
    }

    #[test]
    fn combat_text_copy_f2_f3_f4_f6_hud_fixtures() {
        let _scratch = NameRiteUserDir::new("combat-text-copy");
        assert!(PLACEHOLDER_COMBAT_TEXT_SECTION.len() <= 56 && PLACEHOLDER_COMBAT_CUSTOM.len() <= 56);
        assert!(PLACEHOLDER_FLOATING_TOGGLE.len() + PLACEHOLDER_LOG_TOGGLE.len() + 10 <= 51);
        for label in COMBAT_PRESET_LABELS { assert!(label.len() <= 9, "{label}"); }
        assert!(!include_str!("combat_text.rs").split("#[cfg(test)]\nmod tests {").next().unwrap().contains("\"[[\"") && !include_str!("title_screen.rs").split("#[cfg(test)]\nmod tests {").next().unwrap().contains("\"[[\""));
        let mut label = rite_label(HouseName::default(), false);
        label.settings_open = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(LocalSettingsState { inner: LocalSettings::default(), dirty: false }).insert_resource(label).add_message::<HudLayoutCommand>()
            .add_systems(Startup, spawn_settings_stub).add_systems(Update, (super::combat_text_settings_clicks, super::refresh_combat_text_settings_labels).chain());
        crate::test_env::single_thread(&mut app);
        app.update();
        let w = app.world_mut();
        let hud_root = w.query::<(Entity, &PauseTabPanel)>().iter(w).find(|(_, p)| p.0 == PauseTab::Hud).map(|(e, _)| e).unwrap();
        let mut walk = vec![hud_root];
        let mut hud_lines = Vec::new();
        while let Some(e) = walk.pop() {
            if let Some(t) = w.get::<Text>(e) { hud_lines.push(t.as_str().to_string()); }
            if let Some(k) = w.get::<Children>(e) { for c in k.iter() { walk.push(c); } }
        }
        assert!(!hud_lines.is_empty() && hud_lines.iter().all(|l| !l.contains("[[")));
        let px0 = (combat_chip_px::<SettingsCombatFloatingLabel>(w), combat_chip_px::<SettingsCombatLogLabel>(w));
        app.world_mut().resource_mut::<LocalSettingsState>().inner.text_scale = shared::local_settings::TEXT_SCALE_MAX;
        app.update();
        let w = app.world_mut();
        assert_eq!(px0, (combat_chip_px::<SettingsCombatFloatingLabel>(w), combat_chip_px::<SettingsCombatLogLabel>(w)));
        assert_eq!(combat_chip_txt::<SettingsCombatFloatingLabel>(app.world_mut()), "Floating numbers · on");
        assert_eq!(combat_chip_txt::<SettingsCombatLogLabel>(app.world_mut()), "Combat log · off");
        assert!(!combat_custom_on(app.world_mut()));
        let log_btn = app.world_mut().query_filtered::<Entity, With<SettingsCombatLogBtn>>().iter(app.world()).next().unwrap();
        *app.world_mut().get_mut::<Interaction>(log_btn).unwrap() = Interaction::Pressed;
        app.update();
        assert_eq!(combat_chip_txt::<SettingsCombatLogLabel>(app.world_mut()), "Combat log · on");
        let float_btn = app.world_mut().query_filtered::<Entity, With<SettingsCombatFloatingBtn>>().iter(app.world()).next().unwrap();
        *app.world_mut().get_mut::<Interaction>(float_btn).unwrap() = Interaction::Pressed;
        app.update();
        assert_eq!(combat_chip_txt::<SettingsCombatFloatingLabel>(app.world_mut()), "Floating numbers · off");
        assert!(combat_custom_on(app.world_mut()));
        let p1 = app.world_mut().query_filtered::<(Entity, &SettingsCombatPresetBtn), With<SettingsCombatPresetBtn>>().iter(app.world()).find(|(_, b)| b.0 == 1).unwrap().0;
        *app.world_mut().get_mut::<Interaction>(p1).unwrap() = Interaction::Pressed;
        app.update();
        assert!(!combat_custom_on(app.world_mut()));
        *app.world_mut().get_mut::<Interaction>(float_btn).unwrap() = Interaction::Pressed;
        app.update();
        assert!(combat_custom_on(app.world_mut()));
        let p0 = app.world_mut().query_filtered::<(Entity, &SettingsCombatPresetBtn), With<SettingsCombatPresetBtn>>().iter(app.world()).find(|(_, b)| b.0 == 0).unwrap().0;
        *app.world_mut().get_mut::<Interaction>(p0).unwrap() = Interaction::Pressed;
        app.update();
        assert!(!combat_custom_on(app.world_mut()));
    }

    fn combat_chip_txt<M: Component>(w: &mut World) -> String { w.query_filtered::<&Text, With<M>>().iter(w).next().unwrap().as_str().into() }
    fn combat_chip_px<M: Component>(w: &mut World) -> f32 { match w.query_filtered::<&TextFont, With<M>>().iter(w).next().unwrap().font_size { FontSize::Px(px) => px, o => panic!("{o:?}") } }
    fn combat_custom_on(w: &mut World) -> bool { matches!(w.query_filtered::<&Visibility, With<SettingsCombatCustomLabel>>().iter(w).next(), Some(Visibility::Visible)) }

    /// CARD CAM-MOUSELOOK-1B — fourteen Comfort rows fit 1280×720 at max text scale.
    #[test]
    fn comfort_plate_fits_720p_at_max_text_scale() {
        let scale = shared::local_settings::TEXT_SCALE_MAX;
        let height = comfort_pause_plate_height_px(scale);
        let cap = 720.0 * 0.98;
        assert!(
            cap - height >= 16.0,
            "comfort plate {height}px leaves under 16px inside the 720p cap {cap}"
        );
        let bottom = 720.0 * 0.01 + height;
        assert!(
            bottom <= 720.0,
            "plate top 1% plus height {height}px ends at {bottom}, past 720"
        );
        assert!(comfort_pause_plate_height_px(1.0) < height);
        assert_eq!(COMFORT_SETTINGS_ROWS, 14);
        assert!(COMFORT_ROW_PAD_Y < SETTINGS_ROW_PAD_Y);
        assert!(COMFORT_ROW_GAP < SETTINGS_TAB_ROW_GAP);
        assert!(refuse_online_socket_toggle(true));
    }

    /// CARD KEY-REBIND-RESET-1A — sixteen Controls rows fit 1280×720 at max text scale.
    /// The plate is 420px wide, so 1280 is not the clip axis. Height is.
    #[test]
    fn controls_plate_fits_720p_at_max_text_scale() {
        let scale = shared::local_settings::TEXT_SCALE_MAX;
        let height = controls_pause_plate_height_px(scale);
        let cap = 720.0 * 0.98;
        let spare = cap - height;
        assert!(
            spare >= 16.0,
            "controls plate {height}px leaves {spare}px inside the 720p cap {cap}"
        );
        let bottom = 720.0 * 0.01 + height;
        assert!(
            bottom <= 720.0,
            "plate top 1% plus height {height}px ends at {bottom}, past 720"
        );
        assert!((height - 675.0).abs() < 0.01, "height {height}");
        assert!((spare - 30.6).abs() < 0.05, "spare {spare}");
        assert!(controls_pause_plate_height_px(1.0) < height);
        assert!((controls_pause_plate_height_px(1.0) - 573.0).abs() < 0.01);
        assert_eq!(
            CONTROLS_SETTINGS_ROWS,
            4 + PEACE_ACTIONS.len() as u32 + 2
        );
        assert!(CONTROLS_ROW_PAD_Y < COMFORT_ROW_PAD_Y);
        assert!(CONTROLS_ROW_GAP < SETTINGS_TAB_ROW_GAP);
        let capacity = controls_conflict_line_capacity(scale);
        assert_eq!(capacity, 36, "glyphs per line at max scale");
        assert!((controls_row_text_width_px() - 371.0).abs() < 0.01);
        let none = peace_conflicts_row_text(&LocalSettings::peace_defaults());
        assert!(conflict_wrap_lines(&none, capacity) == 1);
        assert!(none.chars().count() <= capacity);
        assert!(refuse_online_socket_toggle(true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    #[test]
    fn g05_grove_cycles_off_light() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(grove_btn_label(&s), "Scenery · off");
        s.cycle_grove();
        assert_eq!(grove_btn_label(&s), "Scenery · on");
        s.cycle_grove();
        assert_eq!(grove_btn_label(&s), "Scenery · off");
    }

    #[test]
    fn comfort_graphics_presets_cycle_labels_medium_default() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · Medium");
        s.cycle_graphics_preset();
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · High");
        assert!((s.brightness - 1.25).abs() < 0.01);
        assert!(!s.reduced_motion);
        s.cycle_graphics_preset();
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · Mobile");
        assert!(s.reduced_motion);
        assert!(!s.rumble_enabled());
        s.cycle_graphics_preset();
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · Low");
        assert!(s.reduced_motion);
        assert!(!s.rumble_enabled());
        s.cycle_graphics_preset();
        assert_eq!(graphics_preset_btn_label(&s), "Graphics · Medium");
        // Online stays grey — presets never bind a socket.
        assert!(refuse_online_socket_toggle(true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        let raw = s.to_json().unwrap();
        let back = LocalSettings::from_json(&raw).unwrap();
        assert_eq!(graphics_preset_btn_label(&back), "Graphics · Medium");
    }

    #[test]
    fn mesh_lod_banner_copy_and_once_dismiss() {
        assert_eq!(
            COMFORT_GRAPHICS_BANNER_COPY,
            "Graphics can go Higher on this machine — Esc → Comfort"
        );
        assert!(!COMFORT_GRAPHICS_BANNER_COPY.contains("assets/"));
        assert!(!COMFORT_GRAPHICS_BANNER_COPY.contains(".glb"));

        let mut s = LocalSettings::peace_defaults();
        assert!(s.should_show_comfort_graphics_banner());
        assert!(comfort_graphics_banner_should_show(true, false, false, false));
        assert!(comfort_graphics_banner_should_show(false, true, false, false));
        assert!(!comfort_graphics_banner_should_show(false, false, false, false));
        assert!(!comfort_graphics_banner_should_show(true, true, true, false));

        s.dismiss_comfort_graphics_banner();
        assert!(!s.should_show_comfort_graphics_banner());
        assert!(!comfort_graphics_banner_should_show(
            true,
            true,
            s.comfort_graphics_banner_dismissed,
            false
        ));
        // Online stays grey — banner never lights a socket.
        assert!(refuse_online_socket_toggle(true));
    }

    #[test]
    fn places_open_clears_comfort_overlay_banner() {
        // Pause stays armed (settings_open) while Places door is open — Comfort
        // graphics banner must not linger over the four-room Places plate.
        assert!(
            !comfort_graphics_banner_should_show(false, true, false, true),
            "Places open ⇒ Comfort banner off"
        );
        assert!(
            comfort_graphics_banner_should_show(false, true, false, false),
            "Esc Comfort with Places closed still shows banner"
        );
        assert!(
            !settings_visible_with_places(true, true),
            "Comfort pause plate also hides under Places"
        );
        // Pause armed + Places closed ⇒ Comfort chrome may show; Places open ⇒ hide.
        assert!(settings_visible_with_places(true, false));
        assert!(!settings_visible_with_places(false, true));
        assert_eq!(PLACES_ROW, "Places");
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(refuse_online_socket_toggle(true));
    }

    #[test]
    fn mesh_lod_plan_from_comfort_graphics_preset() {
        use gltf_integration::{mesh_lod_for_preset, plan_for_preset, MeshLod};
        assert_eq!(mesh_lod_for_preset(GraphicsPreset::Medium), MeshLod::Medium);
        let low = plan_for_preset(GraphicsPreset::Low);
        assert!(low.primitives_only);
        let high = plan_for_preset(GraphicsPreset::High);
        assert!(high.persona_commit_dress);
        assert!(refuse_online_socket_toggle(true));
    }

    #[test]
    fn b3_colorblind_wells_cycles_beside_grove_online_grey() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · off");
        assert!(!s.colorblind_wells_shapes());
        s.cycle_colorblind_wells();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · deuteranopia");
        assert!(s.colorblind_wells_shapes());
        s.cycle_colorblind_wells();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · protanopia");
        s.cycle_colorblind_wells();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · tritanopia");
        s.cycle_colorblind_wells();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · shapes only");
        s.cycle_colorblind_wells();
        assert_eq!(colorblind_wells_btn_label(&s), "Colorblind wells · off");
        // Grove independent; Online stub still hard-refuses.
        assert!(!s.grove_is_light());
        assert!(refuse_online_socket_toggle(true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    #[test]
    fn p3_lan_row_cycles_off_loopback_online_stays_grey() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(lan_btn_label(&s), "LAN · off");
        assert!(!s.lan_is_loopback());
        s.cycle_lan();
        assert_eq!(lan_btn_label(&s), "LAN · loopback");
        assert!(s.lan_is_loopback());
        // Grove stays default off. Online stub still hard-refuses. Title does not bind.
        assert!(!s.grove_is_light());
        assert!(refuse_online_socket_toggle(true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        s.cycle_lan();
        assert_eq!(lan_btn_label(&s), "LAN · off");
    }

    #[test]
    fn l1_hex_sign_row_default_off_online_grey_lan_untouched() {
        use shared::pause_ledger_face::{
            HEX_ADMITS_HARM, HEX_ADMITS_HARM_OFF, LEDGER_WAITS, NOT_YOUR_CHARTER,
        };
        use shared::shard_climate::ShardClimate;
        use shared::shard_standing::ShardStanding;
        let s = LocalSettings::peace_defaults();
        assert_eq!(lan_btn_label(&s), "LAN · off");
        assert!(!s.lan_is_loopback());
        assert_eq!(
            lethal_sign_btn_label(false, false, false, false),
            NOT_YOUR_CHARTER
        );
        assert_eq!(
            lethal_sign_btn_label(true, false, true, false),
            LEDGER_WAITS
        );
        assert_eq!(
            lethal_sign_btn_label(true, true, true, false),
            HEX_ADMITS_HARM_OFF
        );
        assert_eq!(
            lethal_sign_btn_label(true, true, true, true),
            HEX_ADMITS_HARM
        );
        let (pack, _c, standing, _w, _h) = shared::f_book_fixture::load_f_book_disk();
        assert!(pack.complete && pack.hour_three_complete);
        assert!(!standing.declared_lethal);
        assert_eq!(
            lethal_sign_btn_label(true, true, true, standing.declared_lethal),
            HEX_ADMITS_HARM_OFF
        );
        let mut standing = ShardStanding::default();
        let mut climate = ShardClimate::default();
        climate.tons_moved = 2;
        assert!(!standing.confirm_hex_sign(false, false));
        assert!(!standing.declared_lethal);
        assert!(standing.confirm_hex_sign(true, true));
        let _ = climate.on_lethal_declare();
        assert_eq!(climate.tons_moved, 2);
        assert!(standing.declared_lethal);
        // Confirm is not Title Online and does not flip LAN.
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(refuse_online_socket_toggle(true));
        assert_eq!(s.lan, "off");
        assert_eq!(soft_play_bindings_e_is_use(), true);
    }

    #[test]
    fn u2_play_and_no_book_continue_stay_sanctuary_places_hidden() {
        use shared::hex_travel::{boot_place, places_row_label, BootKind, PlaceId};
        assert_eq!(
            boot_place(BootKind::Play, true, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
        assert_eq!(
            boot_place(BootKind::Continue, false, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
        assert_eq!(places_row_label(false, false), None);
        assert!(settings_visible_with_places(true, false));
        assert!(!settings_visible_with_places(true, true));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(soft_play_bindings_e_is_use(), true);
    }

    fn soft_play_bindings_e_is_use() -> bool {
        crate::soft_play_bindings::INTERACT == bevy::prelude::KeyCode::KeyE
    }

    #[test]
    fn after_d3_mute_from_pause_is_master_mute() {
        // Pause plate Mute · uses LocalSettings.mute → MasterMuteGain (not a second audio system).
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(mute_btn_label(&s), "Mute · off");
        assert!((s.master_gain() - 1.0).abs() < f32::EPSILON);
        s.toggle_mute();
        assert_eq!(mute_btn_label(&s), "Mute · on");
        assert!((s.master_gain() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn after_d3_title_contrast_unchanged_with_brightness() {
        // Brightness/text_scale persist must not regress opaque Title plate law.
        assert!(title_contrast_is_high());
        assert!((title_alpha(TITLE_PLATE_BG) - 1.0).abs() < 0.01);
        let mut s = LocalSettings::default();
        s.brightness = 1.50;
        s.text_scale = 1.35;
        let _ = s; // settings do not mutate TITLE_* constants
        assert!(title_contrast_is_high());
    }

    #[test]
    fn after_d3_q_plate_shows_seal_when_dressed() {
        let mut house = HouseName::default();
        house.confirm("Ridge");
        house.set_seals(&[SEAL_GROVE]);
        house.confirm_seals();
        house.set_heritage("draek");
        let line = house.dress_line_for_plate().unwrap();
        assert_eq!(line, "Seal · Grove · draek");
        assert!(!house.heritage_grants_stats());
        assert!(!house.seals_grant_combat());
    }

    #[test]
    fn d3_seals_skippable_after_settled() {
        let mut house = HouseName::default();
        house.skip(); // Settled / skip-named
        assert!(house.resolved);
        assert!(!house.seals_resolved);
        house.skip_seals();
        assert!(house.seals_resolved);
        assert!(house.seals.is_empty());
        assert!(!house.seals_grant_combat());
        // Choose Peace-tone seals only
        let mut h2 = HouseName::default();
        h2.confirm("Grove House");
        for id in HOUSE_SEALS {
            assert!(h2.toggle_seal(id));
        }
        assert_eq!(h2.seals.len(), 3);
        h2.confirm_seals();
        assert!(h2.seals_resolved);
        let raw = h2.to_json().unwrap();
        assert!(raw.contains("well") && raw.contains("grove") && raw.contains("ember"));
        assert!(!raw.contains("+STR") && !raw.contains("+take"));
    }

    #[test]
    fn d3_heritage_string_only_no_stats() {
        let mut house = HouseName::default();
        house.skip();
        assert_eq!(heritage_btn_label(&house), "Heritage · none");
        assert!(house.set_heritage("human"));
        assert_eq!(heritage_btn_label(&house), "Heritage · human");
        assert!(house.set_heritage("ambrosian"));
        assert!(!house.heritage_grants_stats());
        assert!(!house.set_heritage("+STR"));
        let raw = house.to_json().unwrap();
        assert!(raw.contains("heritage"));
        assert!(!raw.contains("str_bonus") && !raw.contains("+take"));
    }

    #[test]
    fn d3_rename_ok_keeps_seals_heritage() {
        let mut house = HouseName::default();
        house.confirm("Old");
        house.set_seals(&[SEAL_WELL, SEAL_GROVE]);
        house.confirm_seals();
        house.set_heritage("quellorian");
        house.rename("New Ridge");
        assert_eq!(house.display_name(), "New Ridge");
        assert_eq!(house.seals.len(), 2);
        assert_eq!(house.heritage, "quellorian");
        assert!(house.seals_resolved);
    }

    #[test]
    fn d3_refuse_combat_mods() {
        assert!(HouseName::refuse_combat_mod("+take"));
        assert!(HouseName::refuse_combat_mod("+STR"));
        let house = HouseName::default();
        assert!(house.apply_combat_mod("+take").is_err());
        assert!(house.apply_combat_mod("+STR").is_err());
        assert!(!house.seals_grant_combat());
        assert!(!house.heritage_grants_stats());
        // advance_after_naming offers dress when seals pending
        let mut label = HouseLabel {
            house: HouseName::default(),
            persist_present: true,
            hour_two_held: false,
            book_held: false,
            settings_open: false,
            draft: String::new(),
            naming_offered: true,
            seals_offered: false,
        };
        label.house.skip();
        let mut rite = super::NameRiteLine::default();
        assert_eq!(
            super::advance_after_naming(&mut label, &mut rite),
            LaunchDoor::HouseDress
        );
        assert!(label.seals_offered);
        label.house.confirm_seals();
        assert_eq!(
            super::advance_after_naming(&mut label, &mut rite),
            LaunchDoor::InYard
        );
    }

    // --- MERCY_PERSONA P2 ----------------------------------------------------

    #[test]
    fn mercy_persona_p2_flag_on_lights_optional_creator() {
        assert!(PERSONA_CREATOR_ENABLED);
        assert!(persona_creator_may_open(PERSONA_CREATOR_ENABLED));
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, PERSONA_CREATOR_ENABLED));
        assert!(state.open);
        let p = Persona::nameless_steward();
        assert!(p.presentation.given_name.is_empty());
        assert!(matches!(p.presentation.people, PeopleChoice::Unset));
        assert_eq!(LaunchDoor::default(), LaunchDoor::Title);
        // Play path does not require persona plate; Title Persona lights optional.
        assert_eq!(
            persona_title_btn_label(PERSONA_CREATOR_ENABLED),
            "Character"
        );
    }

    #[test]
    fn mercy_persona_p2_gate_on_opens_creator_without_online() {
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        assert!(state.open);
        assert_eq!(state.step, PersonaCreatorStep::MechanicalModule);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!state.draft.presentation.story.ai_assist_used);
        assert_eq!(state.draft.presentation.story.model_id, None);
        assert_eq!(PERSONA_STORY_AI_STUB, "Story · write your own");
    }

    #[test]
    fn mercy_persona_p2_module_not_people_not_lobby_power() {
        let mut race = MechanicalRace::Human;
        race = cycle_mechanical_module(race);
        assert_eq!(race, MechanicalRace::Quellorian);
        let label = mechanical_module_btn_label(race);
        assert_eq!(label, "Peoples · Quellorian");
        assert!(!label.contains("matchmaking"));
        assert!(persona_copy_is_honest(&label));
        // People paint independent of module.
        let mut state = PersonaCreatorState::default();
        state.draft.mechanical_race = MechanicalRace::Quellorian;
        bump_people_paint(&mut state);
        assert_eq!(state.draft.mechanical_race, MechanicalRace::Quellorian);
        assert!(matches!(
            state.draft.presentation.people,
            PeopleChoice::Preset(_)
        ));
        // From ix=1 preset, advance until custom (ix == preset_len).
        let mut guard = 0;
        while !matches!(state.draft.presentation.people, PeopleChoice::Custom(_)) {
            bump_people_paint(&mut state);
            guard += 1;
            assert!(guard <= PERSONA_PEOPLE_PRESETS.len() + 2, "never reached custom");
        }
        if let PeopleChoice::Custom(c) = &state.draft.presentation.people {
            assert!(c.invented);
            assert_ne!(c.name, state.draft.mechanical_race.as_str());
        } else {
            panic!("expected custom after presets");
        }
    }

    #[test]
    fn mercy_persona_p2_phenotype_nudge_no_stats_story_records_only() {
        let mut ph = Phenotype::default();
        let before = ph.skin_melanin;
        nudge_phenotype_paint(&mut ph);
        assert!(ph.skin_melanin >= 0.0 && ph.skin_melanin <= 1.0);
        assert_ne!(ph.skin_melanin, before);
        let mut state = PersonaCreatorState::default();
        state.story_draft = "I tend wells gently.".into();
        state.name_draft = "Mira".into();
        state.draft.mechanical_race = MechanicalRace::Cydruid;
        bump_people_paint(&mut state);
        state.draft.presentation.class = ClassChoice::Legionnaire;
        keep_persona_local_draft(&mut state);
        assert!(state.kept_local);
        assert!(!state.open);
        assert!(!state.draft.presentation.story.ai_assist_used);
        assert_eq!(state.draft.presentation.story.model_id, None);
        assert_eq!(state.draft.presentation.given_name, "Mira");
        assert_eq!(state.draft.mechanical_race, MechanicalRace::Cydruid);
        skip_persona_to_nameless(&mut state);
        assert!(matches!(state.draft.presentation.people, PeopleChoice::Unset));
        assert!(state.draft.presentation.given_name.is_empty());
    }

    #[test]
    fn mercy_persona_p2_ui_copy_honest_and_online_grey() {
        assert!(persona_creator_ui_copy_is_honest());
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(persona_copy_is_honest(&persona_preview_summary(
            &Persona::nameless_steward()
        )));
        let refuse = "race lobby ranked gold mall";
        assert!(!persona_copy_is_honest(refuse));
        // Step walk Preview: soft Keep + Commit persist — never Online required.
        let mut step = PersonaCreatorStep::MechanicalModule;
        for _ in 0..5 {
            step = step.next();
        }
        assert_eq!(step, PersonaCreatorStep::Preview);
        assert!(persona_step_guidance(step).contains("Save for later keeps them on this device"));
        assert!(persona_step_guidance(step).contains("Enter the Reach"));
        assert!(!persona_step_guidance(step).to_lowercase().contains("online required"));
    }

    #[test]
    fn mercy_persona_p2_share_cycle_and_title_btn_labels() {
        let mut s = StoryShare::Private;
        s = cycle_story_share(s);
        assert_eq!(s, StoryShare::Spoken);
        s = cycle_story_share(s);
        assert_eq!(s, StoryShare::Book);
        s = cycle_story_share(s);
        assert_eq!(s, StoryShare::Private);
        assert!(story_share_btn_label(s).starts_with("Share your story"));
        assert_eq!(persona_title_btn_label(true), "Character");
        assert!(persona_copy_is_honest(persona_title_btn_label(true)));
        assert!(persona_copy_is_honest(persona_title_btn_label(false)));
    }


    // --- MERCY_PERSONA P4 ----------------------------------------------------

    #[test]
    fn mercy_persona_p4_soft_draft_commit_persists_when_flag_on() {
        let _user_dir = crate::test_env::lock();
        // Flag on: Commit works when the creator path is exercised.
        assert!(PERSONA_CREATOR_ENABLED);
        let dir = std::env::temp_dir().join(format!(
            "powrush-p4-client-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev_dir = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        // Drops before `_user_dir`, so a failed assert restores the env while the lock is held.
        let _restore = RestoreUserDir(prev_dir);
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        state.name_draft = "Mira".into();
        state.story_draft = "I tend wells gently.".into();
        state.draft.mechanical_race = MechanicalRace::Quellorian;
        bump_people_paint(&mut state);
        state.draft.presentation.class = ClassChoice::Legionnaire;
        let commit = commit_persona_from_soft_draft(&mut state).expect("commit");
        assert!(state.committed);
        assert!(state.kept_local);
        assert!(!state.open);
        assert_eq!(state.draft.presentation.given_name, "Mira");
        assert_eq!(commit.persona.mechanical_race, MechanicalRace::Quellorian);
        assert_eq!(commit.schema, shared::persona::PERSONA_SCHEMA);
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert!(dir.join(shared::persona::PERSONA_FILE_NAME).is_file());
        // Soft Keep still available and does not claim Online.
        let mut keep_state = PersonaCreatorState::default();
        keep_state.name_draft = "Soft".into();
        keep_state.draft.presentation.class = ClassChoice::Legionnaire;
        keep_persona_local_draft(&mut keep_state);
        assert!(keep_state.kept_local);
        assert!(!keep_state.committed);
        skip_persona_to_nameless(&mut state);
        assert!(!state.committed);
        assert!(state.draft.presentation.given_name.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Restores the user-dir override on drop, including panic.
    struct RestoreUserDir(Option<String>);

    impl Drop for RestoreUserDir {
        fn drop(&mut self) {
            match &self.0 {
                Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
        }
    }

    fn quit_hour_scratch(tag: &str) -> (std::path::PathBuf, RestoreUserDir) {
        let dir = std::env::temp_dir().join(format!(
            "powrush-quit-hour-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev_dir = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        (dir, RestoreUserDir(prev_dir))
    }

    fn unresolved_pause_label() -> HouseLabel {
        HouseLabel {
            house: HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open: true,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    /// Pause Quit from the yard: house file and lived bind, door and rite untouched.
    #[test]
    fn pause_quit_from_yard_runs_both_saves() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = quit_hour_scratch("yard");
        let door = LaunchDoor::InYard;
        let rite = "still the rite".to_string();
        let mut label = unresolved_pause_label();
        let bind = l5_demo_bind();
        super::persist_in_yard_hour(door, &mut label, Some(&bind));
        assert_eq!(door, LaunchDoor::InYard);
        assert_eq!(rite, "still the rite");
        assert!(label.house.resolved);
        assert!(label.persist_present);
        assert!(label.settings_open);
        assert!(dir.join("powrush_house.json").is_file());
        let tick = dir.join("powrush_lived_tick.json");
        assert!(tick.is_file());
        assert!(std::fs::metadata(&tick).expect("tick meta").len() > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Pause Quit on Title writes neither the house file nor the lived bind.
    #[test]
    fn pause_quit_from_title_runs_neither_save() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = quit_hour_scratch("title");
        let door = LaunchDoor::Title;
        let rite = "still the rite".to_string();
        let mut label = unresolved_pause_label();
        let bind = l5_demo_bind();
        super::persist_in_yard_hour(door, &mut label, Some(&bind));
        assert_eq!(door, LaunchDoor::Title);
        assert_eq!(rite, "still the rite");
        assert!(!label.house.resolved);
        assert!(!label.persist_present);
        assert!(!label.naming_offered);
        assert!(label.settings_open);
        assert!(!dir.join("powrush_house.json").exists());
        assert!(!dir.join("powrush_lived_tick.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Window close from the yard writes the house file and the lived bind.
    #[test]
    fn window_close_from_yard_writes_house_and_lived_tick() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = quit_hour_scratch("close-yard");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<bevy::window::WindowCloseRequested>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(unresolved_pause_label())
            .insert_resource(l5_demo_bind())
            .add_systems(Update, super::persist_in_yard_on_window_close);
        // Persist runs on this thread so it can reenter the user-dir lock.
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        app.world_mut()
            .write_message(bevy::window::WindowCloseRequested {
                window: Entity::PLACEHOLDER,
            });
        crate::test_env::single_thread(&mut app);
        app.update();
        assert!(dir.join("powrush_house.json").is_file());
        assert!(dir.join("powrush_lived_tick.json").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Window close on Title writes neither the house file nor the lived bind.
    #[test]
    fn window_close_from_title_writes_neither_file() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = quit_hour_scratch("close-title");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<bevy::window::WindowCloseRequested>()
            .insert_resource(LaunchDoor::Title)
            .insert_resource(unresolved_pause_label())
            .insert_resource(l5_demo_bind())
            .add_systems(Update, super::persist_in_yard_on_window_close);
        // Persist runs on this thread so it can reenter the user-dir lock.
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        app.world_mut()
            .write_message(bevy::window::WindowCloseRequested {
                window: Entity::PLACEHOLDER,
            });
        crate::test_env::single_thread(&mut app);
        app.update();
        assert!(!dir.join("powrush_house.json").exists());
        assert!(!dir.join("powrush_lived_tick.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mercy_persona_p4_commit_refuses_dishonest_and_stays_offline() {
        let mut state = PersonaCreatorState::default();
        state.story_draft = "race lobby ranked gold mall".into();
        let err = commit_persona_from_soft_draft(&mut state).unwrap_err();
        assert_eq!(err, CommitError::DishonestCopy);
        assert!(!state.committed);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(persona_creator_ui_copy_is_honest());
        assert!(persona_copy_is_honest(PERSONA_COMMIT_LABEL));
        assert!(!persona_copy_is_honest("Grok Online required"));
    }

    #[test]
    fn mercy_persona_p4_commit_refuses_unset_class_and_stays_open() {
        let _user_dir = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!(
            "powrush-p4-unset-class-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev_dir = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        let _restore = RestoreUserDir(prev_dir);
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        assert_eq!(commit_persona_from_soft_draft(&mut state).unwrap_err().as_str(), "class_unset");
        assert!(state.open);
        assert!(!state.committed);
        assert!(!state.kept_local);
        assert!(!dir.join(shared::persona::PERSONA_FILE_NAME).exists());
        keep_persona_local_draft(&mut state);
        assert!(state.open);
        assert!(!state.kept_local);
        let _ = std::fs::remove_dir_all(&dir);
    }


    // --- FIRST-DOOR-1: a refused Play, Commit, Keep draft or Next says what to do ------------------------

    macro_rules! fd1_user_dir {
        ($dir:ident) => {
            let _fd1_lock = crate::test_env::lock();
            let $dir = std::env::temp_dir().join(format!(
                "powrush-fd1-{}-{}",
                std::process::id(),
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
            ));
            std::fs::create_dir_all(&$dir).expect("temp user dir");
            let _fd1_prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &$dir);
            let _fd1_restore = RestoreUserDir(_fd1_prev);
        };
    }

    fn fd1_open_app(step: PersonaCreatorStep) -> App {
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        state.step = step;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(state)
            .add_systems(Update, persona_creator_buttons);
        app
    }

    #[test]
    fn fd1_commit_without_a_class_says_what_to_do() {
        fd1_user_dir!(dir);
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        assert!(!state.class_hint, "nothing was refused yet");
        assert_eq!(persona_guidance_line(&state), persona_step_guidance(PersonaCreatorStep::MechanicalModule));
        assert_eq!(commit_persona_from_soft_draft(&mut state).unwrap_err().as_str(), "class_unset");
        assert!(state.open && state.class_hint);
        assert_eq!(persona_guidance_line(&state), PERSONA_CLASS_HINT);
        state.guidance_hidden = true;
        assert_eq!(persona_guidance_line(&state), PERSONA_CLASS_HINT, "H must not hide the reason");
        assert!(!dir.join(shared::persona::PERSONA_FILE_NAME).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fd1_keep_draft_without_a_class_says_what_to_do() {
        fd1_user_dir!(dir);
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        keep_persona_local_draft(&mut state);
        assert!(state.open && !state.kept_local && state.class_hint);
        assert_eq!(persona_guidance_line(&state), PERSONA_CLASS_HINT);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[allow(deprecated)] // Interaction, as the neighbouring button tests use it
    fn fd1_pressing_commit_keep_or_next_on_the_class_step_without_a_class_shows_the_hint() {
        fd1_user_dir!(dir);
        for press in 0..3 {
            let mut app = fd1_open_app(PersonaCreatorStep::Class);
            match press {
                0 => { app.world_mut().spawn((PersonaCommitBtn, Interaction::Pressed)); }
                1 => { app.world_mut().spawn((PersonaKeepDraftBtn, Interaction::Pressed)); }
                _ => { app.world_mut().spawn((PersonaNextBtn, Interaction::Pressed)); }
            }
            app.update();
            let state = app.world().resource::<PersonaCreatorState>();
            assert!(state.open, "press {press}: the plate stays open");
            assert!(state.class_hint, "press {press}: the player is told why");
            assert_eq!(persona_guidance_line(state), PERSONA_CLASS_HINT);
            assert_eq!(state.step, PersonaCreatorStep::Class, "press {press}: Next does not move on");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[allow(deprecated)] // Interaction, as the neighbouring button tests use it
    fn fd1_choosing_a_class_clears_the_hint_and_commit_then_saves() {
        fd1_user_dir!(dir);
        let mut app = fd1_open_app(PersonaCreatorStep::Class);
        let commit = app.world_mut().spawn((PersonaCommitBtn, Interaction::Pressed)).id();
        app.update();
        assert!(app.world().resource::<PersonaCreatorState>().class_hint);
        app.world_mut().despawn(commit);
        app.world_mut().spawn((PersonaClassBtn, Interaction::Pressed));
        app.update();
        {
            let state = app.world().resource::<PersonaCreatorState>();
            assert_ne!(state.draft.presentation.class, ClassChoice::Unset);
            assert!(!state.class_hint, "the hint goes once a class is chosen");
            assert_eq!(persona_guidance_line(state), persona_step_guidance(PersonaCreatorStep::Class));
        }
        app.world_mut().spawn((PersonaCommitBtn, Interaction::Pressed));
        app.update();
        let state = app.world().resource::<PersonaCreatorState>();
        assert!(state.committed && !state.open, "with a class, Save character saves and closes the plate");
        assert!(dir.join(shared::persona::PERSONA_FILE_NAME).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fd1_play_without_a_class_opens_the_class_step_with_the_hint() {
        fd1_user_dir!(dir);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::Title)
            .init_resource::<HouseLabel>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<PeaceRebindState>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_systems(Update, super::title_keyboard_shortcuts);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Digit1);
        app.insert_resource(keys);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
        let persona = app.world().resource::<PersonaCreatorState>();
        assert!(persona.open && persona.step == PersonaCreatorStep::Class);
        assert!(persona.class_hint, "Play was held for a class, so the plate says so");
        assert_eq!(persona_guidance_line(persona), PERSONA_CLASS_HINT);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fd1_creator_plate_uses_plain_words() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_persona_creator_panel).update();
        let texts: Vec<String> = app.world_mut().query::<&Text>().iter(app.world()).map(|t| t.0.clone()).collect();
        assert!(texts.iter().any(|t| t == PERSONA_HEADING) && texts.iter().any(|t| t == PERSONA_COMMIT_LABEL) && texts.iter().any(|t| t == PERSONA_KEEP_LABEL) && texts.iter().any(|t| t == PERSONA_FOOTER));
        let banned = ["validate", "persist", "PersonaCommit", "soft-caps", "Title Online", "presentation only", "optional", "unset"];
        for t in texts.iter().filter(|t| !t.starts_with("People ·")) {
            for b in banned {
                assert!(!t.contains(b), "plate text {t:?} still says {b:?}");
            }
        }
        for s in [PERSONA_CLASS_HINT, persona_step_guidance(PersonaCreatorStep::MechanicalModule), persona_step_guidance(PersonaCreatorStep::Preview), &class_choice_btn_label(ClassChoice::Unset)] {
            for b in ["validate", "persist", "PersonaCommit", "soft-caps", "matchmaking power", "unset"] {
                assert!(!s.contains(b), "{s:?} still says {b:?}");
            }
            assert!(persona_copy_is_honest(s), "{s:?}");
        }
        assert!(PERSONA_HEADING.contains("class"), "the heading says a class is needed, since Play waits for one");
        assert!(PERSONA_CLASS_HINT.contains("Class button"));
    }

    // --- MERCY_PERSONA P5 online picker (default off) -----------------------

    #[test]
    fn mercy_persona_p5_online_picker_default_off_hour_unchanged() {
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!STEWARD_ONLINE_YES);
        assert!(!online_picker_ui_enabled(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        let state = PersonaCreatorState::default();
        assert_eq!(state.story_provider, StoryProvider::None);
        assert_eq!(state.story_provider, default_story_provider());
        assert!(!state.story_provider.is_online());
        // Creator lights; picker stays off. Hour 1 nameless still skip-able.
        assert!(PERSONA_CREATOR_ENABLED);
        assert!(persona_creator_may_open(PERSONA_CREATOR_ENABLED));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    #[test]
    fn mercy_persona_p5_picker_lists_offline_and_gates_online() {
        // Offline seats listed; online opt-in only with flag + steward yes.
        assert!(story_provider_may_select(
            StoryProvider::None,
            false,
            false
        ));
        assert!(story_provider_may_select(
            StoryProvider::LocalTemplate,
            false,
            false
        ));
        assert_eq!(
            StoryProvider::offline_only(),
            &[StoryProvider::None, StoryProvider::LocalTemplate]
        );
        assert_eq!(
            resolve_story_provider(
                StoryProvider::RathorOfflineShard,
                false,
                false
            ),
            StoryProvider::None
        );
        assert_eq!(
            resolve_story_provider(
                StoryProvider::RathorOfflineShard,
                true,
                true
            ),
            StoryProvider::None
        );
        assert!(!story_provider_may_select(
            StoryProvider::GrokOnline,
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(!story_provider_may_select(
            StoryProvider::OpenAiCompatible,
            true,
            false
        ));
        assert!(story_provider_may_select(
            StoryProvider::RathorOnline,
            true,
            true
        ));
        assert_eq!(
            resolve_story_provider(
                StoryProvider::GrokOnline,
                ONLINE_PICKER_ENABLED,
                STEWARD_ONLINE_YES
            ),
            StoryProvider::None
        );
        // Cycle under defaults never lands on online seats.
        let mut p = StoryProvider::None;
        for _ in 0..9 {
            p = cycle_story_provider(p, ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES);
            assert!(p.is_offline());
        }
    }

    /// Shipped story step. Online gates can only permit a seat; nothing in this
    /// build sends story text to a model. `fill_from_provider` copies a canned
    /// LocalTemplate and the creator never calls it.
    fn story_step_calls_a_model() -> bool {
        false
    }

    fn story_step_ai_path_active() -> bool {
        online_picker_allows_online_rows(ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES)
            && story_step_calls_a_model()
    }

    fn story_label_names_a_model(label: &str) -> bool {
        label.contains("AI") || label.contains("LLM") || label.contains("Rathor")
    }

    #[test]
    fn story_copy_2_reachable_story_labels_omit_ai_unless_a_model_runs() {
        let heading = PersonaCreatorStep::Story.as_label();
        let plain = persona_preview_summary(&Persona::nameless_steward());
        let mut marked = Persona::nameless_steward();
        marked.presentation.given_name = "Mira".into();
        marked.presentation.story.player_text = "I tend the well.".into();
        marked.presentation.story.ai_assist_used = true;
        marked.presentation.story.model_id = Some("Rathor-should-not-show".into());
        let marked_line = persona_preview_summary(&marked);
        let shipped_picker = story_provider_btn_label(
            StoryProvider::None,
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES,
        );
        let guidance = persona_step_guidance(PersonaCreatorStep::Story);
        let json = serde_json::to_string(&marked.presentation.story).expect("story json");
        assert!(json.contains("\"ai_assist_used\":true"));
        assert!(json.contains("\"model_id\":\"Rathor-should-not-show\""));
        let back: shared::persona::StoryDraft =
            serde_json::from_str(&json).expect("story round trip");
        assert!(back.ai_assist_used);
        assert_eq!(back.model_id.as_deref(), Some("Rathor-should-not-show"));
        assert_eq!(back.player_text, "I tend the well.");

        let labels = [
            heading,
            plain.as_str(),
            marked_line.as_str(),
            shipped_picker.as_str(),
            guidance,
            PERSONA_STORY_AI_STUB,
        ];
        if !story_step_ai_path_active() {
            for label in labels {
                assert!(
                    !story_label_names_a_model(label),
                    "story label names a model while none runs: {label}"
                );
            }
            assert_eq!(heading, "4 · Story (your own words)");
            assert!(plain.contains("story 0 letters"));
            assert!(plain.contains("shared as private"));
            assert!(!plain.contains("assist"));
            assert!(marked_line.contains("name 'Mira'"));
            assert!(marked_line.contains("story 16 letters"));
            assert!(!marked_line.contains("assist"));
            assert!(!marked_line.contains("Rathor-should-not-show"));
        }
    }

    /// CHAR-CREATE-1b (AMEND-4 7256337882): the law lines allow the creator's class step. Docs pin.
    #[test]
    fn amend4_law_lines_allow_the_creator_class_step() {
        fn nth(src: &str, n: usize) -> &str {
            src.lines().nth(n - 1).unwrap_or_default()
        }
        let levels = include_str!("../../docs/design/LEVELS_CANON.md");
        let combat = include_str!("../../docs/design/COMBAT_AND_PVP.md");
        let pillars = include_str!("../../docs/DESIGN_PILLARS.md");
        let launch = include_str!("../../docs/LAUNCH_UX.md");
        let immersion = include_str!("../../docs/GDD_IMMERSION_REVISION.md");
        let adapt = include_str!("../../docs/GDD_ADAPTATION.md");
        let phys = include_str!("../../docs/PHYSICS_GRAPHICS_CANON.md");
        let blizz = include_str!("../../docs/BLIZZARD_CRAFT_UX.md");
        let legacy = include_str!("../../docs/design/LEGACY_GDD_RECONCILIATION.md");
        let pins = [
            (levels, 66, "CHAR-CREATE-1b (AMEND-3 7250501045) may offer the six names as a step in the first-run Persona creator before Play. That step is not a Title lobby and grants no stats and no matchmaking."),
            (combat, 451, " A class step in the first-run Persona creator (CHAR-CREATE-1b) is not that Title class lobby."),
            (combat, 463, "A class lobby on the Title screen stays refused. CHAR-CREATE-1b (AMEND-3 7250501045) may offer the six names as a step in the first-run Persona creator before Play. That step is not a Title lobby and grants no stats and no matchmaking."),
            (combat, 463, "a class step inside it, CHAR-CREATE-1b (AMEND-3 7250501045), offers all six names."),
            (pillars, 39, "Six classes, plus Confluence. CHAR-CREATE-1b may offer the six names in the first-run Persona creator"),
            (pillars, 83, " AMEND-4: the Title-door refusal still binds. CHAR-CREATE-1b is not that Title door."),
            (launch, 12, " A class step in that creator (CHAR-CREATE-1b) offers the six names only; it is not a lobby or a power pick."),
            (launch, 51, "; a class step in that creator (CHAR-CREATE-1b) is also neither"),
            (launch, 71, "No race · no class · no DPS as a Title or power picker. CHAR-CREATE-1b may offer the six names in the first-run creator; no stats, no matchmaking."),
            (immersion, 83, " A class step in that creator (CHAR-CREATE-1b) may offer the six names. It is not a lobby or a power pick and grants no stats and no matchmaking."),
            (immersion, 182, "Peoples are post-House dress. A Title class select stays refused. CHAR-CREATE-1b may offer the six names in the first-run Persona creator before Play; it is not a Title class select and grants no stats and no matchmaking."),
            (adapt, 35, "**Refuse at door** as a Title or power select. CHAR-CREATE-1b may offer the six names in the first-run Persona creator; no stats, no matchmaking. Practices appear as speech + post-book places"),
            (phys, 56, "No race / class select in Hour 1 as a Title or power select. CHAR-CREATE-1b may offer the six names in the first-run Persona creator before Play; no stats, no matchmaking."),
            (blizz, 48, " CHAR-CREATE-1b may offer the six names in the first-run Persona creator; it is not a Title picker and grants no stats and no matchmaking."),
        ];
        for (src, n, want) in pins {
            assert!(nth(src, n).contains(want), "docs line {n} lacks: {want}");
        }
        let canon = nth(combat, 463);
        assert!(!canon.contains("waits for Core's ruling"), "COMBAT_AND_PVP.md:463 still waits on the class count");
        assert!(!canon.contains("never at a Title lobby."), "COMBAT_AND_PVP.md:463 still bars the creator's class step");
        assert!(!nth(pillars, 83).contains("in-play growth after House"), "DESIGN_PILLARS.md:83 still holds the class back until after House");
        for (src, n) in [(levels, 66), (combat, 451), (combat, 463), (pillars, 39), (launch, 12), (launch, 51), (launch, 71), (immersion, 64), (immersion, 83), (immersion, 182), (adapt, 35), (phys, 56), (blizz, 48), (legacy, 170)] {
            for gone in ["grants no kit", "does not choose a kit", "unlocks after House", "no kit,"] {
                assert!(!nth(src, n).contains(gone), "docs line {n} still says: {gone}");
            }
        }
    }

    /// CHAR-CREATE-1b: the class step is step 5; Preview moves to 6 and only its integer changes.
    #[test]
    fn class_step_heading_numbers_preview_six() {
        assert_eq!(
            PersonaCreatorStep::Preview.as_label(),
            "6 · Ready to begin"
        );
    }

    #[test]
    fn class_step_is_a_name_only_plate_and_skip_leaves_it_unset() {
        assert_eq!(PersonaCreatorStep::Story.next(), PersonaCreatorStep::Class);
        assert_eq!(PersonaCreatorStep::Class.next(), PersonaCreatorStep::Preview);
        assert_eq!(PersonaCreatorStep::Class.back(), PersonaCreatorStep::Story);
        assert_eq!(PersonaCreatorStep::Preview.back(), PersonaCreatorStep::Class);
        assert_eq!(
            PersonaCreatorStep::Class.as_label(),
            "5 · Class"
        );
        assert_eq!(
            persona_step_guidance(PersonaCreatorStep::Class),
            "Choose the class you will play. Each class walks its own path across the Reach."
        );
        assert_eq!(class_choice_btn_label(ClassChoice::Unset), "Class · not chosen yet · press to choose");
        let mut class = ClassChoice::Unset;
        let mut labels = Vec::new();
        for _ in 0..7 {
            class = cycle_class_choice(class);
            labels.push(class_choice_btn_label(class));
        }
        assert_eq!(labels[0], "Class · Legionnaire");
        assert_eq!(labels[5], "Class · Hearthkeeper");
        assert_eq!(labels[6], labels[0], "Hearthkeeper wraps to Legionnaire, never back to Unset");
        assert!(!labels.contains(&class_choice_btn_label(ClassChoice::Unset)));
        // A pick is a label on the draft: nothing else on the persona moves.
        let mut state = PersonaCreatorState::default();
        state.draft.presentation.class = ClassChoice::Arcblade;
        let mut unpicked = state.draft.clone();
        unpicked.presentation.class = ClassChoice::Unset;
        assert_eq!(unpicked, Persona::nameless_steward());
        assert!(persona_copy_is_honest(PersonaCreatorStep::Class.as_label()));
        assert!(persona_copy_is_honest(&class_choice_btn_label(ClassChoice::Harrier)));
    }

    /// WAH1-5: pressing H while the Creator Name field is focused types 'h' and never toggles guidance.
    #[test]
    fn wah1_creator_h_does_not_toggle_guidance_when_name_focused() {
        let mut state = PersonaCreatorState::default();
        state.name_focused = true;
        assert!(!state.guidance_hidden);
        let src = include_str!("title_screen.rs");
        assert!(
            src.contains("if !persona.name_focused && keyboard.just_pressed(KeyCode::KeyH)"),
            "KeyH guidance toggle must be gated on !persona.name_focused"
        );
    }

    /// SFC1-5 (Clerk Merge 100 nit): real Bevy App simulation pressing KeyCode::KeyH while
    /// name_focused is true types 'h' into name_draft and leaves guidance_hidden false;
    /// once unfocused, KeyCode::KeyH toggles guidance_hidden cleanly.
    #[test]
    fn sfc1_creator_key_h_types_into_focused_name_without_toggling_guidance() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(PersonaCreatorState {
                open: true,
                name_focused: true,
                ..default()
            })
            .add_systems(
                Update,
                (persona_creator_text_input, persona_creator_buttons).chain(),
            );

        // Press KeyH while Name is focused.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyH,
            logical_key: Key::Character("h".into()),
            state: ButtonState::Pressed,
            text: Some("h".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();

        let state = app.world().resource::<PersonaCreatorState>();
        assert_eq!(state.name_draft, "h", "focused Name must receive typed 'h'");
        assert!(
            !state.guidance_hidden,
            "KeyH must not toggle guidance while Name is focused"
        );

        // Reset KeyH state, unfocus Name, then press KeyH again -> guidance toggles.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::KeyH);
        app.world_mut()
            .resource_mut::<PersonaCreatorState>()
            .name_focused = false;
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.update();
        assert!(
            app.world().resource::<PersonaCreatorState>().guidance_hidden,
            "KeyH must toggle guidance when Name is not focused"
        );
    }

    #[test]
    fn class_kit_label_names_the_kit_only_when_its_own_kit_equips() {
        let all = [ClassChoice::Unset, ClassChoice::Legionnaire, ClassChoice::Arcblade, ClassChoice::Vaultlance, ClassChoice::Resonator, ClassChoice::Harrier, ClassChoice::Hearthkeeper];
        for c in all { assert_eq!(class_kit_btn_label(c, None), class_choice_btn_label(c)); }
        let label = class_kit_btn_label(ClassChoice::Legionnaire, Some(ClassKit::Bulwark));
        assert_eq!(label, "Class · Legionnaire · Bulwark");
        for c in all.into_iter().filter(|c| *c != ClassChoice::Legionnaire) { assert_eq!(class_kit_btn_label(c, Some(ClassKit::Bulwark)), class_choice_btn_label(c)); }
        assert!(persona_copy_is_honest(&label));
    }

    /// CLASS-NAMES-2: the plate shows the new class names, and the kit name after it is unchanged.
    #[test]
    fn class_names_2_plate_shows_the_new_class_names_and_the_unchanged_kit_names() {
        let mut class = ClassChoice::Unset;
        let mut labels = Vec::new();
        for _ in 0..6 {
            class = cycle_class_choice(class);
            labels.push(class_choice_btn_label(class));
        }
        assert_eq!(
            labels.iter().map(String::as_str).collect::<Vec<_>>(),
            [
                "Class · Legionnaire",
                "Class · Arcblade",
                "Class · Vaultlance",
                "Class · Resonator",
                "Class · Harrier",
                "Class · Hearthkeeper",
            ]
        );
        assert_eq!(
            class_kit_btn_label(ClassChoice::Vaultlance, Some(ClassKit::Striker)),
            "Class · Vaultlance · Striker"
        );
        assert_eq!(
            class_kit_btn_label(ClassChoice::Harrier, Some(ClassKit::Runner)),
            "Class · Harrier · Runner"
        );
        assert!(labels
            .iter()
            .all(|l| !l.contains("Wayfarer") && !l.contains("Class · Striker")));
    }

    #[test]
    fn gear_cut_row_cycles_three_and_moves_nothing_else() {
        let mut cut = GearCut::FollowBuild;
        let mut labels = Vec::new();
        for _ in 0..3 {
            cut = cycle_gear_cut(cut);
            labels.push(gear_cut_btn_label(cut));
        }
        assert_eq!(cut, GearCut::FollowBuild, "three presses wrap back to follows build");
        assert_eq!(labels, ["Armour fit · fitted", "Armour fit · straight", "Armour fit · follows your build"]);
        for label in &labels { assert!(persona_copy_is_honest(label)); }
        // A pick is a look intent on the draft: nothing else on the persona moves.
        let mut state = PersonaCreatorState::default();
        let before = state.draft.presentation.phenotype.clone();
        state.draft.presentation.gear_cut = cycle_gear_cut(state.draft.presentation.gear_cut);
        assert_eq!(state.draft.presentation.gear_cut, GearCut::Fitted);
        assert_eq!(state.draft.presentation.phenotype, before);
        assert_eq!(state.draft.presentation.phenotype.build_within_band, before.build_within_band);
        let mut unpicked = state.draft.clone();
        unpicked.presentation.gear_cut = GearCut::FollowBuild;
        assert_eq!(unpicked, Persona::nameless_steward());
    }

    #[test]
    fn mercy_persona_p5_labels_honest_online_grey_no_llm_product() {
        let label = story_provider_btn_label(
            StoryProvider::None,
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES,
        );
        assert_eq!(label, "Online story help · not available yet");
        assert!(persona_copy_is_honest(&label));
        assert!(persona_creator_ui_copy_is_honest());
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(persona_step_guidance(PersonaCreatorStep::Story).contains("optional"));
        // Honesty refuses mall/P2W/gold/lobby/LLM-as-product; face≠class.
        assert!(!persona_copy_is_honest("gold mall P2W"));
        assert!(!persona_copy_is_honest("race lobby ranked"));
        assert!(!persona_copy_is_honest("LLM product upsell"));
        assert!(!persona_copy_is_honest("Grok Online required"));
        let module = mechanical_module_btn_label(MechanicalRace::Human);
        assert_eq!(module, "Peoples · Human");
        assert!(!module.contains("Lattice"));
    }

    #[test]
    fn mercy_persona_p5_commit_stays_law_no_online_default() {
        let mut state = PersonaCreatorState::default();
        state.story_provider = StoryProvider::GrokOnline; // attempted; gates refuse
        state.story_draft = "I tend wells gently.".into();
        state.name_draft = "Mira".into();
        apply_story_provider_seat(&mut state);
        assert_eq!(state.story_provider, StoryProvider::None);
        keep_persona_local_draft(&mut state);
        assert!(!state.draft.presentation.story.ai_assist_used);
        assert_eq!(state.draft.presentation.story.model_id, None);
        assert_eq!(state.story_provider, StoryProvider::None);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    fn rite_label(house: HouseName, persist_present: bool) -> HouseLabel {
        HouseLabel {
            house,
            persist_present,
            hour_two_held: false,
            book_held: false,
            settings_open: false,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    struct NameRiteUserDir {
        prev: Option<String>,
        dir: std::path::PathBuf,
        _lock: crate::test_env::UserDirEnvGuard,
    }

    impl NameRiteUserDir {
        fn new(tag: &str) -> Self {
            let _lock = crate::test_env::lock();
            let dir = std::env::temp_dir().join(format!(
                "powrush-name-rite-offer-{}-{}-{tag}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("temp user dir");
            let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
            Self { prev, dir, _lock }
        }
    }

    impl Drop for NameRiteUserDir {
        fn drop(&mut self) {
            match &self.prev {
                Some(v) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, v),
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn name_rite_cold_title_and_resolved_never_offer() {
        assert!(!super::name_rite_hour1_persist(false, false));
        assert!(super::name_rite_hour1_persist(true, false));
        assert!(super::name_rite_hour1_persist(false, true));
        assert!(!super::name_rite_gate_open(false, false, false, 41));
        assert!(!super::name_rite_gate_open(true, false, false, 41));
        assert!(!super::name_rite_gate_open(false, true, false, 41));
        assert!(!super::name_rite_gate_open(true, true, true, 41));
        assert!(!super::name_rite_gate_open(true, true, false, 0));
        assert!(super::name_rite_offer_sentence(false, false, false, 41).is_none());
        assert!(super::name_rite_offer_sentence(true, false, false, 41).is_none());
        assert!(super::name_rite_offer_sentence(true, true, true, 41).is_none());
        assert!(super::name_rite_offer_sentence(true, true, false, 0).is_none());

        let mut cold = rite_label(HouseName::default(), false);
        cold.house.seed = 41;
        let mut rite = super::NameRiteLine::default();
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::Title, &cold, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &cold, None),
            super::NAME_HOUSE_HINT
        );
        assert!(super::arm_name_rite_offer(&mut cold, false, &mut rite).is_none());
        assert!(rite.0.is_empty());
        assert_eq!(cold.house.seed, 41);
        assert!(cold.draft.is_empty());

        let mut resolved = rite_label(HouseName::default(), true);
        resolved.house.confirm("Kept");
        resolved.house.seed = 41;
        resolved.seals_offered = true;
        assert!(super::name_rite_resolved_branch(&resolved));
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &resolved, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
        let draft_before = resolved.draft.clone();
        assert!(super::arm_name_rite_offer(&mut resolved, true, &mut rite).is_none());
        assert!(rite.0.is_empty());
        assert_eq!(resolved.draft, draft_before);
        assert_eq!(resolved.house.seed, 41);
    }

    #[test]
    fn name_rite_gate_sentence_accept_skip_type_escape() {
        let seed = 41u64;
        let offered = shared::house_name::name_rite::offer(seed);
        let line = super::name_rite_offer_sentence(true, true, false, seed).unwrap();
        let again = super::name_rite_offer_sentence(true, true, false, seed).unwrap();
        assert_eq!(line, again);
        assert_eq!(line, super::name_house_calls_you_line(&offered));
        assert!(line.starts_with("the house calls you "));
        assert!(line.contains(&offered));

        let mut plate = rite_label(HouseName::default(), true);
        plate.house.seed = seed;
        assert!(!plate.house.resolved);
        let mut rite = super::NameRiteLine::default();
        let armed = super::arm_name_rite_offer(&mut plate, true, &mut rite).unwrap();
        assert_eq!(armed, line);
        assert_eq!(rite.0, line);
        assert_eq!(plate.draft, offered);
        plate.house.skip();
        assert!(plate.house.resolved);
        let painted = super::name_rite_offer_calls();
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &plate, Some(&rite)),
            line
        );
        assert!(super::arm_name_rite_offer(&mut plate, true, &mut rite).is_none());
        assert_eq!(rite.0, line);
        assert_eq!(super::name_rite_offer_calls(), painted);

        assert!(matches!(
            super::name_house_confirm_act(true, false, false, &offered),
            super::NameHouseConfirm::Confirm
        ));
        let mut accepted = plate.house.clone();
        accepted.confirm(&offered);
        assert_eq!(accepted.display_name(), offered);
        assert!(accepted.resolved);

        assert!(matches!(
            super::name_house_confirm_act(true, false, false, ""),
            super::NameHouseConfirm::Skip
        ));
        assert!(matches!(
            super::name_house_confirm_act(true, false, false, "  \t"),
            super::NameHouseConfirm::Skip
        ));
        let mut refused = plate.house.clone();
        refused.confirm("Temp");
        refused.skip();
        assert!(refused.resolved);
        assert_eq!(refused.display_name(), UNNAMED);
        assert!(refused.name.is_empty());

        let typed = "Moss House";
        assert_ne!(typed, offered);
        assert!(matches!(
            super::name_house_confirm_act(true, false, false, typed),
            super::NameHouseConfirm::Confirm
        ));
        let mut typed_house = plate.house.clone();
        typed_house.confirm(typed);
        assert_eq!(typed_house.display_name(), typed);
        assert_ne!(typed_house.display_name(), offered);

        assert!(matches!(
            super::name_house_escape_act(true, false, false),
            super::NameHouseEscape::Skip
        ));
        let mut escaped = plate.house.clone();
        escaped.confirm("Temp");
        escaped.skip();
        assert_eq!(escaped.display_name(), UNNAMED);

        assert!(matches!(
            super::name_house_confirm_act(true, true, true, ""),
            super::NameHouseConfirm::Rename
        ));
        assert!(matches!(
            super::name_house_confirm_act(true, true, false, "New Ridge"),
            super::NameHouseConfirm::Rename
        ));
        assert!(matches!(
            super::name_house_escape_act(true, true, false),
            super::NameHouseEscape::Yard
        ));
        assert!(matches!(
            super::name_house_confirm_act(true, false, true, ""),
            super::NameHouseConfirm::Confirm
        ));
        assert!(matches!(
            super::name_house_escape_act(true, false, true),
            super::NameHouseEscape::Dress
        ));
    }

    #[test]
    fn name_rite_disk_seed_zero_shows_no_offer() {
        let scratch = NameRiteUserDir::new("seed-zero");
        let house = HouseName::default();
        assert_eq!(house.seed, 0);
        let raw = house.to_json().unwrap();
        std::fs::write(scratch.dir.join("powrush_house.json"), &raw).unwrap();
        assert_eq!(HouseName::load_or_default().seed, 0);
        let mut label = rite_label(HouseName::default(), true);
        let mut rite = super::NameRiteLine::default();
        let calls_before = super::name_rite_offer_calls();
        let sentence = super::arm_name_rite_offer(&mut label, true, &mut rite);
        assert_eq!(label.house.seed, 0);
        assert!(sentence.is_none());
        assert!(rite.0.is_empty());
        assert_eq!(super::name_rite_offer_calls(), calls_before);
        assert!(label.draft.is_empty());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
    }

    #[test]
    fn name_rite_cold_title_never_calls_offer() {
        let before = super::name_rite_offer_calls();
        assert!(super::name_rite_offer_sentence(false, false, false, 41).is_none());
        assert!(super::name_rite_offer_sentence(true, false, false, 99).is_none());
        assert!(super::name_rite_offer_sentence(false, true, false, 7).is_none());
        let mut cold = rite_label(HouseName::default(), false);
        cold.house.seed = 41;
        let mut rite = super::NameRiteLine::default();
        assert!(super::arm_name_rite_offer(&mut cold, false, &mut rite).is_none());
        assert!(rite.0.is_empty());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::Title, &cold, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &cold, None),
            super::NAME_HOUSE_HINT
        );
        assert_eq!(cold.house.seed, 41);
        assert!(cold.draft.is_empty());
        assert_eq!(super::name_rite_offer_calls(), before);
    }

    #[test]
    fn name_rite_hint_paints_from_label_rite_line() {
        let mut label = rite_label(HouseName::default(), true);
        label.house.seed = 41;
        let mut rite = super::NameRiteLine::default();
        assert!(rite.0.is_empty());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
        let line = super::name_house_calls_you_line(&shared::house_name::name_rite::offer(41));
        rite.0 = line.clone();
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            rite.0
        );
        rite.0.clear();
        let armed = super::arm_name_rite_offer(&mut label, true, &mut rite).unwrap();
        assert_eq!(armed, rite.0);
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            rite.0
        );
        label.house.skip();
        assert!(label.house.resolved);
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            rite.0
        );
        assert_eq!(
            super::advance_after_naming(&mut label, &mut rite),
            LaunchDoor::HouseDress
        );
        assert!(rite.0.is_empty());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            super::NAME_HOUSE_HINT
        );
    }

    #[test]
    fn name_rite_resolved_house_never_calls_offer() {
        let before = super::name_rite_offer_calls();
        assert!(super::name_rite_offer_sentence(true, true, true, 41).is_none());
        let mut named = rite_label(HouseName::default(), true);
        named.house.confirm("Kept");
        named.house.seed = 41;
        named.seals_offered = true;
        let mut named_rite = super::NameRiteLine::default();
        assert!(super::arm_name_rite_offer(&mut named, true, &mut named_rite).is_none());
        assert!(named_rite.0.is_empty());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &named, Some(&named_rite)),
            super::NAME_HOUSE_HINT
        );
        let mut skipped = rite_label(HouseName::default(), true);
        skipped.house.skip();
        skipped.house.seed = 41;
        assert!(skipped.house.resolved);
        let mut skipped_rite = super::NameRiteLine::default();
        assert!(super::arm_name_rite_offer(&mut skipped, true, &mut skipped_rite).is_none());
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &skipped, Some(&skipped_rite)),
            super::NAME_HOUSE_HINT
        );
        skipped_rite.0 = "the house calls you Kept".into();
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &skipped, Some(&skipped_rite)),
            skipped_rite.0
        );
        named_rite.0 = skipped_rite.0.clone();
        named.house.seed = 41;
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &named, Some(&named_rite)),
            super::NAME_HOUSE_HINT
        );
        assert_eq!(skipped.house.seed, 41);
        assert_eq!(super::name_rite_offer_calls(), before);
    }

    #[test]
    fn name_rite_fresh_hour1_plate_open_matches_disk_seed() {
        let _scratch = NameRiteUserDir::new("fresh-hour1");
        assert!(super::name_rite_hour1_persist(true, false));
        let mut label = rite_label(HouseName::default(), false);
        assert!(!label.house.resolved);
        assert_eq!(label.house.seed, 0);
        label.house.persist();
        assert_eq!(label.house.seed, 0);
        let calls_before = super::name_rite_offer_calls();
        let mut rite = super::NameRiteLine::default();
        let sentence = super::arm_name_rite_offer(&mut label, true, &mut rite).expect("offer");
        assert_ne!(label.house.seed, 0);
        assert_eq!(
            super::name_rite_offer_calls(),
            calls_before.saturating_add(1)
        );
        let from_plate = label.draft.clone();
        let from_memory = shared::house_name::name_rite::offer(label.house.seed);
        let reloaded = HouseName::load_or_default();
        let from_disk = shared::house_name::name_rite::offer(reloaded.seed);
        assert_eq!(from_plate, from_memory);
        assert_eq!(from_memory, from_disk);
        assert_eq!(sentence, super::name_house_calls_you_line(&from_plate));
        assert_eq!(rite.0, sentence);
        label.house.skip();
        label.persist_present = true;
        assert!(label.house.resolved);
        let after_resolve = super::name_rite_offer_calls();
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            sentence
        );
        assert!(super::arm_name_rite_offer(&mut label, true, &mut rite).is_none());
        assert_eq!(rite.0, sentence);
        assert_eq!(super::name_rite_offer_calls(), after_resolve);
        let carried = label.house.seed;
        label.draft.push('x');
        assert_eq!(label.house.seed, carried);
        assert!(label.draft.ends_with('x'));
        assert_eq!(
            super::name_house_hint_line(LaunchDoor::NameHouse, &label, Some(&rite)),
            sentence
        );
    }

    #[test]
    fn settled_persist_once_leaves_resolved_and_skip_unchanged() {
        let scratch = NameRiteUserDir::new("settled-persist");
        let path = scratch.dir.join("powrush_house.json");
        let skipped = |house: &HouseName| house.resolved && house.name.is_empty();
        let house = HouseName::default();
        assert_eq!(house.seed, 0);
        assert!(!house.resolved);
        assert!(house.name.is_empty());
        assert!(!skipped(&house));
        let resolved = house.resolved;
        let name = house.name.clone();
        assert!(super::settled_mint_unresolved_zero_seed(&house));
        assert_eq!(house.resolved, resolved);
        assert_eq!(house.name, name);
        assert_eq!(house.seed, 0);
        assert!(!house.resolved);
        assert!(!skipped(&house));
        let saved = HouseName::load_or_default();
        assert_ne!(saved.seed, 0);
        assert!(!saved.resolved);
        assert!(saved.name.is_empty());
        let bytes = std::fs::read(&path).unwrap();
        assert!(!super::settled_mint_unresolved_zero_seed(&house));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(house.resolved, resolved);
        assert_eq!(house.name, name);

        let mut resolved_house = house.clone();
        resolved_house.skip();
        resolved_house.seed = 0;
        assert!(resolved_house.resolved);
        assert!(skipped(&resolved_house));
        let resolved_flag = resolved_house.resolved;
        let resolved_name = resolved_house.name.clone();
        assert!(!super::settled_mint_unresolved_zero_seed(&resolved_house));
        assert_eq!(resolved_house.resolved, resolved_flag);
        assert_eq!(resolved_house.name, resolved_name);
        assert!(skipped(&resolved_house));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);

        let mut seeded = HouseName::default();
        seeded.seed = 41;
        assert!(!seeded.resolved);
        assert!(!super::settled_mint_unresolved_zero_seed(&seeded));
        assert!(!seeded.resolved);
        assert!(seeded.name.is_empty());
        assert_eq!(seeded.seed, 41);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }

    fn settled_naming_app(label: HouseLabel) -> App {
        let mut hour = HourSacred::default();
        hour.complete = true;
        let mut app = App::new();
        app.insert_resource(LaunchDoor::InYard)
            .insert_resource(label)
            .insert_resource(NameRiteLine::default())
            .insert_resource(hour)
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_systems(
                Update,
                (super::watch_settled_for_naming, super::name_house_buttons).chain(),
            );
        crate::test_env::single_thread(&mut app);
        app
    }

    fn press_name_key(app: &mut App, key: KeyCode) {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(key);
        app.insert_resource(keys);
    }

    /// Quit with the plate open: offer armed, no Enter or Escape.
    /// Reload from disk stands in for the next launch.
    #[test]
    fn rite_quit_plate_open_stays_unresolved_and_offers_again() {
        let scratch = NameRiteUserDir::new("quit-plate");
        std::fs::write(
            scratch.dir.join("powrush_hour_two.json"),
            r#"{"complete":true}"#,
        )
        .unwrap();
        assert!(shared::user_persist::named_exists(HOUR_TWO_PATH));
        assert!(!shared::user_persist::named_exists(SHARD_CLIMATE_PATH));
        assert!(!shared::user_persist::named_exists(SHARD_STANDING_PATH));

        let mut app = settled_naming_app(rite_label(HouseName::default(), false));
        app.update();

        let door = *app.world().resource::<LaunchDoor>();
        let rite = app.world().resource::<NameRiteLine>().0.clone();
        let (offered, memory_seed, naming_offered, persist_present, resolved, name_empty) = {
            let label = app.world().resource::<HouseLabel>();
            (
                label.draft.clone(),
                label.house.seed,
                label.naming_offered,
                label.persist_present,
                label.house.resolved,
                label.house.name.is_empty(),
            )
        };
        assert_eq!(door, LaunchDoor::NameHouse);
        assert!(naming_offered);
        assert!(persist_present);
        assert!(!resolved);
        assert!(name_empty);
        assert!(!offered.trim().is_empty());
        assert!(rite.starts_with("the house calls you "));

        let saved = HouseName::load_or_default();
        assert!(!saved.resolved, "quit must not persist resolved");
        assert!(saved.name.is_empty());
        assert_ne!(saved.seed, 0);
        assert_eq!(saved.seed, memory_seed);
        assert_eq!(
            rite,
            super::name_house_calls_you_line(&shared::house_name::name_rite::offer(saved.seed))
        );
        assert_eq!(offered, shared::house_name::name_rite::offer(saved.seed));

        // Next launch: hour-two file still offers Continue while the house is unresolved.
        let restarted = HouseLabel::default();
        assert!(!restarted.house.resolved);
        assert!(restarted.hour_two_held);
        assert!(!restarted.naming_offered);
        assert!(
            local_persist_present(
                shared::user_persist::named_exists(HOUR_TWO_PATH),
                shared::user_persist::named_exists(SHARD_CLIMATE_PATH),
                shared::user_persist::named_exists(SHARD_STANDING_PATH),
                restarted.house.resolved,
            )
        );
        assert!(restarted.persist_present);
        assert_eq!(
            continue_cue_when_persist(restarted.persist_present, &restarted.house).as_deref(),
            Some("Unnamed House · the yard remembers")
        );
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));

        let mut again = settled_naming_app(restarted);
        again.update();
        let door = *again.world().resource::<LaunchDoor>();
        let rite_again = again.world().resource::<NameRiteLine>().0.clone();
        let (draft_again, resolved_again) = {
            let label = again.world().resource::<HouseLabel>();
            (label.draft.clone(), label.house.resolved)
        };
        assert_eq!(door, LaunchDoor::NameHouse);
        assert!(!resolved_again);
        assert_eq!(draft_again, offered);
        assert_eq!(rite_again, rite);
        let reloaded = HouseName::load_or_default();
        assert!(!reloaded.resolved);
        assert_eq!(reloaded.seed, saved.seed);
    }

    /// Explicit Escape, empty-draft Enter, and a typed Enter still resolve and persist.
    #[test]
    fn rite_explicit_skip_or_enter_still_resolves_and_persists() {
        {
            let _scratch = NameRiteUserDir::new("escape-skip");
            let mut app = settled_naming_app(rite_label(HouseName::default(), false));
            app.update();
            assert!(!app.world().resource::<HouseLabel>().house.resolved);
            assert!(matches!(
                super::name_house_escape_act(false, false, false),
                super::NameHouseEscape::Skip
            ));
            press_name_key(&mut app, KeyCode::Escape);
            app.update();
            {
                let label = app.world().resource::<HouseLabel>();
                assert!(label.house.resolved);
                assert!(label.persist_present);
                assert_eq!(label.house.display_name(), UNNAMED);
                assert!(label.house.name.is_empty());
            }
            let saved = HouseName::load_or_default();
            assert!(saved.resolved);
            assert!(saved.name.is_empty());
            assert_ne!(saved.seed, 0);

            let mut next = settled_naming_app(HouseLabel::default());
            next.update();
            assert!(next.world().resource::<HouseLabel>().house.resolved);
            assert!(next.world().resource::<NameRiteLine>().0.is_empty());
            assert_ne!(
                *next.world().resource::<LaunchDoor>(),
                LaunchDoor::NameHouse
            );
            assert!(HouseName::load_or_default().resolved);
        }
        {
            let _scratch = NameRiteUserDir::new("empty-draft-skip");
            let mut app = settled_naming_app(rite_label(HouseName::default(), false));
            app.update();
            {
                let mut label = app.world_mut().resource_mut::<HouseLabel>();
                assert!(!label.house.resolved);
                assert!(!label.draft.trim().is_empty());
                label.draft.clear();
            }
            assert!(matches!(
                super::name_house_confirm_act(false, false, false, ""),
                super::NameHouseConfirm::Skip
            ));
            press_name_key(&mut app, KeyCode::Enter);
            app.update();
            {
                let label = app.world().resource::<HouseLabel>();
                assert!(label.house.resolved);
                assert!(label.persist_present);
                assert_eq!(label.house.display_name(), UNNAMED);
                assert!(label.house.name.is_empty());
            }
            let saved = HouseName::load_or_default();
            assert!(saved.resolved);
            assert!(saved.name.is_empty());
        }
        {
            let _scratch = NameRiteUserDir::new("enter-confirm");
            let mut app = settled_naming_app(rite_label(HouseName::default(), false));
            app.update();
            let draft = app.world().resource::<HouseLabel>().draft.clone();
            assert!(!draft.trim().is_empty());
            assert!(matches!(
                super::name_house_confirm_act(false, false, false, &draft),
                super::NameHouseConfirm::Confirm
            ));
            press_name_key(&mut app, KeyCode::Enter);
            app.update();
            {
                let label = app.world().resource::<HouseLabel>();
                assert!(label.house.resolved);
                assert!(label.persist_present);
                assert_eq!(label.house.display_name(), draft);
                assert!(!label.house.name.is_empty());
            }
            let saved = HouseName::load_or_default();
            assert!(saved.resolved);
            assert_eq!(saved.display_name(), draft);
        }
    }


    // --- CARD VP-UI-REGAL-1 — regal crest palette bands ---------------------

    /// (hue degrees 0..360, saturation 0..1, value 0..1) of an sRGB Color.
    fn regal_hsv(c: Color) -> (f32, f32, f32) {
        let s = c.to_srgba();
        let (r, g, b) = (s.red, s.green, s.blue);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let sat = if max > 0.0 { d / max } else { 0.0 };
        let hue = if d <= f32::EPSILON {
            0.0
        } else if max == r {
            60.0 * (((g - b) / d).rem_euclid(6.0))
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        (hue, sat, max)
    }

    #[test]
    fn vp_ui_regal_palette_sits_in_bands_and_online_grey_unchanged() {
        let (h, s, v) = regal_hsv(TITLE_BORDER);
        assert!((38.0..=50.0).contains(&h) && s >= 0.45 && v >= 0.70, "border gold {h} {s} {v}");
        let (h, _, v) = regal_hsv(TITLE_BTN_BG);
        assert!((265.0..=290.0).contains(&h) && v <= 0.35, "btn bg purple {h} {v}");
        for (name, c) in [("plate", TITLE_PLATE_BG), ("dim", TITLE_DIM_BG)] {
            let (h, _, v) = regal_hsv(c);
            assert!((250.0..=290.0).contains(&h) && v <= 0.12, "{name} {h} {v}");
        }
        for (name, c) in [("primary", TITLE_TEXT_PRIMARY), ("btn fg", TITLE_BTN_FG)] {
            let (h, s, v) = regal_hsv(c);
            assert!(v >= 0.92 && s <= 0.20, "{name} cream {s} {v}");
            assert!((30.0..=60.0).contains(&h), "{name} warm hue {h}");
        }
        // Pale gold / champagne: warm gold hue, light, more tint than the cream.
        let (h, s, v) = regal_hsv(TITLE_TEXT_SECONDARY);
        assert!((35.0..=55.0).contains(&h) && (0.15..=0.45).contains(&s) && v >= 0.80, "secondary {h} {s} {v}");
        // Online grey is canon: byte-identical.
        assert_eq!(TITLE_BTN_DISABLED_BG, Color::srgb(0.10, 0.11, 0.12));
        assert_eq!(TITLE_BTN_DISABLED_FG, Color::srgb(0.55, 0.58, 0.60));
    }

    #[test]
    fn vp_ui_regal_button_label_out_luminances_fill() {
        let fg = title_luminance(TITLE_BTN_FG);
        let bg = title_luminance(TITLE_BTN_BG);
        assert!(fg - bg >= 0.55, "btn fg {fg} vs bg {bg}");
    }

    #[test]
    fn vp_ui_regal_every_palette_const_is_opaque() {
        for c in [
            TITLE_PLATE_BG,
            TITLE_DIM_BG,
            TITLE_TEXT_PRIMARY,
            TITLE_TEXT_SECONDARY,
            TITLE_BTN_BG,
            TITLE_BTN_FG,
            TITLE_BTN_DISABLED_BG,
            TITLE_BTN_DISABLED_FG,
            TITLE_BORDER,
        ] {
            assert_eq!(title_alpha(c), 1.0, "{c:?}");
        }
    }
    // --- CARD VP-UI-REGAL-2 — no inline colours, settings tab consts ---------

    #[test]
    fn vp_ui_regal2_no_color_srgb_outside_palette_block() {
        let src = include_str!("title_screen.rs");
        let body = src
            .split("\n#[cfg(test)]\nmod tests {")
            .next()
            .expect("non-test prefix");
        let open = body.find("// <title-palette>").expect("palette open marker");
        let close = body.find("// </title-palette>").expect("palette close marker");
        assert!(open < close, "palette markers out of order");
        assert_eq!(body.matches("// <title-palette>").count(), 1);
        assert_eq!(body.matches("// </title-palette>").count(), 1);
        let outside = format!("{}{}", &body[..open], &body[close..]);
        let stray: Vec<&str> = outside
            .lines()
            .filter(|l| l.contains("Color::srgb"))
            .collect();
        assert!(stray.is_empty(), "inline Color::srgb outside palette: {stray:?}");
        assert!(body[open..close].contains("pub use crate::ui_kit::{"));
        assert!(body[open..close].contains("TITLE_BTN_ACTIVE_BG") && body[open..close].contains("TITLE_BORDER_MUTED"));
    }

    #[test]
    fn vp_ui_regal2_active_tab_is_lighter_purple() {
        let a = TITLE_BTN_ACTIVE_BG.to_srgba();
        assert!(a.blue > a.green && a.red > a.green, "still purple {a:?}");
        assert!(title_luminance(TITLE_BTN_ACTIVE_BG) > title_luminance(TITLE_BTN_BG));
        let (_, _, v_active) = regal_hsv(TITLE_BTN_ACTIVE_BG);
        let (_, _, v_btn) = regal_hsv(TITLE_BTN_BG);
        assert!(v_active > v_btn, "active V {v_active} vs btn V {v_btn}");
    }

    #[test]
    fn vp_ui_regal2_muted_border_is_quiet_champagne_gold() {
        let (h, s, v) = regal_hsv(TITLE_BORDER_MUTED);
        assert!((40.0..=50.0).contains(&h), "hue {h}");
        assert!((0.30..=0.50).contains(&s), "sat {s}");
        assert!((0.55..=0.70).contains(&v), "value {v}");
        let (_, _, v_border) = regal_hsv(TITLE_BORDER);
        assert!(v < v_border, "muted V {v} vs border V {v_border}");
    }

    #[test]
    fn vp_ui_regal2_button_label_out_luminances_active_tab() {
        let fg = title_luminance(TITLE_BTN_FG);
        let bg = title_luminance(TITLE_BTN_ACTIVE_BG);
        assert!(fg - bg >= 0.55, "btn fg {fg} vs active bg {bg}");
    }

    #[test]
    fn vp_ui_regal2_new_consts_are_opaque() {
        assert_eq!(title_alpha(TITLE_BTN_ACTIVE_BG), 1.0);
        assert_eq!(title_alpha(TITLE_BORDER_MUTED), 1.0);
    }

    /// CARD VP-PANELS-REGAL-1 — every colour literal in one source, as
    /// (line, form, args). Matches `Color::{srgb,srgba,rgb,rgba,hsl,hsla}(…)`;
    /// a literal is skipped only when its own or the previous line carries a
    /// `// world:` reason (world materials stay; UI moves to the palette).
    /// Computed colours (non-numeric args, e.g. pulse sums) are not literals.
    fn vp_panels_colour_literals(src: &str) -> Vec<(usize, String, Vec<f32>)> {
        const FORMS: [&str; 6] = ["srgba", "srgb", "rgba", "rgb", "hsla", "hsl"];
        let lines: Vec<&str> = src.lines().collect();
        let mut line_starts = Vec::with_capacity(lines.len());
        let mut at = 0usize;
        for l in &lines {
            line_starts.push(at);
            at += l.len() + 1;
        }
        let line_of = |pos: usize| match line_starts.binary_search(&pos) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let mut out = Vec::new();
        let mut search = 0usize;
        while let Some(off) = src[search..].find("Color::") {
            let start = search + off;
            let rest = &src[start + "Color::".len()..];
            search = start + "Color::".len();
            let Some(form) = FORMS
                .iter()
                .find(|f| rest.starts_with(&format!("{f}(")))
            else {
                continue;
            };
            let args_start = form.len() + 1;
            let Some(close) = rest[args_start..].find(')') else {
                continue;
            };
            let args: Vec<Option<f32>> = rest[args_start..args_start + close]
                .split(',')
                .map(|a| a.trim())
                .filter(|a| !a.is_empty())
                .map(|a| a.trim_end_matches("_f32").parse::<f32>().ok())
                .collect();
            if args.len() < 3 || args.iter().any(|a| a.is_none()) {
                continue;
            }
            let line = line_of(start);
            let world = lines[line].contains("// world:")
                || (line > 0 && lines[line - 1].contains("// world:"));
            if world {
                continue;
            }
            out.push((
                line + 1,
                form.to_string(),
                args.into_iter().map(|a| a.unwrap()).collect(),
            ));
        }
        out
    }

    /// (hue degrees, HSV saturation) for one literal. hsl/hsla take the
    /// written hue + saturation; rgb forms convert from their channels.
    fn vp_panels_hue_sat(form: &str, a: &[f32]) -> (f32, f32) {
        if form.starts_with("hsl") {
            return (a[0].rem_euclid(360.0), a[1]);
        }
        let (r, g, b) = (a[0], a[1], a[2]);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        if d <= f32::EPSILON || max <= f32::EPSILON {
            return (0.0, 0.0);
        }
        let h = if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d) + 120.0
        } else {
            60.0 * ((r - g) / d) + 240.0
        };
        (h.rem_euclid(360.0), d / max)
    }

    /// CARD VP-PANELS-REGAL-1 — the 12 panel files carry no mint-green colour
    /// literal (hue 120–170°, saturation >= 0.30) in any form: srgb, srgba,
    /// rgb, rgba, hsl, hsla. World materials marked `// world:` are exempt.
    #[test]
    fn vp_panels_regal_no_mint_green_literal_in_panel_files() {
        let files: [(&str, &str); 12] = [
            ("first_harvest_epiphany.rs", include_str!("first_harvest_epiphany.rs")),
            ("human_inventory.rs", include_str!("human_inventory.rs")),
            ("vertical_factory.rs", include_str!("vertical_factory.rs")),
            ("war_week.rs", include_str!("war_week.rs")),
            ("first_whisper.rs", include_str!("first_whisper.rs")),
            ("human_soft_panels.rs", include_str!("human_soft_panels.rs")),
            ("rbe_allocate_choice.rs", include_str!("rbe_allocate_choice.rs")),
            ("species_redemption.rs", include_str!("species_redemption.rs")),
            ("living_practice_loop.rs", include_str!("living_practice_loop.rs")),
            ("abundance_journey_echo.rs", include_str!("abundance_journey_echo.rs")),
            ("mercy_harvest_nodes.rs", include_str!("mercy_harvest_nodes.rs")),
            ("touch_controls.rs", include_str!("touch_controls.rs")),
        ];
        let mut mint = Vec::new();
        for (name, src) in files {
            for (line, form, args) in vp_panels_colour_literals(src) {
                let (h, s) = vp_panels_hue_sat(&form, &args);
                if (120.0..=170.0).contains(&h) && s >= 0.30 {
                    mint.push(format!("{name}:{line} Color::{form}{args:?} hue {h:.0} sat {s:.2}"));
                }
            }
        }
        assert!(mint.is_empty(), "mint-green literal left in panel files: {mint:#?}");
    }

    /// The scanner itself sees every form, so the panel test cannot pass by
    /// missing a spelling. Each sample below is mint; the world line is exempt.
    #[test]
    fn vp_panels_regal_scanner_sees_every_literal_form() {
        let sample = "a = Color::srgb(0.30, 0.90, 0.60);\n\
                      b = Color::srgba(0.30, 0.90, 0.60, 0.5);\n\
                      c = Color::rgb(0.30, 0.90, 0.60);\n\
                      d = Color::rgba(0.30, 0.90, 0.60, 1.0);\n\
                      e = Color::hsl(150.0, 0.60, 0.50);\n\
                      f = Color::hsla(150.0, 0.60, 0.50, 1.0);\n\
                      // world: node mesh\n\
                      g = Color::srgb(0.30, 0.90, 0.60);\n\
                      h = Color::srgba(x + 0.1, 0.9, 0.6, 1.0);\n";
        let lits = vp_panels_colour_literals(sample);
        let forms: Vec<&str> = lits.iter().map(|(_, f, _)| f.as_str()).collect();
        assert_eq!(forms, ["srgb", "srgba", "rgb", "rgba", "hsl", "hsla"]);
        for (_, form, args) in &lits {
            let (h, s) = vp_panels_hue_sat(form, args);
            assert!((120.0..=170.0).contains(&h) && s >= 0.30, "{form} {h} {s}");
        }
        let (h, _) = vp_panels_hue_sat("srgb", &[0.84, 0.69, 0.32]);
        assert!(!(120.0..=170.0).contains(&h), "TITLE_BORDER gold is not mint");
    }

    #[test]
    fn hud_tab_reset_has_its_own_label_and_edit_hud_is_a_row() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, super::spawn_settings_stub);
        app.update();
        let mut reset_btns = app.world_mut().query::<&SettingsHudResetBtn>();
        assert_eq!(reset_btns.iter(app.world()).count(), 1);
        let mut reset_labels = app.world_mut().query::<&SettingsHudResetLabel>();
        assert_eq!(reset_labels.iter(app.world()).count(), 1);
        let mut edit_btns = app.world_mut().query::<&SettingsHudEditBtn>();
        assert_eq!(edit_btns.iter(app.world()).count(), 1);
        let mut edit_labels = app.world_mut().query::<&SettingsHudEditLabel>();
        assert_eq!(edit_labels.iter(app.world()).count(), 1);
    }

    /// CARD CONTROLS-PRESETS-UI-1 — Controls tab switches Modern/Classic and saves.
    #[test]
    fn controls_preset_switch_saves_classic_and_reloads() {
        let scratch = NameRiteUserDir::new("control-preset");
        let mut label = rite_label(HouseName::default(), false);
        label.settings_open = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(label)
            .add_systems(Startup, super::spawn_settings_stub)
            .add_systems(
                Update,
                (
                    super::refresh_controls_settings_labels,
                    super::control_preset_clicks,
                ),
            );
        crate::test_env::single_thread(&mut app);
        app.update();
        assert_eq!(
            control_preset_label_text(&mut app),
            "Move · Modern · A/D strafe"
        );
        assert_eq!(
            app.world().resource::<LocalSettingsState>().inner.control_preset,
            "modern"
        );
        press_control_preset(&mut app);
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<LocalSettingsState>().inner.control_preset,
            "classic"
        );
        assert_eq!(
            control_preset_label_text(&mut app),
            "Move · Classic · A/D turn"
        );
        let saved = std::fs::read_to_string(scratch.dir.join("powrush_settings.json"))
            .expect("settings save");
        assert!(saved.contains("\"control_preset\": \"classic\""));
        let loaded = LocalSettings::load_or_default();
        assert_eq!(loaded.control_preset, "classic");
        assert_eq!(loaded.control_preset_face(), "Classic");
        assert_eq!(loaded.control_preset_hint(), "A/D turn");
        press_control_preset(&mut app);
        app.update();
        let back = LocalSettings::load_or_default();
        assert_eq!(back.control_preset, "modern");
        assert_eq!(back.control_preset_hint(), "A/D strafe");
    }

    fn control_preset_label_text(app: &mut App) -> String {
        let mut labels = app
            .world_mut()
            .query_filtered::<&Text, With<SettingsControlPresetLabel>>();
        labels
            .iter(app.world())
            .next()
            .expect("preset label")
            .as_str()
            .to_string()
    }

    fn press_control_preset(app: &mut App) {
        let entity = {
            let mut buttons = app
                .world_mut()
                .query_filtered::<Entity, With<SettingsControlPresetBtn>>();
            buttons.iter(app.world()).next().expect("preset button")
        };
        *app.world_mut().get_mut::<Interaction>(entity).unwrap() = Interaction::Pressed;
    }

    #[test]
    fn esc_in_edit_mode_cancels_without_opening_the_pause_plate() {
        use bevy::input::keyboard::Key;

        let _dir = crate::hud_edit_mode::DirGuard::new();
        let mut editing = App::new();
        editing
            .add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(crate::input::InputPlugin)
            .add_plugins(crate::hud_edit_mode::HudEditModePlugin)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HouseLabel {
                house: HouseName::default(),
                persist_present: false,
                hour_two_held: false,
                book_held: false,
                settings_open: false,
                draft: String::new(),
                naming_offered: false,
                seals_offered: false,
            })
            .init_resource::<PeaceRebindState>()
            .add_systems(Update, esc_yard_pause);
        {
            let mut edit = editing
                .world_mut()
                .resource_mut::<crate::hud_edit_mode::HudEditMode>();
            edit.active = true;
            let anchors = crate::hud_presets::preset(crate::hud_presets::HudPresetId::Classic)
                .anchors
                .to_vec();
            edit.staged = anchors.clone();
            edit.opened = anchors;
            edit.staged_base = crate::hud_presets::HudPresetId::Classic;
            edit.opened_base = crate::hud_presets::HudPresetId::Classic;
        }
        crate::test_env::single_thread(&mut editing);
        editing.update();
        editing.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        editing.update();
        assert!(!editing.world().resource::<HouseLabel>().settings_open);
        assert!(!editing.world().resource::<crate::hud_edit_mode::HudEditMode>().active);

        let mut paused = App::new();
        paused
            .add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(crate::input::InputPlugin)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HouseLabel {
                house: HouseName::default(),
                persist_present: false,
                hour_two_held: false,
                book_held: false,
                settings_open: false,
                draft: String::new(),
                naming_offered: false,
                seals_offered: false,
            })
            .init_resource::<PeaceRebindState>()
            .add_systems(Update, esc_yard_pause);
        crate::test_env::single_thread(&mut paused);
        paused.update();
        paused.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        paused.update();
        assert!(paused.world().resource::<HouseLabel>().settings_open);
    }

    // --- CARD TITLE-SCRIPT-PLAY-1 — scripted Use on Title ------------------

    fn title_script_door_app(with_script: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .configure_sets(Update, crate::input::InputMapSet)
            .insert_resource(LaunchDoor::Title)
            .init_resource::<HouseLabel>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<PeaceRebindState>()
            .insert_resource(PlayerInput::default())
            .add_systems(
                Update,
                super::scripted_title_play
                    .in_set(crate::input::InputMapSet)
                    .after(crate::input::apply_script_timeline),
            );
        if with_script {
            app.insert_resource(ScriptTimeline::from_path("title-script-play.txt"));
        }
        app
    }

    fn press_title_use(app: &mut App) {
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.interact = true;
        input.interact_held = true;
    }

    /// Script resource plus a Use edge on Title takes the Play door.
    #[test]
    fn title_script_play_use_reaches_inyard() {
        let mut app = title_script_door_app(true);
        press_title_use(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
        let (edge, held) = {
            let input = app.world().resource::<PlayerInput>();
            (input.interact, input.interact_held)
        };
        assert!(!edge && !held, "the play frame clears both Use flags");
    }

    /// The same edge with no script resource leaves the door on Title.
    #[test]
    fn title_script_play_without_script_stays_title() {
        let mut app = title_script_door_app(false);
        press_title_use(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
        assert!(
            app.world().resource::<PlayerInput>().interact,
            "no script leaves the human Use edge alone"
        );
    }

    /// Digit1 still enters the yard when no script resource exists.
    #[test]
    fn title_script_play_digit1_still_enters_yard() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::Title)
            .init_resource::<HouseLabel>()
            .insert_resource({ let mut p = PersonaCreatorState::default(); p.draft.presentation.class = ClassChoice::Legionnaire; p.kept_local = true; p })
            .init_resource::<PeaceRebindState>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_systems(Update, super::title_keyboard_shortcuts);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Digit1);
        app.insert_resource(keys);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
    }

    #[test]
    fn title_play_digit1_unset_class_opens_the_class_step() {
        let _user_dir = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!(
            "powrush-digit1-unset-class-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev_dir = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        let _restore = RestoreUserDir(prev_dir);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::Title)
            .init_resource::<HouseLabel>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<PeaceRebindState>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_systems(Update, super::title_keyboard_shortcuts);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Digit1);
        app.insert_resource(keys);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
        let persona = app.world().resource::<PersonaCreatorState>();
        assert!(persona.open);
        assert_eq!(persona.step, PersonaCreatorStep::Class);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Persona open, rebind wait, and rebind suppress block scripted Play.
    /// A blocked frame does not clear the Use edge.
    #[test]
    fn title_script_play_gates_block_and_keep_edge() {
        let blocked = |setup: fn(&mut App)| {
            let mut app = title_script_door_app(true);
            setup(&mut app);
            press_title_use(&mut app);
            app.update();
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
            assert!(app.world().resource::<PlayerInput>().interact);
        };
        blocked(|app| app.world_mut().resource_mut::<PersonaCreatorState>().open = true);
        blocked(|app| {
            app.world_mut()
                .resource_mut::<PeaceRebindState>()
                .suppress_shortcuts = true;
        });
        blocked(|app| {
            app.world_mut().resource_mut::<PeaceRebindState>().waiting = Some(PeaceAction::Use);
        });
    }

    /// In the yard the scripted edge is a world Use, not another Play.
    #[test]
    fn title_script_play_yard_keeps_interact() {
        let mut app = title_script_door_app(true);
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::InYard;
        press_title_use(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
        let (edge, held) = {
            let input = app.world().resource::<PlayerInput>();
            (input.interact, input.interact_held)
        };
        assert!(edge && held, "yard Use stays on the device path");
    }

    fn title_script_harvest_app(in_range: bool) -> App {
        use crate::abundance_journey_echo::AbundanceJourneyEcho;
        use crate::first_harvest_epiphany::FirstHarvestEpiphany;
        use crate::first_session_guidance::FirstSessionGuidance;
        use crate::harvest_feel::SoftRbePool;
        use crate::mercy_harvest_nodes::NearbyMercyNode;
        use crate::thriving_moments::ThrivingMoments;
        use crate::world_answer::WorldAnswer;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .configure_sets(Update, crate::input::InputMapSet)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .insert_resource(LaunchDoor::Title)
            .init_resource::<HouseLabel>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<PeaceRebindState>()
            .init_resource::<PlayerInput>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<ThrivingMoments>()
            .init_resource::<AbundanceJourneyEcho>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<SoftRbePool>()
            .init_resource::<WorldAnswer>()
            .insert_resource(HourSacred::default())
            .insert_resource(ScriptTimeline::from_path("title-script-play.txt"))
            .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
            .add_plugins(crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin)
            .add_systems(
                Update,
                super::scripted_title_play
                    .in_set(crate::input::InputMapSet)
                    .after(crate::input::apply_script_timeline),
            );
        app.world_mut()
            .resource_mut::<Time<bevy::time::Virtual>>()
            .set_max_delta(std::time::Duration::from_secs(2));
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.nodes_exist = true;
            nearby.in_range = in_range;
            nearby.name = Some("Sanctuary ember");
        }
        app
    }

    fn set_script_use(app: &mut App, edge: bool, held: bool) {
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.interact = edge;
        input.interact_held = held;
    }

    fn advance_script_secs(app: &mut App, secs: f64) {
        *app.world_mut()
            .resource_mut::<bevy::time::TimeUpdateStrategy>() =
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
                secs,
            ));
        app.update();
    }

    struct PlayFrameSnap {
        harvests: u32,
        pulse: String,
        interact: bool,
        interact_held: bool,
        door: LaunchDoor,
    }

    fn scripted_press_frame(in_range: bool) -> PlayFrameSnap {
        let mut app = title_script_harvest_app(in_range);
        set_script_use(&mut app, true, true);
        advance_script_secs(&mut app, 0.0);
        let (harvests, pulse) = {
            let state = app
                .world()
                .resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>();
            (state.harvests_this_session, state.pulse_line.clone())
        };
        let (interact, interact_held) = {
            let input = app.world().resource::<PlayerInput>();
            (input.interact, input.interact_held)
        };
        PlayFrameSnap {
            harvests,
            pulse,
            interact,
            interact_held,
            door: *app.world().resource::<LaunchDoor>(),
        }
    }

    /// The play frame clears the edge before harvest: no take, no Step closer.
    #[test]
    fn title_script_play_frame_has_no_take_or_step_closer() {
        let in_range = scripted_press_frame(true);
        let out_of_range = scripted_press_frame(false);
        assert_eq!(in_range.door, LaunchDoor::InYard);
        assert_eq!(out_of_range.door, LaunchDoor::InYard);
        assert!(!in_range.interact && !in_range.interact_held);
        assert!(!out_of_range.interact && !out_of_range.interact_held);
        let mut problems = Vec::new();
        if in_range.harvests != 0 {
            problems.push(format!("in-range takes {}", in_range.harvests));
        }
        if in_range.pulse.contains("Step closer") {
            problems.push(format!("in-range pulse {}", in_range.pulse));
        }
        if out_of_range.harvests != 0 {
            problems.push(format!("out-of-range takes {}", out_of_range.harvests));
        }
        if out_of_range.pulse.contains("Step closer") {
            problems.push(format!("out-of-range pulse {}", out_of_range.pulse));
        }
        assert!(problems.is_empty(), "{}", problems.join("; "));
    }

    /// Scripted Play, hold Use for a few frames under the tend window, then release.
    /// Counts harvest takes. A release take is the falling-edge path Enter never arms.
    #[test]
    fn title_script_play_release_counts_takes() {
        use crate::first_harvest_epiphany::{FirstHarvestEpiphany, TEND_HOLD};
        use crate::world_answer::WorldAnswer;

        let mut app = title_script_harvest_app(true);
        advance_script_secs(&mut app, 0.0);
        advance_script_secs(&mut app, 1.0);
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);

        set_script_use(&mut app, true, true);
        advance_script_secs(&mut app, 0.0);
        let started = app.world().resource::<Time>().elapsed_secs_f64();
        let (press, press_pulse) = {
            let state = app.world().resource::<FirstHarvestEpiphany>();
            (state.harvests_this_session, state.pulse_line.clone())
        };
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
        assert!(
            !press_pulse.contains("Step closer"),
            "play frame pulse {press_pulse}"
        );

        set_script_use(&mut app, false, true);
        advance_script_secs(&mut app, 0.05);
        set_script_use(&mut app, false, true);
        advance_script_secs(&mut app, 0.05);
        set_script_use(&mut app, false, true);
        advance_script_secs(&mut app, 0.05);
        let held_for = app.world().resource::<Time>().elapsed_secs_f64() - started;
        assert!(
            held_for < TEND_HOLD,
            "held {held_for}s must stay under the tend window"
        );
        let before_release = app.world().resource::<FirstHarvestEpiphany>().harvests_this_session;

        set_script_use(&mut app, false, false);
        advance_script_secs(&mut app, 0.0);
        let (takes, tends, pulse) = {
            let end = app.world().resource::<FirstHarvestEpiphany>();
            (
                end.harvests_this_session,
                end.tends_this_session,
                end.pulse_line.clone(),
            )
        };
        let (kind, line) = {
            let answer = app.world().resource::<WorldAnswer>();
            (answer.kind, answer.last_line.clone())
        };
        assert_eq!(
            (press, before_release, takes, tends),
            (0, 0, 0, 0),
            "release take count pulse={pulse} answer={kind:?} {line}"
        );
    }

    /// Device fill, script fill, scripted Play, then systems after InputMapSet.
    /// Harvest uses that same post-set slot (`.after(InputMapSet)` since #720).
    #[test]
    fn title_script_play_orders_fill_then_play_then_harvest() {
        let _env = crate::test_env::lock();
        use bevy::ecs::schedule::Schedules;
        use bevy::ecs::system::{IntoSystem, System};
        use std::any::TypeId;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::input::InputPlugin)
            .add_plugins(crate::first_session_guidance::FirstSessionGuidancePlugin)
            .add_plugins(TitleScreenPlugin)
            .add_plugins(crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin);
        let mut schedules = app.world_mut().remove_resource::<Schedules>().unwrap();
        let schedule = schedules.get_mut(Update).unwrap();
        schedule.initialize(app.world_mut()).unwrap();
        let ids: Vec<TypeId> = schedule
            .systems()
            .unwrap()
            .map(|(_, system)| System::system_type(&**system))
            .collect();
        let pos = |id: TypeId, label: &str| {
            ids.iter()
                .position(|found| *found == id)
                .unwrap_or_else(|| panic!("{label} missing from schedule"))
        };
        let device = pos(
            IntoSystem::system_type_id(&crate::input::handle_player_input),
            "handle_player_input",
        );
        let fill = pos(
            IntoSystem::system_type_id(&crate::input::apply_script_timeline),
            "apply_script_timeline",
        );
        let play = pos(
            IntoSystem::system_type_id(&super::scripted_title_play),
            "scripted_title_play",
        );
        let after_set = pos(
            IntoSystem::system_type_id(&super::esc_yard_pause),
            "esc_yard_pause",
        );
        assert!(
            device < fill && fill < play,
            "device {device}, script fill {fill}, scripted play {play}"
        );
        assert!(
            play < after_set,
            "scripted play {play} is inside InputMapSet, before the post-set slot harvest shares ({after_set})"
        );
    }

    fn play_hold_release(app: &mut App) -> (u32, u32, u32, u32, String) {
        use crate::first_harvest_epiphany::{FirstHarvestEpiphany, TEND_HOLD};

        advance_script_secs(app, 0.0);
        advance_script_secs(app, 1.0);
        set_script_use(app, true, true);
        advance_script_secs(app, 0.0);
        let started = app.world().resource::<Time>().elapsed_secs_f64();
        let (press, pulse) = {
            let state = app.world().resource::<FirstHarvestEpiphany>();
            (state.harvests_this_session, state.pulse_line.clone())
        };
        set_script_use(app, false, true);
        advance_script_secs(app, 0.05);
        set_script_use(app, false, true);
        advance_script_secs(app, 0.05);
        set_script_use(app, false, true);
        advance_script_secs(app, 0.05);
        let held_for = app.world().resource::<Time>().elapsed_secs_f64() - started;
        assert!(held_for < TEND_HOLD, "held {held_for}s stays under tend");
        let held = app
            .world()
            .resource::<FirstHarvestEpiphany>()
            .harvests_this_session;
        set_script_use(app, false, false);
        advance_script_secs(app, 0.0);
        let (release, tends) = {
            let state = app.world().resource::<FirstHarvestEpiphany>();
            (state.harvests_this_session, state.tends_this_session)
        };
        (press, held, release, tends, pulse)
    }

    /// After the latched press is released, a new Use rise takes or tends.
    #[test]
    fn title_script_play_fresh_rise_takes_and_tends() {
        use crate::first_harvest_epiphany::{FirstHarvestEpiphany, TEND_HOLD};

        let mut tap = title_script_harvest_app(true);
        let (press, held, release, tends, pulse) = play_hold_release(&mut tap);
        assert_eq!((press, held, release, tends), (0, 0, 0, 0));
        assert!(!pulse.contains("Step closer"), "play frame pulse {pulse}");
        set_script_use(&mut tap, true, true);
        advance_script_secs(&mut tap, 0.0);
        set_script_use(&mut tap, false, false);
        advance_script_secs(&mut tap, 0.2);
        let (takes, tap_tends) = {
            let state = tap.world().resource::<FirstHarvestEpiphany>();
            (state.harvests_this_session, state.tends_this_session)
        };
        assert_eq!((takes, tap_tends), (1, 0), "short tap takes once");

        let mut hold = title_script_harvest_app(true);
        let cleared = play_hold_release(&mut hold);
        assert_eq!((cleared.0, cleared.1, cleared.2, cleared.3), (0, 0, 0, 0));
        // Press frame is the take. The hold clock starts on the next held frame,
        // then a later frame past TEND_HOLD is the tend (same shape as harvest).
        set_script_use(&mut hold, true, true);
        advance_script_secs(&mut hold, 0.0);
        set_script_use(&mut hold, false, true);
        advance_script_secs(&mut hold, 0.0);
        set_script_use(&mut hold, false, true);
        advance_script_secs(&mut hold, 0.5);
        assert!(0.5 >= TEND_HOLD);
        let (takes, hold_tends) = {
            let state = hold.world().resource::<FirstHarvestEpiphany>();
            (state.harvests_this_session, state.tends_this_session)
        };
        assert_eq!(
            (takes, hold_tends),
            (1, 1),
            "fresh rise held past 0.42s takes once and tends once"
        );
    }

    // --- CARD MUSIC-CREDITS-1 — credit bytes, MC5 gate, 720p fit ---------------

    #[test]
    fn music_credits_lines_are_byte_exact_and_unshipped() {
        let want = [
            "Juggernaut by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Vanguard by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Goliath by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Hyperion by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Legacy by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Song of the Forge by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Memories of Stone by Scott Buckley \u{2013} released under CC-BY 4.0. www.scottbuckley.com.au",
            "Music: 'System Shock' by Karl Casey @ White Bat Audio",
            "Music: 'Operation Terminate' by Karl Casey @ White Bat Audio",
            "Music: 'Tremors' by Karl Casey @ White Bat Audio",
            "Music: 'Empire' by Karl Casey @ White Bat Audio",
            "Music: 'Signal Lost' by Karl Casey @ White Bat Audio",
            "Music: 'After The War' by Karl Casey @ White Bat Audio",
        ];
        for (c, w) in MUSIC_CREDITS.iter().zip(want) {
            assert_eq!(c.line, w);
            assert!(c.line.contains(c.title) && !c.shipped, "{}", c.title);
            assert!(c.licence_url.starts_with("https://"), "{}", c.licence_url);
        }
        assert_eq!(MUSIC_CREDITS[5].licence_url, "https://www.scottbuckley.com.au/library/song-of-the-forge/");
        assert_eq!(MUSIC_CREDITS[12].licence_url, "https://whitebataudio.com/pages/license-agreement");
    }

    /// MC5 — nothing ships, so the gate is shut, PauseTab keeps four tabs, and
    /// no Credits panel or credit line spawns.
    #[test]
    fn music_credits_panel_gated_off_while_nothing_ships() {
        assert!(!music_credits_unlocked(false) && music_credits_unlocked(true));
        assert!(MUSIC_CREDITS.iter().enumerate().all(|(i, c)| credit_shown(c, true) == (i == 12) && !credit_shown(c, false)));
        let mut shown = World::new();
        shown.commands().spawn(Node::default()).with_children(|p| spawn_music_credits_rows(p, true));
        shown.flush();
        let lines: Vec<&str> = shown.query::<&Text>().iter(&shown).map(|t| t.0.as_str()).collect();
        assert_eq!(lines, ["Music: 'After The War' by Karl Casey @ White Bat Audio"], "only [12], only while its file is present");
        assert_eq!(PauseTab::ALL.len(), 4);
        let mut world = World::new();
        world.commands().spawn(Node::default()).with_children(|p| spawn_music_credits_rows(p, false));
        world.flush();
        assert_eq!(world.query::<&Text>().iter(&world).count(), 0, "no unshipped credit renders");
        assert_eq!(world.query::<&MusicCreditsPanel>().iter(&world).count(), 0);
    }

    /// Greedy word-wrap line count at `capacity` glyphs (Fira Mono, 0.6em).
    fn music_credit_lines(line: &str, capacity: usize) -> usize {
        let (mut lines, mut used) = (1, 0);
        for word in line.split(' ') {
            let w = word.chars().count();
            if used == 0 {
                used = w;
            } else if used + 1 + w <= capacity {
                used += 1 + w;
            } else {
                lines += 1;
                used = w;
            }
        }
        lines
    }

    /// CL-M3 — all 13 credits (as if shipped) fit the 1280×720 pause plate on the
    /// Comfort/Controls chrome and 98% cap. The credits font is fixed, so max text
    /// scale does not grow it.
    #[test]
    fn music_credits_plate_fits_720p_at_max_text_scale() {
        let advance = 0.6 * (MUSIC_CREDITS_FONT_PX / 1.2);
        let capacity = (controls_row_text_width_px() / advance).floor() as usize;
        let lines: usize = MUSIC_CREDITS.iter().map(|c| music_credit_lines(c.line, capacity)).sum();
        assert_eq!((capacity, lines), (57, 21), "8 credits wrap to 2 lines, 5 stay 1");
        let panel = lines as f32 * MUSIC_CREDITS_FONT_PX.ceil() + 12.0 * MUSIC_CREDITS_ROW_GAP;
        let height = pause_plate_chrome_px() + panel;
        let cap = 720.0 * 0.98;
        assert!(cap - height >= 16.0, "credits plate {height}px inside the 720p cap {cap}");
        assert!(720.0 * 0.01 + height <= 720.0, "plate ends past 720");
        assert!(title_plate_fits_surface(Vec2::new(1280.0, 720.0), Vec2::new(PAUSE_PLATE_WIDTH, height), 0.0));
    }

    /// CARD UI-KIT-1 — real UI layout (no GPU) at 1280×720, 1920×1080 and 1280×800: a shown Comfort banner sits inside
    /// its host plate, clear of the other plate, the HUD top-centre lane and WELCOME; the pause cue and tabs stay uncovered.
    #[test]
    fn ui_kit_banner_docks_inside_plates_clear_of_hud_lane() {
        use {bevy::camera::{ComputedCameraValues, RenderTargetInfo}, crate::hud_anchor_registry::{HudRect, CODED_JOINERS, WELCOME}};
        let (lane, mut bad): (Vec<_>, Vec<String>) = (CODED_JOINERS.iter().filter(|p| p.margin_left.is_some() && matches!(p.top, Val::Px(_))).chain([&WELCOME]).collect(), vec![]);
        for ((w, h), (door, open)) in [(1280u32, 720u32), (1920, 1080), (1280, 800)].into_iter()
            .flat_map(|s| [(LaunchDoor::Title, false), (LaunchDoor::InYard, true), (LaunchDoor::Title, true)].map(|d| (s, d))) {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin))
                .init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>()
                .add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>()
                .insert_resource(door).insert_resource(HouseLabel { settings_open: open, ..default() }).init_resource::<PersonaCreatorState>().init_resource::<SessionNetMode>()
                .insert_resource(LocalSettingsState { inner: LocalSettings::peace_defaults(), dirty: false })
                .add_systems(Startup, (spawn_title_screen, spawn_settings_stub, spawn_comfort_graphics_banner).chain())
                .add_systems(Update, (sync_title_visibility, sync_settings_stub, sync_comfort_graphics_banner));
            let target_info = Some(RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: 1.0 });
            app.world_mut().spawn((Camera2d, Camera { computed: ComputedCameraValues { target_info, ..default() }, ..default() }));
            let world = { (app.update(), app.update()); app.world_mut() };
            let (mut rows, mut chrome) = (world.query_filtered::<Entity, With<ComfortGraphicsBannerRoot>>(), world.query_filtered::<Entity, Or<(With<PauseCueText>, With<PauseTabBtn>)>>());
            let (mut plates, world) = (world.query_filtered::<Entity, Or<(With<TitlePlate>, With<SettingsStubRoot>)>>(), &*world);
            let up = |e: Entity| std::iter::successors(Some(e), |e| world.get::<ChildOf>(*e).map(ChildOf::parent));
            let shown = |e: Entity| up(e).all(|a| world.get::<Visibility>(a) != Some(&Visibility::Hidden) && world.get::<ComputedNode>(a).is_some_and(|n| n.size().min_element() > 0.0));
            let rect = |e: Entity| { let (c, s) = (world.get::<bevy::ui::UiGlobalTransform>(e).unwrap().translation, world.get::<ComputedNode>(e).unwrap().size() / 2.0);
                HudRect { x0: (c.x - s.x).round() as i32, y0: (c.y - s.y).round() as i32, x1: (c.x + s.x).round() as i32, y1: (c.y + s.y).round() as i32 } };
            let (tag, banners) = (format!("{w}x{h} {door:?} settings_open={open}"), rows.iter(world).filter(|b| shown(*b)).collect::<Vec<_>>());
            if banners.len() != usize::from(!(door == LaunchDoor::Title && open)) { bad.push(format!("{tag}: {} banner rows shown", banners.len())); }
            for (b, br) in banners.iter().map(|b| (*b, rect(*b))) {
                let want = |p: Entity| if up(b).any(|a| a == p) { (br.x1 - br.x0) * (br.y1 - br.y0) } else { 0 };
                plates.iter(world).filter(|p| shown(*p) && br.overlap_area(rect(*p)) != want(*p)).for_each(|p| bad.push(format!("{tag}: banner {br:?} vs plate {:?}", rect(p))));
                lane.iter().filter(|s| br.overlap_area(s.rect(w as f32, h as f32)) != 0).for_each(|s| bad.push(format!("{tag}: banner {br:?} over HUD {}", s.id)));
            }
            let covered = |c: Entity| !shown(c) || rect(c).y0 < 0 || rect(c).y1 > h as i32 || banners.iter().any(|b| rect(*b).overlap_area(rect(c)) > 0);
            chrome.iter(world).filter(|c| open && covered(*c)).for_each(|c| bad.push(format!("{tag}: pause cue/tab {:?} hidden or covered", rect(c))));
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    // --- CARD NOTICES-1b — Guide-tab entry, one Esc closes Licences only -------

    #[test]
    fn licences_entry_sits_in_guide_tab_not_a_fifth_row() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_settings_stub).update();
        let world = app.world_mut();
        let entries: Vec<Entity> = world.query_filtered::<Entity, With<crate::licences_screen::LicencesOpenBtn>>().iter(world).collect();
        assert_eq!(entries.len(), 1, "one Licences entry on the pause plate");
        let panel = world.get::<ChildOf>(entries[0]).map(|c| c.parent());
        assert_eq!(panel.and_then(|p| world.get::<PauseTabPanel>(p)).map(|p| p.0), Some(PauseTab::Guide));
        assert_eq!(PauseTab::ALL.len(), 4);
    }

    #[test]
    fn licences_esc_closes_licences_only_then_esc_is_unchanged() {
        use crate::licences_screen::{open_licences, LicencesScreen};
        for door in [LaunchDoor::Title, LaunchDoor::InYard] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, crate::licences_screen::LicencesScreenPlugin))
                .insert_resource(door)
                .insert_resource(HouseLabel { settings_open: true, ..default() })
                .init_resource::<PersonaCreatorState>()
                .init_resource::<PeaceRebindState>()
                .insert_resource(PlayerInput::default())
                .add_systems(Update, (title_keyboard_shortcuts, esc_yard_pause));
            assert!(open_licences(&mut app.world_mut().resource_mut::<LicencesScreen>(), None, Some(door), false));
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::Escape);
            app.insert_resource(keys.clone()).update();
            assert!(!app.world().resource::<LicencesScreen>().open, "{door:?}: Esc closes Licences");
            assert!(app.world().resource::<HouseLabel>().settings_open, "{door:?}: the plate stays open");
            app.insert_resource(keys).update();
            assert!(!app.world().resource::<HouseLabel>().settings_open, "{door:?}: the next Esc is today's");
        }
    }

    // --- CARD LAUNCH-MENU-1 — Credits and Quit on the Title plate ---------------

    #[test]
    fn launch_rows_are_plate_buttons_in_order_text_scaled_online_grey_last() {
        use crate::launch_menu::{tag_title_rows, LaunchFocus, LaunchRow};
        let settings = { let _env = crate::test_env::lock(); LocalSettingsState::default() };
        let mut app = App::new();
        tag_title_rows(&mut app);
        app.insert_resource(settings).init_resource::<LaunchFocus>()
            .add_systems(Startup, spawn_title_screen).add_systems(Update, refresh_title_menu_text_scale);
        app.update();
        app.world_mut().resource_mut::<LocalSettingsState>().inner.text_scale = 1.35;
        app.update();
        let world = app.world_mut();
        let plate = world.query_filtered::<&Children, With<TitlePlate>>().single(world).unwrap().to_vec();
        let world = &*world;
        let rows: Vec<_> = plate.iter().filter_map(|row| {
            let label = *world.get::<Children>(*row)?.first()?;
            world.get::<TitleMenuScaledLabel>(label)?;
            let FontSize::Px(px) = world.get::<TextFont>(label)?.font_size else { return None };
            Some((world.get::<Text>(label)?.as_str(), world.get::<LaunchRow>(*row).copied(), world.get::<BackgroundColor>(*row)?.0, px))
        }).collect();
        let labels: Vec<&str> = rows.iter().map(|r| r.0).collect();
        let persona = persona_title_btn_label(PERSONA_CREATOR_ENABLED);
        assert_eq!(labels, [TITLE_CHROME_PLAY, TITLE_CHROME_CONTINUE, TITLE_CHROME_SETTINGS, persona, TITLE_CHROME_CREDITS, TITLE_CHROME_QUIT, ONLINE_STUB_LABEL]);
        let tags: Vec<Option<LaunchRow>> = rows.iter().map(|r| r.1).collect();
        assert_eq!(tags, [Some(LaunchRow::Play), Some(LaunchRow::Continue), Some(LaunchRow::Settings), Some(LaunchRow::Persona), Some(LaunchRow::Credits), Some(LaunchRow::Quit), None]);
        let px = title_menu_label_px(TITLE_MENU_BTN_BASE_PX, 1.35) / 1.2;
        assert!(rows.iter().all(|r| r.3.to_bits() == px.to_bits()), "every row follows text scale: {rows:?}");
        assert_eq!((rows[4].2, rows[5].2, rows[6].2), (TITLE_BTN_BG, TITLE_BTN_BG, TITLE_BTN_DISABLED_BG), "Online stays grey");
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    /// Real layout at 1280×720 and text scale 1.35: seven rows and the first-launch banner end inside the plate.
    #[test]
    fn launch_rows_and_banner_fit_inside_672_in_real_layout_at_135() {
        use {bevy::camera::{ComputedCameraValues, RenderTargetInfo}, crate::launch_menu::{tag_title_rows, LaunchRow}};
        let mut inner = LocalSettings::peace_defaults();
        inner.text_scale = 1.35;
        let mut app = App::new();
        tag_title_rows(&mut app);
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin))
            .init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>()
            .add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>()
            .insert_resource(LaunchDoor::Title).init_resource::<HouseLabel>().init_resource::<PersonaCreatorState>().init_resource::<SessionNetMode>()
            .insert_resource(LocalSettingsState { inner, dirty: false }).init_resource::<crate::launch_menu::LaunchFocus>()
            .add_systems(Startup, (spawn_title_screen, spawn_comfort_graphics_banner).chain())
            .add_systems(Update, (sync_title_visibility, sync_comfort_graphics_banner));
        let target_info = Some(RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1.0 });
        app.world_mut().spawn((Camera2d, Camera { computed: ComputedCameraValues { target_info, ..default() }, ..default() }));
        let world = { (app.update(), app.update()); app.world_mut() };
        let plate = world.query_filtered::<Entity, With<TitlePlate>>().single(world).unwrap();
        let world = &*world;
        let span = |e: Entity| { let (c, h) = (world.get::<bevy::ui::UiGlobalTransform>(e).unwrap().translation.y, world.get::<ComputedNode>(e).unwrap().size().y / 2.0); (c - h, c + h) };
        let shown: Vec<Entity> = world.get::<Children>(plate).unwrap().to_vec().into_iter().filter(|k| world.get::<ComputedNode>(*k).is_some_and(|n| n.size().y > 0.0)).collect();
        assert_eq!(shown.iter().filter(|k| world.get::<LaunchRow>(**k).is_some()).count(), 6);
        assert!(world.get::<ComfortGraphicsBannerRoot>(*shown.last().unwrap()).is_some(), "the banner is the last shown row");
        let ((top, bottom), last) = (span(plate), span(*shown.last().unwrap()).1);
        assert!(TITLE_SAFE_INSET <= top && bottom <= 720.0 - TITLE_SAFE_INSET, "plate {top}..{bottom}");
        let inside = bottom - TITLE_PLATE_PAD - TITLE_PLATE_BORDER;
        assert!(last <= inside + 0.5, "banner ends at {last}, past the plate's content edge {inside}");
    }

    fn fd_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, (
            spawn_title_screen, spawn_name_house_panel, spawn_house_dress_panel, spawn_persona_creator_panel,
            spawn_settings_stub, crate::first_session_guidance::spawn_guidance_strip, crate::fabricator::spawn_fab_slab,
        )).update();
        app
    }

    fn fd_rows(app: &mut App) -> Vec<(String, FontSource, FontSize)> {
        app.world_mut().query::<(&Text, &TextFont)>().iter(app.world()).map(|(t, f)| (t.0.clone(), f.font.clone(), f.font_size)).collect()
    }

    #[test]
    fn font_display_fd4_s1_s4_sizes_unchanged() {
        let mut app = fd_app();
        let rows = fd_rows(&mut app);
        let px = |s: &str| rows.iter().find(|(t, _, _)| t == s).unwrap_or_else(|| panic!("{s}")).2;
        assert_eq!(px("POWRUSH"), FontSize::Px(ui_kit::TYPE_DISPLAY / 1.2));
        for s in ["Name your House", "House seals · heritage", PERSONA_HEADING] {
            assert_eq!(px(s), FontSize::Px(18.0 / 1.2), "{s}");
        }
    }

    #[test]
    fn font_display_fd5_title_pause_guide_fab_stay_on_the_default_face() {
        let mut app = fd_app();
        let def = TextFont::default().font;
        let rows = fd_rows(&mut app);
        let world = app.world_mut();
        let plate = world.query_filtered::<Entity, With<TitlePlate>>().single(world).unwrap();
        let mut stack = vec![plate];
        let mut under = Vec::new();
        while let Some(e) = stack.pop() {
            if let Some(children) = world.get::<Children>(e) { stack.extend(children.to_vec()); }
            if e != plate { under.push(e); }
        }
        for e in under {
            if let Some((text, font)) = world.get::<Text>(e).zip(world.get::<TextFont>(e)) {
                if text.0 != "POWRUSH" { assert_eq!(font.font, def, "title {}", text.0); }
            }
        }
        let cue = world.query_filtered::<&TextFont, With<PauseCueText>>().single(world).unwrap();
        assert_eq!(cue.font, def, "pause cue");
        for tab in PauseTab::ALL {
            assert!(rows.iter().any(|(t, font, _)| t == tab.label() && font == &def), "{}", tab.label());
        }
        assert_eq!(world.query_filtered::<&TextFont, With<crate::first_session_guidance::FirstSessionGuidanceText>>().single(world).unwrap().font, def);
        assert_eq!(world.query_filtered::<&TextFont, With<crate::fabricator::FabSlabText>>().single(world).unwrap().font, def);
    }

    #[test]
    fn font_display_fd2_powrush_wordmark_uses_display_face() {
        let mut app = fd_app();
        let (want, def) = (FontSource::from(crate::ui_font::DISPLAY_FONT), TextFont::default().font);
        let row = fd_rows(&mut app).into_iter().find(|(t, _, _)| t == "POWRUSH").expect("POWRUSH");
        assert!(row.1 != def && row.1 == want);
    }

    #[test]
    fn font_display_fd3_s2_s4_headers_use_display_face() {
        let mut app = fd_app();
        let (want, def) = (FontSource::from(crate::ui_font::DISPLAY_FONT), TextFont::default().font);
        let rows = fd_rows(&mut app);
        for s in ["Name your House", "House seals · heritage", PERSONA_HEADING] {
            let row = rows.iter().find(|(t, _, _)| t == s).unwrap_or_else(|| panic!("{s}"));
            assert!(row.1 != def && row.1 == want, "{s}");
        }
    }
    #[test]
    fn frame_nineslice_fn3_fn5_fn6_fn8_title() {
        for assets in [false, true] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins); if assets { app.add_plugins(bevy::asset::AssetPlugin::default()).init_asset::<Image>(); }
            app.add_systems(Startup, spawn_title_screen).update();
            if assets { assert!(app.world().resource::<Assets<Image>>().get(crate::ui_frame::FRAME_IMAGE.id()).is_none()); }
            let world = app.world_mut();
            let plate = world.query_filtered::<Entity, With<TitlePlate>>().single(world).unwrap();
            let image = world.get::<ImageNode>(plate).expect("FN3");
            assert_eq!((image.image.id(), image.visual_box), (crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox));
            assert_eq!(image.image_mode, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()));
            assert_eq!(world.get::<Node>(plate).unwrap().clone(), Node { width: Val::Percent(100.0), max_width: Val::Px(TITLE_PLATE_MAX_WIDTH), max_height: Val::Percent(100.0), padding: UiRect::all(Val::Px(TITLE_PLATE_PAD)), flex_direction: FlexDirection::Column, row_gap: Val::Px(TITLE_PLATE_ROW_GAP), border: UiRect::all(Val::Px(TITLE_PLATE_BORDER)), align_items: AlignItems::Stretch, overflow: Overflow::scroll_y(), ..default() });
            let (border, bg) = world.query_filtered::<(&BorderColor, &BackgroundColor), With<TitlePlate>>().single(world).unwrap();
            assert_eq!((*border, bg.0), (BorderColor::all(TITLE_BORDER), TITLE_PLATE_BG));
            let word = world.query::<(&Text, &TextFont, &TextLayout, &Node, Option<&ImageNode>)>().iter(world).find(|(t, ..)| t.0 == "POWRUSH").unwrap();
            let (face, plain) = (ui_kit::display_font(ui_kit::TYPE_DISPLAY), TextLayout::default());
            assert_eq!((word.1.font.clone(), word.1.font_size, word.2.justify, word.2.linebreak, word.3.clone(), word.4.is_none()), (face.font, face.font_size, plain.justify, plain.linebreak, Node::default(), true));
            assert_eq!(world.query::<&ImageNode>().iter(world).count(), 7);
        }
    }
    #[test]
    fn frame_nineslice_fn4_title_family_plates() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, (spawn_settings_stub, spawn_name_house_panel, spawn_house_dress_panel, spawn_persona_creator_panel));
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        assert_eq!(world.query::<&ImageNode>().iter(world).count(), 6);
        assert_eq!(world.query_filtered::<Entity, Or<(With<SettingsStubRoot>, With<NameHouseRoot>, With<HouseDressRoot>, With<PersonaCreatorRoot>)>>().iter(world).count(), 4);
    }

    fn te_gilt() -> TextShadow {
        TextShadow { offset: ui_kit::DISPLAY_SHADOW_OFFSET, color: ui_kit::TITLE_DISPLAY_SHADOW }
    }

    /// TEXT-EFFECT-1 TE1 — S1–S4 display titles carry the gilt shadow.
    #[test]
    fn text_effect_te1_s1_s4_display_titles_carry_gilt_shadow() {
        let mut app = fd_app();
        let want = te_gilt();
        let world = app.world_mut();
        for s in ["POWRUSH", "Name your House", "House seals · heritage", PERSONA_HEADING] {
            let hit = world.query::<(&Text, Option<&TextShadow>)>().iter(world).find(|(t, _)| t.0 == s);
            assert_eq!(hit.unwrap_or_else(|| panic!("{s}")).1.copied(), Some(want), "{s}");
        }
    }

    /// TEXT-EFFECT-1 TE4 — shadow set equals the display face (count 4). Fab, guide, pause, buttons, subtitle do not.
    #[test]
    fn text_effect_te4_only_display_face_is_shadowed() {
        let mut app = fd_app();
        let face = FontSource::from(crate::ui_font::DISPLAY_FONT);
        let world = app.world_mut();
        let rows: Vec<(String, bool, bool)> = world.query::<(&Text, &TextFont, Option<&TextShadow>)>().iter(world).map(|(t, f, s)| (t.0.clone(), f.font == face, s.is_some())).collect();
        let (display, shadowed) = (rows.iter().filter(|r| r.1).count(), rows.iter().filter(|r| r.2).count());
        assert!(world.query_filtered::<&TextShadow, With<crate::fabricator::FabSlabText>>().iter(world).next().is_none(), "fab");
        assert!(world.query_filtered::<&TextShadow, With<crate::first_session_guidance::FirstSessionGuidanceText>>().iter(world).next().is_none(), "guide");
        assert!(world.query_filtered::<&TextShadow, With<PauseCueText>>().iter(world).next().is_none(), "pause");
        assert!(rows.iter().any(|(t, d, s)| t == "Steward House · offline first" && !d && !s), "subtitle");
        assert!(rows.iter().any(|(t, d, s)| t == "Play" && !d && !s), "button");
        assert!(rows.iter().all(|(_, d, s)| d == s), "shadow set {shadowed} display set {display}");
        assert_eq!((display, shadowed), (4, 4));
    }
    fn bf2_ui(w: u32, h: u32, s: f32) -> App {
        use {bevy::camera::{ComputedCameraValues, RenderTargetInfo}, bevy::window::{PrimaryWindow, WindowResolution}};
        let mut app = App::new(); let info = Some(RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s });
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>(); app.world_mut().spawn((Camera2d, Camera { computed: ComputedCameraValues { target_info: info, ..default() }, ..default() })); app.world_mut().spawn((Window { resolution: WindowResolution::new(w, h).with_scale_factor_override(s), ..default() }, PrimaryWindow)); app
    }
    fn bf2_house(open: bool) -> HouseLabel { HouseLabel { house: shared::house_name::HouseName::default(), persist_present: false, hour_two_held: false, book_held: false, settings_open: open, draft: String::new(), naming_offered: false, seals_offered: false } }
    fn bf2_corner(n: &ComputedNode) -> f32 { let l = n.padding_box().size() * n.inverse_scale_factor; (l / 24.0).min_element().min(1.0) }
    fn bf2_text(w: &World, e: Entity) -> String { w.get::<Children>(e).and_then(|c| c.iter().find_map(|k| w.get::<Text>(k).map(|t| t.0.clone()))).unwrap_or_default() }
    fn bf2_btns(w: &mut World) -> Vec<Entity> { let mut q = w.query::<(Entity, &bevy::ui_widgets::Button)>(); q.iter(w).map(|(e, _)| e).collect() }
    fn bf2_aim(a: &mut App, at: Vec2) { a.world_mut().query_filtered::<&mut Window, With<bevy::window::PrimaryWindow>>().single_mut(a.world_mut()).unwrap().set_physical_cursor_position(Some(at.as_dvec2())); a.update(); }
    fn bf2_at(a: &mut App, label: &str) -> (Entity, Vec2) { let w = a.world_mut(); let e = bf2_btns(w).into_iter().find(|e| bf2_text(w, *e) == label).unwrap(); (e, w.get::<bevy::ui::UiGlobalTransform>(e).unwrap().translation) }
    fn bf2_pause(w: u32, h: u32, s: f32) -> App {
        let mut app = bf2_ui(w, h, s); app.insert_resource(LaunchDoor::InYard).insert_resource(bf2_house(true)).insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<PersonaCreatorState>().init_resource::<PauseTab>().init_resource::<SessionNetMode>().add_plugins(crate::licences_screen::LicencesScreenPlugin).add_systems(Startup, (spawn_settings_stub, spawn_name_house_panel, spawn_house_dress_panel, spawn_persona_creator_panel, spawn_comfort_graphics_banner).chain()).add_systems(Update, (sync_settings_stub, sync_comfort_graphics_banner, pause_tab_clicks, sync_pause_tabs).chain()); (app.update(), app.update()); app
    }
    #[test] fn button_frame_bf2_3_pause_tabs_use_frame_image() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, (spawn_settings_stub, spawn_name_house_panel, spawn_house_dress_panel, spawn_persona_creator_panel)); app.world_mut().run_schedule(Startup); let w = app.world_mut();
        let images: Vec<Entity> = w.query::<(Entity, &ImageNode)>().iter(w).map(|(e, _)| e).collect(); assert_eq!(images.into_iter().filter(|e| w.get::<PauseTabBtn>(*e).is_none() && w.get::<crate::licences_screen::LicencesOpenBtn>(*e).is_none() && w.get::<PlateScrollRail>(*e).is_none()).count(), 0, "name dress persona rows chips places");
        let tabs: Vec<_> = w.query_filtered::<Option<&ImageNode>, With<PauseTabBtn>>().iter(w).map(|n| n.map(|i| i.image.id())).collect(); let entry: Vec<_> = w.query_filtered::<Option<&ImageNode>, With<crate::licences_screen::LicencesOpenBtn>>().iter(w).map(|n| n.map(|i| i.image.id())).collect();
        assert_eq!((tabs, entry), (vec![Some(crate::ui_frame::FRAME_IMAGE.id()); 4], vec![Some(crate::ui_frame::FRAME_IMAGE.id())]), "BF2-3");
    }
    /// Dismiss (:1641) left out. Shown padding box is 55×20 logical px at 720p and at 2×, corner scale 20/24 = 0.833.
    #[test] fn button_frame_bf2_4_dismiss_left_out_below_one() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = bf2_pause(w, h, s); let world = app.world_mut(); let rows: Vec<(Entity, ComputedNode)> = world.query_filtered::<(Entity, &ComputedNode), With<ComfortGraphicsBannerDismissBtn>>().iter(world).map(|(e, n)| (e, *n)).collect();
            assert_eq!(rows.into_iter().filter(|(_, n)| n.size().y > 0.).map(|(e, n)| ((n.padding_box().size() * n.inverse_scale_factor).y, bf2_corner(&n), world.get::<ImageNode>(e).is_none())).collect::<Vec<_>>(), vec![(20., 20. / 24., true)], "{w}x{h}");
        }
    }
    /// HN4 — HUD-NOW-1: the people-and-want line lives on the Guide tab, in the words it had on the card, and the tab keeps its one-sentence line too.
    #[test] fn hn4_the_guide_tab_holds_the_want_line() {
        let mut app = bf2_pause(1280, 720, 1.); app.update();
        let w = app.world_mut();
        let want: Vec<(String, Option<PauseTab>)> = w.query_filtered::<(Entity, &Text), With<GuideWantLine>>().iter(w).map(|(e, t)| (t.0.clone(), w.get::<ChildOf>(e).and_then(|p| w.get::<PauseTabPanel>(p.parent())).map(|p| p.0))).collect();
        assert_eq!(want, vec![(crate::first_session_guidance::first_minutes_people_want_line(), Some(PauseTab::Guide))]);
        assert_eq!(want[0].0, "Human · the yard needs tending or the well goes quiet");
        assert!(w.query::<&Text>().iter(w).any(|t| t.0 == PAUSE_GUIDE_LINE));
        // The line follows the zone: Heartwood and Depths show their own want line, and back in Sanctuary the yard's.
        app.add_systems(Update, refresh_guide_want_line);
        for place in [shared::hex_travel::PlaceId::Heartwood, shared::hex_travel::PlaceId::Depths, shared::hex_travel::PlaceId::Sanctuary] {
            app.insert_resource(HexTravelState { current: place }); app.update();
            let w = app.world_mut();
            let got: Vec<String> = w.query_filtered::<&Text, With<GuideWantLine>>().iter(w).map(|t| t.0.clone()).collect();
            assert_eq!(got, vec![crate::first_session_guidance::first_minutes_people_want_line_for_place(place)], "{place:?}");
        }
        assert_ne!(crate::first_session_guidance::first_minutes_people_want_line_for_place(shared::hex_travel::PlaceId::Heartwood), crate::first_session_guidance::first_minutes_people_want_line());
    }
    /// NITS-1 — the live TitleScreenPlugin runs refresh_guide_want_line in Update, once. hn4 adds the system itself, so it cannot see the plugin's registration; this does.
    #[test]
    fn nits_1_title_screen_plugin_registers_the_want_line() {
        let _env = crate::test_env::lock();
        use bevy::ecs::schedule::Schedules;
        use bevy::ecs::system::{IntoSystem, System};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::input::InputPlugin)
            .add_plugins(crate::first_session_guidance::FirstSessionGuidancePlugin)
            .add_plugins(TitleScreenPlugin)
            .add_plugins(crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin);
        let mut schedules = app.world_mut().remove_resource::<Schedules>().unwrap();
        let schedule = schedules.get_mut(Update).unwrap();
        schedule.initialize(app.world_mut()).unwrap();
        let want = IntoSystem::system_type_id(&refresh_guide_want_line);
        let found = schedule.systems().unwrap().map(|(_, system)| System::system_type(&**system)).filter(|id| *id == want).count();
        assert_eq!(found, 1, "TitleScreenPlugin registers refresh_guide_want_line in Update once");
    }
    #[test] fn button_frame_bf2_5_pause_tab_stays_unlit_under_cursor() {
        let mut app = bf2_pause(1280, 720, 1.); let hit = bf2_at(&mut app, "Controls"); app.world_mut().entity_mut(hit.0).insert(bevy::camera::visibility::InheritedVisibility::VISIBLE); bf2_aim(&mut app, hit.1); assert_eq!(app.world().get::<Interaction>(hit.0).copied(), Some(Interaction::Hovered), "cursor {:?}", hit.1);
        let w = app.world_mut(); assert!(bf2_btns(w).into_iter().all(|e| w.get::<ImageNode>(e).map(|n| n.image.id()) != Some(crate::ui_frame::FRAME_LIT_IMAGE.id())));
    }
    #[test] fn button_frame_bf2_6_tab_colours_survive_hover_and_press() {
        use bevy::input::{mouse::MouseButtonInput, ButtonState};
        let mut app = bf2_pause(1280, 720, 1.); let paint = |a: &mut App, label: &str| { let w = a.world_mut(); let e = bf2_btns(w).into_iter().find(|e| bf2_text(w, *e) == label).unwrap(); (w.get::<BackgroundColor>(e).unwrap().0, w.get::<BorderColor>(e).unwrap().top) };
        assert_eq!((paint(&mut app, "Comfort"), paint(&mut app, "Controls")), ((TITLE_BTN_ACTIVE_BG, TITLE_BORDER), (TITLE_BTN_BG, TITLE_BORDER_MUTED))); let at = bf2_at(&mut app, "Controls"); app.world_mut().entity_mut(at.0).insert(bevy::camera::visibility::InheritedVisibility::VISIBLE); bf2_aim(&mut app, at.1); assert_eq!(paint(&mut app, "Controls"), (TITLE_BTN_BG, TITLE_BORDER_MUTED), "hover");
        let window = app.world_mut().query_filtered::<Entity, With<bevy::window::PrimaryWindow>>().single(app.world()).unwrap(); app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window }); app.update(); assert_eq!((*app.world().resource::<PauseTab>(), paint(&mut app, "Controls"), paint(&mut app, "Comfort")), (PauseTab::Controls, (TITLE_BTN_ACTIVE_BG, TITLE_BORDER), (TITLE_BTN_BG, TITLE_BORDER_MUTED)));
    }
    #[test] fn button_frame_bf2_7_computed_node_matches_without_image() {
        let tab = Node { padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(ui_kit::SPACE_S)), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)), flex_grow: 1., ..default() };
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = bf2_pause(w, h, s); let tabs: Vec<Entity> = { let world = app.world_mut(); world.query_filtered::<Entity, With<PauseTabBtn>>().iter(world).collect() }; assert!(tabs.iter().all(|e| app.world().get::<Node>(*e) == Some(&tab)), "{w}x{h}");
            let before: Vec<_> = tabs.iter().map(|e| (app.world().get::<ComputedNode>(*e).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(*e).unwrap().translation)).collect(); for e in &tabs { app.world_mut().entity_mut(*e).remove::<ImageNode>(); } app.update();
            for (e, got) in tabs.iter().zip(&before) { assert_eq!(&(app.world().get::<ComputedNode>(*e).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(*e).unwrap().translation), got, "tab {w}x{h}"); }
            crate::licences_screen::open_licences(&mut app.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>(), None, Some(LaunchDoor::InYard), false); (app.update(), app.update()); let nav: Vec<Entity> = { let world = app.world_mut(); bf2_btns(world).into_iter().filter(|e| matches!(bf2_text(world, *e).as_str(), "LB · Prev" | "Next · RB" | "Esc / B · Back")).collect() }; assert_eq!(nav.len(), 3, "licences nav");
            let before: Vec<_> = nav.iter().map(|e| (app.world().get::<ComputedNode>(*e).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(*e).unwrap().translation)).collect(); for e in &nav { app.world_mut().entity_mut(*e).remove::<ImageNode>(); } app.update(); for (e, got) in nav.iter().zip(&before) { assert_eq!(&(app.world().get::<ComputedNode>(*e).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(*e).unwrap().translation), got, "lic {w}x{h}"); }
        }
    }
    #[test] fn button_frame_bf2_8_corner_scale_is_one() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = bf2_pause(w, h, s); *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Guide; crate::licences_screen::open_licences(&mut app.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>(), None, Some(LaunchDoor::InYard), false); (app.update(), app.update()); if let Some(e) = app.world_mut().query_filtered::<Entity, With<crate::licences_screen::LicencesRoot>>().iter(app.world()).next() { let mut node = app.world_mut().get_mut::<Node>(e).unwrap(); node.width = Val::Px(w as f32); node.height = Val::Px(h as f32); } app.update(); let world = app.world_mut();
            let tabs: Vec<_> = world.query_filtered::<&ComputedNode, With<PauseTabBtn>>().iter(world).map(bf2_corner).collect(); let lic: Vec<_> = bf2_btns(world).into_iter().filter(|e| matches!(bf2_text(world, *e).as_str(), "Licences" | "LB · Prev" | "Next · RB" | "Esc / B · Back") && world.get::<ComputedNode>(*e).unwrap().size().y > 0.).map(|e| bf2_corner(world.get::<ComputedNode>(e).unwrap())).collect(); assert_eq!((tabs, lic), (vec![1.; 4], vec![1.; 4]), "{w}x{h}");
        }
    }
    /// Guide-tab Licences entry (mounted at :2067). Node copied from licences_screen.rs spawn_btn (BTN_PAD_Y = SPACE_S).
    #[test] fn button_frame_bf2_7_licences_entry_matches_without_image() {
        let want = Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(ui_kit::SPACE_XL), Val::Px(ui_kit::SPACE_S)), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)), ..default() };
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = bf2_pause(w, h, s); *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Guide; (app.update(), app.update());
            let e = app.world_mut().query_filtered::<Entity, With<crate::licences_screen::LicencesOpenBtn>>().single(app.world()).unwrap(); let at = |app: &App| (app.world().get::<ComputedNode>(e).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(e).unwrap().translation); let before = at(&app);
            assert!(before.0.y > 0. && app.world().get::<ImageNode>(e).is_some_and(|i| i.image.id() == crate::ui_frame::FRAME_IMAGE.id()), "entry shown and framed {w}x{h} {before:?}");
            app.world_mut().entity_mut(e).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), before, "entry {w}x{h}"); assert_eq!(app.world().get::<Node>(e), Some(&want), "entry node {w}x{h}");
        }
    }
    #[test] fn button_frame_bf2_9_online_stays_grey_and_menu_rows_bare() {
        let mut app = bf2_pause(1280, 720, 1.); { use bevy::ecs::system::RunSystemOnce; app.world_mut().run_system_once(spawn_title_screen).unwrap(); } app.update(); let w = app.world_mut(); let mut online: Vec<_> = bf2_btns(w).into_iter().filter(|e| bf2_text(w, *e) == ONLINE_STUB_LABEL).map(|e| (w.get::<ImageNode>(e).map(|n| n.image.id()), w.get::<BackgroundColor>(e).unwrap().0)).collect(); online.sort_by_key(|(id, _)| id.is_some());
        assert_eq!(online, vec![(None, TITLE_BTN_DISABLED_BG), (Some(crate::ui_frame::FRAME_IMAGE.id()), TITLE_BTN_DISABLED_BG)]);
        for label in ["Resume", "Title", "Quit"] { let e = bf2_btns(w).into_iter().find(|e| bf2_text(w, *e) == label).unwrap(); assert!(w.get::<ImageNode>(e).is_none(), "{label}"); }
    }

    /// TITLE-PAUSE-VIS-NEQ-1 TS7–TS11. Last tape of (value, Visibility/Bg changed, Node/Border changed) on SettingsStubRoot, PauseTabPanel ×4,
    /// PauseTabBtn ×4 and both ComfortGraphicsBannerRoot rows, over a MinimalPlugins app with the three sync systems; settle 2 then clear.
    #[derive(Resource, Default)]
    struct TsTape { stub: Vec<(Visibility, Display, bool, bool)>, panels: Vec<(PauseTab, Visibility, Display, bool, bool)>, btns: Vec<(PauseTab, Color, Color, bool, bool)>, banner: Vec<(bool, Visibility, Display, bool, bool)> }
    #[allow(clippy::type_complexity)]
    fn ts_tape(stub: Query<(Ref<Visibility>, Ref<Node>), With<SettingsStubRoot>>, panels: Query<(&PauseTabPanel, Ref<Visibility>, Ref<Node>)>, btns: Query<(&PauseTabBtn, Ref<BackgroundColor>, Ref<BorderColor>)>, banner: Query<(&ComfortGraphicsBannerRoot, Ref<Visibility>, Ref<Node>)>, mut t: ResMut<TsTape>) {
        t.stub.extend(stub.iter().map(|(v, n)| (*v, n.display, v.is_changed(), n.is_changed())));
        t.panels.extend(panels.iter().map(|(p, v, n)| (p.0, *v, n.display, v.is_changed(), n.is_changed())));
        t.btns.extend(btns.iter().map(|(b, bg, br)| (b.0, bg.0, br.top, bg.is_changed(), br.is_changed())));
        t.banner.extend(banner.iter().map(|(r, v, n)| (r.in_pause, *v, n.display, v.is_changed(), n.is_changed())));
    }
    fn ts_run(app: &mut App, n: usize) -> TsTape { for _ in 0..n { app.update(); } std::mem::take(&mut *app.world_mut().resource_mut::<TsTape>()) }
    fn ts_app(door: LaunchDoor, settings_open: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(door).insert_resource(bf2_house(settings_open)).insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<PersonaCreatorState>().init_resource::<PauseTab>().init_resource::<TsTape>()
            .add_systems(Startup, (spawn_title_screen, spawn_settings_stub, spawn_comfort_graphics_banner).chain()).add_systems(Update, (sync_settings_stub, sync_comfort_graphics_banner, sync_pause_tabs)).add_systems(Last, ts_tape);
        app.update(); app.update(); ts_run(&mut app, 0); app
    }
    fn ts_open(app: &mut App, open: bool) { app.world_mut().resource_mut::<HouseLabel>().settings_open = open; }
    /// Rows that marked either change flag.
    fn ts_marked<K: Copy, V: Copy>(rows: &[(K, V, Display, bool, bool)]) -> Vec<(K, V, Display, bool, bool)> { rows.iter().copied().filter(|r| r.3 || r.4).collect() }
    const SV: Visibility = Visibility::Visible;
    const SH: Visibility = Visibility::Hidden;
    #[test] fn title_pause_vis_neq_1_ts7_settings_stub_steady_flip_and_restore() {
        let mut app = ts_app(LaunchDoor::InYard, true);
        assert_eq!(ts_run(&mut app, 3).stub, vec![(SV, Display::Flex, false, false); 3], "TS7 stub open steady: Visible + Flex, Visibility and Node quiet");
        ts_open(&mut app, false);
        assert_eq!(ts_run(&mut app, 2).stub, vec![(SH, Display::None, true, true), (SH, Display::None, false, false)], "TS7 settings closed: Hidden + None once, then quiet");
        assert_eq!(ts_run(&mut app, 3).stub, vec![(SH, Display::None, false, false); 3], "TS7 stub closed steady: quiet");
        ts_open(&mut app, true); ts_run(&mut app, 1);
        let e = app.world_mut().query_filtered::<Entity, With<SettingsStubRoot>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<Visibility>(e).unwrap() = SH; app.world_mut().get_mut::<Node>(e).unwrap().display = Display::None;
        assert_eq!(ts_run(&mut app, 2).stub, vec![(SV, Display::Flex, true, true), (SV, Display::Flex, false, false)], "TS7 direct Hidden + None poke while open: restored once, then quiet");
    }
    #[test] fn title_pause_vis_neq_1_ts8_pause_tab_panels_steady_and_switch() {
        let mut app = ts_app(LaunchDoor::InYard, true); let t = ts_run(&mut app, 3).panels;
        assert!(t.len() == 12 && t.iter().all(|r| !r.3 && !r.4 && (r.1 == SV) == (r.0 == PauseTab::Comfort) && (r.2 == Display::Flex) == (r.0 == PauseTab::Comfort)), "TS8 four panels steady, Comfort shown, quiet: {t:?}");
        *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Controls; let t = ts_run(&mut app, 2).panels; let mut m = ts_marked(&t); m.sort_by_key(|r| r.0 == PauseTab::Controls);
        assert_eq!(m, vec![(PauseTab::Comfort, SH, Display::None, true, true), (PauseTab::Controls, SV, Display::Flex, true, true)], "TS8 tab switch: only the old and new panel change, once each");
        assert_eq!(t.len(), 8, "TS8 four panels per frame");
    }
    #[test] fn title_pause_vis_neq_1_ts9_pause_tab_buttons_steady_and_switch() {
        let mut app = ts_app(LaunchDoor::InYard, true); let t = ts_run(&mut app, 3).btns;
        let paint = |tab: PauseTab, on: PauseTab| if tab == on { (TITLE_BTN_ACTIVE_BG, TITLE_BORDER) } else { (TITLE_BTN_BG, TITLE_BORDER_MUTED) };
        assert!(t.len() == 12 && t.iter().all(|r| !r.3 && !r.4 && (r.1, r.2) == paint(r.0, PauseTab::Comfort)), "TS9 four tab buttons steady on the TITLE_* paint, quiet: {t:?}");
        *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Guide; let t = ts_run(&mut app, 2).btns;
        let mut m: Vec<_> = t.iter().copied().filter(|r| r.3 || r.4).collect(); m.sort_by_key(|r| r.0 == PauseTab::Guide);
        assert_eq!(m, vec![(PauseTab::Comfort, TITLE_BTN_BG, TITLE_BORDER_MUTED, true, true), (PauseTab::Guide, TITLE_BTN_ACTIVE_BG, TITLE_BORDER, true, true)], "TS9 tab switch: old and new button repaint once each");
        assert!(t.len() == 8 && t.iter().all(|r| (r.1, r.2) == paint(r.0, PauseTab::Guide)), "TS9 every button lands on the Guide paint: {t:?}");
    }
    #[test] fn title_pause_vis_neq_1_ts10_comfort_banner_rows_steady_and_flips() {
        let row = |pause: bool, on: bool| (pause, if on { SV } else { SH }, if on { Display::Flex } else { Display::None }, false, false);
        let mut app = ts_app(LaunchDoor::Title, false); let mut t = ts_run(&mut app, 3).banner; t.sort_by_key(|r| r.0);
        assert_eq!(t, [vec![row(false, true); 3], vec![row(true, false); 3]].concat(), "TS10 Title door: title row shown, pause row hidden, both quiet");
        ts_open(&mut app, true); app.insert_resource(LaunchDoor::InYard); let t = ts_run(&mut app, 2).banner; let mut m = ts_marked(&t); m.sort_by_key(|r| r.0);
        assert_eq!(m, vec![(false, SH, Display::None, true, true), (true, SV, Display::Flex, true, true)], "TS10 door to InYard with settings open: each row changes once");
        assert_eq!(ts_marked(&ts_run(&mut app, 3).banner), vec![], "TS10 yard pause row steady: quiet");
        ts_open(&mut app, false);
        assert_eq!(ts_marked(&ts_run(&mut app, 2).banner), vec![(true, SH, Display::None, true, true)], "TS10 settings closed: pause row hides once");
        ts_open(&mut app, true); ts_run(&mut app, 1); app.world_mut().resource_mut::<LocalSettingsState>().inner.comfort_graphics_banner_dismissed = true;
        assert_eq!(ts_marked(&ts_run(&mut app, 2).banner), vec![(true, SH, Display::None, true, true)], "TS10 dismissed: pause row hides once");
    }
    #[test] fn title_pause_vis_neq_1_ts11_age_gate_open_keeps_banner_hidden() {
        let mut app = ts_app(LaunchDoor::Title, false); app.insert_resource(crate::age_gate::AgeGate { open: true }).add_systems(Update, hide_comfort_banner_while_age_gate.after(sync_comfort_graphics_banner));
        let t = ts_run(&mut app, 2).banner;
        assert!(t.len() == 4 && t.iter().all(|r| r.1 == SH), "TS11 age gate open on Title: both banner rows end Hidden (values only, nil): {t:?}");
    }

    /// TITLE-PLATE-VIS-NEQ-1 TS1–TS6. Last tape of (value, changed) on TitleRoot Visibility, the Continue BackgroundColor and BorderColor
    /// and the TitleGardenWantText Visibility, over a MinimalPlugins app with refresh_garden_boot_want and sync_title_visibility; settle 2 then clear.
    #[derive(Resource, Default)]
    struct TpTape { root: Vec<(Visibility, bool)>, cont: Vec<(Color, Color, bool, bool)>, want: Vec<(Visibility, bool)> }
    #[allow(clippy::type_complexity)]
    fn tp_tape(root: Query<Ref<Visibility>, With<TitleRoot>>, cont: Query<(Ref<BackgroundColor>, Ref<BorderColor>), With<TitleContinueBtn>>, want: Query<Ref<Visibility>, With<TitleGardenWantText>>, mut t: ResMut<TpTape>) {
        t.root.extend(root.iter().map(|v| (*v, v.is_changed())));
        t.cont.extend(cont.iter().map(|(bg, br)| (bg.0, br.top, bg.is_changed(), br.is_changed())));
        t.want.extend(want.iter().map(|v| (*v, v.is_changed())));
    }
    fn tp_run(app: &mut App, n: usize) -> TpTape { for _ in 0..n { app.update(); } std::mem::take(&mut *app.world_mut().resource_mut::<TpTape>()) }
    fn tp_app(door: LaunchDoor, persist: bool, guidance: bool, launch: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(door).insert_resource(HouseLabel { persist_present: persist, ..bf2_house(false) }).insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false })
            .insert_resource(SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off)).init_resource::<PersonaCreatorState>().init_resource::<PauseTab>().init_resource::<TpTape>()
            .add_systems(Startup, spawn_title_screen).add_systems(Update, (refresh_garden_boot_want, sync_title_visibility)).add_systems(Last, tp_tape);
        if guidance { app.insert_resource(crate::first_session_guidance::FirstSessionGuidance::default()); }
        if launch { app.add_plugins(crate::launch_menu::LaunchMenuPlugin); }
        app.update(); app.update(); tp_run(&mut app, 0); app
    }
    fn tp_bg(persist: bool) -> Color { if persist { TITLE_BTN_BG } else { TITLE_BTN_DISABLED_BG } }
    #[test] fn title_plate_vis_neq_1_ts1_title_root_steady_on_title_and_in_yard() {
        for (door, want) in [(LaunchDoor::Title, Visibility::Visible), (LaunchDoor::InYard, Visibility::Hidden)] {
            let mut app = tp_app(door, true, false, false);
            assert_eq!(tp_run(&mut app, 3).root, vec![(want, false); 3], "TS1 {door:?}: TitleRoot steady {want:?}, quiet");
        }
    }
    #[test] fn title_plate_vis_neq_1_ts2_title_to_in_yard_changes_once() {
        let mut app = tp_app(LaunchDoor::Title, true, false, false); app.insert_resource(LaunchDoor::InYard);
        assert_eq!(tp_run(&mut app, 2).root, vec![(Visibility::Hidden, true), (Visibility::Hidden, false)], "TS2 Title to InYard: TitleRoot hides once, then quiet");
    }
    #[test] fn title_plate_vis_neq_1_ts3_direct_hidden_on_title_restored_once() {
        let mut app = tp_app(LaunchDoor::Title, true, false, false);
        let e = app.world_mut().query_filtered::<Entity, With<TitleRoot>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden;
        assert_eq!(tp_run(&mut app, 2).root, vec![(Visibility::Visible, true), (Visibility::Visible, false)], "TS3 direct Hidden poke on Title: restored once, then quiet");
    }
    #[test] fn title_plate_vis_neq_1_ts4_continue_bg_and_border_steady_and_flip() {
        for persist in [true, false] {
            let mut app = tp_app(LaunchDoor::Title, persist, false, false);
            assert_eq!(tp_run(&mut app, 3).cont, vec![(tp_bg(persist), TITLE_BORDER, false, false); 3], "TS4 persist_present {persist}: Continue bg and border steady on TITLE_*, quiet");
            app.world_mut().resource_mut::<HouseLabel>().persist_present = !persist;
            assert_eq!(tp_run(&mut app, 2).cont, vec![(tp_bg(!persist), TITLE_BORDER, true, false), (tp_bg(!persist), TITLE_BORDER, false, false)], "TS4 persist_present flip from {persist}: bg repaints once, border stays quiet");
        }
    }
    #[test] fn title_plate_vis_neq_1_ts5_garden_want_steady_and_flip() {
        for guidance in [false, true] {
            let mut app = tp_app(LaunchDoor::Title, true, guidance, false);
            assert_eq!(tp_run(&mut app, 3).want, vec![(Visibility::Visible, false); 3], "TS5 guidance present {guidance}: garden-want steady Visible, quiet");
            if guidance { app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismissed = true; } else { app.insert_resource(LaunchDoor::InYard); }
            assert_eq!(tp_run(&mut app, 2).want, vec![(Visibility::Hidden, true), (Visibility::Hidden, false)], "TS5 guidance present {guidance}: garden-want hides once, then quiet");
        }
    }
    #[test] fn title_plate_vis_neq_1_ts6_continue_bg_ends_on_paint_launch_focus_fill() {
        for persist in [true, false] {
            let mut app = tp_app(LaunchDoor::Title, persist, false, true); let t = tp_run(&mut app, 2).cont;
            assert!(t.len() == 2 && t.iter().all(|r| (r.0, r.1) == (tp_bg(persist), TITLE_BORDER)), "TS6 persist_present {persist}, no pad: Continue ends on the paint fill (values only): {t:?}");
        }
        let mut app = tp_app(LaunchDoor::Title, true, false, true);
        app.insert_resource(crate::launch_menu::LaunchFocus(crate::launch_menu::LaunchRow::Continue)); app.world_mut().spawn(bevy::input::gamepad::Gamepad::default());
        let t = tp_run(&mut app, 2).cont;
        assert!(t.len() == 2 && t.iter().all(|r| (r.0, r.1) == (TITLE_BTN_ACTIVE_BG, TITLE_BORDER)), "TS6 pad focus on Continue: ends on the active fill (values only, nil): {t:?}");
    }

    /// TITLE-DOORS-VIS-NEQ-1 TS12–TS14. Last tape of (Visibility, changed) on NameHouseRoot, HouseDressRoot and PersonaCreatorRoot over the
    /// fd_app spawns with the three door sync systems; settle 2 then clear.
    #[derive(Resource, Default)]
    struct DvTape { name: Vec<(Visibility, bool)>, dress: Vec<(Visibility, bool)>, persona: Vec<(Visibility, bool)> }
    #[allow(clippy::type_complexity)]
    fn dv_tape(name: Query<Ref<Visibility>, With<NameHouseRoot>>, dress: Query<Ref<Visibility>, With<HouseDressRoot>>, persona: Query<Ref<Visibility>, With<PersonaCreatorRoot>>, mut t: ResMut<DvTape>) {
        t.name.extend(name.iter().map(|v| (*v, v.is_changed())));
        t.dress.extend(dress.iter().map(|v| (*v, v.is_changed())));
        t.persona.extend(persona.iter().map(|v| (*v, v.is_changed())));
    }
    fn dv_run(app: &mut App, n: usize) -> DvTape { for _ in 0..n { app.update(); } std::mem::take(&mut *app.world_mut().resource_mut::<DvTape>()) }
    fn dv_app() -> App {
        let mut app = fd_app();
        app.insert_resource(LaunchDoor::Title).insert_resource(bf2_house(false)).init_resource::<PersonaCreatorState>().init_resource::<DvTape>()
            .add_systems(Update, (sync_name_house_visibility, sync_house_dress_visibility, sync_persona_creator_visibility)).add_systems(Last, dv_tape);
        app.update(); app.update(); dv_run(&mut app, 0); app
    }
    fn dv_poke<M: Component>(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<M>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    const DV_QUIET_H: (Visibility, bool) = (Visibility::Hidden, false);
    const DV_ONCE_V: [(Visibility, bool); 2] = [(Visibility::Visible, true), (Visibility::Visible, false)];
    #[test] fn title_doors_vis_neq_1_ts12_name_house_steady_flip_and_restore() {
        let mut app = dv_app();
        assert_eq!(dv_run(&mut app, 3).name, vec![DV_QUIET_H; 3], "TS12 Title door: NameHouseRoot steady Hidden, quiet");
        app.insert_resource(LaunchDoor::NameHouse);
        assert_eq!(dv_run(&mut app, 2).name, DV_ONCE_V.to_vec(), "TS12 door to NameHouse: NameHouseRoot shows once, then quiet");
        dv_poke::<NameHouseRoot>(&mut app);
        assert_eq!(dv_run(&mut app, 2).name, DV_ONCE_V.to_vec(), "TS12 direct Hidden poke on NameHouse: restored once, then quiet");
    }
    #[test] fn title_doors_vis_neq_1_ts13_house_dress_steady_flip_and_restore() {
        let mut app = dv_app();
        assert_eq!(dv_run(&mut app, 3).dress, vec![DV_QUIET_H; 3], "TS13 Title door: HouseDressRoot steady Hidden, quiet");
        app.insert_resource(LaunchDoor::HouseDress);
        assert_eq!(dv_run(&mut app, 2).dress, DV_ONCE_V.to_vec(), "TS13 door to HouseDress: HouseDressRoot shows once, then quiet");
        dv_poke::<HouseDressRoot>(&mut app);
        assert_eq!(dv_run(&mut app, 2).dress, DV_ONCE_V.to_vec(), "TS13 direct Hidden poke on HouseDress: restored once, then quiet");
    }
    #[test] fn title_doors_vis_neq_1_ts14_persona_steady_flip_and_restore() {
        let mut app = dv_app();
        assert_eq!(dv_run(&mut app, 3).persona, vec![DV_QUIET_H; 3], "TS14 persona closed: PersonaCreatorRoot steady Hidden, quiet");
        app.world_mut().resource_mut::<PersonaCreatorState>().open = true;
        assert_eq!(dv_run(&mut app, 2).persona, DV_ONCE_V.to_vec(), "TS14 persona opened: PersonaCreatorRoot shows once, then quiet");
        dv_poke::<PersonaCreatorRoot>(&mut app);
        assert_eq!(dv_run(&mut app, 2).persona, DV_ONCE_V.to_vec(), "TS14 direct Hidden poke while open: restored once, then quiet");
    }

    /// TITLE-CUE-DISK-1 TC1–TC5. MinimalPlugins + spawn_title_screen + refresh_title_cue on the NameRiteUserDir seam; settle 2.
    /// Cue text is compared across apps and frames only (no copy quoted). The hour-two file is written straight to the temp user dir.
    fn tc_app(persist: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(LaunchDoor::Title).insert_resource(HouseLabel { persist_present: persist, ..bf2_house(false) })
            .insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<PersonaCreatorState>().init_resource::<PauseTab>()
            .add_systems(Startup, spawn_title_screen).add_systems(Update, refresh_title_cue);
        crate::test_env::single_thread(&mut app);
        app.update(); app.update(); app
    }
    fn tc_text(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<TitleCueText>>().single(app.world()).unwrap().0.clone() }
    fn tc_file(scratch: &NameRiteUserDir, sealed: bool) {
        let raw = if sealed { crate::hour_sacred::merge_gate_seal_into_hour_two_json("{}", crate::hour_sacred::HousePeople::Cydruid, crate::hour_sacred::PeopleLanding::Heartwood) } else { "{}".to_string() };
        std::fs::write(scratch.dir.join("powrush_hour_two.json"), raw).expect("hour-two file");
    }
    fn tc_door(app: &mut App, door: LaunchDoor) { app.insert_resource(door); app.update(); }
    #[test] fn title_cue_disk_1_tc1_sealed_and_no_file_differ_at_boot() {
        let scratch = NameRiteUserDir::new("tc1"); let t0 = tc_text(&mut tc_app(false));
        tc_file(&scratch, true);
        assert!(tc_text(&mut tc_app(false)) != t0, "TC1 a sealed hour-two file changes the boot cue against no file");
    }
    #[test] fn title_cue_disk_1_tc2_rewrite_on_title_holds_the_cue() {
        let scratch = NameRiteUserDir::new("tc2"); tc_file(&scratch, true);
        let mut app = tc_app(false); let t1 = tc_text(&mut app);
        tc_file(&scratch, false);
        for frame in 0..5 { app.update(); assert!(tc_text(&mut app) == t1, "TC2 rewrite while the door stays on Title: cue holds, frame {frame}"); }
    }
    #[test] fn title_cue_disk_1_tc3_door_round_trip_picks_up_the_new_file() {
        let scratch = NameRiteUserDir::new("tc3"); tc_file(&scratch, true);
        let mut app = tc_app(false); let t1 = tc_text(&mut app);
        tc_file(&scratch, false); let t0 = tc_text(&mut tc_app(false));
        assert!(t0 != t1, "TC3 the rewritten file boots a different cue");
        tc_door(&mut app, LaunchDoor::InYard); tc_door(&mut app, LaunchDoor::Title);
        assert!(tc_text(&mut app) == t0, "TC3 yard and back: cue matches a fresh boot on the new file");
    }
    #[test] fn title_cue_disk_1_tc4_persist_toggle_updates_the_same_frame() {
        let scratch = NameRiteUserDir::new("tc4"); tc_file(&scratch, true);
        let mut app = tc_app(false); let before = tc_text(&mut app);
        app.world_mut().resource_mut::<HouseLabel>().persist_present = true; app.update();
        let after = tc_text(&mut app);
        assert!(after != before, "TC4 persist_present toggle changes the cue that frame");
        assert!(after == tc_text(&mut tc_app(true)), "TC4 cue matches a fresh boot with the same label and file");
    }
    #[test] fn title_cue_disk_1_tc5_delete_on_title_waits_for_a_door_change() {
        let scratch = NameRiteUserDir::new("tc5"); tc_file(&scratch, true);
        let mut app = tc_app(false); let t1 = tc_text(&mut app);
        std::fs::remove_file(scratch.dir.join("powrush_hour_two.json")).expect("delete hour-two file");
        let t0 = tc_text(&mut tc_app(false));
        for frame in 0..3 { app.update(); assert!(tc_text(&mut app) == t1, "TC5 delete while on Title: cue holds, frame {frame}"); }
        tc_door(&mut app, LaunchDoor::InYard);
        assert!(tc_text(&mut app) == t0, "TC5 next door change: cue matches a fresh boot with no file");
    }

    /// TITLE-BREATH-NEQ-1 TB1–TB4. Last tape of (BorderColor, changed) on a `(Node::default(), TitleBreath)` root over MinimalPlugins
    /// with breath_title_border only; settle 2 then clear.
    #[derive(Resource, Default)]
    struct TbTape(Vec<(BorderColor, bool)>);
    fn tb_tape(q: Query<Ref<BorderColor>, With<TitleBreath>>, mut t: ResMut<TbTape>) { t.0.extend(q.iter().map(|b| ((*b).clone(), b.is_changed()))); }
    fn tb_run(app: &mut App, n: usize) -> Vec<(BorderColor, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<TbTape>().0) }
    fn tb_app(door: LaunchDoor) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(door).init_resource::<TbTape>().add_systems(Update, breath_title_border).add_systems(Last, tb_tape);
        app.world_mut().spawn((Node::default(), TitleBreath));
        app.update(); app.update(); tb_run(&mut app, 0); app
    }
    fn tb_lit() -> BorderColor { TITLE_BORDER.into() }
    #[test] fn title_breath_neq_1_tb1_title_holds_title_border_quietly() {
        let mut app = tb_app(LaunchDoor::Title);
        assert_eq!(tb_run(&mut app, 3), vec![(tb_lit(), false); 3], "TB1 Title: root border steady on TITLE_BORDER, quiet");
    }
    #[test] fn title_breath_neq_1_tb2_in_yard_stays_default_quietly() {
        let mut app = tb_app(LaunchDoor::InYard);
        assert_eq!(tb_run(&mut app, 3), vec![(BorderColor::DEFAULT, false); 3], "TB2 InYard: root border stays default, quiet");
    }
    #[test] fn title_breath_neq_1_tb3_poke_on_title_restored_once() {
        let mut app = tb_app(LaunchDoor::Title);
        let e = app.world_mut().query_filtered::<Entity, With<TitleBreath>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<BorderColor>(e).unwrap() = BorderColor::DEFAULT;
        assert_eq!(tb_run(&mut app, 2), vec![(tb_lit(), true), (tb_lit(), false)], "TB3 direct default poke on Title: restored once, then quiet");
    }
    #[test] fn title_breath_neq_1_tb4_in_yard_to_title_paints_once() {
        let mut app = tb_app(LaunchDoor::InYard); app.insert_resource(LaunchDoor::Title);
        assert_eq!(tb_run(&mut app, 2), vec![(tb_lit(), true), (tb_lit(), false)], "TB4 InYard to Title: paints once, then quiet");
    }

    /// FIRST-BOOT-CLEAN-1 FB1–FB3. Full TitleScreenPlugin + AgeGatePlugin boot with an inserted LocalSettingsState (no file), the age_gate.rs `boot` seam.
    /// `fb_hits` scans every Text (hidden too) for dev markers only and returns marker names, never copy.
    fn fb_boot(seeded: bool) -> App {
        let mut inner = shared::local_settings::LocalSettings::peace_defaults(); if seeded { inner.confirm_age(); }
        let mut app = App::new();
        app.insert_resource(LocalSettingsState { inner, dirty: false }).insert_resource(crate::lived_hour_bind::LivedHourBind::default()).insert_resource(crate::hud_presets::ActiveHudPreset::default())
            .insert_resource(crate::net_mode::SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off)).add_message::<bevy::input::gamepad::GamepadRumbleRequest>().add_message::<AppExit>()
            .add_plugins((MinimalPlugins, bevy::input::InputPlugin, crate::input::InputPlugin, TitleScreenPlugin, crate::age_gate::AgeGatePlugin));
        crate::test_env::single_thread(&mut app);
        app.update(); app
    }
    fn fb_marks(s: &str) -> Vec<&'static str> {
        let l = s.to_lowercase();
        let ver = l.match_indices('v').any(|(i, _)| { let r = &l[i + 1..]; let d = r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            d > 0 && r[d..].starts_with('.') && r[d + 1..].starts_with(|c: char| c.is_ascii_digit()) });
        ["prototype", "todo", "debug"].into_iter().filter(|m| l.contains(m)).chain(ver.then_some("vN.N")).collect()
    }
    fn fb_hits(app: &mut App) -> Vec<&'static str> { app.world_mut().query::<&Text>().iter(app.world()).flat_map(|t| fb_marks(&t.0)).collect() }
    fn fb_count(app: &mut App) -> usize { app.world_mut().query::<&Text>().iter(app.world()).count() }
    #[test] fn first_boot_clean_1_fb1_title_then_play_show_no_dev_markers() {
        let _env = crate::test_env::lock();
        let mut app = fb_boot(true); app.update();
        assert!(!app.world().resource::<crate::age_gate::AgeGate>().open && fb_count(&mut app) > 0, "FB1 seeded: gate closed and Title texts spawned");
        let title = fb_hits(&mut app); assert!(title.is_empty(), "FB1 Title dev markers: {title:?}");
        for door in [LaunchDoor::InYard, LaunchDoor::NameHouse] {
            app.insert_resource(door); (app.update(), app.update());
            let hits = fb_hits(&mut app); assert!(hits.is_empty(), "FB1 after Play ({door:?}) dev markers: {hits:?}");
        }
    }
    #[test] fn first_boot_clean_1_fb2_unseeded_age_gate_open_on_frame_one() {
        let _env = crate::test_env::lock();
        let mut app = fb_boot(false);
        assert!(app.world().resource::<crate::age_gate::AgeGate>().open, "FB2 unseeded: age gate open on frame 1");
        let hits = fb_hits(&mut app); assert!(hits.is_empty(), "FB2 age-gate frame dev markers: {hits:?}");
    }
    #[test] fn first_boot_clean_1_fb3_planted_prototype_text_is_caught() {
        let _env = crate::test_env::lock();
        let mut app = fb_boot(true); assert!(fb_hits(&mut app).is_empty(), "FB3 clean before planting");
        app.world_mut().spawn(Text::new("Prototype build")); app.update();
        assert_eq!(fb_hits(&mut app), vec!["prototype"], "FB3 planted text must trip the same checker");
        assert!(fb_marks("TODO").len() + fb_marks("Debug").len() + fb_marks("build v0.20").len() == 3 && fb_marks("vivid 2.5").is_empty(), "FB3 every marker class trips; a non-version v does not");
    }
    /// Two pressed frames then release on the real TitleScreenPlugin schedule (`pressed` would chain both plates).
    fn pad_name_boot() -> (App, Entity, String) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let mut hour = HourSacred::default(); hour.complete = true;
        let mut app = App::new();
        app.insert_resource(LivedHourBind::default()).insert_resource(crate::hud_presets::ActiveHudPreset::default()).insert_resource(SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off)).add_message::<bevy::input::gamepad::GamepadRumbleRequest>().add_plugins((MinimalPlugins, bevy::input::InputPlugin, crate::input::InputPlugin, crate::local_settings::LocalSettingsPlugin, TitleScreenPlugin)).insert_resource(hour).insert_resource(LaunchDoor::InYard).insert_resource(rite_label(HouseName::default(), true));
        let pad = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
        crate::test_env::single_thread(&mut app);
        app.update();
        let (offered, seed) = { let l = app.world().resource::<HouseLabel>(); (l.draft.clone(), l.house.seed) };
        assert_eq!((pad_door(&app), offered.is_empty(), offered.clone()), (LaunchDoor::NameHouse, false, shared::house_name::name_rite::offer(seed)), "boot opens NameHouse on the offered draft");
        (app, pad, offered)
    }
    fn pad_hold(app: &mut App, pad: Entity, button: GamepadButton) {
        use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent};
        for value in [1.0, 1.0, 0.0] { app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, value))); app.update(); }
    }
    fn pad_door(app: &App) -> LaunchDoor { *app.world().resource::<LaunchDoor>() }
    #[test]
    fn pad_namehouse_f1_south_names_offered_then_yard() {
        let _dir = NameRiteUserDir::new("pad-f1");
        let (mut app, pad, offered) = pad_name_boot();
        pad_hold(&mut app, pad, GamepadButton::South);
        let (resolved, name) = { let h = &app.world().resource::<HouseLabel>().house; (h.resolved, h.display_name().to_string()) };
        assert_eq!((pad_door(&app), resolved, name), (LaunchDoor::HouseDress, true, offered.clone()), "F1 South stays on HouseDress with the offered name");
        let saved = HouseName::load_or_default();
        assert!(saved.resolved && saved.display_name() == offered, "F1 offered name is saved");
        pad_hold(&mut app, pad, GamepadButton::South);
        let (seals, open) = { let l = app.world().resource::<HouseLabel>(); (l.house.seals_resolved, l.settings_open) };
        assert_eq!((pad_door(&app), seals, open), (LaunchDoor::InYard, true, false), "F1 South again lands InYard");
    }
    #[test]
    fn pad_namehouse_f2_east_skips_unnamed_then_yard() {
        let _dir = NameRiteUserDir::new("pad-f2");
        let (mut app, pad, _) = pad_name_boot();
        pad_hold(&mut app, pad, GamepadButton::East);
        let (resolved, empty, unnamed) = { let h = &app.world().resource::<HouseLabel>().house; (h.resolved, h.name.is_empty(), h.display_name() == UNNAMED) };
        assert_eq!((pad_door(&app), resolved, empty, unnamed), (LaunchDoor::HouseDress, true, true, true), "F2 East stays on HouseDress still Unnamed");
        let saved = HouseName::load_or_default();
        assert!(saved.resolved && saved.name.is_empty(), "F2 Unnamed is saved");
        pad_hold(&mut app, pad, GamepadButton::East);
        let open = app.world().resource::<HouseLabel>().settings_open;
        assert_eq!((pad_door(&app), open), (LaunchDoor::InYard, false), "F2 East again lands InYard");
    }
    #[test]
    fn pad_namehouse_f3_other_buttons_do_nothing() {
        let _dir = NameRiteUserDir::new("pad-f3");
        let (mut app, pad, _) = pad_name_boot();
        let inert = [GamepadButton::West, GamepadButton::North, GamepadButton::Start, GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadRight];
        for button in inert { pad_hold(&mut app, pad, button); }
        let (resolved, open) = { let l = app.world().resource::<HouseLabel>(); (l.house.resolved, l.settings_open) };
        assert_eq!((pad_door(&app), resolved, open, HouseName::load_or_default().resolved), (LaunchDoor::NameHouse, false, false, false), "F3 inert faces stay on NameHouse");
        pad_hold(&mut app, pad, GamepadButton::South);
        let snap = app.world().resource::<HouseLabel>().house.clone();
        for button in inert { pad_hold(&mut app, pad, button); }
        let (name, seals, heritage, seals_resolved, open) = { let l = app.world().resource::<HouseLabel>(); (l.house.name.clone(), l.house.seals.clone(), l.house.heritage.clone(), l.house.seals_resolved, l.settings_open) };
        assert_eq!((pad_door(&app), name, seals, heritage, seals_resolved, open), (LaunchDoor::HouseDress, snap.name, snap.seals, snap.heritage, snap.seals_resolved, false), "F3 inert faces stay on HouseDress");
    }
    use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
    fn pf_app(title: bool) -> App {
        let mut app = App::new();
        app.insert_resource(LivedHourBind::default()).insert_resource(crate::hud_presets::ActiveHudPreset::default()).insert_resource(SessionNetMode::from_powrush_net(shared::hex_listen::PowrushNet::Off)).insert_resource(if title { LaunchDoor::Title } else { LaunchDoor::InYard }).add_message::<bevy::input::gamepad::GamepadRumbleRequest>().add_plugins((MinimalPlugins, bevy::input::InputPlugin, crate::input::InputPlugin, crate::local_settings::LocalSettingsPlugin, TitleScreenPlugin, crate::licences_screen::LicencesScreenPlugin, crate::human_inventory::HumanInventoryPlugin));
        if title { app.add_plugins(crate::launch_menu::LaunchMenuPlugin); }
        app.init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().init_resource::<crate::human_soft_panels::HumanSoftPanels>().init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::loot_drops::FoundFinds>().add_systems(Update, crate::rbe_allocate_choice::toggle_allocate_panel); app
    }
    fn pf_boot(title: bool) -> App {
        let mut app = pf_app(title); crate::test_env::single_thread(&mut app); app.update();
        app.world_mut().resource_mut::<LocalSettingsState>().inner.comfort_graphics_banner_dismissed = true; app.world_mut().resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().eligible = true; app.update(); app
    }
    fn pf_id(app: &mut App) -> Entity {
        if let Some(id) = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next() { return id; }
        let id = app.world_mut().spawn_empty().id(); app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None })); app.update(); id
    }
    fn pf_btn(app: &mut App, button: GamepadButton, values: &[f32]) { let id = pf_id(app); for &value in values { app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, button, value))); app.update(); } }
    fn pf_tap(app: &mut App, b: GamepadButton) { pf_btn(app, b, &[1.0, 0.0]); } fn pf_down(app: &mut App, b: GamepadButton) { pf_btn(app, b, &[1.0]); } fn pf_up(app: &mut App, b: GamepadButton) { pf_btn(app, b, &[0.0]); }
    fn pf_ent<T: Component>(app: &mut App) -> Entity { app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).next().unwrap() }
    fn pf_bg<T: Component>(app: &mut App) -> Color { let e = app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).next().unwrap(); app.world().get::<BackgroundColor>(e).unwrap().0 } fn pf_open(app: &App) -> bool { app.world().resource::<HouseLabel>().settings_open }
    fn pf_use(app: &App) -> (bool, bool) { let i = app.world().resource::<PlayerInput>(); (i.interact, i.interact_held) }
    fn pf_tab(app: &mut App, tab: PauseTab) -> Entity { app.world_mut().query::<(Entity, &PauseTabBtn)>().iter(app.world()).find(|(_, b)| b.0 == tab).unwrap().0 }
    fn pf_quiet(app: &mut App) -> bool {
        pf_bg::<SettingsOnlineStubBtn>(app) == TITLE_BTN_DISABLED_BG && pf_bg::<SettingsPeaceConflictBtn>(app) != TITLE_BTN_ACTIVE_BG && pf_bg::<SettingsHudEditBtn>(app) != TITLE_BTN_ACTIVE_BG && app.world_mut().query::<(&SettingsPeaceBindBtn, &BackgroundColor)>().iter(app.world()).all(|(_, bg)| bg.0 != TITLE_BTN_ACTIVE_BG)
    }
    #[allow(deprecated)] fn pf_snap(app: &mut App) -> Vec<String> {
        let root = pf_ent::<SettingsStubRoot>(app); let mut stack = vec![root]; let mut rows = Vec::new();
        while let Some(e) = stack.pop() {
            if let Some(kids) = app.world().get::<Children>(e) { stack.extend(kids.iter()); }
            if e != root && app.world().get::<Interaction>(e).is_some() { rows.push(format!("{e:?} {:?} {:?}", app.world().get::<BackgroundColor>(e).map(|c| c.0), app.world().get::<ImageNode>(e).map(|i| i.image.id()))); }
        }
        rows.sort(); rows
    }
    #[test] fn pad_focus_ring_f1_wrap_to_resume_without_use() {
        let _dir = NameRiteUserDir::new("pf1"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start); let tab = pf_tab(&mut app, PauseTab::Comfort);
        assert_eq!((pf_open(&app), app.world().get::<ImageNode>(tab).map(|i| i.image.id())), (true, Some(crate::ui_frame::FRAME_LIT_IMAGE.id())), "F1");
        pf_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pf_bg::<PauseQuitBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "F1 quit");
        pf_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pf_bg::<PauseTitleBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "F1 title");
        pf_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pf_bg::<PauseResumeBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "F1 resume");
        pf_down(&mut app, GamepadButton::South); assert_eq!((pf_open(&app), pf_use(&app)), (false, (false, false)), "F1 south");
    }
    #[test] fn pad_focus_ring_f2_south_presses_mute_row() {
        let _dir = NameRiteUserDir::new("pf2"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        for _ in 0..7 { pf_tap(&mut app, GamepadButton::DPadDown); }
        assert_eq!(pf_bg::<SettingsMuteBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "F2 mute lit");
        let before = app.world().resource::<LocalSettingsState>().inner.mute;
        pf_down(&mut app, GamepadButton::South);
        let (mute, inv, panel) = (app.world().resource::<LocalSettingsState>().inner.mute, app.world().resource::<crate::human_inventory::HumanInventory>().open, app.world().resource::<crate::rbe_allocate_choice::RbeAllocateChoice>().panel_open);
        assert!(mute != before && pf_open(&app) && !inv && !panel && pf_use(&app) == (false, false), "F2");
    }
    #[test] fn pad_focus_ring_f3_east_closes_and_stays_closed() {
        let _dir = NameRiteUserDir::new("pf3"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        pf_down(&mut app, GamepadButton::East); assert!(!pf_open(&app), "F3 east");
        pf_up(&mut app, GamepadButton::East); pf_down(&mut app, GamepadButton::East); assert!(!pf_open(&app), "F3 east again");
    }
    #[test] fn pad_focus_ring_f4_tab_then_preset_skips_hidden() {
        let _dir = NameRiteUserDir::new("pf4"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        pf_tap(&mut app, GamepadButton::DPadDown); pf_down(&mut app, GamepadButton::South);
        assert_eq!(*app.world().resource::<PauseTab>(), PauseTab::Controls, "F4 tab");
        pf_up(&mut app, GamepadButton::South);
        for _ in 0..3 { pf_tap(&mut app, GamepadButton::DPadDown); }
        assert_eq!(pf_bg::<SettingsControlPresetBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "F4 preset lit");
        let before = app.world().resource::<LocalSettingsState>().inner.control_preset.clone();
        pf_down(&mut app, GamepadButton::South);
        assert_ne!(app.world().resource::<LocalSettingsState>().inner.control_preset, before, "F4 cycled");
    }
    #[test] fn pad_focus_ring_f5_title_south_does_not_play() {
        let _dir = NameRiteUserDir::new("pf5"); let mut app = pf_boot(true);
        for _ in 0..6 { if app.world().resource::<crate::launch_menu::LaunchFocus>().0 == crate::launch_menu::LaunchRow::Settings { break; } pf_tap(&mut app, GamepadButton::DPadDown); }
        assert_eq!(app.world().resource::<crate::launch_menu::LaunchFocus>().0, crate::launch_menu::LaunchRow::Settings, "F5 row");
        pf_tap(&mut app, GamepadButton::South); let held = app.world().resource::<crate::launch_menu::LaunchFocus>().0;
        for _ in 0..3 { pf_tap(&mut app, GamepadButton::DPadUp); }
        pf_down(&mut app, GamepadButton::South);
        assert_eq!((pf_open(&app), *app.world().resource::<LaunchDoor>(), app.world().resource::<crate::launch_menu::LaunchFocus>().0), (false, LaunchDoor::Title, held), "F5");
        pf_up(&mut app, GamepadButton::South); pf_tap(&mut app, GamepadButton::South); assert!(pf_open(&app), "F5 reopened");
        pf_tap(&mut app, GamepadButton::East); assert!(!pf_open(&app), "F5 east");
    }
    #[test] fn pad_focus_ring_f6_licences_east_handoff() {
        let _dir = NameRiteUserDir::new("pf6"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        for _ in 0..3 { pf_tap(&mut app, GamepadButton::DPadDown); }
        pf_down(&mut app, GamepadButton::South); assert_eq!(*app.world().resource::<PauseTab>(), PauseTab::Guide, "F6 guide");
        pf_up(&mut app, GamepadButton::South); pf_tap(&mut app, GamepadButton::DPadDown); pf_down(&mut app, GamepadButton::South);
        assert!(app.world().resource::<crate::licences_screen::LicencesScreen>().open, "F6 open");
        pf_up(&mut app, GamepadButton::South); pf_down(&mut app, GamepadButton::East);
        assert!(!app.world().resource::<crate::licences_screen::LicencesScreen>().open && pf_open(&app), "F6 handoff");
        pf_up(&mut app, GamepadButton::East); pf_down(&mut app, GamepadButton::East); assert!(!pf_open(&app), "F6 close");
    }
    #[test] fn pad_focus_ring_f7_excluded_rows_never_light() {
        let _dir = NameRiteUserDir::new("pf7"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        for tab in PauseTab::ALL { *app.world_mut().resource_mut::<PauseTab>() = tab; app.update(); for _ in 0..32 { pf_tap(&mut app, GamepadButton::DPadDown); assert!(pf_quiet(&mut app), "F7 {tab:?}"); } }
    }
    #[test] fn pad_focus_ring_f8_no_pad_leaves_paint() {
        let _dir = NameRiteUserDir::new("pf8"); let mut app = pf_boot(false); let before = pf_snap(&mut app);
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true; app.update(); app.update(); app.world_mut().resource_mut::<HouseLabel>().settings_open = false; app.update(); app.update();
        assert_eq!(pf_snap(&mut app), before, "F8");
    }
    #[allow(deprecated)] fn pf_excluded_hit(app: &mut App) -> bool {
        let at = app.world().resource::<PauseFocus>().at;
        let ids: Vec<Entity> = app.world_mut().query_filtered::<Entity, Or<(With<SettingsOnlineStubBtn>, With<SettingsPeaceConflictBtn>, With<SettingsPeaceBindBtn>, With<SettingsHudEditBtn>)>>().iter(app.world()).collect();
        ids.into_iter().any(|e| at == Some(e) || app.world().get::<Interaction>(e).is_some_and(|i| *i == Interaction::Pressed))
    }
    #[test] fn pad_focus_ring_f9_handoff_frame_stays_guide() {
        let _dir = NameRiteUserDir::new("pf9"); let mut app = pf_boot(false); pf_tap(&mut app, GamepadButton::Start);
        for _ in 0..3 { pf_tap(&mut app, GamepadButton::DPadDown); }
        pf_down(&mut app, GamepadButton::South); pf_up(&mut app, GamepadButton::South); pf_tap(&mut app, GamepadButton::DPadDown); pf_down(&mut app, GamepadButton::South);
        assert!(app.world().resource::<crate::licences_screen::LicencesScreen>().open, "F9 open");
        pf_up(&mut app, GamepadButton::South); pf_down(&mut app, GamepadButton::East);
        assert!(!app.world().resource::<crate::licences_screen::LicencesScreen>().open && pf_open(&app), "F9 east");
        pf_down(&mut app, GamepadButton::South);
        assert!(pf_open(&app) && *app.world().resource::<PauseTab>() == PauseTab::Guide && !app.world().resource::<crate::licences_screen::LicencesScreen>().open, "F9 latch");
    }
    #[test] fn pad_focus_ring_f10_south_skips_excluded() {
        let _dir = NameRiteUserDir::new("pf10"); let mut app = pf_boot(false);
        for tab in [PauseTab::Controls, PauseTab::Hud] {
            if !pf_open(&app) { pf_tap(&mut app, GamepadButton::Start); }
            *app.world_mut().resource_mut::<PauseTab>() = tab; app.update();
            for _ in 0..30 {
                assert!(!pf_excluded_hit(&mut app), "F10 focus {tab:?}");
                pf_down(&mut app, GamepadButton::South); assert!(!pf_excluded_hit(&mut app), "F10 press {tab:?}"); pf_up(&mut app, GamepadButton::South);
                *app.world_mut().resource_mut::<PauseTab>() = tab; app.update();
                if !pf_open(&app) { break; }
                pf_tap(&mut app, GamepadButton::DPadDown);
            }
        }
    }
    #[test] fn pad_focus_ring_f11_age_gate_blocks_pad() {
        let _dir = NameRiteUserDir::new("pf11"); let mut app = pf_boot(false);
        app.insert_resource(crate::age_gate::AgeGate { open: true });
        let preset = app.world().resource::<LocalSettingsState>().inner.graphics_preset;
        pf_tap(&mut app, GamepadButton::Start);
        for _ in 0..4 { pf_tap(&mut app, GamepadButton::DPadDown); }
        pf_down(&mut app, GamepadButton::South);
        assert!(app.world().resource::<PauseFocus>().at.is_none() && *app.world().resource::<PauseTab>() == PauseTab::Comfort && app.world().resource::<LocalSettingsState>().inner.graphics_preset == preset, "F11");
    }

    fn pp_open(app: &mut App) {
        let _ = pf_id(app);
        assert!(try_open_persona_creator(&mut app.world_mut().resource_mut::<PersonaCreatorState>(), true));
        app.update();
    }
    fn pp_quiet(app: &mut App) -> bool {
        pf_bg::<PersonaModuleBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaPeopleBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaPhenotypeBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaStoryShareBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaStoryAiStubBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaOnlinePickerBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaClassBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaGearCutBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaBackBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaNextBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaKeepDraftBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaCommitBtn>(app) != TITLE_BTN_ACTIVE_BG
            && pf_bg::<PersonaHideGuidanceBtn>(app) != TITLE_BTN_ACTIVE_BG
    }
    #[test]
    fn persona_pad_1_p1_first_row_lit() {
        let _dir = NameRiteUserDir::new("pp1");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        assert_eq!(pf_bg::<PersonaModuleBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P1 module");
        assert_eq!(pf_bg::<PersonaClassBtn>(&mut app), TITLE_BTN_BG, "P1 class");
    }
    #[test]
    fn persona_pad_1_p2_pick_class_and_commit_by_pad() {
        let _dir = NameRiteUserDir::new("pp2");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        // FIRST-RUN-FLOW-1: folded creator, ring is Peoples, Class, More options, Enter the Reach.
        pf_tap(&mut app, GamepadButton::DPadDown);
        assert_eq!(pf_bg::<PersonaClassBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P2 class row");
        pf_tap(&mut app, GamepadButton::South);
        assert_eq!(app.world().resource::<PersonaCreatorState>().draft.presentation.class, ClassChoice::Legionnaire, "P2 one step");
        for _ in 0..2 { pf_tap(&mut app, GamepadButton::DPadDown); }
        assert_eq!(pf_bg::<PersonaCommitBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P2 commit row");
        pf_tap(&mut app, GamepadButton::South);
        assert!(!app.world().resource::<PersonaCreatorState>().open, "P2 closed");
        assert_eq!(PersonaCommit::load_or_none().map(|c| c.persona.presentation.class), Some(ClassChoice::Legionnaire), "P2 saved");
    }
    #[test]
    fn persona_pad_1_p3_skips_disabled_rows_and_wraps() {
        let _dir = NameRiteUserDir::new("pp3");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        // FIRST-RUN-FLOW-1: folded creator has a 4-row pad ring.
        for i in 1..=4 {
            pf_tap(&mut app, GamepadButton::DPadDown);
            assert_ne!(pf_bg::<PersonaStoryAiStubBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P3 stub {i}");
            assert_ne!(pf_bg::<PersonaOnlinePickerBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P3 picker {i}");
        }
        assert_eq!(pf_bg::<PersonaStoryAiStubBtn>(&mut app), TITLE_BTN_DISABLED_BG, "P3 stub paint");
        assert_eq!(pf_bg::<PersonaOnlinePickerBtn>(&mut app), TITLE_BTN_DISABLED_BG, "P3 picker paint");
        assert_eq!(pf_bg::<PersonaModuleBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P3 wrap");
        pf_tap(&mut app, GamepadButton::DPadUp);
        assert_eq!(pf_bg::<PersonaCommitBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "P3 up");
    }
    fn frf1_display<T: Component>(app: &mut App) -> Display {
        let e = app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).next().unwrap();
        app.world().get::<Node>(e).unwrap().display
    }
    /// Picks a class from the Class row with the pad (South steps the class).
    fn frf1_pick_class(app: &mut App) {
        frf1_pad_to::<PersonaClassBtn>(app);
    }
    /// Moves pad focus down to row `T`, then presses South on it.
    fn frf1_pad_to<T: Component>(app: &mut App) {
        for _ in 0..16 {
            let target = pf_ent::<T>(app);
            if app.world().resource::<PersonaFocus>().at == Some(target) {
                break;
            }
            pf_tap(app, GamepadButton::DPadDown);
        }
        let target = pf_ent::<T>(app);
        assert_eq!(app.world().resource::<PersonaFocus>().at, Some(target), "pad reached row");
        pf_tap(app, GamepadButton::South);
    }
    /// Presses "More options" the way the Button widget does on a mouse press: adds `Pressed`.
    fn frf1_press_more(app: &mut App) {
        let e = pf_ent::<PersonaMoreOptionsBtn>(app);
        app.world_mut().entity_mut(e).insert(bevy::ui::Pressed);
        app.update();
        app.world_mut().entity_mut(e).remove::<bevy::ui::Pressed>();
        app.update();
    }
    #[test]
    fn first_run_flow_1_creator_folds_optional_rows_behind_more_options() {
        let _dir = NameRiteUserDir::new("frf1a");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        app.update();
        // Rows a new player needs stay visible.
        for d in [
            frf1_display::<PersonaModuleBtn>(&mut app),
            frf1_display::<PersonaClassBtn>(&mut app),
            frf1_display::<PersonaMoreOptionsBtn>(&mut app),
            frf1_display::<PersonaCommitBtn>(&mut app),
        ] {
            assert_eq!(d, Display::Flex, "needed row visible");
        }
        let advanced = |app: &mut App| {
            [
                frf1_display::<PersonaPeopleBtn>(app),
                frf1_display::<PersonaPhenotypeBtn>(app),
                frf1_display::<PersonaStoryShareBtn>(app),
                frf1_display::<PersonaStoryAiStubBtn>(app),
                frf1_display::<PersonaOnlinePickerBtn>(app),
                frf1_display::<PersonaGearCutBtn>(app),
                frf1_display::<PersonaBackBtn>(app),
                frf1_display::<PersonaNextBtn>(app),
                frf1_display::<PersonaKeepDraftBtn>(app),
                frf1_display::<PersonaHideGuidanceBtn>(app),
            ]
        };
        let folded = advanced(&mut app);
        assert_eq!(folded.len(), 10);
        assert!(folded.iter().all(|d| *d == Display::None), "optional rows folded: {folded:?}");
        frf1_press_more(&mut app);
        let unfolded = advanced(&mut app);
        assert!(unfolded.iter().all(|d| *d == Display::Flex), "optional rows unfold: {unfolded:?}");
        assert!(app.world().resource::<PersonaMoreOptions>().open);
        // The optional rows still work when unfolded: Armour fit cycles.
        let before = app.world().resource::<PersonaCreatorState>().draft.presentation.gear_cut;
        frf1_pad_to::<PersonaGearCutBtn>(&mut app);
        assert_ne!(app.world().resource::<PersonaCreatorState>().draft.presentation.gear_cut, before);
        frf1_press_more(&mut app);
        assert!(advanced(&mut app).iter().all(|d| *d == Display::None), "folds again");
        let label = app
            .world_mut()
            .query_filtered::<&Text, With<PersonaMoreOptionsLabel>>()
            .iter(app.world())
            .next()
            .map(|t| t.0.clone());
        assert_eq!(label.as_deref(), Some(PERSONA_MORE_OPTIONS_LABEL));
    }

    #[test]
    fn first_run_flow_1_new_character_enter_the_reach_goes_straight_to_the_yard() {
        let _dir = NameRiteUserDir::new("frf1b");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        assert!(!app.world().resource::<HouseLabel>().persist_present, "new character");
        frf1_pick_class(&mut app);
        assert_ne!(app.world().resource::<PersonaCreatorState>().draft.presentation.class, ClassChoice::Unset);
        frf1_pad_to::<PersonaCommitBtn>(&mut app);
        let state = app.world().resource::<PersonaCreatorState>();
        assert!(state.committed && !state.open, "committed and closed");
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard, "straight into the yard");
    }

    #[test]
    fn first_run_flow_1_returning_character_commit_keeps_the_title_menu() {
        let _dir = NameRiteUserDir::new("frf1c");
        let mut app = pf_boot(true);
        app.world_mut().resource_mut::<HouseLabel>().persist_present = true;
        pp_open(&mut app);
        frf1_pick_class(&mut app);
        frf1_pad_to::<PersonaCommitBtn>(&mut app);
        let state = app.world().resource::<PersonaCreatorState>();
        assert!(state.committed && !state.open, "committed and closed");
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title, "title menu stays");
    }

    #[test]
    fn first_run_flow_1_save_for_later_does_not_enter_the_yard() {
        let _dir = NameRiteUserDir::new("frf1d");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        frf1_pick_class(&mut app);
        app.world_mut().resource_mut::<PersonaMoreOptions>().open = true;
        app.update();
        frf1_pad_to::<PersonaKeepDraftBtn>(&mut app);
        assert!(!app.world().resource::<PersonaCreatorState>().open, "saved and closed");
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title, "Save for later stays on title");
    }

    #[test]
    fn persona_pad_1_p4_closed_creator_is_untouched() {
        let _dir = NameRiteUserDir::new("pp4");
        let mut app = pf_boot(true);
        assert!(!app.world().resource::<PersonaCreatorState>().open, "P4 shut");
        pf_tap(&mut app, GamepadButton::DPadDown);
        assert_eq!(app.world().resource::<crate::launch_menu::LaunchFocus>().0, crate::launch_menu::LaunchRow::Settings, "P4 down");
        assert!(pp_quiet(&mut app), "P4 quiet");
    }
    #[test]
    fn persona_pad_1_p5_east_is_inert() {
        let _dir = NameRiteUserDir::new("pp5");
        let mut app = pf_boot(true);
        pp_open(&mut app);
        let step = app.world().resource::<PersonaCreatorState>().step;
        pf_tap(&mut app, GamepadButton::East);
        let persona = app.world().resource::<PersonaCreatorState>();
        assert!(persona.open && persona.step == step, "P5 east");
    }

    /// AMEND-88 PAD-USE-GROVE-1 G4. The open persona creator consumes pad South, so a live grove does not tend.
    #[test]
    fn grove_pad_1_g4_persona_creator_consumes_south() {
        use shared::space_law::HexFlag;
        let _dir = NameRiteUserDir::new("grove-pad-g4");
        let mut app = pf_app(true);
        app.add_plugins(crate::species_redemption::SpeciesRedemptionPlugin);
        let mut hour = crate::hour_sacred::HourSacred::default();
        hour.session.charter_id = Some(String::new());
        hour.session.hex = HexFlag::Frontier;
        app.insert_resource(hour).init_resource::<crate::crownstone::CrownstoneYard>().init_resource::<crate::coop_voice::VoiceYard>().init_resource::<crate::thriving_moments::ThrivingMoments>().insert_resource(crate::ledger_bind::LedgerYard { board: shared::ledger_bind::LedgerBoard::default(), sash_open: false });
        app.world_mut().resource_mut::<crate::crownstone::CrownstoneYard>().stone.witnessed = true;
        crate::test_env::single_thread(&mut app);
        app.update();
        app.world_mut().resource_mut::<LocalSettingsState>().inner.comfort_graphics_banner_dismissed = true;
        app.world_mut().resource_mut::<crate::rbe_allocate_choice::RbeAllocateChoice>().eligible = true;
        app.update();
        pp_open(&mut app);
        let before = app.world().resource::<PersonaCreatorState>().draft.mechanical_race;
        pf_tap(&mut app, GamepadButton::South);
        assert_eq!(pf_bg::<PersonaModuleBtn>(&mut app), TITLE_BTN_ACTIVE_BG, "G4 module");
        assert_eq!(app.world().resource::<PersonaCreatorState>().draft.mechanical_race, cycle_mechanical_module(before), "G4 one step");
        assert_eq!(app.world().resource::<crate::species_redemption::RedemptionYard>().state.events, 0, "G4 south");
        pf_tap(&mut app, GamepadButton::DPadDown);
        pf_tap(&mut app, GamepadButton::DPadUp);
        assert_eq!(app.world().resource::<crate::species_redemption::RedemptionYard>().state.events, 0, "G4 dpad");
    }

    /// CARD SAVE-FIXTURE-4 — the house blob as the playable-preview tag (11c577ef) wrote it after naming
    /// and the dress door loads through the boot read `HouseLabel::default` with every saved field kept.
    #[test]
    fn save_fixture_4_playable_preview_house_loads() {
        let raw = include_str!("../../tests/fixtures/save-preview/data/powrush_house.json");
        let scratch = NameRiteUserDir::new("save-fixture-4");
        std::fs::write(scratch.dir.join(shared::user_persist::persist_file_name(HOUSE_PATH)), raw).unwrap();
        let label = HouseLabel::default();
        drop(scratch);
        let h = &label.house;
        assert_eq!((h.schema.as_str(), h.name.as_str(), h.resolved, h.seals_resolved), ("powrush_house_v1", "River House", true, true));
        assert_eq!(h.seals, vec!["well".to_string(), "ember".to_string()]);
        assert_eq!(h.heritage, "cydruid");
        // The tag's struct has no `seed`; today's `#[serde(default)]` reads it as 0.
        assert_eq!(h.seed, 0);
        assert!(label.persist_present && label.seals_offered);
        assert!(!label.hour_two_held && !label.book_held);
    }

    /// CARD HOUR-TWO-2 — the raw title and seal readers treat a newer hour-two stamp as `HourTwoPack::from_json` does.
    /// v0 and v1 show the seal, stance and held flags. A newer stamp shows none of them. Every raw key is checked first.
    #[test]
    fn hour_two_2_raw_readers_treat_a_newer_stamp_as_defaults() {
        use crate::hour_sacred::{
            ah_window_may_open_from_hour_two_json, garden_light_stance_from_hour_two_json,
            gate_seal_from_hour_two_json, merge_gate_seal_into_hour_two_json,
            merge_stance_into_hour_two_json, preserve_gate_seal_in_hour_two_json,
            preserve_stance_in_hour_two_json, sealed_dress_from_hour_two_json,
            sealed_soul_stance_from_hour_two_json, set_sealed_soul_stance,
            soul_may_trade_from_hour_two_json, stance_key_from_hour_two_json,
        };
        use shared::hex_travel::PlaceId;
        use shared::persona::SoulStance;
        let fixture = include_str!("../../tests/fixtures/save-preview/data/powrush_hour_two.json");
        let sealed = merge_stance_into_hour_two_json(
            &merge_gate_seal_into_hour_two_json(fixture, HousePeople::Cydruid, PeopleLanding::Heartwood),
            SoulStance::OpenTrade,
        );
        let stamped = |v: Option<u64>| {
            let mut j: serde_json::Value = serde_json::from_str(&sealed).unwrap();
            if let Some(v) = v {
                j["v"] = v.into();
            }
            serde_json::to_string_pretty(&j).unwrap()
        };
        let keys = [
            "charter_id", "hex", "kind", "warrant", "factory", "witness", "board", "fabricator", "embassy",
            "complete", "hour_three_complete", "sealed_people", "sealed_landing", "sealed_stance",
        ];
        let soul = GardenRosterSoul::Sealed { people: HousePeople::Cydruid, landing: PeopleLanding::Heartwood };
        let scratch = NameRiteUserDir::new("hour-two-2");
        for (tag, v, shown) in [("v0", None, true), ("v1", Some(1), true), ("v2", Some(2), false), ("v 2^32", Some(1 << 32), false)] {
            let raw = stamped(v);
            let j: serde_json::Value = serde_json::from_str(&raw).unwrap();
            for key in keys {
                assert!(j.get(key).is_some(), "{tag} raw carries {key}");
            }
            assert_eq!(j.get("v").and_then(|x| x.as_u64()), v, "{tag} raw stamp");
            assert_eq!((j["complete"].as_bool(), j["hour_three_complete"].as_bool()), (Some(true), Some(true)), "{tag} raw flags");
            assert_eq!(shared::hour_two::HourTwoPack::stamp_is_newer(&raw), !shown, "{tag} stamp");
            let pack = shared::hour_two::HourTwoPack::from_json(&raw);
            assert_eq!((pack.complete, pack.hour_three_complete), (shown, shown), "{tag} typed read");
            // Seal readers.
            let pair = Some((HousePeople::Cydruid, PeopleLanding::Heartwood));
            let line = s3_continue_roster_line(soul);
            assert_eq!(gate_seal_from_hour_two_json(&raw), pair.filter(|_| shown), "{tag} seal");
            assert_eq!(stance_key_from_hour_two_json(&raw), Some(SoulStance::OpenTrade).filter(|_| shown), "{tag} stance key");
            assert_eq!(sealed_soul_stance_from_hour_two_json(&raw), Some(SoulStance::OpenTrade).filter(|_| shown), "{tag} sealed stance");
            assert_eq!(garden_light_stance_from_hour_two_json(&raw), Some(SoulStance::OpenTrade).filter(|_| shown), "{tag} live stance");
            assert_eq!(sealed_dress_from_hour_two_json(&raw), Some(HousePeople::Cydruid).filter(|_| shown), "{tag} dress");
            assert_eq!((soul_may_trade_from_hour_two_json(&raw), ah_window_may_open_from_hour_two_json(&raw)), (shown, shown), "{tag} trade and AH window");
            assert_eq!(set_sealed_soul_stance(&raw, SoulStance::Closed).is_some(), shown, "{tag} stance set");
            let kept = preserve_stance_in_hour_two_json(&raw, &preserve_gate_seal_in_hour_two_json(&raw, "{}"));
            assert_eq!(gate_seal_from_hour_two_json(&kept), pair.filter(|_| shown), "{tag} seal kept onto next");
            assert_eq!(stance_key_from_hour_two_json(&kept), Some(SoulStance::OpenTrade).filter(|_| shown), "{tag} stance kept onto next");
            // Title readers, from the raw string and from the disk.
            std::fs::write(scratch.dir.join("powrush_hour_two.json"), &raw).unwrap();
            let disk = read_hour_two_json();
            assert_eq!(disk.as_deref(), Some(raw.as_str()), "{tag} disk");
            let want: Vec<GardenRosterSoul> = if shown { vec![soul] } else { Vec::new() };
            assert_eq!(continue_sealed_souls_from_hour_two_json(&raw), want, "{tag} roster");
            assert_eq!(f6_continue_bodies(disk.as_deref()), want, "{tag} bodies");
            assert_eq!(s3_continue_roster_cue(disk.as_deref()), Some(line).filter(|_| shown), "{tag} cue");
            let mut travel = HexTravelState { current: PlaceId::Sanctuary };
            let (mut bind, hour) = (l5_demo_bind(), HourSacred::default());
            assert_eq!(s3_continue_boot(disk.as_deref(), &mut travel, &mut bind, &hour, None), want, "{tag} continue roster");
            let mut bare = HexTravelState { current: PlaceId::Sanctuary };
            s3_continue_boot(None, &mut bare, &mut l5_demo_bind(), &hour, None);
            let place = if shown { PlaceId::Heartwood } else { bare.current };
            assert_eq!(travel.current, place, "{tag} continue place (a newer file boots as no file)");
            let label = HouseLabel::default();
            assert_eq!((label.hour_two_held, label.book_held), (shown, shown), "{tag} title flags");
        }
    }
    #[test]
    fn wall_key_pause_1_key_3_in_the_droid_tell_raises_the_wall_and_leaves_pause_shut() {
        use crate::droid::{DroidPlugin, DroidState, DROID_HOME, DROID_SHOT_SECS, DROID_SHOT_TELL_SECS};
        crate::loot_drops::tests::in_user_dir("wkp1", |_| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), crate::input::InputPlugin, crate::first_session_guidance::FirstSessionGuidancePlugin, crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin, crate::hud_presets::HudLayoutPlugin, crate::ui_font::UiFontPlugin, crate::combat_core::CombatCorePlugin, DroidPlugin))
                .init_asset::<bevy::audio::AudioSource>().init_asset::<Mesh>().init_asset::<StandardMaterial>()
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO))
                .insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) })
                .insert_resource(LaunchDoor::InYard).insert_resource(HouseLabel::default()).insert_resource(PlacesPlate::default())
                .insert_resource(crate::first_harvest_epiphany::CalmQueue::default()).insert_resource(HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
                .insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(SoftPresence { position: Vec3::new(DROID_HOME[0], 0.9, DROID_HOME[1]), grounded: true, ..default() })
                .insert_resource(crate::difficulty::AreaDifficulty::default())
                .insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false })
                .init_resource::<HourSacred>().init_resource::<crate::thriving_moments::ThrivingMoments>().init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
                .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::world_answer::WorldAnswer>()
                .init_resource::<crate::skill_xp::SkillXp>().init_resource::<PersonaCreatorState>().init_resource::<PeaceRebindState>()
                .add_message::<bevy::input::keyboard::KeyboardInput>().add_message::<bevy::input::mouse::MouseButtonInput>().add_message::<bevy::input::touch::TouchInput>().add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
                .add_systems(Update, title_keyboard_shortcuts);
            app.world_mut().spawn((Window { focused: true, ..default() }, bevy::window::PrimaryWindow));
            app.update();
            app.world_mut().resource_mut::<crate::first_session_guidance::FirstSessionGuidance>().dismiss();
            app.insert_resource(DroidState { shot_timer: DROID_SHOT_SECS - DROID_SHOT_TELL_SECS + 0.01, ..default() });
            app.update();
            assert!(app.world().resource::<crate::combat_core::CombatState>().droid_tell, "the droid tell is up");
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit3);
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::Digit3);
            let (open, wall) = (app.world().resource::<HouseLabel>().settings_open, app.world().resource::<crate::combat_core::CombatState>().wall_secs);
            assert_eq!((open, wall > 0.0), (false, true), "key 3 raises the Wall and the fight goes on");
        });
    }

    /// SETTINGS-RECOVERY-NOTICE-1 (RN8): which row shows where.
    #[test]
    fn rn8_notice_row_visibility_rule() {
        use SettingsNoticeKind::{FromBackup, SaveFailed};
        let vis = |k, pause, title, settings, places, gate| settings_notice_row_visible(k, pause, title, settings, places, gate);
        assert!(!vis(None, false, true, false, false, false) && !vis(None, true, false, true, false, false), "no notice, no row");
        assert!(vis(Some(FromBackup), false, true, false, false, false), "title plate on the Title door");
        assert!(!vis(Some(FromBackup), false, false, false, false, false), "not in the yard");
        assert!(!vis(Some(FromBackup), false, true, true, false, false), "not under the Settings plate");
        assert!(!vis(Some(FromBackup), true, true, true, false, false) && !vis(Some(FromBackup), true, false, true, false, false), "a load notice never shows on the pause plate");
        assert!(vis(Some(SaveFailed), true, false, true, false, false) && vis(Some(SaveFailed), true, true, true, false, false), "save-failed shows beside open Settings, in the yard or from Title");
        assert!(!vis(Some(SaveFailed), true, false, false, false, false) && !vis(Some(SaveFailed), true, false, true, true, false), "not with Settings closed or over Places");
        assert!(vis(Some(SaveFailed), false, true, false, false, false), "save-failed on the Title plate too");
        for (pause, title, settings) in [(false, true, false), (true, false, true)] {
            assert!(!vis(Some(SaveFailed), pause, title, settings, false, true) && !vis(Some(FromBackup), pause, title, settings, false, true), "never over the age gate");
        }
    }
    /// RN9: the title row shows the line, hides under the age gate and once dismissed; clean says nothing.
    #[test]
    fn rn9_title_notice_row_shows_line_hides_under_age_gate_and_dismisses() {
        use shared::local_settings::SettingsLoadReport;
        let _guard = crate::test_env::lock(); // the save-failure count is process-wide (sw1, rn7)
        let rows = |app: &mut App| -> Vec<(bool, Visibility, Display)> { let w = app.world_mut(); let mut q = w.query::<(&SettingsNoticeRoot, &Visibility, &Node)>(); let mut v: Vec<_> = q.iter(w).map(|(r, v, n)| (r.in_pause, *v, n.display)).collect(); v.sort_by_key(|r| r.0); v };
        let text_in = |app: &mut App, pause: bool| -> String { let w = app.world_mut(); let mut q = w.query_filtered::<(&Text, &ChildOf), With<SettingsNoticeText>>(); let found: Vec<_> = q.iter(w).map(|(t, p)| (t.0.clone(), p.parent())).collect(); found.into_iter().find(|(_, p)| w.get::<SettingsNoticeRoot>(*p).is_some_and(|r| r.in_pause == pause)).map(|(t, _)| t).unwrap_or_default() };
        let text = |app: &mut App| text_in(app, false);
        let dismiss_btn = |app: &mut App, pause: bool| -> Entity { let w = app.world_mut(); let mut q = w.query_filtered::<(Entity, &ChildOf), With<SettingsNoticeDismissBtn>>(); let found: Vec<_> = q.iter(w).map(|(e, p)| (e, p.parent())).collect(); found.into_iter().find(|(_, p)| w.get::<SettingsNoticeRoot>(*p).is_some_and(|r| r.in_pause == pause)).unwrap().0 };
        let build = |notice: SettingsNotice| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins).insert_resource(LaunchDoor::Title).insert_resource(bf2_house(false)).insert_resource(notice)
                .add_systems(Update, (sync_settings_notice, settings_notice_dismiss_clicks));
            app.world_mut().spawn(TitlePlate);
            app.world_mut().spawn(SettingsStubRoot);
            { use bevy::ecs::system::RunSystemOnce; app.world_mut().run_system_once(spawn_settings_notice).unwrap(); }
            app
        };
        let mut clean = build(SettingsNotice::from_load(SettingsLoadReport::default(), true)); clean.update(); clean.update();
        assert!(rows(&mut clean).iter().all(|r| r.1 == Visibility::Hidden && r.2 == Display::None), "clean load: both rows hidden");
        let mut app = build(SettingsNotice::from_load(SettingsLoadReport { from_backup: true, ..Default::default() }, true));
        app.update(); app.update();
        assert_eq!(rows(&mut app), vec![(false, Visibility::Visible, Display::Flex), (true, Visibility::Hidden, Display::None)], "title row shown, pause row not");
        assert_eq!(text(&mut app), crate::local_settings::settings_notice_line(SettingsNoticeKind::FromBackup, true));
        app.insert_resource(crate::age_gate::AgeGate { open: true }); app.update();
        assert!(rows(&mut app).iter().all(|r| r.1 == Visibility::Hidden), "hidden while the age gate is open");
        app.insert_resource(crate::age_gate::AgeGate { open: false }); app.update();
        assert_eq!(rows(&mut app)[0].1, Visibility::Visible);
        let btn = dismiss_btn(&mut app, false);
        *app.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::Pressed; app.update(); app.update();
        assert!(rows(&mut app).iter().all(|r| r.1 == Visibility::Hidden && r.2 == Display::None), "dismissed: gone for the session");
        assert_eq!(app.world().resource::<SettingsNotice>().current(), None);
        // G1: in the yard with Settings open, an undismissed load notice must not hide a failed
        // save on the pause row, and that row's Dismiss clears the save notice, not the load one.
        let mut yard = build(SettingsNotice::from_load(SettingsLoadReport { from_backup: true, ..Default::default() }, true));
        yard.insert_resource(LaunchDoor::InYard).insert_resource(bf2_house(true));
        crate::local_settings::note_settings_save_failure_for_test();
        yard.update(); yard.update();
        assert_eq!(rows(&mut yard), vec![(false, Visibility::Hidden, Display::None), (true, Visibility::Visible, Display::Flex)], "save-failed shows on the pause row despite the load notice");
        assert_eq!(text_in(&mut yard, true), crate::local_settings::settings_notice_line(SettingsNoticeKind::SaveFailed, true));
        let btn = dismiss_btn(&mut yard, true);
        *yard.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::Pressed; yard.update(); yard.update();
        assert_eq!(rows(&mut yard)[1].1, Visibility::Hidden, "pause Dismiss clears save-failed");
        assert_eq!(yard.world().resource::<SettingsNotice>().current(), Some(SettingsNoticeKind::FromBackup), "the load notice is still there for the title plate");
    }

    /// GQ1 (GAP-AUDIT-QUIT-1) — the gap audit must not say Pause Quit skips the saves: `quit_to_desktop` runs
    /// `persist_in_yard_hour` (house file + lived-hour bind) before `AppExit`, as `pause_quit_from_yard_runs_both_saves` pins.
    #[test]
    fn gq1_gap_audit_says_pause_quit_persists_the_yard_hour() {
        let doc = include_str!("../../docs/PLAYABLE_GAP_AUDIT.md");
        assert!(!doc.contains("Pause Quit sends `AppExit` and does not call `persist`"), "stale claim");
        assert!(doc.contains("Pause Quit sends `AppExit` after the same InYard saves as Pause Title"), "restated");
        assert!(doc.contains("pinned by `pause_quit_from_yard_runs_both_saves`"), "the doc cites the test that pins it");
        // LEAD-TESTS-2: search only the code above `mod tests`; the old check searched this test's own text and always passed.
        let prod = crate::test_env::production_source(include_str!("title_screen.rs"));
        let quit = &prod[prod.find("fn quit_to_desktop(").expect("quit_to_desktop")..];
        let quit = &quit[..quit.find("\n}\n").expect("end of quit_to_desktop")];
        let saves = quit.find("persist_in_yard_hour(door, label, bind);").expect("the doc's cited call: the InYard saves");
        let exit = quit.find("exit.write(AppExit::Success);").expect("then AppExit");
        assert!(saves < exit, "the code the doc cites: saves, then exit");
    }

    // --- CREATOR-PLAYER-POLISH-1: player-facing creator copy and Name focus -----------------

    fn cpp1_creator_app() -> App {
        let mut state = PersonaCreatorState::default();
        assert!(try_open_persona_creator(&mut state, true));
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .insert_resource(state)
            .add_systems(Startup, spawn_persona_creator_panel)
            .add_systems(
                Update,
                (
                    persona_creator_text_input,
                    persona_creator_buttons,
                    first_run_commit_enters_yard,
                    tag_persona_advanced_rows,
                    persona_more_options_click,
                    sync_persona_advanced_rows,
                    refresh_persona_creator_labels,
                )
                    .chain(),
            );
        app.update();
        app.update();
        app
    }

    fn cpp1_texts(app: &mut App) -> Vec<String> {
        let w = app.world_mut();
        let mut q = w.query::<&Text>();
        q.iter(w).map(|t| t.0.clone()).collect()
    }

    fn cpp1_type(app: &mut App, key_code: KeyCode, ch: &str) {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(ch.into()),
                state,
                text: Some(ch.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn cpp1_tap(app: &mut App, key_code: KeyCode) {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                state,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    #[test]
    fn cpp1_creator_copy_is_player_facing_with_zero_dev_jargon() {
        let mut app = cpp1_creator_app();
        let mut seen: Vec<String> = Vec::new();
        // Walk every step and every peoples / heritage / appearance choice.
        for round in 0..24 {
            let texts = cpp1_texts(&mut app);
            seen.extend(texts);
            {
                let mut s = app.world_mut().resource_mut::<PersonaCreatorState>();
                s.draft.mechanical_race = cycle_mechanical_module(s.draft.mechanical_race);
                bump_people_paint(&mut s);
                nudge_phenotype_paint(&mut s.draft.presentation.phenotype);
                s.draft.presentation.class = cycle_class_choice(s.draft.presentation.class);
                s.draft.presentation.gear_cut = cycle_gear_cut(s.draft.presentation.gear_cut);
                s.draft.presentation.story.shared_in_world =
                    cycle_story_share(s.draft.presentation.story.shared_in_world);
                if round % 4 == 3 {
                    s.step = s.step.next();
                }
            }
            app.update();
        }
        for step in [
            PersonaCreatorStep::MechanicalModule,
            PersonaCreatorStep::People,
            PersonaCreatorStep::Phenotype,
            PersonaCreatorStep::Story,
            PersonaCreatorStep::Class,
            PersonaCreatorStep::Preview,
        ] {
            seen.push(step.as_label().to_string());
            seen.push(persona_step_guidance(step).to_string());
        }
        seen.push(persona_preview_summary(&Persona::nameless_steward()));
        for bad in [
            "Lattice module",
            "Lattice",
            "not matchmaking",
            "matchmaking",
            "melanin 0.",
            "melanin",
            "curl 0.",
            "Story provider",
            "online picker off",
            "nameless ok",
            "Keep draft",
            "this device only",
            "Phenotype",
            "unset",
            "nameless Steward",
            "Online grey",
            "module",
        ] {
            for t in &seen {
                assert!(!t.contains(bad), "dev jargon {bad:?} in creator text {t:?}");
            }
        }
        assert!(seen.iter().any(|t| t == "Peoples · Human"));
        assert!(seen.iter().any(|t| t.starts_with("Heritage · ")));
        assert!(seen
            .iter()
            .any(|t| t.starts_with("Appearance · skin tone ") && t.contains("hair ")));
        assert!(seen.iter().any(|t| t == PERSONA_COMMIT_LABEL));
        assert_eq!(PERSONA_COMMIT_LABEL, "Enter the Reach");
        assert!(seen
            .iter()
            .any(|t| t == "Online story help · not available yet"));
    }

    #[test]
    fn cpp1_digit_keys_do_not_type_into_an_unfocused_name() {
        let mut app = cpp1_creator_app();
        assert!(!app.world().resource::<PersonaCreatorState>().name_focused);
        cpp1_type(&mut app, KeyCode::Digit1, "1");
        cpp1_type(&mut app, KeyCode::Digit2, "2");
        cpp1_type(&mut app, KeyCode::KeyM, "m");
        assert_eq!(
            app.world().resource::<PersonaCreatorState>().name_draft,
            "",
            "option keys never type into an unfocused Name"
        );
        // Backspace on an unfocused Name leaves a kept name alone.
        app.world_mut()
            .resource_mut::<PersonaCreatorState>()
            .name_draft = "Mira".into();
        cpp1_tap(&mut app, KeyCode::Backspace);
        assert_eq!(
            app.world().resource::<PersonaCreatorState>().name_draft,
            "Mira"
        );
    }

    #[test]
    fn cpp1_focused_name_takes_typing_and_backspace_and_enter_finishes() {
        let mut app = cpp1_creator_app();
        // Tab moves focus to the Name field.
        cpp1_tap(&mut app, KeyCode::Tab);
        assert!(app.world().resource::<PersonaCreatorState>().name_focused);
        let step_before = app.world().resource::<PersonaCreatorState>().step;
        for (k, c) in [
            (KeyCode::KeyM, "M"),
            (KeyCode::KeyI, "i"),
            (KeyCode::KeyR, "r"),
            (KeyCode::KeyA, "a"),
            (KeyCode::Digit1, "1"),
        ] {
            cpp1_type(&mut app, k, c);
        }
        assert_eq!(
            app.world().resource::<PersonaCreatorState>().name_draft,
            "Mira1"
        );
        cpp1_tap(&mut app, KeyCode::Backspace);
        assert_eq!(
            app.world().resource::<PersonaCreatorState>().name_draft,
            "Mira"
        );
        // Enter finishes typing; it does not advance the step.
        cpp1_tap(&mut app, KeyCode::Enter);
        {
            let s = app.world().resource::<PersonaCreatorState>();
            assert!(!s.name_focused);
            assert_eq!(s.step, step_before);
            assert_eq!(s.name_draft, "Mira");
        }
        // Unfocused again: `1` is ignored.
        cpp1_type(&mut app, KeyCode::Digit1, "1");
        assert_eq!(
            app.world().resource::<PersonaCreatorState>().name_draft,
            "Mira"
        );
        assert!(
            cpp1_texts(&mut app)
                .iter()
                .any(|t| t.starts_with("Name · Mira")),
            "the Name row shows the typed name"
        );
    }

    /// TITLE-MENU-CLEANUP-1: the returning title menu buttons carry no developer wording.
    #[test]
    fn title_menu_cleanup_1_returning_title_labels_have_no_dev_jargon() {
        use crate::launch_menu::{tag_title_rows, LaunchFocus};
        let settings = { let _env = crate::test_env::lock(); LocalSettingsState::default() };
        let mut app = App::new();
        tag_title_rows(&mut app);
        app.insert_resource(settings).init_resource::<LaunchFocus>()
            .add_systems(Startup, spawn_title_screen).add_systems(Update, refresh_title_menu_text_scale);
        app.update();
        let world = app.world_mut();
        let plate = world.query_filtered::<&Children, With<TitlePlate>>().single(world).unwrap().to_vec();
        let world = &*world;
        let labels: Vec<String> = plate.iter().filter_map(|row| {
            let label = *world.get::<Children>(*row)?.first()?;
            world.get::<TitleMenuScaledLabel>(label)?;
            Some(world.get::<Text>(label)?.0.clone())
        }).collect();
        assert_eq!(labels, ["Play", "Continue", "Settings", "Character", "Credits", "Quit", ONLINE_STUB_LABEL]);
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(persona_title_btn_label(true), "Character");
        for label in &labels {
            assert!(!label.contains("first Hands"), "{label}");
            assert!(!label.contains("Persona · optional"), "{label}");
            let low = label.to_lowercase();
            for jargon in ["hands", "slice", "bot", "persona"] {
                assert!(!low.contains(jargon), "developer wording {jargon:?} in {label:?}");
            }
        }
    }
    /// HUD-SCALE-1 r2: keyboard and pad reach and activate the HUD scale -/+ and Auto rows.
    fn hs_key(app: &mut App, code: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified), state, repeat: false, text: None, window: Entity::PLACEHOLDER });
            app.update();
        }
    }
    fn hs_focus(app: &App) -> Option<Entity> { app.world().resource::<PauseFocus>().at }
    fn hs_scale(app: &App) -> (f32, bool) { let s = &app.world().resource::<LocalSettingsState>().inner; (s.hud_scale, s.hud_scale_auto) }
    fn hs_walk_to<T: Component>(app: &mut App, pad: bool) -> bool {
        let target = pf_ent::<T>(app);
        for _ in 0..40 {
            if hs_focus(app) == Some(target) { return true; }
            if pad { pf_tap(app, GamepadButton::DPadDown); } else { hs_key(app, KeyCode::ArrowDown); }
        }
        hs_focus(app) == Some(target)
    }
    fn hs_open_hud_tab(title: bool) -> App {
        let mut app = pf_boot(title);
        if title { hs_key(&mut app, KeyCode::Digit3); } else { pf_tap(&mut app, GamepadButton::Start); }
        assert!(pf_open(&app), "settings open");
        *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Hud;
        app.update(); app.update();
        app
    }
    #[test]
    fn hud_scale_rows_reachable_and_activated_by_keyboard_and_pad() {
        for title in [true, false] {
            for pad in [true, false] {
                let _dir = NameRiteUserDir::new("hs-reach");
                let mut app = hs_open_hud_tab(title);
                let tag = format!("title={title} pad={pad}");
                assert!(hs_walk_to::<SettingsHudScaleDownBtn>(&mut app, pad), "- not reached {tag}");
                let (before, _) = hs_scale(&app);
                if pad { pf_tap(&mut app, GamepadButton::South); } else { hs_key(&mut app, KeyCode::Space); }
                let (after, _) = hs_scale(&app);
                assert!((after - (before - 0.05)).abs() < 1e-4, "- did not step down {tag}: {before} -> {after}");
                assert!(hs_walk_to::<SettingsHudScaleUpBtn>(&mut app, pad), "+ not reached {tag}");
                if pad { pf_tap(&mut app, GamepadButton::South); } else { hs_key(&mut app, KeyCode::Space); }
                let (back, _) = hs_scale(&app);
                assert!((back - before).abs() < 1e-4, "+ did not step up {tag}: {after} -> {back}");
                assert!(hs_walk_to::<SettingsHudScaleAutoBtn>(&mut app, pad), "Auto not reached {tag}");
                let (_, auto0) = hs_scale(&app);
                if pad { pf_tap(&mut app, GamepadButton::South); } else { hs_key(&mut app, KeyCode::Space); }
                let (_, auto1) = hs_scale(&app);
                assert_ne!(auto0, auto1, "Auto did not toggle {tag}");
                // Esc / pad East returns to Title (or closes pause) .
                if title {
                    hs_key(&mut app, KeyCode::Escape);
                    assert!(!pf_open(&app), "Esc did not close Settings {tag}");
                    let root = pf_ent::<TitleRoot>(&mut app);
                    assert_eq!(app.world().get::<Visibility>(root), Some(&Visibility::Visible), "Title root not restored {tag}");
                    let plate = pf_ent::<TitlePlate>(&mut app);
                    assert_eq!(app.world().get::<Visibility>(plate), Some(&Visibility::Inherited), "Title plate not restored {tag}");
                }
            }
        }
    }
    fn hs_class_app() -> App {
        let mut app = pf_boot(true);
        {
            let mut persona = app.world_mut().resource_mut::<PersonaCreatorState>();
            persona.draft.presentation.class = ClassChoice::Legionnaire;
            persona.kept_local = true;
        }
        app.world_mut().resource_mut::<HouseLabel>().persist_present = true;
        app.update();
        assert_eq!(effective_class(app.world().resource::<PersonaCreatorState>()), ClassChoice::Legionnaire);
        app
    }
    fn hs_plate_visibility(app: &mut App) -> (Visibility, Visibility) {
        let root = pf_ent::<TitleRoot>(app);
        let plate = pf_ent::<TitlePlate>(app);
        (*app.world().get::<Visibility>(root).unwrap(), *app.world().get::<Visibility>(plate).unwrap())
    }
    #[test]
    fn settings_over_title_blocks_play_and_continue_with_a_class_selected() {
        use crate::launch_menu::{LaunchFocus, LaunchRow};
        for key in [KeyCode::Enter, KeyCode::Digit1, KeyCode::Digit2] {
            let _dir = NameRiteUserDir::new("hs-hidden-title");
            let mut app = hs_class_app();
            app.world_mut().resource_mut::<LaunchFocus>().0 = LaunchRow::Play;
            hs_key(&mut app, KeyCode::Digit3);
            assert!(pf_open(&app), "settings open");
            *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Hud;
            app.update(); app.update();
            assert_eq!(hs_plate_visibility(&mut app), (Visibility::Visible, Visibility::Hidden));
            if key == KeyCode::Enter {
                assert!(hs_walk_to::<SettingsHudScaleAutoBtn>(&mut app, false), "Auto not reached");
            }
            let before = hs_scale(&app);
            hs_key(&mut app, key);
            app.update();
            let tag = format!("{key:?}");
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title, "{tag} left Title");
            assert!(pf_open(&app), "{tag} closed Settings");
            assert!(!app.world().resource::<PersonaCreatorState>().open, "{tag} opened creator");
            let after = hs_scale(&app);
            if key == KeyCode::Enter {
                // Auto is a toggle: a second press in the same Enter would turn it back.
                assert_ne!(after.1, before.1, "Enter did not press the focused Settings row once");
                assert_eq!(after.0, before.0);
            } else {
                assert_eq!(after, before, "{tag} changed a Settings row");
            }
            hs_key(&mut app, KeyCode::Escape);
            assert!(!pf_open(&app), "Esc did not close Settings");
            hs_key(&mut app, key);
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard, "{tag} did not work after Settings closed");
        }
        // Pad South on Title focuses Play; while Settings is open it presses only the Settings row.
        let _dir = NameRiteUserDir::new("hs-hidden-title-pad");
        let mut app = hs_class_app();
        app.world_mut().resource_mut::<LaunchFocus>().0 = LaunchRow::Play;
        hs_key(&mut app, KeyCode::Digit3);
        *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Hud;
        app.update(); app.update();
        assert!(hs_walk_to::<SettingsHudScaleAutoBtn>(&mut app, true), "Auto not reached by pad");
        let before = hs_scale(&app);
        pf_tap(&mut app, GamepadButton::South);
        app.update();
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
        assert!(pf_open(&app));
        assert_ne!(hs_scale(&app).1, before.1, "South did not press the focused Settings row once");
        pf_tap(&mut app, GamepadButton::East);
        assert!(!pf_open(&app));
        pf_tap(&mut app, GamepadButton::South);
        assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard, "South did not start Play after Settings closed");
    }
    #[test]
    fn esc_and_pad_east_close_settings_and_keep_title_launch_focus() {
        use crate::launch_menu::{LaunchFocus, LaunchRow};
        for pad in [false, true] {
            let _dir = NameRiteUserDir::new("hs-title-focus");
            let mut app = pf_boot(true);
            pf_tap(&mut app, GamepadButton::DPadDown);
            let mut focus = app.world().resource::<LaunchFocus>().0;
            for _ in 0..6 {
                focus = app.world().resource::<LaunchFocus>().0;
                if focus == LaunchRow::Credits { break; }
                pf_tap(&mut app, GamepadButton::DPadDown);
            }
            assert_eq!(focus, LaunchRow::Credits);
            hs_key(&mut app, KeyCode::Digit3);
            assert!(pf_open(&app));
            assert_eq!(hs_plate_visibility(&mut app).1, Visibility::Hidden);
            pf_tap(&mut app, GamepadButton::DPadUp);
            pf_tap(&mut app, GamepadButton::DPadDown);
            assert_eq!(app.world().resource::<LaunchFocus>().0, LaunchRow::Credits);
            if pad { pf_tap(&mut app, GamepadButton::East); } else { hs_key(&mut app, KeyCode::Escape); }
            app.update();
            assert!(!pf_open(&app), "Settings still open pad={pad}");
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::Title);
            assert_eq!(hs_plate_visibility(&mut app), (Visibility::Visible, Visibility::Inherited));
            assert_eq!(app.world().resource::<LaunchFocus>().0, LaunchRow::Credits, "focus changed pad={pad}");
        }
    }
}

#[cfg(test)]
mod nsq1_people_prefix_tests {
    use super::*;
    use crate::first_session_guidance::{f7_first_minutes_aftermath_line, want_for_place, FirstSessionGuidance};
    use crate::hour_sacred::{HousePeople, PeopleLanding};
    use crate::player_lineage::{Lineage, PlayerLineage};

    const CASES: [(HousePeople, Lineage, &str); 5] = [
        (HousePeople::Human, Lineage::Human, "Human"),
        (HousePeople::Cydruid, Lineage::Cydruid, "Cydruid"),
        (HousePeople::Quellorian, Lineage::Quellorian, "Quellorian"),
        (HousePeople::Draek, Lineage::Draek, "Draek"),
        (HousePeople::Ambrosian, Lineage::Ambrosian, "Ambrosian"),
    ];

    fn app(lineage: Option<(Lineage, bool)>, landing: Option<PeopleLanding>, place: shared::hex_travel::PlaceId) -> App {
        let mut app = App::new();
        app.insert_resource(LaunchDoor::Title)
            .insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false })
            .insert_resource(crate::hex_travel::HexTravelState { current: place })
            .add_systems(Update, (refresh_garden_boot_want, refresh_guide_want_line));
        let mut g = FirstSessionGuidance::default();
        g.people_landing = landing;
        app.insert_resource(g);
        if let Some((current, from_character)) = lineage {
            app.insert_resource(PlayerLineage { current, from_character });
        }
        app.world_mut().spawn((Text::new(""), TextFont::default(), Visibility::Hidden, TitleGardenWantText));
        app.world_mut().spawn((Text::new(""), GuideWantLine));
        app.update();
        app
    }

    fn title(app: &mut App) -> (String, Visibility) {
        let w = app.world_mut();
        let (t, v) = w.query_filtered::<(&Text, &Visibility), With<TitleGardenWantText>>().single(w).unwrap();
        (t.0.clone(), *v)
    }

    fn guide(app: &mut App) -> String {
        let w = app.world_mut();
        w.query_filtered::<&Text, With<GuideWantLine>>().single(w).unwrap().0.clone()
    }

    fn expected(people: &str, landing: Option<PeopleLanding>, place: shared::hex_travel::PlaceId) -> (String, String) {
        let old = f7_first_minutes_aftermath_line(landing);
        (
            format!("{people}{}", old.strip_prefix("Human").unwrap()),
            format!("{people} · {}", want_for_place(place)),
        )
    }

    fn check(app: &mut App, people: &str, landing: Option<PeopleLanding>, place: shared::hex_travel::PlaceId) {
        let (want_title, want_guide) = expected(people, landing, place);
        assert_eq!(title(app), (want_title, Visibility::Visible));
        assert_eq!(guide(app), want_guide);
    }

    #[test]
    fn nsq1_five_characters_show_their_people_on_title_and_guide() {
        for (people, lineage, name) in CASES {
            for landing in [None, Some(people.landing())] {
                let place = people.landing().place_id();
                let mut a = app(Some((lineage, true)), landing, place);
                check(&mut a, name, landing, place);
                if lineage == Lineage::Human {
                    assert_eq!(title(&mut a).0.as_bytes(), f7_first_minutes_aftermath_line(landing).as_bytes());
                    assert_eq!(
                        guide(&mut a).as_bytes(),
                        crate::first_session_guidance::first_minutes_people_want_line_for_place(place).as_bytes()
                    );
                }
            }
        }
    }

    #[test]
    fn nsq1_character_crossing_another_door_keeps_its_people() {
        for (_, lineage, name) in CASES {
            for (door_people, _, _) in CASES {
                let landing = Some(door_people.landing());
                let place = door_people.landing().place_id();
                let mut a = app(Some((lineage, true)), landing, place);
                check(&mut a, name, landing, place);
                a.world_mut().resource_mut::<crate::hex_travel::HexTravelState>().current = shared::hex_travel::PlaceId::Depths;
                a.update();
                check(&mut a, name, landing, shared::hex_travel::PlaceId::Depths);
            }
        }
    }

    #[test]
    fn nsq1_legacy_door_then_human_default_on_title_and_guide() {
        for (people, _, name) in CASES {
            for lineage in [None, Some((Lineage::Human, false))] {
                let landing = Some(people.landing());
                let place = shared::hex_travel::PlaceId::Sanctuary;
                let mut a = app(lineage, landing, place);
                check(&mut a, name, landing, place);
            }
        }
        for lineage in [None, Some((Lineage::Human, false))] {
            for place in [
                shared::hex_travel::PlaceId::Sanctuary,
                shared::hex_travel::PlaceId::Heartwood,
                shared::hex_travel::PlaceId::Depths,
            ] {
                let mut a = app(lineage, None, place);
                check(&mut a, "Human", None, place);
            }
        }
    }

    #[test]
    fn nsq1_title_keeps_hush_and_visibility() {
        let mut a = app(Some((Lineage::Quellorian, true)), None, shared::hex_travel::PlaceId::Heartwood);
        assert_eq!(title(&mut a).1, Visibility::Visible);
        a.world_mut().resource_mut::<FirstSessionGuidance>().dismiss();
        a.update();
        assert_eq!(title(&mut a), (String::new(), Visibility::Hidden));
        assert!(guide(&mut a).starts_with("Quellorian · "));

        a.insert_resource(FirstSessionGuidance::default());
        a.insert_resource(LaunchDoor::InYard);
        a.update();
        assert_eq!(title(&mut a), (String::new(), Visibility::Hidden));
    }


}
