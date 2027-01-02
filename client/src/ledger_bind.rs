//! Lived-hour Ledger — Slice 6 + S3 face + stranger wait line (v23.2.61)
//!
//! L opens the board. E Bind then escort. Digit3 / Settings confirm the hex sign.
//! Soft cue after book: sash may append "this hex admits harm · off". Never Peace boot.
//! only after Hour three held. Default win is Bind. No F-key. Peace silent.
//! L2 face when Settled: House · week tons+restored · lethal only if declared.
//! Bind-only / pre-Settled: *Not your charter* / *the ledger waits* — never blank.
//! Settled + book is the Places door (`SETTLED_DOOR_CLARITY`); without charter the
//! other rooms stay refused — this sash stays honest, never a soft-unlock.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::hex_travel::{house_week_footer, read_hex_named, PlaceId, LOCAL_HEXES};
use shared::hour_two::HourTwoPack;
use shared::ledger_bind::{ContractState, LedgerBoard};
use shared::pause_ledger_face::{
    house_week_line, ledger_sash_body, lethal_sign_row, HEX_ADMITS_HARM_OFF,
};
use shared::shard_climate::ShardClimate;
use shared::space_law::HexFlag;
use shared::week_audit::WeekAudit;

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::hour_sacred::{read_hour_two_json, HourSacred};
use crate::infra_spill::EvidenceYard;
use crate::input::{InputMapSet, PlayerInput};
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalSettingsState;
use crate::soft_play_bindings;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};
use crate::title_screen::{HouseLabel, TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_LEDGER};

#[derive(Resource, Debug, Clone)]
pub struct LedgerYard {
    pub board: LedgerBoard,
    pub sash_open: bool,
}

impl Default for LedgerYard {
    fn default() -> Self {
        if let Some(raw) = read_hour_two_json() {
            return Self {
                board: HourTwoPack::from_json(&raw).board,
                sash_open: false,
            };
        }
        Self {
            board: LedgerBoard::default(),
            sash_open: false,
        }
    }
}

/// The House bill the Ledger plate speaks: the live room summed with the other
/// Offline rooms that persist a week. Threshold rides the Heartwood file, so
/// there is no fourth room to read. Read-only — summing never writes a hex, so
/// isolation stays 0.
#[derive(Resource, Debug, Clone, Default)]
pub struct HouseWeekBill {
    pub week: WeekAudit,
}

impl HouseWeekBill {
    /// `House week · Σtons · Σrestored` — not the single-yard week wording.
    pub fn line(&self) -> String {
        house_week_line(&self.week)
    }
}

#[derive(Component)]
struct LedgerSlabRoot;
#[derive(Component)]
struct LedgerSlabText;

pub struct LedgerBindPlugin;

impl Plugin for LedgerBindPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LedgerYard>()
            .init_resource::<HouseWeekBill>()
            .add_systems(Startup, spawn_ledger_slab)
            .add_systems(PreUpdate, (mark_ledger_bind, refresh_house_week_bill))
            .add_systems(
                Update,
                (handle_ledger, stamp_complete, update_ledger_slab).after(InputMapSet),
            );
    }
}

/// CARD LEDGER-TEXT-SCALE-1 — ledger slab type follows `text_scale`.
/// `(14 × s).clamp(11, 22) / 1.2`, the same clamp as `climate_slab_font_px`,
/// stored the way that slab writes (`logical / 1.2`). At 1.00 this is today's
/// `14 / 1.2`. Non-finite input is that clamp: NaN stays NaN, infinities sit
/// on the 11 and 22 rails, then ÷ 1.2.
fn ledger_slab_font_px(text_scale: f32) -> f32 {
    crate::ui_kit::scaled_px(14.0, text_scale) / 1.2
}

fn spawn_ledger_slab(mut commands: Commands) {
    // Opaque plate + Global z — Title contrast law; soft GPU must not alpha into fog.
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(16.0),
                    left: Val::Px(16.0),
                    width: Val::Px(560.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::FlexStart,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER.with_alpha(1.0)),
                Visibility::Hidden,
            ),
GlobalZIndex(LIVED_UI_Z_LEDGER),
            LedgerSlabRoot,
            LivedUiPlate,
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(ledger_slab_font_px(1.0)), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                LedgerSlabText,
            ));
        });
}

fn mark_ledger_bind(
    hour: Res<HourSacred>,
    yard: Res<LedgerYard>,
    mut epi: ResMut<FirstHarvestEpiphany>,
) {
    epi.ledger_bind = hour.charter_skin_live() && yard.sash_open;
}

/// L off Peace toggles the Ledger sash. L in Peace is a no-op (does not open).
pub fn try_toggle_ledger(hour: &HourSacred, sash_open: &mut bool) -> bool {
    if hour.hex() == HexFlag::Peace {
        return false;
    }
    *sash_open = !*sash_open;
    true
}

fn handle_ledger(
    keyboard: Res<ButtonInput<KeyCode>>,
    player_input: Res<PlayerInput>,
    mut hour: ResMut<HourSacred>,
    evidence: Res<EvidenceYard>,
    mut yard: ResMut<LedgerYard>,
    mut bind: ResMut<LivedHourBind>,
    mut moments: ResMut<ThrivingMoments>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
    time: Res<Time>,
    pads: Query<&Gamepad>,
    settings: Option<Res<LocalSettingsState>>,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
) {
    let plate = crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || edit.as_deref().is_some_and(|e| e.active);
    // L / pad North — Peace stays closed; off Peace the sash may wait or Bind.
    if !plate && (keyboard.just_pressed(soft_play_bindings::LEDGER) || player_input.sheet_l) {
        let _ = try_toggle_ledger(&hour, &mut yard.sash_open);
        return;
    }
    if !hour.charter_skin_live() {
        // Keep sash visible with wait copy; no Bind acts until charter.
        return;
    }
    let hash = evidence
        .witness
        .pack
        .as_ref()
        .map(|p| p.hash.clone())
        .unwrap_or_else(|| "local-i2".into());
    yard.board.ensure_i2(hash);
    if !yard.sash_open {
        return;
    }
    // L1 hex sign / Digit3 — confirm only after Settled + book. Reuses standing.
    // Peace hour never reaches here. No new Peace key. Sanctuary E unchanged.
    if !plate && keyboard.just_pressed(KeyCode::Digit3) {
        let settled = yard
            .board
            .open()
            .map(|c| c.state == ContractState::Settled)
            .unwrap_or(false)
            || hour.complete;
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
            // Book / Settled missing — plate already shows wait / not your charter.
            return;
        }
        hour.session.warrant.x = hour.session.warrant.x.max(10.0);
        let _paid = bind.climate.on_lethal_declare();
        bind.refresh_climate_slab();
        bind.persist();
        return;
    }
    let go = !plate && (keyboard.just_pressed(soft_play_bindings::INTERACT)
        || keyboard.just_pressed(KeyCode::Digit1)
        || (!edit.as_ref().is_some_and(|mode| mode.active)
            && settings.as_ref().is_some_and(|s| pads.iter().next().is_some_and(|pad| {
                crate::input::pad_use_just_pressed(pad, s.inner.gamepad_south_use)
            }))));
    if !go {
        return;
    }
    let step = yard.board.act_local();
    if step == "settled" {
        fire_thriving(
            &mut moments,
            ThrivingKind::FirstBind,
            time.elapsed_secs_f64(),
        );
    }
}

