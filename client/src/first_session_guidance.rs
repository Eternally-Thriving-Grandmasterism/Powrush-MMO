/*!
 * First Session Guidance — single onboarding card (v23.2.24 + hour two v23.2.31)
 *
 * One sentence at a time: walk · tend · satchel · allocate · Tab · Q · L · fabricator · Embassy.
 * Playable-loop polish: after harvest tip House; after Hour two name climate/week;
 * after book Ledger 3 is optional (never shouted on Peace boot).
 * Resume skips the walk when the hour pack is already held.
 * H hides. World still teaches. Not a second HUD.
 * Does not rewrite harvest_feel or rbe_allocate_choice.
 *
 * CARD L1 SANCTUARY-WANT — first minutes speak one People + one Want.
 * People = Human. Cite ART_BIBLE: Human | warm grey-gold | Sanctuary — cite only, no pack.
 * Want = the yard needs tending or the well goes quiet.
 * Cite PLACE_DRESS Sanctuary yard · DRIVE_LORE practices-after-House — cite, no pack.
 * H hush still works. 0 meshes · 0 new verbs · 0 Places.
 *
 * CARD L1 GARDEN-WANT — same People + Want retargeted onto the Garden / boot
 * plane (walkable title · God-plane, D0 EDEN-PLANE-LAW @ 2afff36).
 * Cite PLACE_DRESS Garden≠Sanctuary · ART_BIBLE / PLAYABLE_RACES (Human — cite only).
 * Want lives on Title before Play; Sanctuary dirt is not required.
 * H hush still works. Comfort Low is mesh LOD, not a text gate.
 * 0 meshes · 0 new verbs · 0 Places · Title stays Play / Continue / Settings · Online grey.
 *
 * CARD L2 HOUSE-PEOPLE-GATES — Q House offers five Peoples as God-plane doors
 * (Garden / boot · D0 @ 2afff36). Four Place landings only (PLAYABLE_RACES §1.1).
 * Doors ignite after one Tend. Crossing one-way this session.
 * Skip House = stay light / Peace default. C0 Cydruid = human-in-frame.
 * 0 meshes · ASSET_BUDGET_COURT cite only. Not the #459 dress-token prove-line.
 *
 * CARD L3 PEOPLE-DOOR-LAND — garden wrappers call L2 try_cross then
 * apply_place / lived bind. Call only. Cite L3_SPAWN_RESEARCH §3.
 *
 * CARD L5 TITLE-GARDEN-LAND — first-session People-door uses the same
 * L3/L4 wire (apply_people_landing). House + Tend → dressed Place.
 * Skip House / no Tend → none, PlaceId unchanged, Peace light-body.
 * Title chrome stays Play / Continue / Settings · Online grey.
 * 0 meshes · 0 portraits. Cite #465 #466 · D0 · C0.
 *
 * CARD L6 LANDING-WANT — after apply_people_landing, first-minutes Want
 * follows PlaceId. Garden boot (no land) / skip House keep GARDEN_WANT.
 * Copy already on tip (ART_BIBLE · PLACE_DRESS · Depths restore-not-Take).
 * Ambrosian shares Sanctuary Want. Quellorian shares Heartwood Want.
 * 0 meshes · 0 new verbs · no Title lobby · Online grey.
 * Cite #465 #466 #467 · D0 · C0 · L1 GARDEN-WANT ·
 * ACityGamesInc/status/2101247905218568248 stills only.
 *
 * CARD S1 AFTERMATH-EVIDENCE — after a sealed People-door crossing, the
 * landing Place shows the intro's aftermath as LOCAL EVIDENCE (well /
 * guidance / climate line). Not a trailer cutscene. Same war, five reads
 * keyed by PeopleLanding (Want stays L6 PlaceId). Cite lore already on
 * tip: DRIVE_LORE · DRAEK_ORIGIN · PLAYABLE_RACES · ART_BIBLE ·
 * FACTIONS_OVERVIEW · GDD_IMMERSION. Prefer existing Want strings;
 * extend only with cited lore phrasing. Fork A Ambrosian Want stays
 * Sanctuary. C0 not-treant. PlaceId stays 3. L7 arrival beat untouched.
 * 0 meshes · 0 new PlaceId · 0 Imagine pack import (cite only).
 * Title stays Play / Continue / Settings · Online grey.
 *
 * CARD S2 GATE-SEAL — new soul is light on the God-plane (garden). Doors
 * stay unsealed until existing E/Q confirm at landing seals People+Place
 * onto the existing hour-two disk. Decline / wrong door returns to garden
 * still light, not tied, PlaceId unchanged. Skip House stays light (L7).
 * Peace recall = vision home, not an unseal. S1 aftermath lines untouched.
 * PlaceId stays 3. Title chrome unchanged. Online grey.
 *
 * CARD F7 PLACE-AFTERMATH-VARIANTS — one extra local-evidence lore line
 * per People on the existing S1 aftermath plate (well / guidance Want).
 * S1 HUMAN/AMBROSIAN/CYDRUID/QUELLORIAN/DRAEK_AFTERMATH stay unread.
 * Cite-only (Clerk exact): docs/DRIVE_LORE_ADAPTATION.md ·
 * docs/PLAYABLE_RACES.md · docs/ART_BIBLE.md. Do not invent lore.
 * Not a trailer / cutscene / Imagine pack. PlaceId stays 3. 0 meshes.
 * S2 / S3 / F5 / F6 WRITE unread. Title chrome unchanged. Online grey.
 *
 * CARD FLESH-GUIDANCE-PLACE — the Hour-two week-bill sentence may name the
 * Place the player stands in (Sanctuary / Heartwood / Threshold-near / Depths).
 * Threshold-near is Heartwood plus existing shelf reach. No new PlaceId.
 * Same tend · week-bill · Continue. No new card. No Title chrome. Online grey.
 * Peak memory stays: walked · tended · week was the bill · yard remembered.
 *
 * CARD DOOR-LINE-AFTER-TEND-1 — after one Tend, the satchel card speaks the
 * door line. Each People names the existing landing: Human Sanctuary yard,
 * Ambrosian Sanctuary well-from-above, Cydruid Heartwood, Quellorian
 * Threshold, Draek Depths (teal way-home). Before that Tend the line is
 * absent. No Title race select. No fifth Place. No new fog. Online grey.
 *
 * CARD DOOR-LINE-CAN-CROSS-1 — that door line stays quiet unless a cross
 * is possible: House live, one Tend, and no door crossed yet. Skip House
 * stays light and shows no door line. No new key. No Title race select.
 * No fifth Place. Online grey.
 *
 * CARD DOOR-LINE-NOT-EQ-1 — E and Q do not call try_cross_people_door.
 * E is take and tend. Q plants the House. Those binds stay. While a cross
 * is possible the satchel door line names the five landings. It does not
 * name E or Q as the door key. No new key. No Title race select. No fifth
 * Place. No Online.
 *
 * Contact: info@Rathor.ai | Thunder locked in. Yoi ⚡
 */

use bevy::prelude::*;

use crate::embassy::EmbassyYard;
use crate::fabricator::FabricatorYard;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::vertical_factory::FactoryYard;
use crate::wood_expedition::{wood_live, WoodView};
use crate::hex_travel::{apply_people_landing, decline_people_door_land, HexTravelState};
use crate::hour_sacred::{
    confirm_gate_seal, doors_are_unsealed, god_plane_doors_ignited, offer_house_peoples,
    skip_house_stays_light, soul_is_light, try_cross_people_door,
    HousePeople, PeopleLanding, HourSacred, HOUSE_PEOPLES, L2_ASSET_BUDGET_CITE, L2_MESH_BUDGET,
};
use shared::hex_travel::PlaceId;
use shared::local_settings::PeaceKey;
use crate::human_presence::SoftPresence;
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::ledger_bind::LedgerYard;
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalSettingsState;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hud_anchor_registry::{
    action_bar_prompts_showing, r2_yields_to, HudSlab, ACTION_BAR, ID_CARE_PROMPT, ID_CARE_STRIP,
    ID_GUIDANCE,
};
use crate::mercy_harvest_nodes::{CareCycleOffer, MercyHarvestNode, NearbyMercyNode};
use crate::title_screen::LaunchDoor;
use shared::ledger_bind::ContractState;
use shared::persona::{house_dress_token, is_peace_default_dress, HOUSE_PEOPLE_TINT};
use shared::space_law::HexFlag;
use shared::hex_travel::places_eligible;
use crate::difficulty::{slot, AreaDifficulty};
use crate::loot_drops::FoundFinds;

/// CARD L1 SANCTUARY-WANT — first minutes: one People name.
/// Cite ART_BIBLE: Human | warm grey-gold | Sanctuary — cite only, no pack import.
pub const SANCTUARY_PEOPLE: &str = "Human";

/// CARD L1 SANCTUARY-WANT — first minutes: one Want.
/// Cite PLACE_DRESS Sanctuary yard · DRIVE_LORE practices-after-House — cite, no pack.
pub const SANCTUARY_WANT: &str = "the yard needs tending or the well goes quiet";

/// Spoken People + Want the stranger hears in the first minutes.
pub fn first_minutes_people_want_line() -> String {
    format!("{SANCTUARY_PEOPLE} · {SANCTUARY_WANT}")
}

/// CARD L1 GARDEN-WANT — retarget SANCTUARY-WANT People onto the Garden / boot plane.
/// People stays Human. Cite ART_BIBLE / PLAYABLE_RACES — cite only, no pack, no Title race lobby.
pub const GARDEN_PEOPLE: &str = SANCTUARY_PEOPLE;

/// CARD L1 GARDEN-WANT — retarget SANCTUARY-WANT onto the Garden / boot plane.
/// Same Want: tend or the well goes quiet. Cite PLACE_DRESS Garden≠Sanctuary · D0 EDEN-PLANE-LAW.
pub const GARDEN_WANT: &str = SANCTUARY_WANT;

/// CARD L1 GARDEN-WANT — Garden / walkable title · God-plane speaks People + Want.
/// `on_garden_boot` is Title (LaunchDoor::Title), not Sanctuary dirt / InYard.
/// H hush drops the line. Comfort Low does not gate these words.
/// CARD L6 — Garden boot (no land) keeps this GARDEN_WANT line.
pub fn garden_boot_want_line(on_garden_boot: bool, hush: bool) -> Option<String> {
    if !on_garden_boot || hush {
        None
    } else {
        Some(first_minutes_people_want_line())
    }
}

/// CARD L6 — Heartwood first-minutes Want. Existing tend line on tip
/// (`living_ecology` honest copy). Cite ART_BIBLE amber lamp · PLACE_DRESS
/// live/seal room. Cydruid + Quellorian share this PlaceId Want.
pub const HEARTWOOD_WANT: &str = "Heartwood Wards · Tend";

/// CARD L6 — Depths first-minutes Want. Existing Peace tend / restore-not-Take
/// line on tip (`depths_landing` · ART_BIBLE teal Peace). Not Take.
pub const DEPTHS_WANT: &str = "Depths Peace · restored";

/// CARD L6 — Want follows PlaceId after People-door land.
/// Sanctuary (Human + Ambrosian) keeps SANCTUARY_WANT.
/// Heartwood (Cydruid + Quellorian) uses the existing Heartwood tend line.
/// Depths (Draek) uses the existing restore-not-Take Peace tend line.
pub fn want_for_place(place: PlaceId) -> &'static str {
    match place {
        PlaceId::Sanctuary => SANCTUARY_WANT,
        PlaceId::Heartwood => HEARTWOOD_WANT,
        PlaceId::Depths => DEPTHS_WANT,
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => SANCTUARY_WANT,
    }
}

/// CARD L6 — after apply_people_landing, Want is the landed PlaceId line.
/// Skip House / no land keeps GARDEN_WANT (same words as SANCTUARY_WANT).
pub fn want_after_people_landing(landing: Option<PeopleLanding>) -> &'static str {
    match landing {
        Some(land) => want_for_place(land.place_id()),
        None => GARDEN_WANT,
    }
}

/// Spoken People + Want after a People-door land. Default prefix Human; live displays name the character's people. Want names the Place the body is in.
pub fn first_minutes_people_want_line_for_place(place: PlaceId) -> String {
    format!("{SANCTUARY_PEOPLE} · {}", want_for_place(place))
}

/// CARD S1 — Human Sanctuary aftermath. Yard still teaching; war is rumor
/// at the well. Cite PLACE_DRESS / GDD teaching yard · DRIVE_LORE refuse
/// weekly wars as Sanctuary · GDD weekly wars parked after Online.
/// Want stays [`SANCTUARY_WANT`].
pub const HUMAN_AFTERMATH: &str = "yard still teaching · war is rumor at the well";

/// CARD S1 — Ambrosian Sanctuary lift (Fork A). Same disk, thinner fog,
/// no hull. Cite PLAYABLE_RACES same Sanctuary Place · ART_BIBLE Sanctuary
/// must-not Brood Spire / fleet · L7 Fork A thinner fog (cite only; do not
/// recook). Want stays Sanctuary.
pub const AMBROSIAN_AFTERMATH: &str = "same disk · thinner fog · no hull";

/// CARD S1 — Cydruid Heartwood aftermath. C0 human-in-frame · nature is
/// practice, not species. Cite PLAYABLE_RACES / DRIVE_LORE / ART_BIBLE.
/// NOT treant. Want stays [`HEARTWOOD_WANT`].
pub const CYDRUID_AFTERMATH: &str = "human-in-frame · nature is practice";

/// CARD S1 — Quellorian Threshold aftermath. Seam remembers the leaving.
/// Cite ART_BIBLE iron + tend seam · DRAEK_ORIGIN never-forgotten betrayal
/// / unfinished business · PLAYABLE_RACES Threshold landing.
pub const QUELLORIAN_AFTERMATH: &str = "seam remembers the leaving";

/// CARD S1 — Draek Depths aftermath. Consume-scar + teal way-home.
/// Cite DRAEK_ORIGIN consume / FACTIONS_OVERVIEW consumption · ART_BIBLE
/// teal Peace · PLAYABLE_RACES Depths (teal way-home). Want stays
/// [`DEPTHS_WANT`] (restore, not Take).
pub const DRAEK_AFTERMATH: &str = "consume-scar · teal way-home";

/// CARD S1 — Place-local aftermath evidence keyed by PeopleLanding.
/// Same war, five reads. Want stays L6 PlaceId ([`want_after_people_landing`]).
pub fn aftermath_evidence_for_landing(landing: PeopleLanding) -> &'static str {
    match landing {
        PeopleLanding::SanctuaryYard => HUMAN_AFTERMATH,
        PeopleLanding::SanctuaryWellFromAbove => AMBROSIAN_AFTERMATH,
        PeopleLanding::Heartwood => CYDRUID_AFTERMATH,
        PeopleLanding::Threshold => QUELLORIAN_AFTERMATH,
        PeopleLanding::DepthsTealWayHome => DRAEK_AFTERMATH,
    }
}

/// CARD S1 — after land, aftermath is the People-local evidence line.
/// Skip House / no land keeps GARDEN_WANT (same as L6 boot Want).
pub fn aftermath_after_people_landing(landing: Option<PeopleLanding>) -> &'static str {
    match landing {
        Some(land) => aftermath_evidence_for_landing(land),
        None => GARDEN_WANT,
    }
}

/// CARD S1 — spoken after land (or on Place Want): existing L6 Want plus
/// landing aftermath. Skip House keeps the Garden boot People + Want.
/// Not a trailer. Default prefix Human; live displays name the character's people.
pub fn first_minutes_aftermath_line(landing: Option<PeopleLanding>) -> String {
    match landing {
        None => first_minutes_people_want_line(),
        Some(land) => format!(
            "{} · {}",
            first_minutes_people_want_line_for_place(land.place_id()),
            aftermath_evidence_for_landing(land)
        ),
    }
}

/// CARD S1 — Title garden / first-session guidance after land.
/// Garden boot (no land) keeps [`garden_boot_want_line`]. After a sealed
/// People-door land the stranger hears Place-local aftermath evidence.
/// H hush drops the line. Comfort Low is not a text gate.
pub fn garden_guidance_after_land(
    on_garden_boot: bool,
    hush: bool,
    landing: Option<PeopleLanding>,
) -> Option<String> {
    if hush {
        return None;
    }
    match landing {
        Some(land) => Some(first_minutes_aftermath_line(Some(land))),
        None => garden_boot_want_line(on_garden_boot, false),
    }
}

/// CARD F7 — Human extra aftermath variant. Local well evidence.
/// Cite-only `docs/ART_BIBLE.md` Sanctuary: warm gold well · one glow.
/// Cite-only `docs/DRIVE_LORE_ADAPTATION.md` refuse weekly wars as Sanctuary.
/// Not a trailer. Want stays [`SANCTUARY_WANT`]. S1 [`HUMAN_AFTERMATH`] unread.
pub const HUMAN_AFTERMATH_VARIANT: &str = "warm gold well · one glow";

/// CARD F7 — Ambrosian extra aftermath variant. Local well-from-above evidence.
/// Cite-only `docs/PLAYABLE_RACES.md` Sanctuary well-from-above.
/// Cite-only `docs/ART_BIBLE.md` prism cool. Same Place as Human.
/// Not a hull / fleet shot. S1 [`AMBROSIAN_AFTERMATH`] unread.
pub const AMBROSIAN_AFTERMATH_VARIANT: &str = "well-from-above · prism cool";

/// CARD F7 — Cydruid extra aftermath variant. Local Heartwood evidence.
/// Cite-only `docs/ART_BIBLE.md` amber lamp.
/// Cite-only `docs/PLAYABLE_RACES.md` living-wood Place, person not the tree.
/// Cite-only `docs/DRIVE_LORE_ADAPTATION.md` Cydruid = human-in-frame, not treant.
/// Want stays [`HEARTWOOD_WANT`]. S1 [`CYDRUID_AFTERMATH`] unread.
pub const CYDRUID_AFTERMATH_VARIANT: &str = "amber lamp · person not the tree";

/// CARD F7 — Quellorian extra aftermath variant. Local Threshold evidence.
/// Cite-only `docs/ART_BIBLE.md` iron + tend seam · E Tends the pipe.
/// Cite-only `docs/DRIVE_LORE_ADAPTATION.md` late mercy → Heartwood / Wards.
/// Not a Codex city. S1 [`QUELLORIAN_AFTERMATH`] unread.
pub const QUELLORIAN_AFTERMATH_VARIANT: &str = "iron + tend seam";

/// CARD F7 — Draek extra aftermath variant. Local Depths evidence.
/// Cite-only `docs/ART_BIBLE.md` teal Peace · Depths Peace plate.
/// Cite-only `docs/PLAYABLE_RACES.md` Depths (teal way-home).
/// Restore, not Take (word stays off this line so S1 Take-refuse holds).
/// S1 [`DRAEK_AFTERMATH`] unread.
pub const DRAEK_AFTERMATH_VARIANT: &str = "teal Peace plate";

/// CARD F7 — exactly one extra local-evidence line keyed by PeopleLanding.
/// S1 [`aftermath_evidence_for_landing`] stays unread.
pub fn f7_aftermath_variant_for_landing(landing: PeopleLanding) -> &'static str {
    match landing {
        PeopleLanding::SanctuaryYard => HUMAN_AFTERMATH_VARIANT,
        PeopleLanding::SanctuaryWellFromAbove => AMBROSIAN_AFTERMATH_VARIANT,
        PeopleLanding::Heartwood => CYDRUID_AFTERMATH_VARIANT,
        PeopleLanding::Threshold => QUELLORIAN_AFTERMATH_VARIANT,
        PeopleLanding::DepthsTealWayHome => DRAEK_AFTERMATH_VARIANT,
    }
}

/// CARD F7 — skip House / no land keeps the S1 garden boot Want.
/// After land, S1 plate plus exactly one extra variant.
pub fn f7_aftermath_variant_after_people_landing(
    landing: Option<PeopleLanding>,
) -> Option<&'static str> {
    landing.map(f7_aftermath_variant_for_landing)
}

/// CARD F7 — existing S1 aftermath plate plus exactly one extra local-evidence
/// line per People. Skip House keeps [`first_minutes_aftermath_line`] (Garden Want).
/// Not a trailer. Default prefix Human; live displays name the character's people.
pub fn f7_first_minutes_aftermath_line(landing: Option<PeopleLanding>) -> String {
    match landing {
        None => first_minutes_aftermath_line(None),
        Some(land) => format!(
            "{} · {}",
            first_minutes_aftermath_line(Some(land)),
            f7_aftermath_variant_for_landing(land)
        ),
    }
}

/// CARD F7 — Title garden / guidance Want after land: S1 plate + one variant.
/// Garden boot (no land) keeps [`garden_boot_want_line`]. H hush drops the line.
pub fn f7_garden_guidance_after_land(
    on_garden_boot: bool,
    hush: bool,
    landing: Option<PeopleLanding>,
) -> Option<String> {
    if hush {
        return None;
    }
    match landing {
        Some(land) => Some(f7_first_minutes_aftermath_line(Some(land))),
        None => garden_boot_want_line(on_garden_boot, false),
    }
}

/// NOISE-SWEEP-QUICK-1 — the people shown on the title plate and Guide tab:
/// committed or saved character, then legacy People door, then Human.
/// Never inferred from PlaceId.
pub fn displayed_people_name(
    lineage: Option<&crate::player_lineage::PlayerLineage>,
    landing: Option<PeopleLanding>,
) -> &'static str {
    use crate::player_lineage::Lineage;
    if let Some(lineage) = lineage.filter(|l| l.from_character) {
        return lineage.current.name();
    }
    if let Some(land) = landing {
        if let Some(people) = HOUSE_PEOPLES.iter().find(|people| people.landing() == land) {
            return match people {
                HousePeople::Human => Lineage::Human,
                HousePeople::Cydruid => Lineage::Cydruid,
                HousePeople::Quellorian => Lineage::Quellorian,
                HousePeople::Draek => Lineage::Draek,
                HousePeople::Ambrosian => Lineage::Ambrosian,
            }
            .name();
        }
    }
    Lineage::Human.name()
}

/// Replace only the leading people name; Human lines stay byte-identical.
pub fn with_displayed_people(line: String, people: &str) -> String {
    if people == SANCTUARY_PEOPLE {
        return line;
    }
    match line.strip_prefix(SANCTUARY_PEOPLE) {
        Some(rest) if rest.starts_with(" · ") => format!("{people}{rest}"),
        _ => line,
    }
}

/// Soft objective the player is gently invited to try next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuidanceObjective {
    MoveAround,
    ApproachGlowingNode,
    HarvestWithInteract,
    OpenInventory,
    ShareAbundance,
    StepCharter,
    PlantHouse,
    OpenLedger,
    BindEscort,
    HourTwoHeld,
    PlantFabricator,
    EmbassySeat,
    HourThreeHeld,
    FeelFirstEpiphany,
    MeetCouncilWhisper,
    FreeExploration,
}

impl GuidanceObjective {
    /// One sentence. Not a manifesto.
    pub fn prompt(&self) -> &'static str {
        match self {
            GuidanceObjective::MoveAround => "WASD walk · Space jump · Shift sprint",
            GuidanceObjective::ApproachGlowingNode => "Walk to a glow",
            GuidanceObjective::HarvestWithInteract => "E tend the glow",
            GuidanceObjective::OpenInventory => "I open the inventory · see what you tended",
            GuidanceObjective::ShareAbundance => "R share · 1 gives to flow, 2 keeps in reserve",
            GuidanceObjective::StepCharter => "Tab once · the ridge opens",
            GuidanceObjective::PlantHouse => "Q plant a House stake",
            GuidanceObjective::OpenLedger => "L opens the Ledger",
            GuidanceObjective::BindEscort => "E bind at the Ledger · then escort to finish",
            GuidanceObjective::HourTwoHeld => "Hour two held · the week's tons are restored",
            GuidanceObjective::PlantFabricator => "Q plant the fabricator · it mends the week",
            GuidanceObjective::EmbassySeat => "E at the Embassy lamp · request your seat",
            GuidanceObjective::HourThreeHeld => "Hour three held · this book is yours to keep",
            GuidanceObjective::FeelFirstEpiphany => "Keep tending · the field answers you",
            GuidanceObjective::MeetCouncilWhisper => "Keep tending · the field answers you",
            GuidanceObjective::FreeExploration => "E tend the well · harm stays optional",
        }
    }

    /// Walk · glow · first tend — the stranger-hour first minutes.
    /// Not a new verb. WASD / E stay the hands.
    pub fn is_first_minutes(&self) -> bool {
        matches!(
            self,
            GuidanceObjective::MoveAround
                | GuidanceObjective::ApproachGlowingNode
                | GuidanceObjective::HarvestWithInteract
        )
    }

    pub fn next(&self) -> Self {
        match self {
            GuidanceObjective::MoveAround => GuidanceObjective::ApproachGlowingNode,
            GuidanceObjective::ApproachGlowingNode => GuidanceObjective::HarvestWithInteract,
            GuidanceObjective::HarvestWithInteract => GuidanceObjective::OpenInventory,
            GuidanceObjective::OpenInventory => GuidanceObjective::ShareAbundance,
            GuidanceObjective::ShareAbundance => GuidanceObjective::StepCharter,
            GuidanceObjective::StepCharter => GuidanceObjective::PlantHouse,
            GuidanceObjective::PlantHouse => GuidanceObjective::OpenLedger,
            GuidanceObjective::OpenLedger => GuidanceObjective::BindEscort,
            GuidanceObjective::BindEscort => GuidanceObjective::HourTwoHeld,
            GuidanceObjective::HourTwoHeld => GuidanceObjective::PlantFabricator,
            GuidanceObjective::PlantFabricator => GuidanceObjective::EmbassySeat,
            GuidanceObjective::EmbassySeat => GuidanceObjective::HourThreeHeld,
            GuidanceObjective::HourThreeHeld => GuidanceObjective::FreeExploration,
            GuidanceObjective::FeelFirstEpiphany => GuidanceObjective::FreeExploration,
            GuidanceObjective::MeetCouncilWhisper => GuidanceObjective::FreeExploration,
            GuidanceObjective::FreeExploration => GuidanceObjective::FreeExploration,
        }
    }
}

#[derive(Resource)]
pub struct FirstSessionGuidance {
    pub active: bool,
    pub dismissed: bool,
    pub objective: GuidanceObjective,
    pub harvests_completed: u32,
    /// CARD PT-QUEST1-1 Q-c — distinct Mercy nodes with `harvests > 0` (H-Q1), not harvest sum.
    pub nodes_tended: u32,
    /// CARD PT-QUEST1-1 R1 — Mercy nodes present now; caps the tends step 3 asks for.
    pub nodes_present: u32,
    pub moved_distance: f32,
    pub inventory_opened: bool,
    pub shared_abundance: bool,
    pub epiphany_felt: bool,
    pub shown_at_seconds: f64,
    pub near_glow: bool,
    pub free_since: f32,
    pub ridge_stepped: bool,
    pub house_live: bool,
    pub ledger_open: bool,
    pub hour_two_held: bool,
    pub proof_pack: bool,
    pub embassy_seated: bool,
    pub hour_three_held: bool,
    /// CARD S1 — People-door land this session. None = skip House /
    /// Garden boot. After land, Title garden + Place Want hear aftermath.
    /// CARD S2 — land is not a seal; [`gate_sealed`] is the E/Q confirm.
    pub people_landing: Option<PeopleLanding>,
    /// CARD S2 — E/Q confirm at landing ties this soul to People+Place.
    pub gate_sealed: bool,
    /// CARD S2 — sealed People after confirm. None while light / unsealed.
    pub sealed_people: Option<HousePeople>,
}

