//! U2 — local hex travel (disk only) + Places plate
//!
//! Settled + book opens Places as a **door**, not a list-row teleport
//! (`SETTLED_DOOR_CLARITY` rung C). Four disk rooms: Sanctuary / Heartwood /
//! Threshold / Depths. Threshold rides Heartwood's hex file (no fifth PlaceId).
//! Confirm is leave-this-hex / enter-that-room. Without the book the pause row
//! stays hidden (or *Not your charter*). Heartwood stub: lamp disk empty, same
//! Peace E. Play always boots Sanctuary. Continue without the book boots
//! Sanctuary. Dedicated Places plate (LivedUiPlate / Camera2d) — not extra
//! Settings rows. After PAUSE-TABS the Settled+book **Places** door sits on the
//! Esc pause plate (Comfort · Controls · Guide kept); sticks cull when open.
//! H-2026-09-12-PLACES-CLICK: Places row Pressed must open the four-room plate
//! above Comfort (z+2) and keep pause armed — not Comfort/settings linger.
//! H-2026-09-12-PLACES-FAT: four-room + Confirm/Back hit targets ≥44 logical dp
//! (fat-tap / lavapipe click-clean). Peace tone; no second HUD.
//!
//! CARD L3 PEOPLE-DOOR-LAND — try_cross success → apply_place / lived bind.
//! PeopleLanding maps onto the three existing PlaceId variants. Threshold
//! rides Heartwood disk. Cite L3_SPAWN_RESEARCH §3 · PLAYABLE_RACES §1.1.
//! CARD L4 PLACE-DRESS-ON-LAND — after apply_people_landing, the same
//! apply_place path Esc→Places uses turns on the authored Place dress
//! (climate_plane look_for). 0 meshes. Cite PLACE_DRESS_SPEC · ART_BIBLE.
//! CARD L5 TITLE-GARDEN-LAND — Title garden_cross_landing and first-session
//! People-door call [`apply_people_landing`] here. No PlaceId remap.
//! CARD L7 ARRIVAL-BEAT — after apply_people_landing, one beat keyed by
//! PeopleLanding (fog / camera / SoftPresence already on tip). No PlaceId remap.
//! Skip House → no beat. Ambrosian = lift on Sanctuary disk (FORK A).
//! CARD S2 GATE-SEAL — decline / wrong door restores garden PlaceId (no net
//! change) and does not run the L7 beat. Confirm is existing E/Q in
//! hour_sacred; this file only restores PlaceId. PlaceId stays 3.
//! CARD F5 WRONG-DOOR-BOUNCE — unsealed light may take a People-door and
//! feel the existing L7 beat (apply_people_landing already arms it). Land
//! is not a seal. Decline / wrong door restores garden PlaceId + garden
//! wake; no L7 beat on bounce. PlaceId stays 3. L7 fog WRITE unread.
//! CARD FLESH-HEX-DOOR — the existing Places door / leave-this-hex confirm
//! may speak the locked peak (walked · tended · week was the bill · yard
//! remembered). Four rooms only: Sanctuary / Heartwood / Threshold-near /
//! Depths. Threshold-near is Heartwood plus shelf reach, not a fifth PlaceId.
//! Civic memory at the door, not a map and not loot. Pause row stays
//! book-gated. No teleport list-row. Online grey. Bevy pin 0.20.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::hex_travel::{
    apply_travel_named, boot_place, confirm_leave, deliver_haul, house_embassy_on_place,
    house_week_footer, places_eligible, places_row_label, read_current_named, read_hex_named,
    write_hex_named, BootKind, PlaceId, TravelRefuse, PLACES_TITLE,
};
use shared::pause_ledger_face::NOT_YOUR_CHARTER;
use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

use crate::difficulty::{gate_facts, row_line, AreaDifficulty, TIERS};
use crate::embassy::EmbassyYard;
use crate::fabricator::FabricatorYard;
use crate::hour_sacred::{
    decline_or_wrong_door, try_cross_people_door, unsealed_light_may_take_people_door,
    HousePeople, HourSacred, PeopleLanding,
};
use crate::human_presence::{
    arrival_beat_after_land, run_arrival_beat, wake_garden_bounce, wake_people_landing,
    ArrivalBeat, SoftPresence,
};
use crate::lived_hour_bind::LivedHourBind;
use crate::title_screen::{
    yard_after_travel, HouseLabel, LaunchDoor, TITLE_BORDER, TITLE_BTN_BG, TITLE_BTN_FG,
    TITLE_PLATE_BG, TITLE_TEXT_PRIMARY, TITLE_TEXT_SECONDARY,
};
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_PAUSE};

/// Soft-GPU stack: four-room Places door draws above pause Comfort (+ banner at +1).
pub const PLACES_PLATE_Z: i32 = LIVED_UI_Z_PAUSE + 2;

/// Minimum Places deck / Confirm / Back hit target (logical px) — INPUT_CANON ≥44dp.
pub const PLACES_HIT_MIN: f32 = 44.0;

/// Click → open_door runs before pause/settings visibility sync (same frame).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlacesDoorClickSet;

#[derive(Resource, Debug, Clone)]
pub struct HexTravelState {
    pub current: PlaceId,
}

impl Default for HexTravelState {
    fn default() -> Self {
        Self {
            current: read_current_named().unwrap_or(PlaceId::Sanctuary),
        }
    }
}

impl HexTravelState {
    pub fn chip_name(&self) -> &'static str {
        self.current.chip_name()
    }
}

/// Confirm button — threshold language, not a teleport tap.
const DOOR_CONFIRM_BTN: &str = "Leave · enter";
/// Idle stem on the open Places plate (no dest chosen yet).
const DOOR_IDLE_STEM: &str = "Leave this hex · enter that room";
/// Locked peak the door may speak. Civic memory, not a map and not loot.
const DOOR_PEAK_MEMORY: &str = "walked · tended · week was the bill · yard remembered";

/// One of the four Offline rooms named on the Places door.
/// Threshold shares Heartwood's disk file (`OFFLINE_SKU`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlacesRoom {
    Sanctuary,
    Heartwood,
    Threshold,
    Depths,
}

/// Four spoken rooms. Threshold-near is Heartwood plus shelf reach, not a PlaceId.
const fn door_room_name(place: PlaceId, threshold_near: bool) -> &'static str {
    match (place, threshold_near) {
        (PlaceId::Sanctuary, _) => "Sanctuary",
        (PlaceId::Depths, _) => "Depths",
        (PlaceId::Heartwood, true) => "Threshold-near",
        (PlaceId::Heartwood, false) => "Heartwood",
        (PlaceId::TheWell, _) => "The Well",
        (PlaceId::Taun, _) => "TAUN",
        (PlaceId::BroodSpire, _) => "The Brood Spire",
        (PlaceId::StalactiteCity, _) => "Stalactite City",
    }
}

impl PlacesRoom {
    const fn display_name(self) -> &'static str {
        match self {
            PlacesRoom::Sanctuary => door_room_name(PlaceId::Sanctuary, false),
            PlacesRoom::Heartwood => door_room_name(PlaceId::Heartwood, false),
            PlacesRoom::Threshold => door_room_name(PlaceId::Heartwood, true),
            PlacesRoom::Depths => door_room_name(PlaceId::Depths, false),
        }
    }

    /// Disk hex this room loads. Threshold → Heartwood file.
    const fn place_id(self) -> PlaceId {
        match self {
            PlacesRoom::Sanctuary => PlaceId::Sanctuary,
            PlacesRoom::Heartwood | PlacesRoom::Threshold => PlaceId::Heartwood,
            PlacesRoom::Depths => PlaceId::Depths,
        }
    }
}

/// HEX-WRITE-WARN-1. Writes one hex file for the travel systems; true when written, and a failed write logs one `warn!` line.
fn write_hex_logged(file: &shared::hex_travel::HexClimateFile) -> bool {
    match write_hex_named(file) {
        Ok(()) => true,
        Err(e) if shared::hex_travel::hex_write_kept_newer(&e) => false,
        Err(e) => { warn!(target: "powrush::travel", "hex file not written: {e}"); false }
    }
}

/// Leave-this-hex confirm. Same door sentence, then the locked peak.
fn leave_hex_line(room_name: &str) -> String {
    format!("Leave this hex · enter {room_name}? · {DOOR_PEAK_MEMORY}")
}

/// Leave / enter confirm copy for a chosen room.
fn door_confirm_cue(room: PlacesRoom) -> String {
    leave_hex_line(room.display_name())
}

/// Open door, no room chosen yet — same leave stem, then the locked peak.
fn door_idle_cue() -> String {
    format!("{DOOR_IDLE_STEM} · {DOOR_PEAK_MEMORY}")
}

#[derive(Resource, Debug, Default, Clone)]
pub struct PlacesPlate {
    pub open: bool,
    pub selected: Option<PlaceId>,
    pub confirm_pending: bool,
    /// Door name for cue (Threshold may share Heartwood's PlaceId).
    selected_room: Option<&'static str>,
}

impl PlacesPlate {
    /// Open the four-room door from the Esc pause Places row — pause stays armed.
    pub fn open_door(&mut self) {
        self.open = true;
        self.selected = None;
        self.selected_room = None;
        self.confirm_pending = false;
    }

    /// Close the Places door (Back / Esc leaf / Resume) without touching pause.
    pub fn close_door(&mut self) {
        self.open = false;
        self.selected = None;
        self.selected_room = None;
        self.confirm_pending = false;
    }
}

#[derive(Component)]
struct PlacesRoot;
#[derive(Component)]
struct PlacesCueText;
#[derive(Component)]
struct PlacesSanctuaryBtn;
#[derive(Component)]
struct PlacesHeartwoodBtn;
#[derive(Component)]
struct PlacesThresholdBtn;
#[derive(Component)]
struct PlacesDepthsBtn;
#[derive(Component)]
struct PlacesConfirmBtn;
#[derive(Component)]
struct PlacesBackBtn;
/// Pause-plate Places door (Settled+book). Spawned on the Esc plate after PAUSE-TABS.
#[derive(Component)]
pub struct PausePlacesBtn;

pub struct HexTravelPlugin;

impl Plugin for HexTravelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HexTravelState>()
            .init_resource::<PlacesPlate>()
            .init_resource::<PlacesFocus>()
            .add_systems(Startup, (spawn_places_plate, spawn_difficulty_row))
            .add_systems(
                Update,
                (
                    boot_guard_no_book_stays_sanctuary,
                    pause_places_row_clicks.in_set(PlacesDoorClickSet),
                    places_pad_nav.before(crate::input::InputMapSet).before(places_plate_clicks).before(difficulty_row),
                    places_pad_paint.after(places_pad_nav),
                    places_plate_clicks,
                    sync_places_visibility.after(PlacesDoorClickSet),
                    refresh_places_labels.after(PlacesDoorClickSet),
                    refresh_pause_places_row.after(PlacesDoorClickSet),
                    difficulty_row.after(PlacesDoorClickSet),
                ),
            );
    }
}

/// Play / Continue boot. Play always Sanctuary. No-book Continue: Sanctuary.
/// Play does not rewrite the last-hex pointer — Continue + book still loads it.
pub fn apply_title_boot(
    kind: BootKind,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    hour: &HourSacred,
    embassy: Option<&mut EmbassyYard>,
) {
    let book = hour.hour_three_complete;
    let last = read_current_named().or(Some(travel.current));
    let dest = boot_place(kind, book, last);
    apply_place(travel, bind, embassy, dest, book);
}

/// Places / title-boot climate + hex. Heartwood / Depths still need the book
/// on this path. People-door land uses [`apply_people_landing`] (House + Tend).
pub fn apply_place(
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    mut embassy: Option<&mut EmbassyYard>,
    dest: PlaceId,
    book: bool,
) {
    if (dest == PlaceId::Heartwood || dest == PlaceId::Depths) && !book {
        travel.current = PlaceId::Sanctuary;
        bind.apply_place(PlaceId::Sanctuary);
        return;
    }
    travel.current = dest;
    crate::difficulty::mark_entry(dest);
    bind.apply_place(dest);
    if dest == PlaceId::Sanctuary {
        restore_house_embassy(embassy.as_deref_mut());
    }
    maybe_sum_house_week(bind);
}

/// CARD L3 — try_cross success → apply_place / lived bind. House + Tend
/// authorizes Heartwood / Depths (not Places book). One-way stays L2.
/// Threshold disk is Heartwood (no fourth PlaceId).
/// CARD L4 — same apply_place dress path Esc→Places uses for that PlaceId
/// (climate swap + HexTravelState). climate_plane syncs look_for from
/// travel.current — no second dresser.
/// CARD L7 — after land, one arrival beat keyed by PeopleLanding (not a new
/// hex). Ambrosian = lift on Sanctuary disk (FORK A). mothership-over-Earth
/// PRESENTATION; no hull mesh. Skip House never reaches here → no beat.
pub fn apply_people_landing(
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    landing: PeopleLanding,
    presence: Option<&mut SoftPresence>,
) {
    let dest = landing.place_id();
    apply_place(travel, bind, embassy, dest, true);
    if let Some(p) = presence {
        wake_people_landing(p, landing);
    }
    // CARD L7 — primitives / fog / camera already in ClimatePlanePlugin only.
    let _beat: ArrivalBeat = run_arrival_beat(landing);
}

/// CARD L3 — L2 door then land. Skip House / no Tend / already crossed = no move.
pub fn try_cross_people_door_land(
    house_live: bool,
    tended_once: bool,
    crossed: &mut Option<HousePeople>,
    people: HousePeople,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    presence: Option<&mut SoftPresence>,
) -> Option<PeopleLanding> {
    let landing = try_cross_people_door(house_live, tended_once, crossed, people)?;
    apply_people_landing(travel, bind, embassy, landing, presence);
    Some(landing)
}

/// CARD S2 — decline / wrong door returns the body to garden. PlaceId is
/// restored to `garden` (boot disk, not a fifth Place). No L7 arrival beat.
/// Session cross is cleared. Does not unseal a confirmed soul — caller checks.
pub fn decline_people_door_land(
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    garden: PlaceId,
    crossed: &mut Option<HousePeople>,
) {
    *crossed = None;
    apply_place(travel, bind, embassy, garden, true);
}

/// CARD F5 — unsealed light takes a People-door and feels the existing L7 beat.
/// Land is not a seal. Skip House / sealed / no Tend / already crossed = none.
/// Does not recook L7 fog — [`apply_people_landing`] already arms the beat.
pub fn try_unsealed_light_people_door_land(
    house_live: bool,
    tended_once: bool,
    sealed: Option<(HousePeople, PeopleLanding)>,
    crossed: &mut Option<HousePeople>,
    people: HousePeople,
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    presence: Option<&mut SoftPresence>,
) -> Option<(PeopleLanding, ArrivalBeat)> {
    if !unsealed_light_may_take_people_door(house_live, tended_once, sealed) {
        return None;
    }
    let landing = try_cross_people_door_land(
        house_live,
        tended_once,
        crossed,
        people,
        travel,
        bind,
        embassy,
        presence,
    )?;
    Some((landing, arrival_beat_after_land(Some(landing))))
}

/// CARD F5 — decline / wrong door: garden PlaceId, still light, no L7 beat.
/// Restores SoftPresence to the garden wake (Sanctuary yard helper), not a land.
pub fn bounce_wrong_door_to_garden(
    travel: &mut HexTravelState,
    bind: &mut LivedHourBind,
    embassy: Option<&mut EmbassyYard>,
    garden: PlaceId,
    crossed: &mut Option<HousePeople>,
    pending_landing: &mut Option<PeopleLanding>,
    sealed: Option<(HousePeople, PeopleLanding)>,
    presence: Option<&mut SoftPresence>,
) -> bool {
    if !decline_or_wrong_door(crossed, pending_landing, sealed) {
        return false;
    }
    decline_people_door_land(travel, bind, embassy, garden, crossed);
    if let Some(p) = presence {
        wake_garden_bounce(p);
    }
    true
}

/// CARD F5 — bounce does not arm the L7 arrival beat.
pub fn wrong_door_bounce_arrival_beat() -> ArrivalBeat {
    arrival_beat_after_land(None)
}

fn restore_house_embassy(embassy: Option<&mut EmbassyYard>) {
    if let Some(yard) = embassy {
        if let Some(raw) = crate::hour_sacred::read_hour_two_json() {
            let pack = shared::hour_two::HourTwoPack::from_json(&raw);
            yard.embassy = house_embassy_on_place(&pack.embassy, PlaceId::Sanctuary);
        }
    }
}