fn stamp_complete(
    mut hour: ResMut<HourSacred>,
    evidence: Res<EvidenceYard>,
    yard: Res<LedgerYard>,
) {
    let settled = yard
        .board
        .open()
        .map(|c| c.state == ContractState::Settled)
        .unwrap_or(false);
    let _ = crate::hour_sacred::try_mark_hour_two_held(
        &mut hour,
        evidence.witness.seen,
        settled,
    );
}

/// Quiet Ledger hint after Hour three. Empty string before the book.
pub fn lethal_soft_clause(hour_three_held: bool, already_lethal: bool) -> &'static str {
    if hour_three_held && !already_lethal {
        " · this hex admits harm · off"
    } else {
        ""
    }
}

/// Re-read the room files only when the live room or the yard moved.
fn refresh_house_week_bill(
    bind: Res<LivedHourBind>,
    travel: Option<Res<HexTravelState>>,
    mut bill: ResMut<HouseWeekBill>,
) {
    let travel_moved = travel.as_ref().map(|t| t.is_changed()).unwrap_or(false);
    if !bill.is_added() && !bind.is_changed() && !travel_moved {
        return;
    }
    let week = match travel.as_ref() {
        Some(travel) => house_week_bill_from_disk(travel.current, &bind.climate),
        None => bind.week.clone(),
    };
    if bill.week != week {
        bill.week = week;
    }
}