impl Default for FirstSessionGuidance {
    fn default() -> Self {
        Self {
            active: true,
            dismissed: false,
            objective: GuidanceObjective::MoveAround,
            harvests_completed: 0,
            nodes_tended: 0,
            nodes_present: 0,
            moved_distance: 0.0,
            inventory_opened: false,
            shared_abundance: false,
            epiphany_felt: false,
            shown_at_seconds: 0.0,
            near_glow: false,
            free_since: 0.0,
            ridge_stepped: false,
            house_live: false,
            ledger_open: false,
            hour_two_held: false,
            proof_pack: false,
            embassy_seated: false,
            hour_three_held: false,
            people_landing: None,
            gate_sealed: false,
            sealed_people: None,
        }
    }
}

impl FirstSessionGuidance {
    /// CARD PT-QUEST1-1 R1 — tends step 3 needs: min(3, nodes present).
    pub fn nodes_required(&self) -> u32 {
        MERCY_NODES_TO_TEND.min(self.nodes_present)
    }

    pub fn dismiss(&mut self) {
        self.dismissed = true;
        self.active = false;
    }

    /// First minutes speak People + Want until H hushes the card.
    pub fn speaks_people_want(&self) -> bool {
        self.active && !self.dismissed && self.objective.is_first_minutes()
    }

    /// CARD L2-REPLAY — dress token / people tint after House only.
    pub fn house_dress_token(&self) -> Option<&'static str> {
        house_dress_token(self.house_live)
    }

    /// True when the stranger still wears Peace default dress (no House).
    pub fn wears_peace_default_dress(&self) -> bool {
        is_peace_default_dress(self.house_live)
    }

    /// CARD L2 — Q House offers five Peoples. Skip House stays light / Peace.
    pub fn offers_five_peoples(&self) -> bool {
        self.house_live
    }

    /// Skip House: stay light-body / Peace default. No People offer.
    pub fn stays_light_peace(&self) -> bool {
        skip_house_stays_light(self.house_live)
    }

    /// Five God-plane doors ignite after one Tend (Hour-1 harvest).
    pub fn god_plane_doors_ignited(&self) -> bool {
        god_plane_doors_ignited(self.harvests_completed >= 1)
    }

    /// Five Peoples after House. None while the stranger is still light / Peace.
    pub fn house_people_offer(&self) -> Option<[HousePeople; 5]> {
        offer_house_peoples(self.house_live)
    }

    /// Cross one ignited God-plane door. One-way this session. Card stays Ledger.
    /// CARD L5 — same apply_people_landing wire as Title garden_cross_landing.
    /// CARD S1 — records the land so Title garden / Place Want hear aftermath.
    pub fn try_cross_people_door(
        &mut self,
        crossed: &mut Option<HousePeople>,
        people: HousePeople,
        travel: &mut HexTravelState,
        bind: &mut LivedHourBind,
        embassy: Option<&mut EmbassyYard>,
        presence: Option<&mut SoftPresence>,
    ) -> Option<PeopleLanding> {
        let land = garden_cross_people_land(
            self.house_live,
            self.harvests_completed >= 1,
            crossed,
            people,
            travel,
            bind,
            embassy,
            presence,
        );
        self.people_landing = land;
        land
    }

    /// CARD L3 — Garden wrapper: L2 cross then apply_place / lived bind. Call only.
    /// CARD S1 — records the land so aftermath evidence is Place-local.
    pub fn garden_cross_people_land(
        &mut self,
        crossed: &mut Option<HousePeople>,
        people: HousePeople,
        travel: &mut HexTravelState,
        bind: &mut LivedHourBind,
        embassy: Option<&mut EmbassyYard>,
        presence: Option<&mut SoftPresence>,
    ) -> Option<PeopleLanding> {
        self.try_cross_people_door(crossed, people, travel, bind, embassy, presence)
    }

    /// CARD S1 — after land, the stranger hears Place-local aftermath.
    /// Skip House keeps garden / Sanctuary boot Want.
    pub fn aftermath_evidence_line(&self) -> &'static str {
        aftermath_after_people_landing(self.people_landing)
    }

    /// CARD F7 — existing S1 plate plus exactly one extra local-evidence line.
    /// Skip House keeps Garden / Sanctuary boot Want. S1 evidence line unread.
    pub fn f7_aftermath_plate_line(&self) -> String {
        f7_first_minutes_aftermath_line(self.people_landing)
    }

    /// CARD S2 — new soul / skip House / declined door stays light.
    pub fn is_light(&self) -> bool {
        !self.gate_sealed && soul_is_light(self.sealed_pair())
    }

    /// CARD S2 — doors stay unsealed until E/Q confirm.
    pub fn doors_unsealed(&self) -> bool {
        !self.gate_sealed && doors_are_unsealed(self.sealed_pair())
    }

    fn sealed_pair(&self) -> Option<(HousePeople, PeopleLanding)> {
        match (self.sealed_people, self.people_landing) {
            (Some(people), Some(landing)) if self.gate_sealed => Some((people, landing)),
            _ => None,
        }
    }

    /// CARD S2 — existing E/Q at landing seals this People+Place for the soul.
    pub fn confirm_seal_at_landing(
        &mut self,
        key: PeaceKey,
        crossed: Option<HousePeople>,
    ) -> Option<(HousePeople, PeopleLanding)> {
        let pending = match (crossed, self.people_landing) {
            (Some(people), Some(landing)) => Some((people, landing)),
            _ => None,
        };
        let sealed = confirm_gate_seal(key, pending)?;
        self.gate_sealed = true;
        self.sealed_people = Some(sealed.0);
        Some(sealed)
    }

    /// CARD S2 — decline / wrong door: garden, still light, not tied.
    /// Restores `garden` PlaceId. No-op after seal.
    pub fn decline_or_wrong_door(
        &mut self,
        crossed: &mut Option<HousePeople>,
        travel: &mut HexTravelState,
        bind: &mut LivedHourBind,
        embassy: Option<&mut EmbassyYard>,
        garden: PlaceId,
    ) -> bool {
        let sealed = self.sealed_pair();
        if !crate::hour_sacred::decline_or_wrong_door(
            crossed,
            &mut self.people_landing,
            sealed,
        ) {
            return false;
        }
        decline_people_door_land(travel, bind, embassy, garden, crossed);
        self.gate_sealed = false;
        self.sealed_people = None;
        true
    }

    /// CARD S2 — Peace recall = vision home. Does not unseal.
    pub fn peace_recall(&self) -> &'static str {
        let (_, line) = crate::hour_sacred::peace_recall(self.sealed_pair());
        line
    }

    /// CARD L2 — 0 meshes · ASSET_BUDGET cite only. Five Peoples, not a dress token.
    pub fn l2_asset_budget_holds(&self) -> bool {
        L2_MESH_BUDGET == 0
            && L2_ASSET_BUDGET_CITE == "docs/ASSET_BUDGET_COURT.md"
            && HOUSE_PEOPLES.len() == 5
    }

    pub fn advance_if_ready(&mut self) {
        if self.dismissed {
            return;
        }
        let should_advance = match self.objective {
            GuidanceObjective::MoveAround => self.moved_distance > 4.0,
            GuidanceObjective::ApproachGlowingNode => self.near_glow || self.moved_distance > 12.0,
            // CARD PT-QUEST1-1 R1 — no nodes present keeps the old one-tend rule (no soft-lock).
            GuidanceObjective::HarvestWithInteract => match self.nodes_required() {
                0 => self.harvests_completed >= 1,
                need => self.nodes_tended >= need,
            },
            GuidanceObjective::OpenInventory => self.inventory_opened,
            GuidanceObjective::ShareAbundance => self.shared_abundance,
            GuidanceObjective::StepCharter => self.ridge_stepped || self.house_live,
            GuidanceObjective::PlantHouse => self.house_live,
            GuidanceObjective::OpenLedger => self.ledger_open || self.hour_two_held,
            GuidanceObjective::BindEscort => self.hour_two_held,
            GuidanceObjective::HourTwoHeld => false,
            GuidanceObjective::PlantFabricator => self.proof_pack,
            GuidanceObjective::EmbassySeat => self.embassy_seated,
            GuidanceObjective::HourThreeHeld => false,
            GuidanceObjective::FeelFirstEpiphany => self.epiphany_felt,
            GuidanceObjective::MeetCouncilWhisper => {
                self.epiphany_felt && self.harvests_completed >= 1
            }
            GuidanceObjective::FreeExploration => false,
        };
        if should_advance {
            self.objective = self.objective.next();
        }
    }

    /// Quit/rerun: do not re-teach WASD if the pack already holds the yard.
    /// Same-session Settled keeps HourTwoHeld so the card can breathe before Hour three.
    pub fn resume_from_pack(&mut self) {
        if self.dismissed {
            return;
        }
        if self.hour_three_held {
            self.objective = GuidanceObjective::HourThreeHeld;
            return;
        }
        if self.hour_two_held {
            if self.embassy_seated {
                self.objective = GuidanceObjective::HourThreeHeld;
            } else if self.proof_pack {
                self.objective = GuidanceObjective::EmbassySeat;
            } else if matches!(
                self.objective,
                GuidanceObjective::MoveAround
                    | GuidanceObjective::ApproachGlowingNode
                    | GuidanceObjective::HarvestWithInteract
                    | GuidanceObjective::OpenInventory
                    | GuidanceObjective::ShareAbundance
                    | GuidanceObjective::StepCharter
                    | GuidanceObjective::PlantHouse
                    | GuidanceObjective::OpenLedger
            ) {
                // Cold Continue / quit-rerun only — skip walk→allocate when the pack is held.
                self.objective = GuidanceObjective::PlantFabricator;
            }
            // BindEscort / HourTwoHeld / PlantFabricator+: leave the live card alone.
            return;
        }
        if self.house_live {
            if matches!(
                self.objective,
                GuidanceObjective::MoveAround
                    | GuidanceObjective::ApproachGlowingNode
                    | GuidanceObjective::HarvestWithInteract
                    | GuidanceObjective::OpenInventory
                    | GuidanceObjective::ShareAbundance
                    | GuidanceObjective::StepCharter
                    | GuidanceObjective::PlantHouse
            ) {
                self.objective = GuidanceObjective::OpenLedger;
            }
            return;
        }
        if self.ridge_stepped {
            if matches!(
                self.objective,
                GuidanceObjective::MoveAround
                    | GuidanceObjective::ApproachGlowingNode
                    | GuidanceObjective::HarvestWithInteract
                    | GuidanceObjective::OpenInventory
                    | GuidanceObjective::ShareAbundance
                    | GuidanceObjective::StepCharter
            ) {
                self.objective = GuidanceObjective::PlantHouse;
            }
        }
    }
}

/// CARD L3 / L5 / L6 / S1 — Garden wrapper. Calls L2 try_cross then apply_people_landing.
/// After land, Want follows `landing.place_id()` via [`want_after_people_landing`].
/// Aftermath evidence follows PeopleLanding via [`aftermath_after_people_landing`].
pub fn garden_cross_people_land(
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

#[derive(Component)]
pub struct FirstSessionGuidanceStrip;

#[derive(Component)]
pub struct FirstSessionGuidanceText;

pub struct FirstSessionGuidancePlugin;


/// TIPS-OPT-IN-1. First-launch Gameplay Tips card, shown once over the yard.
#[derive(Component)]
struct TipsOptInCard;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum TipsOptInButton {
    ShowTips,
    KeepOff,
}

#[derive(Resource, Debug, Clone, Copy, Default)]
struct TipsOptInHighlight {
    show_tips: bool,
}

pub const TIPS_OPT_IN_TITLE: &str = "Gameplay Tips";
pub const TIPS_OPT_IN_BODY: &str =
    "The bottom-right tips, such as WASD walk, Space jump, and Shift sprint, stay off unless you show them.";
pub const TIPS_OPT_IN_SHOW: &str = "Show Tips";
pub const TIPS_OPT_IN_KEEP: &str = "Keep Off";
pub const TIPS_OPT_IN_HINT: &str = "Left and Right choose. Enter confirms. Change this later in Settings.";

fn spawn_tips_opt_in_card(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(18.0),
                    left: Val::Percent(50.0),
                    width: Val::Px(460.0),
                    margin: UiRect::left(Val::Px(-230.0)),
                    padding: UiRect::axes(Val::Px(22.0), Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(0.96)),
                BorderColor::all(TITLE_BORDER.with_alpha(0.9)),
                crate::ui_frame::plate_frame(),
                Visibility::Hidden,
                GlobalZIndex(40),
            ),
            TipsOptInCard,
            Name::new("GameplayTipsOptIn"),
        ))
        .with_children(|card| {
            card.spawn((
                Text::new(TIPS_OPT_IN_TITLE),
                TextFont { font_size: FontSize::Px(22.0), ..default() },
                TextColor(TITLE_TEXT_PRIMARY),
            ));
            card.spawn((
                Text::new(TIPS_OPT_IN_BODY),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(TITLE_TEXT_PRIMARY),
                Node { width: Val::Percent(100.0), ..default() },
            ));
            card.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(14.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                for (kind, label) in [
                    (TipsOptInButton::ShowTips, TIPS_OPT_IN_SHOW),
                    (TipsOptInButton::KeepOff, TIPS_OPT_IN_KEEP),
                ] {
                    row.spawn((
                        bevy::ui_widgets::Button,
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.10, 0.14, 0.20)),
                        BorderColor::all(TITLE_BORDER.with_alpha(0.8)),
                        kind,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            TextFont { font_size: FontSize::Px(16.0), ..default() },
                            TextColor(TITLE_TEXT_PRIMARY),
                        ));
                    });
                }
            });
            card.spawn((
                Text::new(TIPS_OPT_IN_HINT),
                TextFont { font_size: FontSize::Px(13.0), ..default() },
                TextColor(TITLE_TEXT_PRIMARY.with_alpha(0.82)),
            ));
        });
}

fn tips_prompt_open(
    door: &LaunchDoor,
    settings: Option<&LocalSettingsState>,
    gate: Option<&crate::age_gate::AgeGate>,
) -> bool {
    *door == LaunchDoor::InYard
        && settings.is_some_and(|s| s.inner.gameplay_tips_choice_pending())
        && !gate.is_some_and(|g| g.open)
}

fn sync_tips_opt_in_card(
    door: Res<LaunchDoor>,
    settings: Option<Res<LocalSettingsState>>,
    gate: Option<Res<crate::age_gate::AgeGate>>,
    highlight: Res<TipsOptInHighlight>,
    mut card: Query<(&mut Visibility, &mut Node), With<TipsOptInCard>>,
    mut buttons: Query<(&TipsOptInButton, &mut BorderColor, &mut BackgroundColor)>,
) {
    let show = tips_prompt_open(&door, settings.as_deref(), gate.as_deref());
    for (mut vis, mut node) in &mut card {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    if !show {
        return;
    }
    for (kind, mut border, mut bg) in &mut buttons {
        let on = (*kind == TipsOptInButton::ShowTips) == highlight.show_tips;
        *border = BorderColor::all(if on {
            Color::srgb(0.95, 0.82, 0.42)
        } else {
            TITLE_BORDER.with_alpha(0.55)
        });
        bg.0 = if on {
            Color::srgb(0.18, 0.22, 0.30)
        } else {
            Color::srgb(0.08, 0.10, 0.15)
        };
    }
}

fn record_tips_choice(settings: &mut LocalSettingsState, on: bool) {
    settings.inner.choose_gameplay_tips(on);
    settings.mark_and_persist();
}

fn tips_opt_in_card_clicks(
    door: Res<LaunchDoor>,
    mut settings: Option<ResMut<LocalSettingsState>>,
    gate: Option<Res<crate::age_gate::AgeGate>>,
    clicks: Query<&TipsOptInButton, Added<bevy::ui::Pressed>>,
) {
    if !tips_prompt_open(&door, settings.as_deref(), gate.as_deref()) {
        return;
    }
    let Some(settings) = settings.as_deref_mut() else { return };
    for kind in &clicks {
        record_tips_choice(settings, *kind == TipsOptInButton::ShowTips);
    }
}

fn tips_opt_in_card_keys(
    door: Res<LaunchDoor>,
    mut settings: Option<ResMut<LocalSettingsState>>,
    gate: Option<Res<crate::age_gate::AgeGate>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    mut highlight: ResMut<TipsOptInHighlight>,
) {
    if !tips_prompt_open(&door, settings.as_deref(), gate.as_deref()) {
        return;
    }
    let Some(keyboard) = keyboard.as_deref() else { return };
    if keyboard.just_pressed(KeyCode::ArrowLeft) || keyboard.just_pressed(KeyCode::ArrowRight) {
        highlight.show_tips = !highlight.show_tips;
    }
    if keyboard.just_pressed(KeyCode::Enter) {
        if let Some(settings) = settings.as_deref_mut() {
            record_tips_choice(settings, highlight.show_tips);
        }
    }
}

impl Plugin for FirstSessionGuidancePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FirstSessionGuidance>()
            .init_resource::<GoalLine>()
            .init_resource::<Signpost>()
            .init_resource::<TipsOptInHighlight>()
            .add_systems(Startup, (spawn_guidance_strip, spawn_tips_opt_in_card, load_signpost))
            .add_systems(
                Update,
                (
                    handle_guidance_dismiss_input,
                    track_simple_progress_signals,
                    update_guidance_visibility
                        .after(crate::first_harvest_epiphany::update_world_care_prompt)
                        .after(crate::mercy_harvest_nodes::update_care_cycle_strip),
                    update_signpost,
                    update_guidance_text,
                    update_goal_line,
                    sync_tips_opt_in_card,
                    tips_opt_in_card_clicks,
                    tips_opt_in_card_keys,
                )
                    .chain(),
            );
    }
}

pub(crate) fn spawn_guidance_strip(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: ACTION_BAR.bottom(),
                    right: ACTION_BAR.right(),
                    width: Val::Px(520.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)),
                BorderColor::all(TITLE_BORDER.with_alpha(0.82)),
                crate::ui_frame::plate_frame(),
                Visibility::Visible,
            ),
            FirstSessionGuidanceStrip,
            crate::ui_theme::RaceChrome,
            HudSlab(ID_GUIDANCE),
        ))
        .with_children(|parent| {
            parent.spawn((
                (
Text::new(GuidanceObjective::MoveAround.prompt()),
TextFont { font_size: FontSize::Px(17.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                FirstSessionGuidanceText,
            ));
        });
}

pub(crate) fn card_line(prompt: &str) -> String {
    format!("{prompt}  · H hides")
}

/// LOOP-TEACH-1 — gather and refine first-use cues (appended after the door line).
pub const LOOP_GATHER_CUE: &str = "Your tree is ready · chop it for wood";
pub const LOOP_REFINE_CUE: &str = "Wood in hand · press Q to refine it";
/// COMBAT-SIGNPOST-1 — one line, once ever, pointing past the gate to the Sanctuary practice fight.
pub const SIGNPOST_LINE: &str = "Past the Stavehold gate · a practice fight";
pub const SIGNPOST_SECS: f64 = 45.0; // council default, from arming; Sherif may veto
pub const SIGNPOST_SAVE: &str = "powrush_signpost.json";
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct Signpost { pub seen: bool, pub until: Option<f64> }
pub fn signpost_showing(sign: &Signpost) -> bool { !sign.seen && sign.until.is_some() }
/// Arms once when `can_arm`; clears on arrival or timeout. Returns true once: the frame to save.
pub fn signpost_step(sign: &mut Signpost, now: f64, can_arm: bool, arrived: bool) -> bool {
    match (sign.seen, sign.until) {
        (false, None) if can_arm => sign.until = Some(now + SIGNPOST_SECS),
        (false, Some(until)) if arrived || now >= until => (sign.seen, sign.until) = (true, None),
        _ => return false,
    }
    sign.seen
}
pub fn decode_seen(raw: Option<&str>) -> bool { raw.and_then(|s| serde_json::from_str::<bool>(s.trim()).ok()).unwrap_or(false) }
fn load_signpost(mut sign: ResMut<Signpost>) { sign.seen = decode_seen(shared::user_persist::read_named(SIGNPOST_SAVE).ok().as_deref()); }
/// CAST-FIX-1 — OpenInventory onward while the lived card is up, or FreeExploration.
/// Sanctuary yard, no door line. Book-end dismiss does not block FreeExploration.
fn signpost_can_arm(guidance: &FirstSessionGuidance, place: PlaceId, in_yard: bool) -> bool {
    place == PlaceId::Sanctuary
        && in_yard
        && door_line_on_card(guidance).is_none()
        && ((!guidance.objective.is_first_minutes() && guidance.active && !guidance.dismissed)
            || guidance.objective == GuidanceObjective::FreeExploration)
}
fn update_signpost(
    time: Res<Time>,
    (door, travel, presence, nearby): (Option<Res<LaunchDoor>>, Option<Res<HexTravelState>>, Option<Res<SoftPresence>>, Option<Res<NearbyMercyNode>>),
    guidance: Res<FirstSessionGuidance>,
    mut sign: ResMut<Signpost>,
) {
    let (Some(travel), Some(presence)) = (travel, presence) else { return };
    let in_yard = door.as_deref().copied() == Some(LaunchDoor::InYard);
    let (place, p) = (travel.current, presence.position);
    let mut next = sign.clone();
    let save = signpost_step(&mut next, time.elapsed_secs_f64(), signpost_can_arm(&guidance, place, in_yard) && !nearby.as_ref().is_some_and(|n| n.in_range), place == PlaceId::Sanctuary && crate::combat_core::at_fight_home(place, p.x, p.z));
    if next != *sign { *sign = next; } // Clerk N1: write only on a real change, so the redraw gate stays quiet
    if save { save_signpost(); }
}
/// SIGNPOST-SAVE-WARN-1. True when the spent mark was written. False when the write failed (a `warn!` line, never player text).
fn save_signpost() -> bool {
    match shared::user_persist::write_named(SIGNPOST_SAVE, "true") {
        Ok(()) => true,
        Err(e) => { warn!(target: "powrush::signpost", "signpost write failed: {e}"); false }
    }
}

/// CARD FLESH-GUIDANCE-PLACE — spoken room while standing.
/// Threshold-near is Heartwood plus existing shelf reach, not a PlaceId.
fn stood_place_name(place: PlaceId, threshold_near: bool) -> &'static str {
    match place {
        PlaceId::Sanctuary => "Sanctuary",
        PlaceId::Depths => "Depths",
        PlaceId::Heartwood if threshold_near => "Threshold-near",
        PlaceId::Heartwood => "Heartwood",
        PlaceId::TheWell => "The Well",
        PlaceId::Taun => "TAUN",
        PlaceId::BroodSpire => "The Brood Spire",
        PlaceId::StalactiteCity => "Stalactite City",
    }
}

/// Place label when travel is already in the world. None until that state exists.
fn stood_place_label(
    travel: Option<&HexTravelState>,
    presence: Option<&SoftPresence>,
) -> Option<&'static str> {
    let travel = travel?;
    let near = presence.is_some_and(|body| {
        shared::threshold_shelf::threshold_use_in_reach(
            travel.current,
            body.position.x,
            body.position.z,
        )
    });
    Some(stood_place_name(travel.current, near))
}

/// CARD FLESH-GUIDANCE-PLACE — one existing sentence (the week-bill card)
/// may prefix the Place. Tend, week tons+restored, and Continue stay.
fn spoken_guidance(objective: &GuidanceObjective, place: Option<&str>) -> String {
    let prompt = objective.prompt();
    if *objective == GuidanceObjective::HourTwoHeld {
        if let Some(place) = place {
            return format!("{place} · {prompt}");
        }
    }
    prompt.to_string()
}

fn door_people_lines() -> String {
    HOUSE_PEOPLES
        .iter()
        .map(|people| format!("{} {}", people.as_str(), people.landing().landing_line()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// House live, one Tend, and no door crossed yet. Same gate as a cross.
fn cross_is_possible(guidance: &FirstSessionGuidance) -> bool {
    let already_crossed = guidance.people_landing.is_some()
        || guidance.gate_sealed
        || guidance.sealed_people.is_some();
    guidance.house_live
        && god_plane_doors_ignited(guidance.harvests_completed >= 1)
        && !already_crossed
}

/// CARD DOOR-LINE-NOT-EQ-1 — name each People and the existing landing.
/// Only while a cross is possible. E stays take and tend. Q plants the House.
/// Neither is the door key, and the line does not name them. No new key.
/// Cydruid stays the people name (`as_str`); human-in-frame stays on
/// [`HousePeople::people_line`]. Not a Title race select.
fn door_line_when_cross_possible(guidance: &FirstSessionGuidance) -> Option<String> {
    if !cross_is_possible(guidance) {
        return None;
    }
    Some(door_people_lines())
}

/// The lived card speaks the door line only while a cross is possible.
/// Skip House stays on its own sentence.
fn door_line_on_card(guidance: &FirstSessionGuidance) -> Option<String> {
    door_line_when_cross_possible(guidance)
}

/// CARD PT-QUEST1-1 Q-c — all three Mercy nodes are tended before the card moves on.
pub const MERCY_NODES_TO_TEND: u32 = 3;

/// 3D distance from `SoftPresence::position` (the origin when the body is
/// missing) to the nearest Mercy node. An empty query is not out of reach.
/// `HARVEST_REACH` is 2.85.
fn mercy_card_stamp(
    presence: Option<&SoftPresence>,
    nodes: &Query<&Transform, With<MercyHarvestNode>>,
) -> (bool, usize, bool) {
    let pos = presence.map(|body| body.position).unwrap_or(Vec3::ZERO);
    let mut count = 0usize;
    let mut best = f32::MAX;
    for transform in nodes.iter() {
        count += 1;
        let distance = transform.translation.distance(pos);
        if distance < best {
            best = distance;
        }
    }
    let out_of_reach = count > 0 && best > crate::mercy_harvest_nodes::HARVEST_REACH;
    (out_of_reach, count, presence.is_some())
}

fn lived_card_line(guidance: &FirstSessionGuidance, place: Option<&str>) -> String {
    lived_card_line_for(guidance, place, false, 0, None)
}
fn pad_row(o: &GuidanceObjective) -> &'static [(&'static str, crate::input::PadVerb)] {
    use crate::input::PadVerb::*; use GuidanceObjective::*;
    match o {
        MoveAround => &[("WASD", Move), ("Space", Jump), ("Shift", Sprint)],
        HarvestWithInteract | BindEscort | FreeExploration => &[("E", Use)],
        OpenInventory => &[("I", Satchel)], ShareAbundance => &[("R", Allocate), ("1", Flow), ("2", Reserve)],
        StepCharter => &[("Tab", Chart)], PlantHouse | PlantFabricator => &[("Q", SheetQ)],
        OpenLedger => &[("L", Ledger)], EmbassySeat => &[("E", Embassy)], _ => &[],
    }
}

pub(crate) fn loop_cue(g: &FirstSessionGuidance, w: Option<&WoodView>, y: Option<&FabricatorYard>, f: Option<&FactoryYard>, h: Option<&HourSacred>, place: Option<PlaceId>, realm: Option<u8>) -> Option<&'static str> {
    if g.dismissed || !g.active || g.objective.is_first_minutes() || !wood_live(place, realm) { return None; }
    let w = w?;
    if w.standing && w.unit == 0 { return Some(LOOP_GATHER_CUE); }
    if w.unit == 0 { return None; }
    let (y, f, h) = (y?, f?, h?);
    let fab = &y.fab;
    (fab.crate_stock == 0 && h.hex() != HexFlag::Peace && h.charter_skin_live() && f.factory.tutorial_complete() && fab.planted && fab.pack.repair && fab.pack.logi && fab.pack.unlocked()).then_some(LOOP_REFINE_CUE)
}