fn maybe_sum_house_week(bind: &mut LivedHourBind) {
    let mut climates = Vec::new();
    if let Some(s) = read_hex_named(PlaceId::Sanctuary) {
        climates.push(s.climate);
    }
    if let Some(h) = read_hex_named(PlaceId::Heartwood) {
        climates.push(h.climate);
    }
    if let Some(d) = read_hex_named(PlaceId::Depths) {
        climates.push(d.climate);
    }
    if climates.is_empty() {
        return;
    }
    if !climates.iter().any(|c| c.hex_id == bind.climate.hex_id) {
        climates.push(bind.climate.clone());
    }
    bind.week = house_week_footer(&climates);
    bind.refresh_climate_slab_keep_week();
}

/// First Continue / boot without the book cannot sit on Heartwood.
fn boot_guard_no_book_stays_sanctuary(
    hour: Option<Res<HourSacred>>,
    mut travel: ResMut<HexTravelState>,
    mut bind: Option<ResMut<LivedHourBind>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    door: Res<LaunchDoor>,
) {
    let Some(hour) = hour else {
        return;
    };
    if hour.hour_three_complete {
        return;
    }
    if travel.current != PlaceId::Heartwood
        && travel.current != PlaceId::Depths
        && bind.as_ref().map(|b| b.climate.hex_id.as_str()) != Some(PlaceId::Heartwood.as_str())
        && bind.as_ref().map(|b| b.climate.hex_id.as_str()) != Some(PlaceId::Depths.as_str())
    {
        if travel.current != PlaceId::Sanctuary && *door == LaunchDoor::Title {
            travel.current = PlaceId::Sanctuary;
        }
        return;
    }
    let Some(bind) = bind.as_mut() else {
        travel.current = PlaceId::Sanctuary;
        return;
    };
    apply_place(
        &mut travel,
        bind,
        embassy.as_deref_mut(),
        PlaceId::Sanctuary,
        false,
    );
}

fn spawn_places_plate(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(18.0),
                    left: Val::Percent(50.0),
                    width: Val::Px(400.0),
                    margin: UiRect {
                        left: Val::Px(-200.0),
                        ..default()
                    },
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.5)),
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                // Above pause Comfort (130) and Comfort graphics banner (131).
                bevy::ui::FocusPolicy::Block,
                Visibility::Hidden,
            ),
GlobalZIndex(PLACES_PLATE_Z),
            PlacesRoot,
            LivedUiPlate,
            Name::new("PlacesPlate"),
        ))
        .with_children(|p| {
            p.spawn((
Text::new(PLACES_TITLE),
crate::ui_kit::display_font(18.0),
crate::ui_kit::display_title_shadow(),
TextColor(TITLE_TEXT_PRIMARY),
));
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(13.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
),
                PlacesCueText,
            ));
            spawn_places_btn(p, PlacesRoom::Sanctuary.display_name(), PlacesSanctuaryBtn);
            spawn_places_btn(p, PlacesRoom::Heartwood.display_name(), PlacesHeartwoodBtn);
            spawn_places_btn(p, PlacesRoom::Threshold.display_name(), PlacesThresholdBtn);
            spawn_places_btn(p, PlacesRoom::Depths.display_name(), PlacesDepthsBtn);
            spawn_places_btn(p, DOOR_CONFIRM_BTN, PlacesConfirmBtn);
            spawn_places_btn(p, "Back", PlacesBackBtn);
        });
}

fn spawn_places_btn<C: Component>(p: &mut ChildSpawnerCommands, label: &str, marker: C) {
    p.spawn((
        (
            bevy::ui_widgets::Button, Interaction::default(),
            Node {
                // Fat-tap ≥44dp (lavapipe click-clean); Peace tone, stretch width.
                min_height: Val::Px(PLACES_HIT_MIN),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderColor::all(TITLE_BORDER),
            BackgroundColor(TITLE_BTN_BG),
        ),
        marker,
    ))
    .with_children(|b| {
        b.spawn((
Text::new(label),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_BTN_FG),
));
    });
}

/// Places door is spawned on the Esc pause plate in `title_screen::spawn_settings_stub`
/// (PAUSE-TABS layout). This module owns clicks + Settled+book visibility only.

fn book_flags(hour: Option<&HourSacred>) -> (bool, bool) {
    let settled = hour.map(|h| h.complete).unwrap_or(false);
    let book = hour.map(|h| h.hour_three_complete).unwrap_or(false);
    (settled, book)
}