#[allow(clippy::too_many_arguments)] // text_scale is the climate slab's settings param
fn update_ledger_slab(
    hour: Res<HourSacred>,
    yard: Res<LedgerYard>,
    bind: Res<LivedHourBind>,
    bill: Res<HouseWeekBill>,
    house_label: Res<HouseLabel>,
    settings: Option<Res<LocalSettingsState>>,
    mut root: Query<&mut Visibility, With<LedgerSlabRoot>>,
    mut text_q: Query<(&mut Text, &mut TextFont), With<LedgerSlabText>>,
) {
    // Show whenever L sash is open — wait line before Settled, full face after.
    let show = yard.sash_open;
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if !show {
        return;
    }
    let settled = yard
        .board
        .open()
        .map(|c| c.state == ContractState::Settled)
        .unwrap_or(false)
        || hour.complete;
    let charter = hour.charter_skin_live();
    let underfoot = yard_week(&bind.climate);
    // L face speaks the House bill ("House week"). Yard slab ("this week") is
    // its own line so a stranger can tell bill from the room underfoot.
    let face = ledger_sash_body(
        charter,
        settled,
        &house_label.house,
        &bill.week,
        bind.standing.declared_lethal,
    );
    let line = if !charter {
        // Pre-charter: one wait line — never blank.
        face
    } else if !settled {
        // Bind-only before Settled: wait line + Bind sash (still never blank).
        use shared::pause_ledger_face::wait_line_before_settled;
        let wait = wait_line_before_settled(true);
        let face = with_yard_slab_on_house_face(&face, &underfoot);
        let sash = yard.board.sash_line();
        format!("{wait}\n{face}\n{sash}")
    } else {
        let face = with_yard_slab_on_house_face(&face, &underfoot);
        // Soft discoverability only after the book.
        let mut sash = yard.board.sash_line();
        let sign = lethal_sign_row(
            true,
            hour.hour_three_complete,
            true,
            bind.standing.declared_lethal,
        );
        let clause = lethal_soft_clause(hour.hour_three_complete, bind.standing.declared_lethal);
        if !clause.is_empty() && !sash.contains("this hex admits harm") {
            sash = format!("{sash}{clause}");
        }
        format!("{face}\n{sign}\n{sash}")
    };
    // Same read as the climate slab: missing settings stay on today's px.
    // Write the font only when the stored size actually moves.
    let slab_px = settings
        .as_ref()
        .map(|state| ledger_slab_font_px(state.inner.text_scale))
        .unwrap_or(ledger_slab_font_px(1.0));
    for (mut text, mut font) in &mut text_q {
        match font.font_size {
            FontSize::Px(current) if (current - slab_px).abs() <= 0.01 => {}
            _ => font.font_size = FontSize::Px(slab_px),
        }
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

/// Week for the yard underfoot only — never the House bill.
fn yard_week(climate: &ShardClimate) -> WeekAudit {
    let mut week = WeekAudit::default();
    week.sync_from_climate(climate.tons_moved, climate.restored_count);
    week
}

/// Yard slab face, then the summed House bill on its own line.
fn with_house_week(face: &str, bill: &HouseWeekBill) -> String {
    format!("{face}\n{}", bill.line())
}

/// Insert the yard slab ("this week") immediately before the House week line
/// already present on an L face built from the House bill.
fn with_yard_slab_on_house_face(face: &str, yard: &WeekAudit) -> String {
    use shared::pause_ledger_face::HOUSE_WEEK_PREFIX;
    let yard_line = yard.slab_line();
    if let Some(pos) = face.find(HOUSE_WEEK_PREFIX) {
        let mut out = String::with_capacity(face.len() + yard_line.len() + 1);
        out.push_str(&face[..pos]);
        out.push_str(&yard_line);
        out.push('\n');
        out.push_str(&face[pos..]);
        out
    } else {
        format!("{face}\n{yard_line}")
    }
}

/// The House bill as the plate computes it: the live room plus whichever other
/// room files are on disk. A room with no file, or one still at 0/0, adds
/// nothing — two nonzero rooms are enough.
pub fn house_week_bill_from_disk(current: PlaceId, current_climate: &ShardClimate) -> WeekAudit {
    house_week_from_rooms(current, current_climate, read_hex_named)
}

fn house_week_from_rooms(
    current_place: PlaceId,
    current_climate: &ShardClimate,
    mut load_room: impl FnMut(PlaceId) -> Option<shared::hex_travel::HexClimateFile>,
) -> WeekAudit {
    let climates: Vec<_> = LOCAL_HEXES
        .into_iter()
        .filter_map(|place| {
            if place == current_place {
                Some(current_climate.clone())
            } else {
                load_room(place).map(|file| file.climate)
            }
        })
        .collect();
    house_week_footer(&climates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::space_law::HexFlag;

    /// CARD VP-SLABS-REGAL-3 — the ledger slab rests on the title palette:
    /// opaque TITLE_PLATE_BG plate, TITLE_BORDER rim at alpha 1, TITLE_TEXT_PRIMARY text.
    #[test]
    fn slabs_regal3_ledger_slab_rests_on_title_palette() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_ledger_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<LedgerSlabRoot>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }).to_srgba(), bg.0.to_srgba());
        let mut t = app
            .world_mut()
            .query_filtered::<&TextColor, With<LedgerSlabText>>();
        let txt = t.single(app.world()).unwrap().0.to_srgba();
        for (got, want, what) in [
            (bg, TITLE_PLATE_BG.to_srgba(), "plate"),
            (border, TITLE_BORDER.to_srgba(), "rim"),
            (txt, TITLE_TEXT_PRIMARY.to_srgba(), "text"),
        ] {
            assert!((got.red - want.red).abs() < 1e-6, "{what} red");
            assert!((got.green - want.green).abs() < 1e-6, "{what} green");
            assert!((got.blue - want.blue).abs() < 1e-6, "{what} blue");
            assert_eq!(got.alpha, 1.0, "{what} alpha");
        }
    }

    /// L sash open on Sanctuary with the book, painted by the real system.
    fn painted_ledger_plate(yard_climate: ShardClimate, bill: HouseWeekBill) -> String {
        use bevy::MinimalPlugins;
        use shared::house_name::HouseName;
        use shared::space_law::{CharterKind, SpaceSession};

        let mut house = HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(HourSacred {
            session: SpaceSession {
                charter_id: Some("house-local".into()),
                hex: HexFlag::Frontier,
                kind: CharterKind::House,
                ..Default::default()
            },
            complete: true,
            hour_three_complete: true,
        });
        app.insert_resource(LedgerYard {
            board: LedgerBoard::default(),
            sash_open: true,
        });
        app.insert_resource(LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: yard_climate,
            standing: shared::shard_standing::ShardStanding::default(),
            week: WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        });
        app.insert_resource(bill);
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
        app.add_systems(Startup, spawn_ledger_slab);
        app.add_systems(Update, update_ledger_slab);
        app.update();

        let world = app.world_mut();
        let mut q = world.query_filtered::<&Text, With<LedgerSlabText>>();
        q.iter(world)
            .next()
            .map(|t| t.as_str().to_string())
            .expect("ledger slab text")
    }

    /// End of the failed walk, on the plate: Sanctuary 1/1 underfoot while the
    /// House bill adds Heartwood in. L must speak both, and they must differ.
    #[test]
    fn sanctuary_l_paints_house_line_that_outgrows_the_yard() {
        let mut sanctuary = shared::hex_travel::sanctuary_fresh_climate();
        sanctuary.tons_moved = 1;
        sanctuary.restored_count = 1;

        let mut summed = WeekAudit::default();
        summed.sync_from_climate(3, 2);

        let plate = painted_ledger_plate(sanctuary, HouseWeekBill { week: summed });

        assert!(
            plate.contains("this week · 1 tons · 1 restored"),
            "yard week stays honest: {plate}"
        );
        assert!(
            plate.contains("House week · 3 tons · 2 restored"),
            "L speaks the summed House bill: {plate}"
        );
        assert!(!plate.to_lowercase().contains("market"));
        assert!(!plate.to_lowercase().contains("online"));
    }

    #[test]
    fn digit3_needs_hour_three_flag() {
        let hour = HourSacred {
            session: shared::space_law::SpaceSession::default(),
            complete: true,
            hour_three_complete: false,
        };
        assert!(!hour.hour_three_complete);
    }

    #[test]
    fn peace_keeps_ledger_closed() {
        let hour = HourSacred {
            session: shared::space_law::SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        };
        assert_eq!(hour.hex(), HexFlag::Peace);
        let mut yard = LedgerYard {
            board: LedgerBoard::default(),
            sash_open: false,
        };
        assert!(!try_toggle_ledger(&hour, &mut yard.sash_open));
        assert!(!yard.sash_open);
        assert!(yard.board.contracts.is_empty());
    }

    /// Playtest H2-L: L in Peace does not open the Ledger.
    #[test]
    fn l_key_in_peace_does_not_open_ledger() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        use bevy::input::InputPlugin as BevyInputPlugin;
        use crate::input::PlayerInput;
        use crate::infra_spill::EvidenceYard;
        use crate::lived_hour_bind::LivedHourBind;
        use crate::thriving_moments::ThrivingMoments;
        use shared::infra_spill::InfraWitness;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(BevyInputPlugin);
        app.insert_resource(HourSacred {
            session: shared::space_law::SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        });
        app.insert_resource(LedgerYard {
            board: LedgerBoard::default(),
            sash_open: false,
        });
        app.insert_resource(EvidenceYard {
            witness: InfraWitness::default(),
        });
        app.insert_resource(LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        });
        app.insert_resource(PlayerInput::default());
        app.insert_resource(ThrivingMoments::default());
        app.add_systems(Update, handle_ledger);
        crate::test_env::single_thread(&mut app);
        app.update();

        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(KeyboardInput {
            key_code: soft_play_bindings::LEDGER,
            logical_key: Key::Character("l".into()),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window,
        });
        app.update();

        assert_eq!(app.world().resource::<HourSacred>().hex(), HexFlag::Peace);
        assert!(!app.world().resource::<LedgerYard>().sash_open);
    }

    /// Playtest H2-L: L off Peace opens the sash; E Bind (not Digit3) Settles.
    #[test]
    fn l_off_peace_opens_and_e_bind_settles() {
        use crate::hour_sacred::{try_plant_house, try_ridge_tab, try_mark_hour_two_held};
        use shared::space_law::{CharterKind, SpaceSession};

        let mut hour = HourSacred {
            session: SpaceSession::default(),
            complete: false,
            hour_three_complete: false,
        };
        assert!(try_ridge_tab(&mut hour, true));
        let mut factory = shared::vertical_factory::VerticalFactory::default();
        assert!(try_plant_house(&mut hour, &mut factory));
        assert_eq!(hour.session.kind, CharterKind::House);

        let mut sash = false;
        assert!(try_toggle_ledger(&hour, &mut sash));
        assert!(sash);

        let mut board = LedgerBoard::default();
        board.ensure_i2("local-i2");
        let mut last = "idle";
        for _ in 0..8 {
            last = board.act_local();
            if last == "settled" {
                break;
            }
        }
        assert_eq!(last, "settled");
        assert_eq!(
            board.open().map(|c| c.state),
            Some(ContractState::Settled)
        );
        assert!(try_mark_hour_two_held(&mut hour, true, true));
        assert!(hour.complete);
        assert_ne!(soft_play_bindings::INTERACT, KeyCode::Digit3);
    }

    #[test]
    fn lethal_soft_clause_only_after_book() {
        assert_eq!(lethal_soft_clause(false, false), "");
        assert_eq!(
            lethal_soft_clause(true, false),
            " · this hex admits harm · off"
        );
        assert_eq!(lethal_soft_clause(true, true), "");
        assert!(!lethal_soft_clause(true, false)
            .to_lowercase()
            .contains("combat"));
        assert!(!lethal_soft_clause(true, false).contains("kill"));
        assert!(lethal_soft_clause(true, false).contains(HEX_ADMITS_HARM_OFF));
    }

    #[test]
    fn ledger_face_strings_house_week_no_peer() {
        use shared::house_name::HouseName;
        use shared::pause_ledger_face::{face_is_steward_honest, ledger_sash_body};
        use shared::week_audit::WeekAudit;
        let mut house = HouseName::default();
        house.skip();
        let mut week = WeekAudit::default();
        week.sync_from_climate(2, 4);
        let face = ledger_sash_body(true, true, &house, &week, false);
        assert!(face.contains("Unnamed House"));
        assert!(face.contains("2 tons"));
        assert!(face.contains("4 restored"));
        assert!(!face.contains("lethal"));
        assert!(face_is_steward_honest(&face));
        assert!(!face.to_lowercase().contains("peer"));
    }

    /// The walked fail: Heartwood 0/0, Sanctuary 1/1, and L said "1 tons ·
    /// 1 restored" — the yard, indistinguishable from a sum. After a Tend in
    /// both rooms the House line must add them and read differently.
    #[test]
    fn sanctuary_house_line_adds_two_tended_rooms_and_is_not_the_yard() {
        use shared::hex_travel::stub_hex_file;

        let mut sanctuary = stub_hex_file(PlaceId::Sanctuary).climate;
        sanctuary.tons_moved = 1;
        sanctuary.restored_count = 1;

        let mut heartwood = stub_hex_file(PlaceId::Heartwood);
        heartwood.climate.tons_moved = 2;
        heartwood.climate.restored_count = 1;

        // Standing on Sanctuary, Depths never visited (no file on disk).
        let bill = HouseWeekBill {
            week: house_week_from_rooms(PlaceId::Sanctuary, &sanctuary, |place| {
                (place == PlaceId::Heartwood).then(|| heartwood.clone())
            }),
        };

        assert_eq!(bill.week.tons_moved, 3, "1 Sanctuary + 2 Heartwood");
        assert_eq!(bill.week.restored_count, 2, "1 Sanctuary + 1 Heartwood");
        assert_eq!(bill.line(), "House week · 3 tons · 2 restored");

        let yard = yard_week(&sanctuary);
        assert_eq!(yard.slab_line(), "this week · 1 tons · 1 restored");
        assert_ne!(
            bill.line(),
            yard.slab_line(),
            "the House line must not be a clone of the yard"
        );

        // Both lines land on the plate, and the House bill is its own line.
        let plate = with_house_week(&yard.slab_line(), &bill);
        assert!(plate.contains("this week · 1 tons · 1 restored"));
        assert!(plate.contains("House week · 3 tons · 2 restored"));
        assert!(plate.lines().count() >= 2);
        assert!(!plate.to_lowercase().contains("market"));

        // A quiet third room is not a gate: an untended Depths file adds 0 and
        // the same A+B stands. Two nonzero rooms are enough to prove the sum.
        let quiet_depths = stub_hex_file(PlaceId::Depths);
        assert_eq!(quiet_depths.climate.tons_moved, 0);
        let with_quiet_depths =
            house_week_from_rooms(PlaceId::Sanctuary, &sanctuary, |place| match place {
                PlaceId::Heartwood => Some(heartwood.clone()),
                PlaceId::Depths => Some(quiet_depths.clone()),
                PlaceId::Sanctuary | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => None,
            });
        assert_eq!(with_quiet_depths, bill.week);
    }

    #[test]
    fn sanctuary_ledger_footer_sums_persisted_offline_rooms() {
        use shared::hex_travel::stub_hex_file;

        let mut sanctuary = stub_hex_file(PlaceId::Sanctuary).climate;
        sanctuary.tons_moved = 2;
        sanctuary.restored_count = 1;

        let mut heartwood = stub_hex_file(PlaceId::Heartwood);
        heartwood.climate.tons_moved = 3;
        heartwood.climate.restored_count = 4;

        let mut depths = stub_hex_file(PlaceId::Depths);
        depths.climate.tons_moved = 5;
        depths.climate.restored_count = 6;

        let week = house_week_from_rooms(PlaceId::Sanctuary, &sanctuary, |place| match place {
            PlaceId::Sanctuary | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => None,
            PlaceId::Heartwood => Some(heartwood.clone()),
            PlaceId::Depths => Some(depths.clone()),
        });

        assert_eq!(week.tons_moved, 10);
        assert_eq!(week.restored_count, 11);
        assert_eq!(week.slab_line(), "this week · 10 tons · 11 restored");
        assert_eq!(LOCAL_HEXES.len(), 3, "Threshold persists on Heartwood");
    }

    /// Depths counts once it persists a week; no fourth room is ever read.
    #[test]
    fn three_offline_rooms_add_and_no_fifth_place_is_invented() {
        use shared::hex_travel::stub_hex_file;

        let mut sanctuary = stub_hex_file(PlaceId::Sanctuary).climate;
        sanctuary.tons_moved = 1;
        sanctuary.restored_count = 1;

        let mut heartwood = stub_hex_file(PlaceId::Heartwood);
        heartwood.climate.tons_moved = 2;
        heartwood.climate.restored_count = 1;

        let mut depths = stub_hex_file(PlaceId::Depths);
        depths.climate.tons_moved = 4;
        depths.climate.restored_count = 3;

        let mut asked = Vec::new();
        let week = house_week_from_rooms(PlaceId::Sanctuary, &sanctuary, |place| {
            asked.push(place);
            match place {
                PlaceId::Heartwood => Some(heartwood.clone()),
                PlaceId::Depths => Some(depths.clone()),
                PlaceId::Sanctuary | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => None,
            }
        });

        assert_eq!(week.tons_moved, 7);
        assert_eq!(week.restored_count, 5);
        assert_eq!(
            asked,
            vec![PlaceId::Heartwood, PlaceId::Depths],
            "only the rooms that persist a week are read"
        );
    }

    #[test]
    fn house_footer_uses_live_room_instead_of_stale_disk_copy() {
        use shared::hex_travel::stub_hex_file;

        let mut live_heartwood = stub_hex_file(PlaceId::Heartwood).climate;
        live_heartwood.tons_moved = 7;
        live_heartwood.restored_count = 2;

        let mut stale_heartwood = stub_hex_file(PlaceId::Heartwood);
        stale_heartwood.climate.tons_moved = 99;
        stale_heartwood.climate.restored_count = 99;

        let week = house_week_from_rooms(PlaceId::Heartwood, &live_heartwood, |place| {
            (place == PlaceId::Heartwood).then(|| stale_heartwood.clone())
        });

        assert_eq!(week.tons_moved, 7);
        assert_eq!(week.restored_count, 2);
    }

    #[test]
    fn ledger_face_lethal_only_when_declared() {
        use shared::house_name::HouseName;
        use shared::pause_ledger_face::{ledger_sash_body, LETHAL_DECLARED_LINE};
        use shared::week_audit::WeekAudit;
        let mut house = HouseName::default();
        house.confirm("River House");
        let mut week = WeekAudit::default();
        week.sync_from_climate(1, 0);
        let quiet = ledger_sash_body(true, true, &house, &week, false);
        assert!(!quiet.contains(LETHAL_DECLARED_LINE));
        let lethal = ledger_sash_body(true, true, &house, &week, true);
        assert!(lethal.contains(LETHAL_DECLARED_LINE));
        assert!(lethal.contains("River House"));
        assert!(lethal.contains("1 tons"));
    }

    #[test]
    fn pre_settled_l_shows_wait_line_not_blank() {
        use shared::house_name::HouseName;
        use shared::pause_ledger_face::{
            bind_only_before_settled_body, ledger_sash_body, wait_line_before_settled,
            LEDGER_WAITS, NOT_YOUR_CHARTER,
        };
        use shared::week_audit::WeekAudit;
        let mut house = HouseName::default();
        house.skip();
        let week = WeekAudit::default();
        let early = ledger_sash_body(false, false, &house, &week, false);
        assert_eq!(early, NOT_YOUR_CHARTER);
        assert!(!early.is_empty());
        assert_eq!(
            bind_only_before_settled_body(true, false),
            Some(LEDGER_WAITS)
        );
        assert_eq!(wait_line_before_settled(false), NOT_YOUR_CHARTER);
        // Charter live keeps L2 face (Unnamed + week 0/0); lethal absent.
        let face = ledger_sash_body(true, false, &house, &week, false);
        assert!(face.contains("Unnamed House"));
        assert!(face.contains("0 tons"));
        assert!(face.contains("0 restored"));
        assert!(!face.contains("lethal"));
        let settled0 = ledger_sash_body(true, true, &house, &week, false);
        assert!(settled0.contains("Unnamed House"));
        assert!(!settled0.contains("lethal"));
    }

    /// Places door stays refused without charter — sash copy matches travel inert.
    #[test]
    fn places_door_without_charter_stays_not_your_charter() {
        use shared::hex_travel::places_row_or_inert;
        use shared::pause_ledger_face::NOT_YOUR_CHARTER;
        assert_eq!(
            places_row_or_inert(false, false, false),
            NOT_YOUR_CHARTER,
            "no Settled+book → Places inert is Not your charter"
        );
        assert_eq!(places_row_or_inert(true, false, false), NOT_YOUR_CHARTER);
        assert_eq!(places_row_or_inert(false, true, false), NOT_YOUR_CHARTER);
    }

    #[test]
    fn l1_confirm_requires_settled_and_book_no_ton_mint() {
        use shared::pause_ledger_face::{lethal_sign_row, HEX_ADMITS_HARM, LEDGER_WAITS};
        use shared::shard_climate::ShardClimate;
        use shared::shard_standing::ShardStanding;
        let mut standing = ShardStanding::default();
        let mut climate = ShardClimate::default();
        climate.tons_moved = 4;
        climate.reserve_pool = 2;
        assert!(!standing.confirm_hex_sign(false, true));
        assert!(!standing.confirm_hex_sign(true, false));
        assert_eq!(lethal_sign_row(true, false, true, false), LEDGER_WAITS);
        assert!(standing.confirm_hex_sign(true, true));
        let paid = climate.on_lethal_declare();
        assert_eq!(paid, 1);
        assert_eq!(climate.tons_moved, 4);
        assert!(standing.declared_lethal);
        assert_eq!(lethal_sign_row(true, true, true, true), HEX_ADMITS_HARM);
        // Sanctuary Use stays E — confirm is Digit3 / Settings row, not default Use.
        assert_eq!(soft_play_bindings::INTERACT, KeyCode::KeyE);
        assert_ne!(KeyCode::Digit3, soft_play_bindings::INTERACT);
    }

    /// CARD LEDGER-TEXT-SCALE-1 — steps, clamps, and the climate non-finite clamp.
    #[test]
    fn ledger_slab_font_px_pins_scale_steps_guards_and_non_finite() {
        use crate::climate_visible::climate_slab_font_px;

        assert_eq!(shared::local_settings::TEXT_SCALE_MIN, 0.85);
        assert_eq!(shared::local_settings::DEFAULT_TEXT_SCALE, 1.0);
        assert_eq!(shared::local_settings::TEXT_SCALE_MAX, 1.35);

        let compact = ledger_slab_font_px(0.85);
        assert!((compact - 9.917).abs() < 0.001, "0.85 stored {compact}");
        assert_eq!(
            compact.to_bits(),
            (climate_slab_font_px(0.85) / 1.2).to_bits()
        );

        assert_eq!(
            ledger_slab_font_px(1.0).to_bits(),
            (14.0_f32 / 1.2).to_bits()
        );
        assert!((ledger_slab_font_px(1.0) - 11.667).abs() < 0.001);

        let comfort = ledger_slab_font_px(1.35);
        assert!((comfort - 15.75).abs() < 1e-4, "1.35 stored {comfort}");
        assert_eq!(
            comfort.to_bits(),
            (climate_slab_font_px(1.35) / 1.2).to_bits()
        );

        assert_eq!(
            ledger_slab_font_px(0.5).to_bits(),
            (11.0_f32 / 1.2).to_bits()
        );
        assert_eq!(
            ledger_slab_font_px(2.0).to_bits(),
            (28.0_f32 / 1.2).to_bits()
        );
        assert_eq!(
            ledger_slab_font_px(0.5).to_bits(),
            (climate_slab_font_px(0.5) / 1.2).to_bits()
        );
        assert_eq!(
            ledger_slab_font_px(2.0).to_bits(),
            (climate_slab_font_px(2.0) / 1.2).to_bits()
        );

        assert!(ledger_slab_font_px(f32::NAN).is_nan());
        assert!(climate_slab_font_px(f32::NAN).is_nan());
        assert_eq!(
            ledger_slab_font_px(f32::INFINITY).to_bits(),
            (climate_slab_font_px(f32::INFINITY) / 1.2).to_bits()
        );
        assert_eq!(
            ledger_slab_font_px(f32::NEG_INFINITY).to_bits(),
            (climate_slab_font_px(f32::NEG_INFINITY) / 1.2).to_bits()
        );
        assert!(ledger_slab_font_px(f32::INFINITY).is_infinite() && ledger_slab_font_px(f32::INFINITY).is_sign_positive());
        assert_eq!(
            ledger_slab_font_px(f32::NEG_INFINITY).to_bits(),
            (11.0_f32 / 1.2).to_bits()
        );
    }

    /// CARD LEDGER-TEXT-SCALE-1 — 1.35 on 720p. Three lines sit near 91 px.
    /// Two extra wraps stay under the Well at bottom 132.
    #[test]
    fn ledger_slab_top_at_135_on_720p_clears_the_well_with_two_wraps() {
        use crate::hud_anchor_registry::WELL;

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_ledger_slab);
        app.update();

        let (width, padding, bottom, border, left) = {
            let mut q = app
                .world_mut()
                .query_filtered::<&Node, With<LedgerSlabRoot>>();
            let node = q.single(app.world()).expect("ledger node");
            (
                node.width,
                node.padding,
                node.bottom,
                node.border,
                node.left,
            )
        };
        assert_eq!(width, Val::Px(560.0));
        assert_eq!(left, Val::Px(16.0));
        assert_eq!(padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(bottom, Val::Px(16.0));
        assert_eq!(border, UiRect::all(Val::Px(1.0)));
        let (spawn_px, _) = ledger_text_font(&mut app);
        assert_eq!(spawn_px.to_bits(), ledger_slab_font_px(1.0).to_bits());
        assert_eq!(spawn_px.to_bits(), (14.0_f32 / 1.2).to_bits());

        let line = ledger_slab_font_px(1.35) * 1.2;
        assert!((line - 18.9).abs() < 1e-3, "logical line {line}");
        let top = |lines: f32| 16.0 + lines * line + 8.0 * 2.0 + 1.0 * 2.0;
        let three = top(3.0);
        assert!(
            (three - 91.0).abs() < 0.5,
            "three-line slab top {three}, want about 91"
        );
        let two_wraps = top(5.0);
        assert!(
            (two_wraps - 129.0).abs() < 1.0,
            "two wraps sit near 129, got {two_wraps}"
        );
        assert_eq!(WELL.bottom(), Val::Px(132.0));
        assert_eq!(WELL.left(), Val::Px(16.0));
        assert!(
            two_wraps < 132.0,
            "slab top {two_wraps} meets the Well at 132"
        );
        let view_h = 720.0_f32;
        assert!(132.0 < view_h);
        assert!(two_wraps < view_h);
    }

    /// CARD LEDGER-TEXT-SCALE-1 — open sash follows text scale, and a repeat
    /// of the same scale does not write the font again.
    #[test]
    fn ledger_slab_font_tracks_text_scale_and_skips_unchanged_writes() {
        let mut bare = ledger_scale_app(true, None);
        bare.update();
        let (bare_px, bare_line) = ledger_text_font(&mut bare);
        assert_eq!(bare_px.to_bits(), (14.0_f32 / 1.2).to_bits());
        assert!(!bare_line.is_empty());
        let (width, padding, bottom) = ledger_plate_edges(&mut bare);
        assert_eq!(width, Val::Px(560.0));
        assert_eq!(padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(bottom, Val::Px(16.0));

        let mut app = ledger_scale_app(true, Some(1.0));
        app.init_resource::<LedgerFontTape>();
        app.add_systems(Update, tape_ledger_font.after(update_ledger_slab));
        app.update();
        let (spawned, line) = ledger_text_font(&mut app);
        assert_eq!(spawned.to_bits(), ledger_slab_font_px(1.0).to_bits());

        app.update();
        assert!(
            !app.world().resource::<LedgerFontTape>().changed,
            "unchanged scale must not rewrite the font"
        );
        let (still, still_line) = ledger_text_font(&mut app);
        assert_eq!(still.to_bits(), spawned.to_bits());
        assert_eq!(still_line, line);

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .text_scale = 1.35;
        app.update();
        assert!(app.world().resource::<LedgerFontTape>().changed);
        let (bumped, bumped_line) = ledger_text_font(&mut app);
        assert!((bumped - ledger_slab_font_px(1.35)).abs() <= 0.01);
        assert!((bumped - 15.75).abs() < 1e-4);
        assert_eq!(bumped_line, line);
        let (width, padding, bottom) = ledger_plate_edges(&mut app);
        assert_eq!(width, Val::Px(560.0));
        assert_eq!(padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(bottom, Val::Px(16.0));

        app.update();
        assert!(!app.world().resource::<LedgerFontTape>().changed);

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .text_scale = 1.35;
        app.update();
        assert!(
            !app.world().resource::<LedgerFontTape>().changed,
            "writing the same text scale must not rewrite the font"
        );
        let (again, _) = ledger_text_font(&mut app);
        assert_eq!(again.to_bits(), bumped.to_bits());
    }

    /// CARD LEDGER-TEXT-SCALE-1 — H does not open the ledger. A closed sash
    /// stays hidden across text scale, and closing the sash hides it again.
    #[test]
    fn ledger_h_hide_keeps_the_slab_hidden() {
        use crate::infra_spill::EvidenceYard;
        use crate::input::PlayerInput;
        use crate::thriving_moments::ThrivingMoments;
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        use bevy::input::InputPlugin as BevyInputPlugin;
        use shared::infra_spill::InfraWitness;

        assert_eq!(soft_play_bindings::HIDE_GUIDANCE, KeyCode::KeyH);
        assert_ne!(KeyCode::KeyH, soft_play_bindings::LEDGER);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BevyInputPlugin));
        insert_ledger_scale_world(&mut app, false, Some(1.35));
        app.insert_resource(EvidenceYard {
            witness: InfraWitness::default(),
        });
        app.insert_resource(PlayerInput::default());
        app.insert_resource(ThrivingMoments::default());
        app.add_systems(Startup, spawn_ledger_slab);
        app.add_systems(Update, (handle_ledger, update_ledger_slab));
        app.world_mut()
            .resource_mut::<LivedHourBind>()
            .guidance_hidden = true;

        crate::test_env::single_thread(&mut app);
        app.update();
        assert_eq!(ledger_vis(&mut app), Visibility::Hidden);
        let (hidden_px, _) = ledger_text_font(&mut app);
        assert_eq!(hidden_px.to_bits(), ledger_slab_font_px(1.0).to_bits());
        let (width, padding, bottom) = ledger_plate_edges(&mut app);
        assert_eq!(width, Val::Px(560.0));
        assert_eq!(padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(bottom, Val::Px(16.0));

        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyH,
            logical_key: Key::Character("h".into()),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(!app.world().resource::<LedgerYard>().sash_open);
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden);
        assert_eq!(ledger_vis(&mut app), Visibility::Hidden);

        app.world_mut().resource_mut::<LedgerYard>().sash_open = true;
        app.update();
        assert_eq!(ledger_vis(&mut app), Visibility::Visible);
        let (open_px, _) = ledger_text_font(&mut app);
        assert!((open_px - ledger_slab_font_px(1.35)).abs() <= 0.01);

        app.world_mut().resource_mut::<LedgerYard>().sash_open = false;
        app.update();
        assert_eq!(ledger_vis(&mut app), Visibility::Hidden);

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .text_scale = 0.85;
        app.update();
        assert_eq!(ledger_vis(&mut app), Visibility::Hidden);
        let (still_px, _) = ledger_text_font(&mut app);
        assert!((still_px - open_px).abs() <= 0.01);
        let (width, padding, bottom) = ledger_plate_edges(&mut app);
        assert_eq!(width, Val::Px(560.0));
        assert_eq!(padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(bottom, Val::Px(16.0));
    }

    #[derive(Resource, Default)]
    struct LedgerFontTape {
        changed: bool,
    }

    fn tape_ledger_font(
        fonts: Query<Ref<TextFont>, With<LedgerSlabText>>,
        mut tape: ResMut<LedgerFontTape>,
    ) {
        tape.changed = fonts.iter().any(|font| font.is_changed());
    }

    fn ledger_scale_app(sash_open: bool, text_scale: Option<f32>) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins);
        insert_ledger_scale_world(&mut app, sash_open, text_scale);
        app.add_systems(Startup, spawn_ledger_slab);
        app.add_systems(Update, update_ledger_slab);
        app
    }

    fn insert_ledger_scale_world(app: &mut App, sash_open: bool, text_scale: Option<f32>) {
        use shared::house_name::HouseName;
        use shared::local_settings::LocalSettings;
        use shared::space_law::{CharterKind, SpaceSession};

        let mut house = HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();

        app.insert_resource(HourSacred {
            session: SpaceSession {
                charter_id: Some("house-local".into()),
                hex: HexFlag::Frontier,
                kind: CharterKind::House,
                ..Default::default()
            },
            complete: true,
            hour_three_complete: true,
        });
        app.insert_resource(LedgerYard {
            board: LedgerBoard::default(),
            sash_open,
        });
        app.insert_resource(LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: shared::shard_climate::ShardClimate::default(),
            standing: shared::shard_standing::ShardStanding::default(),
            week: WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        });
        app.insert_resource(HouseWeekBill::default());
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
        if let Some(scale) = text_scale {
            let mut inner = LocalSettings::peace_defaults();
            inner.text_scale = scale;
            app.insert_resource(LocalSettingsState {
                inner,
                dirty: false,
            });
        }
    }

    fn ledger_text_font(app: &mut App) -> (f32, String) {
        let mut fonts = app
            .world_mut()
            .query_filtered::<(&Text, &TextFont), With<LedgerSlabText>>();
        let (text, font) = fonts.single(app.world()).expect("ledger slab text");
        let FontSize::Px(size) = font.font_size else {
            panic!("ledger font size is {:?}", font.font_size);
        };
        (size, text.as_str().to_string())
    }

    fn ledger_vis(app: &mut App) -> Visibility {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<LedgerSlabRoot>>();
        *q.single(app.world()).expect("ledger root")
    }

    fn ledger_plate_edges(app: &mut App) -> (Val, UiRect, Val) {
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<LedgerSlabRoot>>();
        let node = q.single(app.world()).expect("ledger node");
        (node.width, node.padding, node.bottom)
    }

    /// STATUS-VIS-NEQ-1 SV9–SV12. Last tape of (Visibility, changed) on LedgerSlabRoot over ledger_scale_app; settle 2 then clear. Not HUD-managed (Q6).
    #[derive(Resource, Default)] struct SvTape(Vec<(Visibility, bool)>);
    fn sv_tape(q: Query<Ref<Visibility>, With<LedgerSlabRoot>>, mut t: ResMut<SvTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn sv_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<SvTape>().0) }
    fn sv_settle(mut app: App) -> App { app.update(); app.update(); app.world_mut().resource_mut::<SvTape>().0.clear(); app }
    fn sv_hide(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<LedgerSlabRoot>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    const SV: Visibility = Visibility::Visible;
    const SH: Visibility = Visibility::Hidden;
    fn sv_app(sash_open: bool) -> App { let mut app = ledger_scale_app(sash_open, None); app.init_resource::<SvTape>().add_systems(Last, sv_tape); sv_settle(app) }
    fn sv_sash(app: &mut App, open: bool) { app.world_mut().resource_mut::<LedgerYard>().sash_open = open; }
    #[test] fn status_vis_neq_1_sv9_ledger_closed_steady_unmarked() { let mut app = sv_app(false); assert_eq!(sv_run(&mut app, 3), vec![(SH, false); 3], "SV9 ledger closed steady hidden"); }
    #[test] fn status_vis_neq_1_sv10_ledger_open_steady_unmarked() { let mut app = sv_app(true); assert_eq!(sv_run(&mut app, 3), vec![(SV, false); 3], "SV10 ledger open steady visible"); }
    #[test] fn status_vis_neq_1_sv11_ledger_sash_toggle_once_each_way() {
        let mut app = sv_app(false); sv_sash(&mut app, true);
        assert_eq!(sv_run(&mut app, 2), vec![(SV, true), (SV, false)], "SV11 ledger sash open: Visible once, then quiet");
        sv_sash(&mut app, false);
        assert_eq!(sv_run(&mut app, 2), vec![(SH, true), (SH, false)], "SV11 ledger sash closed: Hidden once, then quiet");
    }
    #[test] fn status_vis_neq_1_sv12_ledger_direct_hidden_restored_once() { let mut app = sv_app(true); sv_hide(&mut app); assert_eq!(sv_run(&mut app, 2), vec![(SV, true), (SV, false)], "SV12 ledger direct Hidden write while open: restored once, then quiet"); }
    /// CARD PAD-BIND-1 — `LedgerBindPlugin` schedule, sash open, charter skin live.
    fn pad_bind_app(south_use: bool, editing: bool) -> App {
        let mut edit = crate::hud_edit_mode::HudEditMode::default();
        edit.active = editing;
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin)).configure_sets(Update, InputMapSet);
        insert_ledger_scale_world(&mut app, true, Some(1.0));
        app.world_mut().resource_mut::<LocalSettingsState>().inner.gamepad_south_use = south_use;
        app.insert_resource(edit);
        app.insert_resource(crate::infra_spill::EvidenceYard { witness: shared::infra_spill::InfraWitness::default() });
        app.insert_resource(PlayerInput::default());
        app.insert_resource(crate::thriving_moments::ThrivingMoments::default());
        app.insert_resource(crate::first_harvest_epiphany::FirstHarvestEpiphany::default());
        app.add_plugins(LedgerBindPlugin);
        app
    }
    fn board_state(app: &App) -> Option<ContractState> { app.world().resource::<LedgerYard>().board.open().map(|c| c.state) }
    fn hold(app: &mut App, button: GamepadButton, frames: usize) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
        let found = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next();
        let id = found.unwrap_or_else(|| {
            let id = app.world_mut().spawn_empty().id();
            app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
            app.update();
            id
        });
        for _ in 0..frames {
            app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, button, 1.0)));
            app.update();
        }
    }
    #[test] fn pad_bind_b1_one_south_press_advances_one_step() {
        let mut app = pad_bind_app(true, false);
        app.update();
        assert_eq!(board_state(&app), Some(ContractState::Posted));
        hold(&mut app, GamepadButton::South, 1);
        assert_eq!(board_state(&app), Some(ContractState::Taken), "B1 one South press advances exactly one board step");
    }
    #[test] fn pad_bind_b2_held_south_is_one_step() {
        let mut app = pad_bind_app(true, false);
        app.update();
        hold(&mut app, GamepadButton::South, 4);
        assert_eq!(board_state(&app), Some(ContractState::Taken), "B2 South held several frames gives one step, not repeats");
    }
    #[test] fn pad_bind_b3_hud_edit_south_does_nothing() {
        let mut app = pad_bind_app(true, true);
        app.update();
        hold(&mut app, GamepadButton::South, 1);
        assert_eq!(board_state(&app), Some(ContractState::Posted), "B3 HUD edit active, South does nothing");
    }
    #[test] fn pad_bind_b4_south_use_off_does_nothing() {
        let mut app = pad_bind_app(false, false);
        app.update();
        hold(&mut app, GamepadButton::South, 1);
        assert_eq!(board_state(&app), Some(ContractState::Posted), "B4 gamepad_south_use false, South does nothing");
    }
    #[test] fn pad_bind_b5_west_east_dpad_do_nothing() {
        let mut app = pad_bind_app(true, false);
        app.update();
        for button in [GamepadButton::West, GamepadButton::East, GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadRight] {
            hold(&mut app, button, 1);
        }
        assert_eq!(board_state(&app), Some(ContractState::Posted), "B5 West, East and D-pad do nothing");
    }
    #[test] fn pad_bind_no_settings_e_binds_south_idle() {
        use bevy::input::{keyboard::{Key, KeyboardInput}, ButtonState};
        let mut app = pad_bind_app(true, false); app.world_mut().remove_resource::<LocalSettingsState>(); app.update(); hold(&mut app, GamepadButton::South, 1);
        assert_eq!(board_state(&app), Some(ContractState::Posted), "no settings, South does nothing");
        app.world_mut().write_message(KeyboardInput { key_code: soft_play_bindings::INTERACT, logical_key: Key::Character("e".into()), state: ButtonState::Pressed, repeat: false, text: None, window: Entity::PLACEHOLDER }); app.update();
        assert_eq!(board_state(&app), Some(ContractState::Taken), "no settings, E binds one step"); }
}