fn lived_card_line_for(
    guidance: &FirstSessionGuidance,
    place: Option<&str>,
    out_of_reach: bool,
    actual_nodes: usize,
    pad: Option<&shared::local_settings::LocalSettings>,
) -> String {
    if guidance.dismissed {
        return String::new();
    }
    let need = guidance.nodes_required();
    let approach_while_far = guidance.objective == GuidanceObjective::HarvestWithInteract
        && need > 0
        && actual_nodes > 0
        && out_of_reach;
    let mut spoken = if approach_while_far {
        GuidanceObjective::ApproachGlowingNode.prompt().to_string()
    } else {
        spoken_guidance(&guidance.objective, place)
    };
    if let Some(cfg) = pad { crate::input::apply_pad_tokens(&mut spoken, pad_row(&guidance.objective), cfg); }
    // CARD PT-QUEST1-1 H-Q4 — the 1/3 counter is formatted at draw time.
    // prompt() stays &'static str.
    if guidance.objective == GuidanceObjective::HarvestWithInteract && need > 0 {
        spoken = format!("{spoken} · {}/{need}", guidance.nodes_tended.min(need));
    }
    // GOALS-ALWAYS-1: the movement hint is just keys; "H hides" is told by the toast on the first H.
    let spoken = if guidance.objective == GuidanceObjective::MoveAround { spoken } else { card_line(&spoken) };
    match door_line_on_card(guidance) {
        Some(door) => format!("{spoken}\n{door}"),
        None => spoken,
    }
}