fn sync_places_visibility(
    plate: Res<PlacesPlate>,
    mut q: Query<&mut Visibility, With<PlacesRoot>>,
) {
    let vis = if plate.open {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut v in &mut q {
        if *v != vis {
            *v = vis;
        }
    }
}

fn refresh_pause_places_row(
    label: Res<HouseLabel>,
    door: Res<LaunchDoor>,
    hour: Option<Res<HourSacred>>,
    plate: Res<PlacesPlate>,
    mut q: Query<(&mut Node, &mut Visibility), With<PausePlacesBtn>>,
) {
    // On-plate door: hidden without Settled+book so Comfort/Controls/Guide height holds.
    let (settled, book) = book_flags(hour.as_deref());
    let live = places_eligible(settled, book)
        && label.settings_open
        && !plate.open
        && *door == LaunchDoor::InYard;
    for (mut style, mut vis) in &mut q {
        let display = if live { Display::Flex } else { Display::None }; if style.display != display { style.display = display; }
        vis.set_if_neq(if live { Visibility::Visible } else { Visibility::Hidden });
    }
}

fn refresh_places_labels(
    plate: Res<PlacesPlate>,
    mut cue: Query<&mut Text, With<PlacesCueText>>,
) {
    if !plate.open {
        return;
    }
    // Door threshold copy — not a roster chip / teleport toast.
    // Arrival names the room on the climate slab (PLACE_CLARITY), not a second HUD.
    let line = if plate.confirm_pending {
        match plate.selected_room {
            Some(name) => leave_hex_line(name),
            None => DOOR_CONFIRM_BTN.to_string(),
        }
    } else {
        door_idle_cue()
    };
    for mut text in &mut cue {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

fn pause_places_row_clicks(
    label: Res<HouseLabel>,
    hour: Option<Res<HourSacred>>,
    mut plate: ResMut<PlacesPlate>,
    clicks: Query<&Interaction, (Changed<Interaction>, With<PausePlacesBtn>)>,
) {
    // Places is a leaf of the open pause plate — never dismiss pause here.
    // Pressed opens the four-room door; Comfort chrome hides via
    // settings_visible_with_places + sync after PlacesDoorClickSet.
    if !label.settings_open || plate.open {
        return;
    }
    let (settled, book) = book_flags(hour.as_deref());
    if !places_eligible(settled, book) {
        return;
    }
    for i in &clicks {
        if *i == Interaction::Pressed {
            plate.open_door();
            return;
        }
    }
}

fn places_plate_clicks(
    hour: Option<Res<HourSacred>>,
    mut plate: ResMut<PlacesPlate>,
    mut label: ResMut<HouseLabel>,
    mut travel: ResMut<HexTravelState>,
    mut bind: Option<ResMut<LivedHourBind>>,
    mut embassy: Option<ResMut<EmbassyYard>>,
    mut yard: Option<ResMut<FabricatorYard>>,
    sanctuary: Query<&Interaction, (Changed<Interaction>, With<PlacesSanctuaryBtn>)>,
    heartwood: Query<&Interaction, (Changed<Interaction>, With<PlacesHeartwoodBtn>)>,
    threshold: Query<&Interaction, (Changed<Interaction>, With<PlacesThresholdBtn>)>,
    depths: Query<&Interaction, (Changed<Interaction>, With<PlacesDepthsBtn>)>,
    confirm: Query<&Interaction, (Changed<Interaction>, With<PlacesConfirmBtn>)>,
    back: Query<&Interaction, (Changed<Interaction>, With<PlacesBackBtn>)>,
) {
    if !plate.open {
        return;
    }
    for i in &back {
        if *i == Interaction::Pressed {
            plate.close_door();
            return;
        }
    }
    let (settled, book) = book_flags(hour.as_deref());
    if !places_eligible(settled, book) {
        plate.close_door();
        return;
    }
    for i in &sanctuary {
        if *i == Interaction::Pressed {
            select_room(&mut plate, travel.current, PlacesRoom::Sanctuary);
            return;
        }
    }
    for i in &heartwood {
        if *i == Interaction::Pressed {
            select_room(&mut plate, travel.current, PlacesRoom::Heartwood);
            return;
        }
    }
    for i in &threshold {
        if *i == Interaction::Pressed {
            select_room(&mut plate, travel.current, PlacesRoom::Threshold);
            return;
        }
    }
    for i in &depths {
        if *i == Interaction::Pressed {
            select_room(&mut plate, travel.current, PlacesRoom::Depths);
            return;
        }
    }
    for i in &confirm {
        if *i == Interaction::Pressed {
            if !plate.confirm_pending {
                return;
            }
            let Some(to) = plate.selected else {
                return;
            };
            let Some(bind) = bind.as_mut() else {
                return;
            };
            match confirm_leave(settled, book, travel.current, to) {
                Ok(_) => {
                    // Depths save-on-exit: Peace restore ink must hit disk before
                    // the body sits Sanctuary, or House week stays Sanctuary-only.
                    if travel.current == PlaceId::Depths {
                        let file = shared::hex_travel::HexClimateFile::from_parts(
                            PlaceId::Depths,
                            bind.climate.clone(),
                            bind.standing.clone(),
                        );
                        write_hex_logged(&file);
                    }
                    if let Ok(mut loaded) = apply_travel_named(
                        settled,
                        book,
                        travel.current,
                        to,
                        &bind.climate,
                        &bind.standing,
                    ) {
                        let from = travel.current;
                        if let Some(yard) = yard.as_mut() {
                            let mut file = loaded.clone();
                            if deliver_haul(from, &mut file, &mut yard.fab) {
                                yard.fab.last_line = crate::fabricator::HAUL_DELIVERED_CUE.into();
                                write_hex_logged(&file);
                                loaded = file;
                            }
                        }
                        travel.current = to;
                        crate::difficulty::mark_entry(to);
                        bind.climate = loaded.climate;
                        bind.standing = loaded.standing;
                        bind.refresh_climate_slab_keep_week();
                        maybe_sum_house_week(bind);
                        bind.persist();
                        if to == PlaceId::Sanctuary {
                            restore_house_embassy(embassy.as_deref_mut());
                        }
                        // Heartwood: leave the house embassy seated. Stub lamp is hex climate.
                    }
                    // Land in the new hex's yard: no plate carried over, so Esc
                    // there opens pause instead of closing the plate from before.
                    let landed = yard_after_travel();
                    label.settings_open = landed.pause_open;
                    if landed.places_open {
                        plate.open_door();
                    } else {
                        plate.close_door();
                    }
                }
                Err(TravelRefuse::NotYourCharter) | Err(TravelRefuse::SamePlace) => {
                    plate.selected = None;
                    plate.selected_room = None;
                    plate.confirm_pending = false;
                }
            }
            return;
        }
    }
}

fn select_room(plate: &mut PlacesPlate, current: PlaceId, room: PlacesRoom) {
    let dest = room.place_id();
    if dest == current {
        plate.selected = None;
        plate.selected_room = None;
        plate.confirm_pending = false;
        return;
    }
    plate.selected = Some(dest);
    plate.selected_room = Some(room.display_name());
    plate.confirm_pending = true;
}

/// Test / walk helper: pick a disk PlaceId under its own room name.
fn select_dest(plate: &mut PlacesPlate, current: PlaceId, dest: PlaceId) {
    let room = match dest {
        PlaceId::Sanctuary => PlacesRoom::Sanctuary,
        PlaceId::Heartwood => PlacesRoom::Heartwood,
        PlaceId::Depths => PlacesRoom::Depths,
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => return,
    };
    select_room(plate, current, room);
}

#[derive(Component)] struct DifficultyRow;
#[derive(Component)] struct DifficultyRowBtn;

/// DIFFICULTY-TIERS-1: one area difficulty row below pause and the Places door, same ≥44dp button.
fn spawn_difficulty_row(mut commands: Commands) {
    let node = Node { position_type: PositionType::Absolute, bottom: Val::Percent(6.0), left: Val::Percent(50.0), width: Val::Px(400.0), margin: UiRect { left: Val::Px(-200.0), ..default() }, flex_direction: FlexDirection::Column, ..default() };
    let root = (node, GlobalZIndex(PLACES_PLATE_Z), LivedUiPlate, Visibility::Hidden, DifficultyRow, Name::new("AreaDifficultyRow"));
    commands.spawn(root).with_children(|p| spawn_places_btn(p, "", DifficultyRowBtn));
}

/// Pause lowers the current area's tier. The Places door picks the tier that lands on entry.
fn difficulty_row(
    (label, door, plate, travel): (Res<HouseLabel>, Res<LaunchDoor>, Res<PlacesPlate>, Res<HexTravelState>),
    (diff, skills, ww): (Option<ResMut<AreaDifficulty>>, Option<Res<crate::skill_xp::SkillXp>>, Option<Res<crate::wellsworn::WellswornState>>),
    (clicks, btn): (Query<&Interaction, (Changed<Interaction>, With<DifficultyRowBtn>)>, Query<&Children, With<DifficultyRowBtn>>),
    (mut root, mut text): (Query<&mut Visibility, With<DifficultyRow>>, Query<&mut Text>),
) {
    let Some(mut diff) = diff else { return };
    let (live, place) = (label.settings_open && *door == LaunchDoor::InYard, plate.selected.unwrap_or(travel.current));
    let f = gate_facts(skills.as_deref(), ww.as_deref());
    if live && clicks.iter().any(|i| *i == Interaction::Pressed) {
        if plate.open { diff.cycle_at_door(place, f) } else if let Some(&lower) = TIERS.get((diff.tier(place) as usize).wrapping_sub(1)) { let _ = diff.pick(place, lower, false, f); }
    }
    root.iter_mut().for_each(|mut v| { v.set_if_neq(if live { Visibility::Visible } else { Visibility::Hidden }); });
    let tier = if plate.open { diff.shown(place) } else { diff.tier(place) };
    let line = match diff.marks()[crate::difficulty::slot(place)] {
        Some(mark) => format!("{}\n{}", row_line(tier, plate.open), mark.line()),
        None => row_line(tier, plate.open),
    };
    for e in btn.iter().flat_map(|c| c.iter()) {
        if let Ok(mut t) = text.get_mut(e) { if t.0 != line { t.0 = line.clone(); } }
    }
}

/// Sticks / grove cull when the Places plate is open (same spirit as pause).
pub fn places_plate_open(plate: &PlacesPlate) -> bool {
    plate.open
}

pub fn places_culls_sticks(plate: &PlacesPlate) -> bool {
    plate.open
}

/// HouseLabel + Places: pause/Settings hide while Places is open so they are not buried.
pub fn settings_visible_with_places(settings_open: bool, places_open: bool) -> bool {
    settings_open && !places_open
}

#[derive(Resource, Default)]
struct PlacesFocus { at: Option<Entity>, pressed: Option<Entity>, was_open: bool }

#[allow(deprecated)]
fn places_pad_nav(mut pads: Query<&mut Gamepad>, plate: Res<PlacesPlate>, door: Res<LaunchDoor>, mut focus: ResMut<PlacesFocus>, children: Query<&Children>, mut clicks: Query<&mut Interaction>, roots: Query<Entity, With<PlacesRoot>>, back: Query<Entity, With<PlacesBackBtn>>, row_vis: Query<&Visibility, With<DifficultyRow>>, row_btn: Query<Entity, With<DifficultyRowBtn>>) {
    if let Some(e) = focus.pressed.take() { if let Ok(mut click) = clicks.get_mut(e) { if *click == Interaction::Pressed { *click = Interaction::None; } } }
    if !(plate.open && *door == LaunchDoor::InYard) { focus.was_open = false; return; }
    let mut ring = Vec::new();
    if let Ok(root) = roots.single() { if let Ok(kids) = children.get(root) { for c in kids.iter() { if clicks.get(c).is_ok() { ring.push(c); } } } }
    if row_vis.iter().any(|v| *v != Visibility::Hidden) { if let Ok(e) = row_btn.single() { ring.push(e); } }
    let (down, up, south, east) = (pads.iter().any(|g| g.just_pressed(GamepadButton::DPadDown)), pads.iter().any(|g| g.just_pressed(GamepadButton::DPadUp)), pads.iter().any(|g| g.just_pressed(GamepadButton::South)), pads.iter().any(|g| g.just_pressed(GamepadButton::East)));
    if let Some(next) = (!ring.is_empty()).then(|| {
        if !focus.was_open || focus.at.is_none_or(|e| !ring.contains(&e)) { focus.at = Some(ring[0]); }
        focus.was_open = true;
        let at = focus.at.and_then(|e| ring.iter().position(|r| *r == e)).unwrap_or(0) as isize;
        ring[(at + down as isize - up as isize).rem_euclid(ring.len() as isize) as usize]
    }) {
        focus.at = Some(next);
        if south { if let Ok(mut c) = clicks.get_mut(next) { *c = Interaction::Pressed; focus.pressed = Some(next); } }
        if east { if let Ok(e) = back.single() { if let Ok(mut c) = clicks.get_mut(e) { *c = Interaction::Pressed; focus.pressed = Some(e); } } }
    }
    for mut pad in &mut pads { let b = pad.digital_mut(); b.reset(GamepadButton::South); b.reset(GamepadButton::DPadUp); b.reset(GamepadButton::DPadDown); b.reset(GamepadButton::East); }
}

#[allow(deprecated)] fn places_pad_paint(pads: Query<(), With<Gamepad>>, plate: Res<PlacesPlate>, focus: Res<PlacesFocus>, children: Query<&Children>, clicks: Query<(), With<Interaction>>, roots: Query<Entity, With<PlacesRoot>>, mut fills: Query<&mut BackgroundColor>, row_btn: Query<Entity, With<DifficultyRowBtn>>) {
    if pads.is_empty() || !plate.open { return; }
    let Ok(root) = roots.single() else { return };
    let Ok(kids) = children.get(root) else { return };
    for c in kids.iter() {
        if clicks.get(c).is_err() { continue; }
        if let Ok(mut bg) = fills.get_mut(c) { bg.set_if_neq(BackgroundColor(if focus.at == Some(c) { crate::title_screen::TITLE_BTN_ACTIVE_BG } else { TITLE_BTN_BG })); }
    }
    if let Ok(e) = row_btn.single() { if let Ok(mut bg) = fills.get_mut(e) { bg.set_if_neq(BackgroundColor(if focus.at == Some(e) { crate::title_screen::TITLE_BTN_ACTIVE_BG } else { TITLE_BTN_BG })); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;
    use bevy::input::InputPlugin as BevyInputPlugin;
    use bevy::MinimalPlugins;
    use shared::f_book_fixture::fixture_is_not_default_door;
    use shared::hex_listen::PowrushNet;
    use shared::hex_protocol::default_client_listens;
    use shared::hex_travel::{
        confirm_leave, heartwood_stub_embassy, hex_file_name, new_game_writes_heartwood,
        places_row_or_inert, travel_is_disk_only, CURRENT_HEX_FILE, ISOLATION_GAMMA, LOCAL_HEXES,
        TravelRefuse,
    };
    use shared::house_name::HouseName;
    use shared::space_law::HexFlag;
    use shared::user_persist::is_f_book_fixture_dir;

    use crate::title_screen::TitleScreenPlugin;

    /// Yard on `place` with Settled + book, pause and Places both closed.
    /// Same door the walk reaches after Continue; no disk write.
    fn yard_app(place: PlaceId) -> App {
        let _env = crate::test_env::lock(); // HEX-TMP-2: yard_app reads the user dir.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(BevyInputPlugin);
        let mut house = HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();
        app.insert_resource(HexTravelState { current: place });
        app.insert_resource(HourSacred {
            session: Default::default(),
            complete: true,
            hour_three_complete: true,
        });
        app.insert_resource(LaunchDoor::InYard);
        app.insert_resource(HouseLabel {
            house,
            persist_present: true,
            hour_two_held: true,
            book_held: true,
            settings_open: false,
            draft: String::new(),
            naming_offered: true,
            seals_offered: true,
        });
        app.insert_resource(PlacesPlate::default());
        app.add_plugins(crate::net_mode::NetModePlugin);
        app.add_plugins(crate::input::InputPlugin);
        app.add_plugins(TitleScreenPlugin);
        app.add_plugins(HexTravelPlugin);
        // Persist runs on this thread so it can reenter the user-dir lock.
        single_thread_schedules(&mut app);
        app.update();
        app
    }

    fn single_thread_schedules(app: &mut App) {
        use bevy::ecs::schedule::SingleThreadedExecutor;
        app.edit_schedule(bevy::prelude::Startup, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        app.edit_schedule(bevy::prelude::PreUpdate, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        app.edit_schedule(bevy::prelude::Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        app.edit_schedule(bevy::prelude::PostUpdate, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        app.edit_schedule(bevy::prelude::Last, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        crate::test_env::single_thread(app);
    }

    /// One real key edge: winit press event, frame, release event, frame.
    fn tap_key(app: &mut App, code: KeyCode, key: Key) {
        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: key.clone(),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window,
        });
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: key,
            state: ButtonState::Released,
            repeat: false,
            text: None,
            window,
        });
        app.update();
    }

    fn tap_escape(app: &mut App) {
        tap_key(app, KeyCode::Escape, Key::Escape);
    }

    fn pause_is_open(app: &App) -> bool {
        app.world().resource::<HouseLabel>().settings_open
    }

    /// Places row is laid out (not `Display::None`) on the open pause plate.
    fn places_row_live(app: &mut App) -> bool {
        let world = app.world_mut();
        let mut q = world.query_filtered::<(&Node, &Visibility), With<PausePlacesBtn>>();
        q.iter(world)
            .any(|(style, vis)| style.display == Display::Flex && *vis == Visibility::Visible)
    }

    fn settings_stub_showing(app: &mut App) -> bool {
        use crate::title_screen::settings_stub_is_showing;
        settings_stub_is_showing(app.world_mut())
    }

    fn places_plate_showing(app: &mut App) -> bool {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Visibility, With<PlacesRoot>>();
        q.iter(world).any(|vis| *vis == Visibility::Visible)
    }

    #[test]
    fn esc_opens_pause_on_every_local_hex() {
        for place in LOCAL_HEXES {
            let mut app = yard_app(place);
            assert!(
                !pause_is_open(&app),
                "{place:?}: yard starts without the pause plate"
            );
            tap_escape(&mut app);
            assert!(
                pause_is_open(&app),
                "{place:?}: Esc from the yard must open pause"
            );
            assert_eq!(
                *app.world().resource::<LaunchDoor>(),
                LaunchDoor::InYard,
                "{place:?}: Esc never walks to Title"
            );
            assert_eq!(
                crate::title_screen::pause_plate_line(LaunchDoor::InYard),
                Some(crate::title_screen::YARD_WAITING)
            );
            assert!(
                places_row_live(&mut app),
                "{place:?}: Places stays on the pause plate after Settled + book"
            );
            // Esc again is Resume — still the yard, never Title.
            tap_escape(&mut app);
            assert!(!pause_is_open(&app), "{place:?}: Esc closes pause again");
            assert_eq!(*app.world().resource::<LaunchDoor>(), LaunchDoor::InYard);
        }
    }

    #[test]
    fn esc_opens_pause_and_key_three_does_not_on_every_local_hex() { // WALL-KEY-PAUSE-1: key 3 is the Wall in the yard
        for place in LOCAL_HEXES {
            let mut app = yard_app(place);
            tap_key(&mut app, KeyCode::Digit3, Key::Character("3".into()));
            assert!(!pause_is_open(&app), "{place:?}: key 3 leaves pause shut");
            tap_escape(&mut app);
            assert!(pause_is_open(&app), "{place:?}: Esc opens the plate");
            tap_key(&mut app, KeyCode::Digit3, Key::Character("3".into()));
            assert!(pause_is_open(&app), "{place:?}: key 3 does not close it");
            tap_escape(&mut app);
            assert!(!pause_is_open(&app), "{place:?}: Esc closes it");
        }
    }

    /// An open Places plate must not eat the Esc edge — it walks back to pause.
    #[test]
    fn esc_from_places_returns_to_the_pause_plate() {
        for place in LOCAL_HEXES {
            let mut app = yard_app(place);
            tap_escape(&mut app);
            app.world_mut().resource_mut::<PlacesPlate>().open = true;
            app.update();
            tap_escape(&mut app);
            assert!(
                !app.world().resource::<PlacesPlate>().open,
                "{place:?}: Esc closes Places"
            );
            assert!(
                pause_is_open(&app),
                "{place:?}: and lands back on the pause plate"
            );
            assert!(places_row_live(&mut app));
        }
    }

    /// Holds the shared user-dir lock and restores the previous override on drop.
    struct UserDirEnvHold {
        prev: Option<String>,
        dir: std::path::PathBuf, // HEX-TMP-1: removed on drop, after the env is restored.
        _lock: crate::test_env::UserDirEnvGuard,
    }

    impl UserDirEnvHold {
        fn set(dir: &std::path::Path) -> Self {
            let _lock = crate::test_env::lock();
            let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, dir);
            Self { prev, dir: dir.to_path_buf(), _lock }
        }
    }

    impl Drop for UserDirEnvHold {
        fn drop(&mut self) {
            match &self.prev {
                Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// The walk that failed: Places → other hex → Esc there opens pause.
    #[test]
    fn leave_this_hex_lands_in_the_yard_and_esc_opens_pause_there() {
        let dir = std::env::temp_dir().join(format!(
            "powrush-hex-walk-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);

        let mut app = yard_app(PlaceId::Sanctuary);
        app.insert_resource(LivedHourBind::default());
        app.update();

        // Esc opens pause, the Places row opens the plate, Heartwood is picked.
        tap_escape(&mut app);
        assert!(pause_is_open(&app));
        {
            let mut plate = app.world_mut().resource_mut::<PlacesPlate>();
            plate.open = true;
            select_dest(&mut plate, PlaceId::Sanctuary, PlaceId::Heartwood);
        }
        app.update();
        assert!(app.world().resource::<PlacesPlate>().confirm_pending);

        // Leave this hex.
        let mut confirm_q = app
            .world_mut()
            .query_filtered::<Entity, With<PlacesConfirmBtn>>();
        let confirm = confirm_q
            .iter(app.world())
            .next()
            .expect("confirm button");
        *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::Pressed;
        app.update();
        *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::None;
        app.update();

        assert_eq!(
            app.world().resource::<HexTravelState>().current,
            PlaceId::Heartwood,
            "Leave this hex seats Heartwood"
        );
        assert!(
            !app.world().resource::<PlacesPlate>().open,
            "Places closes on arrival"
        );
        assert!(
            !pause_is_open(&app),
            "arrival lands in the yard — no plate held over from Sanctuary"
        );

        // The fail: Esc on Heartwood needed a click or key 3. Now it opens pause.
        tap_escape(&mut app);
        assert!(pause_is_open(&app), "Esc on Heartwood opens pause");
        assert!(
            places_row_live(&mut app),
            "Places stays eligible on the Heartwood pause plate"
        );

        // And Places → Sanctuary → Leave this hex still walks home.
        {
            let mut plate = app.world_mut().resource_mut::<PlacesPlate>();
            plate.open = true;
            select_dest(&mut plate, PlaceId::Heartwood, PlaceId::Sanctuary);
        }
        app.update();
        *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::Pressed;
        app.update();
        *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::None;
        app.update();
        assert_eq!(
            app.world().resource::<HexTravelState>().current,
            PlaceId::Sanctuary
        );
        assert!(!pause_is_open(&app));
        tap_escape(&mut app);
        assert!(pause_is_open(&app), "Esc on Sanctuary opens pause");

        // Book stayed seated through the walk — Online never woke.
        let hour = app.world().resource::<HourSacred>();
        assert!(hour.complete && hour.hour_three_complete);
        assert!(!default_client_listens());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn play_and_no_book_continue_stay_sanctuary() {
        assert_eq!(
            boot_place(BootKind::Play, true, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
        assert_eq!(
            boot_place(BootKind::Continue, false, Some(PlaceId::Heartwood)),
            PlaceId::Sanctuary
        );
    }

    #[test]
    fn places_hidden_without_book() {
        assert_eq!(places_row_label(false, false), None);
        assert_eq!(places_row_or_inert(false, false, false), NOT_YOUR_CHARTER);
        assert!(!places_eligible(true, false));
    }

    /// Playtest H2-TAB: E on the visitor ridge is *Not your charter*, not harvest
    /// and not a Places leave. Settled+book is Hour 3 — Embassy is not required.
    #[test]
    fn h2_tab_visitor_ridge_e_is_not_your_charter() {
        assert_eq!(
            confirm_leave(false, false, PlaceId::Sanctuary, PlaceId::Heartwood),
            Err(TravelRefuse::NotYourCharter)
        );
        assert_eq!(
            places_row_or_inert(false, false, false),
            NOT_YOUR_CHARTER
        );
        assert!(!places_eligible(false, false));
    }

    #[test]
    fn travel_file_names_and_gamma() {
        assert_eq!(hex_file_name(PlaceId::Sanctuary), "powrush_hex_sanctuary.json");
        assert_eq!(hex_file_name(PlaceId::Heartwood), "powrush_hex_heartwood.json");
        assert_eq!(ISOLATION_GAMMA, 0.0);
        assert!(travel_is_disk_only());
        assert!(!new_game_writes_heartwood());
        assert_eq!(CURRENT_HEX_FILE, "powrush_hex_current.json");
    }

    #[test]
    fn f_book_not_default_door_and_online_grey() {
        assert!(fixture_is_not_default_door());
        assert!(!is_f_book_fixture_dir(
            &shared::user_persist::os_user_data_dir()
        ));
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!PowrushNet::Off.title_online_enabled());
        assert!(!default_client_listens());
    }

    #[test]
    fn heartwood_stub_peace_e_lamp_empty() {
        assert_eq!(PlaceId::Heartwood.peace_hex(), HexFlag::Peace);
        let e = heartwood_stub_embassy();
        assert!(!e.lamp_live);
        assert!(places_culls_sticks(&PlacesPlate { open: true, ..Default::default() }));
        assert!(!places_culls_sticks(&PlacesPlate::default()));
        assert!(!settings_visible_with_places(true, true));
        assert!(settings_visible_with_places(true, false));
        assert_eq!(LIVED_UI_Z_PAUSE, 130);
        assert_eq!(PLACES_PLATE_Z, LIVED_UI_Z_PAUSE + 2);
        assert!(PLACES_PLATE_Z > LIVED_UI_Z_PAUSE + 1, "Places above Comfort banner");
    }

    #[test]
    fn plate_stays_on_ui_camera_order() {
        assert!(crate::ui_above_world::ui_camera_draws_above_world());
        assert!(crate::ui_above_world::pause_z_above_title());
    }

    #[test]
    fn house_embassy_stays_on_heartwood_stub() {
        use shared::hex_travel::house_embassy_on_place;
        use shared::stranger_loop_proof::hour_three_held_fixture;
        let house = hour_three_held_fixture();
        let on_stub = house_embassy_on_place(&house.embassy, PlaceId::Heartwood);
        assert!(on_stub.seated);
        assert_eq!(on_stub, house.embassy);
        assert_ne!(on_stub, heartwood_stub_embassy());
        assert!(places_eligible(house.complete, house.hour_three_complete));
    }

    #[test]
    fn heartwood_lamp_spatial_is_shared_not_embassy_mesh() {
        use shared::heartwood_lamp::{
            embassy_lamp_is_spatial_gate, heartwood_mesh_on_sanctuary, hanging_mesh_shipped,
            try_place_building, BuildRefuse, LAMP_DISK_CENTER, WATER_POND_CENTER,
        };
        assert_eq!(
            try_place_building(
                PlaceId::Heartwood,
                WATER_POND_CENTER[0],
                WATER_POND_CENTER[1]
            ),
            Err(BuildRefuse::Water)
        );
        assert_eq!(
            try_place_building(
                PlaceId::Heartwood,
                LAMP_DISK_CENTER[0],
                LAMP_DISK_CENTER[1]
            ),
            Err(BuildRefuse::LampDisk)
        );
        assert!(!embassy_lamp_is_spatial_gate());
        assert!(!heartwood_mesh_on_sanctuary());
        assert!(hanging_mesh_shipped());
        assert_eq!(PlaceId::Heartwood.peace_hex(), HexFlag::Peace);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!default_client_listens());
    }

    /// Esc pause Places row opens the four-room door — does not dismiss pause
    /// and must clear Comfort/settings chrome (not linger over Sanctuary·…).
    #[test]
    fn pause_places_row_click_opens_four_room_plate() {
        for place in LOCAL_HEXES {
            let mut app = yard_app(place);
            tap_escape(&mut app);
            assert!(pause_is_open(&app), "{place:?}: pause open");
            assert!(places_row_live(&mut app), "{place:?}: Places door on pause plate");
            assert!(!app.world().resource::<PlacesPlate>().open);
            assert!(
                settings_stub_showing(&mut app),
                "{place:?}: Comfort pause chrome visible before Places click"
            );

            let mut q = app
                .world_mut()
                .query_filtered::<Entity, With<PausePlacesBtn>>();
            let btn = q
                .iter(app.world())
                .next()
                .expect("PausePlacesBtn on pause plate");
            *app.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::Pressed;
            app.update();
            *app.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::None;
            app.update();

            assert!(
                app.world().resource::<PlacesPlate>().open,
                "{place:?}: Places door must open the four-room plate"
            );
            assert!(
                pause_is_open(&app),
                "{place:?}: Places click must NOT dismiss/close pause (settings_open stays)"
            );
            assert!(
                !places_row_live(&mut app),
                "{place:?}: Places row hides while the door plate is open"
            );
            assert!(
                !settings_visible_with_places(true, true),
                "{place:?}: Comfort chrome hide rule while places_open"
            );
            assert!(
                !settings_stub_showing(&mut app),
                "{place:?}: SettingsStubRoot must hide (Display::None) — no Comfort linger"
            );
            assert!(
                places_plate_showing(&mut app),
                "{place:?}: PlacesRoot four-room plate must be Visible"
            );
            let world = app.world_mut();
            assert_eq!(
                world
                    .query_filtered::<(), With<PlacesSanctuaryBtn>>()
                    .iter(world)
                    .count(),
                1
            );
            assert_eq!(
                world
                    .query_filtered::<(), With<PlacesThresholdBtn>>()
                    .iter(world)
                    .count(),
                1
            );
            assert_eq!(
                world
                    .query_filtered::<(), With<PlacesHeartwoodBtn>>()
                    .iter(world)
                    .count(),
                1
            );
            assert_eq!(
                world
                    .query_filtered::<(), With<PlacesDepthsBtn>>()
                    .iter(world)
                    .count(),
                1
            );
        }
    }

    #[test]
    fn open_door_helper_keeps_threshold_clear() {
        let mut plate = PlacesPlate::default();
        plate.open_door();
        assert!(plate.open);
        assert!(plate.selected.is_none());
        assert!(plate.selected_room.is_none());
        assert!(!plate.confirm_pending);
        plate.selected = Some(PlaceId::Depths);
        plate.selected_room = Some("Depths");
        plate.confirm_pending = true;
        plate.close_door();
        assert!(!plate.open);
        assert!(plate.selected.is_none());
        assert!(plate.selected_room.is_none());
        assert!(!plate.confirm_pending);
    }

    /// Rung C: confirm cue is leave / enter, not a list-row teleport.
    #[test]
    fn door_confirm_cue_reads_leave_enter() {
        assert_eq!(
            door_confirm_cue(PlacesRoom::Sanctuary),
            "Leave this hex · enter Sanctuary? · walked · tended · week was the bill · yard remembered"
        );
        assert_eq!(
            door_confirm_cue(PlacesRoom::Heartwood),
            "Leave this hex · enter Heartwood? · walked · tended · week was the bill · yard remembered"
        );
        assert_eq!(
            door_confirm_cue(PlacesRoom::Threshold),
            "Leave this hex · enter Threshold-near? · walked · tended · week was the bill · yard remembered"
        );
        assert_eq!(
            door_confirm_cue(PlacesRoom::Depths),
            "Leave this hex · enter Depths? · walked · tended · week was the bill · yard remembered"
        );
        assert_eq!(DOOR_IDLE_STEM, "Leave this hex · enter that room");
        assert_eq!(
            door_idle_cue(),
            "Leave this hex · enter that room · walked · tended · week was the bill · yard remembered"
        );
        assert_eq!(DOOR_CONFIRM_BTN, "Leave · enter");
        assert!(!DOOR_CONFIRM_BTN.contains("teleport"));
    }

    /// CARD FLESH-HEX-DOOR — door / leave-this-hex speaks peak memory.
    /// Four rooms. Threshold-near is Heartwood plus shelf reach.
    #[test]
    fn flesh_hex_door_speaks_peak_and_four_rooms() {
        use shared::threshold_shelf::{threshold_use_in_reach, THRESHOLD_SHELF_CENTER};

        let peak = "walked · tended · week was the bill · yard remembered";
        assert_eq!(DOOR_PEAK_MEMORY, peak);
        let idle = door_idle_cue();
        assert!(idle.contains("yard remembered"));
        assert!(idle.contains("tend"));
        assert!(idle.starts_with(DOOR_IDLE_STEM));
        for room in [
            PlacesRoom::Sanctuary,
            PlacesRoom::Heartwood,
            PlacesRoom::Threshold,
            PlacesRoom::Depths,
        ] {
            let line = door_confirm_cue(room);
            assert!(line.starts_with("Leave this hex · enter "));
            assert!(line.contains("yard remembered"));
            assert!(line.contains("tend"));
            assert!(line.contains(peak));
            assert!(!line.to_ascii_lowercase().contains("gold"));
            assert!(!line.to_ascii_lowercase().contains("market"));
            assert!(!line.to_ascii_lowercase().contains("teleport"));
        }
        assert_eq!(door_room_name(PlaceId::Sanctuary, false), "Sanctuary");
        assert_eq!(door_room_name(PlaceId::Sanctuary, true), "Sanctuary");
        assert_eq!(door_room_name(PlaceId::Heartwood, false), "Heartwood");
        assert_eq!(door_room_name(PlaceId::Heartwood, true), "Threshold-near");
        assert_eq!(door_room_name(PlaceId::Depths, false), "Depths");
        assert_eq!(door_room_name(PlaceId::Depths, true), "Depths");
        let shelf_near = threshold_use_in_reach(
            PlaceId::Heartwood,
            THRESHOLD_SHELF_CENTER[0],
            THRESHOLD_SHELF_CENTER[2],
        );
        assert!(shelf_near);
        assert_eq!(
            door_room_name(PlaceId::Heartwood, shelf_near),
            "Threshold-near"
        );
        assert!(!threshold_use_in_reach(PlaceId::Sanctuary, 0.0, 0.0));
        assert_eq!(PlacesRoom::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(PlacesRoom::Threshold.display_name(), "Threshold-near");
        assert_ne!(PlacesRoom::Threshold.display_name(), "Threshold");
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert!(!places_eligible(true, false));
        assert!(places_eligible(true, true));
    }

    /// Four Offline rooms on the door; Threshold shares Heartwood's file.
    #[test]
    fn four_disk_rooms_threshold_shares_heartwood() {
        assert_eq!(PlacesRoom::Sanctuary.place_id(), PlaceId::Sanctuary);
        assert_eq!(PlacesRoom::Heartwood.place_id(), PlaceId::Heartwood);
        assert_eq!(PlacesRoom::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(PlacesRoom::Depths.place_id(), PlaceId::Depths);
        assert_eq!(PlacesRoom::Threshold.display_name(), "Threshold-near");
        // No Market / fifth PlaceId on this plate.
        assert_eq!(LOCAL_HEXES.len(), 3, "disk hexes stay three; Threshold rides Heartwood");
    }

    #[test]
    fn select_threshold_pending_names_threshold_door() {
        let mut plate = PlacesPlate::default();
        select_room(&mut plate, PlaceId::Sanctuary, PlacesRoom::Threshold);
        assert!(plate.confirm_pending);
        assert_eq!(plate.selected, Some(PlaceId::Heartwood));
        assert_eq!(plate.selected_room, Some("Threshold-near"));
        // Already on Heartwood: Threshold is same disk room — no confirm teleport.
        select_room(&mut plate, PlaceId::Heartwood, PlacesRoom::Threshold);
        assert!(!plate.confirm_pending);
        assert!(plate.selected.is_none());
    }

    #[test]
    fn places_plate_spawns_four_room_buttons() {
        let mut app = yard_app(PlaceId::Sanctuary);
        let world = app.world_mut();
        let sanctuary = world
            .query_filtered::<(), With<PlacesSanctuaryBtn>>()
            .iter(world)
            .count();
        let heartwood = world
            .query_filtered::<(), With<PlacesHeartwoodBtn>>()
            .iter(world)
            .count();
        let threshold = world
            .query_filtered::<(), With<PlacesThresholdBtn>>()
            .iter(world)
            .count();
        let depths = world
            .query_filtered::<(), With<PlacesDepthsBtn>>()
            .iter(world)
            .count();
        assert_eq!(sanctuary, 1);
        assert_eq!(heartwood, 1);
        assert_eq!(threshold, 1, "Threshold must sit on the Places door");
        assert_eq!(depths, 1);
    }

    /// Fat-tap / lavapipe: Places deck + Confirm/Back min hit ≥44 logical dp.
    #[test]
    fn places_deck_hit_targets_meet_44dp() {
        assert!(PLACES_HIT_MIN >= 44.0);
        let mut app = yard_app(PlaceId::Sanctuary);
        let world = app.world_mut();
        let mut heights: Vec<f32> = Vec::new();
        for style in world
            .query_filtered::<&Node, With<PlacesSanctuaryBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Sanctuary btn min_height expected Px, got {other:?}"),
            }
        }
        for style in world
            .query_filtered::<&Node, With<PlacesHeartwoodBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Heartwood btn min_height expected Px, got {other:?}"),
            }
        }
        for style in world
            .query_filtered::<&Node, With<PlacesThresholdBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Threshold btn min_height expected Px, got {other:?}"),
            }
        }
        for style in world
            .query_filtered::<&Node, With<PlacesDepthsBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Depths btn min_height expected Px, got {other:?}"),
            }
        }
        for style in world
            .query_filtered::<&Node, With<PlacesConfirmBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Confirm btn min_height expected Px, got {other:?}"),
            }
        }
        for style in world
            .query_filtered::<&Node, With<PlacesBackBtn>>()
            .iter(world)
        {
            match style.min_height {
                Val::Px(h) => heights.push(h),
                other => panic!("Back btn min_height expected Px, got {other:?}"),
            }
        }
        assert_eq!(heights.len(), 6, "four rooms + Confirm + Back");
        for h in heights {
            assert!(
                h >= 44.0,
                "Places deck hit target min_height {h} < 44 logical dp"
            );
        }
        // PLACES-CLICK stack intact — fat-tap does not lower z or add a HUD.
        assert_eq!(PLACES_PLATE_Z, LIVED_UI_Z_PAUSE + 2);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    fn demo_bind() -> LivedHourBind {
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

    fn land_people(
        house: bool,
        tend: bool,
        people: HousePeople,
        start: PlaceId,
    ) -> (Option<PeopleLanding>, PlaceId) {
        land_people_climate(house, tend, people, start, None).0
    }

    /// CARD L4 — land plus climate hex_id (Esc→Places apply_place swap).
    fn land_people_climate(
        house: bool,
        tend: bool,
        people: HousePeople,
        start: PlaceId,
        mut presence: Option<&mut SoftPresence>,
    ) -> ((Option<PeopleLanding>, PlaceId), String) {
        let _env = crate::test_env::lock(); // HEX-TMP-2: apply_place reads the user dir.
        let mut travel = HexTravelState { current: start };
        let mut bind = demo_bind();
        let hex_before = bind.climate.hex_id.clone();
        let mut crossed = None;
        let land = try_cross_people_door_land(
            house,
            tend,
            &mut crossed,
            people,
            &mut travel,
            &mut bind,
            None,
            presence.as_deref_mut(),
        );
        let hex_after = bind.climate.hex_id.clone();
        if land.is_none() {
            assert_eq!(hex_after, hex_before, "skip House must not swap climate");
        }
        ((land, travel.current), hex_after)
    }

    /// CARD L3 — skip House → no PlaceId change.
    #[test]
    fn skip_house_no_place_id_change() {
        let start = PlaceId::Sanctuary;
        let (land, now) = land_people(false, true, HousePeople::Human, start);
        assert!(land.is_none());
        assert_eq!(now, start);
        let (land, now) = land_people(false, true, HousePeople::Draek, PlaceId::Sanctuary);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
    }

    /// CARD L3 — Human door → Sanctuary.
    #[test]
    fn human_door_lands_sanctuary() {
        let (land, now) = land_people(true, true, HousePeople::Human, PlaceId::Sanctuary);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(PeopleLanding::SanctuaryYard.place_id(), PlaceId::Sanctuary);
    }

    /// CARD L3 — Cydruid door → Heartwood. C0: human-in-frame, no treant.
    #[test]
    fn cydruid_door_lands_heartwood() {
        let (land, now) = land_people(true, true, HousePeople::Cydruid, PlaceId::Sanctuary);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        assert!(!HousePeople::Cydruid.people_line().contains("bark"));
    }

    /// CARD L3 — Quellorian door → Heartwood disk (no new PlaceId variant).
    #[test]
    fn quellorian_door_lands_heartwood_disk() {
        let (land, now) = land_people(true, true, HousePeople::Quellorian, PlaceId::Sanctuary);
        assert_eq!(land, Some(PeopleLanding::Threshold));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(PeopleLanding::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(
            LOCAL_HEXES.len(),
            3,
            "disk hexes stay three; Threshold rides Heartwood"
        );
        match now {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
    }

    /// CARD L3 — Draek door → Depths.
    #[test]
    fn draek_door_lands_depths() {
        let (land, now) = land_people(true, true, HousePeople::Draek, PlaceId::Sanctuary);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(
            PeopleLanding::DepthsTealWayHome.place_id(),
            PlaceId::Depths
        );
    }

    /// CARD L3 — Ambrosian door → Sanctuary (same hex as Human, not a 5th room).
    #[test]
    fn ambrosian_door_lands_sanctuary() {
        let (land, now) = land_people(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary);
        assert_eq!(land, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PlaceId::Sanctuary
        );
        assert_eq!(
            HousePeople::Ambrosian.landing().place_id(),
            HousePeople::Human.landing().place_id()
        );
        assert_ne!(
            HousePeople::Ambrosian.landing(),
            HousePeople::Human.landing()
        );
    }

    /// CARD L4 — skip House → climate / place unchanged.
    #[test]
    fn skip_house_climate_place_unchanged() {
        use crate::climate_plane::dress_token_for_place;

        let start = PlaceId::Sanctuary;
        let ((land, now), hex) =
            land_people_climate(false, true, HousePeople::Human, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
        assert_eq!(hex, "local-hex");
        assert_eq!(dress_token_for_place(now), dress_token_for_place(start));

        let ((land, now), hex) =
            land_people_climate(false, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(hex, "local-hex");
    }

    /// CARD L4 — Human land → Sanctuary dress token / PlaceId::Sanctuary.
    #[test]
    fn human_land_sanctuary_dress_token() {
        use crate::climate_plane::{dress_token_for_landing, dress_token_for_place};

        let ((land, now), hex) =
            land_people_climate(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(hex, PlaceId::Sanctuary.as_str());
        assert_eq!(dress_token_for_place(now), "Sanctuary Prime");
        assert_eq!(
            dress_token_for_landing(land.expect("Human land")),
            "Sanctuary Prime"
        );
    }

    /// CARD L4 — Cydruid land → Heartwood dress. C0: person stays human-in-frame.
    #[test]
    fn cydruid_land_heartwood_dress() {
        use crate::climate_plane::dress_token_for_place;

        let ((land, now), hex) =
            land_people_climate(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(hex, PlaceId::Heartwood.as_str());
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
    }

    /// CARD L4 — Quellorian land → Heartwood PlaceId + Threshold shelf flag/reach.
    #[test]
    fn quellorian_land_heartwood_threshold_shelf_reach() {
        use crate::climate_plane::dress_token_for_place;
        use crate::human_presence::{people_landing_wake, SoftPresence};
        use shared::threshold_shelf::threshold_use_in_reach;

        let mut presence = SoftPresence::default();
        let ((land, now), hex) = land_people_climate(
            true,
            true,
            HousePeople::Quellorian,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::Threshold));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(hex, PlaceId::Heartwood.as_str());
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        let wake = people_landing_wake(PeopleLanding::Threshold);
        assert_eq!(presence.position, wake);
        assert!(
            threshold_use_in_reach(now, presence.position.x, presence.position.z),
            "Quellorian wake must reach the existing Threshold shelf"
        );
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
    }

    /// CARD L4 — Draek land → Depths dress. DepthsPeaceTend restore-not-Take owns Use.
    #[test]
    fn draek_land_depths_dress() {
        use crate::climate_plane::dress_token_for_place;

        let ((land, now), hex) =
            land_people_climate(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(hex, PlaceId::Depths.as_str());
        assert_eq!(dress_token_for_place(now), "Abyssal Depths");
        // DepthsPeaceTend restore-not-Take already guards on this hex_id
        // (`restore_depths_hex` in depths_landing — restore, not Take).
        assert_eq!(hex, "depths");
    }

    /// CARD L4 — Ambrosian land → Sanctuary PlaceId (same as Human). No new hex.
    #[test]
    fn ambrosian_land_sanctuary_same_as_human() {
        use crate::climate_plane::dress_token_for_landing;

        let ((land, now), hex) =
            land_people_climate(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(hex, PlaceId::Sanctuary.as_str());
        assert_eq!(
            dress_token_for_landing(PeopleLanding::SanctuaryWellFromAbove),
            dress_token_for_landing(PeopleLanding::SanctuaryYard)
        );
        assert_eq!(now, HousePeople::Human.landing().place_id());
    }

    /// CARD L7 — skip House → no PlaceId change · no beat flag.
    #[test]
    fn l7_skip_house_no_place_id_change_no_beat_flag() {
        use crate::human_presence::{arrival_beat_after_land, SoftPresence};

        let start = PlaceId::Sanctuary;
        let mut presence = SoftPresence::default();
        let ((land, now), _) =
            land_people_climate(false, true, HousePeople::Human, start, Some(&mut presence));
        assert!(land.is_none());
        assert_eq!(now, start);
        let beat = arrival_beat_after_land(land);
        assert!(!beat.armed);
        assert!(beat.landing.is_none());
        assert_eq!(presence.position, SoftPresence::default().position);

        let ((land, now), _) = land_people_climate(
            false,
            true,
            HousePeople::Draek,
            PlaceId::Sanctuary,
            None,
        );
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert!(!arrival_beat_after_land(land).armed);
    }

    /// CARD L7 — Human land → PlaceId::Sanctuary · wake == Sanctuary yard helper.
    #[test]
    fn l7_human_land_sanctuary_yard_wake() {
        use crate::human_presence::{
            arrival_beat_after_land, people_landing_wake, sanctuary_yard_wake, SoftPresence,
        };

        let mut presence = SoftPresence::default();
        let ((land, now), hex) = land_people_climate(
            true,
            true,
            HousePeople::Human,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(hex, PlaceId::Sanctuary.as_str());
        let wake = people_landing_wake(PeopleLanding::SanctuaryYard);
        assert_eq!(wake, sanctuary_yard_wake());
        assert_eq!(presence.position, wake);
        assert!(arrival_beat_after_land(land).armed);
        assert!(crate::climate_plane::arrival_garden_title_light_yields(
            PeopleLanding::SanctuaryYard
        ));
    }

    /// CARD L7 — Ambrosian land → PlaceId::Sanctuary (eq Human) · wake Y > Human wake Y.
    #[test]
    fn l7_ambrosian_land_sanctuary_wake_y_above_human() {
        use crate::first_session_guidance::SANCTUARY_WANT;
        use crate::human_presence::{
            arrival_beat_after_land, arrival_camera_ease, people_landing_wake, ArrivalCameraEase,
            SoftPresence,
        };

        let mut human_p = SoftPresence::default();
        let ((human_land, human_now), _) = land_people_climate(
            true,
            true,
            HousePeople::Human,
            PlaceId::Sanctuary,
            Some(&mut human_p),
        );
        let mut amb_p = SoftPresence::default();
        let ((amb_land, amb_now), _) = land_people_climate(
            true,
            true,
            HousePeople::Ambrosian,
            PlaceId::Sanctuary,
            Some(&mut amb_p),
        );
        assert_eq!(amb_land, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(amb_now, PlaceId::Sanctuary);
        assert_eq!(amb_now, human_now);
        assert_eq!(
            HousePeople::Ambrosian.landing().place_id(),
            HousePeople::Human.landing().place_id()
        );
        let human_wake = people_landing_wake(PeopleLanding::SanctuaryYard);
        let amb_wake = people_landing_wake(PeopleLanding::SanctuaryWellFromAbove);
        assert!(amb_wake.y > human_wake.y);
        assert_eq!(amb_p.position.y, amb_wake.y);
        assert!(amb_p.position.y > human_p.position.y);
        assert_eq!(
            arrival_camera_ease(PeopleLanding::SanctuaryWellFromAbove),
            ArrivalCameraEase::Up
        );
        assert!(arrival_beat_after_land(amb_land).armed);
        assert_eq!(
            crate::first_session_guidance::want_after_people_landing(amb_land),
            SANCTUARY_WANT
        );
        assert_eq!(human_land, Some(PeopleLanding::SanctuaryYard));
    }

    /// CARD L7 — Cydruid land → Heartwood · human-in-frame line (NOT treant).
    #[test]
    fn l7_cydruid_land_heartwood_human_in_frame() {
        use crate::human_presence::{arrival_beat_after_land, people_landing_wake, SoftPresence};

        let mut presence = SoftPresence::default();
        let ((land, now), hex) = land_people_climate(
            true,
            true,
            HousePeople::Cydruid,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(hex, PlaceId::Heartwood.as_str());
        assert_eq!(presence.position, people_landing_wake(PeopleLanding::Heartwood));
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        assert!(!HousePeople::Cydruid.people_line().contains("bark"));
        assert!(arrival_beat_after_land(land).armed);
        assert_eq!(
            crate::climate_plane::dress_mood_for_place(now),
            crate::climate_plane::PlaceMood::HeartwoodCanopy
        );
    }

    /// CARD L7 — Quellorian land → Heartwood · threshold_use_in_reach. No extra lift.
    #[test]
    fn l7_quellorian_land_heartwood_threshold_use_in_reach() {
        use crate::human_presence::{
            arrival_beat_after_land, arrival_camera_ease, people_landing_wake, ArrivalCameraEase,
            SoftPresence,
        };
        use shared::threshold_shelf::threshold_use_in_reach;

        let mut presence = SoftPresence::default();
        let ((land, now), hex) = land_people_climate(
            true,
            true,
            HousePeople::Quellorian,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::Threshold));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(hex, PlaceId::Heartwood.as_str());
        let wake = people_landing_wake(PeopleLanding::Threshold);
        assert_eq!(presence.position, wake);
        assert_eq!(
            wake,
            Vec3::from_array(shared::threshold_shelf::THRESHOLD_SHELF_CENTER)
        );
        assert!(
            threshold_use_in_reach(now, presence.position.x, presence.position.z),
            "Quellorian wake must reach the existing Threshold shelf"
        );
        assert_eq!(arrival_camera_ease(PeopleLanding::Threshold), ArrivalCameraEase::None);
        assert!(arrival_beat_after_land(land).armed);
    }

    /// CARD L7 — Draek land → Depths. Existing wet-stone fog / teal Peace.
    #[test]
    fn l7_draek_land_depths() {
        use crate::climate_plane::{dress_mood_for_place, dress_token_for_place, PlaceMood};
        use crate::human_presence::{arrival_beat_after_land, SoftPresence};

        let mut presence = SoftPresence::default();
        let ((land, now), hex) = land_people_climate(
            true,
            true,
            HousePeople::Draek,
            PlaceId::Sanctuary,
            Some(&mut presence),
        );
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(hex, PlaceId::Depths.as_str());
        assert_eq!(dress_token_for_place(now), "Abyssal Depths");
        assert_eq!(dress_mood_for_place(now), PlaceMood::DepthsWetStone);
        assert!(arrival_beat_after_land(land).armed);
    }

    /// CARD L7 — disk hexes stay three. No fourth PlaceId.
    #[test]
    fn l7_local_hexes_stay_three() {
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert_eq!(
            PeopleLanding::Threshold.place_id(),
            PlaceId::Heartwood
        );
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PlaceId::Sanctuary
        );
    }

    /// CARD L7 — Title Online stays grey.
    #[test]
    fn l7_steward_online_yes_stays_false() {
        use shared::persona::{ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES};

        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!shared::hex_protocol::default_client_listens());
        assert!(!PowrushNet::Off.title_online_enabled());
    }

    /// CARD S2 — decline / wrong door restores garden PlaceId · still light.
    #[test]
    fn s2_decline_wrong_door_restores_garden_place_id() {
        use crate::hour_sacred::decline_or_wrong_door;
        let _env = crate::test_env::lock(); // HEX-TMP-2: apply_place reads the user dir.

        let start = PlaceId::Sanctuary;
        let (land, now) = land_people(true, true, HousePeople::Draek, start);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);

        let mut travel = HexTravelState { current: start };
        let mut bind = demo_bind();
        let mut crossed = None;
        let land = try_cross_people_door_land(
            true,
            true,
            &mut crossed,
            HousePeople::Draek,
            &mut travel,
            &mut bind,
            None,
            None,
        );
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(travel.current, PlaceId::Depths);
        let mut pending = land;
        assert!(decline_or_wrong_door(&mut crossed, &mut pending, None));
        decline_people_door_land(&mut travel, &mut bind, None, start, &mut crossed);
        assert!(crossed.is_none());
        assert!(pending.is_none());
        assert_eq!(travel.current, start);
        assert_eq!(travel.current, PlaceId::Sanctuary);
    }

    /// CARD S2 — Skip House → no PlaceId change · not sealed.
    #[test]
    fn s2_skip_house_place_id_unchanged_not_sealed() {
        use crate::hour_sacred::{confirm_gate_seal, soul_is_light};
        use shared::local_settings::PeaceKey;

        let start = PlaceId::Sanctuary;
        let (land, now) = land_people(false, true, HousePeople::Human, start);
        assert!(land.is_none());
        assert_eq!(now, start);
        assert!(soul_is_light(None));
        assert!(confirm_gate_seal(PeaceKey::E, None).is_none());
        assert!(confirm_gate_seal(PeaceKey::Q, None).is_none());
        assert_eq!(LOCAL_HEXES.len(), 3);
    }

    /// CARD F5 — unsealed light may cross door → L7 beat armed · still unsealed until E/Q.
    #[test]
    fn f5_unsealed_light_may_cross_door_l7_beat_armed_still_unsealed_until_eq() {
        use crate::hour_sacred::{confirm_gate_seal, still_unsealed_until_eq, soul_is_light};
        use crate::human_presence::SoftPresence;
        use shared::local_settings::PeaceKey;
        let _env = crate::test_env::lock(); // HEX-TMP-2: apply_place reads the user dir.

        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut bind = demo_bind();
        let mut presence = SoftPresence::default();
        let mut crossed = None;
        let (land, beat) = try_unsealed_light_people_door_land(
            true,
            true,
            None,
            &mut crossed,
            HousePeople::Draek,
            &mut travel,
            &mut bind,
            None,
            Some(&mut presence),
        )
        .expect("unsealed light may take a People-door");
        assert_eq!(land, PeopleLanding::DepthsTealWayHome);
        assert_eq!(travel.current, PlaceId::Depths);
        assert!(beat.armed);
        assert_eq!(beat.landing, Some(PeopleLanding::DepthsTealWayHome));
        assert!(still_unsealed_until_eq(None));
        assert!(soul_is_light(None));
        assert!(confirm_gate_seal(PeaceKey::Digit1, Some((HousePeople::Draek, land))).is_none());
        let sealed = confirm_gate_seal(PeaceKey::E, Some((HousePeople::Draek, land))).expect("E");
        assert!(!still_unsealed_until_eq(Some(sealed)));
        assert!(!soul_is_light(Some(sealed)));

        let mut skip = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut skip_bind = demo_bind();
        let mut skip_cross = None;
        assert!(try_unsealed_light_people_door_land(
            false,
            true,
            None,
            &mut skip_cross,
            HousePeople::Human,
            &mut skip,
            &mut skip_bind,
            None,
            None,
        )
        .is_none());
        assert_eq!(skip.current, PlaceId::Sanctuary);
    }

    /// CARD F5 — decline / wrong door → garden light · not sealed · PlaceId garden.
    #[test]
    fn f5_decline_wrong_door_garden_light_not_sealed_place_id_garden() {
        use crate::hour_sacred::{still_unsealed_until_eq, soul_is_light};
        use crate::human_presence::{garden_bounce_wake, SoftPresence};
        let _env = crate::test_env::lock(); // HEX-TMP-2: apply_place reads the user dir.

        let garden = PlaceId::Sanctuary;
        let mut travel = HexTravelState { current: garden };
        let mut bind = demo_bind();
        let mut presence = SoftPresence::default();
        let mut crossed = None;
        let (land, beat) = try_unsealed_light_people_door_land(
            true,
            true,
            None,
            &mut crossed,
            HousePeople::Ambrosian,
            &mut travel,
            &mut bind,
            None,
            Some(&mut presence),
        )
        .expect("land");
        assert_eq!(land, PeopleLanding::SanctuaryWellFromAbove);
        assert!(beat.armed);
        assert!(presence.position.y > garden_bounce_wake().y);

        let mut pending = Some(land);
        assert!(bounce_wrong_door_to_garden(
            &mut travel,
            &mut bind,
            None,
            garden,
            &mut crossed,
            &mut pending,
            None,
            Some(&mut presence),
        ));
        assert!(crossed.is_none());
        assert!(pending.is_none());
        assert_eq!(travel.current, garden);
        assert_eq!(travel.current, PlaceId::Sanctuary);
        assert_eq!(presence.position, garden_bounce_wake());
        assert!(!wrong_door_bounce_arrival_beat().armed);
        assert!(soul_is_light(None));
        assert!(still_unsealed_until_eq(None));
    }

    /// CARD F5 — Peace recall does not clear seal (if sealed) / vision home for light.
    #[test]
    fn f5_peace_recall_does_not_clear_seal_vision_home_for_light() {
        use crate::hour_sacred::{peace_recall, PEACE_RECALL_VISION_HOME};

        let sealed = Some((HousePeople::Quellorian, PeopleLanding::Threshold));
        let (after, line) = peace_recall(sealed);
        assert_eq!(after, sealed);
        assert_eq!(line, PEACE_RECALL_VISION_HOME);

        let garden = PlaceId::Sanctuary;
        let mut travel = HexTravelState {
            current: PlaceId::Heartwood,
        };
        let mut bind = demo_bind();
        let mut crossed = Some(HousePeople::Quellorian);
        let mut pending = Some(PeopleLanding::Threshold);
        assert!(!bounce_wrong_door_to_garden(
            &mut travel,
            &mut bind,
            None,
            garden,
            &mut crossed,
            &mut pending,
            sealed,
            None,
        ));
        assert_eq!(travel.current, PlaceId::Heartwood);
        assert_eq!(crossed, Some(HousePeople::Quellorian));

        let (light_after, light_line) = peace_recall(None);
        assert!(light_after.is_none());
        assert_eq!(light_line, "vision home");
    }

    /// CARD F5 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f5_place_id_local_hexes_len_three() {
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert_eq!(PeopleLanding::Threshold.place_id(), PlaceId::Heartwood);
    }

    /// CARD F5 — STEWARD_ONLINE_YES false.
    #[test]
    fn f5_steward_online_yes_false() {
        use shared::persona::{ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES};

        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert!(!default_client_listens());
        assert!(!PowrushNet::Off.title_online_enabled());
    }

    /// CARD F5 — no fifth Place · no Title race lobby.
    #[test]
    fn f5_no_fifth_place_no_title_race_lobby() {
        use crate::hour_sacred::{f5_title_is_race_lobby, garden_roster_is_race_portrait_lobby};
        use crate::human_presence::presence_opens_race_lobby;

        assert_eq!(LOCAL_HEXES.len(), 3);
        assert!(!f5_title_is_race_lobby());
        assert!(!garden_roster_is_race_portrait_lobby());
        assert!(!presence_opens_race_lobby());
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
        }
    }

    use crate::fabricator::FabricatorYard;
    use shared::fabricator::Fabricator;

    fn haul_app(tag: &str, at: PlaceId, stock: Option<u32>) -> (App, UserDirEnvHold, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("powrush-haul-{tag}-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let hold = UserDirEnvHold::set(&dir);
        let mut app = yard_app(at);
        let stub = shared::hex_travel::stub_hex_file(at);
        app.insert_resource(LivedHourBind { climate: stub.climate, standing: stub.standing, ..LivedHourBind::default() });
        if let Some(n) = stock {
            app.insert_resource(FabricatorYard { fab: Fabricator { crate_stock: n, ..Fabricator::default() }, bench_glow: 0.0 });
        }
        assert!(read_hex_named(PlaceId::Heartwood).is_none());
        assert!(read_hex_named(PlaceId::Depths).is_none());
        app.update();
        (app, hold, dir)
    }

    fn leave_to(app: &mut App, room: PlacesRoom) {
        if !pause_is_open(app) { tap_escape(app); }
        let current = app.world().resource::<HexTravelState>().current;
        { let mut plate = app.world_mut().resource_mut::<PlacesPlate>(); plate.open = true; select_room(&mut plate, current, room); }
        app.update();
        let mut q = app.world_mut().query_filtered::<Entity, With<PlacesConfirmBtn>>();
        let confirm = q.iter(app.world()).next().expect("confirm");
        for i in [Interaction::Pressed, Interaction::None] {
            *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = i;
            app.update();
        }
        assert_eq!(app.world().resource::<HexTravelState>().current, room.place_id());
    }

    /// HL1 + HL3 (H1) — Places confirm from Sanctuary delivers stock to dest hex files before the House sum.
    #[test]
    fn hl1_places_leave_delivers_one_crate_to_the_dest_hex() {
        let (mut app, _hold, dir) = haul_app("hl1", PlaceId::Sanctuary, Some(2));
        leave_to(&mut app, PlacesRoom::Heartwood);
        let (stock, tons, bind) = (
            app.world().resource::<FabricatorYard>().fab.crate_stock,
            LOCAL_HEXES.map(|p| read_hex_named(p).map_or(0, |f| f.climate.tons_moved)),
            app.world().resource::<LivedHourBind>().clone(),
        );
        assert_eq!((stock, tons, bind.climate.tons_moved, bind.week.tons_moved), (1, [0, 1, 0], 1, 1));
        assert_eq!(bind.week.tons_and_restored(), (1, 0));
        leave_to(&mut app, PlacesRoom::Sanctuary);
        assert_eq!((app.world().resource::<FabricatorYard>().fab.crate_stock, LOCAL_HEXES.map(|p| read_hex_named(p).map_or(0, |f| f.climate.tons_moved))), (1, [0, 1, 0]));
        leave_to(&mut app, PlacesRoom::Threshold);
        leave_to(&mut app, PlacesRoom::Sanctuary);
        leave_to(&mut app, PlacesRoom::Depths);
        let w = app.world();
        assert_eq!((w.resource::<FabricatorYard>().fab.crate_stock, LOCAL_HEXES.map(|p| read_hex_named(p).map_or(0, |f| f.climate.tons_moved)), w.resource::<LivedHourBind>().week.tons_and_restored()), (0, [0, 2, 0], (2, 0)));
        let mut resumed = demo_bind();
        resumed.apply_place(PlaceId::Heartwood);
        assert_eq!(resumed.climate.tons_moved, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// HL8 — boot, apply_place, People-door and home return never consume stock or write dest tons.
    #[test]
    fn hl8_boot_place_people_door_and_home_take_no_crate() {
        let (mut app, _hold, dir) = haul_app("hl8", PlaceId::Heartwood, Some(1));
        let hour = app.world().resource::<HourSacred>().clone();
        let w = app.world_mut();
        let (mut t, mut b) = (w.remove_resource::<HexTravelState>().unwrap(), w.remove_resource::<LivedHourBind>().unwrap());
        apply_title_boot(BootKind::Continue, &mut t, &mut b, &hour, None);
        apply_place(&mut t, &mut b, None, PlaceId::Sanctuary, true);
        let _ = try_cross_people_door_land(true, true, &mut None, HousePeople::Draek, &mut t, &mut b, None, None);
        decline_people_door_land(&mut t, &mut b, None, PlaceId::Heartwood, &mut None);
        w.insert_resource(t);
        w.insert_resource(b);
        leave_to(&mut app, PlacesRoom::Sanctuary);
        assert_eq!((app.world().resource::<FabricatorYard>().fab.crate_stock, LOCAL_HEXES.map(|p| read_hex_named(p).map_or(0, |f| f.climate.tons_moved))), (1, [0, 0, 0]));
        app.world_mut().remove_resource::<FabricatorYard>();
        leave_to(&mut app, PlacesRoom::Heartwood);
        assert_eq!(LOCAL_HEXES.map(|p| read_hex_named(p).map_or(0, |f| f.climate.tons_moved)), [0, 0, 0]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// HB3 — Places confirm spends the crate and clears the haul cue; stock 2 brings it back.
    #[test]
    fn loop_teach_hb3_places_confirm_clears_cue() {
        use crate::fabricator::{fabricator_slab_at_place, FabSlabText, FabricatorPlugin, LOOP_HAUL_CUE};
        use crate::hour_sacred::{try_plant_house, try_ridge_tab};
        use crate::vertical_factory::FactoryYard;
        use shared::vertical_factory::VerticalFactory;
        let (mut hour, mut factory) = (HourSacred::default(), VerticalFactory::default());
        assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut factory));
        while !factory.tutorial_complete() && factory.advance() != "unfounded" {}
        assert!(hour.charter_skin_live() && factory.tutorial_complete());
        hour.complete = true;
        hour.hour_three_complete = true;
        let booked = (hour, FactoryYard { factory });
        let slab = |app: &mut App| -> String { app.world_mut().query_filtered::<&Text, With<FabSlabText>>().single(app.world()).unwrap().as_str().to_string() };
        for (tag, stock, again) in [("hb3a", 1u32, false), ("hb3b", 2u32, true)] {
            let (mut app, _hold, dir) = haul_app(tag, PlaceId::Sanctuary, Some(stock));
            app.insert_resource(booked.0.clone()).insert_resource(booked.1.clone()).init_resource::<crate::thriving_moments::ThrivingMoments>().add_plugins(FabricatorPlugin);
            app.world_mut().spawn((Text::new(""), FabSlabText));
            app.update();
            app.update();
            let fab = app.world().resource::<FabricatorYard>().fab.clone();
            let text = slab(&mut app);
            assert_eq!(text, format!("{} · {LOOP_HAUL_CUE}", fabricator_slab_at_place(&fab, Some("Sanctuary"), false)));
            assert_eq!(text.matches(LOOP_HAUL_CUE).count(), 1);
            assert!(!text.contains('\n'));
            leave_to(&mut app, PlacesRoom::Heartwood);
            let gone = slab(&mut app);
            assert!(!gone.contains(LOOP_HAUL_CUE) && !gone.contains('\n'));
            assert_eq!(app.world().resource::<FabricatorYard>().fab.crate_stock, stock - 1);
            assert_eq!(read_hex_named(PlaceId::Heartwood).map(|file| file.climate.tons_moved), Some(1));
            leave_to(&mut app, PlacesRoom::Sanctuary);
            let back = slab(&mut app);
            if again {
                let fab = app.world().resource::<FabricatorYard>().fab.clone();
                assert_eq!((fab.crate_stock, back.clone()), (1, format!("{} · {LOOP_HAUL_CUE}", fabricator_slab_at_place(&fab, Some("Sanctuary"), false))));
                assert_eq!(back.matches(LOOP_HAUL_CUE).count(), 1);
            } else {
                assert_eq!((app.world().resource::<FabricatorYard>().fab.crate_stock, back.contains(LOOP_HAUL_CUE)), (0, false));
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    fn hd_vis(app: &mut App, id: &'static str) -> Visibility { let mut q = app.world_mut().query::<(&crate::hud_anchor_registry::HudSlab, &Visibility)>(); *q.iter(app.world()).find(|(s, _)| s.0 == id).expect(id).1 }
    fn hd_text(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<crate::fabricator::FabSlabText>>().single(app.world()).unwrap().as_str().to_string() }
    fn hd_seed(app: &mut App, preset: crate::hud_presets::HudPresetId) {
        use crate::fabricator::{spawn_fab_slab, FabricatorPlugin}; use crate::hour_sacred::{try_plant_house, try_ridge_tab}; use crate::vertical_factory::FactoryYard; use bevy::ecs::system::RunSystemOnce; use shared::vertical_factory::VerticalFactory;
        let (mut hour, mut factory) = (HourSacred::default(), VerticalFactory::default());
        assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut factory));
        while !factory.tutorial_complete() && factory.advance() != "unfounded" {}
        assert!(hour.charter_skin_live() && factory.tutorial_complete());
        (hour.complete, hour.hour_three_complete) = (true, true);
        let stock = app.world().resource::<FabricatorYard>().fab.crate_stock;
        app.insert_resource(hour).insert_resource(FactoryYard { factory });
        app.world_mut().resource_mut::<FabricatorYard>().fab = Fabricator { planted: true, pack: shared::fabricator::ProofPack { repair: true, logi: true }, last_line: "LaneCrate ran — the lane holds a crate".into(), crate_stock: stock, ..Fabricator::default() };
        app.init_resource::<crate::thriving_moments::ThrivingMoments>().add_plugins((FabricatorPlugin, crate::vertical_factory::VerticalFactoryPlugin, crate::hud_presets::HudLayoutPlugin)).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(preset) });
        app.world_mut().run_system_once(spawn_fab_slab).unwrap();
        app.world_mut().spawn((Node::default(), Visibility::Visible, crate::hud_anchor_registry::HudSlab(crate::hud_anchor_registry::ID_FACTORY)));
        app.update();
    }
    fn hd_land(app: &mut App, room: PlacesRoom) -> String { leave_to(app, room); app.update(); hd_text(app) }
    fn hd_ok(app: &mut App, place: PlaceId) {
        use crate::fabricator::{HAUL_DELIVERED_CUE, LOOP_HAUL_CUE, LOOP_HAUL_LATER_CUE};
        let text = hd_text(app);
        assert_eq!((app.world().resource::<HexTravelState>().current, app.world().resource::<FabricatorYard>().fab.crate_stock, read_hex_named(place).map(|f| f.climate.tons_moved), app.world().resource::<HouseLabel>().settings_open, app.world().resource::<PlacesPlate>().open), (place, 0, Some(1), false, false));
        let fab_v = hd_vis(app, crate::hud_anchor_registry::ID_FAB);
        let factory_v = hd_vis(app, crate::hud_anchor_registry::ID_FACTORY);
        assert_eq!((fab_v, factory_v, text.as_str()), (Visibility::Visible, Visibility::Hidden, HAUL_DELIVERED_CUE));
        assert!(!text.contains("the lane holds a crate") && !text.contains(LOOP_HAUL_CUE) && !text.contains(LOOP_HAUL_LATER_CUE) && !text.contains('\n') && shared::fabricator::manufacture_copy_is_honest(&text));
    }
    #[test]
    fn haul_delivered_hd1_classic_and_hd2_minimal() {
        use crate::fabricator::LOOP_HAUL_CUE;
        let before = format!("Sanctuary · LaneCrate ran — the lane holds a crate · {LOOP_HAUL_CUE}");
        for (tag, preset, room, place) in [("hd1", crate::hud_presets::HudPresetId::Classic, PlacesRoom::Heartwood, PlaceId::Heartwood), ("hd2", crate::hud_presets::HudPresetId::Minimal, PlacesRoom::Depths, PlaceId::Depths)] {
            let (mut app, _hold, dir) = haul_app(tag, PlaceId::Sanctuary, Some(1));
            hd_seed(&mut app, preset); assert_eq!(hd_text(&mut app), before); hd_land(&mut app, room); hd_ok(&mut app, place);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    /// HD3 — crates left compose the haul cue; none leaves the bare line; bench Q clears it. Red on main.
    #[test]
    fn haul_delivered_hd3_lifetime() {
        use crate::fabricator::{HAUL_DELIVERED_CUE, LOOP_HAUL_CUE, LOOP_HAUL_LATER_CUE};
        let (mut app, _hold, dir) = haul_app("hd3a", PlaceId::Sanctuary, Some(2));
        hd_seed(&mut app, crate::hud_presets::HudPresetId::Classic);
        assert_eq!(hd_land(&mut app, PlacesRoom::Heartwood), HAUL_DELIVERED_CUE);
        let back = hd_land(&mut app, PlacesRoom::Sanctuary);
        let want = format!("{HAUL_DELIVERED_CUE} · {LOOP_HAUL_CUE}");
        assert_eq!((back.clone(), back.matches(HAUL_DELIVERED_CUE).count(), back.matches(LOOP_HAUL_CUE).count(), back.contains(LOOP_HAUL_LATER_CUE)), (want, 1, 1, false));
        let _ = std::fs::remove_dir_all(&dir);
        let (mut app, _hold, dir) = haul_app("hd3b", PlaceId::Sanctuary, Some(1));
        hd_seed(&mut app, crate::hud_presets::HudPresetId::Classic); hd_land(&mut app, PlacesRoom::Heartwood);
        let home = hd_land(&mut app, PlacesRoom::Sanctuary);
        assert_eq!(home, HAUL_DELIVERED_CUE);
        tap_key(&mut app, KeyCode::KeyQ, Key::Character("Q".into()));
        let cleared = hd_text(&mut app);
        assert!(cleared.contains("Proof Pack") && !cleared.contains(HAUL_DELIVERED_CUE) && !home.contains('·'));
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// HD4 — same place, the walk home, and stock 0 write no delivered line. Pause restores; Management hides Fab.
    #[test]
    fn haul_delivered_hd4_guards() {
        use crate::fabricator::HAUL_DELIVERED_CUE;
        for (tag, at, room) in [("hd4s", PlaceId::Sanctuary, PlacesRoom::Sanctuary), ("hd4d", PlaceId::Depths, PlacesRoom::Sanctuary)] {
            let (mut app, _hold, dir) = haul_app(tag, at, Some(1)); hd_seed(&mut app, crate::hud_presets::HudPresetId::Classic);
            let before = app.world().resource::<FabricatorYard>().fab.last_line.clone(); leave_to(&mut app, room); app.update();
            assert_eq!(app.world().resource::<FabricatorYard>().fab.last_line, before); assert!(!hd_text(&mut app).contains(HAUL_DELIVERED_CUE));
            let _ = std::fs::remove_dir_all(&dir);
        }
        let (mut app, _hold, dir) = haul_app("hd40", PlaceId::Sanctuary, Some(0)); hd_seed(&mut app, crate::hud_presets::HudPresetId::Classic);
        let before = app.world().resource::<FabricatorYard>().fab.last_line.clone(); leave_to(&mut app, PlacesRoom::Heartwood); app.update();
        assert_eq!(app.world().resource::<FabricatorYard>().fab.last_line, before);
        let text = hd_text(&mut app); assert!(!text.contains(HAUL_DELIVERED_CUE));
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true; app.update();
        assert_eq!(hd_vis(&mut app, crate::hud_anchor_registry::ID_FAB), Visibility::Hidden);
        app.world_mut().resource_mut::<HouseLabel>().settings_open = false; app.update();
        let restored = hd_vis(&mut app, crate::hud_anchor_registry::ID_FAB); assert_eq!((restored, hd_text(&mut app)), (Visibility::Visible, text));
        app.world_mut().resource_mut::<LivedHourBind>().hour.allocation.flow = 1; app.world_mut().resource_mut::<crate::hud_presets::ActiveHudPreset>().id = Some(crate::hud_presets::HudPresetId::Management); app.update();
        assert_eq!(hd_vis(&mut app, crate::hud_anchor_registry::ID_FAB), Visibility::Hidden);
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Quiet path — two ticks after landing write no FabSlabText.
    #[test]
    fn haul_delivered_quiet_after_land() {
        #[derive(Resource)] struct SlabWrites(u32);
        fn count(q: Query<(), (Changed<Text>, With<crate::fabricator::FabSlabText>)>, mut n: ResMut<SlabWrites>) { n.0 += q.iter().count() as u32; }
        let (mut app, _hold, dir) = haul_app("hdq", PlaceId::Sanctuary, Some(1)); hd_seed(&mut app, crate::hud_presets::HudPresetId::Classic);
        app.insert_resource(SlabWrites(0)).add_systems(PostUpdate, count);
        leave_to(&mut app, PlacesRoom::Heartwood); app.update(); app.world_mut().resource_mut::<SlabWrites>().0 = 0; app.update(); app.update();
        assert_eq!(app.world().resource::<SlabWrites>().0, 0); let _ = std::fs::remove_dir_all(&dir);
    }

    fn mark_label() -> HouseLabel {
        let mut house = shared::house_name::HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();
        HouseLabel { house, persist_present: false, hour_two_held: true, book_held: true, settings_open: true, draft: String::new(), naming_offered: true, seals_offered: true }
    }

    fn mark_app(place: PlaceId, plate: PlacesPlate) -> App {
        use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId};
        let mut hour = HourSacred::default();
        (hour.complete, hour.hour_three_complete) = (true, true);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HexTravelState { current: place })
            .insert_resource(mark_label())
            .insert_resource(plate)
            .insert_resource(hour)
            .init_resource::<AreaDifficulty>()
            .insert_resource(ActiveHudPreset { id: Some(HudPresetId::Classic) })
            .add_plugins((HexTravelPlugin, HudLayoutPlugin));
        app
    }

    fn closed_plate() -> PlacesPlate { PlacesPlate { open: false, selected: None, confirm_pending: false, selected_room: None } }

    fn mark_clear(app: &mut App, tier: crate::difficulty::DifficultyTier) {
        let mut diff = app.world_mut().resource_mut::<AreaDifficulty>();
        diff.area[crate::difficulty::slot(PlaceId::Heartwood)] = Some(tier);
        diff.record_clear(PlaceId::Heartwood);
    }

    fn mark_text(app: &mut App) -> String {
        let child = app.world_mut().query_filtered::<&Children, With<DifficultyRowBtn>>().single(app.world()).unwrap().iter().next().unwrap();
        app.world().get::<Text>(child).unwrap().as_str().to_string()
    }

    fn mark_vis(app: &mut App) -> Visibility {
        *app.world_mut().query_filtered::<&Visibility, With<DifficultyRow>>().single(app.world()).unwrap()
    }

    #[test]
    fn mark_row_mr1_sworn_second_line() {
        use crate::difficulty::{row_line, DifficultyTier, TierMark};
        let mut app = mark_app(PlaceId::Heartwood, closed_plate());
        mark_clear(&mut app, DifficultyTier::Sworn);
        app.update();
        let want = format!("{}\n{}", row_line(DifficultyTier::Sworn, false), TierMark::Sworn.line());
        assert_eq!(mark_text(&mut app), want);
        assert_eq!(mark_vis(&mut app), Visibility::Visible);
        let name = app.world_mut().query_filtered::<&Name, With<DifficultyRow>>().single(app.world()).unwrap().as_str().to_string();
        assert_eq!(name, "AreaDifficultyRow");
    }

    #[test]
    fn mark_row_mr2_selected_area() {
        use crate::difficulty::{row_line, DifficultyTier, TierMark};
        let plate = PlacesPlate { open: true, selected: Some(PlaceId::Heartwood), confirm_pending: true, selected_room: Some("Heartwood") };
        let mut app = mark_app(PlaceId::Sanctuary, plate);
        mark_clear(&mut app, DifficultyTier::Sworn);
        app.update();
        assert_eq!(mark_text(&mut app), format!("{}\n{}", row_line(DifficultyTier::Sworn, true), TierMark::Sworn.line()));
        app.world_mut().resource_mut::<PlacesPlate>().selected = Some(PlaceId::Sanctuary);
        app.update();
        let text = mark_text(&mut app);
        assert_eq!(text, row_line(DifficultyTier::Sheltered, true));
        assert!(!text.contains(TierMark::COPY));
    }

    #[test]
    fn mark_row_mr3_unmarked_is_row_line() {
        use crate::difficulty::{row_line, DifficultyTier};
        let mut app = mark_app(PlaceId::Heartwood, closed_plate());
        app.update();
        let text = mark_text(&mut app);
        assert_eq!(text, row_line(DifficultyTier::Sheltered, false));
        assert!(!text.contains('\n'));
    }

    #[test]
    fn mark_row_mr4_unbroken_line() {
        use crate::difficulty::{DifficultyTier, TierMark};
        let mut app = mark_app(PlaceId::Heartwood, closed_plate());
        mark_clear(&mut app, DifficultyTier::Unbroken);
        app.update();
        let line = TierMark::Unbroken.line();
        assert_eq!(mark_text(&mut app).rsplit('\n').next(), Some(line.as_str()));
        assert_eq!(line, "area difficulty mark: Unbroken");
    }

    #[test]
    fn mark_row_mr5_gate_and_copy_unchanged() {
        use crate::difficulty::{gate, DifficultyTier, GateFacts, PickError, TierMark};
        assert_eq!(gate(DifficultyTier::Sworn, PlaceId::Heartwood, 0, GateFacts::default()), Err(PickError::Locked));
        assert_eq!(gate(DifficultyTier::Steady, PlaceId::Heartwood, 0, GateFacts::default()), Ok(()));
        assert_eq!(TierMark::Sworn.line(), format!("{}: Sworn", TierMark::COPY));
    }

    #[test]
    fn font_display_fd4_places_header_size_and_body_face() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_places_plate).update();
        let def = TextFont::default().font;
        for (t, f) in app.world_mut().query::<(&Text, &TextFont)>().iter(app.world()) {
            if t.0 == PLACES_TITLE { assert_eq!(f.font_size, FontSize::Px(18.0 / 1.2)); }
            else { assert_eq!(f.font, def, "{}", t.0); }
        }
    }

    #[test]
    fn font_display_fd3_places_title_uses_display_face() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_places_plate).update();
        let (want, def) = (FontSource::from(crate::ui_font::DISPLAY_FONT), TextFont::default().font);
        let ok = app.world_mut().query::<(&Text, &TextFont)>().iter(app.world()).any(|(t, f)| t.0 == PLACES_TITLE && f.font == want && f.font != def);
        assert!(ok, "Places");
    }

    /// TEXT-EFFECT-1 TE2 — the Places title carries the gilt shadow and the plate body does not.
    #[test]
    fn text_effect_te2_places_title_carries_gilt_shadow() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_places_plate).update();
        let want = TextShadow { offset: crate::ui_kit::DISPLAY_SHADOW_OFFSET, color: crate::ui_kit::TITLE_DISPLAY_SHADOW };
        let rows: Vec<_> = app.world_mut().query::<(&Text, Option<&TextShadow>)>().iter(app.world()).map(|(t, s)| (t.0.clone(), s.copied())).collect();
        let titles: Vec<_> = rows.iter().filter(|(t, _)| t == PLACES_TITLE).collect();
        assert_eq!(titles.len(), 1);
        assert_eq!(titles[0].1, Some(want));
        assert!(rows.iter().all(|(t, s)| t == PLACES_TITLE || s.is_none()));
    }

    /// TRAVEL-VIS-NEQ-1 TR1–TR5. Last tape of (Visibility, Visibility changed, Node changed) on PausePlacesBtn over yard_app; settle 2 then clear.
    #[derive(Resource, Default)] struct TrTape(Vec<(Visibility, bool, bool)>);
    fn tr_tape(q: Query<(Ref<Visibility>, Ref<Node>), With<PausePlacesBtn>>, mut t: ResMut<TrTape>) { t.0.extend(q.iter().map(|(v, n)| (*v, v.is_changed(), n.is_changed()))); }
    fn tr_take(app: &mut App) -> Vec<(Visibility, bool, bool)> { std::mem::take(&mut app.world_mut().resource_mut::<TrTape>().0) }
    fn tr_run(app: &mut App, n: usize) -> Vec<(Visibility, bool, bool)> { for _ in 0..n { app.update(); } tr_take(app) }
    fn tr_app() -> App { let mut app = yard_app(PlaceId::Sanctuary); app.init_resource::<TrTape>().add_systems(Last, tr_tape); app.update(); app.update(); tr_take(&mut app); app }
    /// Exactly one frame marks both flags, landing on `want`, and the tape ends quiet on `want`.
    fn tr_once(t: &[(Visibility, bool, bool)], want: Visibility) -> bool { t.iter().filter(|r| r.1 || r.2).collect::<Vec<_>>() == [&(want, true, true)] && t.last() == Some(&(want, false, false)) }
    const TV: Visibility = Visibility::Visible;
    const TH: Visibility = Visibility::Hidden;
    #[test] fn travel_vis_neq_1_tr1_row_steady_hidden_unmarked() { let mut app = tr_app(); assert_eq!(tr_run(&mut app, 3), vec![(TH, false, false); 3], "TR1 yard, pause closed: row steady hidden, Visibility and Node quiet"); }
    #[test] fn travel_vis_neq_1_tr2_pause_open_close_once_each() {
        let mut app = tr_app(); tap_escape(&mut app); app.update(); let t = tr_take(&mut app);
        assert!(pause_is_open(&app) && places_row_live(&mut app) && tr_once(&t, TV), "TR2 pause opens: one (Visible, true, true) frame with Display::Flex, then quiet: {t:?}");
        tap_escape(&mut app); app.update(); let t = tr_take(&mut app);
        assert!(!pause_is_open(&app) && tr_once(&t, TH), "TR2 pause closes: one (Hidden, true, true) frame, then quiet: {t:?}");
    }
    #[test] fn travel_vis_neq_1_tr3_places_open_hides_row_once() {
        let mut app = tr_app(); tap_escape(&mut app); app.update(); tr_take(&mut app);
        app.world_mut().resource_mut::<PlacesPlate>().open = true; let t = tr_run(&mut app, 3);
        assert!(!places_row_live(&mut app) && tr_once(&t, TH), "TR3 Places open over pause: Hidden and Display::None once, then quiet: {t:?}");
    }
    #[test] fn travel_vis_neq_1_tr4_direct_hidden_and_none_restored_once() {
        let mut app = tr_app(); tap_escape(&mut app); app.update(); tr_take(&mut app);
        let e = app.world_mut().query_filtered::<Entity, With<PausePlacesBtn>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; app.world_mut().get_mut::<Node>(e).unwrap().display = Display::None;
        assert_eq!(tr_run(&mut app, 2), vec![(TV, true, true), (TV, false, false)], "TR4 direct Hidden + Display::None poke while live: both restored once, then quiet");
        assert!(places_row_live(&mut app), "TR4 restored row is live");
    }
    #[test] fn travel_vis_neq_1_tr5_row_value_parity() {
        let mut app = tr_app(); assert!(!places_row_live(&mut app), "TR5 yard: row not live");
        tap_escape(&mut app); assert!(places_row_live(&mut app), "TR5 pause open: Places stays on the pause plate after Settled + book");
        app.world_mut().resource_mut::<PlacesPlate>().open = true; app.update(); assert!(!places_row_live(&mut app), "TR5 Places open: row not live");
        tap_escape(&mut app); assert!(pause_is_open(&app) && places_row_live(&mut app), "TR5 Esc from Places lands back on the pause plate with the row live");
        tap_escape(&mut app); assert!(!pause_is_open(&app) && !places_row_live(&mut app), "TR5 Esc closes pause: row not live");
    }

    use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
    fn pp_ready(app: &mut App) { crate::test_env::single_thread(app); app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.comfort_graphics_banner_dismissed = true; app.update(); }
    fn pp_id(app: &mut App) -> Entity { if let Some(id) = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next() { return id; } let id = app.world_mut().spawn_empty().id(); app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None })); app.update(); id }
    fn pp_btn(app: &mut App, b: GamepadButton, vs: &[f32]) { let id = pp_id(app); for &v in vs { app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, b, v))); app.update(); } }
    fn pp_tap(app: &mut App, b: GamepadButton) { pp_btn(app, b, &[1.0, 0.0]); } fn pp_down(app: &mut App, b: GamepadButton) { pp_btn(app, b, &[1.0]); } fn pp_up(app: &mut App, b: GamepadButton) { pp_btn(app, b, &[0.0]); }
    fn pp_bg<T: Component>(app: &mut App) -> Color { let e = app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).next().unwrap(); app.world().get::<BackgroundColor>(e).unwrap().0 }
    fn pp_use(app: &App) -> (bool, bool) { let i = app.world().resource::<crate::input::PlayerInput>(); (i.interact, i.interact_held) }
    #[allow(deprecated)] fn pp_ix<T: Component>(app: &mut App) -> Interaction { let e = app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).next().unwrap(); app.world().get::<Interaction>(e).copied().unwrap() }
    fn pp_six(app: &mut App) -> [Color; 6] { [pp_bg::<PlacesSanctuaryBtn>(app), pp_bg::<PlacesHeartwoodBtn>(app), pp_bg::<PlacesThresholdBtn>(app), pp_bg::<PlacesDepthsBtn>(app), pp_bg::<PlacesConfirmBtn>(app), pp_bg::<PlacesBackBtn>(app)] }
    #[allow(deprecated)] fn pp_none(app: &mut App) -> bool { pp_ix::<PlacesSanctuaryBtn>(app) == Interaction::None && pp_ix::<PlacesHeartwoodBtn>(app) == Interaction::None && pp_ix::<PlacesThresholdBtn>(app) == Interaction::None && pp_ix::<PlacesDepthsBtn>(app) == Interaction::None && pp_ix::<PlacesConfirmBtn>(app) == Interaction::None && pp_ix::<PlacesBackBtn>(app) == Interaction::None }
    fn pp_enter(app: &mut App) { pp_tap(app, GamepadButton::Start); for _ in 0..4 { pp_tap(app, GamepadButton::DPadUp); } pp_down(app, GamepadButton::South); pp_up(app, GamepadButton::South); }
    #[test] fn places_pad_nav_f1_route_and_first_focus() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app);
        pp_tap(&mut app, GamepadButton::Start); assert!(pause_is_open(&app), "F1 start");
        for _ in 0..4 { pp_tap(&mut app, GamepadButton::DPadUp); } assert_eq!(pp_bg::<PausePlacesBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "F1 row");
        pp_down(&mut app, GamepadButton::South); assert!(app.world().resource::<PlacesPlate>().open && pause_is_open(&app) && pp_use(&app) == (false, false), "F1 south");
        pp_up(&mut app, GamepadButton::South); let (off, on) = (TITLE_BTN_BG, crate::title_screen::TITLE_BTN_ACTIVE_BG); assert!(places_plate_showing(&mut app) && pp_six(&mut app) == [on, off, off, off, off, off], "F1 focus");
        pp_tap(&mut app, GamepadButton::DPadDown); assert_eq!(pp_six(&mut app), [off, on, off, off, off, off], "F1 down");
    }
    #[test] #[allow(deprecated)] fn places_pad_nav_f2_pad_travel() {
        let (mut app, _hold, dir) = haul_app("ppf2", PlaceId::Sanctuary, None); pp_ready(&mut app);
        pp_enter(&mut app); pp_tap(&mut app, GamepadButton::DPadDown); pp_down(&mut app, GamepadButton::South);
        let (sel, pend) = { let p = app.world().resource::<PlacesPlate>(); (p.selected, p.confirm_pending) };
        assert!(sel == Some(PlaceId::Heartwood) && pend && pp_use(&app) == (false, false), "F2 pick");
        pp_up(&mut app, GamepadButton::South); app.update();
        assert_eq!(app.world_mut().query_filtered::<&Text, With<PlacesCueText>>().single(app.world()).unwrap().as_str(), "Leave this hex · enter Heartwood? · walked · tended · week was the bill · yard remembered", "F2 cue");
        assert_eq!(pp_ix::<PlacesHeartwoodBtn>(&mut app), Interaction::None, "F2 heart");
        for _ in 0..3 { pp_tap(&mut app, GamepadButton::DPadDown); } assert_eq!(pp_bg::<PlacesConfirmBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "F2 confirm");
        pp_down(&mut app, GamepadButton::South); let cur = app.world().resource::<HexTravelState>().current; let open = app.world().resource::<PlacesPlate>().open; let use_ = pp_use(&app); assert!(cur == PlaceId::Heartwood && !open && !pause_is_open(&app) && use_ == (false, false), "F2 land");
        pp_up(&mut app, GamepadButton::South); assert_eq!(pp_ix::<PlacesConfirmBtn>(&mut app), Interaction::None, "F2 clear");
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test] fn places_pad_nav_f3_east_back_reopen() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_enter(&mut app);
        for _ in 0..5 { pp_tap(&mut app, GamepadButton::DPadDown); } assert_eq!(pp_bg::<PlacesBackBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "F3 back");
        pp_tap(&mut app, GamepadButton::East); let open = app.world().resource::<PlacesPlate>().open; assert!(!open && pause_is_open(&app) && places_row_live(&mut app), "F3 east");
        app.update(); app.update(); assert!(pause_is_open(&app), "F3 stay");
        for _ in 0..4 { pp_tap(&mut app, GamepadButton::DPadUp); } pp_tap(&mut app, GamepadButton::South); let (off, on) = (TITLE_BTN_BG, crate::title_screen::TITLE_BTN_ACTIVE_BG); assert!(app.world().resource::<PlacesPlate>().open && pp_six(&mut app) == [on, off, off, off, off, off], "F3 reopen");
    }
    #[test] fn places_pad_nav_f4_start_steps_back() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_enter(&mut app); pp_tap(&mut app, GamepadButton::Start);
        let open = app.world().resource::<PlacesPlate>().open; assert!(!open && pause_is_open(&app), "F4");
    }
    #[test] fn places_pad_nav_f5_wrap() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_enter(&mut app);
        pp_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pp_bg::<PlacesBackBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "F5 up");
        pp_tap(&mut app, GamepadButton::DPadDown); assert_eq!(pp_bg::<PlacesSanctuaryBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "F5 down");
    }
    #[test] #[allow(deprecated)] fn places_pad_nav_f6_no_pad_leaves_fill() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); tap_escape(&mut app);
        let btn = app.world_mut().query_filtered::<Entity, With<PausePlacesBtn>>().iter(app.world()).next().unwrap();
        *app.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::Pressed; app.update(); *app.world_mut().get_mut::<Interaction>(btn).unwrap() = Interaction::None; app.update();
        let open = app.world().resource::<PlacesPlate>().open; assert!(open && pp_six(&mut app).iter().all(|c| *c == TITLE_BTN_BG), "F6");
        tap_escape(&mut app); let open = app.world().resource::<PlacesPlate>().open; assert!(!open && pause_is_open(&app), "F6 esc");
    }
    #[test] fn places_pad_nav_f7_gate() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_down(&mut app, GamepadButton::South);
        let use_ = pp_use(&app); assert!(use_ == (true, true) && pp_none(&mut app), "F7a"); pp_up(&mut app, GamepadButton::South);
        pp_tap(&mut app, GamepadButton::Start); for _ in 0..3 { pp_tap(&mut app, GamepadButton::DPadUp); } pp_down(&mut app, GamepadButton::South);
        let open = app.world().resource::<PlacesPlate>().open; assert!(!pause_is_open(&app) && !open && pp_none(&mut app), "F7b");
    }
    #[derive(Resource, Default)] struct PpTape(Vec<bool>);
    fn pp_rec(q: Query<Ref<BackgroundColor>, Or<(With<PlacesSanctuaryBtn>, With<PlacesHeartwoodBtn>, With<PlacesThresholdBtn>, With<PlacesDepthsBtn>, With<PlacesConfirmBtn>, With<PlacesBackBtn>)>>, mut t: ResMut<PpTape>) { t.0.extend(q.iter().map(|c| c.is_changed())); }
    #[test] fn places_pad_nav_f8_quiet() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_enter(&mut app);
        app.insert_resource(PpTape(Vec::new())).add_systems(Last, pp_rec); app.update(); app.update(); app.world_mut().resource_mut::<PpTape>().0.clear();
        app.update(); app.update(); app.update(); assert!(app.world().resource::<PpTape>().0.iter().all(|c| !*c), "F8");
    }
    #[test] fn difficulty_pad_1_d1_row_is_last_in_the_ring() {
        let mut app = yard_app(PlaceId::Sanctuary); app.insert_resource(AreaDifficulty::default()); pp_ready(&mut app); pp_enter(&mut app);
        assert_eq!(*app.world_mut().query_filtered::<&Visibility, With<DifficultyRow>>().single(app.world()).unwrap(), Visibility::Visible, "d1 row");
        let (off, on) = (TITLE_BTN_BG, crate::title_screen::TITLE_BTN_ACTIVE_BG);
        for _ in 0..6 { pp_tap(&mut app, GamepadButton::DPadDown); }
        assert!(pp_bg::<DifficultyRowBtn>(&mut app) == on && pp_six(&mut app) == [off; 6], "d1 last");
        pp_tap(&mut app, GamepadButton::DPadDown); assert_eq!(pp_bg::<PlacesSanctuaryBtn>(&mut app), on, "d1 wrap");
        pp_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pp_bg::<DifficultyRowBtn>(&mut app), on, "d1 up");
    }
    /// Sanctuary's gate refuses Steady, so the door place is Heartwood. The first South is still the Sanctuary button.
    #[test] #[allow(deprecated)] fn difficulty_pad_1_d2_south_cycles_the_door_tier() {
        use crate::difficulty::DifficultyTier::Steady;
        let mut app = yard_app(PlaceId::Heartwood); app.insert_resource(AreaDifficulty::default()); pp_ready(&mut app); pp_enter(&mut app);
        pp_down(&mut app, GamepadButton::South);
        assert_eq!(app.world().resource::<AreaDifficulty>().pending, [None; 3], "d2 sanctuary");
        pp_up(&mut app, GamepadButton::South);
        pp_tap(&mut app, GamepadButton::DPadDown); pp_down(&mut app, GamepadButton::South); pp_up(&mut app, GamepadButton::South);
        pp_tap(&mut app, GamepadButton::DPadUp); pp_tap(&mut app, GamepadButton::DPadUp);
        assert_eq!(pp_bg::<DifficultyRowBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "d2 row");
        pp_down(&mut app, GamepadButton::South);
        let (place, shown, pend, open) = {
            let plate = app.world().resource::<PlacesPlate>();
            let place = plate.selected.unwrap_or(app.world().resource::<HexTravelState>().current);
            let diff = app.world().resource::<AreaDifficulty>();
            (place, diff.shown(place), diff.pending[crate::difficulty::slot(place)], plate.open)
        };
        assert!(place == PlaceId::Heartwood && shown == Steady && pend == Some(Steady) && open && pp_use(&app) == (false, false), "d2 steady");
        pp_up(&mut app, GamepadButton::South); assert_eq!(pp_ix::<DifficultyRowBtn>(&mut app), Interaction::None, "d2 none");
    }
    #[test] fn difficulty_pad_1_d3_hidden_row_stays_out() {
        let mut app = yard_app(PlaceId::Sanctuary); pp_ready(&mut app); pp_enter(&mut app);
        assert_eq!(*app.world_mut().query_filtered::<&Visibility, With<DifficultyRow>>().single(app.world()).unwrap(), Visibility::Hidden, "d3 hidden");
        pp_tap(&mut app, GamepadButton::DPadUp); assert_eq!(pp_bg::<PlacesBackBtn>(&mut app), crate::title_screen::TITLE_BTN_ACTIVE_BG, "d3 back");
    }
    #[test] fn difficulty_pad_1_d4_nav_before_row() {
        use bevy::ecs::schedule::{IntoSystemSet, NodeId, Schedules};
        use bevy::ecs::system::{IntoSystem, System};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, HexTravelPlugin));
        let graph = app.world().resource::<Schedules>().get(Update).expect("Update").graph();
        let nav = graph.systems.iter().find_map(|(k, s, _)| (System::system_type(&**s) == IntoSystem::system_type_id(&places_pad_nav)).then_some(k)).expect("places_pad_nav");
        let row = graph.system_sets.get_key(IntoSystemSet::into_system_set(difficulty_row).intern());
        let dep = graph.dependency().graph();
        assert!(row.is_some_and(|set| dep.contains_edge(NodeId::System(nav), NodeId::Set(set))), "d4 before");
    }
    /// CARD SAVE-VERSION-9 — the pre-stamp pointer (no `"v"`) loads through the real named readers and boots
    /// Continue to its place; the next travel save stamps v1 and the old bytes stay as `.bak`.
    #[test]
    fn save_version_9_current_hex_named_v0_reads_and_save_stamps_v1() {
        let dir = std::env::temp_dir().join(format!("powrush-sv9-a-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let _hold = UserDirEnvHold::set(&dir);
        let (live, bak) = (dir.join(CURRENT_HEX_FILE), dir.join(format!("{CURRENT_HEX_FILE}.bak")));
        let v0 = "{\n  \"hex_id\": \"heartwood\"\n}";
        let raw: serde_json::Value = serde_json::from_str(v0).unwrap();
        raw.get("hex_id").expect("hex_id");
        assert!(raw.get("v").is_none(), "pre-stamp file is v0");
        std::fs::write(&live, v0).unwrap();
        assert_eq!(read_current_named(), Some(PlaceId::Heartwood));
        assert_eq!(HexTravelState::default().current, PlaceId::Heartwood);
        assert_eq!(boot_place(BootKind::Continue, true, read_current_named()), PlaceId::Heartwood);
        shared::hex_travel::write_current_named(PlaceId::Depths).unwrap();
        let stamped = |p: &std::path::Path| serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(p).unwrap()).unwrap();
        assert_eq!((stamped(&live)["v"].as_u64(), stamped(&live)["hex_id"].as_str().map(str::to_owned)), (Some(1), Some("depths".into())), "save stamps v1");
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), v0, ".bak keeps the v0 bytes");
        shared::hex_travel::write_current_named(PlaceId::Heartwood).unwrap();
        assert_eq!((read_current_named(), stamped(&live)["v"].as_u64()), (Some(PlaceId::Heartwood), Some(1)), "a v1 file is not newer: it is written over");
        std::fs::remove_file(&live).unwrap();
        assert_eq!(read_current_named(), Some(PlaceId::Depths), ".bak fallback reads");
    }

    /// CARD SAVE-VERSION-9 — a pointer stamped newer than this build reads as no pointer (Sanctuary on boot),
    /// and neither `write_current_named` nor a real travel writes over its live file or `.bak`.
    #[test]
    fn save_version_9_current_hex_named_newer_stamp_is_defaults_and_kept() {
        let dir = std::env::temp_dir().join(format!("powrush-sv9-b-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let _hold = UserDirEnvHold::set(&dir);
        let (live, bak) = (dir.join(CURRENT_HEX_FILE), dir.join(format!("{CURRENT_HEX_FILE}.bak")));
        let v0 = "{\n  \"hex_id\": \"heartwood\"\n}";
        let mut newer: serde_json::Value = serde_json::from_str(v0).unwrap();
        newer["v"] = 2.into();
        newer["future_key"] = "kept".into();
        let newer = serde_json::to_string_pretty(&newer).unwrap();
        for key in ["hex_id", "v", "future_key"] {
            serde_json::from_str::<serde_json::Value>(&newer).unwrap().get(key).expect(key);
        }
        std::fs::write(&live, &newer).unwrap();
        std::fs::write(&bak, v0).unwrap();
        assert_eq!(read_current_named(), None, "newer pointer is refused");
        assert_eq!(HexTravelState::default().current, PlaceId::Sanctuary);
        assert_eq!(boot_place(BootKind::Continue, true, read_current_named()), PlaceId::Sanctuary);
        assert!(shared::hex_travel::write_current_named(PlaceId::Depths).is_err(), "newer pointer is not written over");
        let landed = apply_travel_named(true, true, PlaceId::Sanctuary, PlaceId::Depths, &Default::default(), &Default::default());
        assert!(landed.is_ok(), "travel itself still lands");
        assert_eq!(std::fs::read_to_string(&live).unwrap(), newer, "live kept");
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), v0, ".bak kept");
    }

    /// HXW1 — `write_hex_logged` says whether the hex file was written: true after a write, false when the write failed
    /// (the failure is logged, not shown to the player).
    #[test]
    fn hxw1_write_hex_logged_reports_whether_it_wrote() {
        let tmp = std::env::temp_dir().join(format!("powrush-hxw1-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let file = shared::hex_travel::HexClimateFile::from_parts(
            PlaceId::Depths,
            shared::hex_travel::sanctuary_fresh_climate(),
            shared::hex_travel::sanctuary_fresh_standing(),
        );
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let wrote = write_hex_logged(&file);
            let on_disk = shared::hex_travel::read_hex_named(PlaceId::Depths).is_some();
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            (wrote, on_disk, write_hex_logged(&file))
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (wrote, on_disk, failed) = ran.unwrap();
        assert!(wrote && on_disk, "a good dir writes the hex file");
        assert!(!failed, "a dir that cannot be made means no write");
    }

    fn lt2_depths_file() -> shared::hex_travel::HexClimateFile {
        shared::hex_travel::HexClimateFile::from_parts(
            PlaceId::Depths,
            shared::hex_travel::sanctuary_fresh_climate(),
            shared::hex_travel::sanctuary_fresh_standing(),
        )
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `X2`). A failed hex write logs exactly one `powrush::travel` warning; a good one logs none.
    #[test]
    fn lt2_write_hex_logged_warns_once_on_failure_and_never_on_success() {
        let file = lt2_depths_file();
        crate::test_env::failure_logs_once("lt2-hex", "powrush::travel", true, false, || write_hex_logged(&file));
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `X4`). A newer-stamped hex file on disk is kept: `write_hex_logged` returns false and logs
    /// nothing; the file is untouched.
    #[test]
    fn lt2_write_hex_logged_on_a_kept_newer_file_logs_nothing() {
        let scratch = crate::test_env::UserDirScratch::new("lt2-hex-newer");
        scratch.good();
        let name = shared::hex_travel::hex_file_name(PlaceId::Depths);
        let newer = r#"{"standing":{"v":99}}"#;
        shared::user_persist::write_named(&name, newer).unwrap();
        let file = lt2_depths_file();
        let (kept, warns) = crate::test_env::warn_count("powrush::travel", || write_hex_logged(&file));
        assert_eq!((kept, warns), (false, 0), "kept newer is false and silent");
        assert_eq!(shared::user_persist::read_named(&name).unwrap(), newer, "the newer file was kept, not written over");
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `X5`). Leaving Depths through the Places plate runs the "Depths save-on-exit" write before the
    /// body moves. `apply_travel_named` then writes the same departure file itself, so the file on disk cannot tell the two apart;
    /// what only the save-on-exit write does is log. With a good dir the walk logs nothing and leaves a Depths file; with a dir
    /// that cannot be made it logs exactly one `powrush::travel` warning (the `apply_travel_named` writes are silent).
    #[test]
    fn lt2_leaving_depths_runs_the_save_on_exit_write_and_logs_its_failure() {
        let scratch = crate::test_env::UserDirScratch::new("lt2-depths-exit");
        let walk = |blocked: bool| {
            scratch.good();
            let mut app = yard_app(PlaceId::Depths);
            app.insert_resource(LivedHourBind::default());
            app.update();
            {
                let mut plate = app.world_mut().resource_mut::<PlacesPlate>();
                plate.open = true;
                select_dest(&mut plate, PlaceId::Depths, PlaceId::Sanctuary);
            }
            app.update();
            assert!(app.world().resource::<PlacesPlate>().confirm_pending);
            let mut confirm_q = app.world_mut().query_filtered::<Entity, With<PlacesConfirmBtn>>();
            let confirm = confirm_q.iter(app.world()).next().expect("confirm button");
            if blocked {
                scratch.blocked();
            }
            let ((), warns) = crate::test_env::warn_count("powrush::travel", || {
                *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::Pressed;
                app.update();
                *app.world_mut().get_mut::<Interaction>(confirm).unwrap() = Interaction::None;
                app.update();
            });
            (warns, app.world().resource::<HexTravelState>().current)
        };
        scratch.good();
        assert!(shared::hex_travel::read_hex_named(PlaceId::Depths).is_none(), "no Depths file before the walk");
        assert_eq!(walk(false), (0, PlaceId::Sanctuary), "a good walk out of Depths logs nothing");
        scratch.good();
        assert!(shared::hex_travel::read_hex_named(PlaceId::Depths).is_some(), "the walk left a Depths hex file");
        assert_eq!(walk(true), (1, PlaceId::Sanctuary), "a failed write on the way out logs exactly one warning, and the walk still completes");
    }

    /// CF1 — the Leave-this-hex comment sits directly above `leave_hex_line`, and `write_hex_logged` has its own one-line comment.
    #[test]
    fn cf1_leave_hex_comment_sits_on_its_fn() {
        let prod = crate::test_env::production_source(include_str!("hex_travel.rs"));
        assert!(prod.contains("/// Leave-this-hex confirm. Same door sentence, then the locked peak.\nfn leave_hex_line("), "comment above leave_hex_line");
        let helper = prod.find("fn write_hex_logged(").expect("helper");
        let above: Vec<&str> = prod[..helper].lines().rev().take_while(|l| l.starts_with("///")).collect();
        assert_eq!(above.len(), 1, "write_hex_logged has one doc line: {above:?}");
        assert!(!above[0].contains("Leave-this-hex"));
    }
}