pub(crate) fn update_guidance_visibility(
    guidance: Res<FirstSessionGuidance>,
    bind: Option<Res<LivedHourBind>>,
    door: Res<LaunchDoor>,
    care: Option<Res<CareCycleOffer>>,
    epi: Option<Res<FirstHarvestEpiphany>>,
    nearby: Option<Res<NearbyMercyNode>>,
    time: Res<Time>,
    sign: Option<Res<Signpost>>,
    mut query: Query<&mut Visibility, With<FirstSessionGuidanceStrip>>,
    sanctuary: (
        Option<Res<crate::starting_quests::StartingQuestState>>,
        Option<Res<HexTravelState>>,
    ),
    settings: Option<Res<crate::local_settings::LocalSettingsState>>,
) {
    let hidden_by_bind = bind.map(|b| b.guidance_hidden).unwrap_or(false);
    // TIPS-OPT-IN-1: a fresh launch keeps gameplay tips off until the player opts in.
    // No settings resource (unit tests that never load settings) keeps the old visibility.
    let tips_off = settings.as_ref().is_some_and(|s| !s.inner.gameplay_tips_enabled());
    let in_yard = *door == LaunchDoor::InYard;
    let (care_strip, care_prompt) = action_bar_prompts_showing(
        care.as_deref(),
        epi.as_deref(),
        nearby.as_deref(),
        &guidance,
        time.elapsed_secs_f64(),
        hidden_by_bind,
        false, // TEND-FEEL-2: this strip keeps yielding as before; only the bottom prompt follows a foe
    );
    // CARD GUIDE-HIDES-AT-GLOW-1 — hide while the mercy node is in range.
    // Leaving range shows the strip again unless an existing hide reason
    // (outside yard, dismissed, guidance_hidden, r2_yields_to) still applies.
    // Does not write `dismissed` or `guidance_hidden`. Persists nothing.
    let hidden_at_glow = nearby.as_ref().is_some_and(|node| node.in_range);
    let signpost_up = sign.as_deref().is_some_and(signpost_showing);
    // SANCTUARY-GUIDE-SYNC-1 r3 (Core HOLD 7889663803): this strip is the second bottom-right "Walk to a glow"
    // surface (ApproachGlowingNode, or HarvestWithInteract while out of reach). Hide it while Sanctuary's
    // starting questline is open and no glow is in reach; other lines (WASD walk, ...) stay.
    let says_walk_to_glow = guidance.objective == GuidanceObjective::ApproachGlowingNode
        || (guidance.objective == GuidanceObjective::HarvestWithInteract
            && guidance.nodes_required() > 0
            && !nearby.as_ref().is_some_and(|node| node.in_range));
    let sanctuary_hides = !signpost_up
        && says_walk_to_glow
        && crate::hud_anchor_registry::sanctuary_quest_hides_care_prompt(
            sanctuary.0.as_deref(),
            sanctuary.1.as_deref(),
            nearby.as_deref(),
        );
    let show = in_yard
        && (signpost_up || (guidance.active && !guidance.dismissed))
        && !hidden_by_bind
        && !tips_off
        && !hidden_at_glow
        && !sanctuary_hides
        && !r2_yields_to(
            &ACTION_BAR,
            ID_GUIDANCE,
            &[(ID_CARE_STRIP, care_strip), (ID_CARE_PROMPT, care_prompt)],
        );
    for mut vis in &mut query {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// CARD UI-SCALE-SLABS-1 / HUD-SCALE-1 — guidance card type follows `text_scale` (11 px floor, upper cap lifted).
pub fn guidance_card_font_px(text_scale: f32) -> f32 {
    crate::ui_kit::scaled_px(17.0, text_scale)
}

/// HEARTWOOD-CALL-1. Interim copy; Sherif may veto. The route is in the line because pause hides the strip.
pub const HEARTWOOD_CALL: &str = "Heartwood calls · open the book, then Places, then Heartwood";

/// Book home, Sanctuary, one find owned, Heartwood still uncleared, and the signpost is down.
pub(crate) fn heartwood_call(
    g: &FirstSessionGuidance,
    hour: Option<&HourSacred>,
    travel: Option<&HexTravelState>,
    finds: Option<&FoundFinds>,
    diff: Option<&AreaDifficulty>,
    sign: Option<&Signpost>,
) -> bool {
    !g.dismissed
        && matches!(g.objective, GuidanceObjective::HourThreeHeld | GuidanceObjective::FreeExploration)
        && !sign.is_some_and(signpost_showing)
        && hour.is_some_and(|h| places_eligible(h.complete, h.hour_three_complete))
        && travel.is_some_and(|t| t.current == PlaceId::Sanctuary)
        && finds.is_some_and(|f| !f.names.is_empty() && f.pending.is_none())
        && diff.is_some_and(|d| d.clears[slot(PlaceId::Heartwood)] == 0)
}

pub(crate) fn update_guidance_text(
    guidance: Res<FirstSessionGuidance>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    settings: Option<Res<LocalSettingsState>>,
    wood: Option<Res<WoodView>>,
    yard: Option<Res<FabricatorYard>>,
    factory: Option<Res<FactoryYard>>,
    hour: Option<Res<HourSacred>>,
    mut call: (Option<Res<FoundFinds>>, Option<Res<AreaDifficulty>>, Query<(), With<Gamepad>>, Local<Option<bool>>),
    realm: Option<Res<SoftPlayerRealm>>,
    mut last_place: Local<Option<&'static str>>,
    mut last_loop: Local<Option<Option<&'static str>>>,
    mut query: Query<(&mut Text, &mut TextFont), With<FirstSessionGuidanceText>>,
    sign: Option<Res<Signpost>>,
    nodes: Query<&Transform, With<MercyHarvestNode>>,
    mut last_mercy: Local<Option<(bool, usize, bool)>>,
) {
    let place = stood_place_label(travel.as_deref(), presence.as_deref());
    let place_changed = *last_place != place;
    let card_px = settings
        .as_ref()
        .map(|state| guidance_card_font_px(state.inner.text_scale))
        .unwrap_or(17.0);
    let settings_changed = settings
        .as_ref()
        .map(|state| state.is_changed())
        .unwrap_or(false);
    let font_differs = query.iter().any(|(_, font)| match font.font_size {
        FontSize::Px(current) => (current - card_px / 1.2).abs() > 0.01,
        _ => true,
    });
    let sign_changed = sign.as_ref().is_some_and(|s| s.is_changed());
    let mercy_now = mercy_card_stamp(presence.as_deref(), &nodes);
    let (out_of_reach, actual_nodes, _) = mercy_now;
    let mercy_changed = *last_mercy != Some(mercy_now);
    let travel_place = travel.as_ref().map(|t| t.current);
    let realm_id = realm.as_ref().map(|r| r.current).unwrap_or(None);
    let gathered = loop_cue(&guidance, wood.as_deref(), yard.as_deref(), factory.as_deref(), hour.as_deref(), travel_place, realm_id);
    let cue = gathered.or(heartwood_call(&guidance, hour.as_deref(), travel.as_deref(), call.0.as_deref(), call.1.as_deref(), sign.as_deref()).then_some(HEARTWOOD_CALL));
    let loop_changed = *last_loop != Some(cue);
    // Record on every path, including the quiet return, the signpost
    // override, and dismissal. The next range check compares this tuple.
    *last_mercy = Some(mercy_now);
    *last_loop = Some(cue);
    let pad_on = !call.2.is_empty();
    let pad_changed = std::mem::replace(&mut *call.3, Some(pad_on)) != Some(pad_on);
    if !guidance.is_changed()
        && !place_changed
        && !settings_changed
        && !font_differs
        && !sign_changed
        && !mercy_changed
        && !loop_changed
        && !pad_changed
    {
        return;
    }
    let pad_cfg = pad_on.then(|| settings.as_ref().map(|s| &s.inner)).flatten();
    let cue_swap = (cue == Some(LOOP_REFINE_CUE)).then(|| pad_cfg.and_then(|c| crate::input::pad_hint(crate::input::PadVerb::SheetQ, c)).map(|h| LOOP_REFINE_CUE.replacen('Q', h, 1))).flatten();
    let cue = cue_swap.as_deref().or(cue);
    *last_place = place;
    let showing = sign.as_deref().is_some_and(signpost_showing);
    let mut prompt = if showing {
        card_line(SIGNPOST_LINE)
    } else {
        lived_card_line_for(&guidance, place, out_of_reach, actual_nodes, pad_cfg)
    };
    if !showing {
        if let Some(cue) = cue {
            if !prompt.is_empty() { prompt.push('\n'); }
            prompt.push_str(cue);
        }
    }
    for (mut text, mut font) in &mut query {
        match font.font_size {
            FontSize::Px(current) if (current - card_px / 1.2).abs() <= 0.01 => {}
            _ => font.font_size = FontSize::Px(card_px / 1.2),
        }
        if text.as_str() != prompt {
            **text = prompt.clone();
        }
    }
}

/// GOALS-ALWAYS-1 — the one line the first H says, on the Pulse. Proposed words, for Sherif's veto.
pub const H_TOAST: &str = "Hidden. Press H to show it again.";
const H_TOAST_SECS: f64 = 4.0;

/// GOALS-ALWAYS-1 — the Now card's goal line: the first open goal's title, and "J Goals" beside it once the first tend is done.
/// Empty outside the yard or with no goal waiting. Only the Now card reads it.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct GoalLine(pub String);

pub(crate) fn update_goal_line(
    mut line: ResMut<GoalLine>,
    door: Option<Res<LaunchDoor>>,
    saved: Option<Res<crate::reveal::RevealState>>,
    state: crate::abundance_journey_echo::GoalState,
    starting_quests: Option<Res<crate::starting_quests::StartingQuestState>>,
) {
    use crate::reveal::{effective, shown, Element};
    let in_yard = door.as_deref().copied() == Some(LaunchDoor::InYard);
    let (tends, hours) = state.guidance.as_deref().map_or((0, false), |g| (g.harvests_completed, g.hour_three_held));
    let rung = effective(saved.as_deref(), in_yard, tends, hours);
    let next = if in_yard && shown(Element::NowCard, rung) {
        let snap = state.snapshot();
        starting_quests
            .as_deref()
            .and_then(|sq| sq.hud_tracker_line(snap.place))
            .or_else(|| crate::goals_book::current_goal_title(&snap))
            .map(|t| crate::abundance_journey_echo::goal_line(&t, shown(Element::GoalsKey, rung)))
            .unwrap_or_default()
    } else { String::new() };
    if line.0 != next { line.0 = next; }
}

/// The plates that capture keys (the same four toggle_transporters reads).
type KeyCapture<'w> = (Option<Res<'w, LaunchDoor>>, Option<Res<'w, crate::title_screen::HouseLabel>>, Option<Res<'w, crate::licences_screen::LicencesScreen>>, Option<Res<'w, crate::hex_travel::PlacesPlate>>);

/// GOALS-ALWAYS-1 — H is a reversible toggle. It flips `guidance_hidden` (the prompts, the want clause and the care prompts go quiet), never the goal line,
/// the goal or the waypoint, and a second press brings everything back. The first H on a save says how to undo it, once.
pub(crate) fn handle_guidance_dismiss_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    bind: Option<ResMut<LivedHourBind>>,
    time: Option<Res<Time>>,
    mut told: (Option<ResMut<crate::reveal::RevealState>>, Option<ResMut<FirstHarvestEpiphany>>),
    ctx: KeyCapture,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
) {
    // Same gate as its sibling key handlers (toggle_transporters): an H typed into a field or pressed over a capturing plate does nothing and spends no toast.
    if crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || edit.as_deref().is_some_and(|e| e.active) || !keyboard.just_pressed(KeyCode::KeyH) {
        return;
    }
    let Some(mut bind) = bind else { return };
    bind.toggle_guidance();
    if !bind.guidance_hidden {
        // Shown again: the "Hidden. Press H…" toast has done its job, so it goes with the second press.
        if let Some(epi) = told.1.as_mut().filter(|e| e.pulse_line == H_TOAST) {
            crate::combat_core::set_pulse(epi, String::new(), 0.0);
        }
        return;
    }
    let first = told.0.as_mut().is_none_or(|r| !std::mem::replace(&mut r.h_told, true));
    if let (true, Some(epi)) = (first, told.1.as_mut()) {
        crate::combat_core::set_pulse(epi, H_TOAST.to_string(), time.map_or(0.0, |t| t.elapsed_secs_f64()) + H_TOAST_SECS);
    }
}

/// CARD GUIDANCE-WALK-BODY-1 — fastest real horizontal step is mounted sprint.
/// `SPRINT` (5.4) is `client/src/human_presence.rs` L76. The mount multiplier
/// 1.28 is `human_presence.rs` L777-778. 5.4 × 1.0 × 1.28 ≈ 6.91 m/s, so 2×
/// SPRINT never clips a real step.
const GUIDE_STEP_CAP_MPS: f32 = 5.4 * 2.0;

/// Horizontal metres since the previous sample. Y is not an argument.
///
/// Locomotion is FixedUpdate at 60 Hz (`apply_locomotion`,
/// `human_presence.rs` L548; `SIM_HZ` in `feel_move.rs` L15). This tracker
/// stays on Update, so `dt` is the render frame. One frame can carry this
/// render interval plus one fixed tick of motion. The cap is
/// `(dt + fixed_dt)` times [`GUIDE_STEP_CAP_MPS`].
///
/// Returns 0 when `prev` is missing, when `dt + fixed_dt` is not positive,
/// or when the XZ step exceeds that cap (teleport, landing wake, garden bounce).
pub(crate) fn body_step_xz(prev: Option<Vec2>, now: Vec2, dt: f32, fixed_dt: f32) -> f32 {
    let Some(prev) = prev else {
        return 0.0;
    };
    let window = dt + fixed_dt;
    if window <= 0.0 {
        return 0.0;
    }
    let step = now.distance(prev);
    if step > GUIDE_STEP_CAP_MPS * window {
        0.0
    } else {
        step
    }
}

pub(crate) fn track_simple_progress_signals(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut guidance: ResMut<FirstSessionGuidance>,
    time: Res<Time>,
    fixed_time: Option<Res<Time<Fixed>>>,
    nearby: Option<Res<NearbyMercyNode>>,
    bind: Option<Res<LivedHourBind>>,
    hour: Option<Res<HourSacred>>,
    ledger: Option<Res<LedgerYard>>,
    fab: Option<Res<FabricatorYard>>,
    embassy: Option<Res<EmbassyYard>>,
    presence: Option<Res<SoftPresence>>,
    mut last_xz: Local<Option<Vec2>>,
    nodes: Query<&MercyHarvestNode>,
    inv: Option<Res<crate::human_inventory::HumanInventory>>,
) {
    if guidance.dismissed {
        return;
    }
    let tended = nodes.iter().filter(|node| node.harvests > 0).count() as u32;
    guidance.nodes_tended = guidance.nodes_tended.max(tended);
    guidance.nodes_present = nodes.iter().count() as u32;

    if let Some(body) = presence.as_deref() {
        let now = Vec2::new(body.position.x, body.position.z);
        let fixed_dt = fixed_time
            .as_deref()
            .map(|clock| clock.timestep().as_secs_f32())
            .unwrap_or(0.0);
        guidance.moved_distance += body_step_xz(*last_xz, now, time.delta_secs(), fixed_dt);
        *last_xz = Some(now);
    }

    if keyboard.just_pressed(KeyCode::KeyI) || inv.is_some_and(|i| i.open) {
        guidance.inventory_opened = true;
    }

    if let Some(near) = nearby {
        guidance.near_glow = near.in_range;
    }

    if let Some(bind) = bind.as_deref() {
        let taken = bind.satchel_count() as u32
            + bind.hour.allocation.flow
            + bind.hour.allocation.reserve;
        if taken > guidance.harvests_completed {
            guidance.harvests_completed = taken;
        }
        if bind.hour.allocation.flow + bind.hour.allocation.reserve > 0 {
            guidance.shared_abundance = true;
        }
    }

    if let Some(hour) = hour {
        if hour.hex() != HexFlag::Peace {
            guidance.ridge_stepped = true;
        }
        if hour.charter_skin_live() {
            guidance.house_live = true;
        }
        if hour.complete {
            guidance.hour_two_held = true;
        }
        if hour.hour_three_complete {
            guidance.hour_three_held = true;
        }
    }

    if let Some(ledger) = ledger {
        if ledger.sash_open {
            guidance.ledger_open = true;
        }
        if ledger
            .board
            .open()
            .map(|c| c.state == ContractState::Settled)
            .unwrap_or(false)
        {
            guidance.hour_two_held = true;
        }
    }


    if let Some(fab) = fab {
        if fab.fab.pack.unlocked() {
            guidance.proof_pack = true;
        }
    }
    if let Some(embassy) = embassy {
        if embassy.embassy.seated {
            guidance.embassy_seated = true;
        }
    }
    guidance.resume_from_pack();
    guidance.advance_if_ready();

    if guidance.objective == GuidanceObjective::HourTwoHeld
        || guidance.objective == GuidanceObjective::HourThreeHeld
        || guidance.objective == GuidanceObjective::FreeExploration
    {
        guidance.free_since += time.delta_secs();
        if guidance.objective == GuidanceObjective::HourTwoHeld && guidance.free_since > 6.0 {
            guidance.objective = GuidanceObjective::PlantFabricator;
            guidance.free_since = 0.0;
        } else if guidance.objective == GuidanceObjective::HourThreeHeld && guidance.free_since > 6.0 {
            guidance.objective = GuidanceObjective::FreeExploration;
            guidance.free_since = 0.0;
        } else if guidance.objective == GuidanceObjective::FreeExploration && guidance.free_since > 8.0
        {
            // CARD HOUR-CARD-END-1 — this branch only. H hush does not persist.
            guidance.dismiss();
            if let Some(bind) = bind.as_deref() {
                bind.persist();
            }
        }
    }
}

pub fn credit_harvest(guidance: &mut FirstSessionGuidance) {
    guidance.harvests_completed = guidance.harvests_completed.saturating_add(1);
    guidance.advance_if_ready();
}

pub fn credit_epiphany(guidance: &mut FirstSessionGuidance) {
    guidance.epiphany_felt = true;
    guidance.advance_if_ready();
}

pub fn credit_share(guidance: &mut FirstSessionGuidance) {
    guidance.shared_abundance = true;
    guidance.advance_if_ready();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tended() -> FirstSessionGuidance {
        FirstSessionGuidance { objective: GuidanceObjective::OpenInventory, ..Default::default() }
    }

    fn loop_teach_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<FirstSessionGuidance>().init_resource::<Signpost>().init_resource::<WoodView>()
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        app
    }

    fn refine_gate() -> (HourSacred, shared::vertical_factory::VerticalFactory, shared::fabricator::Fabricator) {
        use crate::hour_sacred::{try_mark_hour_two_held, try_plant_house, try_ridge_tab};
        let mut hour = HourSacred::default();
        let mut fac = shared::vertical_factory::VerticalFactory::default();
        assert!(try_ridge_tab(&mut hour, true) && try_plant_house(&mut hour, &mut fac) && try_mark_hour_two_held(&mut hour, true, true));
        while !fac.tutorial_complete() && fac.advance() != "unfounded" {}
        let mut fab = shared::fabricator::Fabricator::default();
        for _ in 0..3 { let _ = fab.craft_next(); }
        (hour, fac, fab)
    }

    fn tick2(app: &mut App) { app.update(); app.update(); }

    fn paint_loop(app: &mut App, obj: GuidanceObjective, wood: WoodView) -> String {
        use bevy::ecs::system::RunSystemOnce;
        {
            let mut g = app.world_mut().resource_mut::<FirstSessionGuidance>();
            (g.objective, g.active, g.dismissed) = (obj, true, false);
        }
        *app.world_mut().resource_mut::<WoodView>() = wood;
        app.world_mut().run_system_once(spawn_guidance_strip).ok();
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        guidance_card_section(app).1
    }

    /// LT1 — gather cue text + ruled absences.
    #[test]
    fn loop_teach_lt1_gather_cue() {
        use bevy::ecs::system::RunSystemOnce;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("lt1");
        let mut app = loop_teach_app();
        let body = card_line(GuidanceObjective::OpenInventory.prompt());
        const RIPE: WoodView = WoodView { unit: 0, standing: true };
        assert_eq!(paint_loop(&mut app, GuidanceObjective::OpenInventory, RIPE), format!("{body}\n{LOOP_GATHER_CUE}"));
        let place = |a: &mut App, p: PlaceId| a.world_mut().resource_mut::<HexTravelState>().current = p;
        let miss = |a: &mut App, o: GuidanceObjective, w: WoodView| !paint_loop(a, o, w).contains(LOOP_GATHER_CUE);
        for p in [PlaceId::Heartwood, PlaceId::Depths] {
            place(&mut app, p);
            assert!(miss(&mut app, GuidanceObjective::OpenInventory, RIPE));
        }
        place(&mut app, PlaceId::Sanctuary);
        assert!(miss(&mut app, GuidanceObjective::OpenInventory, WoodView { unit: 0, standing: false }));
        assert!(miss(&mut app, GuidanceObjective::MoveAround, RIPE));
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismiss();
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        assert!(!guidance_card_section(&mut app).1.contains(LOOP_GATHER_CUE));
        app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(2) });
        assert!(miss(&mut app, GuidanceObjective::OpenInventory, RIPE));
        let _dir = std::fs::remove_dir_all(&dir);
    }

    /// LT3 — refine cue never promises a refused Q.
    #[test]
    fn loop_teach_lt3_refine_honesty() {
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("lt3");
        let g = FirstSessionGuidance { objective: GuidanceObjective::PlantFabricator, ..Default::default() };
        const W: WoodView = WoodView { unit: 1, standing: false };
        let (hour, fac, fab) = refine_gate();
        let ready_f = FactoryYard { factory: fac };
        let idle = |steps: usize| {
            let mut x = shared::fabricator::Fabricator::default();
            for _ in 0..steps { let _ = x.craft_next(); }
            FabricatorYard { fab: x, bench_glow: 0.0 }
        };
        let no = |h: &HourSacred, y: &FabricatorYard, f: &FactoryYard| {
            assert_ne!(loop_cue(&g, Some(&W), Some(y), Some(f), Some(h), Some(PlaceId::Sanctuary), None), Some(LOOP_REFINE_CUE))
        };
        for (h, steps) in [(HourSacred::default(), 3), (hour.clone(), 0), (hour.clone(), 2)] { no(&h, &idle(steps), &ready_f); }
        no(&hour, &idle(3), &FactoryYard { factory: shared::vertical_factory::VerticalFactory::default() });
        let mut stocked = fab.clone();
        stocked.crate_stock = 1;
        no(&hour, &FabricatorYard { fab: stocked, bench_glow: 0.0 }, &ready_f);
        let _dir = std::fs::remove_dir_all(&dir);
    }

    /// LT4 — signpost replaces the whole card.
    #[test]
    fn loop_teach_lt4_signpost_precedence() {
        use bevy::ecs::system::RunSystemOnce;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("lt4");
        let mut app = loop_teach_app();
        app.insert_resource(LaunchDoor::InYard).insert_resource(SoftPresence::default()).insert_resource(NearbyMercyNode::default());
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
        *app.world_mut().resource_mut::<WoodView>() = WoodView { unit: 0, standing: true };
        app.world_mut().run_system_once(spawn_guidance_strip).unwrap();
        app.world_mut().run_system_once(update_signpost).unwrap();
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        assert_eq!(guidance_card_section(&mut app).1, card_line(SIGNPOST_LINE));
        *app.world_mut().resource_mut::<Signpost>() = Signpost { seen: true, until: None };
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        assert!(guidance_card_section(&mut app).1.contains(LOOP_GATHER_CUE));
        let _dir = std::fs::remove_dir_all(&dir);
    }

    /// LT5 — cue stamp redraws after real ticks; quiet paths skip Text writes.
    #[test]
    fn loop_teach_lt5_redraw_stamp() {
        use bevy::ecs::system::RunSystemOnce;
        #[derive(Resource, Default)] struct Lt5Writes(u32);
        fn lt5_count(q: Query<(), (Changed<Text>, With<FirstSessionGuidanceText>)>, mut n: ResMut<Lt5Writes>) { n.0 += q.iter().count() as u32; }
        let mut app = loop_teach_app();
        app.init_resource::<Lt5Writes>().add_systems(Update, (update_guidance_text, lt5_count).chain());
        app.world_mut().run_system_once(spawn_guidance_strip).unwrap();
        let quiet = |a: &mut App| { a.world_mut().resource_mut::<Lt5Writes>().0 = 0; tick2(a); assert_eq!(a.world().resource::<Lt5Writes>().0, 0); };
        let redraw = |a: &mut App| { a.world_mut().resource_mut::<Lt5Writes>().0 = 0; tick2(a); assert!(a.world().resource::<Lt5Writes>().0 > 0); };
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
        *app.world_mut().resource_mut::<WoodView>() = WoodView { unit: 0, standing: true };
        redraw(&mut app);
        assert!(guidance_card_section(&mut app).1.contains(LOOP_GATHER_CUE));
        quiet(&mut app);
        *app.world_mut().resource_mut::<WoodView>() = WoodView { unit: 1, standing: false };
        redraw(&mut app);
        quiet(&mut app);
        let (hour, fac, fab) = refine_gate();
        app.insert_resource(hour).insert_resource(FactoryYard { factory: fac }).insert_resource(FabricatorYard { fab, bench_glow: 0.0 });
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::PlantFabricator;
        app.world_mut().resource_mut::<HourSacred>().complete = false;
        *app.world_mut().resource_mut::<WoodView>() = WoodView { unit: 0, standing: false };
        redraw(&mut app);
        assert!(!guidance_card_section(&mut app).1.contains(LOOP_REFINE_CUE));
        app.world_mut().resource_mut::<HourSacred>().complete = true;
        *app.world_mut().resource_mut::<WoodView>() = WoodView { unit: 1, standing: false };
        redraw(&mut app);
        assert!(guidance_card_section(&mut app).1.contains(LOOP_REFINE_CUE));
        quiet(&mut app);
    }

    /// LT6 — door then cue; glow hide unchanged.
    #[test]
    fn loop_teach_lt6_door_and_glow() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = loop_teach_app();
        app.insert_resource(LaunchDoor::InYard).insert_resource(NearbyMercyNode::default()).add_systems(Update, update_guidance_visibility);
        let mut g = app.world_mut().resource_mut::<FirstSessionGuidance>();
        (g.objective, g.house_live, g.harvests_completed) = (GuidanceObjective::OpenInventory, true, 1);
        let t = paint_loop(&mut app, GuidanceObjective::OpenInventory, WoodView { unit: 0, standing: true });
        let body = card_line(GuidanceObjective::OpenInventory.prompt());
        let door = door_people_lines();
        assert_eq!(t, format!("{body}\n{door}\n{LOOP_GATHER_CUE}"));
        let (i, j, k) = (t.find(&body).unwrap(), t.find(&door).unwrap(), t.find(LOOP_GATHER_CUE).unwrap());
        assert!(i < j && j < k);
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
    }

    #[test]
    fn signpost_shows_once_after_first_minutes() {
        let first = FirstSessionGuidance { objective: GuidanceObjective::MoveAround, ..tended() };
        assert!(!signpost_can_arm(&first, PlaceId::Sanctuary, true), "yields to walk, glow and tend");
        // CAST-FIX-1: OpenInventory onward arms; FreeExploration keeps the GF1 step path.
        assert!(signpost_can_arm(&tended(), PlaceId::Sanctuary, true), "OpenInventory onward arms");
        assert!(!signpost_can_arm(&tended(), PlaceId::Sanctuary, false) && !signpost_can_arm(&tended(), PlaceId::Heartwood, true));
        let free = FirstSessionGuidance { objective: GuidanceObjective::FreeExploration, ..tended() };
        let can = signpost_can_arm(&free, PlaceId::Sanctuary, true);
        let mut s = Signpost::default();
        assert!(can && !signpost_step(&mut s, 1.0, can, false) && signpost_showing(&s) && s.until == Some(1.0 + SIGNPOST_SECS));
        assert!(signpost_step(&mut s, 2.0, can, true) && !signpost_showing(&s));
        assert!(!signpost_step(&mut s, 3.0, can, false) && !signpost_showing(&s), "never re-arms");
        assert!(SIGNPOST_LINE.len() < 48 && card_line(SIGNPOST_LINE).starts_with(SIGNPOST_LINE));
        assert!(crate::hud_presets::hud_contrast_ratio(TITLE_TEXT_PRIMARY, TITLE_PLATE_BG) >= 3.0, "PRIMARY on PLATE (PULSE slab)");
    }

    #[test]
    fn cast_fix_signpost_arms_early_hour_one() {
        let y = |g: &FirstSessionGuidance| signpost_can_arm(g, PlaceId::Sanctuary, true);
        assert!(y(&tended()));
        assert!(!y(&FirstSessionGuidance { objective: GuidanceObjective::MoveAround, ..tended() })
            && !y(&FirstSessionGuidance { objective: GuidanceObjective::ApproachGlowingNode, ..tended() })
            && !y(&FirstSessionGuidance { objective: GuidanceObjective::HarvestWithInteract, ..tended() }));
        assert!(!signpost_can_arm(&tended(), PlaceId::Heartwood, true) && !signpost_can_arm(&tended(), PlaceId::Depths, true));
        assert!(!signpost_can_arm(&tended(), PlaceId::Sanctuary, false));
        assert!(!y(&FirstSessionGuidance { objective: GuidanceObjective::OpenInventory, house_live: true, harvests_completed: 1, ..Default::default() }));
        assert!(!y(&FirstSessionGuidance { objective: GuidanceObjective::OpenInventory, dismissed: true, active: false, ..Default::default() }));
        assert!(y(&FirstSessionGuidance { objective: GuidanceObjective::FreeExploration, dismissed: true, active: false, ..Default::default() }));
    }

    #[test]
    fn cast_fix_signpost_visible_first_session() {
        use bevy::ecs::system::RunSystemOnce;
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("cf2");
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstSessionGuidance>().init_resource::<Signpost>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence::default()).insert_resource(NearbyMercyNode::default());
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
        let world = app.world_mut();
        world.run_system_once(spawn_guidance_strip).unwrap();
        world.run_system_once(update_signpost).unwrap();
        world.run_system_once(update_guidance_text).unwrap();
        world.run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_card_section(&mut app).1, card_line(SIGNPOST_LINE));
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        let [fx, fz] = crate::combat_core::STAVEHOLD_FIGHT_HOME;
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(fx, 0.0, fz);
        app.world_mut().run_system_once(update_signpost).unwrap();
        assert!(dir.join(SIGNPOST_SAVE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cast_fix_signpost_waits_off_glow() {
        use bevy::ecs::system::RunSystemOnce;
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("cf3");
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<Signpost>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HexTravelState {
                current: PlaceId::Sanctuary,
            })
            .insert_resource(SoftPresence::default())
            .insert_resource(NearbyMercyNode {
                in_range: true,
                ..Default::default()
            });
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
        app.world_mut().run_system_once(update_signpost).unwrap();
        let sign = app.world().resource::<Signpost>();
        assert!(sign.until.is_none() && !signpost_showing(sign));
        assert!(!dir.join(SIGNPOST_SAVE).exists());
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.world_mut().run_system_once(update_signpost).unwrap();
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        let sign = app.world().resource::<Signpost>();
        assert!(signpost_showing(sign));
        assert_eq!(sign.until, Some(now + SIGNPOST_SECS));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn signpost_clears_on_arrival_or_timeout() {
        let ([x, z], at_fight_home) = (crate::combat_core::STAVEHOLD_FIGHT_HOME, crate::combat_core::at_fight_home);
        assert!(at_fight_home(PlaceId::Sanctuary, x, z) && !at_fight_home(PlaceId::Sanctuary, 0.0, -11.0), "the gate is not arrival");
        let mut s = Signpost::default();
        signpost_step(&mut s, 0.0, true, false);
        assert!(!signpost_step(&mut s, SIGNPOST_SECS - 0.1, true, false) && signpost_showing(&s));
        assert!(signpost_step(&mut s, SIGNPOST_SECS, true, false) && s.seen, "timeout clears");
    }

    #[test]
    fn signpost_never_rearms_in_a_new_session() {
        assert!(decode_seen(Some("true")) && !decode_seen(Some("garbage")) && !decode_seen(None));
        let mut s = Signpost { seen: decode_seen(Some("true")), until: None };
        assert!(!signpost_step(&mut s, 0.0, true, false) && !signpost_showing(&s));
    }

    #[test]
    fn signpost_leaves_the_heartwood_gate_unchanged() {
        use crate::combat_core::{at_fight_home, predator_present};
        assert!(!shared::hex_travel::places_eligible(true, false) && shared::hex_travel::places_eligible(true, true));
        assert!(predator_present(PlaceId::Heartwood) && !predator_present(PlaceId::Sanctuary));
        assert!(at_fight_home(PlaceId::Heartwood, -18.0, -18.0) && !at_fight_home(PlaceId::Depths, 0.0, -17.0));
        assert!(!signpost_can_arm(&tended(), PlaceId::Heartwood, true) && !signpost_can_arm(&tended(), PlaceId::Depths, true));
    }

    /// CARD GUIDE-FIGHT-1 / CAST-FIX-1 — GF4. OpenInventory onward and FreeExploration.
    #[test]
    fn guide_fight_gf4_not_open_inventory_yes_free_exploration() {
        let open = tended();
        let hour = FirstSessionGuidance { objective: GuidanceObjective::HourTwoHeld, ..tended() };
        let free = FirstSessionGuidance { objective: GuidanceObjective::FreeExploration, ..tended() };
        let free_dismissed = FirstSessionGuidance { objective: GuidanceObjective::FreeExploration, dismissed: true, active: false, ..Default::default() };
        let door_open = FirstSessionGuidance { objective: GuidanceObjective::OpenInventory, house_live: true, harvests_completed: 1, ..Default::default() };
        let door_free = FirstSessionGuidance {
            objective: GuidanceObjective::FreeExploration,
            house_live: true,
            harvests_completed: 1,
            ..Default::default()
        };
        assert!(signpost_can_arm(&open, PlaceId::Sanctuary, true), "OpenInventory onward");
        assert!(signpost_can_arm(&hour, PlaceId::Sanctuary, true), "past first minutes");
        assert!(signpost_can_arm(&free, PlaceId::Sanctuary, true), "FreeExploration");
        assert!(signpost_can_arm(&free_dismissed, PlaceId::Sanctuary, true), "dismissed FreeExploration");
        assert!(!signpost_can_arm(&free, PlaceId::Sanctuary, false));
        assert!(!signpost_can_arm(&free, PlaceId::Heartwood, true) && !signpost_can_arm(&free, PlaceId::Depths, true));
        assert!(!signpost_can_arm(&door_open, PlaceId::Sanctuary, true), "OpenInventory door line blocks");
        assert!(!signpost_can_arm(&door_free, PlaceId::Sanctuary, true), "FreeExploration door line blocks");
    }

    /// CARD GUIDE-FIGHT-1 — GF3. After the book-end dismiss the signpost can still arm and show, and H hides it.
    #[test]
    fn guide_fight_gf3_outlives_book_end_and_h_hides() {
        use bevy::ecs::system::RunSystemOnce;

        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("gf3");
        let mut app = hour_card_end_app(8.0);
        app.update();
        {
            let guidance = app.world().resource::<FirstSessionGuidance>();
            assert!(guidance.dismissed && !guidance.active, "HOUR-CARD-END still dismisses the lived card");
            assert_eq!(guidance.objective, GuidanceObjective::FreeExploration);
            assert!(signpost_can_arm(guidance, PlaceId::Sanctuary, true), "can arm after the book-end dismiss");
        }
        app.init_resource::<Signpost>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence::default());
        app.world_mut().run_system_once(spawn_guidance_strip).unwrap();
        app.world_mut().run_system_once(update_signpost).unwrap();
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert!(signpost_showing(app.world().resource::<Signpost>()));
        assert_eq!(guidance_card_section(&mut app).1, card_line(SIGNPOST_LINE));
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyH);
        app.world_mut().run_system_once(handle_guidance_dismiss_input).unwrap();
        app.world_mut().run_system_once(update_guidance_text).unwrap();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        // GOALS-ALWAYS-1: H hides the strip and keeps the signpost pending, so a second H brings it back.
        assert!(signpost_showing(app.world().resource::<Signpost>()));
        assert_eq!(guidance_card_section(&mut app).1, card_line(SIGNPOST_LINE));
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        assert!(!dir.join(SIGNPOST_SAVE).exists(), "H does not write powrush_signpost.json");
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyH);
            keys.clear();
            keys.press(KeyCode::KeyH);
        }
        app.world_mut().run_system_once(handle_guidance_dismiss_input).unwrap();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible, "the second H shows the signpost again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CARD GUIDE-FIGHT-1 — H3. A pre-card powrush_signpost.json still means spent at FreeExploration.
    #[test]
    fn pre_card_signpost_file_blocks_rearm_at_free_exploration() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("gf-h3");
        let path = dir.join(SIGNPOST_SAVE);
        std::fs::write(&path, "true").unwrap();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Signpost>()
            .add_systems(Startup, load_signpost);
        crate::test_env::single_thread(&mut app);
        app.update();
        let mut sign = app.world().resource::<Signpost>().clone();
        let free = FirstSessionGuidance { objective: GuidanceObjective::FreeExploration, ..Default::default() };
        assert!(sign.seen && signpost_can_arm(&free, PlaceId::Sanctuary, true));
        assert!(!signpost_step(&mut sign, 0.0, true, false) && !signpost_showing(&sign));
        assert_eq!(std::fs::read(&path).unwrap(), b"true");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// SSW1 — `save_signpost` says whether the spent mark was written: true after a write, false when the write failed
    /// (the failure is logged, not shown to the player).
    #[test]
    fn ssw1_save_signpost_reports_whether_it_wrote() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("ssw1");
        assert!(save_signpost(), "a good dir writes");
        assert_eq!(std::fs::read(dir.join(SIGNPOST_SAVE)).unwrap(), b"true");
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, b"a file, not a dir").unwrap();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, blocker.join("sub"));
        assert!(!save_signpost(), "a dir that cannot be made means no write");
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `S2`). A failed signpost write logs exactly one `powrush::signpost` warning; a good one logs none.
    #[test]
    fn lt2_save_signpost_warns_once_on_failure_and_never_on_success() {
        crate::test_env::failure_logs_once("lt2-signpost", "powrush::signpost", true, false, save_signpost);
    }

    #[test]
    fn guidance_card_font_follows_text_scale() {
        assert_eq!(guidance_card_font_px(1.0), 17.0);
        assert!((guidance_card_font_px(1.35) - 22.95).abs() < 1e-4);
        assert!((guidance_card_font_px(0.85) - 14.45).abs() < 1e-4);
        assert_eq!(guidance_card_font_px(0.1), 11.0);
        assert_eq!(guidance_card_font_px(5.0), 85.0);
    }

    /// CARD UI-SCALE-SLABS-1 — spawn stays 17px; one text-scale bump resizes
    /// the card and leaves the prompt string alone. Peace defaults, no disk.
    #[test]
    fn guidance_card_font_tracks_text_scale_bump() {
        use bevy::MinimalPlugins;
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_text);

        app.update();
        let (spawned_px, prompt) = guidance_card_section(&mut app);
        assert_eq!(spawned_px, 17.0 / 1.2);

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .bump_text_scale();
        let new_scale = app
            .world()
            .resource::<LocalSettingsState>()
            .inner
            .text_scale;
        app.update();

        let (font_px, after) = guidance_card_section(&mut app);
        assert_eq!(font_px, guidance_card_font_px(new_scale) / 1.2);
        assert_eq!(after, prompt);
    }

    // compiler-forced: removed World::iter_entities (deprecated since 0.17.0; the 0.17→0.18 guide does not name it).
    fn guidance_card_section(app: &mut App) -> (f32, String) {
        let mut fonts = app
            .world_mut()
            .query_filtered::<(&Text, &TextFont), With<FirstSessionGuidanceText>>();
        // LEAD-CLIPPY-2. The first card, read directly instead of a loop that always returns.
        let Some((text, font)) = fonts.iter(app.world()).next() else {
            panic!("guidance card text missing");
        };
        let FontSize::Px(size) = font.font_size else {
            panic!("guidance font size is {:?}", font.font_size);
        };
        (size, text.as_str().to_string())
    }

    #[test]
    fn hour_is_four_hands_then_ridge() {
        let mut g = FirstSessionGuidance::default();
        assert_eq!(g.objective, GuidanceObjective::MoveAround);
        g.moved_distance = 5.0;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::ApproachGlowingNode);
        g.near_glow = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::HarvestWithInteract);
        credit_harvest(&mut g);
        assert_eq!(g.objective, GuidanceObjective::OpenInventory);
        g.inventory_opened = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::ShareAbundance);
        credit_share(&mut g);
        assert_eq!(g.objective, GuidanceObjective::StepCharter);
    }

    /// Playtest H2-TAB: after allocate the card is *Tab the ridge*;
    /// Tab (ridge_stepped) advances to *Q plant a House stake*.
    #[test]
    fn h2_tab_after_allocate_card_is_plant_house() {
        let mut g = FirstSessionGuidance::default();
        g.objective = GuidanceObjective::ShareAbundance;
        g.shared_abundance = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::StepCharter);
        assert_eq!(g.objective.prompt(), "Tab once · the ridge opens");
        g.ridge_stepped = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::PlantHouse);
        assert_eq!(g.objective.prompt(), "Q plant a House stake");
    }

    /// Playtest H2-TAB: quit mid-ridge still skips WASD and names PlantHouse.
    #[test]
    fn h2_tab_resume_from_ridge_is_plant_house() {
        let mut g = FirstSessionGuidance::default();
        assert_eq!(g.objective, GuidanceObjective::MoveAround);
        g.ridge_stepped = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::PlantHouse);
    }

    #[test]
    fn hour_two_card_walks_to_held() {
        let mut g = FirstSessionGuidance::default();
        g.objective = GuidanceObjective::StepCharter;
        g.ridge_stepped = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::PlantHouse);
        g.house_live = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::OpenLedger);
        g.ledger_open = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::BindEscort);
        g.hour_two_held = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::HourTwoHeld);
        // Same-session: resume must not skip the Hour-two held card.
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::HourTwoHeld);
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::HourTwoHeld);
    }

    #[test]
    fn prompts_are_one_sentence() {
        for obj in [
            GuidanceObjective::MoveAround,
            GuidanceObjective::ApproachGlowingNode,
            GuidanceObjective::HarvestWithInteract,
            GuidanceObjective::OpenInventory,
            GuidanceObjective::ShareAbundance,
            GuidanceObjective::StepCharter,
            GuidanceObjective::PlantHouse,
            GuidanceObjective::OpenLedger,
            GuidanceObjective::BindEscort,
            GuidanceObjective::HourTwoHeld,
            GuidanceObjective::PlantFabricator,
            GuidanceObjective::EmbassySeat,
            GuidanceObjective::HourThreeHeld,
            GuidanceObjective::FreeExploration,
        ] {
            let p = obj.prompt();
            assert!(p.len() < 48, "{p} is a manifesto");
            assert!(!p.contains("Lattice"));
            assert!(!p.contains("Council"));
            assert!(!p.contains("Divine"));
        }
    }

    /// CARD PT-QUEST1-1 Q-d — one node tended 3× stays 1/3 (H-Q1); three nodes advance;
    /// resume still skips step 3 (H-Q2).
    #[test]
    fn harvest_step_counts_distinct_nodes_and_resume_skips_it() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<FirstSessionGuidance>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.add_systems(Update, track_simple_progress_signals);
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::HarvestWithInteract;
        let node = |harvests| MercyHarvestNode { name: "glow", climate_id: 0, vitality: 1.0, harvests, pulse: 0.0 };
        let first = app.world_mut().spawn(node(0)).id();
        app.world_mut().spawn_batch([node(0), node(0)]);
        app.world_mut().get_mut::<MercyHarvestNode>(first).unwrap().harvests = 3;
        app.update();
        let g = app.world().resource::<FirstSessionGuidance>();
        assert_eq!((g.nodes_tended, g.objective.clone()), (1, GuidanceObjective::HarvestWithInteract));
        assert!(lived_card_line(g, None).contains("E tend the glow · 1/3"));
        assert_eq!(g.objective.prompt(), "E tend the glow");
        let mut q = app.world_mut().query::<&mut MercyHarvestNode>();
        q.iter_mut(app.world_mut()).for_each(|mut n| n.harvests = n.harvests.max(1));
        app.update();
        assert_eq!(app.world().resource::<FirstSessionGuidance>().objective, GuidanceObjective::OpenInventory);
        let mut cold = FirstSessionGuidance { objective: GuidanceObjective::HarvestWithInteract, ..default() };
        (cold.hour_two_held, cold.house_live) = (true, true);
        cold.resume_from_pack();
        assert_eq!(cold.objective, GuidanceObjective::PlantFabricator);
        // R1 — two nodes present: counter reads n/2 and tending both advances.
        let mut two = FirstSessionGuidance { objective: GuidanceObjective::HarvestWithInteract, ..default() };
        (two.nodes_present, two.nodes_tended) = (2, 1);
        two.advance_if_ready();
        assert!(lived_card_line(&two, None).contains("E tend the glow · 1/2"));
        two.nodes_tended = 2;
        two.advance_if_ready();
        assert_eq!(two.objective, GuidanceObjective::OpenInventory);
    }

    #[test]
    fn h_dismisses() {
        let mut g = FirstSessionGuidance::default();
        g.dismiss();
        assert!(g.dismissed);
        assert!(!g.active);
    }

    #[test]
    fn hour_three_card_after_proof_pack() {
        let mut g = FirstSessionGuidance::default();
        g.objective = GuidanceObjective::PlantFabricator;
        g.proof_pack = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::EmbassySeat);
        g.embassy_seated = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::HourThreeHeld);
    }

    #[test]
    fn resume_held_skips_walk() {
        let mut g = FirstSessionGuidance::default();
        g.hour_two_held = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::PlantFabricator);
        g.proof_pack = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::EmbassySeat);
        g.embassy_seated = true;
        g.hour_three_held = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::HourThreeHeld);
    }

    /// Playtest H2-RESUME: rerun does not re-teach WASD when Hour two is held.
    #[test]
    fn h2_resume_does_not_reteach_wasd() {
        let mut g = FirstSessionGuidance::default();
        assert!(g.objective.prompt().contains("WASD"));
        g.hour_two_held = true;
        g.resume_from_pack();
        assert!(!g.objective.prompt().contains("WASD"));
        assert_eq!(g.objective, GuidanceObjective::PlantFabricator);
    }

    #[test]
    fn resume_house_skips_to_ledger() {
        let mut g = FirstSessionGuidance::default();
        g.house_live = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::OpenLedger);
    }

    #[test]
    fn playable_loop_soft_cues_stay_quiet() {
        let harvest_next = GuidanceObjective::OpenInventory.prompt();
        assert!(!harvest_next.contains("House"));
        assert!(harvest_next.len() < 48);

        let hour_two = GuidanceObjective::HourTwoHeld.prompt();
        assert!(hour_two.contains("week"));
        assert!(hour_two.contains("tons"));
        assert!(!hour_two.to_lowercase().contains("kill"));
        assert!(!hour_two.to_lowercase().contains("lethal"));
        assert!(hour_two.len() < 48);

        let after_book = GuidanceObjective::FreeExploration.prompt();
        assert!(after_book.contains("this hex admits harm") || after_book.contains("optional"));
        assert!(!after_book.to_lowercase().contains("combat"));
        assert!(after_book.len() < 48);

        let book = GuidanceObjective::HourThreeHeld.prompt();
        assert!(book.contains("book"));
        assert!(book.len() < 48);
    }

    /// CARD L1 SANCTUARY-WANT — prove-line: People + Want spoken in first minutes.
    #[test]
    fn first_minutes_speak_people_and_want() {
        let mut g = FirstSessionGuidance::default();
        assert!(g.objective.is_first_minutes());
        assert!(g.speaks_people_want());
        let line = first_minutes_people_want_line();
        assert!(line.contains(SANCTUARY_PEOPLE));
        assert!(line.contains(SANCTUARY_WANT));
        assert_eq!(line, "Human · the yard needs tending or the well goes quiet");
        // Hour 1 walk teaching stays on the card (0 new verbs).
        assert!(g.objective.prompt().contains("WASD"));
        g.moved_distance = 5.0;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::ApproachGlowingNode);
        assert!(g.speaks_people_want());
        g.near_glow = true;
        g.advance_if_ready();
        assert_eq!(g.objective, GuidanceObjective::HarvestWithInteract);
        assert!(g.speaks_people_want());
        credit_harvest(&mut g);
        assert_eq!(g.objective, GuidanceObjective::OpenInventory);
        assert!(!g.objective.is_first_minutes());
        assert!(!g.speaks_people_want());
    }

    /// CARD L2-REPLAY — stranger without House stays Peace default.
    #[test]
    fn stranger_without_house_stays_peace_default_dress() {
        let g = FirstSessionGuidance::default();
        assert!(!g.house_live);
        assert!(g.wears_peace_default_dress());
        assert!(g.house_dress_token().is_none());
        // First minutes still People+Want (L1); no race lobby / dress token yet.
        assert!(g.speaks_people_want());
        assert!(g.objective.prompt().contains("WASD"));
    }

    /// CARD L2-REPLAY — House live lands one dress token / people tint.
    /// Card stays Ledger (not a Title create / race lobby).
    #[test]
    fn house_live_lands_one_dress_token() {
        let mut g = FirstSessionGuidance::default();
        g.house_live = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::OpenLedger);
        assert_eq!(g.house_dress_token(), Some(HOUSE_PEOPLE_TINT));
        assert!(!g.wears_peace_default_dress());
        assert_eq!(g.objective.prompt(), "L opens the Ledger");
        assert!(!g.objective.prompt().to_lowercase().contains("race"));
        assert!(!g.objective.prompt().to_lowercase().contains("lobby"));
    }

    /// CARD L1 SANCTUARY-WANT — H hush still works after People + Want.
    #[test]
    fn h_hush_still_works_after_people_want() {
        let mut g = FirstSessionGuidance::default();
        assert!(g.speaks_people_want());
        g.dismiss();
        assert!(g.dismissed);
        assert!(!g.active);
        assert!(!g.speaks_people_want());
        g.advance_if_ready();
        assert!(g.dismissed);
        assert!(!g.speaks_people_want());
        // World still owns the Want line; the card just hushes.
        assert_eq!(
            first_minutes_people_want_line(),
            "Human · the yard needs tending or the well goes quiet"
        );
    }

    /// CARD L1 GARDEN-WANT — prove-line: Want on Garden / boot plane, no Sanctuary dirt.
    #[test]
    fn garden_boot_speaks_want_without_sanctuary_dirt() {
        let spoken = garden_boot_want_line(true, false).expect("Want on Garden boot");
        assert_eq!(spoken, first_minutes_people_want_line());
        assert_eq!(GARDEN_PEOPLE, SANCTUARY_PEOPLE);
        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        assert!(spoken.contains(GARDEN_PEOPLE));
        assert!(spoken.contains(GARDEN_WANT));
        assert_eq!(spoken, "Human · the yard needs tending or the well goes quiet");
        assert!(spoken.contains("tend"));
        assert!(spoken.contains("the well goes quiet"));
        // Cite only — People stays Human; no fifth Place named on the boot line.
        assert!(!spoken.contains("Sanctuary"));
        assert!(!spoken.contains("Heartwood"));
        assert!(!spoken.contains("Market"));
        // Not on the boot plane → Garden line stays silent (0 new Places / no dirt required).
        assert!(garden_boot_want_line(false, false).is_none());
        // 0 new verbs — WASD / E stay the hands; this line is Want speech only.
        assert!(!spoken.contains("WASD"));
        assert!(!spoken.contains("Tab"));
        assert!(!spoken.contains("Q plant"));
    }

    /// CARD L1 GARDEN-WANT — H hush still works on the Garden / boot plane.
    #[test]
    fn garden_boot_h_hush_still_works() {
        let mut g = FirstSessionGuidance::default();
        assert!(g.speaks_people_want());
        assert!(garden_boot_want_line(true, !g.speaks_people_want()).is_some());
        g.dismiss();
        assert!(g.dismissed);
        assert!(!g.active);
        assert!(!g.speaks_people_want());
        assert!(garden_boot_want_line(true, !g.speaks_people_want()).is_none());
        g.advance_if_ready();
        assert!(g.dismissed);
        assert!(garden_boot_want_line(true, !g.speaks_people_want()).is_none());
        // Retargeted constants survive hush — the plane just stops speaking.
        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        assert_eq!(
            first_minutes_people_want_line(),
            "Human · the yard needs tending or the well goes quiet"
        );
    }

    /// CARD L2 HOUSE-PEOPLE-GATES — House offers five Peoples; card stays Ledger.
    /// Not the #459 dress-token prove-line. Hour 2 walk unchanged.
    #[test]
    fn house_live_offers_five_peoples_card_stays_ledger() {
        let mut g = FirstSessionGuidance::default();
        assert!(g.stays_light_peace());
        assert!(g.house_people_offer().is_none());
        assert!(!g.offers_five_peoples());
        g.house_live = true;
        g.resume_from_pack();
        assert_eq!(g.objective, GuidanceObjective::OpenLedger);
        assert_eq!(g.objective.prompt(), "L opens the Ledger");
        assert!(g.offers_five_peoples());
        assert!(!g.stays_light_peace());
        let offer = g.house_people_offer().expect("five Peoples after House");
        assert_eq!(offer, HOUSE_PEOPLES);
        assert_eq!(offer.len(), 5);
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        assert!(!g.objective.prompt().to_lowercase().contains("race"));
        assert!(!g.objective.prompt().to_lowercase().contains("lobby"));
        for people in offer {
            assert!(!people.people_line().contains("Sanctuary tint"));
            assert!(!people.people_line().contains("dress token"));
        }
        assert_eq!(L2_MESH_BUDGET, 0);
        assert_eq!(L2_ASSET_BUDGET_CITE, "docs/ASSET_BUDGET_COURT.md");
    }

    /// CARD L2 — skip House stays light / Peace; doors dark until one Tend;
    /// crossing is one-way this session. Human → Sanctuary yard.
    #[test]
    fn skip_house_stays_light_doors_ignite_after_tend() {
        let _env = crate::test_env::lock();
        let mut g = FirstSessionGuidance::default();
        assert!(g.stays_light_peace());
        assert!(!g.god_plane_doors_ignited());
        let mut crossed = None;
        let mut travel = HexTravelState {
            current: shared::hex_travel::PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        assert!(g
            .try_cross_people_door(
                &mut crossed,
                HousePeople::Human,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .is_none());
        credit_harvest(&mut g);
        assert!(g.god_plane_doors_ignited());
        assert!(
            g.try_cross_people_door(
                &mut crossed,
                HousePeople::Human,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .is_none(),
            "Tend alone does not cross — skip House stays light"
        );
        g.house_live = true;
        let land = g
            .try_cross_people_door(
                &mut crossed,
                HousePeople::Human,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .expect("House + Tend opens one door");
        assert_eq!(land, PeopleLanding::SanctuaryYard);
        assert_eq!(land.landing_line(), "Sanctuary yard");
        assert!(
            g.try_cross_people_door(
                &mut crossed,
                HousePeople::Draek,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .is_none(),
            "crossing is one-way this session"
        );
        assert_eq!(crossed, Some(HousePeople::Human));
        assert_eq!(
            HousePeople::Draek.landing().landing_line(),
            "Depths (teal way-home)"
        );
        assert_eq!(
            HousePeople::Ambrosian.landing().place_name(),
            "Sanctuary"
        );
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

    fn l5_first_session_land(
        house: bool,
        tend: bool,
        people: HousePeople,
        start: shared::hex_travel::PlaceId,
        mut presence: Option<&mut SoftPresence>,
    ) -> (Option<PeopleLanding>, shared::hex_travel::PlaceId) {
        let _env = crate::test_env::lock();
        let mut g = FirstSessionGuidance::default();
        g.house_live = house;
        if tend {
            g.harvests_completed = 1;
        }
        let mut travel = HexTravelState { current: start };
        let mut bind = l5_demo_bind();
        let mut crossed = None;
        let land = g.try_cross_people_door(
            &mut crossed,
            people,
            &mut travel,
            &mut bind,
            None,
            presence.as_deref_mut(),
        );
        (land, travel.current)
    }

    /// CARD L5 — skip House first-session garden cross → none, PlaceId unchanged.
    #[test]
    fn l5_skip_house_garden_cross_none_place_id_unchanged() {
        use shared::hex_travel::PlaceId;
        let start = PlaceId::Sanctuary;
        let (land, now) = l5_first_session_land(false, true, HousePeople::Human, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
        let g = FirstSessionGuidance::default();
        assert!(g.stays_light_peace());
        let (land, now) = l5_first_session_land(true, false, HousePeople::Draek, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
    }

    /// CARD L5 — Human first-session garden cross → Sanctuary + Sanctuary Prime dress.
    #[test]
    fn l5_human_garden_cross_sanctuary_prime_dress() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(dress_token_for_place(now), "Sanctuary Prime");
    }

    /// CARD L5 — Cydruid → Heartwood + Verdant Heartwood + people_line human-in-frame.
    #[test]
    fn l5_cydruid_garden_cross_heartwood_verdant_human_in_frame() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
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
        let (land, now) = l5_first_session_land(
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

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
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
            l5_first_session_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(now, HousePeople::Human.landing().place_id());
        assert_eq!(dress_token_for_place(now), "Sanctuary Prime");
    }

    /// CARD L5 — Title chrome strings still Play / Continue / Settings.
    #[test]
    fn l5_title_chrome_play_continue_settings() {
        use crate::title_screen::{
            l2_title_chrome_holds, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
    }

    /// CARD L5 — STEWARD_ONLINE_YES stays false.
    #[test]
    fn l5_steward_online_yes_stays_false() {
        use shared::persona::STEWARD_ONLINE_YES;
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    /// Comfort Low is mesh LOD + larger text_scale — Garden Want stays words.
    #[test]
    fn garden_boot_comfort_low_keeps_want_readable() {
        use shared::local_settings::{GraphicsPreset, LocalSettings};
        let spoken = garden_boot_want_line(true, false).expect("Want on Garden boot");
        assert!(spoken.contains("Human"));
        assert!(spoken.contains("the yard needs tending or the well goes quiet"));
        for _preset in GraphicsPreset::ALL {
            assert_eq!(
                garden_boot_want_line(true, false).expect("Want at every Comfort"),
                spoken
            );
        }
        let mut low = LocalSettings::peace_defaults();
        low.set_graphics_preset(GraphicsPreset::Low);
        assert_eq!(low.graphics_preset, GraphicsPreset::Low);
        assert!(
            low.text_scale >= 1.10,
            "Comfort Low bumps text_scale so boot Want stays readable"
        );
        assert_eq!(garden_boot_want_line(true, false).expect("Want at Low"), spoken);
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::Low));
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::Medium));
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::High));
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        let mut mid = LocalSettings::peace_defaults();
        let medium_scale = mid.text_scale;
        mid.set_graphics_preset(GraphicsPreset::Medium);
        assert_eq!(mid.graphics_preset, GraphicsPreset::Medium);
        assert!((mid.text_scale - medium_scale).abs() < f32::EPSILON);
        let mut high = LocalSettings::peace_defaults();
        high.set_graphics_preset(GraphicsPreset::High);
        assert_eq!(high.graphics_preset, GraphicsPreset::High);
        assert!((high.text_scale - medium_scale).abs() < f32::EPSILON);
    }

    /// CARD L6 — skip House → SANCTUARY_WANT / GARDEN_WANT unchanged.
    #[test]
    fn l6_skip_house_sanctuary_garden_want_unchanged() {
        use shared::hex_travel::PlaceId;

        assert_eq!(GARDEN_WANT, SANCTUARY_WANT);
        assert_eq!(want_after_people_landing(None), GARDEN_WANT);
        assert_eq!(want_after_people_landing(None), SANCTUARY_WANT);
        let spoken = garden_boot_want_line(true, false).expect("Want on Garden boot");
        assert!(spoken.contains(GARDEN_WANT));
        assert!(spoken.contains(SANCTUARY_WANT));
        assert_eq!(spoken, first_minutes_people_want_line());

        let (land, now) =
            l5_first_session_land(false, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), GARDEN_WANT);
        assert_eq!(want_for_place(now), SANCTUARY_WANT);
        let (land, now) =
            l5_first_session_land(true, false, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), SANCTUARY_WANT);
    }

    /// CARD L6 — Human land → Sanctuary Want.
    #[test]
    fn l6_human_land_sanctuary_want() {
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), SANCTUARY_WANT);
        assert_eq!(want_for_place(now), SANCTUARY_WANT);
        assert_eq!(
            first_minutes_people_want_line_for_place(now),
            first_minutes_people_want_line()
        );
        assert!(want_after_people_landing(land).contains("the yard needs tending"));
        assert!(want_after_people_landing(land).contains("the well goes quiet"));
    }

    /// CARD L6 — Ambrosian land → same Want as Human (same PlaceId).
    #[test]
    fn l6_ambrosian_land_same_want_as_human() {
        use shared::hex_travel::PlaceId;

        let (human, human_place) =
            l5_first_session_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        let (ambrosian, ambrosian_place) =
            l5_first_session_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(human_place, PlaceId::Sanctuary);
        assert_eq!(ambrosian_place, PlaceId::Sanctuary);
        assert_eq!(ambrosian_place, human_place);
        assert_eq!(
            want_after_people_landing(ambrosian),
            want_after_people_landing(human)
        );
        assert_eq!(want_after_people_landing(ambrosian), SANCTUARY_WANT);
        assert_eq!(want_for_place(ambrosian_place), want_for_place(human_place));
    }

    /// CARD L6 — Cydruid land → Heartwood Want · people_line still human-in-frame (NOT treant).
    #[test]
    fn l6_cydruid_land_heartwood_want_human_in_frame() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(want_for_place(now), HEARTWOOD_WANT);
        assert!(want_after_people_landing(land).contains("Heartwood"));
        assert!(want_after_people_landing(land).contains("Tend"));
        assert!(!want_after_people_landing(land).contains("the well goes quiet"));
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        let spoken = first_minutes_people_want_line_for_place(now);
        assert!(spoken.contains(HEARTWOOD_WANT));
        assert!(!spoken.contains(SANCTUARY_WANT));
    }

    /// CARD L6 — Quellorian land → Heartwood Want (not Sanctuary well).
    #[test]
    fn l6_quellorian_land_heartwood_want_not_sanctuary_well() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Quellorian, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Threshold));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(dress_token_for_place(now), "Verdant Heartwood");
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(want_for_place(now), HEARTWOOD_WANT);
        assert_eq!(
            want_after_people_landing(land),
            want_for_place(HousePeople::Cydruid.landing().place_id())
        );
        assert!(!want_after_people_landing(land).contains("the well goes quiet"));
        assert!(!want_after_people_landing(land).contains(SANCTUARY_WANT));
        assert!(!first_minutes_people_want_line_for_place(now).contains("well"));
    }

    /// CARD L6 — Draek land → Depths Want (restore, not Take).
    #[test]
    fn l6_draek_land_depths_want_restore_not_take() {
        use crate::climate_plane::dress_token_for_place;
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(dress_token_for_place(now), "Abyssal Depths");
        assert_eq!(want_after_people_landing(land), DEPTHS_WANT);
        assert_eq!(want_for_place(now), DEPTHS_WANT);
        assert_eq!(DEPTHS_WANT, "Depths Peace · restored");
        assert!(want_after_people_landing(land).contains("restored"));
        assert!(!want_after_people_landing(land).contains("Take"));
        assert!(!want_after_people_landing(land).contains(SANCTUARY_WANT));
        let spoken = first_minutes_people_want_line_for_place(now);
        assert!(spoken.contains("restored"));
        assert!(!spoken.contains("Take"));
    }

    /// CARD L6 — TITLE_CHROME_PLAY / Continue / Settings unchanged.
    #[test]
    fn l6_title_chrome_play_continue_settings() {
        use crate::title_screen::{
            l2_title_chrome_holds, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
    }

    /// CARD L6 — STEWARD_ONLINE_YES stays false. Online grey.
    #[test]
    fn l6_steward_online_yes_stays_false() {
        use shared::persona::STEWARD_ONLINE_YES;
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    fn s1_all_aftermath_lines() -> [&'static str; 5] {
        [
            aftermath_evidence_for_landing(PeopleLanding::SanctuaryYard),
            aftermath_evidence_for_landing(PeopleLanding::SanctuaryWellFromAbove),
            aftermath_evidence_for_landing(PeopleLanding::Heartwood),
            aftermath_evidence_for_landing(PeopleLanding::Threshold),
            aftermath_evidence_for_landing(PeopleLanding::DepthsTealWayHome),
        ]
    }

    /// CARD S1 — skip House keeps garden / Sanctuary boot Want. No aftermath.
    #[test]
    fn s1_skip_house_keeps_garden_sanctuary_boot_want() {
        use shared::hex_travel::PlaceId;

        assert_eq!(aftermath_after_people_landing(None), GARDEN_WANT);
        assert_eq!(aftermath_after_people_landing(None), SANCTUARY_WANT);
        assert_eq!(first_minutes_aftermath_line(None), first_minutes_people_want_line());
        let spoken = garden_guidance_after_land(true, false, None).expect("Garden boot");
        assert_eq!(spoken, first_minutes_people_want_line());
        assert!(spoken.contains(GARDEN_WANT));
        assert!(garden_guidance_after_land(false, false, None).is_none());

        let g = FirstSessionGuidance::default();
        assert!(g.people_landing.is_none());
        assert_eq!(g.aftermath_evidence_line(), GARDEN_WANT);
        let (land, now) =
            l5_first_session_land(false, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert!(land.is_none());
        assert_eq!(now, PlaceId::Sanctuary);
        assert_eq!(want_after_people_landing(land), GARDEN_WANT);
        assert_eq!(aftermath_after_people_landing(land), GARDEN_WANT);
        assert_eq!(want_after_people_landing(land), aftermath_after_people_landing(land));
    }

    /// CARD S1 — Human Sanctuary: yard still teaching; war is rumor at the well.
    /// Want stays SANCTUARY_WANT.
    #[test]
    fn s1_human_sanctuary_aftermath_yard_teaching_war_rumor_at_well() {
        let _env = crate::test_env::lock();
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::SanctuaryYard));
        assert_eq!(now, PlaceId::Sanctuary);
        let mut g = FirstSessionGuidance::default();
        g.house_live = true;
        g.harvests_completed = 1;
        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        let mut crossed = None;
        let recorded = g.try_cross_people_door(
            &mut crossed,
            HousePeople::Human,
            &mut travel,
            &mut bind,
            None,
            None,
        );
        assert_eq!(recorded, land);
        assert_eq!(g.people_landing, land);
        assert_eq!(g.aftermath_evidence_line(), HUMAN_AFTERMATH);
        assert_eq!(want_after_people_landing(land), SANCTUARY_WANT);
        assert_eq!(aftermath_after_people_landing(land), HUMAN_AFTERMATH);
        assert!(HUMAN_AFTERMATH.contains("yard still teaching"));
        assert!(HUMAN_AFTERMATH.contains("war is rumor at the well"));
        assert_ne!(aftermath_after_people_landing(land), want_after_people_landing(land));
        let spoken = first_minutes_aftermath_line(land);
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(spoken.contains(HUMAN_AFTERMATH));
        assert!(garden_guidance_after_land(true, false, land)
            .expect("after land")
            .contains(HUMAN_AFTERMATH));
        let lines = s1_all_aftermath_lines();
        assert!(lines.iter().filter(|l| **l == HUMAN_AFTERMATH).count() == 1);
    }

    /// CARD S1 — Ambrosian Sanctuary lift (Fork A): same disk, thinner fog, no hull.
    /// Want stays Sanctuary (same as Human). Aftermath differs. No hull.
    #[test]
    fn s1_ambrosian_sanctuary_lift_thinner_fog_no_hull_want_stays_sanctuary() {
        use shared::hex_travel::PlaceId;

        let (human, human_place) =
            l5_first_session_land(true, true, HousePeople::Human, PlaceId::Sanctuary, None);
        let (ambrosian, ambrosian_place) =
            l5_first_session_land(true, true, HousePeople::Ambrosian, PlaceId::Sanctuary, None);
        assert_eq!(ambrosian, Some(PeopleLanding::SanctuaryWellFromAbove));
        assert_eq!(ambrosian_place, PlaceId::Sanctuary);
        assert_eq!(ambrosian_place, human_place);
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
        assert!(AMBROSIAN_AFTERMATH.contains("same disk"));
        assert!(AMBROSIAN_AFTERMATH.contains("thinner fog"));
        assert!(AMBROSIAN_AFTERMATH.contains("no hull"));
        assert!(!AMBROSIAN_AFTERMATH.contains("Brood Spire"));
        let spoken = first_minutes_aftermath_line(ambrosian);
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(spoken.contains(AMBROSIAN_AFTERMATH));
        assert!(!spoken.contains(HUMAN_AFTERMATH));
    }

    /// CARD S1 — Cydruid Heartwood: human-in-frame · nature is practice (C0, NOT treant).
    /// Want stays HEARTWOOD_WANT.
    #[test]
    fn s1_cydruid_heartwood_aftermath_human_in_frame_nature_is_practice() {
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);
        assert_eq!(want_after_people_landing(land), HEARTWOOD_WANT);
        assert_eq!(aftermath_after_people_landing(land), CYDRUID_AFTERMATH);
        assert!(CYDRUID_AFTERMATH.contains("human-in-frame"));
        assert!(CYDRUID_AFTERMATH.contains("nature is practice"));
        assert!(!CYDRUID_AFTERMATH.contains("treant"));
        assert!(!CYDRUID_AFTERMATH.contains("bark"));
        assert_eq!(HousePeople::Cydruid.people_line(), "Cydruid · human-in-frame");
        assert!(!HousePeople::Cydruid.people_line().contains("treant"));
        let spoken = first_minutes_aftermath_line(land);
        assert!(spoken.contains(HEARTWOOD_WANT));
        assert!(spoken.contains(CYDRUID_AFTERMATH));
        assert!(!spoken.contains("treant"));
        assert!(!spoken.contains(SANCTUARY_WANT));
        assert_ne!(aftermath_after_people_landing(land), HUMAN_AFTERMATH);
    }

    /// CARD S1 — Quellorian Threshold: seam remembers the leaving.
    /// Want stays HEARTWOOD_WANT (PlaceId). Aftermath differs from Cydruid.
    #[test]
    fn s1_quellorian_threshold_aftermath_seam_remembers_the_leaving() {
        use shared::hex_travel::PlaceId;

        let (cydruid, _) =
            l5_first_session_land(true, true, HousePeople::Cydruid, PlaceId::Sanctuary, None);
        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Quellorian, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::Threshold));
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
        assert!(QUELLORIAN_AFTERMATH.contains("seam remembers the leaving"));
        assert!(!QUELLORIAN_AFTERMATH.contains("treant"));
        let spoken = first_minutes_aftermath_line(land);
        assert!(spoken.contains(HEARTWOOD_WANT));
        assert!(spoken.contains(QUELLORIAN_AFTERMATH));
        assert!(!spoken.contains(CYDRUID_AFTERMATH));
        assert!(!spoken.contains(SANCTUARY_WANT));
    }

    /// CARD S1 — Draek Depths: consume-scar + teal way-home.
    /// Want stays DEPTHS_WANT (restore, not Take).
    #[test]
    fn s1_draek_depths_aftermath_consume_scar_teal_way_home() {
        use shared::hex_travel::PlaceId;

        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Draek, PlaceId::Sanctuary, None);
        assert_eq!(land, Some(PeopleLanding::DepthsTealWayHome));
        assert_eq!(now, PlaceId::Depths);
        assert_eq!(want_after_people_landing(land), DEPTHS_WANT);
        assert_eq!(aftermath_after_people_landing(land), DRAEK_AFTERMATH);
        assert!(DRAEK_AFTERMATH.contains("consume-scar"));
        assert!(DRAEK_AFTERMATH.contains("teal way-home"));
        assert!(!DRAEK_AFTERMATH.contains("Take"));
        let spoken = first_minutes_aftermath_line(land);
        assert!(spoken.contains(DEPTHS_WANT));
        assert!(spoken.contains("restored"));
        assert!(spoken.contains(DRAEK_AFTERMATH));
        assert!(!spoken.contains("Take"));
        assert!(!spoken.contains(SANCTUARY_WANT));
        let lines = s1_all_aftermath_lines();
        for i in 0..lines.len() {
            for j in (i + 1)..lines.len() {
                assert_ne!(lines[i], lines[j], "five reads must differ");
            }
        }
    }

    /// CARD S1 — H hush still drops garden aftermath. Title chrome unchanged.
    #[test]
    fn s1_title_chrome_play_continue_settings_hush_and_online_grey() {
        use crate::title_screen::{
            l2_title_chrome_holds, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };
        use shared::persona::STEWARD_ONLINE_YES;
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        let land = Some(PeopleLanding::SanctuaryYard);
        assert!(garden_guidance_after_land(true, false, land).is_some());
        assert!(garden_guidance_after_land(true, true, land).is_none());
        let mut g = FirstSessionGuidance::default();
        g.people_landing = land;
        assert!(g.speaks_people_want());
        assert_eq!(g.aftermath_evidence_line(), HUMAN_AFTERMATH);
        g.dismiss();
        assert!(garden_guidance_after_land(true, !g.speaks_people_want(), land).is_none());
    }

    /// CARD S2 — decline / wrong door → garden light · not sealed.
    #[test]
    fn s2_decline_wrong_door_garden_light_not_sealed() {
        let _env = crate::test_env::lock();
        use shared::hex_travel::PlaceId;

        let start = PlaceId::Sanctuary;
        let (land, now) =
            l5_first_session_land(true, true, HousePeople::Cydruid, start, None);
        assert_eq!(land, Some(PeopleLanding::Heartwood));
        assert_eq!(now, PlaceId::Heartwood);

        let mut g = FirstSessionGuidance::default();
        g.house_live = true;
        g.harvests_completed = 1;
        let mut travel = HexTravelState { current: start };
        let mut bind = l5_demo_bind();
        let mut crossed = None;
        let land = g
            .try_cross_people_door(
                &mut crossed,
                HousePeople::Cydruid,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .expect("land");
        assert_eq!(land, PeopleLanding::Heartwood);
        assert_eq!(travel.current, PlaceId::Heartwood);
        assert!(g.is_light());
        assert!(g.doors_unsealed());
        assert!(!g.gate_sealed);

        assert!(g.decline_or_wrong_door(&mut crossed, &mut travel, &mut bind, None, start));
        assert!(crossed.is_none());
        assert!(g.people_landing.is_none());
        assert_eq!(travel.current, start);
        assert!(g.is_light());
        assert!(g.doors_unsealed());
        assert!(!g.gate_sealed);
        assert_eq!(g.aftermath_evidence_line(), GARDEN_WANT);
        assert_eq!(HUMAN_AFTERMATH, "yard still teaching · war is rumor at the well");

        let land = g
            .try_cross_people_door(
                &mut crossed,
                HousePeople::Human,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .expect("unsealed soul may try again");
        assert_eq!(land, PeopleLanding::SanctuaryYard);
        let sealed = g
            .confirm_seal_at_landing(PeaceKey::E, crossed)
            .expect("E seals");
        assert_eq!(sealed, (HousePeople::Human, PeopleLanding::SanctuaryYard));
        assert!(!g.is_light());
        assert!(!g.doors_unsealed());
        assert_eq!(g.peace_recall(), "vision home");
        assert!(!g.decline_or_wrong_door(&mut crossed, &mut travel, &mut bind, None, start));
        assert_eq!(g.sealed_people, Some(HousePeople::Human));
        assert_eq!(travel.current, PlaceId::Sanctuary);
    }

    /// CARD S2 — Skip House → no PlaceId change · not sealed.
    #[test]
    fn s2_skip_house_no_place_id_change_not_sealed() {
        use shared::hex_travel::PlaceId;

        let start = PlaceId::Sanctuary;
        let (land, now) = l5_first_session_land(false, true, HousePeople::Human, start, None);
        assert!(land.is_none());
        assert_eq!(now, start);
        let mut g = FirstSessionGuidance::default();
        assert!(g.stays_light_peace());
        assert!(g.is_light());
        assert!(g.doors_unsealed());
        assert!(!g.gate_sealed);
        assert!(g.confirm_seal_at_landing(PeaceKey::E, None).is_none());
        assert_eq!(g.peace_recall(), "vision home");
        assert_eq!(want_after_people_landing(land), GARDEN_WANT);
        assert_eq!(now, PlaceId::Sanctuary);
    }

    /// CARD S2 — PlaceId stays 3 · STEWARD_ONLINE_YES false · Title chrome unchanged.
    #[test]
    fn s2_place_id_stays_three_steward_online_grey_title_chrome() {
        use crate::title_screen::{
            l2_title_chrome_holds, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };
        use shared::hex_travel::{PlaceId, LOCAL_HEXES};
        use shared::persona::STEWARD_ONLINE_YES;
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert_eq!(PeopleLanding::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PlaceId::Sanctuary
        );
        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
        assert_eq!(HUMAN_AFTERMATH, "yard still teaching · war is rumor at the well");
        assert_eq!(AMBROSIAN_AFTERMATH, "same disk · thinner fog · no hull");
        assert_eq!(CYDRUID_AFTERMATH, "human-in-frame · nature is practice");
        assert_eq!(QUELLORIAN_AFTERMATH, "seam remembers the leaving");
        assert_eq!(DRAEK_AFTERMATH, "consume-scar · teal way-home");
    }

    fn f7_all_aftermath_variants() -> [&'static str; 5] {
        [
            f7_aftermath_variant_for_landing(PeopleLanding::SanctuaryYard),
            f7_aftermath_variant_for_landing(PeopleLanding::SanctuaryWellFromAbove),
            f7_aftermath_variant_for_landing(PeopleLanding::Heartwood),
            f7_aftermath_variant_for_landing(PeopleLanding::Threshold),
            f7_aftermath_variant_for_landing(PeopleLanding::DepthsTealWayHome),
        ]
    }

    fn f7_looks_like_trailer_or_plot_dump(line: &str) -> bool {
        let lower = line.to_lowercase();
        lower.contains("trailer")
            || lower.contains("cutscene")
            || lower.contains("imagine")
            || lower.contains("mothership")
            || lower.contains("crownstone")
            || lower.contains("wwiii")
            || lower.contains("drenadore")
            || lower.contains("brood spire")
            || lower.contains("plot dump")
            || lower.contains("you will be consumed")
            || line.contains(".glb")
            || line.contains(".gltf")
    }

    /// CARD F7 — each People gets exactly one extra aftermath lore line
    /// on the existing S1 plate. S1 evidence strings stay unread.
    #[test]
    fn f7_each_people_exactly_one_extra_aftermath_lore_line() {
        use shared::hex_travel::PlaceId;

        assert_eq!(HOUSE_PEOPLES.len(), 5);
        assert_eq!(f7_aftermath_variant_after_people_landing(None), None);
        assert_eq!(
            f7_first_minutes_aftermath_line(None),
            first_minutes_aftermath_line(None)
        );
        assert_eq!(f7_first_minutes_aftermath_line(None), first_minutes_people_want_line());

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
                DEPTHS_WANT,
            ),
        ];
        let variants = f7_all_aftermath_variants();
        assert_eq!(variants.len(), 5);
        for i in 0..variants.len() {
            assert_eq!(
                variants.iter().filter(|v| **v == variants[i]).count(),
                1,
                "exactly one extra line per People"
            );
            for j in (i + 1)..variants.len() {
                assert_ne!(variants[i], variants[j], "five extra reads must differ");
            }
        }

        for (people, landing, s1, variant, want) in pairs {
            let (land, _now) =
                l5_first_session_land(true, true, people, PlaceId::Sanctuary, None);
            assert_eq!(land, Some(landing));
            assert_eq!(aftermath_after_people_landing(land), s1);
            assert_eq!(f7_aftermath_variant_after_people_landing(land), Some(variant));
            assert_eq!(f7_aftermath_variant_for_landing(landing), variant);
            assert_ne!(variant, s1, "extra line is not a rewrite of S1");
            let s1_plate = first_minutes_aftermath_line(land);
            let f7_plate = f7_first_minutes_aftermath_line(land);
            assert!(s1_plate.contains(want));
            assert!(s1_plate.contains(s1));
            assert!(!s1_plate.contains(variant), "S1 plate WRITE stays unread");
            assert_eq!(f7_plate, format!("{s1_plate} · {variant}"));
            assert_eq!(
                f7_plate.strip_suffix(&format!(" · {variant}")),
                Some(s1_plate.as_str())
            );
            assert_eq!(f7_plate.matches(variant).count(), 1);
            assert!(f7_garden_guidance_after_land(true, false, land)
                .expect("after land")
                .contains(variant));
            let mut g = FirstSessionGuidance::default();
            g.people_landing = land;
            assert_eq!(g.aftermath_evidence_line(), s1);
            assert_eq!(g.f7_aftermath_plate_line(), f7_plate);
        }

        assert_eq!(HUMAN_AFTERMATH, "yard still teaching · war is rumor at the well");
        assert_eq!(AMBROSIAN_AFTERMATH, "same disk · thinner fog · no hull");
        assert_eq!(CYDRUID_AFTERMATH, "human-in-frame · nature is practice");
        assert_eq!(QUELLORIAN_AFTERMATH, "seam remembers the leaving");
        assert_eq!(DRAEK_AFTERMATH, "consume-scar · teal way-home");
    }

    /// CARD F7 — extra lines are local evidence (well / lamp / seam / Peace plate).
    /// Not a trailer, cutscene, or plot dump.
    #[test]
    fn f7_aftermath_variants_are_local_evidence_not_trailer() {
        assert!(HUMAN_AFTERMATH_VARIANT.contains("well"));
        assert!(HUMAN_AFTERMATH_VARIANT.contains("glow"));
        assert!(AMBROSIAN_AFTERMATH_VARIANT.contains("well-from-above"));
        assert!(AMBROSIAN_AFTERMATH_VARIANT.contains("prism"));
        assert!(CYDRUID_AFTERMATH_VARIANT.contains("amber lamp"));
        assert!(CYDRUID_AFTERMATH_VARIANT.contains("person not the tree"));
        assert!(!CYDRUID_AFTERMATH_VARIANT.contains("treant"));
        assert!(!CYDRUID_AFTERMATH_VARIANT.contains("bark"));
        assert!(QUELLORIAN_AFTERMATH_VARIANT.contains("iron"));
        assert!(QUELLORIAN_AFTERMATH_VARIANT.contains("tend seam"));
        assert!(DRAEK_AFTERMATH_VARIANT.contains("teal Peace"));
        assert!(!DRAEK_AFTERMATH_VARIANT.contains("Take"));

        for variant in f7_all_aftermath_variants() {
            assert!(variant.len() < 48, "{variant} is a manifesto");
            assert!(!f7_looks_like_trailer_or_plot_dump(variant));
            assert!(!variant.contains("Market"));
            assert!(!variant.contains("Garden"));
            assert!(!variant.contains("WASD"));
        }

        let spoken = f7_first_minutes_aftermath_line(Some(PeopleLanding::DepthsTealWayHome));
        assert!(spoken.contains(DEPTHS_WANT));
        assert!(spoken.contains("restored"));
        assert!(!spoken.contains("Take"));
        assert!(!f7_looks_like_trailer_or_plot_dump(&spoken));
        assert!(f7_garden_guidance_after_land(true, true, Some(PeopleLanding::SanctuaryYard)).is_none());
        let boot = first_minutes_people_want_line();
        assert_eq!(
            f7_garden_guidance_after_land(true, false, None).as_deref(),
            Some(boot.as_str())
        );
    }

    /// CARD F7 — PlaceId / LOCAL_HEXES len == 3. No fifth Place.
    #[test]
    fn f7_place_id_local_hexes_len_three() {
        use shared::hex_travel::{PlaceId, LOCAL_HEXES};

        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert_eq!(PeopleLanding::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PlaceId::Sanctuary
        );
        for place in LOCAL_HEXES {
            assert_ne!(place.display_name(), "Garden");
            assert_ne!(place.as_str(), "market");
        }
        assert_eq!(HOUSE_PEOPLES.len(), 5);
    }

    /// CARD F7 — STEWARD_ONLINE_YES false. Title chrome unchanged. Online grey.
    #[test]
    fn f7_steward_online_yes_false() {
        use crate::title_screen::{
            l2_title_chrome_holds, TITLE_CHROME_CONTINUE, TITLE_CHROME_PLAY, TITLE_CHROME_SETTINGS,
        };
        use shared::persona::STEWARD_ONLINE_YES;
        use shared::title_house_proof::{online_row_is_honest_disabled, ONLINE_STUB_LABEL};

        assert_eq!(TITLE_CHROME_PLAY, "Play");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert_eq!(TITLE_CHROME_SETTINGS, "Settings");
        assert!(l2_title_chrome_holds());
        assert!(!STEWARD_ONLINE_YES);
        assert!(online_row_is_honest_disabled(ONLINE_STUB_LABEL, false));
    }

    /// CARD F7 — 0 meshes · no .glb adds. Hands stay words on the S1 plate.
    #[test]
    fn f7_no_mesh_glb_adds() {
        assert_eq!(L2_MESH_BUDGET, 0);
        assert_eq!(L2_ASSET_BUDGET_CITE, "docs/ASSET_BUDGET_COURT.md");
        for variant in f7_all_aftermath_variants() {
            assert!(!variant.contains(".glb"));
            assert!(!variant.contains(".gltf"));
            assert!(!variant.to_lowercase().contains("mesh"));
        }
        let plate = f7_first_minutes_aftermath_line(Some(PeopleLanding::Heartwood));
        assert!(!plate.contains(".glb"));
        assert!(!plate.to_lowercase().contains("mesh"));
    }

    /// CARD FLESH-GUIDANCE-PLACE — week-bill sentence may name the Place stood in.
    /// Tend, week-bill, and Continue stay the same words. No new card.
    #[test]
    fn flesh_guidance_place_names_stood_place_week_bill_stays() {
        use crate::title_screen::TITLE_CHROME_CONTINUE;
        use shared::hex_travel::PlaceId;

        let week = GuidanceObjective::HourTwoHeld.prompt();
        assert_eq!(week, "Hour two held · the week's tons are restored");
        assert!(week.contains("week"));
        assert!(week.contains("tons"));
        assert!(!week.contains("Stavehold") && !week.contains("combat") && !week.contains("practice"));

        assert_eq!(stood_place_name(PlaceId::Sanctuary, false), "Sanctuary");
        assert_eq!(stood_place_name(PlaceId::Heartwood, false), "Heartwood");
        assert_eq!(stood_place_name(PlaceId::Heartwood, true), "Threshold-near");
        assert_eq!(stood_place_name(PlaceId::Depths, false), "Depths");
        assert_eq!(stood_place_name(PlaceId::Depths, true), "Depths");

        let sanctuary = spoken_guidance(&GuidanceObjective::HourTwoHeld, Some("Sanctuary"));
        assert!(sanctuary.contains("Sanctuary"));
        assert!(sanctuary.contains(week));
        assert!(sanctuary.contains("week"));

        let near = spoken_guidance(
            &GuidanceObjective::HourTwoHeld,
            Some(stood_place_name(PlaceId::Heartwood, true)),
        );
        assert!(near.contains("Threshold-near"));
        assert!(near.contains("week"));
        assert!(near.contains("tons"));

        assert_eq!(spoken_guidance(&GuidanceObjective::HourTwoHeld, None), week);
        assert_eq!(
            spoken_guidance(&GuidanceObjective::HarvestWithInteract, Some("Sanctuary")),
            "E tend the glow"
        );
        assert!(GuidanceObjective::HarvestWithInteract
            .prompt()
            .contains("tend"));
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");

        let travel = HexTravelState {
            current: PlaceId::Heartwood,
        };
        let mut body = SoftPresence::default();
        assert_eq!(
            stood_place_label(Some(&travel), Some(&body)),
            Some("Heartwood")
        );
        let shelf = shared::threshold_shelf::THRESHOLD_SHELF_CENTER;
        body.position.x = shelf[0];
        body.position.z = shelf[2];
        assert_eq!(
            stood_place_label(Some(&travel), Some(&body)),
            Some("Threshold-near")
        );
        assert!(stood_place_label(None, Some(&body)).is_none());
    }

    /// CARD GUIDANCE-AFTER-BOOK-1 — after the book the card names E tend.
    #[test]
    fn free_exploration_prompt_equals_e_tend_after_book() {
        assert_eq!(
            GuidanceObjective::FreeExploration.prompt(),
            "E tend the well · harm stays optional"
        );
    }

    /// CARD GUIDANCE-AFTER-BOOK-1 — yard verb plus the harm sign. No combat words.
    #[test]
    fn free_exploration_prompt_contains_e_tend_and_harm_not_combat_or_kill() {
        let prompt = GuidanceObjective::FreeExploration.prompt();
        assert!(prompt.contains("E tend"));
        assert!(prompt.contains("the well"));
        assert!(prompt.contains("harm stays optional"));
        assert!(!prompt.contains("combat"));
        assert!(!prompt.contains("kill"));
        assert!(!prompt.contains("Stavehold") && !prompt.contains("practice"));
    }

    /// CARD GUIDANCE-AFTER-BOOK-1 — Hour three enters free exploration and stays.
    /// The other fifteen prompts keep their main strings.
    #[test]
    fn hour_three_held_loops_free_exploration_other_prompts_stay() {
        assert_eq!(
            GuidanceObjective::HourThreeHeld.next(),
            GuidanceObjective::FreeExploration
        );
        assert_eq!(
            GuidanceObjective::FreeExploration.next(),
            GuidanceObjective::FreeExploration
        );

        let main = [
            (
                GuidanceObjective::MoveAround,
                "WASD walk · Space jump · Shift sprint",
            ),
            (GuidanceObjective::ApproachGlowingNode, "Walk to a glow"),
            (GuidanceObjective::HarvestWithInteract, "E tend the glow"),
            (
                GuidanceObjective::OpenInventory,
                "I open the inventory · see what you tended",
            ),
            (
                GuidanceObjective::ShareAbundance,
                "R share · 1 gives to flow, 2 keeps in reserve",
            ),
            (GuidanceObjective::StepCharter, "Tab once · the ridge opens"),
            (GuidanceObjective::PlantHouse, "Q plant a House stake"),
            (GuidanceObjective::OpenLedger, "L opens the Ledger"),
            (GuidanceObjective::BindEscort, "E bind at the Ledger · then escort to finish"),
            (
                GuidanceObjective::HourTwoHeld,
                "Hour two held · the week's tons are restored",
            ),
            (
                GuidanceObjective::PlantFabricator,
                "Q plant the fabricator · it mends the week",
            ),
            (
                GuidanceObjective::EmbassySeat,
                "E at the Embassy lamp · request your seat",
            ),
            (
                GuidanceObjective::HourThreeHeld,
                "Hour three held · this book is yours to keep",
            ),
            (GuidanceObjective::FeelFirstEpiphany, "Keep tending · the field answers you"),
            (GuidanceObjective::MeetCouncilWhisper, "Keep tending · the field answers you"),
        ];
        assert_eq!(main.len(), 15);
        for (objective, expected) in main {
            assert_ne!(objective, GuidanceObjective::FreeExploration);
            assert_eq!(objective.prompt(), expected);
        }
        assert_ne!(
            GuidanceObjective::FreeExploration.prompt(),
            "this hex admits harm · optional"
        );
    }

    /// CARD DOOR-LINE-NOT-EQ-1 — the satchel door line names each People and
    /// the five landings only when a cross is possible: House live, one Tend,
    /// no door crossed yet. It does not name E or Q as the door key. E stays
    /// take and tend. Q stays plant the House. One Tend with House skipped
    /// stays light and shows no door line. No new key. No Title race select,
    /// fifth Place, fog, or Online.
    #[test]
    fn door_line_when_cross_possible_names_landings_not_eq() {
        use bevy::prelude::KeyCode;
        use bevy::MinimalPlugins;
        use shared::hex_travel::{PlaceId, LOCAL_HEXES};
        use shared::persona::STEWARD_ONLINE_YES;

        let e = PeaceKey::E.display_label();
        let q = PeaceKey::Q.display_label();
        assert_eq!(e, "E");
        assert_eq!(q, "Q");
        assert_eq!(crate::soft_play_bindings::INTERACT, KeyCode::KeyE);
        assert_eq!(crate::soft_play_bindings::BUILD_WHEEL, KeyCode::KeyQ);
        assert_eq!(
            GuidanceObjective::HarvestWithInteract.prompt(),
            "E tend the glow"
        );
        assert_eq!(
            GuidanceObjective::PlantHouse.prompt(),
            "Q plant a House stake"
        );
        let names_key = |line: &str, label: &str| {
            line.split(|c: char| !c.is_ascii_alphanumeric())
                .any(|token| token == label)
        };

        let quiet = FirstSessionGuidance::default();
        assert!(door_line_on_card(&quiet).is_none());
        assert!(!lived_card_line(&quiet, None).contains("Sanctuary yard"));

        let mut tended = FirstSessionGuidance::default();
        tended.moved_distance = 5.0;
        tended.advance_if_ready();
        tended.near_glow = true;
        tended.advance_if_ready();
        assert_eq!(tended.objective, GuidanceObjective::HarvestWithInteract);
        assert!(door_line_on_card(&tended).is_none());
        credit_harvest(&mut tended);
        assert_eq!(tended.objective, GuidanceObjective::OpenInventory);
        assert!(tended.stays_light_peace());
        assert!(tended.wears_peace_default_dress());
        assert!(tended.house_dress_token().is_none());
        assert!(door_line_on_card(&tended).is_none());
        let skipped_card = lived_card_line(&tended, None);
        assert!(skipped_card.contains("I open the inventory · see what you tended"));
        assert!(skipped_card.contains("H hides"));
        assert!(!skipped_card.contains("Sanctuary yard"));
        assert!(!names_key(&skipped_card, e));
        assert!(!names_key(&skipped_card, q));

        let ready = FirstSessionGuidance {
            house_live: true,
            harvests_completed: 1,
            objective: GuidanceObjective::OpenInventory,
            ..Default::default()
        };
        assert!(!ready.stays_light_peace());
        let door = door_line_on_card(&ready).expect("House and one Tend can cross");
        assert_eq!(door, door_people_lines());
        assert!(!door.contains("E · Q"));
        assert!(!names_key(&door, e));
        assert!(!names_key(&door, q));
        assert!(door.contains("Human Sanctuary yard"));
        assert!(door.contains("Ambrosian Sanctuary well-from-above"));
        assert!(door.contains("Cydruid Heartwood"));
        assert!(door.contains("Quellorian Threshold"));
        assert!(door.contains("Draek Depths"));
        assert!(door.contains("Depths (teal way-home)"));
        assert_eq!(
            HousePeople::Cydruid.people_line(),
            "Cydruid · human-in-frame"
        );
        assert!(!door.contains("treant"));
        assert!(!door.to_lowercase().contains("race"));
        assert!(!door.to_lowercase().contains("select"));
        assert!(!door.to_lowercase().contains("lobby"));
        assert!(!door.to_lowercase().contains("online"));
        assert!(!door.to_lowercase().contains("fog"));
        assert!(!door.contains("Market"));
        assert!(!door.contains("Garden"));
        assert!(!door.contains(PeaceKey::Digit1.display_label()));
        assert_eq!(
            GuidanceObjective::OpenInventory.prompt(),
            "I open the inventory · see what you tended"
        );
        assert!(crate::hour_sacred::four_place_landings_only());
        assert_eq!(HOUSE_PEOPLES.len(), 5);
        assert_eq!(LOCAL_HEXES.len(), 3);
        assert_eq!(PeopleLanding::Threshold.place_id(), PlaceId::Heartwood);
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PlaceId::Sanctuary
        );
        assert!(!STEWARD_ONLINE_YES);
        assert!(!crate::title_screen::title_has_race_portraits());
        assert_eq!(
            crate::title_screen::TITLE_CHROME_PLAY,
            "Play"
        );
        assert_eq!(
            cross_is_possible(&ready),
            crate::title_screen::garden_door_may_cross(true, true, false)
        );

        let card = lived_card_line(&ready, None);
        assert!(card.contains("I open the inventory · see what you tended"));
        assert!(card.contains(&door));
        assert!(card.contains("H hides"));
        assert!(!names_key(&card, e));
        assert!(!names_key(&card, q));

        let planting = FirstSessionGuidance {
            house_live: true,
            harvests_completed: 1,
            objective: GuidanceObjective::PlantHouse,
            ..Default::default()
        };
        let plant_door = door_line_on_card(&planting).expect("plant still can cross");
        let plant_card = lived_card_line(&planting, None);
        assert!(plant_card.contains("Q plant a House stake"));
        assert!(names_key(&plant_card, q));
        assert!(!names_key(&plant_door, e));
        assert!(!names_key(&plant_door, q));
        assert!(plant_door.contains("Quellorian Threshold"));

        let house_only = FirstSessionGuidance {
            house_live: true,
            objective: GuidanceObjective::OpenInventory,
            harvests_completed: 0,
            ..Default::default()
        };
        assert!(door_line_on_card(&house_only).is_none());

        let mut crossed_session = FirstSessionGuidance {
            house_live: true,
            harvests_completed: 1,
            objective: GuidanceObjective::OpenInventory,
            ..Default::default()
        };
        let env = crate::test_env::lock();
        let mut travel = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        let mut bind = l5_demo_bind();
        let mut crossed = None;
        crossed_session
            .try_cross_people_door(
                &mut crossed,
                HousePeople::Human,
                &mut travel,
                &mut bind,
                None,
                None,
            )
            .expect("cross");
        assert!(crossed.is_some());
        assert!(door_line_on_card(&crossed_session).is_none());
        assert!(crossed_session.decline_or_wrong_door(
            &mut crossed,
            &mut travel,
            &mut bind,
            None,
            PlaceId::Sanctuary,
        ));
        assert!(crossed.is_none());
        assert!(door_line_on_card(&crossed_session).is_some());
        drop(env);

        let mut sealed = FirstSessionGuidance {
            house_live: true,
            harvests_completed: 1,
            objective: GuidanceObjective::OpenInventory,
            ..Default::default()
        };
        sealed.gate_sealed = true;
        sealed.sealed_people = Some(HousePeople::Human);
        sealed.people_landing = Some(PeopleLanding::SanctuaryYard);
        assert!(door_line_on_card(&sealed).is_none());

        tended.inventory_opened = true;
        tended.advance_if_ready();
        assert_eq!(tended.objective, GuidanceObjective::ShareAbundance);
        let later = lived_card_line(&tended, None);
        assert!(later.contains("R share · 1 gives to flow"));
        assert!(!later.contains("Sanctuary well-from-above"));

        let mut ledger = FirstSessionGuidance {
            house_live: true,
            harvests_completed: 1,
            ..Default::default()
        };
        ledger.objective = GuidanceObjective::OpenLedger;
        let ledger_card = lived_card_line(&ledger, None);
        assert!(ledger_card.contains("L opens the Ledger"));
        assert!(!names_key(&ledger_card, e));
        assert!(!names_key(&ledger_card, q));
        assert!(ledger_card.contains("Human Sanctuary yard"));

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_text);
        app.update();
        let (_, before) = guidance_card_section(&mut app);
        assert!(!before.contains("Human Sanctuary yard"));
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            guidance.moved_distance = 5.0;
            guidance.advance_if_ready();
            guidance.near_glow = true;
            guidance.advance_if_ready();
            credit_harvest(&mut guidance);
        }
        app.update();
        let (_, skipped_paint) = guidance_card_section(&mut app);
        assert!(!skipped_paint.contains("Human Sanctuary yard"));
        assert!(skipped_paint.contains("I open the inventory · see what you tended"));
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            guidance.house_live = true;
        }
        app.update();
        let (_, after) = guidance_card_section(&mut app);
        assert!(!names_key(&after, e));
        assert!(!names_key(&after, q));
        assert!(!after.contains("E · Q"));
        assert!(after.contains("Human Sanctuary yard"));
        assert!(after.contains("Ambrosian Sanctuary well-from-above"));
        assert!(after.contains("Cydruid Heartwood"));
        assert!(after.contains("Quellorian Threshold"));
        assert!(after.contains("Draek Depths"));
        assert!(after.contains("I open the inventory · see what you tended"));
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            guidance.people_landing = Some(PeopleLanding::SanctuaryYard);
        }
        app.update();
        let (_, crossed_paint) = guidance_card_section(&mut app);
        assert!(!crossed_paint.contains("Human Sanctuary yard"));
        assert!(!names_key(&crossed_paint, e));
        assert!(!names_key(&crossed_paint, q));
        assert!(crossed_paint.contains("I open the inventory · see what you tended"));
    }

    /// CARD VP-HUD-GOLD-1 — the guidance strip spawns on the title palette:
    /// gold rim (TITLE_BORDER, alpha 0.82), opaque plate fill (alpha 1.0), cream
    /// text; no base colour reads green. The strip has no pulse, so rest is spawn.
    #[test]
    fn hud_gold_guidance_strip_is_title_palette() {
        use bevy::MinimalPlugins;
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_text);
        app.update();

        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<FirstSessionGuidanceStrip>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }), bg.0);
        let mut t = app
            .world_mut()
            .query_filtered::<&TextColor, With<FirstSessionGuidanceText>>();
        let text = t.single(app.world()).unwrap().0;

        for (c, want, alpha, what) in [
            (border, TITLE_BORDER, 0.82, "strip border"),
            (bg, TITLE_PLATE_BG, 1.0, "strip fill"),
            (text, TITLE_TEXT_PRIMARY, 1.0, "strip text"),
        ] {
            let s = c.to_srgba();
            let w = want.to_srgba();
            assert!((s.red - w.red).abs() < 1e-6, "{what} red");
            assert!((s.green - w.green).abs() < 1e-6, "{what} green");
            assert!((s.blue - w.blue).abs() < 1e-6, "{what} blue");
            assert!((s.alpha - alpha).abs() < 1e-6, "{what} alpha");
            assert!(
                !(s.green > s.red && s.green > s.blue),
                "{what} reads green: {} {} {}",
                s.red,
                s.green,
                s.blue
            );
        }
    }

    /// CARD VP-HUD-GOLD-1 (amended) — the guidance strip fill is opaque:
    /// alpha exactly 1.0 at spawn and after its update systems run. The strip
    /// has no pulse sync; its per-frame text/visibility systems leave the fill.
    #[test]
    fn hud_gold_guidance_strip_fill_alpha_is_opaque() {
        use bevy::MinimalPlugins;
        use shared::local_settings::LocalSettings;

        fn fill_alpha(app: &mut App) -> f32 {
            let mut q = app
                .world_mut()
                .query_filtered::<&BackgroundColor, With<FirstSessionGuidanceStrip>>();
            q.single(app.world()).unwrap().0.to_srgba().alpha
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_guidance_strip);
        app.update();
        assert_eq!(fill_alpha(&mut app), 1.0, "spawn fill alpha");

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_text);
        app.update();
        app.update();
        assert_eq!(fill_alpha(&mut app), 1.0, "updated fill alpha");
    }

    /// CARD HUD-ANCHOR-REGISTRY-1 — Guidance sits on ACTION_BAR. Width, padding,
    /// border and type stay the coded card.
    #[test]
    fn guidance_strip_lands_on_action_bar() {
        use crate::hud_anchor_registry::{ACTION_BAR, ID_GUIDANCE};

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_guidance_strip);
        app.update();
        let mut query = app
            .world_mut()
            .query_filtered::<&Node, With<FirstSessionGuidanceStrip>>();
        let style = query.single(app.world()).unwrap().clone();
        assert_eq!(style.position_type, PositionType::Absolute);
        assert_eq!(style.bottom, ACTION_BAR.bottom());
        assert_eq!(style.right, ACTION_BAR.right());
        assert_eq!(style.left, Val::Auto);
        assert_eq!(style.width, Val::Px(ACTION_BAR.occupant(ID_GUIDANCE).width));
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.padding, UiRect::axes(Val::Px(18.0), Val::Px(12.0)));
        assert_eq!(style.border, UiRect::all(Val::Px(2.0)));
        let mut text = app
            .world_mut()
            .query_filtered::<&TextFont, With<FirstSessionGuidanceText>>();
        assert_eq!(text.single(app.world()).unwrap().font_size, FontSize::Px(17.0 / 1.2));
    }

    /// CARD GUIDANCE-WALK-BODY-1 — no previous sample is not travel.
    #[test]
    fn body_step_xz_prev_none_returns_zero() {
        let step = body_step_xz(None, Vec2::new(3.0, 4.0), 1.0, 1.0 / 60.0);
        assert!(step.abs() < 1e-6);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — 3-4-5 within the cap is the XZ length.
    #[test]
    fn body_step_xz_three_four_five_within_cap() {
        let dt = 1.0;
        let fixed_dt = 0.0;
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(3.0, 4.0), dt, fixed_dt);
        assert!(5.0 <= GUIDE_STEP_CAP_MPS * (dt + fixed_dt));
        assert!((step - 5.0).abs() < 1e-5);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — a vertical change is not horizontal travel.
    #[test]
    fn body_step_xz_ignores_y() {
        let before = Vec3::new(2.0, 0.5, -1.0);
        let after = Vec3::new(2.0, 40.0, -1.0);
        let step = body_step_xz(
            Some(Vec2::new(before.x, before.z)),
            Vec2::new(after.x, after.z),
            1.0,
            1.0 / 60.0,
        );
        assert!(step.abs() < 1e-6);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — a 50 m single-frame jump is not a step.
    #[test]
    fn body_step_xz_fifty_metre_jump_adds_zero() {
        let dt = 1.0 / 60.0;
        let fixed_dt = 1.0 / 60.0;
        assert!(50.0 > GUIDE_STEP_CAP_MPS * (dt + fixed_dt));
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(50.0, 0.0), dt, fixed_dt);
        assert!(step.abs() < 1e-6);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — mounted sprint (6.91 m/s) counts in full.
    #[test]
    fn body_step_xz_mounted_sprint_counts_in_full() {
        let dt = 0.25;
        let fixed_dt = 0.0;
        let metres = 6.91 * dt;
        assert!(metres <= GUIDE_STEP_CAP_MPS * (dt + fixed_dt));
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(metres, 0.0), dt, fixed_dt);
        assert!((step - metres).abs() < 1e-5);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — one 60 Hz mounted tick still counts at 240 Hz.
    #[test]
    fn body_step_xz_one_mounted_tick_at_240hz_counts_in_full() {
        let dt = 1.0 / 240.0;
        let fixed_dt = 1.0 / 60.0;
        let metres = 6.91 * (1.0 / 60.0);
        assert!(metres > GUIDE_STEP_CAP_MPS * dt);
        assert!(metres <= GUIDE_STEP_CAP_MPS * (dt + fixed_dt));
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(metres, 0.0), dt, fixed_dt);
        assert!((step - metres).abs() < 1e-5);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — two fixed ticks in one frame still count.
    #[test]
    fn body_step_xz_two_mounted_ticks_count_in_full() {
        let dt = 1.0 / 61.0;
        let fixed_dt = 1.0 / 60.0;
        let metres = 6.91 * (2.0 / 60.0);
        assert!(metres > GUIDE_STEP_CAP_MPS * dt);
        assert!(metres <= GUIDE_STEP_CAP_MPS * (dt + fixed_dt));
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(metres, 0.0), dt, fixed_dt);
        assert!((step - metres).abs() < 1e-5);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — a zero-length frame adds no metres.
    #[test]
    fn body_step_xz_zero_dt_adds_zero() {
        let step = body_step_xz(Some(Vec2::ZERO), Vec2::new(4.0, 3.0), 0.0, 0.0);
        assert!(step.abs() < 1e-6);
    }

    /// CARD GUIDANCE-WALK-BODY-1 — 5 m of in-cap XZ travel leaves MoveAround.
    /// Standing on the same spot does not.
    #[test]
    fn body_xz_travel_advances_move_around_standing_still_does_not() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        fn guidance_app() -> App {
            let mut app = App::new();
            app.add_plugins(bevy::MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    200,
                )))
                .insert_resource(Time::<Fixed>::from_hz(60.0))
                .init_resource::<FirstSessionGuidance>()
                .insert_resource(ButtonInput::<KeyCode>::default())
                .init_resource::<SoftPresence>()
                .add_systems(Update, track_simple_progress_signals);
            app
        }

        let mut still = guidance_app();
        for _ in 0..6 {
            still.update();
        }
        let still_guide = still.world().resource::<FirstSessionGuidance>();
        assert_eq!(still_guide.objective, GuidanceObjective::MoveAround);
        assert!(still_guide.moved_distance.abs() < 1e-6);

        let mut walking = guidance_app();
        walking.update();
        for _ in 0..5 {
            walking
                .world_mut()
                .resource_mut::<SoftPresence>()
                .position
                .x += 1.0;
            walking.update();
        }
        let walked = walking.world().resource::<FirstSessionGuidance>();
        assert!((walked.moved_distance - 5.0).abs() < 1e-4);
        assert_eq!(walked.objective, GuidanceObjective::ApproachGlowingNode);
    }

    /// Restores the user-dir override on drop, including panic.
    struct RestoreUserDir(Option<String>, std::path::PathBuf);

    impl Drop for RestoreUserDir {
        fn drop(&mut self) {
            match &self.0 {
                Some(value) => {
                    std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value)
                }
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    fn hour_card_end_scratch(tag: &str) -> (std::path::PathBuf, RestoreUserDir) {
        let dir = std::env::temp_dir().join(format!(
            "powrush-hour-card-end-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev_dir = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        (dir.clone(), RestoreUserDir(prev_dir, dir))
    }

    /// Bevy's first real-time sample records the instant and leaves delta at 0.
    /// That update only starts the manual clock. `free_since` is set after it,
    /// so the caller's `app.update()` is the one that moves the timer.
    fn hour_card_end_app(free_since: f32) -> App {
        use bevy::ecs::schedule::SingleThreadedExecutor;
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                200,
            )))
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(l5_demo_bind())
            .add_systems(Update, track_simple_progress_signals);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        crate::test_env::single_thread(&mut app);
        app.update();
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            guidance.objective = GuidanceObjective::FreeExploration;
            guidance.free_since = free_since;
            guidance.active = true;
            guidance.dismissed = false;
        }
        app
    }

    /// CARD HOUR-CARD-END-1 — free_since sits on the 8s edge. One update pushes
    /// it past 8, dismisses the card, and writes the lived tick.
    #[test]
    fn hour_card_end_past_eight_persists_lived_tick() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("end");
        let tick = dir.join("powrush_lived_tick.json");
        let mut app = hour_card_end_app(8.0);
        assert!(!tick.exists(), "arming the clock does not end the card");
        app.update();
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(guidance.dismissed);
        assert!(!guidance.active);
        assert!(guidance.free_since > 8.0);
        assert!(tick.is_file());
        assert!(std::fs::metadata(&tick).expect("tick meta").len() > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CARD HOUR-CARD-END-1 — free_since still under 8 after the update stays
    /// on the card and writes nothing.
    #[test]
    fn hour_card_end_under_eight_writes_nothing() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("under");
        let mut app = hour_card_end_app(7.0);
        app.update();
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(!guidance.dismissed);
        assert!(guidance.active);
        assert!(guidance.free_since < 8.0);
        assert_eq!(guidance.objective, GuidanceObjective::FreeExploration);
        assert!(!dir.join("powrush_lived_tick.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CARD HOUR-CARD-END-1 — H hush hides. It does not persist. GOALS-ALWAYS-1: it is a toggle now, and it no longer dismisses the card.
    #[test]
    fn hour_card_end_h_hush_writes_nothing() {
        use bevy::ecs::schedule::SingleThreadedExecutor;

        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hush");
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(l5_demo_bind())
            .add_systems(Update, handle_guidance_dismiss_input);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        crate::test_env::single_thread(&mut app);
        app.update();
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(!guidance.dismissed);
        assert!(guidance.active);
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden);
        assert!(!dir.join("powrush_lived_tick.json").exists());
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyH);
            keys.clear();
            keys.press(KeyCode::KeyH);
        }
        app.update();
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden, "the second H shows it again");
        assert!(!dir.join("powrush_lived_tick.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn glow_guidance_app(in_range: bool) -> App {
        use bevy::MinimalPlugins;

        let mut nearby = NearbyMercyNode::default();
        nearby.in_range = in_range;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(nearby)
            .insert_resource(l5_demo_bind())
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_visibility);
        app
    }

    fn guidance_strip_visibility(app: &mut App) -> Visibility {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<FirstSessionGuidanceStrip>>();
        *query.single(app.world()).expect("guidance strip")
    }

    /// CARD GUIDE-HIDES-AT-GLOW-1 — the strip hides while the mercy node is in range.
    /// `dismissed` and `guidance_hidden` stay clear. Nothing is persisted.
    #[test]
    fn guide_hides_while_mercy_node_in_range() {
        let mut app = glow_guidance_app(false);
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(!guidance.dismissed);
        assert!(guidance.active);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
    }

    /// CARD GUIDE-HIDES-AT-GLOW-1 — leaving range shows the strip again.
    #[test]
    fn guide_returns_after_leaving_mercy_node_range() {
        let mut app = glow_guidance_app(true);
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(!guidance.dismissed);
        assert!(guidance.active);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
    }

    /// CARD GUIDE-HIDES-AT-GLOW-1 — a dismissed guide stays hidden and dismissed
    /// after the player leaves range. `guidance_hidden` is not rewritten.
    #[test]
    fn dismissed_guide_stays_hidden_after_leaving_mercy_node_range() {
        let mut app = glow_guidance_app(true);
        app.world_mut()
            .resource_mut::<FirstSessionGuidance>()
            .dismiss();
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        assert!(app.world().resource::<FirstSessionGuidance>().dismissed);

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(guidance.dismissed);
        assert!(!guidance.active);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
    }

    fn paint_guidance(app: &mut App) -> String {
        app.update();
        guidance_card_section(app).1
    }

    fn ordinary_inputs_unchanged(app: &App) {
        assert!(!app.world().is_resource_changed::<FirstSessionGuidance>());
        assert!(!app.world().is_resource_changed::<Signpost>());
    }

    fn guide(app: &mut App) -> Mut<'_, FirstSessionGuidance> {
        app.world_mut().resource_mut()
    }

    fn put_body(app: &mut App, x: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.0, 0.0);
    }

    fn put_node(app: &mut App, node: Entity, x: f32) {
        app.world_mut()
            .entity_mut(node)
            .get_mut::<Transform>()
            .expect("mercy node")
            .translation = Vec3::new(x, 0.0, 0.0);
    }

    fn spawn_glow(app: &mut App, x: f32) -> Entity {
        app.world_mut()
            .spawn((
                Transform::from_xyz(x, 0.0, 0.0),
                MercyHarvestNode {
                    name: "glow",
                    climate_id: 0,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
            ))
            .id()
    }

    fn counted(prompt: &str, tended: u32, need: u32) -> String {
        card_line(&format!("{prompt} · {tended}/{need}"))
    }

    /// Live Mercy sphere, not `near_glow`. Need stays 2 while one node exists.
    #[test]
    fn harvest_card_follows_the_live_mercy_sphere() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy::MinimalPlugins;

        let reach = crate::mercy_harvest_nodes::HARVEST_REACH;
        let outside = reach + 0.001;
        let tend = GuidanceObjective::HarvestWithInteract.prompt();
        let approach = GuidanceObjective::ApproachGlowingNode.prompt();
        let harvest = GuidanceObjective::HarvestWithInteract;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<Signpost>()
            .insert_resource(SoftPresence::default())
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, update_guidance_text);
        guide(&mut app).objective = harvest.clone();
        guide(&mut app).nodes_present = 2;
        guide(&mut app).near_glow = false;
        put_body(&mut app, outside);
        let mut node = spawn_glow(&mut app, 0.0);
        assert_eq!(paint_guidance(&mut app), counted(approach, 0, 2));

        put_body(&mut app, reach);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 0, 2));
        put_body(&mut app, outside);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(approach, 0, 2));
        {
            let guidance = app.world().resource::<FirstSessionGuidance>();
            assert_eq!(guidance.objective, harvest);
            assert_eq!((guidance.nodes_tended, guidance.nodes_present), (0, 2));
            assert!(!guidance.near_glow);
        }

        app.world_mut().despawn(node);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 0, 2));
        node = spawn_glow(&mut app, 0.0);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(approach, 0, 2));

        put_body(&mut app, 0.0);
        put_node(&mut app, node, 0.0);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 0, 2));
        app.world_mut().remove_resource::<SoftPresence>();
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 0, 2));
        put_node(&mut app, node, outside);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(approach, 0, 2));
        app.world_mut().insert_resource(SoftPresence {
            position: Vec3::new(outside, 0.0, 0.0),
            ..Default::default()
        });
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 0, 2));

        put_body(&mut app, 0.0);
        guide(&mut app).nodes_tended = 1;
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));
        assert_eq!(guide(&mut app).objective, harvest);
        guide(&mut app).objective = GuidanceObjective::OpenInventory;
        let satchel = card_line(GuidanceObjective::OpenInventory.prompt());
        assert_eq!(paint_guidance(&mut app), satchel);
        guide(&mut app).objective = harvest.clone();
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));

        guide(&mut app).house_live = true;
        guide(&mut app).harvests_completed = 1;
        let door = door_people_lines();
        let far_door = format!("{}\n{door}", counted(approach, 1, 2));
        let near_door = format!("{}\n{door}", counted(tend, 1, 2));
        assert_eq!(paint_guidance(&mut app), far_door);
        put_body(&mut app, outside);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), near_door);
        guide(&mut app).house_live = false;
        guide(&mut app).harvests_completed = 0;
        put_body(&mut app, 0.0);
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));

        app.world_mut().resource_mut::<Signpost>().until = Some(90.0);
        let posted = card_line(SIGNPOST_LINE);
        assert_eq!(paint_guidance(&mut app), posted);
        put_body(&mut app, outside);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), posted);
        app.world_mut().resource_mut::<Signpost>().until = None;
        assert_eq!(paint_guidance(&mut app), counted(tend, 1, 2));
        put_body(&mut app, 0.0);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));

        app.insert_resource(ButtonInput::<KeyCode>::default());
        app.insert_resource(l5_demo_bind());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.world_mut()
            .run_system_once(handle_guidance_dismiss_input)
            .unwrap();
        // GOALS-ALWAYS-1: H hides the strip (its Visibility) and leaves the card, its goal and its text alone; a second H shows it again.
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));
        assert!(!guide(&mut app).dismissed && guide(&mut app).active && app.world().resource::<LivedHourBind>().guidance_hidden);
        put_body(&mut app, outside);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(tend, 1, 2));
        tap_h(&mut app);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
        assert_eq!(paint_guidance(&mut app), counted(tend, 1, 2));
        put_body(&mut app, 0.0);
        ordinary_inputs_unchanged(&app);
        assert_eq!(paint_guidance(&mut app), counted(approach, 1, 2));

        app.world_mut().despawn(node);
        guide(&mut app).objective = GuidanceObjective::ApproachGlowingNode;
        guide(&mut app).nodes_present = 0;
        guide(&mut app).nodes_tended = 0;
        guide(&mut app).near_glow = false;
        guide(&mut app).moved_distance = 12.0;
        guide(&mut app).harvests_completed = 0;
        guide(&mut app).advance_if_ready();
        assert_eq!(
            guide(&mut app).objective,
            GuidanceObjective::ApproachGlowingNode
        );
        assert_eq!(paint_guidance(&mut app), card_line(approach));
        guide(&mut app).moved_distance = 12.001;
        guide(&mut app).near_glow = false;
        guide(&mut app).advance_if_ready();
        assert_eq!(guide(&mut app).objective, harvest);
        assert_eq!(paint_guidance(&mut app), card_line(tend));
        guide(&mut app).advance_if_ready();
        assert_eq!(guide(&mut app).objective, harvest);
        guide(&mut app).harvests_completed = 1;
        guide(&mut app).advance_if_ready();
        assert_eq!(guide(&mut app).objective, GuidanceObjective::OpenInventory);
        assert_eq!(paint_guidance(&mut app), satchel);
    }

    const HEARTWOOD_FIND: &str = "Yard-Worn Tend Hook";

    fn heartwood_call_app(preset: crate::hud_presets::HudPresetId, objective: GuidanceObjective, free_since: f32) -> App {
        use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin};
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut hour = HourSacred::default();
        (hour.complete, hour.hour_three_complete) = (true, true);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(1)))
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence::default())
            .insert_resource(hour)
            .insert_resource(FoundFinds { names: vec![HEARTWOOD_FIND], pending: None, equipped: None, dry: 0, lift: Default::default() })
            .init_resource::<AreaDifficulty>()
            .insert_resource(ActiveHudPreset { id: Some(preset) })
            .add_plugins((FirstSessionGuidancePlugin, HudLayoutPlugin));
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            (guidance.objective, guidance.free_since, guidance.active, guidance.dismissed) = (objective, free_since, true, false);
        }
        crate::test_env::single_thread(&mut app);
        app
    }

    fn heartwood_rearm(app: &mut App) {
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            (guidance.objective, guidance.active, guidance.dismissed, guidance.free_since) = (GuidanceObjective::HourThreeHeld, true, false, 0.0);
        }
        {
            let mut hour = app.world_mut().resource_mut::<HourSacred>();
            (hour.complete, hour.hour_three_complete) = (true, true);
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        *app.world_mut().resource_mut::<FoundFinds>() = FoundFinds { names: vec![HEARTWOOD_FIND], pending: None, equipped: None, dry: 0, lift: Default::default() };
        *app.world_mut().resource_mut::<AreaDifficulty>() = AreaDifficulty::default();
        *app.world_mut().resource_mut::<Signpost>() = Signpost { seen: true, until: None };
        app.update();
    }

    fn heartwood_text(app: &mut App) -> String { guidance_card_section(app).1 }

    #[test]
    fn heartwood_call_hc1_shows_on_the_strip() {
        use crate::hud_presets::HudPresetId;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc1");
        std::fs::write(dir.join(SIGNPOST_SAVE), "true").unwrap();
        for preset in [HudPresetId::Classic, HudPresetId::Minimal, HudPresetId::Management] {
            for (objective, since) in [(GuidanceObjective::HourThreeHeld, 0.0), (GuidanceObjective::FreeExploration, 7.0)] {
                let mut app = heartwood_call_app(preset, objective.clone(), since);
                app.update();
                assert_eq!(app.world().resource::<FirstSessionGuidance>().objective, objective, "{preset:?}");
                assert_eq!(heartwood_text(&mut app), format!("{}\n{HEARTWOOD_CALL}", card_line(objective.prompt())));
                assert_ne!(guidance_strip_visibility(&mut app), Visibility::Hidden, "{preset:?} {objective:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartwood_call_hc2_negatives() {
        use crate::hud_presets::HudPresetId;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc2");
        std::fs::write(dir.join(SIGNPOST_SAVE), "true").unwrap();
        let mut app = heartwood_call_app(HudPresetId::Classic, GuidanceObjective::HourThreeHeld, 0.0);
        heartwood_rearm(&mut app);
        assert!(heartwood_text(&mut app).contains(HEARTWOOD_CALL));
        let breaks: &[fn(&mut App)] = &[
            |a| { a.world_mut().resource_mut::<FoundFinds>().names.clear(); },
            |a| { a.world_mut().resource_mut::<FoundFinds>().pending = Some("waiting".into()); },
            |a| { a.world_mut().resource_mut::<AreaDifficulty>().record_clear(PlaceId::Heartwood); },
            |a| { a.world_mut().resource_mut::<HourSacred>().hour_three_complete = false; },
            |a| { a.world_mut().resource_mut::<HourSacred>().complete = false; },
            |a| { a.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood; },
            |a| { a.world_mut().resource_mut::<FirstSessionGuidance>().dismiss(); },
        ];
        for break_one in breaks {
            heartwood_rearm(&mut app);
            break_one(&mut app);
            app.update();
            let text = heartwood_text(&mut app);
            assert!(!text.contains(HEARTWOOD_CALL), "{text}");
        }
        heartwood_rearm(&mut app);
        *app.world_mut().resource_mut::<Signpost>() = Signpost { seen: false, until: Some(10_000.0) };
        app.update();
        assert_eq!(heartwood_text(&mut app), card_line(SIGNPOST_LINE));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartwood_call_hc3_redraws_when_finds_or_clears_change() {
        use crate::hud_presets::HudPresetId;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc3");
        std::fs::write(dir.join(SIGNPOST_SAVE), "true").unwrap();
        let mut app = heartwood_call_app(HudPresetId::Classic, GuidanceObjective::HourThreeHeld, 0.0);
        app.world_mut().resource_mut::<FoundFinds>().names.clear();
        app.update();
        assert!(!heartwood_text(&mut app).contains(HEARTWOOD_CALL));
        app.world_mut().resource_mut::<FoundFinds>().names.push(HEARTWOOD_FIND);
        app.update();
        assert_eq!(heartwood_text(&mut app).rsplit('\n').next(), Some(HEARTWOOD_CALL));
        app.world_mut().resource_mut::<AreaDifficulty>().record_clear(PlaceId::Heartwood);
        app.update();
        assert!(!heartwood_text(&mut app).contains(HEARTWOOD_CALL));
        assert_ne!(app.world().resource::<AreaDifficulty>().clears[slot(PlaceId::Heartwood)], 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartwood_call_hc4_loop_cue_wins() {
        use crate::hud_presets::HudPresetId;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc4");
        std::fs::write(dir.join(SIGNPOST_SAVE), "true").unwrap();
        let mut app = heartwood_call_app(HudPresetId::Classic, GuidanceObjective::HourThreeHeld, 0.0);
        app.insert_resource(WoodView { unit: 0, standing: true });
        app.update();
        let eligible = {
            let world = app.world();
            heartwood_call(world.resource(), Some(world.resource()), Some(world.resource()), Some(world.resource()), Some(world.resource()), Some(world.resource()))
        };
        let text = heartwood_text(&mut app);
        assert!(eligible);
        assert!(text.contains(LOOP_GATHER_CUE) && !text.contains(HEARTWOOD_CALL));
        assert!(text.split('\n').count() <= 2, "{text}");
        *app.world_mut().resource_mut::<Signpost>() = Signpost { seen: false, until: Some(10_000.0) };
        app.update();
        assert_eq!(heartwood_text(&mut app), card_line(SIGNPOST_LINE));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartwood_call_hc5_free_exploration_still_dismisses() {
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc5");
        let mut app = hour_card_end_app(8.0);
        app.update();
        let guidance = app.world().resource::<FirstSessionGuidance>();
        assert!(guidance.dismissed && !guidance.active && guidance.objective == GuidanceObjective::FreeExploration);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn heartwood_call_hc6_leaves_the_pulse_alone() {
        use crate::hud_presets::HudPresetId;
        let _lock = crate::test_env::lock();
        let (dir, _restore) = hour_card_end_scratch("hc6");
        std::fs::write(dir.join(SIGNPOST_SAVE), "true").unwrap();
        let mut app = heartwood_call_app(HudPresetId::Classic, GuidanceObjective::HourThreeHeld, 0.0);
        let mut epiphany = FirstHarvestEpiphany::default();
        (epiphany.pulse_line, epiphany.pulse_until) = ("kept-line".into(), 4.2);
        app.insert_resource(epiphany);
        app.update();
        assert!(heartwood_text(&mut app).ends_with(HEARTWOOD_CALL));
        let epiphany = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!((epiphany.pulse_line.as_str(), epiphany.pulse_until), ("kept-line", 4.2));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// FRAME-NINESLICE-1 FN7. Guidance visibility under the three presets, with and without an ImageNode.
    #[test]
    fn frame_nineslice_fn7_guidance_visibility() {
        use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId};
        let case = |id: HudPresetId, keep: bool| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, HudLayoutPlugin)).insert_resource(ActiveHudPreset { id: Some(id) }).insert_resource(LaunchDoor::InYard).add_systems(Startup, spawn_guidance_strip).update();
            if !keep {
                let e = app.world_mut().query_filtered::<Entity, With<FirstSessionGuidanceStrip>>().single(app.world()).unwrap();
                app.world_mut().entity_mut(e).remove::<ImageNode>();
            }
            let vis = |app: &mut App| *app.world_mut().query_filtered::<&Visibility, With<FirstSessionGuidanceStrip>>().single(app.world()).unwrap();
            let shown = vis(&mut app);
            app.insert_resource(LaunchDoor::Title);
            app.update();
            let r5 = vis(&mut app);
            app.insert_resource(LaunchDoor::InYard);
            app.world_mut().spawn((HudSlab(ID_CARE_STRIP), Visibility::Visible, Node::default()));
            app.update();
            (shown, r5, vis(&mut app))
        };
        for id in [HudPresetId::Classic, HudPresetId::Minimal, HudPresetId::Management] {
            let with = case(id, true);
            assert_eq!(with, case(id, false), "{id:?} with {with:?}");
            assert_eq!(with, (Visibility::Visible, Visibility::Hidden, Visibility::Hidden), "{id:?}");
        }
    }

    /// GUIDANCE-NEQ-1 GN1. FN7's real HudLayoutPlugin harness: a steady strip stays unmarked; R5/R2 yields still hide and churn, and restore wins (step 5).
    #[derive(Resource, Default)] struct GnTape(Vec<(Visibility, bool)>);
    fn gn_tape(q: Query<Ref<Visibility>, With<FirstSessionGuidanceStrip>>, mut t: ResMut<GnTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    #[test]
    fn guidance_neq_1_gn1_steady_strip_unmarked_yield_and_restore_still_win() {
        use crate::{hex_travel::PlacesPlate, hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId, HudYielded}};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, HudLayoutPlugin)).insert_resource(ActiveHudPreset { id: Some(HudPresetId::Classic) }).insert_resource(LaunchDoor::InYard).init_resource::<FirstSessionGuidance>().init_resource::<GnTape>().add_systems(Startup, spawn_guidance_strip).add_systems(Update, update_guidance_visibility).add_systems(Last, gn_tape);
        app.update(); app.update(); app.world_mut().resource_mut::<GnTape>().0.clear();
        let (v, h) = (Visibility::Visible, Visibility::Hidden); let mut care = None;
        let want = [(v, false), (v, false), (h, true), (h, true), (v, true), (v, false), (h, true), (h, true), (v, true), (v, false), (h, true), (h, false), (h, false), (v, true), (v, false)];
        for (i, exp) in want.iter().enumerate() {
            match i + 1 {
                3 => { app.insert_resource(PlacesPlate::default()); app.world_mut().resource_mut::<PlacesPlate>().open = true; }
                5 => app.world_mut().resource_mut::<PlacesPlate>().open = false,
                7 => care = Some(app.world_mut().spawn((HudSlab(ID_CARE_STRIP), Visibility::Visible, Node::default())).id()),
                9 => { app.world_mut().despawn(care.unwrap()); }
                11 => app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = true,
                13 => app.world_mut().resource_mut::<PlacesPlate>().open = true,
                14 => { app.world_mut().resource_mut::<PlacesPlate>().open = false; app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = false; }
                _ => {}
            }
            app.update();
            assert_eq!(*app.world_mut().query_filtered::<&Visibility, With<FirstSessionGuidanceStrip>>().single(app.world()).unwrap(), exp.0, "GN1 final Visibility, step {}", i + 1);
            let y = &app.world().resource::<HudYielded>().0;
            match i + 1 { 7 => assert!(y.contains(&ID_GUIDANCE), "GN1 R2 yield, step 7"), 9 => assert!(y.is_empty(), "GN1 R2 released, step 9"), _ => {} }
        }
        assert_eq!(app.world().resource::<GnTape>().0, want, "GN1 tape (final Visibility, is_changed) per tick");
    }
    fn guide_satchel(open: bool) -> App {
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin, crate::human_inventory::HumanInventoryPlugin, FirstSessionGuidancePlugin))
            .init_resource::<FirstHarvestEpiphany>().init_resource::<crate::human_soft_panels::HumanSoftPanels>().init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
            .init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<LivedHourBind>().init_resource::<crate::title_screen::HouseLabel>().init_resource::<FoundFinds>()
            .insert_resource(LaunchDoor::InYard).insert_resource(crate::human_inventory::HumanInventory { open, ..default() });
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
        app
    }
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
    #[test] fn pad_satchel_g1_dpad_down_and_open_satchel_finish_open_inventory() {
        let _env = crate::test_env::lock();
        let mut already = guide_satchel(true); already.update(); already.update();
        let g = already.world().resource::<FirstSessionGuidance>(); assert!(g.inventory_opened && g.objective == GuidanceObjective::ShareAbundance, "G1 satchel already open completes OpenInventory at once");
        let mut app = guide_satchel(false); hold(&mut app, GamepadButton::DPadDown, 1); app.update();
        let g = app.world().resource::<FirstSessionGuidance>();
        assert!(g.inventory_opened && g.objective == GuidanceObjective::ShareAbundance, "G1 D-pad Down completes OpenInventory");
    }

    fn pp_boot(tag: &str) -> (crate::test_env::UserDirEnvGuard, std::path::PathBuf, RestoreUserDir, App) {
        let lock = crate::test_env::lock();
        let (dir, restore) = hour_card_end_scratch(tag);
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin, crate::human_inventory::HumanInventoryPlugin, FirstSessionGuidancePlugin, crate::local_settings::LocalSettingsPlugin))
            .init_resource::<FirstHarvestEpiphany>().init_resource::<crate::human_soft_panels::HumanSoftPanels>().init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
            .init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<LivedHourBind>().init_resource::<crate::title_screen::HouseLabel>().init_resource::<FoundFinds>()
            .insert_resource(crate::hud_presets::ActiveHudPreset::default()).insert_resource(LaunchDoor::InYard).insert_resource(crate::human_inventory::HumanInventory { open: false, ..default() });
        crate::test_env::single_thread(&mut app);
        (lock, dir, restore, app)
    }
    fn pp_rows() -> [(GuidanceObjective, &'static str, &'static str); 10] {
        use GuidanceObjective::*;
        [(MoveAround, "WASD", " walk · "), (HarvestWithInteract, "E", " tend the glow"), (OpenInventory, "I", " open the inventory"), (ShareAbundance, "R", " share · "), (StepCharter, "Tab", " once · the ridge opens"), (PlantHouse, "Q", " plant a House stake"), (OpenLedger, "L", " opens the Ledger"), (BindEscort, "E", " bind at the Ledger"), (PlantFabricator, "Q", " plant the fabricator"), (FreeExploration, "E", " tend the well")]
    }
    fn pp_show(app: &mut App, obj: &GuidanceObjective) -> String {
        { let mut g = app.world_mut().resource_mut::<FirstSessionGuidance>(); (g.objective, g.active, g.dismissed) = (obj.clone(), true, false); }
        app.update(); guidance_card_section(app).1
    }
    fn pp_pad(app: &mut App) -> Entity {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let id = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
        app.update(); id
    }
    #[test] fn pad_prompts_f1_keyboard_floor() {
        let (_l, _d, _r, mut app) = pp_boot("f1");
        for (obj, _, _) in pp_rows() {
            // GOALS-ALWAYS-1: the first-minute movement hint is bare, with no "· H hides" tail; every other prompt keeps it.
            let want = if obj == GuidanceObjective::MoveAround { obj.prompt().to_string() } else { card_line(obj.prompt()) };
            assert_eq!(pp_show(&mut app, &obj), want, "{obj:?}");
        }
    }
    #[test] fn pad_prompts_f2_pad_swaps_head_keeps_tail() {
        let (_l, _d, _r, mut app) = pp_boot("f2"); pp_pad(&mut app);
        for (obj, head, tail) in pp_rows() {
            let text = pp_show(&mut app, &obj);
            assert_ne!(text, card_line(obj.prompt()), "{obj:?}");
            assert!(!text.starts_with(head) && text.contains(tail), "{obj:?} {text}");
            let mut rest = text.as_str();
            for word in obj.prompt()[head.len()..].split_whitespace() {
                if ["WASD", "Space", "Shift", "E", "I", "R", "Tab", "Q", "L", "1", "2"].contains(&word) { continue; }
                let i = rest.find(word).unwrap_or_else(|| panic!("{word} missing from {text}"));
                rest = &rest[i + word.len()..];
            }
        }
    }
    #[test] fn pad_prompts_f3_hotplug_repaint() {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let (_l, _d, _r, mut app) = pp_boot("f3");
        let kb = pp_show(&mut app, &GuidanceObjective::MoveAround);
        let id = pp_pad(&mut app);
        assert_ne!(guidance_card_section(&mut app).1, kb, "F3");
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Disconnected));
        app.update();
        assert_eq!(guidance_card_section(&mut app).1, kb, "F3 back");
    }
    #[test] fn pad_prompts_f4_settings_follow() {
        let (_l, _d, _r, mut app) = pp_boot("f4"); pp_pad(&mut app);
        let set = |app: &mut App, mode: &str, south: bool| { let mut s = app.world_mut().resource_mut::<LocalSettingsState>(); (s.inner.sprint_mode, s.inner.gamepad_south_use) = (mode.into(), south); };
        set(&mut app, "trigger", true); let trigger = pp_show(&mut app, &GuidanceObjective::MoveAround);
        set(&mut app, "key", true); assert_ne!(trigger, pp_show(&mut app, &GuidanceObjective::MoveAround), "F4 sprint");
        set(&mut app, "trigger", true); let on = pp_show(&mut app, &GuidanceObjective::HarvestWithInteract);
        set(&mut app, "trigger", false); assert_ne!(on, pp_show(&mut app, &GuidanceObjective::HarvestWithInteract), "F4 south");
    }
    #[test] fn pad_prompts_f5_counter_and_door() {
        let (_l, _d, _r, mut app) = pp_boot("f5"); pp_pad(&mut app);
        app.world_mut().spawn((crate::mercy_harvest_nodes::MercyHarvestNode { name: "glow", climate_id: 0, vitality: 1.0, harvests: 0, pulse: 0.0 }, Transform::from_xyz(0.0, 0.0, 0.0)));
        let text = pp_show(&mut app, &GuidanceObjective::HarvestWithInteract);
        assert!(text.split("  · H hides").next().unwrap().ends_with(" · 0/1"), "{text}");
        { let mut g = app.world_mut().resource_mut::<FirstSessionGuidance>(); (g.house_live, g.harvests_completed, g.objective) = (true, 1, GuidanceObjective::OpenLedger); }
        app.update();
        assert!(guidance_card_section(&mut app).1.ends_with(&door_people_lines()), "F5 door");
    }
    #[test] fn pad_prompts_f6_embassy_and_h() {
        let (_l, _d, _r, mut app) = pp_boot("f6"); pp_pad(&mut app);
        assert_eq!(pp_show(&mut app, &GuidanceObjective::EmbassySeat), card_line(GuidanceObjective::EmbassySeat.prompt()));
        assert_eq!(pp_show(&mut app, &GuidanceObjective::MoveAround), "left stick walk · LB jump · LT sprint", "GOALS-ALWAYS-1: the movement hint is just keys");
    }
    #[test] fn pad_prompts_f7_refine_cue() {
        let (_l, _d, _r, mut app) = pp_boot("f7"); let (hour, fac, fab) = refine_gate();
        app.insert_resource(hour).insert_resource(FactoryYard { factory: fac }).insert_resource(FabricatorYard { fab, bench_glow: 0.0 }).insert_resource(HexTravelState { current: PlaceId::Sanctuary }).insert_resource(WoodView { unit: 1, standing: false });
        let kb = pp_show(&mut app, &GuidanceObjective::OpenLedger);
        assert!(kb.ends_with(&format!("\n{LOOP_REFINE_CUE}")), "F7 kb {kb}");
        pp_pad(&mut app); let pad = guidance_card_section(&mut app).1;
        assert_eq!(pad.rsplit_once('\n').unwrap().1, LOOP_REFINE_CUE.replacen('Q', "X", 1), "F7 {pad}");
    }
    #[test] fn pad_prompts_f8_no_key_token_survives() {
        let (_l, _d, _r, mut app) = pp_boot("f8");
        pp_pad(&mut app);
        let cfg = app.world().resource::<LocalSettingsState>().inner.clone();
        let jump = pp_show(&mut app, &GuidanceObjective::MoveAround);
        assert_eq!(jump, "left stick walk · LB jump · LT sprint", "F8 jump");
        let share = pp_show(&mut app, &GuidanceObjective::ShareAbundance);
        assert_eq!(share.rsplit_once("flow, ").unwrap().1.split("  · H hides").next().unwrap(), "D-pad Right keeps in reserve", "F8 reserve");
        assert_eq!(share, card_line("D-pad Up share · D-pad Left gives to flow, D-pad Right keeps in reserve"), "F8 flow");
        for obj in pp_rows().into_iter().map(|row| row.0).chain([GuidanceObjective::EmbassySeat]) {
            let text = pp_show(&mut app, &obj);
            for &(key, verb) in super::pad_row(&obj) {
                if crate::input::pad_hint(verb, &cfg).is_none() { continue; }
                assert!(!text.split_whitespace().any(|word| word == key), "F8 {obj:?} {key} {text}");
            }
        }
    }

    // ---- GOALS-ALWAYS-1 ----
    fn tap_h(app: &mut App) {
        use bevy::ecs::system::RunSystemOnce;
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyH);
            keys.clear();
            keys.press(KeyCode::KeyH);
        }
        app.world_mut().run_system_once(handle_guidance_dismiss_input).unwrap();
        app.update();
    }

    /// GA7 — H obeys the key-capture gate: on the title door and with Places open an H press changes nothing (no hide, no toast, h_told kept);
    /// in the yard it still toggles and tells once.
    #[test]
    fn ga7_h_does_nothing_on_a_capturing_plate() {
        let mut app = ga_app();
        let quiet = |app: &App| (app.world().resource::<LivedHourBind>().guidance_hidden, app.world().resource::<crate::reveal::RevealState>().h_told, app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone());
        app.insert_resource(LaunchDoor::Title);
        tap_h(&mut app);
        assert_eq!(quiet(&app), (false, false, String::new()), "title door: H does nothing");
        app.insert_resource(LaunchDoor::InYard);
        let mut places = crate::hex_travel::PlacesPlate::default();
        places.open = true;
        app.insert_resource(places);
        tap_h(&mut app);
        assert_eq!(quiet(&app), (false, false, String::new()), "Places open: H does nothing");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        tap_h(&mut app);
        assert_eq!(quiet(&app), (true, true, H_TOAST.to_string()), "in the yard H hides and tells once");
    }

    /// A fresh yard through the real strip, visibility and goal-line systems: no nodes tended, three glows present.
    fn ga_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<GoalLine>()
            .init_resource::<crate::reveal::RevealState>()
            .init_resource::<FirstHarvestEpiphany>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(l5_demo_bind())
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, (update_guidance_visibility, update_goal_line).chain());
        app.world_mut().resource_mut::<FirstSessionGuidance>().nodes_present = 3;
        crate::test_env::single_thread(&mut app);
        app.update();
        app
    }

    /// GA1 — H is a toggle. It hides the prompt strip and nothing else: the goal stays, the card is not dismissed, the goal line keeps updating while hidden
    /// (the "J Goals" cue arrives after the first tend), and a second H brings the strip back.
    #[test]
    fn ga1_h_toggles_and_never_hides_the_goal_line() {
        let mut app = ga_app();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        assert_eq!(app.world().resource::<GoalLine>().0, "Tend three glows", "the goal is on screen before any key");
        tap_h(&mut app);
        let g = app.world().resource::<FirstSessionGuidance>();
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden && g.active && !g.dismissed, "H hides, it does not dismiss");
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        assert_eq!(app.world().resource::<GoalLine>().0, "Tend three glows", "H keeps the goal line");
        app.world_mut().resource_mut::<FirstSessionGuidance>().harvests_completed = 1;
        app.update();
        assert_eq!(app.world().resource::<GoalLine>().0, "Tend three glows · J Goals", "the goal line is live while H holds the rest down");
        tap_h(&mut app);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible, "a second H restores everything");
        assert_eq!(app.world().resource::<GoalLine>().0, "Tend three glows · J Goals");
        app.world_mut().insert_resource(LaunchDoor::Title);
        app.update();
        assert_eq!(app.world().resource::<GoalLine>().0, "", "no goal line outside the yard");
    }

    /// NG1 S1 — the real goal-line system: out of reach the card keeps "Tend three glows"; with a foe in strike reach it says "Strike the Prowler",
    /// at Level 2 "Strike on to Level 3"; a downed foe sends it back to the tend step; the J cue follows the first tend.
    #[test]
    fn ng1_s1_the_goal_line_follows_the_fight() {
        use crate::combat_core::{fight_home, CombatState, HEALTH};
        let mut app = ga_app();
        let home = fight_home(PlaceId::Sanctuary);
        app.insert_resource(CombatState::default()).insert_resource(crate::skill_xp::SkillXp::default()).insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        let stand = |app: &mut App, near: bool| { let d = if near { 0.0 } else { 40.0 }; app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(home[0] + d, 0.0, home[1]), ..Default::default() }); app.update(); };
        let line = |app: &App| app.world().resource::<GoalLine>().0.clone();
        stand(&mut app, false);
        assert_eq!(line(&app), "Tend three glows", "out of reach");
        stand(&mut app, true);
        assert_eq!(line(&app), "Strike the Prowler", "foe in reach");
        app.world_mut().resource_mut::<FirstSessionGuidance>().harvests_completed = 1; app.update();
        assert_eq!(line(&app), "Strike the Prowler · J Goals", "the J cue follows the first tend");
        app.world_mut().resource_mut::<crate::skill_xp::SkillXp>().xp[crate::skill_xp::COMBAT] = crate::skill_xp::xp_for_level(2); app.update();
        assert_eq!(line(&app), "Level 3 opens Plate and Wall · J Goals", "Level 2 points on");
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH; app.update();
        assert_eq!(line(&app), "Tend three glows · J Goals", "the foe is down, the card goes back to the tend step");
        app.world_mut().resource_mut::<CombatState>().predator_taken = 0;
        app.world_mut().resource_mut::<crate::skill_xp::SkillXp>().xp[crate::skill_xp::COMBAT] = crate::skill_xp::xp_for_level(3); app.update();
        assert_eq!(line(&app), "Tend three glows · J Goals", "Level 3: no combat step left");
    }

    /// GA2 — the first H on a save says how to undo it, once; the answer is saved with the save and no later H says it again.
    #[test]
    fn ga2_first_h_says_how_to_bring_it_back() {
        let mut app = ga_app();
        tap_h(&mut app);
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!((epi.pulse_line.as_str(), epi.pulse_until > 0.0), (H_TOAST, true));
        assert!(app.world().resource::<crate::reveal::RevealState>().h_told);
        assert!(crate::hud_presets::pulse_passes_clean_hide(H_TOAST), "the clean-yard HUD lets the toast through");
        assert!(H_TOAST.chars().count() <= 44);
        tap_h(&mut app);
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "", "the second H shows it again and takes the toast away");
        tap_h(&mut app);
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "", "the second hide on this save says nothing");
    }

    /// GA4 — every goal line is the list's own first title for its step, on one line. The 44-character doctrine cap holds for the whole first-hours chain;
    /// HUD-NOW-1: the line itself never passes 44; the two homeland titles that would with the cue lose the cue (not the title), and no other title may.
    #[test]
    fn ga4_every_goal_line_is_one_short_line() {
        use crate::homeland::ReachStep;
        let mut over = Vec::new();
        let mut check = |what: String, title: String| {
            let line = crate::abundance_journey_echo::goal_line(&title, true);
            assert!(!line.contains('\n') && !title.is_empty(), "{what}: {line}");
            assert!(line.chars().count() <= 44, "{what}: {line}");
            if !line.ends_with(crate::abundance_journey_echo::GOALS_CUE) { over.push(line); }
        };
        let mut o = GuidanceObjective::MoveAround;
        for _ in 0..16 {
            let snap = crate::goals_book::GoalsSnapshot { objective: o.clone(), nodes_required: 3, ..Default::default() };
            check(format!("{o:?}"), crate::goals_book::current_goal_title(&snap).expect("the oath is always open before it is sworn"));
            o = o.next();
        }
        for (step, book) in [(ReachStep::Muster, false), (ReachStep::Road, false), (ReachStep::Prowler, false), (ReachStep::Prowler, true), (ReachStep::Report, true)] {
            check(format!("{step:?}"), step.goal(book).unwrap().0.to_string());
        }
        assert_eq!(over, ["Walk the Coalition road to the gate", "Finish the first hours to open the way out"], "only these two titles drop the cue");
        assert_eq!(crate::abundance_journey_echo::goal_line("Tend a glow", false), "Tend a glow");
    }

    /// SANCTUARY-GUIDE-SYNC-1 r3 (Core HOLD 7889663803) - the guidance strip is the second bottom-right
    /// "Walk to a glow" surface. Runs the real strip (spawn_guidance_strip + update_guidance_visibility +
    /// update_guidance_text) with StartingQuestState: in Sanctuary with the chain open and no glow in reach the
    /// strip is Hidden for both "Walk to a glow" forms; a glow in reach keeps the tend prompt; all quests
    /// complete, outside Sanctuary, or another strip line (WASD walk) keep normal visibility.
    #[test]
    fn sgs1_hides_guidance_strip_walk_to_glow_during_sanctuary_quest() {
        use crate::hex_travel::HexTravelState;
        use crate::starting_quests::{QuestPhase, StartingQuestState};
        use shared::hex_travel::PlaceId;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LaunchDoor::InYard)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<HexTravelState>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<StartingQuestState>()
            .init_resource::<FirstHarvestEpiphany>()
            .add_systems(Startup, spawn_guidance_strip)
            .add_systems(Update, (update_guidance_visibility, update_guidance_text));
        let strip = |app: &mut App| *app.world_mut().query_filtered::<&Visibility, With<FirstSessionGuidanceStrip>>().single(app.world()).unwrap();
        let text = |app: &mut App| app.world_mut().query_filtered::<&Text, With<FirstSessionGuidanceText>>().single(app.world()).unwrap().as_str().to_string();
        app.world_mut().resource_mut::<NearbyMercyNode>().nodes_exist = true;
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        // A glow stands far from the player, so the strip's HarvestWithInteract line reads "Walk to a glow".
        app.world_mut().spawn((MercyHarvestNode { name: "glow", climate_id: 0, vitality: 1.0, harvests: 0, pulse: 0.0 }, Transform::from_xyz(40.0, 0.0, 0.0)));

        // Pre-accept, objective ApproachGlowingNode: "Walk to a glow".
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::ApproachGlowingNode;
        app.update();
        assert!(text(&mut app).starts_with("Walk to a glow"), "{}", text(&mut app));
        assert_eq!(strip(&mut app), Visibility::Hidden, "chain open, out of reach: the strip's Walk to a glow is hidden");

        // Quest 1 active, objective HarvestWithInteract while far: "Walk to a glow · n/3 · H hides" (Core frames b, g).
        app.world_mut().resource_mut::<StartingQuestState>().phase = QuestPhase::Active;
        {
            let mut g = app.world_mut().resource_mut::<FirstSessionGuidance>();
            g.objective = GuidanceObjective::HarvestWithInteract;
            g.nodes_present = 3;
            g.nodes_tended = 1;
        }
        app.update();
        assert!(text(&mut app).starts_with("Walk to a glow"), "{}", text(&mut app));
        assert_eq!(strip(&mut app), Visibility::Hidden, "HarvestWithInteract out of reach says Walk to a glow: hidden");

        // Glow in reach: the tend prompt shows on the care prompt; the strip keeps its at-glow rule.
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert_eq!(strip(&mut app), Visibility::Hidden, "at the glow the strip steps aside for the tend prompt");
        let line = crate::first_harvest_epiphany::world_care_prompt_line(true, true, true);
        assert_ne!(line, "Walk to a glow", "in reach the care prompt is the tend prompt: {line}");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;

        // Other strip lines stay: WASD walk (MoveAround) is not hidden by the questline.
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::MoveAround;
        app.update();
        assert!(!text(&mut app).starts_with("Walk to a glow"), "{}", text(&mut app));
        assert_eq!(strip(&mut app), Visibility::Visible, "WASD walk stays visible");

        // Outside Sanctuary: normal visibility.
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::HarvestWithInteract;
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        // Normal = what the strip does with no questline at all (it may yield to the care prompt).
        let outside_active = strip(&mut app);
        app.world_mut().resource_mut::<StartingQuestState>().phase = QuestPhase::AllCompleted;
        app.update();
        assert_eq!(outside_active, strip(&mut app), "outside Sanctuary the strip keeps its normal visibility");
        app.world_mut().resource_mut::<StartingQuestState>().phase = QuestPhase::Active;
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;

        // All Sanctuary quests complete: normal visibility restored.
        app.world_mut().resource_mut::<StartingQuestState>().phase = QuestPhase::AllCompleted;
        app.update();
        assert!(text(&mut app).starts_with("Walk to a glow"), "{}", text(&mut app));
        let done = strip(&mut app);
        app.world_mut().remove_resource::<StartingQuestState>();
        app.update();
        assert_eq!(done, strip(&mut app), "all quests complete: the strip keeps its normal visibility");
    }

    /// TIPS-OPT-IN-1: a fresh launch hides the bottom-right guidance strip.
    /// Opting in shows it, and H still toggles it. The choice survives save and reload.
    #[test]
    fn tips_opt_in_1_fresh_default_hides_strip_and_opt_in_lets_h_toggle() {
        use bevy::ecs::system::RunSystemOnce;
        use shared::local_settings::LocalSettings;

        let fresh = LocalSettings::default();
        assert!(!fresh.gameplay_tips_enabled(), "fresh launch keeps tips off");
        assert!(fresh.gameplay_tips_choice_pending());

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<Signpost>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(NearbyMercyNode::default())
            .insert_resource(LivedHourBind::default())
            .insert_resource(LocalSettingsState {
                inner: fresh,
                dirty: false,
            });
        app.world_mut().run_system_once(spawn_guidance_strip).unwrap();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden, "fresh default hides the WASD strip");

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .choose_gameplay_tips(true);
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible, "opting in shows the strip");

        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden, "H hides opted-in tips");

        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        app.world_mut().run_system_once(update_guidance_visibility).unwrap();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible, "second H shows opted-in tips");

        let saved = app.world().resource::<LocalSettingsState>().inner.to_json().unwrap();
        let back = LocalSettings::from_json(&saved).unwrap();
        assert!(back.gameplay_tips_enabled(), "opt-in survives reload");
        assert!(!back.gameplay_tips_choice_pending());

        let mut off = LocalSettings::default();
        off.settle_gameplay_tips_choice();
        let back_off = LocalSettings::from_json(&off.to_json().unwrap()).unwrap();
        assert!(!back_off.gameplay_tips_enabled(), "leaving tips off survives reload");
        assert!(!back_off.gameplay_tips_choice_pending(), "settled choice does not ask again");

        let legacy = LocalSettings::from_json(r#"{"schema":"powrush_settings_v1","hide_slabs":false}"#).unwrap();
        assert!(!legacy.gameplay_tips_enabled(), "a save from before this card keeps tips off");
        assert!(legacy.gameplay_tips_choice_pending(), "a save from before this card still offers the choice");
        assert!(!legacy.hide_slabs);
    }

    fn toi1_app() -> App {
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<Signpost>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(NearbyMercyNode::default())
            .insert_resource(LivedHourBind::default())
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::default(),
                dirty: false,
            })
            .add_plugins(FirstSessionGuidancePlugin);
        app.update();
        app
    }

    fn toi1_card_display(app: &mut App) -> (Visibility, Display) {
        let mut q = app.world_mut().query_filtered::<(&Visibility, &Node), With<TipsOptInCard>>();
        let (vis, node) = q.single(app.world()).expect("tips card");
        (*vis, node.display)
    }

    #[test]
    fn toi1_fresh_launch_defaults_tips_off_and_bar_hidden() {
        let mut app = toi1_app();
        let settings = &app.world().resource::<LocalSettingsState>().inner;
        assert!(!settings.gameplay_tips_enabled());
        assert!(settings.gameplay_tips_choice_pending());
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden, "fresh launch hides the tips bar");
        assert_eq!(toi1_card_display(&mut app), (Visibility::Visible, Display::Flex), "first launch shows the card");
    }

    #[test]
    fn toi1_show_tips_enables_bar_and_marks_prompt_seen() {
        let mut app = toi1_app();
        app.world_mut().resource_mut::<TipsOptInHighlight>().show_tips = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        let settings = &app.world().resource::<LocalSettingsState>().inner;
        assert!(settings.gameplay_tips_enabled(), "Show Tips enables tips");
        assert!(!settings.gameplay_tips_choice_pending(), "prompt seen");
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        assert_eq!(toi1_card_display(&mut app).0, Visibility::Hidden, "card closes after the choice");
    }

    #[test]
    fn toi1_keep_off_keeps_bar_hidden_and_marks_prompt_seen() {
        let mut app = toi1_app();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        let settings = &app.world().resource::<LocalSettingsState>().inner;
        assert!(!settings.gameplay_tips_enabled(), "Keep Off leaves tips off");
        assert!(!settings.gameplay_tips_choice_pending(), "prompt seen");
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden);
        assert_eq!(toi1_card_display(&mut app).0, Visibility::Hidden);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        assert_eq!(toi1_card_display(&mut app).0, Visibility::Hidden, "card stays closed");
    }

    #[test]
    fn toi1_persistence_round_trip_and_old_saves_load_tips_off() {
        use crate::local_session_persist::apply_gameplay_tips_from_session;
        use shared::local_settings::LocalSettings;
        let mut on = LocalSettings::default();
        on.choose_gameplay_tips(true);
        let mut loaded = LocalSettings::default();
        apply_gameplay_tips_from_session(&mut loaded, Some(true), Some(true));
        assert!(loaded.gameplay_tips_enabled());
        assert!(!loaded.gameplay_tips_choice_pending());

        let mut off = LocalSettings::default();
        apply_gameplay_tips_from_session(&mut off, Some(false), Some(true));
        assert!(!off.gameplay_tips_enabled());
        assert!(!off.gameplay_tips_choice_pending(), "Keep Off survives reload");

        let mut old = LocalSettings::default();
        apply_gameplay_tips_from_session(&mut old, None, None);
        assert!(!old.gameplay_tips_enabled(), "older save loads tips off");
        assert!(old.gameplay_tips_choice_pending(), "older save still offers the choice");

        let legacy = LocalSettings::from_json(r#"{"schema":"powrush_settings_v1","hide_slabs":false}"#).unwrap();
        assert!(!legacy.gameplay_tips_enabled());
    }

    #[test]
    fn toi1_h_hide_still_works_when_tips_are_enabled() {
        let mut app = toi1_app();
        app.world_mut().resource_mut::<LocalSettingsState>().inner.choose_gameplay_tips(true);
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible);
        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Hidden, "H hides opted-in tips");
        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        app.update();
        assert_eq!(guidance_strip_visibility(&mut app), Visibility::Visible, "second H shows them again");
    }

}

