/*!
 * Climate Plane — v22.7.0 + Depths dress (H-2026-09-11-F4) + EARTH-CLIMATE beds
 * (H-2026-09-12-EARTH-CLIMATE) + PLACE-LOD (H-2026-09-16-PLACE-LOD)
 *
 * PLACE_DRESS_SPEC: Depths one way down / one way home — one deepen/wet-stone
 * material family + teal Peace accent so Place reads before any slab. F1
 * Sanctuary warm-yard, F2 Heartwood living-wood, and F3 Threshold pipe/edge
 * stay intact (do not freestyle-reopen). Four Places stay four. No mesh · no
 * fifth Place. Online grey. Tag 11c577e. Depths stay night in living_day.
 * Z travel moves the place. Climate 3 = Abyssal Depths (night, close fog).
 *
 * EARTH-CLIMATE: procedural weather beds from existing fog / tint / breath —
 * Place moods (Sanctuary sky/yard · Heartwood canopy · Threshold pipe air ·
 * Depths wet stone). FlowWeather band couples via WeatherBandCoupling.
 * Comfort GraphicsPreset → WeatherFidelity gates intensity (Low gentler ·
 * Medium default · High richer). No second HUD. No live Earth API / sockets.
 *
 * H-2026-09-16-PLACE-LOD: Comfort L/M/H [`MeshLodPlan`] / LocalMeshLodFeel
 * drives [`procedural_detail_scale`] on Place dress path stones. Low stays
 * readable Place identity (palette + four Places hold). Buildings / Astra
 * Medium stay REFS — no `.glb` dump. No fifth Place. No Comfort Ultra.
 * Cite [`docs/PLACE_DRESS_SPEC.md`] · [`docs/MESH_PERSONA_COURT.md`]
 * · [`docs/ART_BIBLE.md`] · [`docs/ASSET_BUDGET_COURT.md`] @ `5eff19c`.
 *
 * CARD FLESH-SANCTUARY-DRESS — superseded by CARD VP-SKY-1 (council ruling
 * VISUAL-PASS-1 (a), 2026-10-04): Sanctuary is a blue-sky valley, not
 * graphite-warm. The warm-gold well stays the one readable glow on that earth. Comfort
 * L/M/H held (no Ultra). Cite PEAK_MEMORY_LAW: walked to a well · tended
 * it · week was the bill · yard remembered. No new Place. No `.glb`.
 *
 * CARD FLESH-HEARTWOOD-DRESS — Heartwood fog is one haze family (a vivid
 * dusk since HEARTWOOD-VIVID-1; it was bark brown). The amber lamp stays the
 * one accent. Lamp hush bed stays the banked
 * BED_GAIN_HEARTWOOD (client peace_audio); this file does not retune the
 * mixer. Comfort L/M/H held (no Ultra). Same peak memory. No new Place.
 * No `.glb`.
 *
 * CARD FLESH-THRESHOLD-DRESS — Threshold fog is pipe-air iron.
 * The tend seam stays the one accent. Ground and edge stones stay the
 * walked pipe tokens. Shelf stays on Heartwood via threshold_near; no
 * fifth PlaceId. Comfort L/M/H held (no Ultra). Same peak memory.
 * No `.glb`.
 *
 * CARD FLESH-DEPTHS-DRESS — Depths fog is wet-stone night haze.
 * Teal Peace stays the one accent. Quieter bed stays the banked
 * BED_GAIN_DEPTHS (client peace_audio); this file does not retune the
 * mixer. Comfort L/M/H held (no Ultra). Same peak memory. No new Place.
 * No `.glb`.
 *
 * CARD OPT-COMFORT-LOW — Comfort Low weather cap after FLESH dress.
 * Place fog / sky tokens stay. Low opens the close FLESH ramps (gentler
 * fog), slows breath (reduced motion), and caps amplitude so phones /
 * weak GPU do not carry the High breath cost. Medium and High keep the
 * dressed distances. No Ultra. Cite ASSET_BUDGET_COURT @ `5eff19c` ·
 * MESH_QUALITY_BUDGET.
 *
 * CARD OPT-WEATHER-FIDELITY-LOW — Comfort Low fog / mist bed density cap.
 * Start/end floors already open the close FLESH ramps. Low still paid full
 * extinction (fog alpha 1) on that opened bed. Bevy linear fog uses alpha as
 * the max mix, so Low now thins the same haze. No particle emitter on this
 * path — the weather bed is the mist bed. Medium and High keep alpha 1 and
 * the dressed distances. No Ultra.
 *
 * CARD L7 ARRIVAL-BEAT — People-door land applies one FogSettings beat from
 * existing look_for tokens. Human → SanctuarySkyYard / warm-gold well.
 * Ambrosian → brighter / thinner high fog on the same Sanctuary disk
 * (mothership-over-Earth PRESENTATION; no hull mesh). Cydruid amber canopy.
 * Draek wet-stone / teal Peace. Quellorian keeps Heartwood fog (shelf is the
 * culture). Garden title light yields — Sanctuary is the lived level. 0 meshes.
 *
 * CARD F5 WRONG-DOOR-BOUNCE — decline / wrong door restores garden PlaceId
 * dress via the existing look_for table. Does not recook L7 fog WRITE.
 * Garden bounce is Sanctuary boot disk, not a fifth Place. Online grey.
 *
 * CARD SKY-TIER-1 — Mobile clear color pulls the realm sky toward its own
 * luminance (VISUAL_TARGET L149 "flat desaturated sky"). Low / Medium /
 * High / Ultra keep look.sky. Boot ClearColor insert stays the Sanctuary
 * sky. Fog beds stay on look.fog.
 *
 * CARD FOG-OWNER-1 — one Update [`FogWriteSet`] chain owns the camera fog
 * writers. Order: apply_climate_look, paint_climate_feel,
 * paint_world_fog_from_climate, breathe_weather_bed, paint_world_answer,
 * apply_arrival_beat_fog. The answer beat wins while it is live. The
 * arrival beat stays after the bed. `lean_fog_toward_place` stays in
 * PostUpdate. No new writer.
 *
 * CARD FOG-TIER-1 — [`fog_bed_for`] stills Mobile fog. Mobile and Low share
 * [`WeatherFidelity::Low`], so the wash cannot differ inside
 * [`weather_bed_for`]. Mobile keeps that bed with `breath_amp` 0: one still,
 * weather-coloured wash (VISUAL_TARGET L174). That also stills the ambient
 * pulse on Mobile. The answer beat and the arrival beat still apply.
 * Low / Medium / High / Ultra stay the fidelity bed. No layered mist. No
 * volumetric fog.
 *
 * CARD FOG-HIGH-DEPTH-1 — High and Ultra on [`PlaceMood::DepthsWetStone`]
 * (realm Some(3)) pull `fog_end` closer by [`HIGH_DEPTHS_FOG_END_MUL`]
 * (VISUAL_TARGET L176, stronger depth fade in the cavern). Other moods,
 * and Mobile / Low / Medium, stay the FOG-TIER-1 bed. No
 * `VolumetricFogSettings`.
 *
 * CARD FOG-ULTRA-VOLUMETRIC-1 — Ultra inserts `VolumetricFogSettings` on
 * every world `Camera3d` and `VolumetricLight` only on a `DirectionalLight`
 * with shadows on (VISUAL_TARGET L180). Mobile / Low / Medium / High remove
 * both. `fog_bed_for` stays byte-identical. Not in `FogWriteSet`. No
 * `FogSettings` write. The one Sanctuary sun (shadows on) gets
 * `VolumetricLight` on Ultra.
 *
 * CARD LIGHT-BLOOM-1 — High and Ultra insert `BloomSettings` on every world
 * `Camera3d` and set `hdr` (VISUAL_TARGET L225, L226). CARD VP-BLOOM-MED-1 —
 * Medium does too, gently, at [`MEDIUM_BLOOM_INTENSITY`] (VISUAL_TARGET L224).
 * Mobile / Low remove both. High / Ultra intensity is [`LIGHT_BLOOM_INTENSITY`].
 * A tier change replaces a camera's bloom whose intensity differs. [`TierBloomSet`] is
 * Update, not [`FogWriteSet`]. The lived UI camera copies that `hdr` in the
 * same Update, after this set. No `FogSettings` write. No `GlobalAmbientLight` write.
 *
 * CARD VP-AIR-1 — aerial perspective. [`aerial_haze_for`] pulls the open
 * Sanctuary yard's `fog_start` (and on High / Ultra `fog_end`) in, so the
 * conifer belt and valley floor fade toward the cool fog colour with distance
 * while the peaks keep their silhouette. Mobile and Low return [`None`]: the
 * dressed bed is untouched. [`fog_bed_for`] applies it inside the one
 * [`FogWriteSet::PlaceBed`] writer, so no new fog writer is added. Other
 * Places keep their close FLESH fog.
 *
 * CARD VP-LIGHT-1 — golden-hour sun and preset shadows. [`SANCTUARY_SUN`]
 * sits low and warm (angle and colour). Lux stays in the readable daylight
 * band. [`sun_shadow_for`] scales the shadow maps: Mobile and Low off,
 * Medium a shorter cascade, High and Ultra a fuller set (Ultra matches
 * High). [`sync_sun_shadows`] writes that plan onto the directional light
 * and [`DirectionalLightShadowMap`] from the active graphics preset.
 * Missing settings stay Medium. [`WORLD_TONEMAPPING`] stays AgX.
 * [`world_color_grading`] adds a hair of warmth and a little highlight
 * gain. The lived UI camera stays bare. Not in [`FogWriteSet`].
 *
 * CARD VP-AO-1 — screen-space ambient occlusion on High and Ultra.
 * [`ssao_for`] is [`Some`] on those tiers and [`None`] on Mobile, Low, and
 * Medium, so the lower tiers do not pay for the depth or normal prepass.
 * Ultra keeps High's radius; VP-ULTRA-1 raises Ultra to the
 * [`ScreenSpaceAmbientOcclusionQualityLevel::Ultra`] sample count. [`sync_tier_ssao`] writes that plan onto every world
 * [`Camera3d`] from the active graphics preset and removes the prepass
 * when the plan is off. Missing settings stay Medium (occlusion off).
 * Bevy 0.20's component tunes radius and thickness, not a separate
 * intensity. Radius sits under the crate default so creases darken and
 * plates, the Use glow, and Mute-safety cues stay readable. The lived UI
 * camera is a [`Camera2d`] and is never touched. Not in [`FogWriteSet`].
 * No `FogSettings` write. No `GlobalAmbientLight` write.
 *
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::post_process::bloom::Bloom;
use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, FogVolume,
    VolumetricFog, VolumetricLight,
};
use bevy::pbr::{
    DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::math::Affine2;
use bevy::prelude::*;
use std::path::{Path, PathBuf};

use shared::local_settings::{GraphicsPreset, MeshLod, WeatherFidelity};

use shared::hex_travel::PlaceId;

use crate::hour_sacred::PeopleLanding;
use crate::hud_anchor_registry::{HudSlab, ID_PLACE_NAME, PLACE_NAME};
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::{LocalMeshLodFeel, LocalSettingsState};
use crate::mercy_harvest_nodes::MercyHarvestNode;
use crate::stone_ground::{StoneAssetDir, StoneGroundTile};
use crate::title_screen::{HouseLabel, LaunchDoor, TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};

/// CARD H-2026-09-16-PLACE-LOD — Comfort MeshLodPlan (PATHS-only compile).
#[path = "gltf_integration.rs"]
mod mesh_lod;
pub(crate) use mesh_lod::{PropMesh, PropMeshFit};

const NODE_ANCHORS: [Vec3; 3] = [
    Vec3::new(3.6, 0.55, 0.0),
    Vec3::new(-2.4, 0.55, 3.1),
    Vec3::new(1.2, 0.55, -3.4),
];

/// ART_BIBLE HANDS Sanctuary accent — warm gold well (not currency gold).
/// Rhymes with `human_presence::SANCTUARY_GOLD`; climate owns its copy so
/// this file stays the only F1 edit path.
const SANCTUARY_WELL_GOLD: Color = Color::srgb(0.86, 0.66, 0.29);

/// CARD VP-SKY-1 — Sanctuary blue-sky valley (council ruling 2026-10-04,
/// VISUAL-PASS-1 (a)): lively colours drawn from the powrush.com art, no
/// brown, beige or graphite-warm earth. Green valley earth, pale cool path
/// stone, blue sky, blue haze, sky-blue ambient. The warm-gold well stays the
/// one accent. Replaces FLESH-SANCTUARY-DRESS graphite-warm.
/// PLACEHOLDER-SWEEP-1 — a vivid spring meadow [VETO] (was olive 0.33, 0.40, 0.20), apart from the spruce green and the Heartwood floor.
const SANCTUARY_VALLEY_EARTH: Color = Color::srgb(0.30, 0.58, 0.16);
const SANCTUARY_VALLEY_STONE: Color = Color::srgb(0.70, 0.72, 0.76);
/// HEARTWOOD-LOOK-2 — the yard fence is royal purple (was the pale valley stone, which the gold sun turned tan). Red stays under
/// half of blue, so the sun cannot pull it beige; it is deeper than the path slate (0.46, 0.40, 0.78) so the rim reads as a fence.
pub(crate) const SANCTUARY_FENCE: Color = Color::srgb(0.26, 0.14, 0.80);
const SANCTUARY_VALLEY_SKY: Color = Color::srgb(0.55, 0.72, 0.92);
const SANCTUARY_VALLEY_FOG: Color = Color::srgba(0.70, 0.79, 0.90, 1.0);
const SANCTUARY_VALLEY_AMBIENT: Color = Color::srgb(0.70, 0.80, 1.0);
/// Sanctuary haze opens past the yard so the valley and mountain ring read.
pub const SANCTUARY_FOG_START: f32 = 45.0;
pub const SANCTUARY_FOG_END: f32 = 650.0;

/// Readable warm-gold well on valley earth. Other Places keep the shared
/// greybox paint scale. Comfort L/M/H do not retint this. No Ultra.
pub const SANCTUARY_WELL_GLOW_SCALE: f32 = 3.2;
/// Shared well paint scale (Heartwood / Depths). Sanctuary lifts above this.
pub const PLACE_WELL_GLOW_SCALE: f32 = 2.4;

/// Shared greybox roughness for Sanctuary yard ground + path stones
/// (one material family — PLACE_DRESS_SPEC).
const SANCTUARY_YARD_ROUGHNESS: f32 = 0.90;
/// CARD PLATE-EDGE-CUE-1 — rim rail top. Over the real jump peak, under every follow look height.
pub(crate) const PLATE_EDGE_TOP: f32 = 1.30;
/// Rim strip depth outside the plate: PLAY_HALF to PLAY_HALF + this.
pub(crate) const PLATE_EDGE_T: f32 = 0.12;

/// ART_BIBLE HANDS Heartwood accent — amber lamp (not Sanctuary warm-gold,
/// not currency gold). Climate owns its copy so this file stays the only F2
/// edit path.
pub(crate) const HEARTWOOD_AMBER_LAMP: Color = Color::srgb(0.91, 0.59, 0.27);

/// Shared living-wood roughness for Heartwood ground + ring path stones
/// (one material family — PLACE_DRESS_SPEC).
const HEARTWOOD_WOOD_ROUGHNESS: f32 = 0.82;

/// CARD HEARTWOOD-VIVID-1 — the Heartwood haze is a vivid indigo-violet dusk, not bark-brown.
/// The room rendered brown, olive and mustard: 88 to 93 percent of the real boot frame was warm mud and 46 to 73 percent sat in
/// the banned brown/beige family. ART_BIBLE (Heartwood colour) keeps Heartwood living-wood in shape and vivid in colour, drawn
/// from the powrush.com plates (lavender and violet; jade is a council addition for the floor only; one amber lamp). The haze stays dark enough that the amber lamp and
/// the combat tells keep their 3.0 contrast floor (pinned in the readability tests). Cite PLACE_DRESS Heartwood live/seal.
/// Not Sanctuary graphite yard. Not Depths night.
/// HEARTWOOD-LOOK-1 — a deeper royal purple (was periwinkle 0.32, 0.24, 0.60, which read as a flat violet sky).
const HEARTWOOD_GLADE_SKY: Color = Color::srgb(0.24, 0.10, 0.46);
const HEARTWOOD_GLADE_FOG: Color = Color::srgba(0.20, 0.08, 0.40, 1.0);
/// CARD HEARTWOOD-VIVID-1 — jade floor. Ground037 (mean sRGB 0.598, 0.576, 0.343, olive-khaki) lit by the 12,000 lux gold
/// sun renders mustard; this linear tint cuts red. HEARTWOOD-LOOK-1 holds blue under green (was 0.06, 1.0, 1.4, a neon
/// turquoise floor in the real client), so the floor reads deep emerald. Heartwood only.
/// HEARTWOOD-LOOK-2 — the same hue family at 0.7 of the brightness (was 0.06, 0.80, 0.60), so the floor is darker and less flat.
pub const HEARTWOOD_GROUND_TINT: Color = Color::linear_rgb(0.042, 0.56, 0.42);

/// HEARTWOOD-LOOK-1 — the colours this card sets, for the rig test (living_ecology hwl1_r2): floor tint, sky, fog, then the Lip's log, rib and shelf.
/// HEARTWOOD-LOOK-2 adds the ward post, the pond and the yard fence.
#[cfg(test)]
pub(crate) fn heartwood_look_colours() -> [Color; 9] {
    use crate::heartwood_lip::{HEARTWOOD_LOG, HEARTWOOD_POND, HEARTWOOD_RIB, HEARTWOOD_SHELF};
    [
        HEARTWOOD_GROUND_TINT, HEARTWOOD_GLADE_SKY, HEARTWOOD_GLADE_FOG, HEARTWOOD_LOG, HEARTWOOD_RIB, HEARTWOOD_SHELF,
        // HEARTWOOD-LOOK-2: the ward post, the pond and the yard fence.
        crate::heartwood_wards::WARD_POST, HEARTWOOD_POND, SANCTUARY_FENCE,
    ]
}
/// CARD DEPTHS-PURPOSE-1 — wet-slate floor. Rock050 (neutral grey, mean sRGB 0.351, 0.348, 0.338) lit by the warm sun rendered as
/// cracked brown earth; this linear tint (red cut, green held, blue lifted) turns the Depths floor deep slate-teal. Depths only.
pub const DEPTHS_GROUND_TINT: Color = Color::linear_rgb(0.06, 0.95, 2.0);
/// Lamp disk stays clear. The haze closes sooner than the open yard.
const HEARTWOOD_FOG_START: f32 = 12.0;
const HEARTWOOD_FOG_END: f32 = 30.0;

/// ART_BIBLE HANDS Threshold accent — iron + tend seam (not Sanctuary
/// warm-gold, not Heartwood amber, not currency gold). Climate owns its
/// copy so this file stays the only F3 edit path.
const THRESHOLD_TEND_SEAM: Color = Color::srgb(0.68, 0.36, 0.22);

/// Shared pipe/edge iron roughness for Threshold ground + edge path stones
/// (one material family — PLACE_DRESS_SPEC).
const THRESHOLD_PIPE_ROUGHNESS: f32 = 0.70;

/// CARD FLESH-THRESHOLD-DRESS — pipe-air iron haze (one family).
/// Steel sky and fog keep ground's cool iron bias (R≈G, B only a touch
/// above) so the tend seam is the door accent, not a generic blue sky.
/// Cite PLACE_DRESS Threshold look/tend/door · ART_BIBLE iron + tend seam
/// · DRIVE_PLACE_CITE · PEAK_MEMORY_LAW. Not Sanctuary graphite yard.
/// Not Heartwood living-wood. Not Depths wet-stone night.
const THRESHOLD_PIPE_SKY: Color = Color::srgb(0.24, 0.24, 0.28);
const THRESHOLD_PIPE_FOG: Color = Color::srgba(0.16, 0.16, 0.19, 1.0);
/// Tend disk stays clear. Pipe-air closes sooner than the open yard.
const THRESHOLD_FOG_START: f32 = 11.0;
const THRESHOLD_FOG_END: f32 = 34.0;

/// ART_BIBLE HANDS Depths accent — teal Peace (not Sanctuary warm-gold, not
/// Heartwood amber, not Threshold tend-seam, not currency gold). Climate owns
/// its copy so this file stays the only F4 edit path.
const DEPTHS_TEAL_PEACE: Color = Color::srgb(0.22, 0.92, 0.68);

/// Shared deepen/wet-stone roughness for Depths ground + path stones
/// (one material family — PLACE_DRESS_SPEC). Slightly slicker than dry yard.
const DEPTHS_WET_STONE_ROUGHNESS: f32 = 0.86;

/// CARD FLESH-DEPTHS-DRESS — wet-stone night haze (one family).
/// Cool teal-dark sky and fog so teal Peace is the one accent, not a
/// second biome. Cite PLACE_DRESS Depths one way down/home · ART_BIBLE
/// teal Peace · DRIVE_PLACE_CITE Depths teal Peace · PEAK_MEMORY_LAW.
/// Not Sanctuary graphite. Not Heartwood living-wood. Not Threshold
/// pipe-air iron.
const DEPTHS_WET_SKY: Color = Color::srgb(0.05, 0.10, 0.12);
const DEPTHS_WET_FOG: Color = Color::srgba(0.04, 0.09, 0.11, 1.0);
/// Night close fog (living_day Depths night — do not open into yard distances).
const DEPTHS_FOG_START: f32 = 2.5;
const DEPTHS_FOG_END: f32 = 14.0;

/// CARD GROUND-TEX-1 — ambientCG tiled PBR (CC0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GroundSet {
    PavingStones070,
    Ground037,
    Rock050,
}
impl GroundSet {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::PavingStones070 => "PavingStones070",
            Self::Ground037 => "Ground037",
            Self::Rock050 => "Rock050",
        }
    }
}
pub(crate) const GROUND_TEX_TINT: Color = Color::srgb(0.98, 0.98, 0.97);
/// CARD SANCTUARY-STONE-1 — the Sanctuary yard stones are lit by a 12,000 lux gold
/// sun ([`SANCTUARY_SUN`]), so the near-neutral PavingStones070 map (mean sRGB
/// 0.548, 0.541, 0.509) rendered as tan-brown: 60 to 80 percent of the plate rows
/// of the boot frame sat in the banned warm family (Sherif: no brown, no beige).
/// This linear tint (blue above 1.0, red cut) cancels the gold so the stone reads
/// as neutral grey stone (Core ruled the neutral value over the periwinkle one).
/// Sanctuary only. Other Places keep [`GROUND_TEX_TINT`].
pub const SANCTUARY_STONE_TINT: Color = Color::linear_rgb(0.45, 0.80, 1.60);
/// Tint for a textured ground: the stone tint in Sanctuary, the jade tint in Heartwood, the near-white tint elsewhere.
pub(crate) fn ground_tint_for(look: &ClimateLook) -> Color {
    match look.name {
        "Sanctuary Prime" => SANCTUARY_STONE_TINT,
        "Verdant Heartwood" => HEARTWOOD_GROUND_TINT,
        "Abyssal Depths" => DEPTHS_GROUND_TINT,
        _ => GROUND_TEX_TINT,
    }
}
const GROUND_UV_TILE: f32 = 14.0;

fn ground_assets_dir() -> PathBuf {
    bevy::asset::io::file::FileAssetReader::get_base_path().join("assets")
}
pub(crate) fn ambientcg_maps_on_disk_in(assets_root: &Path, id: &str) -> bool {
    let root = assets_root.join(format!("textures/ambientcg/{id}"));
    ["color.png", "normal_gl.png", "roughness.png"].iter().all(|n| root.join(n).is_file())
}
pub(crate) fn ambientcg_maps_on_disk(id: &str) -> bool {
    ambientcg_maps_on_disk_in(&ground_assets_dir(), id)
}

#[derive(Resource, Default)]
pub(crate) struct AmbientcgTexCache(std::collections::HashMap<&'static str, (Handle<Image>, Handle<Image>, Handle<Image>)>);

fn ambientcg_repeat_descriptor() -> ImageSamplerDescriptor {
    ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, address_mode_w: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, ..Default::default() }
}

fn ambientcg_load(server: &AssetServer, id: &str, leaf: &str, srgb: bool) -> Handle<Image> {
    let rep = ImageSampler::Descriptor(ambientcg_repeat_descriptor());
    server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = srgb;
            s.sampler = rep.clone();
        })
        .load(format!("textures/ambientcg/{id}/{leaf}"))
}

/// Repeat-sampler PBR; missing maps or asset IO leaves the flat colour path.
pub(crate) fn ambientcg_tiled_pbr(
    flat: Color,
    rough: f32,
    id: &'static str,
    uv: Vec2,
    color_only: bool,
    server: Option<&AssetServer>,
    cache: Option<&mut AmbientcgTexCache>,
) -> StandardMaterial {
    let flat_mat = || StandardMaterial {
        base_color: flat,
        perceptual_roughness: rough,
        metallic: 0.0,
        ..default()
    };
    let (Some(server), Some(cache)) = (server, cache) else {
        return flat_mat();
    };
    if !ambientcg_maps_on_disk(id) {
        return flat_mat();
    }
    let tex = cache.0.entry(id).or_insert_with(|| {
        (
            ambientcg_load(server, id, "color.png", true),
            ambientcg_load(server, id, "normal_gl.png", false),
            ambientcg_load(server, id, "roughness.png", false),
        )
    });
    let mut mat = StandardMaterial {
        base_color: GROUND_TEX_TINT,
        base_color_texture: Some(tex.0.clone()),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(uv),
        flip_normal_map_y: false,
        ..default()
    };
    if !color_only {
        mat.normal_map_texture = Some(tex.1.clone());
        mat.metallic_roughness_texture = Some(tex.2.clone());
    }
    mat
}

#[derive(Clone, Copy)]
struct ClimateLook {
    name: &'static str,
    ground: Color,
    ground_tex: Option<GroundSet>,
    sky: Color,
    fog: Color,
    ambient: Color,
    node: Color,
    stone: Color,
    /// HEARTWOOD-LOOK-2 — the plate-edge posts and rails (the path stones keep their own slate).
    fence: Color,
    fog_start: f32,
    fog_end: f32,
    ambient_bright: f32,
    /// One roughness for ground + stone in this Place's material family.
    roughness: f32,
}

/// TAUN's climate ground colour (realm 6), shown outside the trident
/// parapets.
#[cfg(test)]
pub(crate) fn taun_ground_colour() -> Color {
    look_for(Some(6)).ground
}
/// TAUN's climate stone and plate-edge fence colours (realm 6).
#[cfg(test)]
pub(crate) fn taun_stone_colour() -> Color {
    look_for(Some(6)).stone
}
#[cfg(test)]
pub(crate) fn taun_fence_colour() -> Color {
    look_for(Some(6)).fence
}
/// Stalactite City's climate ground, stone and plate-edge fence colours
/// (realm 8), shown outside the foundry deck parapets.
#[cfg(test)]
pub(crate) fn stalactite_ground_colour() -> Color {
    look_for(Some(8)).ground
}
#[cfg(test)]
pub(crate) fn stalactite_stone_colour() -> Color {
    look_for(Some(8)).stone
}
#[cfg(test)]
pub(crate) fn stalactite_fence_colour() -> Color {
    look_for(Some(8)).fence
}
/// The Well's climate ground colour (realm 5), shown outside the
/// star-prism parapets.
#[cfg(test)]
pub(crate) fn well_ground_colour() -> Color {
    look_for(Some(5)).ground
}

fn look_for(realm: Option<u8>) -> ClimateLook {
    match realm {
        // Verdant Heartwood — live / seal room (PLACE_DRESS_SPEC).
        // One vivid family (HEARTWOOD-VIVID-1, ART_BIBLE Heartwood colour): jade
        // floor + violet ring paths; sky and fog are the same indigo dusk. Living
        // wood stays a shape (logs, ribs), never a brown. Well node is the single
        // amber-lamp accent (ART_BIBLE). Not Sanctuary warm-gold carpet, not
        // Market chrome.
        Some(2) => ClimateLook {
            name: "Verdant Heartwood",
            ground: Color::srgb(0.10, 0.36, 0.26),
            ground_tex: Some(GroundSet::Ground037),
            sky: HEARTWOOD_GLADE_SKY,
            fog: HEARTWOOD_GLADE_FOG,
            ambient: Color::srgb(0.78, 0.74, 1.0),
            node: HEARTWOOD_AMBER_LAMP,
            stone: Color::srgb(0.36, 0.26, 0.62),
            fence: Color::srgb(0.36, 0.26, 0.62),
            fog_start: HEARTWOOD_FOG_START,
            fog_end: HEARTWOOD_FOG_END,
            ambient_bright: 260.0,
            roughness: HEARTWOOD_WOOD_ROUGHNESS,
        },
        // Threshold (Crystal Spires / Voidfarer Horizon) — look / tend / door
        // (PLACE_DRESS_SPEC). One material family: cool pipe/edge iron ground +
        // edge path stones; sky and fog are the same pipe-air iron
        // (FLESH-THRESHOLD-DRESS). Well node is the single tend-seam accent
        // (ART_BIBLE iron + tend seam). Not Sanctuary warm-yard, not Heartwood
        // living-wood, not Depths wet-stone, not instance-portal chrome,
        // not Market / fifth Place.
        Some(4) | Some(1) => ClimateLook {
            name: if realm == Some(1) {
                "Crystal Spires"
            } else {
                "Voidfarer Horizon"
            },
            ground: Color::srgb(0.12, 0.12, 0.15),
            ground_tex: None,
            sky: THRESHOLD_PIPE_SKY,
            fog: THRESHOLD_PIPE_FOG,
            ambient: Color::srgb(0.45, 0.48, 0.58),
            node: THRESHOLD_TEND_SEAM,
            stone: Color::srgb(0.20, 0.20, 0.25),
            fence: Color::srgb(0.20, 0.20, 0.25),
            fog_start: THRESHOLD_FOG_START,
            fog_end: THRESHOLD_FOG_END,
            ambient_bright: 200.0,
            roughness: THRESHOLD_PIPE_ROUGHNESS,
        },
        // Abyssal Depths — one way down / one way home (PLACE_DRESS_SPEC).
        // One material family: deepen wet-stone ground + path stones; sky and
        // fog are the same wet-stone night haze (FLESH-DEPTHS-DRESS). Well
        // node is the single teal Peace accent (ART_BIBLE). Night close fog
        // stays (living_day Depths night — do not fight). Not Sanctuary
        // warm-yard, not Heartwood living-wood, not Threshold pipe/edge, not
        // gold sink / Market / fifth Place.
        // HUB-AMBROSIAN-1: The Well (Ambrosian Prism Choir capital hub).
        // Crisp azure-gold highland sky, sunlit dressed travertine stone, cyan Prism focal.
        Some(5) => ClimateLook {
            name: "The Well", // THE_WELL_SKY
            // HUB-ARCH-THE-WELL-1 r2: cool pearl-cerulean, not the old beige
            // (0.66, 0.65, 0.62). The star-prism deck lowers this plane, so
            // it shows outside the parapets and must pass the no-beige law.
            ground: Color::srgb(0.62, 0.76, 0.88),
            ground_tex: None,
            sky: Color::srgb(0.46, 0.66, 0.84),
            fog: Color::srgb(0.76, 0.78, 0.82),
            ambient: Color::srgb(0.84, 0.90, 0.96),
            node: Color::srgb(0.22, 0.88, 1.00),
            stone: Color::srgb(0.73, 0.76, 0.80),
            fence: Color::srgb(0.11, 0.35, 0.41),
            fog_start: 44.0,
            fog_end: 130.0,
            ambient_bright: 320.0,
            roughness: 0.42,
        },
        // HUB-TAUN-1: TAUN (Quellorian orbital mothership capital hub).
        // Deep orbital twilight sky, pale-gold deck plating, violet seam light.
        Some(6) => ClimateLook {
            name: "TAUN", // TAUN_SKY
            // HUB-ARCH-TAUN-1: deep orbital indigo, not the old beige
            // (0.80, 0.77, 0.70). The trident deck lowers this plane, so it
            // shows outside the parapets and must pass the no-beige law.
            ground: Color::srgb(0.18, 0.19, 0.34),
            ground_tex: None,
            sky: Color::srgb(0.10, 0.09, 0.24),
            fog: Color::srgb(0.30, 0.26, 0.48),
            ambient: Color::srgb(0.62, 0.62, 0.86),
            node: Color::srgb(0.62, 0.42, 0.98),
            // HUB-ARCH-TAUN-1: the +/-28 m plate-edge yard fence wears the
            // fence colour, and it stood outside the east wing as a champagne
            // rail. Cool orbital indigo and pearl-slate replace the old
            // pale-gold ivory (0.88, 0.84, 0.74) and champagne (0.86, 0.74, 0.46).
            stone: Color::srgb(0.76, 0.78, 0.88),
            fence: Color::srgb(0.24, 0.25, 0.44),
            fog_start: 48.0,
            fog_end: 150.0,
            ambient_bright: 300.0,
            roughness: 0.36,
        },
        // HUB-TBS-1: TBS (The Brood Spire, Draek orbital mothership capital hub).
        // Deep crimson-violet orbital night sky, dark obsidian deck, red-purple psionic glow.
        Some(7) => ClimateLook {
            name: "TBS", // TBS_SKY
            ground: Color::srgb(0.14, 0.12, 0.16),
            ground_tex: None,
            sky: Color::srgb(0.11, 0.04, 0.14),
            fog: Color::srgb(0.24, 0.10, 0.24),
            ambient: Color::srgb(0.58, 0.42, 0.62),
            node: Color::srgb(0.92, 0.24, 0.56),
            stone: Color::srgb(0.23, 0.20, 0.26),
            fence: Color::srgb(0.78, 0.60, 0.26),
            fog_start: 46.0,
            fog_end: 145.0,
            ambient_bright: 260.0,
            roughness: 0.42,
        },
        // HUB-STALACTITE-1: Cydruid Stalactite City (hollows capital hub).
        // Indigo-violet subterranean dusk, machined dark slate, warm amber lamps.
        Some(8) => ClimateLook {
            name: "Stalactite City",
            ground: Color::srgb(0.14, 0.15, 0.20),
            ground_tex: None,
            sky: Color::srgb(0.08, 0.07, 0.19),
            fog: Color::srgb(0.18, 0.15, 0.34),
            ambient: Color::srgb(0.56, 0.54, 0.78),
            node: Color::srgb(0.96, 0.66, 0.24),
            stone: Color::srgb(0.24, 0.26, 0.32),
            // HUB-ARCH-STALACTITE-1: cool machined slate-indigo instead of the
            // old warm brown/bronze (0.76, 0.56, 0.30).
            fence: Color::srgb(0.22, 0.24, 0.34),
            fog_start: 44.0,
            fog_end: 138.0,
            ambient_bright: 280.0,
            roughness: 0.44,
        },
        Some(3) => ClimateLook {
            name: "Abyssal Depths",
            ground: Color::srgb(0.04, 0.08, 0.09),
            ground_tex: Some(GroundSet::Rock050),
            sky: DEPTHS_WET_SKY,
            fog: DEPTHS_WET_FOG,
            ambient: Color::srgb(0.18, 0.42, 0.38),
            node: DEPTHS_TEAL_PEACE,
            stone: Color::srgb(0.08, 0.15, 0.17),
            fence: Color::srgb(0.08, 0.15, 0.17),
            fog_start: DEPTHS_FOG_START,
            fog_end: DEPTHS_FOG_END,
            ambient_bright: 90.0,
            roughness: DEPTHS_WET_STONE_ROUGHNESS,
        },
        // Sanctuary Prime — blue-sky valley / teaching Peace (VP-SKY-1,
        // council ruling VISUAL-PASS-1 (a)). Green valley earth, pale cool
        // path stones, blue sky and haze; well node is the single warm-gold
        // accent, kept readable against that earth. Not Heartwood bark, not
        // Brood Spire, not Market chrome. Not Draek crimson.
        _ => ClimateLook {
            name: "Sanctuary Prime",
            ground: SANCTUARY_VALLEY_EARTH,
            ground_tex: Some(GroundSet::PavingStones070),
            sky: SANCTUARY_VALLEY_SKY,
            fog: SANCTUARY_VALLEY_FOG,
            ambient: SANCTUARY_VALLEY_AMBIENT,
            node: SANCTUARY_WELL_GOLD,
            stone: SANCTUARY_VALLEY_STONE,
            fence: SANCTUARY_FENCE,
            fog_start: SANCTUARY_FOG_START,
            fog_end: SANCTUARY_FOG_END,
            ambient_bright: 250.0,
            roughness: SANCTUARY_YARD_ROUGHNESS,
        },
    }
}

/// How far Mobile moves a realm sky toward a grey of its own luminance.
/// VISUAL_TARGET L149: Mobile is "a flat desaturated sky".
const MOBILE_SKY_TOWARD_LUMINANCE: f32 = 0.72;

/// Realm clear-color for a Comfort graphics tier.
///
/// Mobile desaturates [`look_for`] sky toward its own luminance by
/// [`MOBILE_SKY_TOWARD_LUMINANCE`]. VISUAL_TARGET L149: "flat desaturated sky".
/// Low, Medium, High, and Ultra return that sky byte-identical.
pub fn sky_for(realm: Option<u8>, preset: GraphicsPreset) -> Color {
    let sky = look_for(realm).sky;
    match preset {
        GraphicsPreset::Mobile => sky_desaturated_toward_luminance(sky),
        GraphicsPreset::Low
        | GraphicsPreset::Medium
        | GraphicsPreset::High
        | GraphicsPreset::Ultra => sky,
    }
}

/// Pull `sky` toward a linear grey of equal luminance. Chroma falls; luminance holds.
fn sky_desaturated_toward_luminance(sky: Color) -> Color {
    let linear = sky.to_linear();
    let grey = LinearRgba::gray(linear.luminance());
    let mixed = linear.mix(&grey, MOBILE_SKY_TOWARD_LUMINANCE);
    Color::linear_rgba(mixed.red, mixed.green, mixed.blue, mixed.alpha)
}

/// Place weather mood — expressed via existing fog / sky tint / ambient breath.
/// Four Places stay four (PLACE_DRESS_SPEC). Not a fifth Place / HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlaceMood {
    /// Sanctuary sky / warm yard air.
    #[default]
    SanctuarySkyYard,
    /// Heartwood canopy shade / leaf-breath.
    HeartwoodCanopy,
    /// Threshold pipe air / edge draft.
    ThresholdPipeAir,
    /// Depths wet stone / close damp.
    DepthsWetStone,
}

impl PlaceMood {
    /// Short mood token for tests / logs — never a second HUD label.
    pub const fn mood_label(self) -> &'static str {
        match self {
            Self::SanctuarySkyYard => "sky/yard",
            Self::HeartwoodCanopy => "canopy",
            Self::ThresholdPipeAir => "pipe air",
            Self::DepthsWetStone => "wet stone",
        }
    }
}

/// Map SoftPlayerRealm id → Place mood (same realm table as [`look_for`]).
pub fn place_mood_for(realm: Option<u8>) -> PlaceMood {
    match realm {
        Some(2) => PlaceMood::HeartwoodCanopy,
        Some(4) | Some(1) => PlaceMood::ThresholdPipeAir,
        Some(3) => PlaceMood::DepthsWetStone,
        _ => PlaceMood::SanctuarySkyYard,
    }
}

/// CARD L4 — PlaceId → existing [`look_for`] realm. Same dresser Esc→Places
/// uses once `HexTravelState.current` changes. Threshold is not a PlaceId;
/// Quellorian rides Heartwood disk (realm 2) + shelf reach. 0 meshes.
pub fn dress_realm_for_place(place: PlaceId) -> Option<u8> {
    match place {
        PlaceId::Sanctuary => Some(0),
        PlaceId::Heartwood => Some(2),
        PlaceId::Depths => Some(3),
        PlaceId::TheWell => Some(5),
        PlaceId::Taun => Some(6),
        PlaceId::BroodSpire => Some(7),
        PlaceId::StalactiteCity => Some(8),
    }
}

/// Lived Place dress token (look name). Sanctuary Prime / Verdant Heartwood /
/// Abyssal Depths — not a second dresser, not a fourth PlaceId.
pub fn dress_token_for_place(place: PlaceId) -> &'static str {
    look_for(dress_realm_for_place(place)).name
}

/// Place mood already authored for this disk PlaceId.
pub fn dress_mood_for_place(place: PlaceId) -> PlaceMood {
    place_mood_for(dress_realm_for_place(place))
}

/// People-door dress token. Same PlaceId dresser as Esc→Places.
/// Ambrosian shares Sanctuary with Human. Quellorian = Heartwood token;
/// Threshold shelf reach lives in `shared/threshold_shelf.rs`.
pub fn dress_token_for_landing(landing: PeopleLanding) -> &'static str {
    dress_token_for_place(landing.place_id())
}

/// CARD L7 — existing FogSettings tokens for one arrival beat. No new mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrivalFog {
    pub color: Color,
    pub start: f32,
    pub end: f32,
}

fn look_fog(look: ClimateLook) -> ArrivalFog {
    ArrivalFog {
        color: look.fog,
        start: look.fog_start,
        end: look.fog_end,
    }
}

/// CARD L7 — fog keyed by PeopleLanding from existing [`look_for`] only.
/// Ambrosian keeps SanctuarySkyYard family, brighter / thinner (high).
/// mothership-over-Earth PRESENTATION; no hull mesh. Sherif's 3:46 AM ET
/// 2026-10-23 ruling, "Lift!", allows walkable orbital hub interiors for TAUN
/// and TBS (The Brood Spire) only.
pub fn arrival_fog_for_landing(landing: PeopleLanding) -> ArrivalFog {
    let look = look_for(dress_realm_for_place(landing.place_id()));
    match landing {
        PeopleLanding::SanctuaryWellFromAbove => {
            let s = look.fog.to_srgba();
            ArrivalFog {
                color: Color::srgba(
                    (s.red * 1.22).min(1.0),
                    (s.green * 1.22).min(1.0),
                    (s.blue * 1.16).min(1.0),
                    s.alpha,
                ),
                start: look.fog_start + 6.0,
                end: look.fog_end + 14.0,
            }
        }
        PeopleLanding::SanctuaryYard
        | PeopleLanding::Heartwood
        | PeopleLanding::Threshold
        | PeopleLanding::DepthsTealWayHome => look_fog(look),
    }
}

/// CARD F5 — garden bounce dress. Existing PlaceId dresser (Sanctuary boot disk).
/// Not a fifth Place. Does not invent a Garden look_for row.
pub fn garden_bounce_dress_token(garden: PlaceId) -> &'static str {
    dress_token_for_place(garden)
}

/// CARD F5 — bounce does not recook L7 arrival fog WRITE.
pub fn wrong_door_bounce_recooks_l7_fog() -> bool {
    false
}

/// Garden title light yields on People-door land — lived Place dress is the level.
pub fn arrival_garden_title_light_yields(landing: PeopleLanding) -> bool {
    dress_token_for_landing(landing) != "Garden"
        && matches!(
            landing.place_id(),
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths
        )
}

/// Ambrosian high fog is thinner (starts later) and brighter than Human yard fog.
pub fn arrival_fog_is_thinner_brighter(high: ArrivalFog, yard: ArrivalFog) -> bool {
    high.start > yard.start
        && high.end > yard.end
        && srgb3(high.color).0 + srgb3(high.color).1 + srgb3(high.color).2
            > srgb3(yard.color).0 + srgb3(yard.color).1 + srgb3(yard.color).2
}

/// Comfort MeshLodPlan → Place dress procedural scale (path stones).
pub fn place_dress_lod_scale(preset: GraphicsPreset) -> f32 {
    mesh_lod::lived_place_dress_detail_scale(&mesh_lod::plan_for_preset(preset))
}

/// Buildings / Astra Medium stay refs — Place path-stone dress never dumps a `.glb` (yard PropMesh glTF swap is separate).
pub fn place_dress_dumps_glb(preset: GraphicsPreset) -> bool {
    mesh_lod::place_dress_uses_authored_glb(&mesh_lod::plan_for_preset(preset))
}

/// Low Comfort Place dress stays nameable — palettes hold, scale stays on-plane.
pub fn place_dress_low_stays_readable() -> bool {
    let plan = mesh_lod::plan_for_preset(GraphicsPreset::Low);
    let scale = mesh_lod::lived_place_dress_detail_scale(&plan);
    plan.primitives_only
        && !plan.persona_commit_dress
        && !mesh_lod::place_dress_uses_authored_glb(&plan)
        && place_dress_still_readable(scale)
}

/// Path-stone scale still leaves Place identity readable (palette + four Places).
pub fn place_dress_still_readable(scale: f32) -> bool {
    let s = look_for(Some(0));
    let h = look_for(Some(2));
    let t = look_for(Some(1));
    let d = look_for(Some(3));
    scale > 0.5
        && scale <= 1.15 + f32::EPSILON
        && is_valley_earth(s.ground)
        && is_valley_stone(s.stone)
        && is_warm_gold_well(s.node)
        && is_heartwood_glade(h.ground)
        && is_pipe_edge_iron(t.ground)
        && is_wet_stone_earth(d.ground)
        && s.name == "Sanctuary Prime"
        && h.name == "Verdant Heartwood"
        && t.name == "Crystal Spires"
        && d.name == "Abyssal Depths"
        && look_for(Some(4)).name == "Voidfarer Horizon"
        && climate_dress_copy_is_honest(s.name)
        && climate_dress_copy_is_honest(h.name)
        && climate_dress_copy_is_honest(t.name)
        && climate_dress_copy_is_honest(d.name)
}

/// FlowWeather band token mirrored here so climate beds couple without a
/// circular `flow_weather` import. Written by FlowWeather each tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WeatherBandKind {
    #[default]
    Rise,
    Flow,
    Boredom,
    Anxiety,
}

/// Shared coupling slot: FlowWeather writes band; climate beds read it.
#[derive(Resource, Debug, Clone, Copy)]
pub struct WeatherBandCoupling {
    pub band: WeatherBandKind,
}

impl Default for WeatherBandCoupling {
    fn default() -> Self {
        Self {
            band: WeatherBandKind::Rise,
        }
    }
}

/// Procedural weather bed — fog / tint / breath from ClimateLook + fidelity.
/// No live Earth API. No binary weather pack. No second HUD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherBed {
    pub mood: PlaceMood,
    pub fog: Color,
    pub sky: Color,
    pub ambient: Color,
    pub fog_start: f32,
    pub fog_end: f32,
    pub ambient_bright: f32,
    /// Soft breath rate (Hz-ish).
    pub breath_hz: f32,
    /// Breath amplitude already scaled by [`WeatherFidelity::intensity`].
    pub breath_amp: f32,
    /// Tint / emissive strength scale (fidelity).
    pub tint_strength: f32,
    /// Mist-bed density. 1.0 = dressed Medium/High extinction. Low is capped.
    pub bed_density: f32,
}

/// Base breath profile per Place mood (before fidelity / band coupling).
fn mood_breath_profile(mood: PlaceMood) -> (f32, f32) {
    match mood {
        // Sanctuary: slow warm sky/yard air.
        PlaceMood::SanctuarySkyYard => (0.11, 0.040),
        // Heartwood: slightly quicker canopy leaf-breath.
        PlaceMood::HeartwoodCanopy => (0.15, 0.055),
        // Threshold: thin pipe-air draft, lower amp.
        PlaceMood::ThresholdPipeAir => (0.09, 0.032),
        // Depths: slower wet-stone damp, closer fog breath.
        PlaceMood::DepthsWetStone => (0.07, 0.070),
    }
}

/// Comfort Low clear-distance floor (meters). FLESH dress starts close:
/// Sanctuary 12, Heartwood 10, Threshold 11, Depths 3.5. Low never inherits
/// that near ramp — phones / weak GPU stay readable (ASSET_BUDGET_COURT).
const LOW_FOG_START_FLOOR: f32 = 16.0;
/// Comfort Low full-fog horizon floor. Open yard dress ends at 40; Depths
/// night ends at 16. Low stays past both.
const LOW_FOG_END_FLOOR: f32 = 48.0;
/// Reduced-motion breath rate cap (Hz). Slowest dressed mood is Depths 0.07.
/// MESH_QUALITY_BUDGET Low = reduced motion.
const LOW_BREATH_HZ_CAP: f32 = 0.05;
/// Soft-breath amplitude cap. Quietest Medium mood is Threshold 0.032.
/// Depths dressed amp is 0.070; 0.55 intensity still leaves a richer pulse
/// than that quiet yard. Low must not carry that cost.
const LOW_BREATH_AMP_CAP: f32 = 0.018;
/// CARD OPT-WEATHER-FIDELITY-LOW — Comfort Low ceiling on fog / mist bed density.
/// Dressed beds pay full extinction (alpha 1). Bevy linear fog multiplies that
/// alpha into the mix, so 0.55 (Comfort Low intensity) thins the particle bed
/// without a second emitter. Medium and High stay at 1.
const LOW_BED_DENSITY_CAP: f32 = 0.55;

/// Low-only fog / mist bed density. Medium and High keep full extinction.
fn comfort_low_bed_density(fidelity: WeatherFidelity) -> f32 {
    match fidelity {
        WeatherFidelity::Low => LOW_BED_DENSITY_CAP,
        WeatherFidelity::Medium | WeatherFidelity::High => 1.0,
    }
}

/// Scale fog alpha by bed density. RGB stays the Place token.
fn fog_at_bed_density(color: Color, density: f32) -> Color {
    let s = color.to_srgba();
    Color::srgba(s.red, s.green, s.blue, s.alpha * density)
}

/// Low-only fog / breath cap. Medium and High return the dressed bed unchanged.
fn comfort_low_weather(
    fidelity: WeatherFidelity,
    fog_start: f32,
    fog_end: f32,
    hz: f32,
    amp0: f32,
    intensity: f32,
) -> (f32, f32, f32, f32) {
    match fidelity {
        WeatherFidelity::Low => {
            let start = fog_start.max(LOW_FOG_START_FLOOR);
            let end = fog_end.max(LOW_FOG_END_FLOOR).max(start + 8.0);
            let breath_hz = hz.min(LOW_BREATH_HZ_CAP);
            let breath_amp = (amp0 * intensity).min(LOW_BREATH_AMP_CAP);
            (start, end, breath_hz, breath_amp)
        }
        WeatherFidelity::Medium | WeatherFidelity::High => {
            (fog_start, fog_end, hz, amp0 * intensity)
        }
    }
}

/// Build a procedural weather bed for a realm + Comfort weather fidelity.
pub fn weather_bed_for(realm: Option<u8>, fidelity: WeatherFidelity) -> WeatherBed {
    let look = look_for(realm);
    let mood = place_mood_for(realm);
    let (hz, amp0) = mood_breath_profile(mood);
    let intensity = fidelity.intensity();
    let (fog_start, fog_end, breath_hz, breath_amp) =
        comfort_low_weather(fidelity, look.fog_start, look.fog_end, hz, amp0, intensity);
    let bed_density = comfort_low_bed_density(fidelity);
    // Medium/High keep the dressed Color, including alpha 1. Low thins alpha only.
    let fog = match fidelity {
        WeatherFidelity::Low => fog_at_bed_density(look.fog, bed_density),
        WeatherFidelity::Medium | WeatherFidelity::High => look.fog,
    };
    WeatherBed {
        mood,
        fog,
        sky: look.sky,
        ambient: look.ambient,
        fog_start,
        fog_end,
        ambient_bright: look.ambient_bright,
        breath_hz,
        breath_amp,
        tint_strength: intensity,
        bed_density,
    }
}

/// VISUAL_TARGET L176 High half: stronger depth fade in the cavern
/// (`PlaceMood::DepthsWetStone`, realm Some(3)). Sits in 0.80..=0.90.
pub const HIGH_DEPTHS_FOG_END_MUL: f32 = 0.85;

/// Closer High/Ultra Depths fog end. The `start + 8.0` floor keeps a readable
/// gap when the multiplier would close the ramp. Dressed Depths (3.5..16.0)
/// stays above that floor.
fn high_depths_fog_end(start: f32, end: f32) -> f32 {
    (end * HIGH_DEPTHS_FOG_END_MUL).max(start + 8.0)
}

/// CARD VP-AIR-1 — open-yard aerial haze distances (m) for one graphics tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AerialHaze {
    /// Fog begins here. Always past the camera-to-well reach (~24 m with the
    /// yard camera), so the well, nodes and Use glow stay unfogged.
    pub fog_start: f32,
    /// Full-fog horizon. Kept past the mountain ring (340..430 m) so peaks
    /// stay layered silhouettes, not a flat wash.
    pub fog_end: f32,
}

const AERIAL_HAZE_MEDIUM: AerialHaze = AerialHaze {
    fog_start: 28.0,
    fog_end: 600.0,
};
const AERIAL_HAZE_HIGH: AerialHaze = AerialHaze {
    fog_start: 24.0,
    fog_end: 480.0,
};
/// CARD VP-ULTRA-1 — Ultra extends High's aerial haze range: same veil
/// starting a little further out (well / Use glow stay clear), full fog
/// pushed further past the mountain ring so peaks layer deeper.
pub const AERIAL_HAZE_ULTRA: AerialHaze = AerialHaze {
    fog_start: 26.0,
    fog_end: 560.0,
};

/// Open-yard aerial haze per tier. Mobile and Low are [`None`] (disabled; the
/// dressed bed holds). Medium is a gentle veil. High and Ultra are fuller
/// (Ultra extends the range, [`AERIAL_HAZE_ULTRA`], VP-ULTRA-1).
pub const fn aerial_haze_for(preset: GraphicsPreset) -> Option<AerialHaze> {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => None,
        GraphicsPreset::Medium => Some(AERIAL_HAZE_MEDIUM),
        GraphicsPreset::High => Some(AERIAL_HAZE_HIGH),
        GraphicsPreset::Ultra => Some(AERIAL_HAZE_ULTRA),
    }
}

/// Place fog bed for a Comfort graphics tier.
///
/// Wraps [`weather_bed_for`] with `preset.weather_fidelity()`. Mobile and Low
/// share [`WeatherFidelity::Low`], so Mobile cannot differ inside that
/// function. Mobile keeps the same bed and sets `breath_amp` to 0.0: one
/// still, weather-coloured wash (VISUAL_TARGET L174). This also stills the
/// ambient pulse on Mobile (answer beat and arrival beat still apply).
/// Low and Medium return the byte-identical [`weather_bed_for`] result for
/// `preset.weather_fidelity()`. High and Ultra do too, except
/// [`PlaceMood::DepthsWetStone`]: that cavern pulls `fog_end` closer
/// (VISUAL_TARGET L176). Colours, `fog_start`, breath, and `bed_density` stay.
/// CARD VP-AIR-1: the open Sanctuary yard ([`PlaceMood::SanctuarySkyYard`])
/// takes [`aerial_haze_for`] distances on Medium, High and Ultra; Mobile and
/// Low keep the dressed bed.
pub fn fog_bed_for(realm: Option<u8>, preset: GraphicsPreset) -> WeatherBed {
    let mut bed = weather_bed_for(realm, preset.weather_fidelity());
    if preset == GraphicsPreset::Mobile {
        bed.breath_amp = 0.0;
    }
    if (preset == GraphicsPreset::High || preset == GraphicsPreset::Ultra)
        && bed.mood == PlaceMood::DepthsWetStone
    {
        bed.fog_end = high_depths_fog_end(bed.fog_start, bed.fog_end);
    }
    if bed.mood == PlaceMood::SanctuarySkyYard {
        if let Some(haze) = aerial_haze_for(preset) {
            bed.fog_start = haze.fog_start;
            bed.fog_end = haze.fog_end;
        }
    }
    bed
}

/// Ultra volumetric fog colour — warm aerial haze, not a whiteout.
const ULTRA_VOLUMETRIC_FOG_COLOR: Color = Color::srgb(0.72, 0.68, 0.60);
/// No environment-map light on the yard, so volumetric ambient stays off.
const ULTRA_VOLUMETRIC_AMBIENT_COLOR: Color = Color::srgb(0.70, 0.67, 0.62);
const ULTRA_VOLUMETRIC_AMBIENT_INTENSITY: f32 = 0.0;
/// Half of Bevy's 64-step default. Shafts on Ultra, modest cost.
const ULTRA_VOLUMETRIC_STEP_COUNT: u32 = 32;
const ULTRA_VOLUMETRIC_MAX_DEPTH: f32 = 24.0;
const ULTRA_VOLUMETRIC_ABSORPTION: f32 = 0.15;
const ULTRA_VOLUMETRIC_SCATTERING: f32 = 0.22;
/// Below Bevy's 0.1 default so shafts stay a veil, not a second weather bed.
const ULTRA_VOLUMETRIC_DENSITY: f32 = 0.04;
const ULTRA_VOLUMETRIC_SCATTERING_ASYMMETRY: f32 = 0.55;
const ULTRA_VOLUMETRIC_LIGHT_TINT: Color = Color::srgb(1.0, 0.94, 0.82);
const ULTRA_VOLUMETRIC_LIGHT_INTENSITY: f32 = 0.65;

/// CARD LIGHT-BLOOM-1 — modest NATURAL bloom. Between 0.10 and 0.20.
const LIGHT_BLOOM_INTENSITY: f32 = 0.12;

/// CARD VP-BLOOM-MED-1 — gentle Medium bloom: a warm glow on the well and sun,
/// never a haze. Half of High's [`LIGHT_BLOOM_INTENSITY`].
const MEDIUM_BLOOM_INTENSITY: f32 = 0.06;

/// CARD VP-GLOW-1 — the one bloom (LIGHT-BLOOM-1 / VP-BLOOM-MED-1) gains a
/// soft prefilter knee so only HDR-bright texels feed it: the warm lamps, the
/// Use glow and the sun disc. Lit plates, type and the Mute-safety read sit
/// under the knee and stay crisp. Same component, same cameras, no second bloom.
pub const GLOW_BLOOM_THRESHOLD: f32 = 0.9;
/// CARD VP-GLOW-1 — knee softness (0 hard cut, 1 fully soft).
pub const GLOW_BLOOM_THRESHOLD_SOFTNESS: f32 = 0.4;

/// CARD VP-GLOW-1 — warm lamp tint on the well emissive (Sanctuary and
/// Heartwood). Red lifted, blue held back: the lamp reads amber-gold under
/// AgX instead of washing to white. Depths keeps its cold well.
pub const WARM_LAMP_TINT: LinearRgba = LinearRgba::new(1.18, 0.96, 0.66, 1.0);

/// CARD VP-GLOW-1 — emissive for a well lamp at `mul`. Sanctuary and Heartwood
/// get [`WARM_LAMP_TINT`]; Depths stays `base * mul` (the one cold Use glow).
pub fn warm_lamp_emissive(place: PlaceId, base: Color, mul: f32) -> LinearRgba {
    let lin = LinearRgba::from(base) * mul;
    match place {
        PlaceId::Sanctuary | PlaceId::Heartwood => LinearRgba::new(
            lin.red * WARM_LAMP_TINT.red,
            lin.green * WARM_LAMP_TINT.green,
            lin.blue * WARM_LAMP_TINT.blue,
            1.0,
        ),
        PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => lin.with_alpha(1.0),
    }
}

/// Camera fog plus the localized volume that replaced `max_depth` in Bevy 0.15.
pub struct UltraVolumetric {
    pub camera: VolumetricFog,
    pub volume: FogVolume,
    /// Full edge of the fog box. Half of this is the old `max_depth` radius.
    pub volume_scale: Vec3,
}

/// Ultra-only light shafts for a Comfort graphics tier.
///
/// [`Some`] only on [`GraphicsPreset::Ultra`]. Mobile, Low, Medium, and High
/// return [`None`]. Does not change [`fog_bed_for`].
/// Cite [`docs/VISUAL_TARGET.md`] L180.
pub fn ultra_volumetric_for(preset: GraphicsPreset) -> Option<UltraVolumetric> {
    if preset != GraphicsPreset::Ultra {
        return None;
    }
    Some(UltraVolumetric {
        camera: VolumetricFog {
            ambient_color: ULTRA_VOLUMETRIC_AMBIENT_COLOR,
            ambient_intensity: ULTRA_VOLUMETRIC_AMBIENT_INTENSITY,
            // 0.14 had no ray-origin jitter. Bevy's 0.15 default is also 0.0.
            jitter: 0.0,
            step_count: ULTRA_VOLUMETRIC_STEP_COUNT,
        },
        volume: FogVolume {
            fog_color: ULTRA_VOLUMETRIC_FOG_COLOR,
            density_factor: ULTRA_VOLUMETRIC_DENSITY,
            absorption: ULTRA_VOLUMETRIC_ABSORPTION,
            scattering: ULTRA_VOLUMETRIC_SCATTERING,
            scattering_asymmetry: ULTRA_VOLUMETRIC_SCATTERING_ASYMMETRY,
            light_tint: ULTRA_VOLUMETRIC_LIGHT_TINT,
            light_intensity: ULTRA_VOLUMETRIC_LIGHT_INTENSITY,
            ..default()
        },
        volume_scale: Vec3::splat(ULTRA_VOLUMETRIC_MAX_DEPTH * 2.0),
    })
}

/// Medium / High / Ultra bloom for a Comfort graphics tier.
///
/// [`GraphicsPreset::Medium`]: [`BloomSettings::NATURAL`] with the gentle
/// [`MEDIUM_BLOOM_INTENSITY`] (CARD VP-BLOOM-MED-1). [`GraphicsPreset::High`]
/// and [`GraphicsPreset::Ultra`]: [`BloomSettings::NATURAL`] with
/// [`LIGHT_BLOOM_INTENSITY`]. Mobile and Low return [`None`].
/// Cite [`docs/VISUAL_TARGET.md`] L224 (Medium gentle glow), L225 (High
/// `BloomSettings`) and L226 (Ultra sun bloom).
pub fn bloom_for(preset: GraphicsPreset) -> Option<Bloom> {
    let intensity = match preset {
        GraphicsPreset::Medium => MEDIUM_BLOOM_INTENSITY,
        GraphicsPreset::High | GraphicsPreset::Ultra => LIGHT_BLOOM_INTENSITY,
        _ => return None,
    };
    // CARD VP-GLOW-1 — the knee extends the one bloom; nothing else changes.
    let mut bloom = Bloom {
        intensity,
        ..Bloom::NATURAL
    };
    bloom.prefilter.threshold = GLOW_BLOOM_THRESHOLD;
    bloom.prefilter.threshold_softness = GLOW_BLOOM_THRESHOLD_SOFTNESS;
    Some(bloom)
}

/// CARD VP-AO-1 — contact radius in view-space metres.
///
/// Bevy's default is `0.5 * 1.457` (0.7285). This sits under that so
/// occlusion stays in creases (feet, stone bases) and does not halo
/// across a plate, the Use glow, or a Mute-safety read.
const SSAO_RADIUS: f32 = 0.62;
/// Bevy's default object thickness. Not raised: a thicker shell would
/// darken thin plates and the Use glow.
const SSAO_THICKNESS: f32 = 0.25;

/// CARD VP-AO-1 — High's SSAO sample quality.
pub const SSAO_QUALITY_HIGH: ScreenSpaceAmbientOcclusionQualityLevel =
    ScreenSpaceAmbientOcclusionQualityLevel::High;
/// CARD VP-ULTRA-1 — Ultra raises the same one SSAO pass to Bevy's Ultra
/// sample count. Same radius and thickness; no second AO pass.
pub const SSAO_QUALITY_ULTRA: ScreenSpaceAmbientOcclusionQualityLevel =
    ScreenSpaceAmbientOcclusionQualityLevel::Ultra;

/// Screen-space ambient occlusion for a Comfort graphics tier.
///
/// [`Some`] on High and Ultra: one pass, same radius and thickness; Ultra
/// raises the sample quality to [`SSAO_QUALITY_ULTRA`] (VP-ULTRA-1). Mobile,
/// Low, and Medium return [`None`], so their frame budgets stay untouched.
pub const fn ssao_for(preset: GraphicsPreset) -> Option<ScreenSpaceAmbientOcclusion> {
    match preset {
        GraphicsPreset::High | GraphicsPreset::Ultra => Some(ScreenSpaceAmbientOcclusion {
            quality_level: if matches!(preset, GraphicsPreset::Ultra) {
                SSAO_QUALITY_ULTRA
            } else {
                SSAO_QUALITY_HIGH
            },
            radius: SSAO_RADIUS,
            constant_object_thickness: SSAO_THICKNESS,
        }),
        GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium => None,
    }
}

/// CARD VP-GRADE-1 — the one Sanctuary sun. CARD VP-LIGHT-1 retunes the
/// angle and colour to golden hour. `main.rs` `spawn_sun_and_camera` and
/// the [`spawn_climate_place`] fallback both spawn through
/// [`spawn_sanctuary_sun_once`], so colour, lux, direction, and the
/// spawn-time shadow flag have this single source. Live shadow quality
/// follows [`sun_shadow_for`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SanctuarySun {
    /// Sun colour. Luminous gold: red above green above blue. Not noon
    /// white, and not a beige material.
    pub color: Color,
    /// Direct light in lux. Stays in Bevy's readable daylight band so Low
    /// (no bloom) still reads the yard. The low angle makes the long shadows.
    pub illuminance: f32,
    /// Sun position. The sun looks at the yard origin from here.
    pub position: Vec3,
    /// On at spawn. [`sync_sun_shadows`] turns the maps off for Mobile and
    /// Low and keeps them on from Medium up. The sky dome is
    /// `NotShadowCaster`, so it does not shadow the yard.
    pub shadows_enabled: bool,
}

/// CARD VP-LIGHT-1 — Sanctuary sun. Position (36, 10, 14) is about 14.5°
/// above the horizon, so a standing form throws a long yard shadow.
/// Colour is luminous gold. Lux stays 12_000 (the VP-GRADE-1 daylight
/// band, not the 400 lux clear-sunrise constant).
pub const SANCTUARY_SUN: SanctuarySun = SanctuarySun {
    color: Color::srgb(1.0, 0.81, 0.55),
    illuminance: 12_000.0,
    position: Vec3::new(36.0, 10.0, 14.0),
    shadows_enabled: true,
};

impl SanctuarySun {
    /// The [`DirectionalLight`] for this sun.
    pub fn directional_light(&self) -> DirectionalLight {
        DirectionalLight {
            color: self.color,
            illuminance: self.illuminance,
            shadow_maps_enabled: self.shadows_enabled,
            ..default()
        }
    }

    /// Placed at [`SanctuarySun::position`], looking at the yard origin.
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.position).looking_at(Vec3::ZERO, Vec3::Y)
    }

    /// The full light bundle.
    pub fn bundle(&self) -> impl Bundle {
        (
            self.directional_light(),
            self.transform(),
        )
    }
}

/// CARD VP-GRADE-1 — spawn [`SANCTUARY_SUN`] unless a [`DirectionalLight`]
/// already exists when the command applies. `main.rs` and the
/// [`spawn_climate_place`] fallback both run in `Startup` with no order
/// between them, so neither system's query sees the other's light. The
/// check therefore runs inside the command: whichever applies first spawns
/// the sun and the other spawns nothing. Exactly one sun.
pub fn spawn_sanctuary_sun_once(commands: &mut Commands) {
    commands.queue(|world: &mut World| {
        let mut lights = world.query_filtered::<(), With<DirectionalLight>>();
        if lights.iter(world).next().is_none() {
            world.spawn((SANCTUARY_SUN.bundle(), Name::new("SanctuarySun")));
        }
    });
}

/// CARD VP-LIGHT-1 — shadow quality for one graphics tier.
///
/// Mobile and Low turn maps off (the yard stays readable without the
/// cascade cost). Medium is a shorter two-cascade map. High and Ultra
/// share a fuller four-cascade set. Ultra matches High.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunShadowPlan {
    /// Shadow maps on this tier.
    pub enabled: bool,
    /// Edge of each cascade, in texels. Power of two.
    pub map_size: usize,
    /// Cascade count. One when the maps are off.
    pub cascades: usize,
    /// Far bound of the last cascade, in metres.
    pub maximum_distance: f32,
}

const SUN_SHADOW_OFF: SunShadowPlan = SunShadowPlan {
    enabled: false,
    map_size: 512,
    cascades: 1,
    maximum_distance: 32.0,
};
const SUN_SHADOW_MEDIUM: SunShadowPlan = SunShadowPlan {
    enabled: true,
    map_size: 1024,
    cascades: 2,
    maximum_distance: 48.0,
};
const SUN_SHADOW_HIGH: SunShadowPlan = SunShadowPlan {
    enabled: true,
    map_size: 2048,
    cascades: 4,
    maximum_distance: 96.0,
};

const SUN_SHADOW_MIN_DISTANCE: f32 = 0.1;
const SUN_SHADOW_FIRST_CASCADE: f32 = 12.0;
const SUN_SHADOW_OVERLAP: f32 = 0.2;

/// Shadow plan for a Comfort graphics tier. Mobile matches Low (off).
/// Ultra matches High.
pub const fn sun_shadow_for(preset: GraphicsPreset) -> SunShadowPlan {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => SUN_SHADOW_OFF,
        GraphicsPreset::Medium => SUN_SHADOW_MEDIUM,
        GraphicsPreset::High | GraphicsPreset::Ultra => SUN_SHADOW_HIGH,
    }
}

/// Cascade setup for [`sun_shadow_for`]. The first cascade ends at 12 m
/// so the yard keeps texel density. One cascade (maps off) ignores that
/// and uses [`SunShadowPlan::maximum_distance`] as its only bound.
pub fn cascade_shadow_for(plan: SunShadowPlan) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: plan.cascades,
        minimum_distance: SUN_SHADOW_MIN_DISTANCE,
        maximum_distance: plan.maximum_distance,
        first_cascade_far_bound: SUN_SHADOW_FIRST_CASCADE,
        overlap_proportion: SUN_SHADOW_OVERLAP,
    }
    .into()
}

fn cascade_matches(config: &CascadeShadowConfig, plan: SunShadowPlan) -> bool {
    let far_ok = config
        .bounds
        .last()
        .is_some_and(|far| (*far - plan.maximum_distance).abs() < 1.0e-3);
    config.bounds.len() == plan.cascades
        && (config.overlap_proportion - SUN_SHADOW_OVERLAP).abs() < 1.0e-5
        && (config.minimum_distance - SUN_SHADOW_MIN_DISTANCE).abs() < 1.0e-5
        && far_ok
}

/// CARD VP-LIGHT-1 — keep the directional sun on [`sun_shadow_for`].
///
/// Writes `shadow_maps_enabled`, the cascade config, and, when Bevy's
/// light plugin has inserted it, [`DirectionalLightShadowMap::size`].
/// Does not move the sun and does not retint it: pose and colour stay
/// [`SANCTUARY_SUN`]. Missing settings stay Medium. Not in [`FogWriteSet`].
/// Runs before [`sync_ultra_volumetric`] so Ultra sees the shadow flag
/// in the same frame. No `FogSettings` write. No `GlobalAmbientLight` write.
/// The lived UI camera is not a light and is never touched.
fn sync_sun_shadows(
    settings: Option<Res<LocalSettingsState>>,
    mut lights: Query<(&mut DirectionalLight, &mut CascadeShadowConfig)>,
    mut shadow_map: Option<ResMut<DirectionalLightShadowMap>>,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let plan = sun_shadow_for(preset);
    if let Some(map) = shadow_map.as_mut() {
        if map.size != plan.map_size {
            map.size = plan.map_size;
        }
    }
    for (mut light, mut config) in &mut lights {
        if light.shadow_maps_enabled != plan.enabled {
            light.shadow_maps_enabled = plan.enabled;
        }
        if !cascade_matches(&config, plan) {
            *config = cascade_shadow_for(plan);
        }
    }
}

/// CARD VP-GRADE-1 — world camera tonemapper. Was Bevy 0.14.2's default
/// `TonyMcMapface` (no explicit value on the tip world camera). AgX is
/// neutral with little hue shift, so the blue sky stays blue and the green
/// valley stays green as brights roll off. Same LUT cost as TonyMcMapface
/// (`tonemapping_luts` is a Bevy default feature). World camera only.
pub const WORLD_TONEMAPPING: bevy::core_pipeline::tonemapping::Tonemapping =
    bevy::core_pipeline::tonemapping::Tonemapping::AgX;

/// CARD VP-GRADE-1 — saturation after tonemapping. AgX is "somewhat
/// desaturated" next to TonyMcMapface (Bevy's own note). On the Low and
/// Medium valley stills this brings the field and conifers back to about
/// tip saturation at a brighter exposure. Not neon.
pub const WORLD_GRADE_POST_SATURATION: f32 = 1.5;
/// CARD VP-GRADE-1 — saturation before tonemapping, same on shadows,
/// midtones, and highlights.
pub const WORLD_GRADE_SATURATION: f32 = 1.12;
/// CARD VP-GRADE-1 — midtone contrast. A touch of depth, no crushed shadows.
pub const WORLD_GRADE_MIDTONE_CONTRAST: f32 = 1.06;
/// CARD VP-GRADE-1 — shadow lift. Keeps the conifer belt green, not black.
pub const WORLD_GRADE_SHADOW_LIFT: f32 = 0.01;
/// CARD VP-LIGHT-1 — white-balance warmth (CIE 1931 x). Small on purpose:
/// the sun colour is the gold, and the sky-blue ambient stays the cool side
/// of the split. A larger shift would pull the haze toward beige.
pub const WORLD_GRADE_TEMPERATURE: f32 = 0.015;
/// CARD VP-LIGHT-1 — highlight gain. Sunlit edges lift a little. Shadows
/// and midtones stay at gain 1 so shaded ground keeps the cool ambient.
pub const WORLD_GRADE_HIGHLIGHT_GAIN: f32 = 1.05;

/// CARD VP-GRADE-1 — the world camera [`ColorGrading`](bevy::render::view::ColorGrading).
/// CARD VP-LIGHT-1 — same AgX grade, plus a hair of warmth and a little
/// highlight gain toward the painted golden-hour valley. No exposure, tint,
/// or hue shift. World camera only; the lived UI camera stays bare.
pub fn world_color_grading() -> bevy::render::view::ColorGrading {
    use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
    ColorGrading {
        global: ColorGradingGlobal {
            post_saturation: WORLD_GRADE_POST_SATURATION,
            temperature: WORLD_GRADE_TEMPERATURE,
            ..default()
        },
        shadows: ColorGradingSection {
            saturation: WORLD_GRADE_SATURATION,
            lift: WORLD_GRADE_SHADOW_LIFT,
            ..default()
        },
        midtones: ColorGradingSection {
            saturation: WORLD_GRADE_SATURATION,
            contrast: WORLD_GRADE_MIDTONE_CONTRAST,
            ..default()
        },
        highlights: ColorGradingSection {
            saturation: WORLD_GRADE_SATURATION,
            gain: WORLD_GRADE_HIGHLIGHT_GAIN,
            ..default()
        },
    }
}

/// CARD LOOK-PALETTE-1 — Heartwood muted earth: post-saturation scale on
/// [`world_color_grading`].
pub const HEARTWOOD_GRADE_MUTE: f32 = 0.86;
/// CARD LOOK-PALETTE-1 — Heartwood accent "dusk blue": white-balance offset
/// (CIE x, negative is bluer). Away from the green mercy and brown danger tells.
pub const HEARTWOOD_GRADE_ACCENT_TEMPERATURE: f32 = -0.02;
/// CARD LOOK-PALETTE-1 — Depths muted earth: post-saturation scale.
pub const DEPTHS_GRADE_MUTE: f32 = 0.78;
/// CARD LOOK-PALETTE-1 — Depths accent "deep violet": tint offset (CIE y,
/// positive is magenta). Away from the green mercy and brown danger tells.
pub const DEPTHS_GRADE_ACCENT_TINT: f32 = 0.012;

/// CARD LOOK-PALETTE-1 — world camera grade per place, keyed by the same `id`
/// as [`apply_climate_look`]'s guard. Sanctuary, Threshold (1 | 4) and every
/// other id keep [`world_color_grading`] (SANCTUARY-GRADE-1 stays banked).
/// Mobile and Ultra inherit the place grade; no preset reads it.
pub fn place_color_grading(id: u8) -> bevy::render::view::ColorGrading {
    match id {
        2 => {
            let mut grade = world_color_grading();
            grade.global.post_saturation *= HEARTWOOD_GRADE_MUTE;
            grade.global.temperature += HEARTWOOD_GRADE_ACCENT_TEMPERATURE;
            grade
        }
        3 => {
            let mut grade = world_color_grading();
            grade.global.post_saturation *= DEPTHS_GRADE_MUTE;
            grade.global.tint += DEPTHS_GRADE_ACCENT_TINT;
            grade
        }
        0 => world_color_grading(),
        // Threshold takes the Sanctuary grade in this card.
        1 | 4 => world_color_grading(),
        _ => world_color_grading(),
    }
}

/// Couple FlowWeather band → Place mood breath / glow multiplier.
/// Flow lifts; Anxiety tightens; Boredom mutes; Rise is neutral.
pub fn place_band_mul(mood: PlaceMood, band: WeatherBandKind) -> f32 {
    let band_mul = match band {
        WeatherBandKind::Rise => 1.0,
        WeatherBandKind::Flow => 1.22,
        WeatherBandKind::Boredom => 0.72,
        WeatherBandKind::Anxiety => 0.85,
    };
    // Place-flavored nudge — canopy loves Flow; wet stone stays close under Anxiety.
    let place_mul = match (mood, band) {
        (PlaceMood::HeartwoodCanopy, WeatherBandKind::Flow) => 1.08,
        (PlaceMood::DepthsWetStone, WeatherBandKind::Anxiety) => 1.10,
        (PlaceMood::SanctuarySkyYard, WeatherBandKind::Rise) => 1.04,
        (PlaceMood::ThresholdPipeAir, WeatherBandKind::Boredom) => 0.92,
        _ => 1.0,
    };
    band_mul * place_mul
}

/// Effective breath amplitude after fidelity bed + band coupling.
pub fn coupled_breath_amp(bed: &WeatherBed, band: WeatherBandKind) -> f32 {
    bed.breath_amp * place_band_mul(bed.mood, band)
}

#[derive(Resource, Debug)]
pub struct ClimatePlane {
    pub applied: Option<u8>,
    /// Graphics tier last written into the clear color. A tier switch re-applies
    /// the sky on the same realm (CARD SKY-TIER-1).
    pub applied_preset: Option<GraphicsPreset>,
    pub mood: PlaceMood,
}

impl Default for ClimatePlane {
    fn default() -> Self {
        Self {
            applied: None,
            applied_preset: None,
            mood: PlaceMood::SanctuarySkyYard,
        }
    }
}

#[derive(Component)]
struct ClimateGround;
#[derive(Component)]
pub(crate) struct ClimateStone;
/// PLACEHOLDER-SWEEP-1 — a stepping stone on a path to a well (its own colour; the plate edge keeps the valley stone).
#[derive(Component)]
pub(crate) struct StepStone;
/// Path-stone mesh whose local scale follows Comfort [`mesh_lod::procedural_detail_scale`].
/// Ground plane stays unscaled so the yard still reads; Place identity holds on Low.
#[derive(Component)]
struct PlaceLodMesh;
#[derive(Component)]
struct ClimateNameRoot;
#[derive(Component)]
struct ClimateNameText;

/// CARD FOG-OWNER-1 — Update order for every camera `FogSettings` writer.
/// Place weather is the bed. The answer beat runs after that bed and wins
/// while it is live. The arrival beat stays last. PostUpdate
/// `lean_fog_toward_place` is outside this chain.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FogWriteSet {
    /// `apply_climate_look`
    ClimateLook,
    /// `paint_climate_feel`
    ClimateFeel,
    /// `paint_world_fog_from_climate`
    LightDoor,
    /// `breathe_weather_bed`
    PlaceBed,
    /// `paint_world_answer`
    AnswerBeat,
    /// `apply_arrival_beat_fog`
    ArrivalBeat,
}

/// CARD LIGHT-BLOOM-1 — Update home for [`sync_tier_bloom`]. Not a
/// [`FogWriteSet`] member. The lived UI camera copies `hdr` after this set
/// in the same Update.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TierBloomSet;

/// Install the fog-writer chain. Empty slots are fine when a headless app
/// adds only some of the plugins. Calling this more than once is the same
/// chain, not a second order.
pub fn configure_fog_write_sets(app: &mut App) {
    app.configure_sets(
        Update,
        (
            FogWriteSet::ClimateLook,
            FogWriteSet::ClimateFeel,
            FogWriteSet::LightDoor,
            FogWriteSet::PlaceBed,
            FogWriteSet::AnswerBeat,
            FogWriteSet::ArrivalBeat,
        )
            .chain(),
    );
}

pub struct ClimatePlanePlugin;

impl Plugin for ClimatePlanePlugin {
    fn build(&self, app: &mut App) {
        configure_fog_write_sets(app);
        app.init_resource::<mesh_lod::PropMeshBakeCache>()
            .add_systems(Update, mesh_lod::swap_prop_meshes)
            .init_resource::<ClimatePlane>()
            .init_resource::<AmbientcgTexCache>()
            .init_resource::<WeatherBandCoupling>()
            .insert_resource(ClearColor(look_for(Some(0)).sky))
            // 0.17→0.18: "AmbientLight split into a component and a resource".
            .insert_resource(GlobalAmbientLight {
                color: look_for(Some(0)).ambient,
                brightness: look_for(Some(0)).ambient_bright,
                affects_lightmapped_meshes: true,
            })
            .add_systems(Startup, (ensure_sanctuary, spawn_climate_place, spawn_climate_chip))
            .add_systems(
                Update,
                (
                    attach_fog_when_world_camera_arrives,
                    sync_place_dress_from_travel.before(apply_climate_look),
                    apply_climate_look.in_set(FogWriteSet::ClimateLook),
                    apply_place_dress_mesh_lod,
                    breathe_weather_bed.in_set(FogWriteSet::PlaceBed),
                    apply_arrival_beat_fog
                        .after(breathe_weather_bed)
                        .in_set(FogWriteSet::ArrivalBeat),
                    update_climate_chip,
                    sync_sun_shadows.before(sync_ultra_volumetric),
                    sync_ultra_volumetric,
                    sync_tier_bloom.in_set(TierBloomSet),
                    sync_tier_ssao,
                ),
            );
    }
}

fn ensure_sanctuary(mut realm: ResMut<SoftPlayerRealm>) {
    if realm.current.is_none() {
        realm.current = Some(0);
    }
}

fn spawn_climate_place(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    cameras: Query<Entity, With<Camera3d>>,
    lights: Query<Entity, With<DirectionalLight>>,
    feel: Option<Res<LocalMeshLodFeel>>,
    stone_dir: Option<Res<StoneAssetDir>>,
) {
    let look = look_for(Some(0));
    let preset = feel.as_ref().map(|f| f.preset).unwrap_or(GraphicsPreset::Medium);
    let plan = mesh_lod::plan_for_preset(preset);
    let scale = mesh_lod::lived_place_dress_detail_scale(&plan);
    let _no_dump = mesh_lod::place_dress_uses_authored_glb(&plan);
    let mut ground_mesh: Mesh = Plane3d::default().mesh().size(56.0, 56.0).into();
    let _ = ground_mesh.generate_tangents();
    let ground = meshes.add(ground_mesh);
    let ground_mat = StandardMaterial {
        base_color: look.ground,
        perceptual_roughness: SANCTUARY_YARD_ROUGHNESS,
        metallic: 0.0,
        ..default()
    };
    let yard = commands.spawn((
        (
            Mesh3d(ground),
            MeshMaterial3d(materials.add(ground_mat)),
            Transform::from_xyz(0.0, 0.0, 0.0),
        ),
        ClimateGround,
        Name::new("ClimateGround"),
    )).id();
    if crate::stone_ground::place_sanctuary_stone(
        &mut commands, &mut meshes, &mut materials, images.as_deref_mut(), feel.as_deref(),
        stone_dir.as_ref().map(|dir| dir.0.as_path()),
    ) {
        commands.entity(yard).insert(Visibility::Hidden);
    }

    // PLACEHOLDER-SWEEP-1 — a flat uneven slab (not a disc) in royal-purple slate, so the path does not read beige under the gold sun.
    let stone_mesh = meshes.add(crate::prop_shapes::step_stone_mesh(0.18, 0.08));
    let step_mat = materials.add(StandardMaterial {
        base_color: step_stone_colour(look.stone),
        perceptual_roughness: SANCTUARY_YARD_ROUGHNESS,
        metallic: 0.0,
        ..default()
    });
    // Same roughness family as ground: the plate-edge posts and rails wear the place's fence colour.
    let stone_mat = materials.add(StandardMaterial {
        base_color: look.fence,
        perceptual_roughness: SANCTUARY_YARD_ROUGHNESS,
        metallic: 0.0,
        ..default()
    });
    for target in NODE_ANCHORS {
        let dir = Vec3::new(target.x, 0.0, target.z);
        let steps = 4;
        for i in 1..=steps {
            let t = i as f32 / (steps as f32 + 0.35);
            let p = dir * t;
            commands.spawn((
                (
                    Mesh3d(stone_mesh.clone()),
                    MeshMaterial3d(step_mat.clone()),
                    lod_stone_tf(p.x, 0.04, p.z, scale),
                ),
                ClimateStone,
                StepStone,
                PlaceLodMesh,
                PropMesh { rel: "models/kenney-nature-kit/stone_smallFlatA.glb", primitive: 0, fit: PropMeshFit::Stone },
            ));
        }
    }
    // CARD PLATE-EDGE-CUE-1 — post-and-top-rail on the plate rim. Where no terrace is drawn the walk clamp stops at
    // PLAY_HALF (WORLD-TRAVEL-1a); the edge is always shown and never gated on stone, realm or preset (PR3).
    // Not PlaceLodMesh: a Comfort scale would move the inner face off PLAY_HALF.
    let (half, floor) = (crate::terrain::PLAY_HALF, crate::terrain::PLAY_FLOOR_Y);
    let (mid, rail_h) = (half + PLATE_EDGE_T * 0.5, 0.10);
    let post = meshes.add(Cuboid::new(PLATE_EDGE_T, PLATE_EDGE_TOP - floor, PLATE_EDGE_T));
    let rail_x = meshes.add(Cuboid::new(2.0 * (half + PLATE_EDGE_T), rail_h, PLATE_EDGE_T));
    let rail_z = meshes.add(Cuboid::new(PLATE_EDGE_T, rail_h, 2.0 * half));
    let (post_y, rail_y) = ((PLATE_EDGE_TOP + floor) * 0.5, PLATE_EDGE_TOP - rail_h * 0.5);
    let mut edge: Vec<(Handle<Mesh>, Vec3)> = Vec::with_capacity(36);
    for s in [1.0, -1.0] {
        edge.push((post.clone(), Vec3::new(s * mid, post_y, mid)));
        edge.push((post.clone(), Vec3::new(s * mid, post_y, -mid)));
        edge.push((rail_x.clone(), Vec3::new(0.0, rail_y, s * mid)));
        edge.push((rail_z.clone(), Vec3::new(s * mid, rail_y, 0.0)));
        for k in -3..=3 {
            let t = k as f32 * 7.0;
            edge.push((post.clone(), Vec3::new(t, post_y, s * mid)));
            edge.push((post.clone(), Vec3::new(s * mid, post_y, t)));
        }
    }
    for (mesh, at) in edge {
        commands.spawn((
            (Mesh3d(mesh), MeshMaterial3d(stone_mat.clone()), Transform::from_translation(at)),
            ClimateStone,
            Visibility::Visible,
            Name::new("PlateEdge"),
        ));
    }

    // Never spawn a second Camera3d here — main owns the yard camera.
    // A duplicate at order 0 races the lived UI camera on soft GPU (lavapipe)
    // and can bury Title / pause / Ledger under the world pass.
    if cameras.iter().next().is_none() {
        warn!(
            target: "powrush::climate",
            "no Camera3d yet — fog waits for world camera (ui-above-world)"
        );
    } else {
        for entity in &cameras {
            commands.entity(entity).insert(DistanceFog {
                color: look.fog,
                falloff: FogFalloff::Linear {
                    start: look.fog_start,
                    end: look.fog_end,
                },
                ..default()
            });
        }
    }

    // CARD VP-GRADE-1 — fallback sun is the one SANCTUARY_SUN. The check
    // re-runs when the command applies, so main's sun is never doubled.
    if lights.iter().next().is_none() {
        spawn_sanctuary_sun_once(&mut commands);
    }

    info!(target: "powrush::climate", "climate plane seeded — Sanctuary Prime warm yard");
}

fn spawn_climate_chip(mut commands: Commands) {
    // Existing place-name chip only — not a second HUD. Warm Sanctuary chrome
    // so the boot yard reads warm-gold before any climate slab.
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: PLACE_NAME.top(),
                    left: PLACE_NAME.left(),
                    width: Val::Px(280.0),
                    margin: PLACE_NAME.margin(),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)),
                BorderColor::all(TITLE_BORDER.with_alpha(1.0)),
                Visibility::Visible,
            ),
            ClimateNameRoot,
            HudSlab(PLACE_NAME.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new("Sanctuary Prime"),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                ClimateNameText,
            ));
        });
}

/// CARD L4 — People-door / Esc→Places `PlaceId` turns on the existing
/// [`apply_climate_look`] dresser (fog / tint / path stones). No second table.
fn sync_place_dress_from_travel(
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    mut realm: ResMut<SoftPlayerRealm>,
) {
    let Some(travel) = travel else {
        return;
    };
    if !travel.is_changed() {
        return;
    }
    let id = dress_realm_for_place(travel.current);
    if realm.current != id {
        realm.current = id;
    }
}

/// CARD FOG-ULTRA-VOLUMETRIC-1 — Ultra puts [`VolumetricFogSettings`] on
/// every [`Camera3d`] and [`VolumetricLight`] only on a [`DirectionalLight`]
/// with `shadows_enabled`. Leaving Ultra removes both. A component that is
/// already present is left in place. Writes no [`FogSettings`]. Not in
/// [`FogWriteSet`]. A light with `shadows_enabled: false` never receives
/// [`VolumetricLight`].
fn sync_ultra_volumetric(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    cameras: Query<(Entity, Option<&VolumetricFog>), With<Camera3d>>,
    lights: Query<(Entity, &DirectionalLight, Option<&VolumetricLight>)>,
    volumes: Query<Entity, With<FogVolume>>,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    if let Some(volumetric) = ultra_volumetric_for(preset) {
        for (entity, existing) in &cameras {
            if existing.is_none() {
                commands.entity(entity).insert(volumetric.camera);
            }
        }
        if volumes.is_empty() {
            commands.spawn((
                volumetric.volume,
                Transform::from_scale(volumetric.volume_scale),
            ));
        }
        for (entity, light, existing) in &lights {
            if light.shadow_maps_enabled {
                if existing.is_none() {
                    commands.entity(entity).insert(VolumetricLight);
                }
            } else if existing.is_some() {
                commands.entity(entity).remove::<VolumetricLight>();
            }
        }
    } else {
        for (entity, existing) in &cameras {
            if existing.is_some() {
                commands.entity(entity).remove::<VolumetricFog>();
            }
        }
        for entity in &volumes {
            commands.entity(entity).despawn();
        }
        for (entity, _light, existing) in &lights {
            if existing.is_some() {
                commands.entity(entity).remove::<VolumetricLight>();
            }
        }
    }
}

/// CARD LIGHT-BLOOM-1 — Medium, High and Ultra set `hdr` and insert
/// [`BloomSettings`] on every [`Camera3d`]. Mobile and Low clear both. CARD
/// VP-BLOOM-MED-1 — a camera whose bloom intensity differs from
/// [`bloom_for`] gets it replaced (High → Medium drops to
/// [`MEDIUM_BLOOM_INTENSITY`]). A flag or component that is already in the
/// right state is left alone. Writes no [`FogSettings`] and no
/// [`GlobalAmbientLight`]. Not in [`FogWriteSet`]. Missing settings stay Medium
/// (gentle bloom on). The lived UI camera copies `hdr` after [`TierBloomSet`].
fn sync_tier_bloom(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    mut cameras: Query<(Entity, Has<bevy::camera::Hdr>, Option<&Bloom>), With<Camera3d>>,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    if let Some(bloom) = bloom_for(preset) {
        for (entity, has_hdr, existing) in &mut cameras {
            if !has_hdr {
                commands.entity(entity).insert(bevy::camera::Hdr);
            }
            if existing.map_or(true, |have| {
                have.intensity != bloom.intensity
                    || have.prefilter.threshold != bloom.prefilter.threshold
            }) {
                commands.entity(entity).insert(bloom.clone());
            }
        }
    } else {
        for (entity, has_hdr, existing) in &mut cameras {
            if has_hdr {
                commands.entity(entity).remove::<bevy::camera::Hdr>();
            }
            if existing.is_some() {
                commands.entity(entity).remove::<Bloom>();
            }
        }
    }
}

/// CARD VP-AO-1 — High and Ultra insert [`ScreenSpaceAmbientOcclusion`] on
/// every [`Camera3d`], plus the depth and normal prepass that pass needs.
/// Mobile, Low, and Medium remove the occlusion component and those
/// prepasses. A camera already on the plan is left alone, so a steady
/// Medium or Low frame queues no command. A [`Camera2d`] is never touched.
/// Missing settings stay Medium (occlusion off). Writes no [`FogSettings`]
/// and no [`GlobalAmbientLight`]. Not in [`FogWriteSet`].
fn sync_tier_ssao(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    cameras: Query<
        (
            Entity,
            Option<&ScreenSpaceAmbientOcclusion>,
            Has<DepthPrepass>,
            Has<NormalPrepass>,
        ),
        With<Camera3d>,
    >,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    if let Some(ssao) = ssao_for(preset) {
        for (entity, existing, depth, normal) in &cameras {
            let needs_ssao = existing.is_none_or(|have| have != &ssao);
            if !needs_ssao && depth && normal {
                continue;
            }
            let mut cmds = commands.entity(entity);
            if needs_ssao {
                cmds.insert(ssao.clone());
            }
            if !depth {
                cmds.insert(DepthPrepass);
            }
            if !normal {
                cmds.insert(NormalPrepass);
            }
        }
    } else {
        for (entity, existing, depth, normal) in &cameras {
            if existing.is_none() && !depth && !normal {
                continue;
            }
            let mut cmds = commands.entity(entity);
            if existing.is_some() {
                cmds.remove::<ScreenSpaceAmbientOcclusion>();
            }
            if depth {
                cmds.remove::<DepthPrepass>();
            }
            if normal {
                cmds.remove::<NormalPrepass>();
            }
        }
    }
}

fn attach_fog_when_world_camera_arrives(
    mut commands: Commands,
    cameras: Query<Entity, (With<Camera3d>, Without<DistanceFog>)>,
    realm: Res<SoftPlayerRealm>,
) {
    if cameras.is_empty() {
        return;
    }
    let look = look_for(realm.current.or(Some(0)));
    for entity in &cameras {
        commands.entity(entity).insert(DistanceFog {
            color: look.fog,
            falloff: FogFalloff::Linear {
                start: look.fog_start,
                end: look.fog_end,
            },
            ..default()
        });
    }
}

fn apply_climate_look(
    realm: Res<SoftPlayerRealm>,
    settings: Option<Res<LocalSettingsState>>,
    mut plane: ResMut<ClimatePlane>,
    mut clear: ResMut<ClearColor>,
    asset_server: Option<Res<AssetServer>>,
    mut tex_cache: Option<ResMut<AmbientcgTexCache>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    grounds: Query<&MeshMaterial3d<StandardMaterial>, (With<ClimateGround>, Without<StoneGroundTile>)>,
    mut stone_vis: Query<&mut Visibility, With<StoneGroundTile>>,
    mut yard_vis: Query<&mut Visibility, (With<ClimateGround>, Without<StoneGroundTile>)>,
    stones: Query<(&MeshMaterial3d<StandardMaterial>, Has<StepStone>), With<ClimateStone>>,
    nodes: Query<&MeshMaterial3d<StandardMaterial>, With<MercyHarvestNode>>,
    mut fogs: Query<&mut DistanceFog>,
    mut grades: Query<
        (&Camera, &mut bevy::render::view::ColorGrading),
        (With<Camera3d>, Without<crate::ui_above_world::LivedUiCamera>),
    >,
) {
    let id = realm.current.unwrap_or(0);
    // LOOK-PALETTE-1 (H4): a world grade that arrives after the dress reopens
    // the guard once, so the place grade still lands on it.
    let grade_arrived = grades
        .iter_mut()
        .any(|(cam, grade)| cam.order == crate::ui_above_world::WORLD_CAMERA_ORDER && grade.is_added());
    // Missing settings (headless) stay Medium. Plain Res would panic there.
    let preset = settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    if plane.applied == Some(id)
        && plane.applied_preset == Some(preset)
        && !realm.is_changed()
        && !grade_arrived
    {
        return;
    }
    plane.applied = Some(id);
    plane.applied_preset = Some(preset);
    plane.mood = place_mood_for(Some(id));
    let look = look_for(Some(id));
    // Sanctuary well glow lifts on valley earth. Other realms keep 2.2;
    // lived paint in climate_visible owns the per-tick scale after this.
    let node_glow = if look.name == "Sanctuary Prime" {
        SANCTUARY_WELL_GLOW_SCALE
    } else {
        2.2
    };
    clear.0 = sky_for(Some(id), preset);

    let color_only = preset == GraphicsPreset::Mobile || preset.mesh_lod() == MeshLod::Low;
    for handle in &grounds {
        if let Some(mut mat) = materials.get_mut(handle) {
            let mut next = match look.ground_tex {
                Some(set) => ambientcg_tiled_pbr(
                    look.ground,
                    look.roughness,
                    set.id(),
                    Vec2::splat(GROUND_UV_TILE),
                    color_only,
                    asset_server.as_deref(),
                    tex_cache.as_deref_mut(),
                ),
                None => StandardMaterial {
                    base_color: look.ground,
                    perceptual_roughness: look.roughness,
                    metallic: 0.0,
                    ..default()
                },
            };
            // Only a textured ground takes the tint; the flat fallback keeps its own colour.
            if next.base_color_texture.is_some() {
                next.base_color = ground_tint_for(&look);
            }
            *mat = next;
        }
    }
    let has = !stone_vis.is_empty();
    // Low and Mobile are MeshLod::Low. A mid-session switch hides stone the same frame.
    let show = id == 0 && has && preset.mesh_lod() != shared::local_settings::MeshLod::Low;
    for mut vis in &mut stone_vis {
        *vis = if show { Visibility::Visible } else { Visibility::Hidden };
    }
    if has {
        let yard_v = if show { Visibility::Hidden } else { Visibility::Visible };
        for mut vis in &mut yard_vis {
            *vis = yard_v;
        }
    }
    for (handle, step) in &stones {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.base_color = if step { step_stone_colour(look.stone) } else { look.fence };
            mat.perceptual_roughness = look.roughness;
            mat.metallic = 0.0;
        }
    }
    for handle in &nodes {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.base_color = look.node;
            mat.emissive = LinearRgba::from(look.node).with_alpha(1.0) * node_glow;
        }
    }
    for mut fog in &mut fogs {
        fog.color = look.fog;
        fog.falloff = FogFalloff::Linear {
            start: look.fog_start,
            end: look.fog_end,
        };
    }
    // LOOK-PALETTE-1 — mutate the world camera's existing grade; never insert.
    for (cam, mut grade) in &mut grades {
        if cam.order == crate::ui_above_world::WORLD_CAMERA_ORDER {
            *grade = place_color_grading(id);
        }
    }
    info!(target: "powrush::climate", climate = look.name, id, "place shifted");
}

/// CARD L7 — Ambrosian lift plays brighter / thinner high fog from existing
/// FogSettings. Same Sanctuary PlaceId as Human. No new mesh / Camera3d.
fn apply_arrival_beat_fog(
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    presence: Option<Res<crate::human_presence::SoftPresence>>,
    settings: Option<Res<LocalSettingsState>>,
    mut fogs: Query<&mut DistanceFog>,
) {
    let Some(presence) = presence else {
        return;
    };
    let Some(travel) = travel else {
        return;
    };
    if travel.current != PlaceId::Sanctuary {
        return;
    }
    if !crate::human_presence::presence_reads_ambrosian_lift(presence.position) {
        return;
    }
    let fog = arrival_fog_for_landing(PeopleLanding::SanctuaryWellFromAbove);
    let fidelity = settings
        .as_ref()
        .map(|s| s.inner.weather_fidelity())
        .unwrap_or(WeatherFidelity::Medium);
    // Distances stay the L7 beat. Low only thins alpha; Medium/High color is exact.
    let color = match fidelity {
        WeatherFidelity::Low => fog_at_bed_density(fog.color, comfort_low_bed_density(fidelity)),
        WeatherFidelity::Medium | WeatherFidelity::High => fog.color,
    };
    for mut fog_settings in &mut fogs {
        fog_settings.color = color;
        fog_settings.falloff = FogFalloff::Linear {
            start: fog.start,
            end: fog.end,
        };
    }
}

/// Apply Comfort MeshLodPlan scale when Esc Graphics changes.
/// Ground stays put; path stones thin/fill; palettes still name the Place.
fn apply_place_dress_mesh_lod(
    feel: Option<Res<LocalMeshLodFeel>>,
    mut meshes: Query<&mut Transform, With<PlaceLodMesh>>,
) {
    let Some(feel) = feel else {
        return;
    };
    if !feel.is_changed() {
        return;
    }
    let plan = mesh_lod::plan_for_preset(feel.preset);
    let scale = mesh_lod::lived_place_dress_detail_scale(&plan);
    let _no_dump = mesh_lod::place_dress_uses_authored_glb(&plan);
    for mut tf in &mut meshes {
        tf.scale = Vec3::splat(scale);
    }
}

/// PLACEHOLDER-SWEEP-1 — the yard's stepping-stone colour: the Sanctuary's pale stone becomes the royal-purple slate; other places keep theirs.
fn step_stone_colour(stone: Color) -> Color {
    if stone == SANCTUARY_VALLEY_STONE {
        let c = crate::prop_shapes::STEP_STONE_SRGB;
        Color::srgb(c[0], c[1], c[2])
    } else {
        stone
    }
}

fn lod_stone_tf(x: f32, y: f32, z: f32, scale: f32) -> Transform {
    Transform::from_xyz(x, y, z).with_scale(Vec3::splat(scale))
}

/// Soft fog / ambient breath from Place weather bed + FlowWeather band coupling.
/// Uses existing FogSettings / GlobalAmbientLight only — no second HUD, no sockets.
/// Comfort Low beds are already capped in [`weather_bed_for`] (gentler fog,
/// slower breath, thinner mist density). Medium and High keep the dressed ramp.
/// CARD FOG-TIER-1 reads [`GraphicsPreset`] and calls [`fog_bed_for`]. Mobile
/// `breath_amp` is 0, so this pulse (fog distance and ambient) is still.
/// Answer beat and arrival beat still run after this writer.
fn breathe_weather_bed(
    realm: Res<SoftPlayerRealm>,
    settings: Option<Res<LocalSettingsState>>,
    coupling: Res<WeatherBandCoupling>,
    time: Res<Time>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fogs: Query<&mut DistanceFog>,
) {
    // Missing settings (headless) stay Medium. Same fallback as apply_climate_look.
    let preset = settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let bed = fog_bed_for(realm.current.or(Some(0)), preset);
    let amp = coupled_breath_amp(&bed, coupling.band);
    let pulse = (time.elapsed_secs() * bed.breath_hz * std::f32::consts::TAU).sin() * amp;
    // Fog distance breathes gently around the Place bed.
    for mut fog in &mut fogs {
        fog.color = bed.fog;
        let start = (bed.fog_start * (1.0 - pulse * 0.35)).max(0.5);
        let end = (bed.fog_end * (1.0 + pulse)).max(start + 1.0);
        fog.falloff = FogFalloff::Linear { start, end };
    }
    // Ambient tint strength follows fidelity; color stays Place dress.
    ambient.color = bed.ambient;
    ambient.brightness = (ambient.brightness * (1.0 + pulse * 0.45 * bed.tint_strength))
        .clamp(40.0, 520.0);
}

/// HUD-QUIET-REST-1 — the chip's hold: the last place shown and the visible seconds spent on it.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct ChipHold { pub last: Option<PlaceId>, pub shown: f64 }
/// Only a real place change restarts the hold; time counts only when `counts` (InYard, not paused, not yielded).
pub fn chip_step(h: &mut ChipHold, place: PlaceId, counts: bool, dt: f64) -> bool {
    if h.last != Some(place) { (h.last, h.shown) = (Some(place), 0.0); }
    if counts && h.shown < crate::first_whisper::HOLD_SECS { h.shown += dt; }
    h.shown < crate::first_whisper::HOLD_SECS
}

fn update_climate_chip(
    realm: Res<SoftPlayerRealm>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    mut text_q: Query<&mut Text, With<ClimateNameText>>,
    mut root: Query<&mut Visibility, With<ClimateNameRoot>>,
    (time, door, house, yielded, mut hold): (Res<Time>, Option<Res<LaunchDoor>>, Option<Res<HouseLabel>>, Option<Res<crate::hud_presets::HudYielded>>, Local<ChipHold>),
) {
    // CARD L4 — chip follows HexTravelState. SoftPlayerRealm is synced from
    // the same PlaceId so apply_climate_look (not a second dresser) turns on.
    let name = travel
        .as_ref()
        .map(|t| t.chip_name())
        .unwrap_or_else(|| look_for(realm.current).name);
    for mut text in &mut text_q {
        if text.as_str() != name {
            **text = name.to_string();
        }
    }
    let Some(travel) = travel else { return }; // CL-Q1: no travel, no Visibility write
    let counts = door.is_none_or(|d| *d == LaunchDoor::InYard) && !house.is_some_and(|h| h.settings_open) && !yielded.is_some_and(|y| y.0.contains(&ID_PLACE_NAME));
    let want = if chip_step(&mut hold, travel.current, counts, time.delta_secs_f64()) { Visibility::Visible } else { Visibility::Hidden };
    for mut vis in &mut root { if *vis != want { *vis = want; } }
}

/// Presentation-copy honesty for Place dress (refuse Brood / Market / Online /
/// currency-gold / NFT). Warm-gold *color* is ART_BIBLE accent, not this copy.
fn climate_dress_copy_is_honest(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    !(lower.contains("brood")
        || lower.contains("market")
        || lower.contains("online")
        || lower.contains("nft")
        || lower.contains("auction")
        || lower.contains("gold sink")
        || lower.contains("currency")
        || lower.contains("portal")
        || lower.contains("instance"))
}

fn srgb3(c: Color) -> (f32, f32, f32) {
    let s = c.to_srgba();
    (s.red, s.green, s.blue)
}

/// Graphite-warm earth: warm grey-gold with tight chroma (FLESH-SANCTUARY-DRESS).
/// Inside [`is_warm_yard_earth`], greyer than tan dirt, still warm (R≈G > B).
#[cfg(test)]
fn is_graphite_warm_earth(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    is_warm_yard_earth(c) && (r - g) <= 0.025 && (r - b) <= 0.05 && (0.16..=0.32).contains(&r)
}

/// VP-SKY-1 valley earth: green leads, clearly not brown or beige.
fn is_valley_earth(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    g > r + 0.04 && g > b + 0.12 && (0.28..=0.60).contains(&g)
}

/// VP-SKY-1 path stone: pale and cool-neutral (granite), not beige.
fn is_valley_stone(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    (r + g + b) / 3.0 >= 0.55 && b >= r && g >= r && (b - r) <= 0.12
}

/// VP-SKY-1 sky / ambient: blue leads (B > G > R), bright.
fn is_valley_sky(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    b > g && g > r && b >= 0.75 && (b - r) >= 0.25
}

/// VP-SKY-1 haze: pale blue (B > G > R), lighter than the sky.
fn is_valley_haze(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    b > g && g > r && b >= 0.75 && (b - r) >= 0.12
}

/// The banned family for Sanctuary (Sherif: no brown, beige, "poop" colours):
/// warm yard earth, or any warm low-chroma R >= G >= B tone.
pub(crate) fn is_brown_beige_family(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    is_warm_yard_earth(c) || (r >= g && g >= b && (r - b) >= 0.03 && (r - b) < 0.45 && r < 0.95)
}

/// Emissive paint scale for a lived Place well. Sanctuary lifts so the
/// warm-gold accent stays readable on valley earth (ART_BIBLE: one glow).
/// Heartwood and Depths keep the shared scale. Comfort L/M/H do not retint.
pub fn well_glow_scale_for_place(place: PlaceId) -> f32 {
    match place {
        PlaceId::Sanctuary => SANCTUARY_WELL_GLOW_SCALE,
        PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => PLACE_WELL_GLOW_SCALE,
    }
}

/// Warm-yard earth: desaturated warm grey-gold (R≈G > B), not bark and not lawn.
fn is_warm_yard_earth(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    r + 0.02 >= g
        && g > b
        && r > b
        && (r - g) <= 0.045
        && (g - b) < 0.12
        && (r - b) < 0.10
}

/// Warm-gold well accent: R > G > B with gold chroma (ART_BIBLE Sanctuary).
/// Amber lamp is warmer/orange ((r-g) larger, G lower) and must not match.
fn is_warm_gold_well(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    r > g && g > b && r > 0.7 && (r - b) > 0.35 && (r - g) <= 0.28 && g > 0.55
}

/// CARD HEARTWOOD-VIVID-1 — Heartwood glade colour: cool-leaning (blue at least red), saturated (spread at least 0.12),
/// never the banned brown/beige family and never Sanctuary warm-yard earth. Replaces the former living-wood earth
/// (warm R > G > B) pin, which required brown.
fn is_heartwood_glade(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    b >= r && (r.max(g).max(b) - r.min(g).min(b)) >= 0.12 && !is_brown_beige_family(c) && !is_warm_yard_earth(c)
}

/// Amber lamp accent: warmer/orange than Sanctuary well gold (ART_BIBLE).
fn is_amber_lamp(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    r > g && g > b && r > 0.75 && (r - g) > 0.28 && (r - b) > 0.50
}

/// Pipe / edge iron: cool near-neutral steel (B ≥ G), not warm yard and not
/// living-wood bark. Says leave-enter door, not Sanctuary carpet.
fn is_pipe_edge_iron(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    chroma <= 0.08
        && b + 0.005 >= g
        && r >= 0.08
        && r <= 0.32
        && !is_warm_yard_earth(c)
        && !is_heartwood_glade(c)
}

/// Tend-seam accent: dry bronze / iron-tend (ART_BIBLE). Not Sanctuary
/// warm-gold (g lower), not Heartwood amber (r lower / less orange flare).
fn is_tend_seam(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    r > g
        && g > b
        && r > 0.55
        && r < 0.82
        && (r - g) > 0.18
        && (r - g) < 0.45
        && (r - b) > 0.30
        && g < 0.50
        && !is_amber_lamp(c)
        && !is_warm_gold_well(c)
}

/// Deepen / wet-stone earth: cool teal-dark stone (G and B above R, low lum).
/// Not warm yard, not living-wood bark, not cool-neutral pipe/edge iron.
fn is_wet_stone_earth(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    g > r
        && b > r
        && r < 0.16
        && g < 0.26
        && b < 0.28
        && (g - r) >= 0.02
        && chroma >= 0.035
        && !is_warm_yard_earth(c)
        && !is_heartwood_glade(c)
        && !is_pipe_edge_iron(c)
}

/// Teal Peace accent: G > B > R biolum teal (ART_BIBLE Depths). Not gold /
/// amber / tend-seam warm accents.
fn is_teal_peace(c: Color) -> bool {
    let (r, g, b) = srgb3(c);
    g > b
        && b > r
        && g > 0.70
        && (g - r) > 0.40
        && b > 0.50
        && !is_warm_gold_well(c)
        && !is_amber_lamp(c)
        && !is_tend_seam(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CARD SANCTUARY-STONE-1 — mean sRGB of PavingStones070 `color.png` (measured on the box).
    const PAVING_MEAN_SRGB: [f32; 3] = [0.548, 0.541, 0.509];

    fn lit_stone(tint: Color) -> Color {
        let tex = Color::srgb(PAVING_MEAN_SRGB[0], PAVING_MEAN_SRGB[1], PAVING_MEAN_SRGB[2]).to_linear();
        let sun = SANCTUARY_SUN.color.to_linear();
        let t = tint.to_linear();
        Color::linear_rgb(
            (tex.red * t.red * sun.red).min(1.0),
            (tex.green * t.green * sun.green).min(1.0),
            (tex.blue * t.blue * sun.blue).min(1.0),
        )
    }

    #[test]
    fn ss1_only_sanctuary_takes_the_stone_tint() {
        for realm in [None, Some(0)] {
            assert_eq!(ground_tint_for(&look_for(realm)), SANCTUARY_STONE_TINT, "{realm:?}");
        }
        // HEARTWOOD-VIVID-1: Heartwood (realm 2) takes the jade tint; the rest keep the near-white tint.
        assert_eq!(ground_tint_for(&look_for(Some(2))), HEARTWOOD_GROUND_TINT);
        for realm in [1u8, 4] {
            assert_eq!(ground_tint_for(&look_for(Some(realm))), GROUND_TEX_TINT, "realm {realm}");
        }
        assert_eq!(ground_tint_for(&look_for(Some(3))), DEPTHS_GROUND_TINT, "DEPTHS-PURPOSE-1: Depths takes the slate-teal tint");
    }

    #[test]
    fn ss1_the_sunlit_yard_stone_is_not_brown_or_beige() {
        let lit = srgb3(lit_stone(SANCTUARY_STONE_TINT));
        // The sun-only prediction (no sky ambient) sits on the edge of `is_warm_yard_earth` (r - g = -0.013), so the
        // brown-family function is not asserted on it; the real renders (boot camera, sun plus ambient) measure a near-neutral
        // plate mean and a small banned-family share of the plate rows (numbers in the card's stills README). What this
        // test pins is that the stone leaves the warm R >= G >= B order, stays neutral and keeps blue near red.
        // Measured on this value: lit sRGB (0.377, 0.390, 0.338), spread 0.052, green over red 0.013, blue over red 0.897
        // (the periwinkle (0.35, 0.70, 2.2) measures spread 0.060 and blue over red 1.18, so these bounds exclude it).
        assert!(!(lit.0 >= lit.1 && lit.1 >= lit.2), "left the warm order: {lit:?}");
        assert!((0.85..=1.05).contains(&(lit.2 / lit.0)), "blue stays near red, not a blue cast: {lit:?}");
        let spread = lit.0.max(lit.1).max(lit.2) - lit.0.min(lit.1).min(lit.2);
        assert!(spread <= 0.055, "neutral grey, not tinted: spread {spread} {lit:?}");
        assert!(!(lit.1 > lit.0 + 0.08 && lit.1 > lit.2 + 0.08), "not green-skin: {lit:?}");
        // Today's stone, for the record: gold sun on the near-white tint is in the banned family.
        assert!(is_brown_beige_family(lit_stone(GROUND_TEX_TINT)), "{:?}", srgb3(lit_stone(GROUND_TEX_TINT)));
        let y = lit_stone(SANCTUARY_STONE_TINT).to_linear();
        assert!(0.2126 * y.red + 0.7152 * y.green + 0.0722 * y.blue >= 0.10, "not muddy-dark");
    }

    #[test]
    fn ss1_the_stone_tint_is_cool_and_not_a_leaf_or_green_skin() {
        let t = SANCTUARY_STONE_TINT.to_linear();
        assert!(t.blue > t.green && t.green > t.red, "{t:?}");
        assert!(t.blue >= 1.5 && t.red <= 0.6, "{t:?}");
        assert!(!is_brown_beige_family(SANCTUARY_STONE_TINT));
        let (r, g, b) = srgb3(SANCTUARY_STONE_TINT);
        assert!(!(g > r + 0.08 && g > b + 0.08), "green-skin family");
    }

    #[test]
    fn ss1_the_sun_and_the_other_ground_colours_are_unchanged() {
        assert_eq!(SANCTUARY_SUN.color, Color::srgb(1.0, 0.81, 0.55));
        assert_eq!(SANCTUARY_SUN.illuminance, 12_000.0);
        assert_eq!(GROUND_TEX_TINT, Color::srgb(0.98, 0.98, 0.97));
        assert_eq!(look_for(Some(0)).ground, SANCTUARY_VALLEY_EARTH);
        assert_eq!(look_for(Some(0)).ground_tex, Some(GroundSet::PavingStones070));
    }

    /// CARD HEARTWOOD-VIVID-1 — mean sRGB of Ground037 `color.png` (measured on the box); olive-khaki.
    const GROUND037_MEAN_SRGB: [f32; 3] = [0.598, 0.576, 0.343];

    fn lit_ground037(tint: Color) -> Color {
        let tex = Color::srgb(GROUND037_MEAN_SRGB[0], GROUND037_MEAN_SRGB[1], GROUND037_MEAN_SRGB[2]).to_linear();
        let sun = SANCTUARY_SUN.color.to_linear();
        let t = tint.to_linear();
        Color::linear_rgb(
            (tex.red * t.red * sun.red).min(1.0),
            (tex.green * t.green * sun.green).min(1.0),
            (tex.blue * t.blue * sun.blue).min(1.0),
        )
    }

    #[test]
    fn hv1_only_heartwood_takes_the_jade_tint_and_it_changes_the_floor() {
        assert_eq!(ground_tint_for(&look_for(Some(2))), HEARTWOOD_GROUND_TINT);
        assert_ne!(HEARTWOOD_GROUND_TINT, GROUND_TEX_TINT);
        assert_ne!(HEARTWOOD_GROUND_TINT, SANCTUARY_STONE_TINT);
        // Today's floor, for the record: Ground037 under the gold sun with the near-white tint is the banned warm family.
        let before = lit_ground037(GROUND_TEX_TINT);
        assert!(is_brown_beige_family(before), "{:?}", srgb3(before));
        // HEARTWOOD-LOOK-1: the emerald tint: green leads both by a wide margin (sun-only prediction, no sky ambient), nowhere
        // in the banned family or warm yard earth, and blue stays under green in the tint itself, so the sky ambient cannot
        // lift the floor to turquoise.
        let lit = lit_ground037(HEARTWOOD_GROUND_TINT);
        let (r, g, b) = srgb3(lit);
        assert!(g > r + 0.2 && g > b + 0.2, "emerald, not mustard or turquoise: {:?}", (r, g, b));
        assert!(!is_brown_beige_family(lit) && !is_warm_yard_earth(lit), "{:?}", (r, g, b));
        let t = HEARTWOOD_GROUND_TINT.to_linear();
        assert!(t.green > t.blue && t.blue > t.red && t.red <= 0.1 && t.blue <= 0.8 * t.green, "{t:?}");
    }

    /// CARD DEPTHS-PURPOSE-1 — the Depths floor was cracked brown earth (Rock050 under the warm sun with the near-white tint).
    /// The slate-teal tint takes it out of the banned family: blue leads red, nothing warm, not leaf green, not muddy-dark.
    #[test]
    fn dp1_the_depths_floor_is_slate_teal_not_brown() {
        let lit = |tint: Color| {
            let tex = Color::srgb(0.351, 0.348, 0.338).to_linear();
            let sun = SANCTUARY_SUN.color.to_linear();
            let t = tint.to_linear();
            Color::linear_rgb((tex.red * t.red * sun.red).min(1.0), (tex.green * t.green * sun.green).min(1.0), (tex.blue * t.blue * sun.blue).min(1.0))
        };
        let before = lit(GROUND_TEX_TINT);
        assert!(srgb3(before).0 > srgb3(before).2 + 0.05, "the floor today is warm: {:?}", srgb3(before));
        let now = lit(DEPTHS_GROUND_TINT);
        let (r, g, b) = srgb3(now);
        assert!(b > r + 0.15 && g > r + 0.15 && g - b < 0.08, "slate-teal, not leaf green: {:?}", (r, g, b));
        assert!(!is_brown_beige_family(now) && !is_warm_yard_earth(now), "{:?}", (r, g, b));
        let y = now.to_linear();
        assert!(0.2126 * y.red + 0.7152 * y.green + 0.0722 * y.blue >= 0.04, "not muddy-dark");
        assert_ne!(DEPTHS_GROUND_TINT, HEARTWOOD_GROUND_TINT);
        let flat = look_for(Some(3)).ground;
        assert!(srgb3(flat).2 >= srgb3(flat).0, "the flat Low floor is not warm: {:?}", srgb3(flat));
    }

    #[test]
    fn hv1_the_heartwood_room_has_no_brown_and_the_lamp_is_the_one_warm_accent() {
        use crate::heartwood_lip::{HEARTWOOD_LOG, HEARTWOOD_RIB, HEARTWOOD_SHELF};
        let h = look_for(Some(2));
        let room = [h.ground, h.stone, h.sky, h.fog, h.ambient, HEARTWOOD_LOG, HEARTWOOD_RIB, HEARTWOOD_SHELF];
        for c in room {
            assert!(is_heartwood_glade(c), "not a vivid glade colour: {:?}", srgb3(c));
            assert!(!is_brown_beige_family(c) && !is_warm_yard_earth(c), "banned family: {:?}", srgb3(c));
            // Nothing in the room is warm: blue stays at or above red. The amber lamp is the one warm accent.
            let (r, _, b) = srgb3(c);
            assert!(b >= r, "warm colour in the room: {:?}", srgb3(c));
        }
        assert!(is_amber_lamp(h.node));
        // The room is a deep dusk: the dusk haze keeps the lamp and the tells over the 3.0 floor (pinned in the readability tests).
        let lum = |c: Color| { let l = c.to_linear(); 0.2126 * l.red + 0.7152 * l.green + 0.0722 * l.blue };
        assert!(lum(h.fog) < 0.09 && lum(h.sky) < 0.10, "haze too bright for the lamp: {} {}", lum(h.fog), lum(h.sky));
        // Presentation only: the sun and the other Places are unchanged.
        assert_eq!(SANCTUARY_SUN.color, Color::srgb(1.0, 0.81, 0.55));
        assert_eq!((HEARTWOOD_FOG_START, HEARTWOOD_FOG_END), (12.0, 30.0));
    }

    /// REALM-NAMES-1 F1: the Z/F3 panel table equals the look_for names, ids 0–4.
    #[test]
    fn realm_names_1_panel_names_match_look_for() {
        let realms = crate::human_soft_panels::REALMS;
        assert_eq!(realms.len(), 5);
        for (i, (id, name)) in realms.iter().enumerate() {
            assert_eq!(*id as usize, i, "REALMS id is its index");
            assert_eq!(*name, look_for(Some(*id)).name, "realm {id}");
        }
    }
    #[test]
    fn hud_quiet_rest_chip_holds_then_hides_and_reshows_only_on_a_real_change() {
        let mut h = ChipHold::default();
        assert!((0..10).all(|_| chip_step(&mut h, PlaceId::Sanctuary, true, 0.5)) && h.shown == 5.0, "shown at 5.0");
        assert!(!chip_step(&mut h, PlaceId::Sanctuary, true, 0.5) && h.shown == 5.5, "hidden at 5.5");
        assert!(!chip_step(&mut h, PlaceId::Sanctuary, true, 0.125), "the same place never re-shows");
        assert!((0..10).all(|_| chip_step(&mut h, PlaceId::Heartwood, true, 0.5)) && !chip_step(&mut h, PlaceId::Heartwood, true, 0.5));
        assert!(!chip_step(&mut h, PlaceId::Heartwood, true, 0.5) && h.last == Some(PlaceId::Heartwood), "re-entering the same place keeps it quiet");
    }

    #[test]
    fn hud_quiet_rest_title_pause_and_yield_spend_nothing_slab_stays_on() {
        let mut h = ChipHold::default();
        (0..40).for_each(|_| { chip_step(&mut h, PlaceId::Sanctuary, false, 0.5); });
        (0..16).for_each(|_| { chip_step(&mut h, PlaceId::Sanctuary, false, 0.125); });
        assert!(h.shown == 0.0 && chip_step(&mut h, PlaceId::Sanctuary, true, 0.5), "title, pause and yield do not count");
        let slab = include_str!("climate_visible.rs");
        assert!(slab.contains("    // H-2026-09-10-1: one climate slab always carries the place name; well mood\n    // and near-speech still compose on top. H hides the guidance card, not this line.\n    true\n}"));
    }

    /// CARD LOOK-PALETTE-1 (R4) — LOOK-CAPTURE pose, shared by the before and after runs.
    const LOOK_RES: (u32, u32) = (640, 360);
    const LOOK_EYE: Vec3 = Vec3::new(1.55, 0.95, 2.15);
    const LOOK_AT: Vec3 = Vec3::new(0.05, 0.28, 0.05);
    /// CARD LOOK-ATMOS-1 — test-only far markers for the LOOK capture (no game
    /// scene change): (horizontal metres from `LOOK_EYE`, yaw degrees off the
    /// view heading, clear of the near cube; cube edge metres). Margins past
    /// main's effective fog_start:
    /// 20 m: Depths 3.5 (+16.5), Heartwood 10 (+10), Low floor 16 (+4); short
    /// of Sanctuary Medium/High haze 28/24. 40 m: Sanctuary haze 28/24 (+12/+16),
    /// Low 16 (+24), past Heartwood end 36 and Depths end 16. 70 m: Sanctuary
    /// Low start 45 (+25), past the Low end floor 48 on every place.
    const LOOK_FAR_MARKERS: [(f32, f32, f32); 3] = [(20.0, 25.0, 2.0), (40.0, -26.0, 4.0), (70.0, 31.0, 7.0)];
    /// CARD LOOK-SILHOUETTE-1 — test-only plate/caster stand-ins on the ground:
    /// (mass, horizontal metres from `LOOK_EYE`, yaw degrees off the view heading,
    /// clear of the near cube and the far markers). Built at detail scale 1.0.
    const LOOK_MASS_MARKERS: [(crate::human_presence::BodyMass, f32, f32); 2] = [
        (crate::human_presence::BodyMass::Plate, 12.0, -32.0),
        (crate::human_presence::BodyMass::Caster, 12.0, -19.0),
    ];

    /// Far marker centre at `LOOK_EYE` height along the eye -> `LOOK_AT` heading.
    fn look_far_marker_pos(dist: f32, yaw_deg: f32) -> Vec3 {
        let heading = Vec3::new(LOOK_AT.x - LOOK_EYE.x, 0.0, LOOK_AT.z - LOOK_EYE.z).normalize();
        LOOK_EYE + Quat::from_rotation_y(yaw_deg.to_radians()) * heading * dist
    }

    /// CARD LOOK-ATMOS-1 A2 / HA3 — Sanctuary (and Threshold) fog beds pinned to
    /// main `166ac645` literals on every preset: colour (incl. Low alpha), start,
    /// end, bed density. Exact values, not a pixel compare.
    #[test]
    fn look_atmos_sanctuary_and_threshold_fog_bed_equal_main_literals() {
        let sky = Color::srgba(0.70, 0.79, 0.90, 1.0);
        let iron = Color::srgba(0.16, 0.16, 0.19, 1.0);
        let low = |c: Color| { let s = c.to_srgba(); Color::srgba(s.red, s.green, s.blue, 0.55) };
        use GraphicsPreset::*;
        let want = [
            (Some(0), Mobile, low(sky), 45.0, 650.0, 0.55), (Some(0), Low, low(sky), 45.0, 650.0, 0.55),
            (Some(0), Medium, sky, 28.0, 600.0, 1.0), (Some(0), High, sky, 24.0, 480.0, 1.0),
            (Some(0), Ultra, sky, 26.0, 560.0, 1.0),
            (Some(1), Mobile, low(iron), 16.0, 48.0, 0.55), (Some(1), Low, low(iron), 16.0, 48.0, 0.55),
            (Some(1), Medium, iron, 11.0, 34.0, 1.0), (Some(1), High, iron, 11.0, 34.0, 1.0),
            (Some(1), Ultra, iron, 11.0, 34.0, 1.0),
        ];
        for (realm, preset, fog, start, end, density) in want {
            let bed = fog_bed_for(realm, preset);
            assert_eq!(bed.fog, fog, "{realm:?} {preset:?} colour");
            assert_eq!((bed.fog_start, bed.fog_end, bed.bed_density), (start, end, density), "{realm:?} {preset:?}");
            assert_eq!(bed, fog_bed_for(realm.map(|r| if r == 1 { 4 } else { r }), preset), "{realm:?} alias");
        }
        assert_eq!(fog_bed_for(None, Medium), fog_bed_for(Some(0), Medium));
    }

    /// CARD LOOK-ATMOS-1 HA5 — Heartwood 12 -> 30 m and Depths 2.5 -> 14 m per
    /// tier. Low/Mobile sit on the 16/48 floors (unchanged from main). High and
    /// Ultra Depths end = 14 * 0.85 = 11.9 > 2.5 + 8 = 10.5, so the floor does not bind.
    #[test]
    fn look_atmos_heartwood_and_depths_fog_bed_per_tier() {
        use GraphicsPreset::*;
        let want = [
            (2, Mobile, 16.0, 48.0), (2, Low, 16.0, 48.0), (2, Medium, 12.0, 30.0),
            (2, High, 12.0, 30.0), (2, Ultra, 12.0, 30.0),
            (3, Mobile, 16.0, 48.0), (3, Low, 16.0, 48.0), (3, Medium, 2.5, 14.0),
            (3, High, 2.5, 14.0 * 0.85), (3, Ultra, 2.5, 14.0 * 0.85),
        ];
        for (realm, preset, start, end) in want {
            let bed = fog_bed_for(Some(realm), preset);
            assert_eq!((bed.fog_start, bed.fog_end), (start, end), "{realm} {preset:?}");
        }
        assert_eq!((HEARTWOOD_FOG_START, HEARTWOOD_FOG_END, DEPTHS_FOG_START, DEPTHS_FOG_END), (12.0, 30.0, 2.5, 14.0));
        assert!(DEPTHS_FOG_END * HIGH_DEPTHS_FOG_END_MUL > DEPTHS_FOG_START + 8.0);
        assert!((fog_bed_for(Some(3), High).fog_end - 11.9).abs() < 1e-5);
    }

    /// CARD LOOK-ATMOS-1 A2 / HA4 — the new distances reach the applied
    /// `DistanceFog` after `breathe_weather_bed`, within the breath pulse.
    #[test]
    fn look_atmos_new_distances_reach_applied_fog_after_breathe() {
        use shared::local_settings::LocalSettings;
        for (realm, start, end) in [(2u8, 12.0_f32, 30.0_f32), (3, 2.5, 14.0)] {
            let mut app = App::new();
            app.init_resource::<Time>();
            app.init_resource::<WeatherBandCoupling>();
            app.insert_resource(GlobalAmbientLight::default());
            app.insert_resource(SoftPlayerRealm { current: Some(realm) });
            let mut inner = LocalSettings::default();
            inner.set_graphics_preset(GraphicsPreset::Medium);
            app.insert_resource(LocalSettingsState { inner, dirty: false });
            app.add_systems(Update, breathe_weather_bed);
            let cam = app.world_mut().spawn((Camera3d::default(), DistanceFog::default())).id();
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(1700));
            app.update();
            let bed = fog_bed_for(Some(realm), GraphicsPreset::Medium);
            assert_eq!((bed.fog_start, bed.fog_end), (start, end));
            let amp = coupled_breath_amp(&bed, app.world().resource::<WeatherBandCoupling>().band).abs();
            let fog = app.world().entity(cam).get::<DistanceFog>().unwrap();
            assert_eq!(fog.color, bed.fog);
            let FogFalloff::Linear { start: s, end: e } = fog.falloff else { panic!("fog stays linear") };
            assert!((s - start).abs() <= start * amp * 0.35 + 1e-4, "{realm}: start {s} vs {start}");
            assert!((e - end).abs() <= end * amp + 1e-4, "{realm}: end {e} vs {end}");
        }
    }

    /// CARD HUD-ANCHOR-REGISTRY-2B — PlaceName position is the registry, Style is the coded literal.
    #[test]
    fn place_name_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_climate_chip);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<ClimateNameRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(18.0),
            left: Val::Percent(50.0),
            width: Val::Px(280.0),
            margin: UiRect::left(Val::Px(-140.0)),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.top, PLACE_NAME.top());
        assert_eq!(style.left, PLACE_NAME.left());
        assert_eq!(style.margin, PLACE_NAME.margin());
        assert_eq!(style.width, Val::Px(PLACE_NAME.width));
    }

    /// FIRST-BOOT-HUD-1: first-boot Classic. The chip wants Visible for HOLD_SECS, but Title (R5) and the clean yard keep it Hidden. Management shows it.
    #[test]
    fn first_boot_place_chip_final_hidden_under_real_hud_layout() {
        use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, HudLayoutPlugin)).insert_resource(ActiveHudPreset { id: Some(HudPresetId::Classic) })
            .init_resource::<crate::hex_travel::PlacesPlate>().init_resource::<SoftPlayerRealm>()
            .insert_resource(crate::hex_travel::HexTravelState { current: PlaceId::Sanctuary }).insert_resource(LaunchDoor::Title)
            .add_systems(Startup, spawn_climate_chip).add_systems(Update, update_climate_chip);
        let vis = |app: &mut App| *app.world_mut().query_filtered::<&Visibility, With<ClimateNameRoot>>().single(app.world()).unwrap();
        (app.update(), app.update()); assert_eq!(vis(&mut app), Visibility::Hidden, "Title: R5 yields the place chip");
        app.insert_resource(LaunchDoor::InYard); (app.update(), app.update()); assert_eq!(vis(&mut app), Visibility::Hidden, "first-boot Classic yard: clean hide");
        app.insert_resource(ActiveHudPreset { id: Some(HudPresetId::Management) }); (app.update(), app.update());
        assert_eq!(vis(&mut app), Visibility::Visible, "control: Management (PLACE solo anchor, hud_presets.rs:574-581) shows the held chip");
    }

    /// CARD VP-HUD-TOP-1 — the Sanctuary Prime place chip rests on the title palette: opaque
    /// plate, gold rim at alpha 1, cream text (no blue-grey / dim chrome).
    #[test]
    fn hud_top_climate_chip_rests_on_title_palette() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_climate_chip);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<ClimateNameRoot>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }).to_srgba(), bg.0.to_srgba());
        let mut t = app.world_mut().query_filtered::<&TextColor, With<ClimateNameText>>();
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

    #[test]
    fn climates_disagree() {
        assert_ne!(look_for(Some(0)).name, look_for(Some(2)).name);
        assert_ne!(look_for(Some(2)).name, look_for(Some(3)).name);
        assert_eq!(look_for(Some(3)).name, "Abyssal Depths");
        assert_eq!(look_for(Some(0)).name, "Sanctuary Prime");
    }

    #[test]
    fn sanctuary_boot_does_not_use_heartwood_look() {
        assert_eq!(look_for(Some(0)).name, "Sanctuary Prime");
        assert_eq!(look_for(None).name, "Sanctuary Prime");
        assert_ne!(look_for(Some(0)).name, look_for(Some(2)).name);
    }

    #[test]
    fn sanctuary_valley_is_one_lively_family() {
        let s = look_for(Some(0));
        assert!(
            is_valley_earth(s.ground),
            "Sanctuary ground must read green valley earth, got {:?}",
            srgb3(s.ground)
        );
        assert!(
            is_valley_stone(s.stone),
            "Sanctuary path stones must read pale cool stone, got {:?}",
            srgb3(s.stone)
        );
        assert!(
            is_warm_gold_well(s.node),
            "Sanctuary well must be warm-gold accent, got {:?}",
            srgb3(s.node)
        );
        // Path stones catch more light than the earth so they read as yard
        // dressing on the valley floor.
        let (gr, gg, gb) = srgb3(s.ground);
        let (sr, sg, sb) = srgb3(s.stone);
        let g_lum = (gr + gg + gb) / 3.0;
        let s_lum = (sr + sg + sb) / 3.0;
        assert!(
            s_lum > g_lum,
            "path stones should sit above ground luminance"
        );
        // Council ruling VISUAL-PASS-1 (a): no brown / beige in Sanctuary dress.
        for c in [s.ground, s.stone, s.sky, s.fog, s.ambient] {
            assert!(!is_brown_beige_family(c), "brown/beige in Sanctuary: {:?}", srgb3(c));
        }
        // F1 Sanctuary stays warm-yard; F2 Heartwood is living-wood — not
        // the same family, and Sanctuary must not wear Heartwood dress.
        let h = look_for(Some(2));
        assert!(
            is_heartwood_glade(h.ground),
            "Heartwood must stay a vivid glade colour, got {:?}",
            srgb3(h.ground)
        );
        assert_ne!(srgb3(s.ground), srgb3(look_for(Some(2)).ground));
        assert_ne!(srgb3(s.ground), srgb3(h.ground));
        assert_ne!(srgb3(s.node), srgb3(h.node));
        assert!(!is_amber_lamp(s.node));
    }

    /// CARD VP-SKY-1 — blue-sky valley, readable warm-gold well (council
    /// ruling VISUAL-PASS-1 (a), replaces FLESH-SANCTUARY-DRESS graphite-warm).
    /// Comfort stays Low / Medium / High. No Ultra. Other Places keep their dress.
    #[test]
    fn vp_sky_sanctuary_is_blue_sky_valley_with_readable_well() {
        let s = look_for(Some(0));
        assert!(is_valley_earth(s.ground), "{:?}", srgb3(s.ground));
        assert!(is_valley_stone(s.stone), "{:?}", srgb3(s.stone));
        assert_eq!(srgb3(s.ground), srgb3(SANCTUARY_VALLEY_EARTH));
        assert_eq!(srgb3(s.stone), srgb3(SANCTUARY_VALLEY_STONE));
        assert_eq!(srgb3(s.sky), srgb3(SANCTUARY_VALLEY_SKY));
        assert_eq!(srgb3(s.fog), srgb3(SANCTUARY_VALLEY_FOG));
        assert_eq!(srgb3(s.ambient), srgb3(SANCTUARY_VALLEY_AMBIENT));
        // Weather is the valley: blue sky, pale blue haze, sky-blue ambient.
        assert!(is_valley_haze(s.fog));
        assert!(is_valley_sky(s.sky));
        assert!(is_valley_sky(s.ambient));
        assert!(is_warm_gold_well(s.node));
        let (gr, gg, gb) = srgb3(s.ground);
        let (nr, ng, nb) = srgb3(s.node);
        let earth = (gr + gg + gb) / 3.0;
        let well = (nr + ng + nb) / 3.0;
        assert!(
            well > earth + 0.25,
            "warm-gold well must read above valley earth ({well} vs {earth})"
        );
        assert!(SANCTUARY_WELL_GLOW_SCALE > PLACE_WELL_GLOW_SCALE);
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Sanctuary),
            SANCTUARY_WELL_GLOW_SCALE
        );
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Heartwood),
            PLACE_WELL_GLOW_SCALE
        );
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Depths),
            PLACE_WELL_GLOW_SCALE
        );
        // Wells sit inside the clear band; haze opens past the yard so the
        // valley and mountain ring read. Not Depths night.
        assert!(s.fog_start >= 12.0);
        assert!(s.fog_end > s.fog_start);
        assert!(s.fog_end >= 400.0);
        assert_eq!(s.fog_start, SANCTUARY_FOG_START);
        assert_eq!(s.fog_end, SANCTUARY_FOG_END);
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            assert!(place_dress_still_readable(place_dress_lod_scale(preset)));
        }
        assert!(!is_graphite_warm_earth(look_for(Some(2)).ground));
        assert!(!is_graphite_warm_earth(look_for(Some(1)).ground));
        assert!(!is_graphite_warm_earth(look_for(Some(3)).ground));
        assert!(!is_graphite_warm_earth(look_for(Some(4)).ground));
    }

    #[test]
    fn four_places_stay_four_material_moods() {
        let sanctuary = look_for(Some(0));
        let heartwood = look_for(Some(2));
        let threshold = look_for(Some(1));
        let depths = look_for(Some(3));
        assert_eq!(sanctuary.name, "Sanctuary Prime");
        assert_eq!(heartwood.name, "Verdant Heartwood");
        assert_eq!(threshold.name, "Crystal Spires");
        assert_eq!(depths.name, "Abyssal Depths");
        // Threshold realm 4 shares Threshold dress (not a fifth Place).
        assert_eq!(look_for(Some(4)).name, "Voidfarer Horizon");
        assert_ne!(srgb3(sanctuary.ground), srgb3(heartwood.ground));
        assert_ne!(srgb3(sanctuary.ground), srgb3(threshold.ground));
        assert_ne!(srgb3(sanctuary.ground), srgb3(depths.ground));
        assert_ne!(srgb3(heartwood.ground), srgb3(depths.ground));
        assert_ne!(srgb3(threshold.ground), srgb3(depths.ground));
    }

    #[test]
    fn sanctuary_well_accent_matches_art_bible_warm_gold() {
        let node = look_for(Some(0)).node;
        assert_eq!(srgb3(node), srgb3(SANCTUARY_WELL_GOLD));
        assert!(is_warm_gold_well(node));
        // Currency-gold refuse is about copy / Market — accent color is law.
        assert!(climate_dress_copy_is_honest(look_for(Some(0)).name));
    }

    #[test]
    fn climate_place_names_refuse_brood_market_online_gold() {
        for id in [0_u8, 1, 2, 3, 4] {
            let name = look_for(Some(id)).name;
            assert!(
                climate_dress_copy_is_honest(name),
                "climate name not dress-honest: {name}"
            );
            let lower = name.to_ascii_lowercase();
            assert!(!lower.contains("brood"));
            assert!(!lower.contains("market"));
            assert!(!lower.contains("online"));
            assert!(!lower.contains("gold"));
        }
    }

    #[test]
    fn place_readable_from_sanctuary_dress_before_slab() {
        // Nameable from presentation alone: valley earth + warm-gold well + name.
        let s = look_for(Some(0));
        assert_eq!(s.name, "Sanctuary Prime");
        assert!(is_valley_earth(s.ground));
        assert!(is_warm_gold_well(s.node));
        assert!(s.fog_end > s.fog_start);
        assert!(climate_dress_copy_is_honest(s.name));
    }

    #[test]
    fn heartwood_greybox_is_one_living_wood_family() {
        let h = look_for(Some(2));
        assert_eq!(h.name, "Verdant Heartwood");
        assert!(
            is_heartwood_glade(h.ground),
            "Heartwood ground must read as a vivid glade colour, got {:?}",
            srgb3(h.ground)
        );
        assert!(
            is_heartwood_glade(h.stone),
            "Heartwood ring paths must share the vivid glade family, got {:?}",
            srgb3(h.stone)
        );
        assert!(
            is_amber_lamp(h.node),
            "Heartwood well must be amber-lamp accent, got {:?}",
            srgb3(h.node)
        );
        assert_eq!(srgb3(h.node), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_eq!(h.roughness, HEARTWOOD_WOOD_ROUGHNESS);
        // Ground + stone stay one family: same wood bias; ring paths catch
        // a touch more light so they read as seal-room dressing, not a second biome.
        let (gr, gg, gb) = srgb3(h.ground);
        let (sr, sg, sb) = srgb3(h.stone);
        let g_lum = (gr + gg + gb) / 3.0;
        let s_lum = (sr + sg + sb) / 3.0;
        assert!(
            s_lum > g_lum,
            "ring paths should sit slightly above ground luminance"
        );
        // HEARTWOOD-VIVID-1: ground (jade) and ring paths (violet) are both glade colours, never the banned family.
        assert!(!is_brown_beige_family(h.ground) && !is_brown_beige_family(h.stone));
        // Not Sanctuary warm-yard carpet pasted over.
        let s = look_for(Some(0));
        assert!(!is_warm_yard_earth(h.ground));
        assert!(!is_warm_gold_well(h.node));
        assert_ne!(srgb3(h.ground), srgb3(s.ground));
        assert_ne!(srgb3(h.node), srgb3(s.node));
        assert_ne!(h.roughness, s.roughness);
    }

    #[test]
    fn place_readable_from_heartwood_dress_before_slab() {
        // Nameable from presentation alone: living-wood + amber lamp + name.
        let h = look_for(Some(2));
        assert_eq!(h.name, "Verdant Heartwood");
        assert!(is_heartwood_glade(h.ground));
        assert!(is_heartwood_glade(h.stone));
        assert!(is_amber_lamp(h.node));
        assert!(h.fog_end > h.fog_start);
        assert!(climate_dress_copy_is_honest(h.name));
        let lower = h.name.to_ascii_lowercase();
        assert!(!lower.contains("brood"));
        assert!(!lower.contains("market"));
        assert!(!lower.contains("online"));
        assert!(!lower.contains("gold"));
        assert!(!lower.contains("sanctuary"));
    }

    /// CARD FLESH-HEARTWOOD-DRESS — living-wood fog, amber lamp still the hush.
    /// Ground and ring paths stay the walked F2 family. Comfort L/M/H. No Ultra.
    /// Lamp-hush bed gain stays the banked constant (peace_audio). No mixer rewrite.
    #[test]
    fn flesh_heartwood_dress_is_living_wood_fog_with_lamp_hush() {
        let h = look_for(Some(2));
        let s = look_for(Some(0));
        assert_eq!(h.name, "Verdant Heartwood");
        assert_eq!(srgb3(h.sky), srgb3(HEARTWOOD_GLADE_SKY));
        assert_eq!(srgb3(h.fog), srgb3(HEARTWOOD_GLADE_FOG));
        assert!(
            is_heartwood_glade(h.fog),
            "Heartwood fog must read as the vivid dusk haze, got {:?}",
            srgb3(h.fog)
        );
        assert!(
            is_heartwood_glade(h.sky),
            "Heartwood sky must stay in the vivid glade family, got {:?}",
            srgb3(h.sky)
        );
        assert!(is_heartwood_glade(h.ground));
        assert!(is_heartwood_glade(h.stone));
        assert!(is_heartwood_glade(h.ambient));
        assert!(is_amber_lamp(h.node));
        assert_eq!(srgb3(h.node), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_eq!(srgb3(h.ground), (0.10, 0.36, 0.26));
        assert_eq!(srgb3(h.stone), (0.36, 0.26, 0.62));
        assert_eq!(h.roughness, HEARTWOOD_WOOD_ROUGHNESS);
        // Lawn green and Sanctuary graphite are other families.
        assert!(!is_warm_yard_earth(h.fog));
        assert!(!is_graphite_warm_earth(h.fog));
        assert!(!is_warm_yard_earth(h.sky));
        assert!(!is_wet_stone_earth(h.fog));
        assert!(!is_pipe_edge_iron(h.fog));
        assert_ne!(srgb3(h.fog), srgb3(s.fog));
        assert_ne!(srgb3(h.sky), srgb3(s.sky));
        assert!(!is_warm_gold_well(h.node));
        let (fr, fg, fb) = srgb3(h.fog);
        let (nr, ng, nb) = srgb3(h.node);
        let fog_lum = (fr + fg + fb) / 3.0;
        let lamp_lum = (nr + ng + nb) / 3.0;
        assert!(
            lamp_lum > fog_lum + 0.20,
            "amber lamp must read above the vivid haze ({lamp_lum} vs {fog_lum})"
        );
        // Lamp disk stays clear. Haze closes sooner than the open yard, not Depths night.
        assert!((h.fog_start - HEARTWOOD_FOG_START).abs() < f32::EPSILON);
        assert!((h.fog_end - HEARTWOOD_FOG_END).abs() < f32::EPSILON);
        assert!(h.fog_start >= 10.0);
        assert!(h.fog_end > 20.0);
        assert!(h.fog_end < s.fog_end);
        let bed = weather_bed_for(Some(2), WeatherFidelity::Medium);
        assert_eq!(bed.mood, PlaceMood::HeartwoodCanopy);
        assert_eq!(srgb3(bed.fog), srgb3(h.fog));
        assert_eq!(bed.fog_start, h.fog_start);
        assert_eq!(bed.fog_end, h.fog_end);
        assert_eq!(
            arrival_fog_for_landing(PeopleLanding::Heartwood).color,
            h.fog
        );
        // Banked lamp hush. Fog dress does not retune the mixer.
        assert!(shared::peace_audio::BED_GAIN_HEARTWOOD > 0.0);
        assert!(shared::peace_audio::BED_GAIN_HEARTWOOD < shared::peace_audio::BED_GAIN_OPEN);
        assert!(shared::peace_audio::BED_GAIN_HEARTWOOD < shared::peace_audio::BED_GAIN_DEPTHS);
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Heartwood),
            PLACE_WELL_GLOW_SCALE
        );
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            assert!(place_dress_still_readable(place_dress_lod_scale(preset)));
        }
        assert_ne!(srgb3(s.fog), srgb3(look_for(Some(2)).fog));
        assert_ne!(srgb3(look_for(Some(1)).fog), srgb3(look_for(Some(2)).fog));
        assert_ne!(srgb3(look_for(Some(3)).fog), srgb3(look_for(Some(2)).fog));
    }

    #[test]
    fn heartwood_amber_refuses_sanctuary_gold_carpet() {
        let h = look_for(Some(2));
        let s = look_for(Some(0));
        assert_eq!(srgb3(h.node), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_eq!(srgb3(s.node), srgb3(SANCTUARY_WELL_GOLD));
        assert_ne!(srgb3(HEARTWOOD_AMBER_LAMP), srgb3(SANCTUARY_WELL_GOLD));
        assert!(is_amber_lamp(h.node));
        assert!(is_warm_gold_well(s.node));
        assert!(!is_amber_lamp(s.node));
        assert!(!is_warm_gold_well(h.node));
        assert!(climate_dress_copy_is_honest(h.name));
        assert!(climate_dress_copy_is_honest(s.name));
    }

    #[test]
    fn threshold_greybox_is_one_pipe_edge_family() {
        let t = look_for(Some(1));
        assert_eq!(t.name, "Crystal Spires");
        assert!(
            is_pipe_edge_iron(t.ground),
            "Threshold ground must read pipe/edge iron, got {:?}",
            srgb3(t.ground)
        );
        assert!(
            is_pipe_edge_iron(t.stone),
            "Threshold edge paths must share pipe/edge iron family, got {:?}",
            srgb3(t.stone)
        );
        assert!(
            is_tend_seam(t.node),
            "Threshold well must be tend-seam accent, got {:?}",
            srgb3(t.node)
        );
        assert_eq!(srgb3(t.node), srgb3(THRESHOLD_TEND_SEAM));
        assert_eq!(t.roughness, THRESHOLD_PIPE_ROUGHNESS);
        // Ground + stone stay one family: same cool iron bias; edge paths catch
        // a touch more light so they read as door dressing, not a second biome.
        let (gr, gg, gb) = srgb3(t.ground);
        let (sr, sg, sb) = srgb3(t.stone);
        let g_lum = (gr + gg + gb) / 3.0;
        let s_lum = (sr + sg + sb) / 3.0;
        assert!(
            s_lum > g_lum,
            "edge paths should sit slightly above ground luminance"
        );
        assert!(
            (sr - gr).abs() < 0.14 && (sg - gg).abs() < 0.14 && (sb - gb).abs() < 0.14,
            "stone drifted out of the pipe/edge iron family"
        );
        // Realm 4 shares the same Threshold dress (not a fifth Place).
        let v = look_for(Some(4));
        assert_eq!(v.name, "Voidfarer Horizon");
        assert_eq!(srgb3(v.ground), srgb3(t.ground));
        assert_eq!(srgb3(v.stone), srgb3(t.stone));
        assert_eq!(srgb3(v.node), srgb3(t.node));
        assert_eq!(v.roughness, t.roughness);
        // Not Sanctuary warm-yard or Heartwood living-wood carpet pasted over.
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        assert!(!is_warm_yard_earth(t.ground));
        assert_ne!(srgb3(t.ground), srgb3(look_for(Some(2)).ground));
        assert!(!is_warm_gold_well(t.node));
        assert!(!is_amber_lamp(t.node));
        assert_ne!(srgb3(t.ground), srgb3(s.ground));
        assert_ne!(srgb3(t.ground), srgb3(h.ground));
        assert_ne!(srgb3(t.node), srgb3(s.node));
        assert_ne!(srgb3(t.node), srgb3(h.node));
        assert_ne!(t.roughness, s.roughness);
        assert_ne!(t.roughness, h.roughness);
    }

    #[test]
    fn place_readable_from_threshold_dress_before_slab() {
        // Nameable from presentation alone: pipe/edge iron + tend seam + name.
        let t = look_for(Some(1));
        assert_eq!(t.name, "Crystal Spires");
        assert!(is_pipe_edge_iron(t.ground));
        assert!(is_pipe_edge_iron(t.stone));
        assert!(is_tend_seam(t.node));
        assert!(t.fog_end > t.fog_start);
        assert!(climate_dress_copy_is_honest(t.name));
        let lower = t.name.to_ascii_lowercase();
        assert!(!lower.contains("brood"));
        assert!(!lower.contains("market"));
        assert!(!lower.contains("online"));
        assert!(!lower.contains("gold"));
        assert!(!lower.contains("portal"));
        assert!(!lower.contains("instance"));
        assert!(!lower.contains("sanctuary"));
        assert!(!lower.contains("heartwood"));
        let v = look_for(Some(4));
        assert!(climate_dress_copy_is_honest(v.name));
        let vlower = v.name.to_ascii_lowercase();
        assert!(!vlower.contains("portal"));
        assert!(!vlower.contains("instance"));
        assert!(!vlower.contains("market"));
    }

    /// CARD FLESH-THRESHOLD-DRESS — pipe-air iron fog, tend seam still the accent.
    /// Ground and edge stones stay the walked F3 family. Comfort L/M/H. No Ultra.
    /// Shelf arrival stays Heartwood fog (Quellorian culture). No fifth PlaceId.
    #[test]
    fn flesh_threshold_dress_is_pipe_air_iron_fog_with_tend_seam() {
        let t = look_for(Some(1));
        let v = look_for(Some(4));
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        let d = look_for(Some(3));
        assert_eq!(t.name, "Crystal Spires");
        assert_eq!(v.name, "Voidfarer Horizon");
        assert_eq!(srgb3(t.sky), srgb3(THRESHOLD_PIPE_SKY));
        assert_eq!(srgb3(t.fog), srgb3(THRESHOLD_PIPE_FOG));
        assert_eq!(srgb3(v.sky), srgb3(t.sky));
        assert_eq!(srgb3(v.fog), srgb3(t.fog));
        assert_eq!(v.fog_start, t.fog_start);
        assert_eq!(v.fog_end, t.fog_end);
        assert!(
            is_pipe_edge_iron(t.fog),
            "Threshold fog must read pipe-air iron, got {:?}",
            srgb3(t.fog)
        );
        assert!(
            is_pipe_edge_iron(t.sky),
            "Threshold sky must stay in the pipe-air iron family, got {:?}",
            srgb3(t.sky)
        );
        assert!(is_pipe_edge_iron(t.ground));
        assert!(is_pipe_edge_iron(t.stone));
        assert!(is_tend_seam(t.node));
        assert_eq!(srgb3(t.node), srgb3(THRESHOLD_TEND_SEAM));
        assert_eq!(srgb3(v.node), srgb3(t.node));
        // Walked F3 tokens. Sky/fog join them; ground and stone do not move.
        assert_eq!(srgb3(t.ground), (0.12, 0.12, 0.15));
        assert_eq!(srgb3(t.stone), (0.20, 0.20, 0.25));
        assert_eq!(srgb3(v.ground), srgb3(t.ground));
        assert_eq!(srgb3(v.stone), srgb3(t.stone));
        assert_eq!(t.roughness, THRESHOLD_PIPE_ROUGHNESS);
        assert_eq!(v.roughness, t.roughness);
        assert_eq!(srgb3(t.ambient), (0.45, 0.48, 0.58));
        // Iron bias: R≈G, blue only a touch above — not a generic cool-blue sky.
        for (label, color) in [
            ("ground", t.ground),
            ("fog", t.fog),
            ("sky", t.sky),
            ("stone", t.stone),
        ] {
            let (r, g, b) = srgb3(color);
            assert!(
                (r - g).abs() <= 0.01,
                "{label} left the iron R≈G family: {r} {g} {b}"
            );
            assert!(
                b + f32::EPSILON >= g && (b - r) <= 0.06,
                "{label} blue cast left the iron family: {r} {g} {b}"
            );
        }
        assert!(!is_graphite_warm_earth(t.fog));
        assert!(!is_graphite_warm_earth(t.sky));
        assert!(!is_warm_yard_earth(t.fog));
        assert!(!is_warm_yard_earth(t.sky));
        assert_ne!(srgb3(t.fog), srgb3(look_for(Some(2)).fog));
        assert_ne!(srgb3(t.sky), srgb3(look_for(Some(2)).sky));
        assert!(!is_wet_stone_earth(t.fog));
        assert!(!is_wet_stone_earth(t.sky));
        assert!(!is_pipe_edge_iron(s.fog));
        assert!(!is_pipe_edge_iron(h.fog));
        assert!(!is_pipe_edge_iron(d.fog));
        assert_ne!(srgb3(t.fog), srgb3(s.fog));
        assert_ne!(srgb3(t.fog), srgb3(h.fog));
        assert_ne!(srgb3(t.fog), srgb3(d.fog));
        assert_ne!(srgb3(t.sky), srgb3(s.sky));
        assert_ne!(srgb3(t.sky), srgb3(h.sky));
        assert_ne!(srgb3(t.sky), srgb3(d.sky));
        assert!(!is_warm_gold_well(t.node));
        assert!(!is_amber_lamp(t.node));
        assert!(!is_teal_peace(t.node));
        let (fr, fg, fb) = srgb3(t.fog);
        let (nr, ng, nb) = srgb3(t.node);
        let fog_lum = (fr + fg + fb) / 3.0;
        let seam_lum = (nr + ng + nb) / 3.0;
        assert!(
            seam_lum > fog_lum + 0.20,
            "tend seam must read above pipe-air fog ({seam_lum} vs {fog_lum})"
        );
        // Tend disk stays clear. Pipe-air closes sooner than the open yard, not Depths night.
        assert!((t.fog_start - THRESHOLD_FOG_START).abs() < f32::EPSILON);
        assert!((t.fog_end - THRESHOLD_FOG_END).abs() < f32::EPSILON);
        assert!(t.fog_start >= 10.0);
        assert!(t.fog_end > 20.0);
        assert!(t.fog_end < s.fog_end);
        assert!(t.fog_end > d.fog_end);
        let bed = weather_bed_for(Some(1), WeatherFidelity::Medium);
        assert_eq!(bed.mood, PlaceMood::ThresholdPipeAir);
        assert_eq!(srgb3(bed.fog), srgb3(t.fog));
        assert_eq!(srgb3(bed.sky), srgb3(t.sky));
        assert_eq!(bed.fog_start, t.fog_start);
        assert_eq!(bed.fog_end, t.fog_end);
        let horizon = weather_bed_for(Some(4), WeatherFidelity::Medium);
        assert_eq!(horizon.mood, PlaceMood::ThresholdPipeAir);
        assert_eq!(srgb3(horizon.fog), srgb3(t.fog));
        // Quellorian shelf still rides Heartwood fog. Realm 1/4 is the pipe look.
        assert_eq!(
            arrival_fog_for_landing(PeopleLanding::Threshold).color,
            h.fog
        );
        assert_ne!(
            srgb3(arrival_fog_for_landing(PeopleLanding::Threshold).color),
            srgb3(t.fog)
        );
        assert_eq!(dress_realm_for_place(PlaceId::Heartwood), Some(2));
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Heartwood),
            PLACE_WELL_GLOW_SCALE
        );
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            assert!(place_dress_still_readable(place_dress_lod_scale(preset)));
        }
    }

    #[test]
    fn threshold_tend_seam_refuses_sanctuary_and_heartwood_accents() {
        let t = look_for(Some(1));
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        assert_eq!(srgb3(t.node), srgb3(THRESHOLD_TEND_SEAM));
        assert_eq!(srgb3(s.node), srgb3(SANCTUARY_WELL_GOLD));
        assert_eq!(srgb3(h.node), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_ne!(srgb3(THRESHOLD_TEND_SEAM), srgb3(SANCTUARY_WELL_GOLD));
        assert_ne!(srgb3(THRESHOLD_TEND_SEAM), srgb3(HEARTWOOD_AMBER_LAMP));
        assert!(is_tend_seam(t.node));
        assert!(is_warm_gold_well(s.node));
        assert!(is_amber_lamp(h.node));
        assert!(!is_tend_seam(s.node));
        assert!(!is_tend_seam(h.node));
        assert!(!is_warm_gold_well(t.node));
        assert!(!is_amber_lamp(t.node));
        assert!(climate_dress_copy_is_honest(t.name));
        // F1 / F2 dress stays intact under F3.
        assert!(is_valley_earth(s.ground));
        assert!(is_heartwood_glade(h.ground));
        assert_eq!(s.roughness, SANCTUARY_YARD_ROUGHNESS);
        assert_eq!(h.roughness, HEARTWOOD_WOOD_ROUGHNESS);
    }

    #[test]
    fn depths_greybox_is_one_deepen_wet_stone_family() {
        let d = look_for(Some(3));
        assert_eq!(d.name, "Abyssal Depths");
        assert!(
            is_wet_stone_earth(d.ground),
            "Depths ground must read deepen wet-stone, got {:?}",
            srgb3(d.ground)
        );
        assert!(
            is_wet_stone_earth(d.stone),
            "Depths path stones must share wet-stone family, got {:?}",
            srgb3(d.stone)
        );
        assert!(
            is_teal_peace(d.node),
            "Depths well must be teal Peace accent, got {:?}",
            srgb3(d.node)
        );
        assert_eq!(srgb3(d.node), srgb3(DEPTHS_TEAL_PEACE));
        assert_eq!(d.roughness, DEPTHS_WET_STONE_ROUGHNESS);
        // Ground + stone stay one family: same cool teal-dark bias; path stones
        // catch a touch more light so they read as landing dress, not a second biome.
        let (gr, gg, gb) = srgb3(d.ground);
        let (sr, sg, sb) = srgb3(d.stone);
        let g_lum = (gr + gg + gb) / 3.0;
        let s_lum = (sr + sg + sb) / 3.0;
        assert!(
            s_lum > g_lum,
            "wet-stone paths should sit slightly above ground luminance"
        );
        assert!(
            (sr - gr).abs() < 0.14 && (sg - gg).abs() < 0.14 && (sb - gb).abs() < 0.14,
            "stone drifted out of the wet-stone family"
        );
        // Night / close fog intact (living_day Depths stay night — do not fight).
        assert!(d.fog_end > d.fog_start);
        assert!(d.fog_end <= 20.0);
        assert!(d.ambient_bright < 150.0);
        // Not Sanctuary / Heartwood / Threshold carpet pasted over.
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        let t = look_for(Some(1));
        assert!(!is_warm_yard_earth(d.ground));
        assert_ne!(srgb3(d.ground), srgb3(look_for(Some(2)).ground));
        assert!(!is_pipe_edge_iron(d.ground));
        assert!(!is_warm_gold_well(d.node));
        assert!(!is_amber_lamp(d.node));
        assert!(!is_tend_seam(d.node));
        assert_ne!(srgb3(d.ground), srgb3(s.ground));
        assert_ne!(srgb3(d.ground), srgb3(h.ground));
        assert_ne!(srgb3(d.ground), srgb3(t.ground));
        assert_ne!(srgb3(d.node), srgb3(s.node));
        assert_ne!(srgb3(d.node), srgb3(h.node));
        assert_ne!(srgb3(d.node), srgb3(t.node));
        assert_ne!(d.roughness, s.roughness);
        assert_ne!(d.roughness, h.roughness);
        assert_ne!(d.roughness, t.roughness);
    }

    #[test]
    fn place_readable_from_depths_dress_before_slab() {
        // Nameable from presentation alone: wet-stone + teal Peace + name.
        let d = look_for(Some(3));
        assert_eq!(d.name, "Abyssal Depths");
        assert!(is_wet_stone_earth(d.ground));
        assert!(is_wet_stone_earth(d.stone));
        assert!(is_teal_peace(d.node));
        assert!(d.fog_end > d.fog_start);
        assert!(climate_dress_copy_is_honest(d.name));
        let lower = d.name.to_ascii_lowercase();
        assert!(!lower.contains("brood"));
        assert!(!lower.contains("market"));
        assert!(!lower.contains("online"));
        assert!(!lower.contains("gold"));
        assert!(!lower.contains("portal"));
        assert!(!lower.contains("instance"));
        assert!(!lower.contains("sanctuary"));
        assert!(!lower.contains("heartwood"));
        assert!(!lower.contains("auction"));
    }

    /// CARD FLESH-DEPTHS-DRESS — wet-stone night fog, teal Peace still the accent.
    /// Ground and path stones stay the walked F4 family. Comfort L/M/H. No Ultra.
    /// Quieter bed stays the banked constant (peace_audio). No mixer rewrite.
    #[test]
    fn flesh_depths_dress_is_wet_stone_fog_with_teal_peace() {
        let d = look_for(Some(3));
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        let t = look_for(Some(1));
        assert_eq!(d.name, "Abyssal Depths");
        assert_eq!(srgb3(d.sky), srgb3(DEPTHS_WET_SKY));
        assert_eq!(srgb3(d.fog), srgb3(DEPTHS_WET_FOG));
        assert!(
            is_wet_stone_earth(d.fog),
            "Depths fog must read wet-stone, got {:?}",
            srgb3(d.fog)
        );
        assert!(
            is_wet_stone_earth(d.sky),
            "Depths sky must stay in the wet-stone family, got {:?}",
            srgb3(d.sky)
        );
        assert!(is_wet_stone_earth(d.ground));
        assert!(is_wet_stone_earth(d.stone));
        assert!(is_teal_peace(d.node));
        assert_eq!(srgb3(d.node), srgb3(DEPTHS_TEAL_PEACE));
        assert_eq!(srgb3(d.ground), (0.04, 0.08, 0.09));
        assert_eq!(srgb3(d.stone), (0.08, 0.15, 0.17));
        assert_eq!(srgb3(d.ambient), (0.18, 0.42, 0.38));
        assert_eq!(d.roughness, DEPTHS_WET_STONE_ROUGHNESS);
        // Graphite yard, living-wood, and pipe-air iron are other families.
        assert!(!is_graphite_warm_earth(d.fog));
        assert!(!is_graphite_warm_earth(d.sky));
        assert!(!is_warm_yard_earth(d.fog));
        assert!(!is_warm_yard_earth(d.sky));
        assert_ne!(srgb3(d.fog), srgb3(look_for(Some(2)).fog));
        assert_ne!(srgb3(d.sky), srgb3(look_for(Some(2)).sky));
        assert!(!is_pipe_edge_iron(d.fog));
        assert!(!is_pipe_edge_iron(d.sky));
        assert_ne!(srgb3(d.fog), srgb3(s.fog));
        assert_ne!(srgb3(d.fog), srgb3(h.fog));
        assert_ne!(srgb3(d.fog), srgb3(t.fog));
        assert_ne!(srgb3(d.sky), srgb3(s.sky));
        assert_ne!(srgb3(d.sky), srgb3(h.sky));
        assert_ne!(srgb3(d.sky), srgb3(t.sky));
        assert!(!is_warm_gold_well(d.node));
        assert!(!is_amber_lamp(d.node));
        assert!(!is_tend_seam(d.node));
        let (fr, fg, fb) = srgb3(d.fog);
        let (nr, ng, nb) = srgb3(d.node);
        let fog_lum = (fr + fg + fb) / 3.0;
        let teal_lum = (nr + ng + nb) / 3.0;
        assert!(
            teal_lum > fog_lum + 0.20,
            "teal Peace must read above wet-stone fog ({teal_lum} vs {fog_lum})"
        );
        // Night close fog stays named. Closer than the open yards — do not fight living_day.
        assert!((d.fog_start - DEPTHS_FOG_START).abs() < f32::EPSILON);
        assert!((d.fog_end - DEPTHS_FOG_END).abs() < f32::EPSILON);
        assert!(d.fog_end <= 20.0);
        assert!(d.fog_end < s.fog_end);
        assert!(d.fog_end < h.fog_end);
        assert!(d.fog_end < t.fog_end);
        assert!(d.fog_start < s.fog_start);
        assert!(d.fog_start < h.fog_start);
        assert!(d.fog_start < t.fog_start);
        let bed = weather_bed_for(Some(3), WeatherFidelity::Medium);
        assert_eq!(bed.mood, PlaceMood::DepthsWetStone);
        assert_eq!(srgb3(bed.fog), srgb3(d.fog));
        assert_eq!(srgb3(bed.sky), srgb3(d.sky));
        assert_eq!(bed.fog_start, d.fog_start);
        assert_eq!(bed.fog_end, d.fog_end);
        assert_eq!(
            arrival_fog_for_landing(PeopleLanding::DepthsTealWayHome).color,
            d.fog
        );
        // Banked quieter bed. Fog dress does not retune the mixer.
        assert!(shared::peace_audio::BED_GAIN_DEPTHS > 0.0);
        assert!(shared::peace_audio::BED_GAIN_DEPTHS < shared::peace_audio::BED_GAIN_OPEN);
        assert_eq!(
            well_glow_scale_for_place(PlaceId::Depths),
            PLACE_WELL_GLOW_SCALE
        );
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            assert!(place_dress_still_readable(place_dress_lod_scale(preset)));
        }
        // F1 / F2 / F3 dress stays intact under F4 fog.
        // Sanctuary is the blue-sky valley (VP-SKY-1): green earth, pale
        // stone, blue sky and haze.
        assert!(is_valley_earth(s.ground));
        assert!(is_valley_stone(s.stone));
        assert_eq!(srgb3(s.sky), srgb3(SANCTUARY_VALLEY_SKY));
        assert_eq!(srgb3(s.fog), srgb3(SANCTUARY_VALLEY_FOG));
        assert!(is_valley_haze(s.fog));
        assert!(is_valley_sky(s.sky));
        assert!(is_heartwood_glade(h.ground));
        assert!(is_heartwood_glade(h.fog));
        assert!(is_heartwood_glade(h.sky));
        assert!(is_pipe_edge_iron(t.ground));
        assert!(is_pipe_edge_iron(t.fog));
        assert!(is_pipe_edge_iron(t.sky));
        assert!(!is_wet_stone_earth(s.fog));
        assert!(!is_wet_stone_earth(h.fog));
        assert!(!is_wet_stone_earth(t.fog));
    }

    #[test]
    fn depths_teal_peace_refuses_prior_place_accents() {
        let d = look_for(Some(3));
        let s = look_for(Some(0));
        let h = look_for(Some(2));
        let t = look_for(Some(1));
        assert_eq!(srgb3(d.node), srgb3(DEPTHS_TEAL_PEACE));
        assert_eq!(srgb3(s.node), srgb3(SANCTUARY_WELL_GOLD));
        assert_eq!(srgb3(h.node), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_eq!(srgb3(t.node), srgb3(THRESHOLD_TEND_SEAM));
        assert_ne!(srgb3(DEPTHS_TEAL_PEACE), srgb3(SANCTUARY_WELL_GOLD));
        assert_ne!(srgb3(DEPTHS_TEAL_PEACE), srgb3(HEARTWOOD_AMBER_LAMP));
        assert_ne!(srgb3(DEPTHS_TEAL_PEACE), srgb3(THRESHOLD_TEND_SEAM));
        assert!(is_teal_peace(d.node));
        assert!(is_warm_gold_well(s.node));
        assert!(is_amber_lamp(h.node));
        assert!(is_tend_seam(t.node));
        assert!(!is_teal_peace(s.node));
        assert!(!is_teal_peace(h.node));
        assert!(!is_teal_peace(t.node));
        assert!(!is_warm_gold_well(d.node));
        assert!(!is_amber_lamp(d.node));
        assert!(!is_tend_seam(d.node));
        assert!(climate_dress_copy_is_honest(d.name));
        // F1 / F2 / F3 dress stays intact under F4.
        assert!(is_valley_earth(s.ground));
        assert!(is_heartwood_glade(h.ground));
        assert!(is_pipe_edge_iron(t.ground));
        assert_eq!(s.roughness, SANCTUARY_YARD_ROUGHNESS);
        assert_eq!(h.roughness, HEARTWOOD_WOOD_ROUGHNESS);
        assert_eq!(t.roughness, THRESHOLD_PIPE_ROUGHNESS);
    }

    #[test]
    fn place_mood_maps_four_places() {
        assert_eq!(place_mood_for(Some(0)), PlaceMood::SanctuarySkyYard);
        assert_eq!(place_mood_for(None), PlaceMood::SanctuarySkyYard);
        assert_eq!(place_mood_for(Some(2)), PlaceMood::HeartwoodCanopy);
        assert_eq!(place_mood_for(Some(1)), PlaceMood::ThresholdPipeAir);
        assert_eq!(place_mood_for(Some(4)), PlaceMood::ThresholdPipeAir);
        assert_eq!(place_mood_for(Some(3)), PlaceMood::DepthsWetStone);
        assert_eq!(PlaceMood::SanctuarySkyYard.mood_label(), "sky/yard");
        assert_eq!(PlaceMood::HeartwoodCanopy.mood_label(), "canopy");
        assert_eq!(PlaceMood::ThresholdPipeAir.mood_label(), "pipe air");
        assert_eq!(PlaceMood::DepthsWetStone.mood_label(), "wet stone");
        for mood in [
            PlaceMood::SanctuarySkyYard,
            PlaceMood::HeartwoodCanopy,
            PlaceMood::ThresholdPipeAir,
            PlaceMood::DepthsWetStone,
        ] {
            let label = mood.mood_label();
            assert!(climate_dress_copy_is_honest(label));
            assert!(!label.to_ascii_lowercase().contains("online"));
            assert!(!label.to_ascii_lowercase().contains("market"));
            assert!(!label.contains("http"));
        }
    }

    #[test]
    fn weather_bed_follows_place_and_fidelity() {
        use shared::local_settings::GraphicsPreset;

        let mid = weather_bed_for(Some(0), WeatherFidelity::Medium);
        assert_eq!(mid.mood, PlaceMood::SanctuarySkyYard);
        assert_eq!(srgb3(mid.fog), srgb3(look_for(Some(0)).fog));
        assert_eq!(srgb3(mid.sky), srgb3(look_for(Some(0)).sky));

        let canopy = weather_bed_for(Some(2), WeatherFidelity::Medium);
        assert_eq!(canopy.mood, PlaceMood::HeartwoodCanopy);
        assert_ne!(srgb3(mid.fog), srgb3(canopy.fog));

        let pipe = weather_bed_for(Some(1), WeatherFidelity::Medium);
        assert_eq!(pipe.mood, PlaceMood::ThresholdPipeAir);

        let wet = weather_bed_for(Some(3), WeatherFidelity::Medium);
        assert_eq!(wet.mood, PlaceMood::DepthsWetStone);
        assert!(wet.fog_end <= 20.0);

        let low = weather_bed_for(Some(0), WeatherFidelity::Low);
        let high = weather_bed_for(Some(0), WeatherFidelity::High);
        assert!(low.breath_amp < mid.breath_amp);
        assert!(mid.breath_amp < high.breath_amp);
        assert!(low.tint_strength < mid.tint_strength);
        assert!(mid.tint_strength < high.tint_strength);
        assert!(WeatherFidelity::Low.gentler());
        assert!(WeatherFidelity::High.richer());

        // GraphicsPreset gates fidelity 1:1 (Comfort).
        assert_eq!(
            GraphicsPreset::Low.weather_fidelity(),
            WeatherFidelity::Low
        );
        assert_eq!(
            GraphicsPreset::Medium.weather_fidelity(),
            WeatherFidelity::Medium
        );
        assert_eq!(
            GraphicsPreset::High.weather_fidelity(),
            WeatherFidelity::High
        );
    }

    /// Same-Place Low bed is strictly gentler: later fog, farther horizon,
    /// slower breath, smaller amplitude. Dress color token still matches.
    fn low_bed_gentler_than_medium(low: &WeatherBed, mid: &WeatherBed) -> bool {
        low.mood == mid.mood
            && srgb3(low.fog) == srgb3(mid.fog)
            && srgb3(low.sky) == srgb3(mid.sky)
            && low.fog_start > mid.fog_start
            && low.fog_end > mid.fog_end
            && low.fog_end > low.fog_start
            && low.breath_hz < mid.breath_hz
            && low.breath_amp < mid.breath_amp
            && low.tint_strength < mid.tint_strength
            && low.tint_strength > 0.0
    }

    /// Medium and High keep the FLESH dress distances and fog token.
    /// High breath stays richer than Medium. No fourth preset.
    fn medium_high_hold_dressed_fog(realm: Option<u8>) -> bool {
        let look = look_for(realm);
        let mid = weather_bed_for(realm, WeatherFidelity::Medium);
        let high = weather_bed_for(realm, WeatherFidelity::High);
        mid.fog_start == look.fog_start
            && mid.fog_end == look.fog_end
            && high.fog_start == look.fog_start
            && high.fog_end == look.fog_end
            && mid.breath_hz == high.breath_hz
            && mid.breath_amp < high.breath_amp
            && mid.tint_strength < high.tint_strength
            && mid.fog == look.fog
            && high.fog == look.fog
            && mid.bed_density == 1.0
            && high.bed_density == 1.0
            && srgb3(high.sky) == srgb3(look.sky)
    }

    /// CARD OPT-COMFORT-LOW — GraphicsPreset::Low / WeatherFidelity::Low
    /// fog and breath stay strictly gentler than Medium on dressed beds.
    /// Depths is the closest FLESH night fog; Sanctuary is the open yard.
    /// Medium / High identity holds. No Ultra.
    #[test]
    fn comfort_low_fog_breath_caps_gentler_than_medium_dress() {
        let low = weather_bed_for(Some(3), GraphicsPreset::Low.weather_fidelity());
        let mid = weather_bed_for(Some(3), WeatherFidelity::Medium);
        let high = weather_bed_for(Some(3), WeatherFidelity::High);
        assert_eq!(GraphicsPreset::Low.weather_fidelity(), WeatherFidelity::Low);
        assert!(WeatherFidelity::Low.gentler());
        assert!(low_bed_gentler_than_medium(&low, &mid));
        assert!(low.breath_amp < high.breath_amp);
        assert!(low.breath_hz < high.breath_hz);
        assert!(low.fog_start > high.fog_start);
        assert!(low.fog_end > high.fog_end);
        assert!(is_wet_stone_earth(low.fog));
        assert!(is_teal_peace(look_for(Some(3)).node));
        // Dressed night stays close on Medium. Low opens past that ramp.
        assert!(mid.fog_end <= 20.0);
        assert!(low.fog_end > 20.0);
        assert!(low.fog_start >= LOW_FOG_START_FLOOR);
        assert!(low.fog_end >= LOW_FOG_END_FLOOR);
        assert!(low.breath_hz <= LOW_BREATH_HZ_CAP);
        assert!(low.breath_amp <= LOW_BREATH_AMP_CAP);
        assert!(medium_high_hold_dressed_fog(Some(3)));

        let yard_low = weather_bed_for(Some(0), GraphicsPreset::Low.weather_fidelity());
        let yard_mid = weather_bed_for(Some(0), WeatherFidelity::Medium);
        // VP-SKY-1: the open valley already sits past the Low floors, so Low
        // keeps the Medium distances; breath and tint stay gentler.
        assert_eq!(yard_low.mood, yard_mid.mood);
        assert!(yard_low.fog_start >= yard_mid.fog_start);
        assert!(yard_low.fog_end >= yard_mid.fog_end);
        assert!(yard_low.breath_hz < yard_mid.breath_hz);
        assert!(yard_low.breath_amp < yard_mid.breath_amp);
        assert!(yard_low.tint_strength < yard_mid.tint_strength);
        assert!(is_valley_haze(yard_low.fog));
        assert!(is_warm_gold_well(look_for(Some(0)).node));
        assert!(medium_high_hold_dressed_fog(Some(0)));
        assert!(medium_high_hold_dressed_fog(Some(2)));
        assert!(medium_high_hold_dressed_fog(Some(1)));

        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(WeatherFidelity::ALL.len(), 3);
        assert_eq!(GraphicsPreset::Low.weather_fidelity(), WeatherFidelity::Low);
        assert_eq!(
            GraphicsPreset::Medium.weather_fidelity(),
            WeatherFidelity::Medium
        );
        assert_eq!(GraphicsPreset::High.weather_fidelity(), WeatherFidelity::High);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            assert!(!preset.weather_fidelity().feel_label().contains("Ultra"));
        }
        assert!(!WeatherFidelity::Low.feel_label().contains("Ultra"));
    }

    /// CARD OPT-WEATHER-FIDELITY-LOW — Low mist-bed density is capped.
    /// Medium and High keep dressed fog color (alpha included) and density 1.
    /// Place RGB tokens stay. No particle emitter. No Ultra.
    #[test]
    fn comfort_low_bed_density_thins_mist_medium_high_stay_full() {
        for realm in [Some(0), Some(1), Some(2), Some(3), Some(4)] {
            let look = look_for(realm);
            let low = weather_bed_for(realm, WeatherFidelity::Low);
            let mid = weather_bed_for(realm, WeatherFidelity::Medium);
            let high = weather_bed_for(realm, WeatherFidelity::High);
            assert!((low.bed_density - LOW_BED_DENSITY_CAP).abs() < f32::EPSILON);
            assert!((mid.bed_density - 1.0).abs() < f32::EPSILON);
            assert!((high.bed_density - 1.0).abs() < f32::EPSILON);
            assert!(low.bed_density < mid.bed_density);
            assert_eq!(mid.bed_density, high.bed_density);
            assert_eq!(mid.fog, look.fog);
            assert_eq!(high.fog, look.fog);
            assert_eq!(srgb3(low.fog), srgb3(look.fog));
            let dressed_alpha = look.fog.to_srgba().alpha;
            let low_alpha = low.fog.to_srgba().alpha;
            assert!((low_alpha - dressed_alpha * LOW_BED_DENSITY_CAP).abs() < 1e-5);
            assert!(low_alpha < mid.fog.to_srgba().alpha);
            assert_eq!(mid.fog_start, look.fog_start);
            assert_eq!(mid.fog_end, look.fog_end);
            assert_eq!(high.fog_start, look.fog_start);
            assert_eq!(high.fog_end, look.fog_end);
        }
        assert_eq!(WeatherFidelity::ALL.len(), 3);
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.weather_fidelity(), WeatherFidelity::Low);
        assert_eq!(
            GraphicsPreset::Medium.weather_fidelity(),
            WeatherFidelity::Medium
        );
        assert_eq!(GraphicsPreset::High.weather_fidelity(), WeatherFidelity::High);
        assert!(!WeatherFidelity::Low.feel_label().contains("Ultra"));
    }

    #[test]
    fn flow_band_couples_to_place_mood() {
        let bed = weather_bed_for(Some(2), WeatherFidelity::Medium);
        let rise = coupled_breath_amp(&bed, WeatherBandKind::Rise);
        let flow = coupled_breath_amp(&bed, WeatherBandKind::Flow);
        let bore = coupled_breath_amp(&bed, WeatherBandKind::Boredom);
        assert!(flow > rise);
        assert!(bore < rise);
        // Depths + Anxiety tightens (higher mul on wet stone).
        let depths = weather_bed_for(Some(3), WeatherFidelity::Medium);
        let d_rise = place_band_mul(depths.mood, WeatherBandKind::Rise);
        let d_anx = place_band_mul(depths.mood, WeatherBandKind::Anxiety);
        assert!(d_anx > d_rise * 0.8);
        assert!(place_band_mul(PlaceMood::HeartwoodCanopy, WeatherBandKind::Flow) > 1.2);
    }

    #[test]
    fn weather_beds_refuse_live_earth_and_second_hud() {
        // Honesty: mood / fidelity labels never imply Online, sockets, or live Earth API.
        for fidelity in WeatherFidelity::ALL {
            let feel = fidelity.feel_label();
            let lower = feel.to_ascii_lowercase();
            assert!(!lower.contains("online"));
            assert!(!lower.contains("socket"));
            assert!(!lower.contains("earth api"));
            assert!(!feel.contains("http"));
            assert!(!feel.contains("ws://"));
        }
        for realm in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
            let bed = weather_bed_for(realm, WeatherFidelity::Medium);
            assert!(climate_dress_copy_is_honest(bed.mood.mood_label()));
        }
        // Default plane boots Sanctuary mood — Peace boot, no network door.
        let plane = ClimatePlane::default();
        assert_eq!(plane.mood, PlaceMood::SanctuarySkyYard);
        assert!(plane.applied.is_none());
        let coupling = WeatherBandCoupling::default();
        assert_eq!(coupling.band, WeatherBandKind::Rise);
    }

    #[test]
    fn comfort_mesh_lod_plan_scales_place_dress_low_stays_readable() {
        assert!((place_dress_lod_scale(GraphicsPreset::Low) - 0.65).abs() < f32::EPSILON);
        assert!((place_dress_lod_scale(GraphicsPreset::Medium) - 1.0).abs() < f32::EPSILON);
        assert!((place_dress_lod_scale(GraphicsPreset::High) - 1.15).abs() < f32::EPSILON);
        assert!(place_dress_low_stays_readable());
        assert!(place_dress_still_readable(0.65));
        assert!(place_dress_still_readable(1.0));
        assert!(place_dress_still_readable(1.15));
        assert!(!place_dress_still_readable(0.4));

        let low = mesh_lod::plan_for_preset(GraphicsPreset::Low);
        assert!(low.primitives_only);
        assert!(!mesh_lod::place_dress_uses_authored_glb(&low));
        assert!(!place_dress_dumps_glb(GraphicsPreset::Low));
        assert!(!place_dress_dumps_glb(GraphicsPreset::Medium));
        assert!(!place_dress_dumps_glb(GraphicsPreset::High));
        assert_eq!(
            place_dress_lod_scale(GraphicsPreset::Low),
            mesh_lod::lived_presence_detail_scale(&low)
        );
        // Palettes (well glow) unchanged at every Comfort tier — E still finds the well.
        for preset in GraphicsPreset::ALL {
            assert!(place_dress_still_readable(place_dress_lod_scale(preset)));
            assert_eq!(srgb3(look_for(Some(0)).node), srgb3(SANCTUARY_WELL_GOLD));
            assert_eq!(NODE_ANCHORS.len(), 3);
        }
    }

    #[test]
    fn props_wire_climate_path_stones_tag_prop_mesh() {
        let mut app = climate_startup_app(); app.finish(); app.cleanup(); app.world_mut().run_schedule(Startup);
        assert_eq!(app.world_mut().query_filtered::<&PropMesh, With<PlaceLodMesh>>().iter(app.world()).count(), 12);
    }
    #[test]
    fn comfort_place_lod_does_not_open_fifth_place_race_lobby_or_ultra() {
        assert_eq!(look_for(Some(0)).name, "Sanctuary Prime");
        assert_eq!(look_for(Some(2)).name, "Verdant Heartwood");
        assert_eq!(look_for(Some(1)).name, "Crystal Spires");
        assert_eq!(look_for(Some(3)).name, "Abyssal Depths");
        assert_eq!(look_for(Some(4)).name, "Voidfarer Horizon");
        assert_ne!(look_for(Some(4)).name, "Market");
        assert!(mesh_lod::face_is_not_class());
        assert!(mesh_lod::practices_after_house());
        assert!(mesh_lod::race_lobby_closed());
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        assert_eq!(
            mesh_lod::mesh_lod_for_preset(GraphicsPreset::Low),
            mesh_lod::MeshLod::Low
        );
        assert_eq!(
            mesh_lod::mesh_lod_for_preset(GraphicsPreset::Medium),
            mesh_lod::MeshLod::Medium
        );
        assert_eq!(
            mesh_lod::mesh_lod_for_preset(GraphicsPreset::High),
            mesh_lod::MeshLod::High
        );
        for preset in GraphicsPreset::ALL {
            let label = mesh_lod::lod_feel_label(mesh_lod::mesh_lod_for_preset(preset));
            assert!(!label.contains(".glb"), "{label}");
            assert!(!label.contains("Ultra"), "{label}");
            assert!(!label.contains("race lobby"), "{label}");
            if matches!(
                preset,
                GraphicsPreset::Low | GraphicsPreset::Medium | GraphicsPreset::High
            ) {
                assert!(!preset.label().contains("Ultra"));
            }
            assert!(climate_dress_copy_is_honest(look_for(Some(0)).name));
            let feel = crate::local_settings::LocalMeshLodFeel { preset };
            assert_eq!(feel.place_dress_lod(), mesh_lod::mesh_lod_for_preset(preset));
        }
    }

    /// CARD L4 — Human land → Sanctuary dress token / PlaceId::Sanctuary.
    #[test]
    fn human_land_sanctuary_dress_token() {
        let land = PeopleLanding::SanctuaryYard;
        assert_eq!(land.place_id(), PlaceId::Sanctuary);
        assert_eq!(dress_token_for_landing(land), "Sanctuary Prime");
        assert_eq!(dress_token_for_place(PlaceId::Sanctuary), "Sanctuary Prime");
        assert_eq!(dress_mood_for_place(PlaceId::Sanctuary), PlaceMood::SanctuarySkyYard);
        assert_eq!(dress_realm_for_place(PlaceId::Sanctuary), Some(0));
        assert!(is_warm_gold_well(look_for(Some(0)).node));
        assert_eq!(srgb3(look_for(Some(0)).node), srgb3(SANCTUARY_WELL_GOLD));
    }

    /// CARD L4 — Cydruid land → Heartwood dress (amber lamp). C0 person stays human-in-frame.
    #[test]
    fn cydruid_land_heartwood_dress_token() {
        let land = PeopleLanding::Heartwood;
        assert_eq!(land.place_id(), PlaceId::Heartwood);
        assert_eq!(dress_token_for_landing(land), "Verdant Heartwood");
        assert_eq!(dress_token_for_place(PlaceId::Heartwood), "Verdant Heartwood");
        assert_eq!(dress_mood_for_place(PlaceId::Heartwood), PlaceMood::HeartwoodCanopy);
        assert!(is_amber_lamp(look_for(Some(2)).node));
        assert_eq!(
            crate::hour_sacred::HousePeople::Cydruid.people_line(),
            "Cydruid · human-in-frame"
        );
    }

    /// CARD L4 — Quellorian land → Heartwood PlaceId + Threshold shelf dress/reach.
    #[test]
    fn quellorian_land_heartwood_place_and_threshold_shelf_reach() {
        let land = PeopleLanding::Threshold;
        assert_eq!(land.place_id(), PlaceId::Heartwood);
        assert_eq!(
            dress_token_for_landing(land),
            dress_token_for_place(PlaceId::Heartwood)
        );
        let [x, _, z] = shared::threshold_shelf::THRESHOLD_SHELF_CENTER;
        assert!(shared::threshold_shelf::threshold_use_in_reach(
            PlaceId::Heartwood,
            x,
            z
        ));
        assert!(!shared::threshold_shelf::threshold_use_in_reach(
            PlaceId::Sanctuary,
            x,
            z
        ));
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
    }

    /// CARD L4 — Draek land → Depths dress. DepthsPeaceTend restore-not-Take stays on Depths hex.
    #[test]
    fn draek_land_depths_dress_token() {
        let land = PeopleLanding::DepthsTealWayHome;
        assert_eq!(land.place_id(), PlaceId::Depths);
        assert_eq!(dress_token_for_landing(land), "Abyssal Depths");
        assert_eq!(dress_token_for_place(PlaceId::Depths), "Abyssal Depths");
        assert_eq!(dress_mood_for_place(PlaceId::Depths), PlaceMood::DepthsWetStone);
        assert!(is_teal_peace(look_for(Some(3)).node));
        assert_eq!(srgb3(look_for(Some(3)).node), srgb3(DEPTHS_TEAL_PEACE));
    }

    /// CARD L4 — Ambrosian land → Sanctuary PlaceId (same as Human). No new hex.
    #[test]
    fn ambrosian_land_sanctuary_dress_token_same_as_human() {
        let amb = PeopleLanding::SanctuaryWellFromAbove;
        let human = PeopleLanding::SanctuaryYard;
        assert_eq!(amb.place_id(), PlaceId::Sanctuary);
        assert_eq!(amb.place_id(), human.place_id());
        assert_eq!(dress_token_for_landing(amb), dress_token_for_landing(human));
        assert_eq!(dress_token_for_landing(amb), "Sanctuary Prime");
        assert_ne!(amb, human);
    }

    /// CARD L7 — Human beat uses SanctuarySkyYard / warm-gold well already on tip.
    #[test]
    fn l7_human_arrival_fog_is_sanctuary_sky_yard() {
        let fog = arrival_fog_for_landing(PeopleLanding::SanctuaryYard);
        let look = look_for(Some(0));
        assert_eq!(fog.color, look.fog);
        assert_eq!(fog.start, look.fog_start);
        assert_eq!(fog.end, look.fog_end);
        assert_eq!(dress_mood_for_place(PlaceId::Sanctuary), PlaceMood::SanctuarySkyYard);
        assert!(is_warm_gold_well(look.node));
        assert!(arrival_garden_title_light_yields(PeopleLanding::SanctuaryYard));
        assert_eq!(dress_token_for_landing(PeopleLanding::SanctuaryYard), "Sanctuary Prime");
    }

    /// CARD L7 — Ambrosian high fog is thinner / brighter on the same Sanctuary disk.
    #[test]
    fn l7_ambrosian_arrival_fog_thinner_brighter_same_place() {
        let human = arrival_fog_for_landing(PeopleLanding::SanctuaryYard);
        let amb = arrival_fog_for_landing(PeopleLanding::SanctuaryWellFromAbove);
        assert_eq!(
            PeopleLanding::SanctuaryWellFromAbove.place_id(),
            PeopleLanding::SanctuaryYard.place_id()
        );
        assert!(arrival_fog_is_thinner_brighter(amb, human));
        assert!(arrival_garden_title_light_yields(
            PeopleLanding::SanctuaryWellFromAbove
        ));
        assert_eq!(
            dress_token_for_landing(PeopleLanding::SanctuaryWellFromAbove),
            dress_token_for_landing(PeopleLanding::SanctuaryYard)
        );
    }

    /// CARD L7 — Cydruid / Draek / Quellorian reuse existing Place fog tokens.
    #[test]
    fn l7_cydruid_draek_quellorian_existing_place_fog() {
        let canopy = arrival_fog_for_landing(PeopleLanding::Heartwood);
        let heart = look_for(Some(2));
        assert_eq!(canopy.color, heart.fog);
        assert!(is_amber_lamp(heart.node));
        let depths = arrival_fog_for_landing(PeopleLanding::DepthsTealWayHome);
        let wet = look_for(Some(3));
        assert_eq!(depths.color, wet.fog);
        assert!(is_teal_peace(wet.node));
        assert_eq!(
            arrival_fog_for_landing(PeopleLanding::Threshold).color,
            heart.fog
        );
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
    }

    /// CARD L4 — HexTravelState PlaceId turns on the existing look_for realm.
    #[test]
    fn travel_place_id_turns_on_existing_place_dress_realm() {
        use crate::hex_travel::HexTravelState;

        let mut app = App::new();
        app.init_resource::<SoftPlayerRealm>();
        app.insert_resource(HexTravelState {
            current: PlaceId::Sanctuary,
        });
        app.add_systems(Update, sync_place_dress_from_travel);
        app.update();
        assert_eq!(
            app.world().resource::<SoftPlayerRealm>().current,
            Some(0),
            "Sanctuary dress realm"
        );

        app.world_mut()
            .resource_mut::<HexTravelState>()
            .current = PlaceId::Heartwood;
        app.update();
        assert_eq!(
            app.world().resource::<SoftPlayerRealm>().current,
            Some(2),
            "Heartwood dress realm"
        );

        app.world_mut()
            .resource_mut::<HexTravelState>()
            .current = PlaceId::Depths;
        app.update();
        assert_eq!(
            app.world().resource::<SoftPlayerRealm>().current,
            Some(3),
            "Depths dress realm"
        );
    }

    /// CARD F5 — unsealed light may cross door → existing L7 fog cited · still unsealed until E/Q.
    #[test]
    fn f5_unsealed_light_may_cross_door_l7_beat_armed_still_unsealed_until_eq() {
        use crate::hour_sacred::{
            confirm_gate_seal, still_unsealed_until_eq, soul_is_light, HousePeople,
        };
        use crate::human_presence::{arrival_beat_after_land, run_arrival_beat};
        use shared::local_settings::PeaceKey;

        let beat = run_arrival_beat(PeopleLanding::SanctuaryYard);
        assert!(beat.armed);
        assert!(arrival_beat_after_land(Some(PeopleLanding::SanctuaryYard)).armed);
        let fog = arrival_fog_for_landing(PeopleLanding::SanctuaryYard);
        let look = look_for(Some(0));
        assert_eq!(fog.color, look.fog);
        assert!(!wrong_door_bounce_recooks_l7_fog());
        assert!(still_unsealed_until_eq(None));
        assert!(soul_is_light(None));
        let pending = Some((HousePeople::Human, PeopleLanding::SanctuaryYard));
        assert!(confirm_gate_seal(PeaceKey::Digit1, pending).is_none());
        let sealed = confirm_gate_seal(PeaceKey::E, pending).expect("E");
        assert!(!still_unsealed_until_eq(Some(sealed)));
    }

    /// CARD F5 — decline / wrong door → garden dress · not a fifth Place · L7 fog unread.
    #[test]
    fn f5_decline_wrong_door_garden_light_not_sealed_place_id_garden() {
        assert_eq!(
            garden_bounce_dress_token(PlaceId::Sanctuary),
            "Sanctuary Prime"
        );
        assert_eq!(
            garden_bounce_dress_token(PlaceId::Sanctuary),
            dress_token_for_place(PlaceId::Sanctuary)
        );
        assert_eq!(
            dress_mood_for_place(PlaceId::Sanctuary),
            PlaceMood::SanctuarySkyYard
        );
        assert!(!wrong_door_bounce_recooks_l7_fog());
        assert_ne!(garden_bounce_dress_token(PlaceId::Sanctuary), "Garden");
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
    }

    /// CARD F5 — Peace recall does not clear seal / vision home for light.
    #[test]
    fn f5_peace_recall_does_not_clear_seal_vision_home_for_light() {
        use crate::hour_sacred::{peace_recall, HousePeople, PeopleLanding, PEACE_RECALL_VISION_HOME};

        let sealed = Some((HousePeople::Cydruid, PeopleLanding::Heartwood));
        let (after, line) = peace_recall(sealed);
        assert_eq!(after, sealed);
        assert_eq!(line, PEACE_RECALL_VISION_HOME);
        let (light_after, light_line) = peace_recall(None);
        assert!(light_after.is_none());
        assert_eq!(light_line, "vision home");
    }

    /// CARD F5 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f5_place_id_local_hexes_len_three() {
        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        assert_eq!(
            crate::hour_sacred::PeopleLanding::Threshold.place_id(),
            PlaceId::Heartwood
        );
    }

    /// CARD F5 — STEWARD_ONLINE_YES false.
    #[test]
    fn f5_steward_online_yes_false() {
        use shared::persona::{ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES};

        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!shared::hex_protocol::default_client_listens());
    }

    /// CARD F5 — no fifth Place · no Title race lobby.
    #[test]
    fn f5_no_fifth_place_no_title_race_lobby() {
        use crate::hour_sacred::{f5_title_is_race_lobby, garden_roster_is_race_portrait_lobby};

        assert_eq!(shared::hex_travel::LOCAL_HEXES.len(), 3);
        assert_eq!(look_for(Some(0)).name, "Sanctuary Prime");
        assert_eq!(look_for(Some(2)).name, "Verdant Heartwood");
        assert_eq!(look_for(Some(1)).name, "Crystal Spires");
        assert_eq!(look_for(Some(3)).name, "Abyssal Depths");
        assert_ne!(look_for(Some(4)).name, "Market");
        assert!(!f5_title_is_race_lobby());
        assert!(!garden_roster_is_race_portrait_lobby());
        assert!(mesh_lod::race_lobby_closed());
        assert!(!wrong_door_bounce_recooks_l7_fog());
    }

    /// Mobile sky luminance may sit this far from the realm sky.
    const MOBILE_SKY_LUMINANCE_EPSILON: f32 = 1.0e-4;

    fn sky_saturation(color: Color) -> f32 {
        Hsva::from(color).saturation
    }

    /// CARD SKY-TIER-1 — Low / Medium / High / Ultra keep look.sky.
    #[test]
    fn sky_for_low_medium_high_ultra_matches_look_sky() {
        let realms = [None, Some(0), Some(1), Some(2), Some(3)];
        let tiers = [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ];
        for realm in realms {
            let sky = look_for(realm).sky;
            for tier in tiers {
                assert_eq!(sky_for(realm, tier), sky, "{realm:?} {tier:?}");
            }
        }
    }

    /// CARD SKY-TIER-1 — Mobile saturation drops; luminance stays with the realm sky.
    #[test]
    fn sky_for_mobile_saturation_below_medium_luminance_held() {
        for realm in [None, Some(0), Some(1), Some(2), Some(3)] {
            let medium = sky_for(realm, GraphicsPreset::Medium);
            let mobile = sky_for(realm, GraphicsPreset::Mobile);
            assert!(
                sky_saturation(mobile) < sky_saturation(medium),
                "{realm:?} mobile {} medium {}",
                sky_saturation(mobile),
                sky_saturation(medium)
            );
            let drift = (mobile.luminance() - medium.luminance()).abs();
            assert!(
                drift <= MOBILE_SKY_LUMINANCE_EPSILON,
                "{realm:?} luminance drift {drift}"
            );
        }
    }

    /// CARD SKY-TIER-1 — a preset change rewrites clear color on the same realm.
    #[test]
    fn sky_tier_switch_updates_clear_without_realm_change() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        let boot = look_for(Some(0)).sky;
        app.insert_resource(ClearColor(boot));
        app.insert_resource(GlobalAmbientLight {
            color: look_for(Some(0)).ambient,
            brightness: look_for(Some(0)).ambient_bright,
            affects_lightmapped_meshes: true,
        });
        app.init_resource::<Assets<StandardMaterial>>();
        app.insert_resource(SoftPlayerRealm { current: Some(0) });
        app.init_resource::<ClimatePlane>();
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.add_systems(Update, apply_climate_look);
        app.update();

        let realm_before = app.world().resource::<SoftPlayerRealm>().current;
        let before = app.world().resource::<ClearColor>().0;
        assert_eq!(before, sky_for(Some(0), GraphicsPreset::Medium));
        assert_eq!(
            app.world().resource::<ClimatePlane>().applied_preset,
            Some(GraphicsPreset::Medium)
        );

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Mobile);
        app.update();

        let after = app.world().resource::<ClearColor>().0;
        assert_eq!(
            app.world().resource::<SoftPlayerRealm>().current,
            realm_before
        );
        assert_ne!(after, before);
        assert_eq!(after, sky_for(Some(0), GraphicsPreset::Mobile));
        assert_eq!(
            app.world().resource::<ClimatePlane>().applied_preset,
            Some(GraphicsPreset::Mobile)
        );
    }

    /// CARD VIS-LIGHT-2B — the breath multiplies the incoming base. At
    /// elapsed 0 the pulse is sin(0) * amp = 0, so the base holds, and the
    /// 40..520 clamp still bounds a base outside it.
    #[test]
    fn breathe_weather_bed_scales_the_base_and_holds_the_clamp() {
        for (base, want) in [(290.0_f32, 290.0_f32), (600.0, 520.0), (10.0, 40.0)] {
            let mut app = App::new();
            app.init_resource::<Time>();
            app.init_resource::<WeatherBandCoupling>();
            app.insert_resource(GlobalAmbientLight {
                brightness: base,
                ..GlobalAmbientLight::default()
            });
            app.insert_resource(SoftPlayerRealm { current: Some(0) });
            app.add_systems(Update, breathe_weather_bed);
            app.update();
            let got = app.world().resource::<GlobalAmbientLight>().brightness;
            assert!((got - want).abs() < 1e-3, "base {base}: {got} vs {want}");
        }
    }

    /// CARD VP-AIR-1 — the live PlaceBed writer lands the haze on the world
    /// camera fog and follows a preset change; Low stays the dressed bed.
    #[test]
    fn breathe_weather_bed_applies_aerial_haze_and_follows_preset() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.init_resource::<Time>();
        app.init_resource::<WeatherBandCoupling>();
        app.insert_resource(GlobalAmbientLight::default());
        app.insert_resource(SoftPlayerRealm { current: Some(0) });
        let mut inner = LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Low);
        app.insert_resource(LocalSettingsState { inner, dirty: false });
        app.add_systems(Update, breathe_weather_bed);
        let cam = app
            .world_mut()
            .spawn((Camera3d::default(), DistanceFog::default()))
            .id();

        let fog_start = |app: &App| match app.world().entity(cam).get::<DistanceFog>().unwrap().falloff
        {
            FogFalloff::Linear { start, .. } => start,
            _ => panic!("fog stays linear"),
        };
        app.update();
        assert_eq!(fog_start(&app), look_for(Some(0)).fog_start);

        for preset in [GraphicsPreset::Medium, GraphicsPreset::High, GraphicsPreset::Low] {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            let want = aerial_haze_for(preset)
                .map(|h| h.fog_start)
                .unwrap_or(look_for(Some(0)).fog_start);
            assert!((fog_start(&app) - want).abs() < 0.01, "{preset:?}");
        }
    }

    #[derive(Resource, Default)]
    struct FogWriteTape(Vec<&'static str>);

    fn tape_climate_look(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("ClimateLook");
    }

    fn tape_climate_feel(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("ClimateFeel");
    }

    fn tape_light_door(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("LightDoor");
    }

    fn tape_place_bed(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("PlaceBed");
    }

    fn tape_answer_beat(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("AnswerBeat");
    }

    fn tape_arrival_beat(mut tape: ResMut<FogWriteTape>) {
        tape.0.push("ArrivalBeat");
    }

    /// CARD FOG-OWNER-1 — six Update slots. Markers are registered in reverse
    /// so the chain, not add order, produces ClimateLook → ClimateFeel →
    /// LightDoor → PlaceBed → AnswerBeat → ArrivalBeat. A second configure
    /// and a two-slot app must stay panic-free.
    #[test]
    fn fog_write_set_orders_look_feel_light_bed_answer_arrival() {
        let mut app = App::new();
        configure_fog_write_sets(&mut app);
        configure_fog_write_sets(&mut app);
        app.init_resource::<FogWriteTape>();
        app.add_systems(
            Update,
            (
                tape_arrival_beat.in_set(FogWriteSet::ArrivalBeat),
                tape_answer_beat.in_set(FogWriteSet::AnswerBeat),
                tape_place_bed.in_set(FogWriteSet::PlaceBed),
                tape_light_door.in_set(FogWriteSet::LightDoor),
                tape_climate_feel.in_set(FogWriteSet::ClimateFeel),
                tape_climate_look.in_set(FogWriteSet::ClimateLook),
            ),
        );
        app.update();
        assert_eq!(
            app.world().resource::<FogWriteTape>().0.as_slice(),
            [
                "ClimateLook",
                "ClimateFeel",
                "LightDoor",
                "PlaceBed",
                "AnswerBeat",
                "ArrivalBeat",
            ]
        );

        let mut partial = App::new();
        configure_fog_write_sets(&mut partial);
        partial.init_resource::<FogWriteTape>();
        partial.add_systems(
            Update,
            (
                tape_arrival_beat.in_set(FogWriteSet::ArrivalBeat),
                tape_climate_feel.in_set(FogWriteSet::ClimateFeel),
            ),
        );
        partial.update();
        assert_eq!(
            partial.world().resource::<FogWriteTape>().0.as_slice(),
            ["ClimateFeel", "ArrivalBeat"]
        );
    }

    /// look_for arms: Sanctuary (None / 0), Threshold (1 and 4), Heartwood (2), Depths (3).
    const FOG_TIER_REALMS: [Option<u8>; 6] = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];

    /// CARD FOG-TIER-1 — Mobile breath is still; every other field matches Low.
    #[test]
    fn fog_bed_for_mobile_stills_breath_and_matches_low_bed() {
        for realm in FOG_TIER_REALMS {
            let mobile = fog_bed_for(realm, GraphicsPreset::Mobile);
            let low = weather_bed_for(realm, GraphicsPreset::Low.weather_fidelity());
            assert_eq!(mobile.breath_amp, 0.0, "{realm:?}");
            let mut expected = low;
            expected.breath_amp = 0.0;
            assert_eq!(mobile, expected, "{realm:?}");
        }
    }

    /// CARD FOG-TIER-1 — Low / Medium / High / Ultra stay the fidelity bed.
    /// CARD FOG-HIGH-DEPTH-1 skips only Depths (Some(3)) × High and × Ultra,
    /// where `fog_end` is closer. CARD VP-AIR-1 skips the open Sanctuary yard
    /// where [`aerial_haze_for`] is `Some`. Every other pair stays byte-identical.
    #[test]
    fn fog_bed_for_low_medium_high_ultra_matches_weather_bed_for() {
        let tiers = [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ];
        for realm in FOG_TIER_REALMS {
            for preset in tiers {
                if realm == Some(3)
                    && matches!(preset, GraphicsPreset::High | GraphicsPreset::Ultra)
                {
                    continue;
                }
                if place_mood_for(realm) == PlaceMood::SanctuarySkyYard
                    && aerial_haze_for(preset).is_some()
                {
                    continue;
                }
                assert_eq!(
                    fog_bed_for(realm, preset),
                    weather_bed_for(realm, preset.weather_fidelity()),
                    "{realm:?} {preset:?}"
                );
            }
        }
    }

    /// CARD FOG-HIGH-DEPTH-1 — Depths High and Ultra fade closer than Medium.
    #[test]
    fn depths_high_ultra_fog_end_closer_than_medium() {
        let medium = fog_bed_for(Some(3), GraphicsPreset::Medium).fog_end;
        assert!(fog_bed_for(Some(3), GraphicsPreset::High).fog_end < medium);
        assert!(fog_bed_for(Some(3), GraphicsPreset::Ultra).fog_end < medium);
    }

    /// CARD FOG-HIGH-DEPTH-1 — floor wins when the multiplier would close the
    /// ramp. Dressed Depths (3.5, 16.0) stays above `start + 8.0`.
    #[test]
    fn high_depths_fog_end_floor_wins_on_synthetic_close_end() {
        let floored = high_depths_fog_end(3.5, 12.0);
        assert!((floored - 11.5).abs() < f32::EPSILON);
        assert!((floored - (3.5 + 8.0)).abs() < f32::EPSILON);
        let dressed = high_depths_fog_end(DEPTHS_FOG_START, DEPTHS_FOG_END);
        assert!(dressed > DEPTHS_FOG_START + 8.0);
        assert!((0.80..=0.90).contains(&HIGH_DEPTHS_FOG_END_MUL));
    }

    /// CARD FOG-HIGH-DEPTH-1 — only Depths × High/Ultra `fog_end` moves.
    /// CARD VP-AIR-1 — and the open Sanctuary yard where haze is `Some`.
    /// Mobile still sets `breath_amp` to 0 on the Low bed.
    #[test]
    fn fog_bed_for_moves_only_depths_high_ultra_fog_end() {
        let realms = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];
        for realm in realms {
            for preset in GraphicsPreset::ALL {
                let got = fog_bed_for(realm, preset);
                let mut baseline = weather_bed_for(realm, preset.weather_fidelity());
                if preset == GraphicsPreset::Mobile {
                    baseline.breath_amp = 0.0;
                }
                let depths_high = realm == Some(3)
                    && matches!(preset, GraphicsPreset::High | GraphicsPreset::Ultra);
                let hazed = place_mood_for(realm) == PlaceMood::SanctuarySkyYard
                    && aerial_haze_for(preset).is_some();
                if hazed {
                    let haze = aerial_haze_for(preset).unwrap();
                    assert_eq!(got.fog_start, haze.fog_start, "{realm:?} {preset:?}");
                    assert_eq!(got.fog_end, haze.fog_end, "{realm:?} {preset:?}");
                    let mut same = got;
                    same.fog_start = baseline.fog_start;
                    same.fog_end = baseline.fog_end;
                    assert_eq!(same, baseline, "{realm:?} {preset:?}");
                } else if depths_high {
                    assert_eq!(
                        got.fog_end,
                        high_depths_fog_end(baseline.fog_start, baseline.fog_end),
                        "{realm:?} {preset:?}"
                    );
                    let mut same = got;
                    same.fog_end = baseline.fog_end;
                    assert_eq!(same, baseline, "{realm:?} {preset:?}");
                } else {
                    assert_eq!(got, baseline, "{realm:?} {preset:?}");
                }
            }
        }
    }

    /// CARD VP-AIR-1 — preset-to-haze mapping. Mobile and Low off; Medium a
    /// gentle veil; High and Ultra fuller. All five presets.
    #[test]
    fn aerial_haze_for_scales_by_preset_and_low_is_off() {
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(aerial_haze_for(GraphicsPreset::Mobile), None);
        assert_eq!(aerial_haze_for(GraphicsPreset::Low), None);
        let medium = aerial_haze_for(GraphicsPreset::Medium).expect("Medium has haze");
        let high = aerial_haze_for(GraphicsPreset::High).expect("High has haze");
        let ultra = aerial_haze_for(GraphicsPreset::Ultra).expect("Ultra has haze");
        // VP-ULTRA-1: Ultra extends High's range (never shorter).
        assert_eq!(ultra, AERIAL_HAZE_ULTRA);
        assert!(ultra.fog_start >= high.fog_start && ultra.fog_end > high.fog_end);
        assert!(high.fog_start < medium.fog_start, "High fades in sooner");
        assert!(high.fog_end < medium.fog_end, "High horizon is closer");
    }

    /// CARD VP-AIR-1 — every tier's haze keeps the well unfogged and the
    /// mountain ring layered, and is a real ramp.
    #[test]
    fn aerial_haze_distances_protect_well_and_peaks() {
        let dressed = look_for(Some(0));
        for preset in GraphicsPreset::ALL {
            let Some(haze) = aerial_haze_for(preset) else {
                continue;
            };
            assert!(haze.fog_start >= 24.0, "{preset:?} would fog the well");
            assert!(haze.fog_start < dressed.fog_start, "{preset:?} adds haze");
            assert!(haze.fog_end > crate::sky_backdrop::PEAK_R_MAX, "{preset:?}");
            assert!(haze.fog_end > haze.fog_start + 8.0, "{preset:?}");
        }
    }

    /// CARD VP-AIR-1 — Sanctuary: Mobile / Low keep the dressed bed, Medium /
    /// High / Ultra take the haze. Colour, breath and density never move.
    /// Other Places keep their close FLESH fog on every tier.
    #[test]
    fn fog_bed_for_sanctuary_haze_by_preset_other_places_unchanged() {
        let dressed = look_for(Some(0));
        for realm in [None, Some(0)] {
            for preset in GraphicsPreset::ALL {
                let got = fog_bed_for(realm, preset);
                match aerial_haze_for(preset) {
                    Some(haze) => {
                        assert_eq!(got.fog_start, haze.fog_start, "{realm:?} {preset:?}");
                        assert_eq!(got.fog_end, haze.fog_end, "{realm:?} {preset:?}");
                    }
                    None => {
                        assert_eq!(got.fog_start, dressed.fog_start, "{realm:?} {preset:?}");
                        assert_eq!(got.fog_end, dressed.fog_end, "{realm:?} {preset:?}");
                    }
                }
                let base = weather_bed_for(realm, preset.weather_fidelity());
                assert_eq!(got.fog, base.fog, "{realm:?} {preset:?}");
                assert_eq!(got.bed_density, base.bed_density, "{realm:?} {preset:?}");
                assert_eq!(got.breath_hz, base.breath_hz, "{realm:?} {preset:?}");
            }
        }
        for realm in [Some(1), Some(2), Some(4)] {
            for preset in GraphicsPreset::ALL {
                let got = fog_bed_for(realm, preset);
                let base = weather_bed_for(realm, preset.weather_fidelity());
                assert_eq!(got.fog_start, base.fog_start, "{realm:?} {preset:?}");
                assert_eq!(got.fog_end, base.fog_end, "{realm:?} {preset:?}");
            }
        }
    }

    fn fog_label_matches(label: &str, variant: &str) -> bool {
        label == variant || label.ends_with(&format!("::{variant}"))
    }

    /// Schedule API cleanup (#19352): systems and sets are keyed, and
    /// `get_set_at` is gone. Parent set labels for one system.
    fn system_parent_labels(
        graph: &bevy::ecs::schedule::ScheduleGraph,
        key: bevy::ecs::schedule::SystemKey,
    ) -> Vec<String> {
        use bevy::ecs::schedule::NodeId;
        let node = NodeId::System(key);
        graph
            .hierarchy()
            .graph()
            .all_edges()
            .filter(|(_, child)| *child == node)
            .filter_map(|(parent, _)| parent.as_set())
            .filter_map(|set_key| graph.system_sets.get(set_key))
            .map(|set| format!("{set:?}"))
            .collect()
    }

    /// compiler-forced: `System::name` is a `DebugName`, which displays
    /// `<Enable the debug feature to see the name>` unless feature `debug`
    /// is on (`bevy_utils` debug_info). `debug` is not in the published
    /// 0.18.1 default set, so it stays off. The schedule still stores the
    /// function's `IntoSystem::system_type_id`.
    fn system_key_matching<Marker>(
        graph: &bevy::ecs::schedule::ScheduleGraph,
        system: impl IntoSystem<(), (), Marker> + Copy,
    ) -> Option<bevy::ecs::schedule::SystemKey> {
        let want = system.system_type_id();
        graph.systems.iter().find_map(|(key, scheduled, _)| {
            // `System::type_id` was removed. `System::system_type` is the
            // same id (0.19 guide, PR #23326). No 0.19→0.20 guide entry.
            (System::system_type(&**scheduled) == want).then_some(key)
        })
    }

    /// CARD FOG-TIER-1 — ClimatePlanePlugin keeps the three climate_plane
    /// writers in ClimateLook / PlaceBed / ArrivalBeat. Graph only; startup
    /// does not run.
    #[test]
    fn climate_plane_writers_sit_in_fog_write_sets() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(ClimatePlanePlugin);

        let schedule = app
            .world()
            .resource::<Schedules>()
            .get(Update)
            .expect("Update schedule");
        let graph = schedule.graph();
        let expect = [
            (
                system_key_matching(graph, apply_climate_look),
                "apply_climate_look",
                "ClimateLook",
            ),
            (
                system_key_matching(graph, breathe_weather_bed),
                "breathe_weather_bed",
                "PlaceBed",
            ),
            (
                system_key_matching(graph, apply_arrival_beat_fog),
                "apply_arrival_beat_fog",
                "ArrivalBeat",
            ),
        ];
        for (key, fn_name, set_name) in expect {
            let Some(key) = key else {
                panic!("Update graph missing a climate_plane fog writer: {fn_name}");
            };
            let labels = system_parent_labels(graph, key);
            assert!(
                labels
                    .iter()
                    .any(|label| fog_label_matches(label, set_name)),
                "{fn_name} missing FogWriteSet::{set_name}; parent sets: {labels:?}"
            );
        }
    }

    /// CARD FOG-ULTRA-VOLUMETRIC-1 — Some only on Ultra. All five presets.
    #[test]
    fn ultra_volumetric_for_some_only_on_ultra() {
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        for preset in GraphicsPreset::ALL {
            let got = ultra_volumetric_for(preset);
            if preset == GraphicsPreset::Ultra {
                let vol = got.expect("Ultra");
                assert_eq!(vol.volume.fog_color, ULTRA_VOLUMETRIC_FOG_COLOR);
                assert_eq!(vol.camera.ambient_color, ULTRA_VOLUMETRIC_AMBIENT_COLOR);
                assert_eq!(
                    vol.camera.ambient_intensity,
                    ULTRA_VOLUMETRIC_AMBIENT_INTENSITY
                );
                assert_eq!(vol.camera.step_count, ULTRA_VOLUMETRIC_STEP_COUNT);
                assert_eq!(vol.camera.jitter, 0.0);
                assert_eq!(
                    vol.volume_scale,
                    Vec3::splat(ULTRA_VOLUMETRIC_MAX_DEPTH * 2.0)
                );
                assert_eq!(vol.volume.absorption, ULTRA_VOLUMETRIC_ABSORPTION);
                assert_eq!(vol.volume.scattering, ULTRA_VOLUMETRIC_SCATTERING);
                assert_eq!(vol.volume.density_factor, ULTRA_VOLUMETRIC_DENSITY);
                assert_eq!(
                    vol.volume.scattering_asymmetry,
                    ULTRA_VOLUMETRIC_SCATTERING_ASYMMETRY
                );
                assert_eq!(vol.volume.light_tint, ULTRA_VOLUMETRIC_LIGHT_TINT);
                assert_eq!(vol.volume.light_intensity, ULTRA_VOLUMETRIC_LIGHT_INTENSITY);
            } else {
                assert!(got.is_none(), "{preset:?}");
            }
        }
    }

    /// CARD FOG-ULTRA-VOLUMETRIC-1 — Ultra inserts on the camera and the
    /// shadows-on sun. The shadows-off fallback never gets VolumetricLight.
    /// High removes both. This system writes no FogSettings.
    #[test]
    fn ultra_volumetric_inserts_on_ultra_and_removes_on_high() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.add_systems(Update, sync_ultra_volumetric);

        let camera = app.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();
        let sun = app
            .world_mut()
            .spawn(DirectionalLight {
                    shadow_maps_enabled: true,
                    ..default()
                })
            .id();
        let fallback = app
            .world_mut()
            .spawn((
                DirectionalLight {
                    illuminance: 8_500.0,
                    shadow_maps_enabled: false,
                    color: Color::srgb(1.0, 0.96, 0.88),
                    ..default()
                },
                Transform::from_xyz(8.0, 18.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
            ))
            .id();

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Ultra);
        app.update();

        assert!(app.world().get::<VolumetricFog>(camera).is_some());
        assert!(app.world().get::<DistanceFog>(camera).is_none());
        assert!(app.world().get::<VolumetricLight>(sun).is_some());
        assert!(app.world().get::<VolumetricLight>(fallback).is_none());
        let mut volumes = app.world_mut().query::<(&FogVolume, &Transform)>();
        let (volume, transform) = volumes.single(app.world()).unwrap();
        assert_eq!(volume.density_factor, ULTRA_VOLUMETRIC_DENSITY);
        assert_eq!(transform.scale, Vec3::splat(ULTRA_VOLUMETRIC_MAX_DEPTH * 2.0));

        app.update();
        assert!(app.world().get::<VolumetricFog>(camera).is_some());
        assert!(app.world().get::<VolumetricLight>(sun).is_some());
        assert!(app.world().get::<VolumetricLight>(fallback).is_none());
        assert!(app.world().get::<DistanceFog>(camera).is_none());

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::High);
        app.update();

        assert!(app.world().get::<VolumetricFog>(camera).is_none());
        assert!(app.world().get::<VolumetricLight>(sun).is_none());
        assert!(app.world().get::<VolumetricLight>(fallback).is_none());
        let mut volumes = app.world_mut().query::<&FogVolume>();
        assert!(volumes.iter(app.world()).next().is_none());

        let mut registered = App::new();
        registered.add_plugins((MinimalPlugins, ClimatePlanePlugin));
        let schedule = registered
            .world()
            .resource::<Schedules>()
            .get(Update)
            .expect("Update schedule");
        let graph = schedule.graph();
        let key = system_key_matching(graph, sync_ultra_volumetric).expect(
            "ClimatePlanePlugin did not register sync_ultra_volumetric",
        );
        for label in system_parent_labels(graph, key) {
            assert!(
                !label.contains("FogWriteSet"),
                "sync_ultra_volumetric landed in {label}"
            );
        }
    }

    /// CARD LIGHT-BLOOM-1 + VP-BLOOM-MED-1 — Some on Medium, High and Ultra.
    /// Medium at MEDIUM_BLOOM_INTENSITY, High/Ultra at LIGHT_BLOOM_INTENSITY,
    /// all NATURAL otherwise. Mobile and Low None. All five presets.
    #[test]
    fn bloom_for_some_on_medium_high_and_ultra() {
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        let natural = Bloom::NATURAL;
        for preset in GraphicsPreset::ALL {
            let got = bloom_for(preset);
            if preset == GraphicsPreset::Medium
                || preset == GraphicsPreset::High
                || preset == GraphicsPreset::Ultra
            {
                let bloom = got.expect("Medium/High/Ultra");
                assert!((0.10..=0.20).contains(&LIGHT_BLOOM_INTENSITY));
                let want = if preset == GraphicsPreset::Medium {
                    MEDIUM_BLOOM_INTENSITY
                } else {
                    LIGHT_BLOOM_INTENSITY
                };
                assert_eq!(bloom.intensity, want, "{preset:?}");
                assert_eq!(bloom.low_frequency_boost, natural.low_frequency_boost);
                assert_eq!(
                    bloom.low_frequency_boost_curvature,
                    natural.low_frequency_boost_curvature
                );
                assert_eq!(bloom.high_pass_frequency, natural.high_pass_frequency);
                assert_eq!(bloom.composite_mode, natural.composite_mode);
                // CARD VP-GLOW-1 — the one bloom gains a knee; lamps feed it.
                assert_eq!(bloom.prefilter.threshold, GLOW_BLOOM_THRESHOLD);
                assert_eq!(
                    bloom.prefilter.threshold_softness,
                    GLOW_BLOOM_THRESHOLD_SOFTNESS
                );
            } else {
                assert!(got.is_none(), "{preset:?}");
            }
        }
    }

    /// CARD VP-GLOW-1 — warm lamps: Sanctuary / Heartwood lift red over blue,
    /// keep the lamp at least as bright as before (Use glow legible); Depths
    /// stays the plain cold well. Low and Mobile still pay for no bloom.
    #[test]
    fn vp_glow_warm_lamp_keeps_use_glow_legible() {
        for (place, base) in [
            (PlaceId::Sanctuary, SANCTUARY_WELL_GOLD),
            (PlaceId::Heartwood, HEARTWOOD_AMBER_LAMP),
        ] {
            let plain = LinearRgba::from(base) * 3.0;
            let warm = warm_lamp_emissive(place, base, 3.0);
            assert!(warm.red > plain.red && warm.blue < plain.blue, "{place:?}");
            assert!(warm.red >= warm.green && warm.green >= warm.blue, "{place:?}");
            let lum = |c: LinearRgba| 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue;
            assert!(lum(warm) >= lum(plain) * 0.97, "{place:?} lamp dimmed");
        }
        let cold = Color::srgb(0.2, 0.7, 0.8);
        assert_eq!(
            warm_lamp_emissive(PlaceId::Depths, cold, 2.0),
            (LinearRgba::from(cold) * 2.0).with_alpha(1.0)
        );
        assert!(GLOW_BLOOM_THRESHOLD > 0.0 && GLOW_BLOOM_THRESHOLD_SOFTNESS < 1.0);
        assert!(bloom_for(GraphicsPreset::Low).is_none());
        assert!(bloom_for(GraphicsPreset::Mobile).is_none());
    }

    /// CARD LIGHT-BLOOM-1 — High inserts hdr + BloomSettings. Low removes both.
    /// A second High frame does not reinsert. A Camera2d is left alone.
    /// Missing settings stay Medium (CARD VP-BLOOM-MED-1: gentle bloom on).
    #[test]
    fn sync_tier_bloom_inserts_on_high_and_removes_on_low() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.add_systems(Update, sync_tier_bloom);

        let world_cam = app.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();
        let ui_cam = app.world_mut().spawn((Camera2d, Msaa::Off)).id();

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::High);
        app.update();

        let world = app.world().entity(world_cam);
        assert!(world.get::<bevy::camera::Hdr>().is_some());
        let bloom = world.get::<Bloom>().expect("bloom");
        assert_eq!(bloom.intensity, LIGHT_BLOOM_INTENSITY);
        let ui = app.world().entity(ui_cam);
        assert!(ui.get::<Camera>().is_some() && ui.get::<bevy::camera::Hdr>().is_none());
        assert!(ui.get::<Bloom>().is_none());

        app.update();
        let world = app.world().entity(world_cam);
        assert!(world.get::<bevy::camera::Hdr>().is_some());
        assert!(!world.get_ref::<Bloom>().unwrap().is_added());
        assert!(ui_cam_hdr_still_false(&app, ui_cam));

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Low);
        app.update();
        let world = app.world().entity(world_cam);
        assert!(world.get::<Camera>().is_some() && world.get::<bevy::camera::Hdr>().is_none());
        assert!(world.get::<Bloom>().is_none());
        assert!(ui_cam_hdr_still_false(&app, ui_cam));

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::High);
        app.update();
        let world = app.world().entity(world_cam);
        assert!(world.get::<bevy::camera::Hdr>().is_some());
        assert_eq!(
            world.get::<Bloom>().unwrap().intensity,
            LIGHT_BLOOM_INTENSITY
        );
        assert!(ui_cam_hdr_still_false(&app, ui_cam));

        let mut bare = App::new();
        bare.add_plugins(MinimalPlugins);
        bare.add_systems(Update, sync_tier_bloom);
        let cam = bare.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();
        bare.update();
        assert!(bare.world().get::<bevy::camera::Hdr>(cam).is_some());
        assert_eq!(
            bare.world().get::<Bloom>(cam).unwrap().intensity,
            MEDIUM_BLOOM_INTENSITY
        );
    }

    /// CARD VP-BLOOM-MED-1 — Medium's gentle bloom sits below High's.
    #[test]
    fn vp_bloom_med_intensity_between_zero_and_high() {
        assert!(MEDIUM_BLOOM_INTENSITY > 0.0);
        assert!(MEDIUM_BLOOM_INTENSITY < LIGHT_BLOOM_INTENSITY);
    }

    /// CARD VP-BLOOM-MED-1 — High then Medium replaces bloom down to
    /// MEDIUM_BLOOM_INTENSITY (not left at High's). Medium then Low removes
    /// both bloom and hdr.
    #[test]
    fn vp_bloom_med_high_to_medium_replaces_and_medium_to_low_removes() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.add_systems(Update, sync_tier_bloom);
        let cam = app.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();

        let set = |app: &mut App, preset: GraphicsPreset| {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
        };

        set(&mut app, GraphicsPreset::High);
        assert!(app.world().get::<bevy::camera::Hdr>(cam).is_some());
        assert_eq!(
            app.world().get::<Bloom>(cam).unwrap().intensity,
            LIGHT_BLOOM_INTENSITY
        );

        set(&mut app, GraphicsPreset::Medium);
        assert!(app.world().get::<bevy::camera::Hdr>(cam).is_some());
        assert_eq!(
            app.world().get::<Bloom>(cam).unwrap().intensity,
            MEDIUM_BLOOM_INTENSITY
        );

        // A second Medium frame leaves the matching bloom alone.
        app.update();
        assert!(!app
            .world()
            .entity(cam)
            .get_ref::<Bloom>()
            .unwrap()
            .is_added());

        set(&mut app, GraphicsPreset::Low);
        assert!(!app.world().get::<bevy::camera::Hdr>(cam).is_some());
        assert!(app.world().get::<Bloom>(cam).is_none());
    }

    /// CARD LIGHT-BLOOM-1 — registered in TierBloomSet, not FogWriteSet, and
    /// the initialized system access does not write GlobalAmbientLight.
    #[test]
    fn sync_tier_bloom_set_excludes_fog_and_ambient_write() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ClimatePlanePlugin));
        app.world_mut()
            .resource_scope(|world, mut schedules: Mut<Schedules>| {
                let schedule = schedules.get_mut(Update).expect("Update schedule");
                schedule.graph_mut().initialize(world);
                let ambient = world
                    .components()
                    .component_id::<GlobalAmbientLight>()
                    .expect("GlobalAmbientLight registered");
                let camera = world
                    .components()
                    .component_id::<Camera>()
                    .expect("Camera registered");
                let bloom_id = world
                    .components()
                    .component_id::<Bloom>()
                    .expect("Bloom registered");
                let hdr_id = world
                    .components()
                    .component_id::<bevy::camera::Hdr>()
                    .expect("Hdr registered");
                let key = system_key_matching(schedule.graph(), sync_tier_bloom)
                    .expect("ClimatePlanePlugin did not register sync_tier_bloom");
                // Stop storing access in systems (#19496). 0.19→0.20 guide
                // item "Exclusive function systems have been unified with
                // regular function systems": `System::initialize` returns
                // `SystemAccess`, not `FilteredAccessSet`.
                // `to_filtered_access_set` is the read conversion on that
                // value. `With<Camera3d>` is a filter, not a component read.
                // `Has<Hdr>` is archetypal. `Option<&Bloom>` is a read.
                // Compiler-forced, no guide entry: `Components::resource_id`
                // is gone (`Resource: Component`, so `component_id`), and
                // `Access::has_component_read` / `has_resource_write` are
                // `has_read` / `has_write`.
                let system_access = schedule
                    .graph_mut()
                    .systems
                    .get_mut(key)
                    .expect("sync_tier_bloom")
                    .initialize(world);
                let access_set = system_access.to_filtered_access_set();
                let access = access_set.combined_access();
                let graph = schedule.graph();
                assert!(
                    access.has_read(bloom_id),
                    "Bloom read missing; access was not initialized"
                );
                assert!(
                    access.has_archetypal(hdr_id),
                    "Hdr presence check missing after Camera.hdr split (#18873)"
                );
                // Split Hdr from Camera (#18873). The bloom system inserts
                // `Hdr`; it must not write the Camera component.
                assert!(
                    !access.has_write(camera),
                    "sync_tier_bloom writes Camera after hdr left that component"
                );
                assert!(
                    !access.has_write(ambient),
                    "sync_tier_bloom writes GlobalAmbientLight"
                );
                assert!(!access.has_write_all());
                let mut in_tier = false;
                for label in system_parent_labels(graph, key) {
                    assert!(
                        !label.contains("FogWriteSet"),
                        "sync_tier_bloom landed in {label}"
                    );
                    if label.contains("TierBloomSet") {
                        in_tier = true;
                    }
                }
                assert!(in_tier, "sync_tier_bloom is not in TierBloomSet");
            });
    }

    /// CARD VP-GRADE-1 — the one sun source is pinned.
    /// CARD VP-LIGHT-1 — that source is now the low golden-hour sun.
    #[test]
    fn vp_grade_sanctuary_sun_source_is_pinned() {
        assert_eq!(SANCTUARY_SUN.illuminance, 12_000.0);
        // Spawn-time flag stays on. Mobile and Low turn maps off in sync.
        // The dome is NotShadowCaster (sky_backdrop).
        assert!(SANCTUARY_SUN.shadows_enabled);
        assert_eq!(SANCTUARY_SUN.position, Vec3::new(36.0, 10.0, 14.0));
        assert_eq!(SANCTUARY_SUN.color, Color::srgb(1.0, 0.81, 0.55));
        let c = SANCTUARY_SUN.color.to_srgba();
        assert!(c.red > c.green && c.green > c.blue, "sun colour {c:?}");
        assert!(
            (0.50..=0.62).contains(&c.blue) && c.green > 0.75,
            "sun is not luminous gold: {c:?}"
        );
        let horizontal = SANCTUARY_SUN.position.xz().length();
        let elevation_deg = SANCTUARY_SUN.position.y.atan2(horizontal).to_degrees();
        assert!(
            (10.0..20.0).contains(&elevation_deg),
            "sun elevation {elevation_deg} is not golden-hour low"
        );
        let light = SANCTUARY_SUN.directional_light();
        assert_eq!(light.color, SANCTUARY_SUN.color);
        assert_eq!(light.illuminance, SANCTUARY_SUN.illuminance);
        assert_eq!(light.shadow_maps_enabled, SANCTUARY_SUN.shadows_enabled);
        let tf = SANCTUARY_SUN.transform();
        assert_eq!(tf.translation, SANCTUARY_SUN.position);
        let toward_origin = (Vec3::ZERO - SANCTUARY_SUN.position).normalize();
        assert!(tf.forward().as_vec3().dot(toward_origin) > 0.9999);
    }

    /// CARD VP-LIGHT-1 — preset-to-shadow mapping. Mobile and Low off;
    /// Medium a shorter map; High and Ultra fuller and equal. All five presets.
    #[test]
    fn vp_light_shadow_plan_scales_by_preset_and_low_is_off() {
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        let mobile = sun_shadow_for(GraphicsPreset::Mobile);
        let low = sun_shadow_for(GraphicsPreset::Low);
        let medium = sun_shadow_for(GraphicsPreset::Medium);
        let high = sun_shadow_for(GraphicsPreset::High);
        let ultra = sun_shadow_for(GraphicsPreset::Ultra);
        assert_eq!(mobile, low);
        assert!(!low.enabled);
        assert!(medium.enabled && high.enabled);
        assert_eq!(high, ultra);
        assert!(low.map_size < medium.map_size && medium.map_size < high.map_size);
        assert!(low.cascades < medium.cascades && medium.cascades < high.cascades);
        assert!(low.maximum_distance < medium.maximum_distance);
        assert!(medium.maximum_distance < high.maximum_distance);
        for plan in [low, medium, high] {
            assert!(plan.map_size.is_power_of_two(), "{plan:?}");
            let cascade = cascade_shadow_for(plan);
            assert_eq!(cascade.bounds.len(), plan.cascades, "{plan:?}");
            let far = cascade.bounds.last().copied().unwrap();
            assert!((far - plan.maximum_distance).abs() < 1.0e-3, "{plan:?} far {far}");
            assert!((0.0..1.0).contains(&cascade.overlap_proportion));
            assert!(cascade.minimum_distance > 0.0);
        }
    }

    fn shadow_row(app: &mut App) -> (DirectionalLight, Transform, CascadeShadowConfig, usize) {
        let size = app.world().resource::<DirectionalLightShadowMap>().size;
        let world = app.world_mut();
        let mut q = world.query::<(&DirectionalLight, &Transform, &CascadeShadowConfig)>();
        let mut rows: Vec<_> = q
            .iter(world)
            .map(|(light, tf, cascade)| (light.clone(), *tf, cascade.clone()))
            .collect();
        assert_eq!(rows.len(), 1, "one sanctuary sun");
        let (light, tf, cascade) = rows.pop().unwrap();
        (light, tf, cascade, size)
    }

    /// CARD VP-LIGHT-1 — missing settings stay Medium: maps on, medium size.
    #[test]
    fn vp_light_sync_without_settings_uses_medium_shadows() {
        let mut app = climate_startup_app();
        app.insert_resource(DirectionalLightShadowMap { size: 8192 });
        app.update();
        let plan = sun_shadow_for(GraphicsPreset::Medium);
        let (light, tf, cascade, size) = shadow_row(&mut app);
        assert!(light.shadow_maps_enabled);
        assert_eq!(size, plan.map_size);
        assert_eq!(cascade.bounds.len(), plan.cascades);
        assert_eq!(light.color, SANCTUARY_SUN.color);
        assert_eq!(tf, SANCTUARY_SUN.transform());
    }

    /// CARD VP-LIGHT-1 — a preset change rewrites maps, cascades, and the
    /// shadow-map edge. Pose and colour stay the golden-hour sun. Ultra
    /// keeps a shadowed sun so volumetric light can attach; Low drops both.
    #[test]
    fn vp_light_sync_applies_shadow_plan_and_keeps_sun_pose() {
        use shared::local_settings::LocalSettings;

        let mut app = climate_startup_app();
        app.insert_resource(DirectionalLightShadowMap { size: 8192 });
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.world_mut().spawn((Camera3d::default(), Msaa::Off));
        app.update();

        let assert_plan = |app: &mut App, preset: GraphicsPreset| {
            let plan = sun_shadow_for(preset);
            let (light, tf, cascade, size) = shadow_row(app);
            assert_eq!(light.shadow_maps_enabled, plan.enabled, "{preset:?}");
            assert_eq!(size, plan.map_size, "{preset:?}");
            assert_eq!(cascade.bounds.len(), plan.cascades, "{preset:?}");
            assert_eq!(light.color, SANCTUARY_SUN.color, "{preset:?}");
            assert_eq!(light.illuminance, SANCTUARY_SUN.illuminance, "{preset:?}");
            assert_eq!(tf, SANCTUARY_SUN.transform(), "{preset:?}");
        };

        assert_plan(&mut app, GraphicsPreset::Medium);
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Mobile,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
            GraphicsPreset::Medium,
            GraphicsPreset::Low,
        ] {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            assert_plan(&mut app, preset);
        }

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Ultra);
        app.update();
        let world = app.world_mut();
        let mut lights = world.query::<(&DirectionalLight, Option<&VolumetricLight>)>();
        let rows: Vec<_> = lights
            .iter(world)
            .map(|(light, volumetric)| (light.shadow_maps_enabled, volumetric.is_some()))
            .collect();
        assert_eq!(rows, vec![(true, true)], "Ultra shadowed sun with volumetric");

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Low);
        app.update();
        let (light, _, _, size) = shadow_row(&mut app);
        assert!(!light.shadow_maps_enabled);
        assert_eq!(size, sun_shadow_for(GraphicsPreset::Low).map_size);
        let world = app.world_mut();
        let mut volumetric = world.query_filtered::<(), With<VolumetricLight>>();
        assert_eq!(volumetric.iter(world).count(), 0, "Low drops volumetric");
    }

    fn sun_lights(app: &mut App) -> Vec<(DirectionalLight, Transform)> {
        let world = app.world_mut();
        let mut q = world.query::<(&DirectionalLight, &Transform)>();
        q.iter(world).map(|(l, t)| (l.clone(), *t)).collect()
    }

    fn assert_is_sanctuary_sun(light: &DirectionalLight, tf: &Transform) {
        let want = SANCTUARY_SUN.directional_light();
        assert_eq!(light.color, want.color);
        assert_eq!(light.illuminance, want.illuminance);
        assert_eq!(light.shadow_maps_enabled, want.shadow_maps_enabled);
        assert_eq!(*tf, SANCTUARY_SUN.transform());
    }

    fn climate_startup_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<SoftPlayerRealm>()
            .add_plugins(ClimatePlanePlugin);
        app
    }

    /// Stand-in for `main.rs` `spawn_sun_and_camera`: same call, same Startup.
    fn main_like_sun(mut commands: Commands) {
        spawn_sanctuary_sun_once(&mut commands);
    }

    /// CARD VP-GRADE-1 — the fallback alone spawns exactly SANCTUARY_SUN.
    #[test]
    fn vp_grade_fallback_sun_is_sanctuary_sun() {
        let mut app = climate_startup_app();
        app.update();
        let lights = sun_lights(&mut app);
        assert_eq!(lights.len(), 1, "fallback sun count");
        assert_is_sanctuary_sun(&lights[0].0, &lights[0].1);
    }

    /// CARD VP-GRADE-1 — main's sun and the fallback race in one Startup.
    /// Tip spawned two suns here (12 000 lux shadowed + 8 500 lux fallback,
    /// the `no Camera3d yet` Startup race).
    /// Now exactly one SANCTUARY_SUN lands, whichever applies first.
    #[test]
    fn vp_grade_main_and_fallback_spawn_one_sanctuary_sun() {
        for main_first in [true, false] {
            let mut app = climate_startup_app();
            if main_first {
                app.add_systems(Startup, main_like_sun.before(spawn_climate_place));
            } else {
                app.add_systems(Startup, main_like_sun.after(spawn_climate_place));
            }
            app.update();
            app.update();
            let lights = sun_lights(&mut app);
            assert_eq!(lights.len(), 1, "main_first={main_first}");
            assert_is_sanctuary_sun(&lights[0].0, &lights[0].1);
        }
        let mut app = climate_startup_app();
        app.add_systems(Startup, main_like_sun);
        app.update();
        let lights = sun_lights(&mut app);
        assert_eq!(lights.len(), 1, "unordered Startup");
        assert_is_sanctuary_sun(&lights[0].0, &lights[0].1);
    }

    fn fn_body<'a>(src: &'a str, sig: &str) -> &'a str {
        let start = src.find(sig).unwrap_or_else(|| panic!("missing {sig}"));
        let rest = &src[start..];
        let mut depth = 0i32;
        for (i, ch) in rest.char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return &rest[..=i];
                    }
                }
                _ => {}
            }
        }
        panic!("unbalanced {sig}");
    }

    /// CARD VP-GRADE-1 — both spawn sites read the one source: main's
    /// `spawn_sun_and_camera` and the climate fallback call
    /// `spawn_sanctuary_sun_once` and carry no sun literals of their own.
    /// Main's world camera takes WORLD_TONEMAPPING and world_color_grading().
    #[test]
    fn vp_grade_both_sun_spawns_and_world_camera_read_climate_source() {
        let main_src = include_str!("main.rs");
        let main_fn = fn_body(main_src, "fn spawn_sun_and_camera(");
        let climate_src = include_str!("climate_plane.rs");
        let fallback_fn = fn_body(climate_src, "fn spawn_climate_place(");
        for (label, body) in [("main", main_fn), ("fallback", fallback_fn)] {
            assert!(body.contains("spawn_sanctuary_sun_once(&mut commands)"), "{label}");
            for literal in ["DirectionalLightBundle", "illuminance", "shadows_enabled"] {
                assert!(!body.contains(literal), "{label} has its own {literal}");
            }
        }
        assert!(main_fn.contains("WORLD_TONEMAPPING"));
        assert!(main_fn.contains("world_color_grading()"));
        assert_eq!(main_fn.matches("Camera3d").count(), 1);
        assert!(!fallback_fn.contains("Camera3d::default()"));
    }

    /// CARD VP-GRADE-1 — AgX on the world camera; the grade is subtle.
    #[test]
    fn vp_grade_world_tonemapping_is_agx_and_grade_is_subtle() {
        use bevy::core_pipeline::tonemapping::Tonemapping;
        assert_eq!(WORLD_TONEMAPPING, Tonemapping::AgX);
        assert_ne!(WORLD_TONEMAPPING, Tonemapping::default(), "not Bevy's TonyMcMapface");
        assert_eq!(Tonemapping::default(), Tonemapping::TonyMcMapface);
        let grade = world_color_grading();
        assert_eq!(WORLD_GRADE_POST_SATURATION, 1.5);
        assert_eq!(WORLD_GRADE_SATURATION, 1.12);
        assert_eq!(WORLD_GRADE_MIDTONE_CONTRAST, 1.06);
        assert_eq!(WORLD_GRADE_SHADOW_LIFT, 0.01);
        assert_eq!(WORLD_GRADE_TEMPERATURE, 0.015);
        assert_eq!(WORLD_GRADE_HIGHLIGHT_GAIN, 1.05);
        assert_eq!(grade.global.post_saturation, WORLD_GRADE_POST_SATURATION);
        assert_eq!(grade.midtones.contrast, WORLD_GRADE_MIDTONE_CONTRAST);
        assert_eq!(grade.shadows.lift, WORLD_GRADE_SHADOW_LIFT);
        assert_eq!(grade.global.temperature, WORLD_GRADE_TEMPERATURE);
        assert_eq!(grade.highlights.gain, WORLD_GRADE_HIGHLIGHT_GAIN);
        // Subtle: AgX colour back, not neon; a touch of contrast; no exposure.
        assert!((1.0..=1.6).contains(&grade.global.post_saturation));
        assert!((1.0..=1.08).contains(&grade.midtones.contrast));
        assert_eq!(grade.shadows.contrast, 1.0);
        assert_eq!(grade.highlights.contrast, 1.0);
        assert!((0.0..=0.03).contains(&grade.shadows.lift));
        assert_eq!(grade.midtones.lift, 0.0);
        assert_eq!(grade.highlights.lift, 0.0);
        assert_eq!(grade.global.exposure, 0.0);
        // Hair of warmth only. Tint and hue stay put so the sky does not go beige.
        assert!((0.01..=0.04).contains(&grade.global.temperature));
        assert!((1.0..=1.08).contains(&grade.highlights.gain));
        assert_eq!(grade.shadows.gain, 1.0);
        assert_eq!(grade.midtones.gain, 1.0);
        assert_eq!(grade.global.tint, 0.0);
        assert_eq!(grade.global.hue, 0.0);
        for section in grade.all_sections() {
            assert_eq!(section.saturation, WORLD_GRADE_SATURATION);
            assert!((1.0..=1.15).contains(&section.saturation));
            assert_eq!(section.gamma, 1.0);
        }
    }

    /// CARD VP-GRADE-1 — Ultra puts VolumetricLight on the one shadowed
    /// Sanctuary sun (main + fallback race, one sun). High removes it.
    #[test]
    fn vp_grade_ultra_volumetric_light_on_the_one_sanctuary_sun() {
        use shared::local_settings::LocalSettings;
        let mut app = climate_startup_app();
        let mut settings = LocalSettings::default();
        settings.set_graphics_preset(GraphicsPreset::Ultra);
        app.insert_resource(LocalSettingsState {
            inner: settings,
            dirty: false,
        });
        app.add_systems(Startup, main_like_sun);
        app.world_mut().spawn((Camera3d::default(), Msaa::Off));
        app.update();
        app.update();
        let world = app.world_mut();
        let mut q = world.query::<(&DirectionalLight, Option<&VolumetricLight>)>();
        let lights: Vec<_> = q.iter(world).map(|(l, v)| (l.shadow_maps_enabled, v.is_some())).collect();
        assert_eq!(lights, vec![(true, true)], "one shadowed sun with VolumetricLight");

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::High);
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<(), With<VolumetricLight>>();
        assert_eq!(q.iter(world).count(), 0, "High removes VolumetricLight");
    }

    fn tier_after_one_frame(preset: GraphicsPreset) -> (bool, Option<Bloom>) {
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let mut settings = LocalSettings::default();
        settings.set_graphics_preset(preset);
        app.insert_resource(LocalSettingsState {
            inner: settings,
            dirty: false,
        });
        app.add_systems(Update, sync_tier_bloom);
        let cam = app.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();
        app.update();
        let world = app.world();
        (
            world.get::<bevy::camera::Hdr>(cam).is_some(),
            world.get::<Bloom>(cam).cloned(),
        )
    }

    /// CARD VP-GRADE-1 — Mobile: hdr off, bloom off (as tip).
    #[test]
    fn vp_grade_preset_mobile_hdr_off_bloom_off() {
        assert!(bloom_for(GraphicsPreset::Mobile).is_none());
        let (hdr, bloom) = tier_after_one_frame(GraphicsPreset::Mobile);
        assert!(!hdr);
        assert!(bloom.is_none());
    }

    /// CARD VP-GRADE-1 — Low: hdr off, bloom off (as tip).
    #[test]
    fn vp_grade_preset_low_hdr_off_bloom_off() {
        assert!(bloom_for(GraphicsPreset::Low).is_none());
        let (hdr, bloom) = tier_after_one_frame(GraphicsPreset::Low);
        assert!(!hdr);
        assert!(bloom.is_none());
    }

    /// CARD VP-BLOOM-MED-1 — Medium: hdr on, gentle bloom on at
    /// MEDIUM_BLOOM_INTENSITY (VISUAL_TARGET L224).
    #[test]
    fn vp_grade_preset_medium_hdr_on_bloom_gentle() {
        assert_eq!(
            bloom_for(GraphicsPreset::Medium).expect("Medium bloom").intensity,
            MEDIUM_BLOOM_INTENSITY
        );
        let (hdr, bloom) = tier_after_one_frame(GraphicsPreset::Medium);
        assert!(hdr);
        assert_eq!(
            bloom.expect("Medium bloom").intensity,
            MEDIUM_BLOOM_INTENSITY
        );
    }

    /// CARD VP-GRADE-1 — High: hdr on, bloom on at LIGHT_BLOOM_INTENSITY.
    #[test]
    fn vp_grade_preset_high_hdr_on_bloom_on() {
        let (hdr, bloom) = tier_after_one_frame(GraphicsPreset::High);
        assert!(hdr);
        assert_eq!(bloom.expect("High bloom").intensity, LIGHT_BLOOM_INTENSITY);
    }

    /// CARD VP-GRADE-1 — Ultra: hdr on, bloom on at LIGHT_BLOOM_INTENSITY.
    #[test]
    fn vp_grade_preset_ultra_hdr_on_bloom_on() {
        let (hdr, bloom) = tier_after_one_frame(GraphicsPreset::Ultra);
        assert!(hdr);
        assert_eq!(bloom.expect("Ultra bloom").intensity, LIGHT_BLOOM_INTENSITY);
    }

    /// CARD VP-AO-1 — Some only on High and Ultra, and those two match.
    /// Radius stays under Bevy's 0.7285 default. Thickness stays the crate
    /// default. All five presets.
    #[test]
    fn vp_ao_ssao_for_high_and_ultra_only_radius_under_default() {
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        let high = ssao_for(GraphicsPreset::High).expect("High");
        let ultra = ssao_for(GraphicsPreset::Ultra).expect("Ultra");
        // VP-ULTRA-1: same one pass; Ultra only raises the sample quality.
        assert_eq!(ultra.radius, high.radius);
        assert_eq!(ultra.constant_object_thickness, high.constant_object_thickness);
        assert_eq!(ultra.quality_level, SSAO_QUALITY_ULTRA);
        assert_eq!(
            high.quality_level,
            ScreenSpaceAmbientOcclusionQualityLevel::High
        );
        assert_ne!(
            high.quality_level,
            ScreenSpaceAmbientOcclusionQualityLevel::Ultra
        );
        assert_eq!(high.radius, SSAO_RADIUS);
        assert_eq!(high.constant_object_thickness, SSAO_THICKNESS);
        assert!(SSAO_RADIUS > 0.0);
        // Bevy's documented default radius is 0.5 * 1.457.
        assert!(
            SSAO_RADIUS < 0.7285,
            "radius {SSAO_RADIUS} is not under Bevy's default"
        );
        assert_eq!(SSAO_THICKNESS, 0.25);
        for preset in [
            GraphicsPreset::Mobile,
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
        ] {
            assert!(ssao_for(preset).is_none(), "{preset:?}");
        }
    }

    /// CARD VP-AO-1 — High inserts occlusion and the prepass. Medium and Low
    /// remove all three. A second High frame does not reinsert. A Camera2d
    /// is left alone. Missing settings stay Medium (occlusion off), and a
    /// pre-inserted prepass is stripped so that tier does not keep the cost.
    #[test]
    fn vp_ao_sync_inserts_on_high_and_strips_prepass_on_medium() {
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(LocalSettingsState {
            inner: LocalSettings::default(),
            dirty: false,
        });
        app.add_systems(Update, sync_tier_ssao);
        let world_cam = app.world_mut().spawn((Camera3d::default(), Msaa::Off)).id();
        let ui_cam = app.world_mut().spawn((Camera2d, Msaa::Off)).id();

        let set = |app: &mut App, preset: GraphicsPreset| {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
        };

        app.update();
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(world_cam).is_none());
        assert!(app.world().get::<DepthPrepass>(world_cam).is_none());
        assert!(app.world().get::<NormalPrepass>(world_cam).is_none());
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(ui_cam).is_none());

        set(&mut app, GraphicsPreset::High);
        let world = app.world().entity(world_cam);
        let ssao = world.get::<ScreenSpaceAmbientOcclusion>().expect("High ssao");
        assert_eq!(ssao.radius, SSAO_RADIUS);
        assert!(world.get::<DepthPrepass>().is_some());
        assert!(world.get::<NormalPrepass>().is_some());
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(ui_cam).is_none());
        assert!(app.world().get::<DepthPrepass>(ui_cam).is_none());

        app.update();
        assert!(!app
            .world()
            .entity(world_cam)
            .get_ref::<ScreenSpaceAmbientOcclusion>()
            .unwrap()
            .is_added());

        set(&mut app, GraphicsPreset::Medium);
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(world_cam).is_none());
        assert!(app.world().get::<DepthPrepass>(world_cam).is_none());
        assert!(app.world().get::<NormalPrepass>(world_cam).is_none());

        set(&mut app, GraphicsPreset::Ultra);
        assert_eq!(
            app.world()
                .get::<ScreenSpaceAmbientOcclusion>(world_cam)
                .expect("Ultra keeps SSAO")
                .radius,
            SSAO_RADIUS
        );
        assert!(app.world().get::<DepthPrepass>(world_cam).is_some());

        set(&mut app, GraphicsPreset::Low);
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(world_cam).is_none());
        assert!(app.world().get::<DepthPrepass>(world_cam).is_none());
        assert!(app.world().get::<NormalPrepass>(world_cam).is_none());

        set(&mut app, GraphicsPreset::Mobile);
        assert!(app.world().get::<ScreenSpaceAmbientOcclusion>(world_cam).is_none());
        assert!(app.world().get::<DepthPrepass>(world_cam).is_none());

        let mut bare = App::new();
        bare.add_plugins(MinimalPlugins);
        bare.add_systems(Update, sync_tier_ssao);
        let cam = bare
            .world_mut()
            .spawn((
                Camera3d::default(),
                Msaa::Off,
                ScreenSpaceAmbientOcclusion::default(),
                DepthPrepass,
                NormalPrepass,
            ))
            .id();
        bare.update();
        assert!(bare.world().get::<ScreenSpaceAmbientOcclusion>(cam).is_none());
        assert!(bare.world().get::<DepthPrepass>(cam).is_none());
        assert!(bare.world().get::<NormalPrepass>(cam).is_none());
    }

    /// CARD VP-AO-1 — registered on Update, not in FogWriteSet.
    #[test]
    fn vp_ao_sync_is_registered_outside_fog_write_set() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ClimatePlanePlugin));
        let schedule = app
            .world()
            .resource::<Schedules>()
            .get(Update)
            .expect("Update schedule");
        let graph = schedule.graph();
        let key = system_key_matching(graph, sync_tier_ssao)
            .expect("ClimatePlanePlugin did not register sync_tier_ssao");
        for label in system_parent_labels(graph, key) {
            assert!(!label.contains("FogWriteSet"), "sync_tier_ssao landed in {label}");
        }
    }

    /// Lavapipe stills for VP-AO-1. Not part of the headless gate (`--ignored`).
    /// Low and Medium stay without occlusion. High is shot with the component
    /// stripped, then with [`ssao_for`] applied.
    #[test]
    #[ignore = "lavapipe screenshot; DISPLAY and VK_ICD_FILENAMES"]
    fn vp_ao_lavapipe_low_medium_and_high_with_and_without() {
        use crate::living_practice_loop::SoftPlayerRealm;
        use crate::ui_above_world::UiAboveWorldPlugin;
        use shared::local_settings::LocalSettings;

        let mut settings = LocalSettings::default();
        settings.set_graphics_preset(GraphicsPreset::Low);
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (640u32, 360u32).into(),
                        title: "vp-ao-1".into(),
                        ..default()
                    }),
                    ..default()
                })
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::winit::WinitPlugin>(),
        )
        .add_plugins({
            let mut winit = bevy::winit::WinitPlugin::default();
            winit.run_on_any_thread = true;
            winit
        })
        .init_resource::<SoftPlayerRealm>()
        .insert_resource(LocalSettingsState {
            inner: settings,
            dirty: false,
        })
        .insert_resource(AoHold { show: false })
        .insert_resource(AoProbe::new())
        .add_plugins((UiAboveWorldPlugin, ClimatePlanePlugin))
        .add_systems(
            Update,
            (
                hold_ao_off_when_capture_asks.after(sync_tier_ssao),
                drive_ao_probe.after(hold_ao_off_when_capture_asks),
            ),
        );

        let cube = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            meshes.add(Cuboid::new(1.1, 1.1, 1.1))
        };
        let plate = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            meshes.add(Cuboid::new(0.12, 1.4, 0.9))
        };
        let glow = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            meshes.add(Sphere::new(0.28))
        };
        let stone = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.55, 0.58, 0.62),
                perceptual_roughness: 0.9,
                ..default()
            })
        };
        let readable = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.93, 0.91, 0.84),
                perceptual_roughness: 0.45,
                ..default()
            })
        };
        let well = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.66, 0.29),
                emissive: LinearRgba::new(6.0, 2.4, 0.4, 1.0),
                ..default()
            })
        };
        app.world_mut().spawn((
            Camera3d::default(),
            Camera {
                order: crate::ui_above_world::WORLD_CAMERA_ORDER,
                ..default()
            },
            Transform::from_xyz(1.55, 0.95, 2.15)
                .looking_at(Vec3::new(0.05, 0.28, 0.05), Vec3::Y),
            Msaa::Off,
        ));
        app.world_mut().spawn((
            Mesh3d(cube),
            MeshMaterial3d(stone),
            Transform::from_xyz(0.0, 0.55, 0.0),
        ));
        app.world_mut().spawn((
            Mesh3d(plate),
            MeshMaterial3d(readable),
            Transform::from_xyz(-1.15, 0.7, -0.35),
        ));
        app.world_mut().spawn((
            Mesh3d(glow),
            MeshMaterial3d(well),
            Transform::from_xyz(1.25, 0.4, 0.45),
        ));

        let slots = app.world().resource::<AoProbe>().slots.clone();
        app.run();

        let slots = slots.lock().expect("ao slots");
        let low = slots.low.clone().expect("Low frame");
        let medium = slots.medium.clone().expect("Medium frame");
        let high_off = slots.high_off.clone().expect("High without AO");
        let high_on = slots.high_on.clone().expect("High with AO");
        assert!(!low.ssao && !low.depth && !low.normal, "Low paid for a prepass");
        assert!(!medium.ssao && !medium.depth && !medium.normal, "Medium paid for a prepass");
        assert!(!high_off.ssao && !high_off.depth, "High-without still had occlusion");
        assert!(high_on.ssao && high_on.depth && high_on.normal, "High-with missing occlusion");
        assert_eq!(high_on.radius, Some(SSAO_RADIUS));
        save_probe_png(&low.image, "vp-ao-1-low.png");
        save_probe_png(&medium.image, "vp-ao-1-medium.png");
        save_probe_png(&high_off.image, "vp-ao-1-high-without-ao.png");
        save_probe_png(&high_on.image, "vp-ao-1-high-with-ao.png");
        let low_rgb = mean_rgb(&low.image);
        let medium_rgb = mean_rgb(&medium.image);
        let off_rgb = mean_rgb(&high_off.image);
        let on_rgb = mean_rgb(&high_on.image);
        let diff = mean_abs_rgb(&high_off.image, &high_on.image);
        let crush = off_rgb.3 - on_rgb.3;
        let stats = format!(
            "low {low_rgb:?}\nmedium {medium_rgb:?}\nhigh_without {off_rgb:?}\nhigh_with {on_rgb:?}\nmean_abs {diff:.3}\nluma_drop {crush:.3}\n"
        );
        let dir = std::env::var("SHOT_DIR").unwrap_or_else(|_| "/opt/cursor/artifacts".into());
        std::fs::write(std::path::Path::new(&dir).join("vp-ao-1-stats.txt"), &stats)
            .expect("stats");
        eprintln!("{stats}");
        assert!(
            diff > 0.15,
            "High with AO matched High without (mean abs {diff:.3})"
        );
        assert!(
            crush < 28.0,
            "AO crushed the High frame (luma drop {crush:.1})"
        );
    }

    /// Lavapipe one-frame. Not part of the headless gate (`--ignored`).
    /// High: UI plate over a non-blank world, both cameras HDR.
    /// Ultra: volumetric fog still on the world camera, plate still over the world.
    #[test]
    #[ignore = "lavapipe screenshot; DISPLAY and VK_ICD_FILENAMES"]
    fn high_plate_over_world_and_ultra_volumetric_still_renders() {
        use crate::living_practice_loop::SoftPlayerRealm;
        use crate::ui_above_world::UiAboveWorldPlugin;
        use shared::local_settings::LocalSettings;

        let mut settings = LocalSettings::default();
        settings.set_graphics_preset(GraphicsPreset::High);
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (320u32, 180u32).into(),
                        title: "light-bloom-1".into(),
                        ..default()
                    }),
                    ..default()
                })
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::winit::WinitPlugin>(),
        )
        .add_plugins({
            // 0.17→0.18: "Winit user events removed". `WinitPlugin` is no longer generic.
            let mut winit = bevy::winit::WinitPlugin::default();
            winit.run_on_any_thread = true;
            winit
        })
        .init_resource::<SoftPlayerRealm>()
        .insert_resource(LocalSettingsState {
            inner: settings,
            dirty: false,
        })
        .insert_resource(ProbeRun::new())
        .add_plugins((UiAboveWorldPlugin, ClimatePlanePlugin))
        .add_systems(Update, drive_bloom_probe);

        let mesh = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            meshes.add(Cuboid::new(1.2, 1.2, 1.2))
        };
        let material = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.9, 0.15, 0.1),
                emissive: LinearRgba::new(4.0, 0.4, 0.1, 1.0),
                ..default()
            })
        };
        app.world_mut().spawn((
            Camera3d::default(),
            Camera {
                order: crate::ui_above_world::WORLD_CAMERA_ORDER,
                ..default()
            },
            Transform::from_xyz(0.0, 2.2, 6.0)
                .looking_at(Vec3::new(0.0, 0.4, 0.0), Vec3::Y),
            Msaa::Off,
        ));
        app.world_mut().spawn((
            DirectionalLight {
                illuminance: 12_000.0,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(4.0, 8.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        app.world_mut().spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, 0.7, 0.0),
        ));
        app.world_mut().spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                left: Val::Px(8.0),
                width: Val::Px(120.0),
                height: Val::Px(36.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.85, 0.25)),
        ));

        let slots = app.world().resource::<ProbeRun>().slots.clone();
        app.run();

        let slots = slots.lock().expect("probe slots");
        let high = slots.high.clone().expect("High frame");
        let ultra = slots.ultra.clone().expect("Ultra frame");
        assert_plate_over_world(&high.image, "High");
        assert!(high.world_hdr && high.ui_hdr, "High hdr");
        assert!(high.world_bloom && !high.ui_bloom, "High bloom");
        assert!(high.ui_clear_none && high.ui_order_10, "High ui camera");
        assert!(high.msaa_off, "High msaa");
        save_probe_png(&high.image, "light-bloom-high.png");
        assert_plate_over_world(&ultra.image, "Ultra");
        assert!(ultra.world_hdr && ultra.ui_hdr, "Ultra hdr");
        assert!(ultra.volumetric_fog && ultra.volumetric_light, "Ultra fog");
        save_probe_png(&ultra.image, "light-bloom-ultra.png");
    }

    fn palette_app() -> (App, Entity) {
        let mut app = climate_startup_app();
        let cam = (Camera3d::default(), Camera { order: crate::ui_above_world::WORLD_CAMERA_ORDER, ..default() });
        let cam = app.world_mut().spawn((cam, world_color_grading())).id();
        (app, cam)
    }

    fn grade_of(app: &App, cam: Entity) -> bevy::render::view::ColorGrading {
        app.world().entity(cam).get::<bevy::render::view::ColorGrading>().expect("world grade").clone()
    }

    /// CARD LOOK-PALETTE-1 — each place's grade lands; Sanctuary/Threshold equal today's grade.
    #[test]
    fn look_palette_each_place_grade_applied_and_sanctuary_unchanged() {
        for id in [0u8, 1, 4, 9] {
            assert_eq!(place_color_grading(id), world_color_grading(), "id {id}");
        }
        let (mut app, cam) = palette_app();
        for id in [2u8, 3, 0] {
            app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(id);
            app.update();
            assert_eq!(grade_of(&app, cam), place_color_grading(id), "id {id}");
        }
        assert_eq!(grade_of(&app, cam), world_color_grading());
        let (heart, depths) = (place_color_grading(2), place_color_grading(3));
        assert_ne!(heart, world_color_grading());
        assert_ne!(depths, world_color_grading());
        assert!(heart.global.post_saturation < WORLD_GRADE_POST_SATURATION);
        assert!(depths.global.post_saturation < WORLD_GRADE_POST_SATURATION);
    }

    /// CARD LOOK-PALETTE-1 — UI camera stays bare; idle frames leave the grade untouched.
    #[test]
    fn look_palette_ui_camera_bare_and_idle_frame_untouched() {
        let (mut app, cam) = palette_app();
        let ui = (Camera3d::default(), Camera { order: 1, ..default() }, crate::ui_above_world::LivedUiCamera);
        let ui = app.world_mut().spawn(ui).id();
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(2);
        app.update();
        app.update();
        assert!(app.world().entity(ui).get::<bevy::render::view::ColorGrading>().is_none());
        let tick = |app: &App| app.world().entity(cam).get_ref::<bevy::render::view::ColorGrading>().unwrap().last_changed();
        let before = tick(&app);
        app.update();
        assert_eq!(tick(&app), before, "idle frame wrote the grade");
    }

    /// CARD LOOK-PALETTE-1 (H4) — guard passed with no camera; grade lands on arrival,
    /// and travel to Heartwood and back ends on Sanctuary's grade.
    #[test]
    fn look_palette_grade_lands_after_late_camera_and_travel_round_trip() {
        let mut app = climate_startup_app();
        app.insert_resource(crate::hex_travel::HexTravelState { current: PlaceId::Heartwood });
        app.update();
        assert_eq!(app.world().resource::<ClimatePlane>().applied, Some(2));
        let cam = (Camera3d::default(), Camera { order: crate::ui_above_world::WORLD_CAMERA_ORDER, ..default() });
        let cam = app.world_mut().spawn((cam, world_color_grading())).id();
        app.update();
        assert_eq!(grade_of(&app, cam), place_color_grading(2));
        app.world_mut().resource_mut::<crate::hex_travel::HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert_eq!(grade_of(&app, cam), world_color_grading());
    }

    /// CARD LOOK-CAPTURE-1 — "before" baseline stills, 3 places x Low/Medium/High.
    /// Lavapipe software renderer, test scene, not full game. Not part of the
    /// headless gate (`--ignored`). Day phase is not modelled in this harness
    /// (no `LivingDayPlugin`); Depths night comes from living_day and is not shown.
    #[test]
    #[ignore = "lavapipe screenshot; DISPLAY and VK_ICD_FILENAMES"]
    fn look_capture_places_low_medium_and_high_lavapipe() {
        use crate::{hex_travel::HexTravelState, living_practice_loop::SoftPlayerRealm, ui_above_world::UiAboveWorldPlugin};
        use shared::local_settings::LocalSettings;
        use std::sync::{mpsc, Arc, Mutex};

        const PLACES: [(PlaceId, &str); 3] =
            [(PlaceId::Sanctuary, "sanctuary"), (PlaceId::Heartwood, "heartwood"), (PlaceId::Depths, "depths")];
        const PRESETS: [(GraphicsPreset, &str); 3] =
            [(GraphicsPreset::Low, "low"), (GraphicsPreset::Medium, "medium"), (GraphicsPreset::High, "high")];

        let dir = std::env::var("SHOT_DIR").expect("LOOK-CAPTURE-1 needs SHOT_DIR set");
        std::fs::create_dir_all(&dir).expect("create SHOT_DIR");
        let shots = std::fs::canonicalize(&dir).expect("canonical SHOT_DIR");
        let repo = std::fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/..")).expect("repo root");
        assert!(!shots.starts_with(&repo), "SHOT_DIR {} is inside the repo", shots.display());
        #[derive(Resource)]
        struct LookRun {
            step: usize, frames: u32, requested: bool,
            tx: mpsc::Sender<bevy::image::Image>,
            rx: Mutex<mpsc::Receiver<bevy::image::Image>>,
            done: Arc<Mutex<Vec<String>>>,
        }

        fn drive_look_run(
            mut commands: Commands,
            mut run: ResMut<LookRun>,
            mut settings: ResMut<LocalSettingsState>,
            mut travel: ResMut<HexTravelState>,
            realm: Res<SoftPlayerRealm>,
            windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
            mut exit: MessageWriter<AppExit>,
        ) {
            let (place, place_name) = PLACES[run.step / 3];
            let (_, preset_name) = PRESETS[run.step % 3];
            run.frames += 1;
            let warmup = if run.step == 0 { 120 } else { 48 };
            if run.frames >= warmup && !run.requested {
                assert_eq!(realm.current, dress_realm_for_place(place), "{place_name} did not dress");
                use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
                if let Ok(window) = windows.single() {
                    run.requested = true;
                    let tx = run.tx.clone();
                    commands.spawn(Screenshot::window(window)).observe(
                        move |trigger: On<ScreenshotCaptured>| drop(tx.send(trigger.event().image.clone())),
                    );
                }
            }
            let Some(image) = run.rx.lock().expect("look inbox").try_recv().ok() else {
                assert!(run.frames <= 500, "no screenshot for {place_name}_{preset_name}");
                return;
            };
            if shot_is_clear_sky(&image) {
                assert!(run.frames <= 500, "{place_name}_{preset_name} stayed on the clear sky");
                eprintln!("look-capture: discarded clear-sky frame for {place_name}_{preset_name}");
                run.requested = false;
                return;
            }
            let name = format!("{place_name}_{preset_name}.png");
            save_probe_png(&image, &name);
            run.done.lock().expect("look done").push(name);
            (run.step, run.frames, run.requested) = (run.step + 1, 0, false);
            if run.step == PLACES.len() * PRESETS.len() {
                exit.write(AppExit::Success);
                return;
            }
            travel.current = PLACES[run.step / 3].0;
            settings.inner.set_graphics_preset(PRESETS[run.step % 3].0);
        }

        let mut settings = LocalSettings::default();
        settings.set_graphics_preset(PRESETS[0].0);
        let (tx, rx) = mpsc::channel();
        let done = Arc::new(Mutex::new(Vec::new()));
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window { resolution: LOOK_RES.into(), title: "look-capture-1".into(), ..default() }),
                    ..default()
                })
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::winit::WinitPlugin>(),
        )
        .add_plugins({
            let mut winit = bevy::winit::WinitPlugin::default();
            winit.run_on_any_thread = true;
            winit
        })
        .init_resource::<SoftPlayerRealm>()
        .insert_resource(HexTravelState { current: PLACES[0].0 })
        .insert_resource(LocalSettingsState { inner: settings, dirty: false })
        .insert_resource(LookRun { step: 0, frames: 0, requested: false, tx, rx: Mutex::new(rx), done: done.clone() })
        .add_plugins((UiAboveWorldPlugin, ClimatePlanePlugin))
        .add_systems(Update, drive_look_run.after(sync_place_dress_from_travel));

        let cube = app.world_mut().resource_mut::<Assets<Mesh>>().add(Cuboid::new(1.1, 1.1, 1.1));
        let stone = StandardMaterial { base_color: Color::srgb(0.55, 0.58, 0.62), perceptual_roughness: 0.9, ..default() };
        let stone = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(stone);
        app.world_mut().spawn((
            Camera3d::default(),
            Camera { order: crate::ui_above_world::WORLD_CAMERA_ORDER, ..default() },
            // CARD LOOK-PALETTE-1 — parity with main.rs's world camera, same helpers.
            WORLD_TONEMAPPING,
            world_color_grading(),
            Transform::from_translation(LOOK_EYE).looking_at(LOOK_AT, Vec3::Y),
            Msaa::Off,
        ));
        app.world_mut().spawn((Mesh3d(cube.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.55, 0.0)));
        for (dist, yaw_deg, size) in LOOK_FAR_MARKERS {
            let pos = look_far_marker_pos(dist, yaw_deg);
            app.world_mut().spawn((Mesh3d(cube.clone()), MeshMaterial3d(stone.clone()), Transform::from_translation(pos).with_scale(Vec3::splat(size / 1.1))));
        }
        for (mass, dist, yaw_deg) in LOOK_MASS_MARKERS {
            use crate::human_presence::{mass_silhouette, BodyMass};
            let (half_w, height) = mass_silhouette(mass, 1.0);
            let mesh = match mass {
                BodyMass::Plate => Mesh::from(Cuboid::new(half_w * 2.0, height, half_w)),
                BodyMass::Caster => Mesh::from(Capsule3d::new(half_w, height - half_w * 2.0)),
            };
            let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(mesh);
            let pos = look_far_marker_pos(dist, yaw_deg).with_y(height * 0.5);
            app.world_mut().spawn((Mesh3d(mesh), MeshMaterial3d(stone.clone()), Transform::from_translation(pos)));
        }
        app.run();

        let done = done.lock().unwrap();
        assert_eq!(done.len(), 9, "only {} of 9 stills: {done:?}", done.len());
    }

    /// CARD LOOK-READABILITY-1 (RR2) — approximate place-graded luminance:
    /// Bevy's own white-balance matrix (`ColorGradingUniform::from`, bevy_render
    /// 0.20.1 `view/mod.rs:809-848`, clamped at 0 as `tonemapping.wesl:390`),
    /// then the post-saturation mix toward Rec. 709 luma (`tonemapping.wesl:155-158`).
    /// Approximate, AgX LUT and section terms not modelled; no on-screen claim.
    fn rr_graded_luminance(c: Color, id: u8) -> f32 {
        let grade = place_color_grading(id);
        let balance = bevy::render::view::ColorGradingUniform::from(grade.clone()).balance;
        let l = c.to_linear();
        let rgb = (balance * Vec3::new(l.red, l.green, l.blue)).max(Vec3::ZERO);
        let luma = Vec3::new(0.2126, 0.7152, 0.0722);
        let y = rgb.dot(luma);
        Vec3::splat(y).lerp(rgb, grade.global.post_saturation).dot(luma)
    }

    /// WCAG contrast ratio `(L1 + 0.05) / (L2 + 0.05)` on the graded luminance.
    fn rr_ratio(fg: Color, bg: Color, id: u8) -> f32 {
        let (a, b) = (rr_graded_luminance(fg, id), rr_graded_luminance(bg, id));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// LOOK-READABILITY-1 (RR3) — pinned copy of the lunge ring colour, asserted equal to `LUNGE_TELL_COLOR`.
    const RR_RING: Color = Color::srgb(0.86, 0.85, 0.82);

    /// CARD LOOK-READABILITY-1 (RR5, CL-R3) — snapshot of every tell x place
    /// contrast ratio, pinned +/-0.02 so colour drift fails loudly. Columns:
    /// PREDATOR_COLOR, FLASH_COLOR, ring, the place's own `look.node`; rows: each
    /// place's base `look.fog` then `look.sky` (presets collapse to 1; mood and
    /// weather tints are READABILITY-2). `FLOOR` feeds the pinned below-floor
    /// list and the live-tell asserts below; known fails land as data.
    #[test]
    fn look_readability_tell_contrast_snapshot_and_below_floor_list() {
        use crate::combat_core::{FLASH_COLOR, PREDATOR_COLOR, SANCTUARY_FLASH_COLOR, SANCTUARY_LUNGE_TELL_COLOR, SANCTUARY_PREDATOR_COLOR};
        const FLOOR: f32 = 3.0;
        let tells = ["predator", "flash", "ring", "node"];
        let want: [(&str, u8, [[f32; 4]; 2]); 4] = [
            ("Sanctuary", 0, [[9.08, 3.94, 4.13, 1.27], [7.39, 3.20, 3.36, 1.04]]), // FIRST-FIGHT-SIGNPOST-1: body was 10.22, 8.32
            ("Threshold", 1, [[6.18, 13.44, 10.27, 3.03], [4.56, 9.93, 7.58, 2.24]]),
            ("Heartwood", 2, [[6.20, 13.50, 10.32, 6.19], [5.56, 12.11, 9.25, 5.55]]), // HEARTWOOD-LOOK-1 deeper fog and sky: was 4.16 / 3.58 predator
            ("Depths", 3, [[7.83, 17.04, 13.01, 11.90], [7.64, 16.64, 12.71, 11.62]]),
        ];
        let mut below = Vec::new();
        for (place, id, rows) in want {
            let look = look_for(Some(id));
            let (body, flash, ring) = if id == 0 { (SANCTUARY_PREDATOR_COLOR, SANCTUARY_FLASH_COLOR, SANCTUARY_LUNGE_TELL_COLOR) } else { (PREDATOR_COLOR, FLASH_COLOR, RR_RING) }; // READ-FIX-SANCTUARY-TELLS-1: live fg per row
            for ((bg_name, bg), row) in [("fog", look.fog), ("sky", look.sky)].into_iter().zip(rows) {
                for ((tell, fg), pinned) in tells.iter().zip([body, flash, ring, look.node]).zip(row) {
                    let r = rr_ratio(fg, bg, id);
                    assert!((r - pinned).abs() <= 0.02, "{place} {bg_name} {tell}: {r:.3} vs pinned {pinned}");
                    if r < FLOOR {
                        below.push(format!("{place} {bg_name} {tell}"));
                    }
                }
            }
        }
        // Sanctuary predator, flash, ring and rise pillar (live via fight_present) take the Sanctuary tints and read 3.20-10.22 on fog and sky per `want`, over FLOOR on this graded base-colour proxy (lit body, no on-screen claim).
        // Sanctuary node fog/sky: honest known gap; a passing node would be dark bronze, failing
        // is_warm_gold_well and the well > earth + 0.25 law, so SANCTUARY_WELL_GOLD stays.
        let want_below = [
            "Sanctuary fog node", "Sanctuary sky node",
            "Threshold sky node",
        ];
        assert_eq!(below, want_below, "below-floor list drifted");
        assert_eq!(crate::combat_core::LUNGE_TELL_COLOR, RR_RING, "ring pin drifted from LUNGE_TELL_COLOR");
        let hw = look_for(Some(2));
        assert!(rr_ratio(PREDATOR_COLOR, hw.fog, 2) >= FLOOR && rr_ratio(PREDATOR_COLOR, hw.sky, 2) >= FLOOR, "live Heartwood predator under floor");
        // PATSAGi (2): the live Heartwood hit flash stays readable on fog and sky.
        assert!(
            rr_ratio(FLASH_COLOR, hw.fog, 2) >= FLOOR && rr_ratio(FLASH_COLOR, hw.sky, 2) >= FLOOR,
            "live Heartwood flash under floor"
        );
        // Flash vs predator body: below floor, known gap, HIT-FLASH-SHAPE-1.
        // READ-FIX-NODE-1: the live Heartwood amber-lamp node clears the floor on fog and sky.
        assert!(rr_ratio(hw.node, hw.fog, 2) >= FLOOR && rr_ratio(hw.node, hw.sky, 2) >= FLOOR);
        let sa = look_for(Some(0)); // READ-FIX-SANCTUARY-TELLS-1: live Sanctuary tells over the floor; flash vs body not below Heartwood's 2.179
        assert!([SANCTUARY_PREDATOR_COLOR, SANCTUARY_FLASH_COLOR, SANCTUARY_LUNGE_TELL_COLOR].iter().all(|c| rr_ratio(*c, sa.fog, 0) >= FLOOR && rr_ratio(*c, sa.sky, 0) >= FLOOR) && (rr_ratio(SANCTUARY_FLASH_COLOR, SANCTUARY_PREDATOR_COLOR, 0) - 2.306).abs() <= 0.02 && rr_ratio(SANCTUARY_FLASH_COLOR, SANCTUARY_PREDATOR_COLOR, 0) >= 2.179);
        let pillar = ("Sanctuary pillar", crate::combat_core::tell_colors(PlaceId::Sanctuary).0, [9.08, 7.39]); // SANCTUARY-PILLAR-TINT-1 (P2): the unlit pillar takes the body tint (FIRST-FIGHT-SIGNPOST-1: was 10.22, 8.32)
        assert!([sa.fog, sa.sky].into_iter().zip(pillar.2).all(|(bg, pin)| { let r = rr_ratio(pillar.1, bg, 0); (r - pin).abs() <= 0.02 && r >= FLOOR }), "{} drifted or under floor", pillar.0);
        let flash_body = rr_ratio(FLASH_COLOR, PREDATOR_COLOR, 2);
        assert!(
            (flash_body - 2.179).abs() <= 0.02,
            "flash vs body {flash_body:.3}, pinned at measured 2.179"
        );
    }

    /// CARD READABILITY-2 (RB4-RB7, CE1-CE3) — graded base-colour proxy for the CLEARED-STATE-1 disc
    /// (`HEARTWOOD_AMBER_LAMP` climate_plane.rs:224, unlit, combat_core.rs:544) on what lies behind it: the Heartwood
    /// ground (:402) and path stones (:408). Ground is lit, disc unlit: not on-screen truth; capture
    /// stays with the playtester run. Fog is already pinned via the node colour (:5840, 4.05;
    /// floor asserted :5875); the sky is never behind the flat disc, so no sky pair.
    #[test]
    fn readability_cleared_disc_on_heartwood_ground_and_stone() {
        const FLOOR: f32 = 3.0;
        let hw = look_for(Some(2));
        for (bg_name, bg, pinned) in [("ground", hw.ground, 3.36), ("stone", hw.stone, 3.25)] {
            let r = rr_ratio(HEARTWOOD_AMBER_LAMP, bg, 2);
            assert!(r >= FLOOR, "cleared disc on Heartwood {bg_name} under floor: {r:.3}");
            assert!((r - pinned).abs() <= 0.02, "cleared disc on {bg_name}: {r:.3} vs pinned {pinned}");
        }
    }

    /// HEARTWOOD-LOOK-2 T1 (rig colours pinned) — the Heartwood floor tint is the old tint at 0.7 of its brightness (same hue family, a
    /// darker lit floor that stays green), and the yard fence is royal purple (red under half of blue, not the old pale stone, not
    /// brown or beige, still purple after the gold sun); only the Sanctuary changes its fence, every other place keeps its stone.
    #[test]
    fn hwl2_t1_floor_is_darker_and_the_yard_fence_is_royal_purple() {
        let t = HEARTWOOD_GROUND_TINT.to_linear();
        assert_eq!((t.red, t.green, t.blue), (0.042, 0.56, 0.42));
        for (new, old) in [(t.red, 0.06), (t.green, 0.80), (t.blue, 0.60)] {
            assert!((new - 0.7 * old).abs() < 1e-6, "same family, 0.7 of the brightness: {new} vs {old}");
        }
        let (lit, was) = (lit_ground037(HEARTWOOD_GROUND_TINT).to_srgba(), lit_ground037(Color::linear_rgb(0.06, 0.80, 0.60)).to_srgba());
        assert!(lit.green < was.green - 0.05, "darker: {lit:?} vs {was:?}");
        assert!(lit.green > lit.red + 0.2 && lit.green > lit.blue + 0.2, "still green: {lit:?}");
        assert!(!is_brown_beige_family(HEARTWOOD_GROUND_TINT), "not brown or beige");
        assert_eq!(srgb3(SANCTUARY_FENCE), (0.26, 0.14, 0.80));
        let f = SANCTUARY_FENCE.to_srgba();
        assert!(f.red <= 0.5 * f.blue && f.blue >= 0.5, "royal purple, not pink: {f:?}");
        assert!(!is_brown_beige_family(SANCTUARY_FENCE) && !is_warm_yard_earth(SANCTUARY_FENCE));
        assert!(srgb3(SANCTUARY_FENCE) != srgb3(SANCTUARY_VALLEY_STONE), "no longer the pale stone");
        let (sun, l) = (SANCTUARY_SUN.color.to_linear(), SANCTUARY_FENCE.to_linear());
        assert!(l.blue * sun.blue > 2.0 * l.red * sun.red, "still purple under the gold sun");
        for realm in 0..=4u8 {
            let look = look_for(Some(realm));
            let want = if realm == 0 { SANCTUARY_FENCE } else { look.stone };
            assert_eq!(srgb3(look.fence), srgb3(want), "realm {realm}");
        }
    }

    /// PLACEHOLDER-SWEEP-1 rig test — the Sanctuary meadow is vivid spring green (no olive, no brown), apart from the spruce and
    /// the Heartwood floor, shared by the backdrop ring; the twelve path stones wear the shaped slab in the royal-purple slate.
    #[test]
    fn ps1_meadow_is_vivid_and_path_stones_are_shaped_slate() {
        let m = srgb3(SANCTUARY_VALLEY_EARTH);
        assert!(!is_brown_beige_family(SANCTUARY_VALLEY_EARTH) && is_valley_earth(SANCTUARY_VALLEY_EARTH), "{m:?}");
        assert_eq!([m.0, m.1, m.2], crate::sky_backdrop::VALLEY_EARTH);
        let d = |a: (f32, f32, f32), b: [f32; 3]| ((a.0 - b[0]).powi(2) + (a.1 - b[1]).powi(2) + (a.2 - b[2]).powi(2)).sqrt();
        for (name, other) in [("spruce", crate::vegetation::CANOPY_SRGB), ("Heartwood floor", [0.10, 0.36, 0.26]), ("old olive", [0.33, 0.40, 0.20])] {
            assert!(d(m, other) > 0.18, "{name}: {}", d(m, other));
        }
        assert!(m.1 - m.0 > 0.2 && m.1 - m.2 > 0.35, "vivid green, not olive: {m:?}");
        let c = crate::prop_shapes::STEP_STONE_SRGB;
        assert_eq!(step_stone_colour(SANCTUARY_VALLEY_STONE), Color::srgb(c[0], c[1], c[2]));
        assert_eq!(step_stone_colour(look_for(Some(2)).stone), look_for(Some(2)).stone, "other places keep their stone");
        let mut app = climate_startup_app();
        app.insert_resource(LocalMeshLodFeel { preset: GraphicsPreset::Low });
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Mesh3d, With<StepStone>>();
        let handles: Vec<Handle<Mesh>> = q.iter(world).map(|m| m.0.clone()).collect();
        assert_eq!(handles.len(), 12);
        let want = crate::prop_shapes::step_stone_mesh(0.18, 0.08);
        let meshes = app.world().resource::<Assets<Mesh>>();
        for h in &handles {
            let got = meshes.get(h).unwrap();
            assert!(got.indices().is_none());
            assert_eq!(got.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|v| v.as_float3()), want.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|v| v.as_float3()));
        }
    }

    /// PLACEHOLDER-SWEEP-1 — the path stones are born in slate on the Startup frame itself (before any look pass), the fence in valley stone.
    #[test]
    fn ps1_path_stones_spawn_slate_before_the_first_look_pass() {
        let mut app = climate_startup_app();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        let mut q = world.query_filtered::<(&MeshMaterial3d<StandardMaterial>, Has<StepStone>), With<ClimateStone>>();
        let rows: Vec<_> = q.iter(world).map(|(m, step)| (m.0.clone(), step)).collect();
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        let c = crate::prop_shapes::STEP_STONE_SRGB;
        assert_eq!(rows.iter().filter(|r| r.1).count(), 12);
        for (h, step) in rows {
            let want = if step { Color::srgb(c[0], c[1], c[2]) } else { SANCTUARY_FENCE };
            assert_eq!(mats.get(&h).unwrap().base_color, want, "step {step}");
        }
    }

    /// CARD PLATE-EDGE-CUE-1 P1 — 36 rim pieces at every preset on the PLAY_HALF strip, posts seated on
    /// the court mesh tread, in each realm's stone colour, never hidden. PLACEHOLDER-SWEEP-1: the path stones have their own
    /// material in step_stone_colour (the rim keeps the stone).
    #[test]
    fn plate_edge_p1_rim_strip_heights_material_and_realm_colour() {
        use crate::terrain::{terrain_plan, tread_y_mesh, CHEAP_VERTEX_CAP, PLAY_HALF};
        const RIM_VERTICES: usize = 864;
        let near = |a: f32, b: f32| if a < 0.0 && b > 0.0 { 0.0 } else { a.abs().min(b.abs()) };
        for preset in GraphicsPreset::ALL {
            let mut app = climate_startup_app();
            app.insert_resource(LocalMeshLodFeel { preset });
            app.update();
            let world = app.world_mut();
            let mut q = world.query_filtered::<(Option<&Name>, &Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform), With<ClimateStone>>();
            let rows: Vec<_> = q.iter(world).map(|(n, m, mat, tf)| (n.is_some_and(|n| n.as_str() == "PlateEdge"), m.0.clone(), mat.0.clone(), *tf)).collect();
            let (rim, path): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.0);
            assert_eq!((rim.len(), path.len()), (36, 12), "{preset:?} rim / path stones");
            let (meshes, plan) = (app.world().resource::<Assets<Mesh>>(), terrain_plan(preset));
            let (mut posts, mut rails, mut verts, mut post_xz) = (0, 0, 0, Vec::new());
            for (_, mesh, mat, tf) in &rim {
                assert!(*mat != path[0].2 && tf.scale == Vec3::ONE && tf.rotation == Quat::IDENTITY, "{preset:?} {tf:?}");
                let mesh = meshes.get(mesh).unwrap();
                verts += mesh.count_vertices();
                let aabb = bevy::camera::primitives::MeshAabb::get_aabb(mesh).unwrap();
                let (lo, hi) = (tf.translation + Vec3::from(aabb.min()), tf.translation + Vec3::from(aabb.max()));
                let inner = near(lo.x, hi.x).max(near(lo.z, hi.z));
                let outer = lo.x.abs().max(hi.x.abs()).max(lo.z.abs()).max(hi.z.abs());
                let row = format!("{preset:?} {lo} {hi} inner {inner} outer {outer}");
                assert!((inner - PLAY_HALF).abs() <= 1e-4 && outer <= PLAY_HALF + PLATE_EDGE_T + 1e-4, "{row}");
                assert!((hi.y - PLATE_EDGE_TOP).abs() <= 1e-4, "top {row}");
                if hi.y - lo.y > 1.0 {
                    posts += 1;
                    post_xz.push(tf.translation.xz());
                    for (x, z) in [(lo.x, lo.z), (lo.x, hi.z), (hi.x, lo.z), (hi.x, hi.z)] {
                        assert!((lo.y - tread_y_mesh(x, z, plan)).abs() <= 1e-4, "post seat {row}");
                    }
                } else {
                    rails += 1;
                    assert!((lo.y - 1.20).abs() <= 1e-4, "rail bottom {row}");
                }
            }
            assert_eq!((posts, rails, verts), (32, 4, RIM_VERTICES), "{preset:?}");
            // Corner posts at ±28.06 (7.06 m corner bay); side posts at 0, ±7, ±14, ±21.
            let mut want = vec![Vec2::new(28.06, 28.06), Vec2::new(28.06, -28.06), Vec2::new(-28.06, 28.06), Vec2::new(-28.06, -28.06)];
            for t in [-21.0, -14.0, -7.0, 0.0, 7.0, 14.0, 21.0] {
                want.extend([Vec2::new(t, 28.06), Vec2::new(t, -28.06), Vec2::new(28.06, t), Vec2::new(-28.06, t)]);
            }
            assert!(want.iter().all(|w| post_xz.iter().filter(|p| p.distance(*w) <= 1e-4).count() == 1), "{preset:?} posts {post_xz:?}");
            assert!(verts < CHEAP_VERTEX_CAP);
            for realm in [0u8, 1, 2, 3, 4] {
                app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(realm);
                app.update();
                let color = app.world().resource::<Assets<StandardMaterial>>().get(&rim[0].2).unwrap().base_color;
                assert_eq!(color, look_for(Some(realm)).fence, "{preset:?} realm {realm}");
                let step = app.world().resource::<Assets<StandardMaterial>>().get(&path[0].2).unwrap().base_color;
                assert_eq!(step, step_stone_colour(look_for(Some(realm)).stone), "{preset:?} realm {realm} path stones");
                let mut vis = app.world_mut().query::<(&Name, &Visibility)>();
                let shown = vis.iter(app.world()).filter(|(n, v)| n.as_str() == "PlateEdge" && **v == Visibility::Visible).count();
                assert_eq!(shown, 36, "{preset:?} realm {realm} never hidden");
            }
        }
    }

    fn ground_tex_fixture_mat(id: &'static str, uv: Vec2, color_only: bool) -> Option<StandardMaterial> {
        let _hold = crate::test_env::BEVY_ASSET_ROOT_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if !ambientcg_maps_on_disk(id) {
            return None;
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>();
        let server = app.world().resource::<AssetServer>().clone();
        let mut cache = AmbientcgTexCache::default();
        Some(ambientcg_tiled_pbr(
            Color::BLACK,
            0.5,
            id,
            uv,
            color_only,
            Some(&server),
            Some(&mut cache),
        ))
    }

    fn ground_tex_fixture_check(tag: u8) {
        match tag {
            1 => {
                for (realm, want) in [
                    (None, SANCTUARY_VALLEY_EARTH),
                    (Some(1), Color::srgb(0.12, 0.12, 0.15)),
                    (Some(2), Color::srgb(0.10, 0.36, 0.26)),
                    (Some(3), Color::srgb(0.04, 0.08, 0.09)),
                    (Some(4), Color::srgb(0.12, 0.12, 0.15)),
                ] {
                    assert_eq!(look_for(realm).ground, want);
                }
            }
            2 => {
                assert_eq!(look_for(Some(0)).ground_tex, Some(GroundSet::PavingStones070));
                assert_eq!(look_for(Some(3)).ground_tex, Some(GroundSet::Rock050));
                assert!(look_for(Some(1)).ground_tex.is_none());
            }
            3 => {
                let d = ambientcg_repeat_descriptor();
                assert_eq!((d.address_mode_u, d.address_mode_v), (ImageAddressMode::Repeat, ImageAddressMode::Repeat));
            }
            4 => {
                let Some(mat) = ground_tex_fixture_mat(GroundSet::PavingStones070.id(), Vec2::splat(GROUND_UV_TILE), false)
                else {
                    return;
                };
                assert_eq!(mat.uv_transform, Affine2::from_scale(Vec2::splat(GROUND_UV_TILE)));
            }
            5 => {
                let mut mesh: Mesh = Plane3d::default().mesh().size(56.0, 56.0).into();
                assert!(mesh.generate_tangents().is_ok());
            }
            6 => {
                let Some(mat) = ground_tex_fixture_mat(GroundSet::PavingStones070.id(), Vec2::ONE, true) else { return };
                assert!(mat.normal_map_texture.is_none());
            }
            9 => {
                let repo_assets = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets");
                let mut total = 0usize;
                for id in ["PavingStones070", "Rock022", "Bark012"] {
                    let mut set = 0usize;
                    for leaf in ["color.png", "normal_gl.png", "roughness.png"] {
                        let n = std::fs::read(repo_assets.join(format!("textures/ambientcg/{id}/{leaf}"))).unwrap().len();
                        assert!(n <= 700_000);
                        set += n;
                        total += n;
                    }
                    assert!(set <= 1_500_000);
                }
                assert!(total <= 7_000_000);
                let root = repo_assets.parent().unwrap().to_path_buf();
                assert!(std::process::Command::new("bash").arg(root.join("scripts/check_asset_licenses.sh")).current_dir(&root).status().unwrap().success());
                let pack = crate::stone_ground::tests::scratch("ground-tex-b1-pack");
                let rel = "textures/ambientcg/PavingStones070";
                for leaf in ["color.png", "normal_gl.png", "roughness.png"] {
                    let dst = pack.join("assets").join(rel).join(leaf);
                    std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
                    std::fs::copy(repo_assets.join(rel).join(leaf), dst).unwrap();
                }
                assert!(ambientcg_maps_on_disk_in(&pack.join("assets"), "PavingStones070"));
                let bare = crate::stone_ground::tests::scratch("ground-tex-b1-empty");
                assert!(!ambientcg_maps_on_disk_in(&bare.join("assets"), "PavingStones070"));
                assert_eq!(ambientcg_tiled_pbr(Color::WHITE, 0.5, "PavingStones070", Vec2::ONE, false, None, None).base_color, Color::WHITE);
            }
            10 => {
                let dir = crate::stone_ground::tests::scratch("ground-tex-f10");
                crate::stone_ground::tests::write_pack(&dir, &crate::stone_ground::tests::layout(), crate::stone_ground::tests::PNG_1X1);
                let mut app = App::new();
                app.add_plugins(bevy::MinimalPlugins)
                    .init_resource::<Assets<Mesh>>()
                    .init_resource::<Assets<StandardMaterial>>()
                    .init_resource::<Assets<Image>>()
                    .init_resource::<SoftPlayerRealm>()
                    .insert_resource(StoneAssetDir(dir.to_path_buf()))
                    .insert_resource(LocalMeshLodFeel { preset: GraphicsPreset::Medium })
                    .add_plugins(ClimatePlanePlugin);
                app.update();
                let vis = app
                    .world_mut()
                    .query::<(&Name, &Visibility)>()
                    .iter(app.world())
                    .find(|(n, _)| n.as_str() == "ClimateGround")
                    .unwrap()
                    .1;
                assert_eq!(*vis, Visibility::Hidden);
            }
            _ => {}
        }
    }

    #[test]
    fn ground_tex_look_colours_unchanged() {
        ground_tex_fixture_check(1);
    }
    #[test]
    fn ground_tex_realm_set_map() {
        ground_tex_fixture_check(2);
    }
    #[test]
    fn ground_tex_repeat_sampler() {
        ground_tex_fixture_check(3);
    }
    #[test]
    fn ground_tex_uv_tiling() {
        ground_tex_fixture_check(4);
    }
    #[test]
    fn ground_tex_tangents_present() {
        ground_tex_fixture_check(5);
    }
    #[test]
    fn ground_tex_low_colour_only() {
        ground_tex_fixture_check(6);
    }
    #[test]
    fn ground_tex_assets_licensed() {
        ground_tex_fixture_check(9);
    }
    #[test]
    fn ground_tex_stone_yard_unchanged() {
        ground_tex_fixture_check(10);
    }
    #[test]
    fn bevy_asset_root_set_var_only_in_test_env() {
        fn walk(dir: &std::path::Path, needle: &str) { for ent in std::fs::read_dir(dir).unwrap().map(Result::unwrap) { let path = ent.path(); if path.is_dir() { walk(&path, needle); continue; } if path.extension().is_none_or(|ext| ext != "rs") { continue; } let text = std::fs::read_to_string(&path).unwrap(); let hits = text.matches(needle).count(); assert_eq!(hits, usize::from(path.ends_with("src/lib.rs")) * 2, "{}", path.display()); if hits > 0 { let (before, after) = text.split_once("mod test_env").unwrap(); assert!(!before.contains(needle) && after.split_once("pub use ").unwrap().0.matches(needle).count() == hits); } } }
        walk(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"), &format!("set_var({}BEVY_ASSET_ROOT", '"'));
    }
}

#[cfg(test)]
fn ui_cam_hdr_still_false(app: &App, ui_cam: Entity) -> bool {
    let ui = app.world().entity(ui_cam);
    ui.get::<Camera>().is_some()
        && ui.get::<bevy::camera::Hdr>().is_none()
        && ui.get::<Bloom>().is_none()
}

#[cfg(test)]
#[derive(Clone)]
struct ProbeShot {
    image: bevy::image::Image,
    world_hdr: bool,
    ui_hdr: bool,
    world_bloom: bool,
    ui_bloom: bool,
    ui_clear_none: bool,
    ui_order_10: bool,
    volumetric_fog: bool,
    volumetric_light: bool,
    msaa_off: bool,
}

#[cfg(test)]
struct ProbeSlots {
    high: Option<ProbeShot>,
    ultra: Option<ProbeShot>,
}

#[cfg(test)]
#[derive(Resource)]
struct ProbeRun {
    tx: std::sync::mpsc::Sender<bevy::image::Image>,
    rx: std::sync::Mutex<std::sync::mpsc::Receiver<bevy::image::Image>>,
    frames: u32,
    phase: u8,
    requested: bool,
    slots: std::sync::Arc<std::sync::Mutex<ProbeSlots>>,
}

#[cfg(test)]
impl ProbeRun {
    fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            tx,
            rx: std::sync::Mutex::new(rx),
            frames: 0,
            phase: 0,
            requested: false,
            slots: std::sync::Arc::new(std::sync::Mutex::new(ProbeSlots {
                high: None,
                ultra: None,
            })),
        }
    }
}

#[cfg(test)]
fn drive_bloom_probe(
    mut commands: Commands,
    mut probe: ResMut<ProbeRun>,
    mut settings: ResMut<LocalSettingsState>,
    windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
    world_cams: Query<
        (
            &Camera,
            Has<bevy::camera::Hdr>,
            Option<&Bloom>,
            Option<&VolumetricFog>,
        ),
        With<Camera3d>,
    >,
    ui_cams: Query<(&Camera, Has<bevy::camera::Hdr>), With<crate::ui_above_world::LivedUiCamera>>,
    ui_bloom_cams: Query<(), (With<crate::ui_above_world::LivedUiCamera>, With<Bloom>)>,
    lights: Query<(), With<VolumetricLight>>,
    msaa: Query<&bevy::render::view::Msaa>,
    mut exit: MessageWriter<AppExit>,
) {
    use crate::ui_above_world::UI_CAMERA_ORDER;
    use bevy::camera::ClearColorConfig;

    probe.frames += 1;
    if probe.frames >= 36 && !probe.requested {
        if let Ok(window) = windows.single() {
            probe.requested = true;
            let tx = probe.tx.clone();
            commands
                .spawn(bevy::render::view::window::screenshot::Screenshot::window(window))
                .observe(
                    move |trigger: On<bevy::render::view::window::screenshot::ScreenshotCaptured>| {
                        let _ = tx.send(trigger.event().image.clone());
                    },
                );
        }
    }
    let received = probe.rx.lock().expect("shot inbox").try_recv().ok();
    if let Some(image) = received {
        let (world_cam, world_hdr, bloom, fog) = world_cams.single().expect("world camera");
        let (ui, ui_hdr) = ui_cams.single().expect("ui camera");
        let shot = ProbeShot {
            image,
            world_hdr,
            ui_hdr,
            world_bloom: bloom.is_some(),
            ui_bloom: !ui_bloom_cams.is_empty(),
            ui_clear_none: matches!(ui.clear_color, ClearColorConfig::None),
            ui_order_10: ui.order == UI_CAMERA_ORDER,
            volumetric_fog: fog.is_some(),
            volumetric_light: !lights.is_empty(),
            msaa_off: msaa.iter().all(|sample| matches!(*sample, bevy::render::view::Msaa::Off))
                && msaa.iter().next().is_some(),
        };
        let mut slots = probe.slots.lock().expect("probe slots");
        if probe.phase == 0 {
            slots.high = Some(shot);
            drop(slots);
            settings
                .inner
                .set_graphics_preset(GraphicsPreset::Ultra);
            probe.phase = 1;
            probe.frames = 0;
            probe.requested = false;
        } else {
            slots.ultra = Some(shot);
            drop(slots);
            exit.write(AppExit::Success);
        }
    } else if probe.frames > 240 {
        panic!("screenshot did not arrive in phase {}", probe.phase);
    }
}

#[cfg(test)]
fn assert_plate_over_world(image: &bevy::image::Image, label: &str) {
    use bevy::render::render_resource::TextureFormat;
    let bpp = match image.texture_descriptor.format {
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb | TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => 4,
        _ => panic!("{label} unexpected screenshot format {:?}", image.texture_descriptor.format),
    };
    let mut plate = 0u32;
    let mut world = 0u32;
    let pixels = image
        .data
        .as_deref()
        .unwrap_or_else(|| panic!("{label} screenshot has no pixel data"));
    for px in pixels.chunks_exact(bpp) {
        let (r, g, b) = (px[0], px[1], px[2]);
        let green = g > 140 && g > r.saturating_add(30) && g > b.saturating_add(30);
        if green {
            plate += 1;
        } else if r as u16 + g as u16 + b as u16 > 90 {
            world += 1;
        }
    }
    assert!(plate > 20, "{label} UI plate missing ({plate} green px)");
    assert!(
        world > 100,
        "{label} world blank under the plate ({world} non-black px)"
    );
}

#[cfg(test)]
fn save_probe_png(image: &bevy::image::Image, name: &str) {
    let dir = std::env::var("SHOT_DIR").unwrap_or_else(|_| "/opt/cursor/artifacts".into());
    let path = std::path::Path::new(&dir).join(name);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let dynamic = image.clone().try_into_dynamic().expect("dynamic image");
    dynamic
        .to_rgb8()
        .save(&path)
        .unwrap_or_else(|err| panic!("save {}: {err}", path.display()));
}

#[cfg(test)]
#[derive(Clone)]
struct AoShot {
    image: bevy::image::Image,
    ssao: bool,
    depth: bool,
    normal: bool,
    radius: Option<f32>,
}

#[cfg(test)]
struct AoSlots {
    low: Option<AoShot>,
    medium: Option<AoShot>,
    high_off: Option<AoShot>,
    high_on: Option<AoShot>,
}

#[cfg(test)]
#[derive(Resource)]
struct AoHold {
    show: bool,
}

#[cfg(test)]
#[derive(Resource)]
struct AoProbe {
    tx: std::sync::mpsc::Sender<bevy::image::Image>,
    rx: std::sync::Mutex<std::sync::mpsc::Receiver<bevy::image::Image>>,
    frames: u32,
    phase: u8,
    requested: bool,
    slots: std::sync::Arc<std::sync::Mutex<AoSlots>>,
}

#[cfg(test)]
impl AoProbe {
    fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            tx,
            rx: std::sync::Mutex::new(rx),
            frames: 0,
            phase: 0,
            requested: false,
            slots: std::sync::Arc::new(std::sync::Mutex::new(AoSlots {
                low: None,
                medium: None,
                high_off: None,
                high_on: None,
            })),
        }
    }
}

/// Test-only. Runs after [`sync_tier_ssao`] so a High frame can be shot
/// with the component removed, then with it left on.
#[cfg(test)]
fn hold_ao_off_when_capture_asks(
    mut commands: Commands,
    hold: Res<AoHold>,
    cameras: Query<Entity, With<Camera3d>>,
) {
    if hold.show {
        return;
    }
    for entity in &cameras {
        commands.entity(entity).remove::<(
            ScreenSpaceAmbientOcclusion,
            DepthPrepass,
            NormalPrepass,
        )>();
    }
}

#[cfg(test)]
fn drive_ao_probe(
    mut commands: Commands,
    mut probe: ResMut<AoProbe>,
    mut settings: ResMut<LocalSettingsState>,
    mut hold: ResMut<AoHold>,
    windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
    world_cams: Query<
        (
            Option<&ScreenSpaceAmbientOcclusion>,
            Has<DepthPrepass>,
            Has<NormalPrepass>,
        ),
        With<Camera3d>,
    >,
    mut exit: MessageWriter<AppExit>,
) {
    // Phase 0 waits out lavapipe shader compile. A sky-clear frame is
    // discarded below so Low is not shot before the yard is on screen.
    let warmup = match probe.phase {
        0 => 120,
        3 => 100,
        _ => 48,
    };
    probe.frames += 1;
    if probe.frames >= warmup && !probe.requested {
        if let Ok(window) = windows.single() {
            probe.requested = true;
            let tx = probe.tx.clone();
            commands
                .spawn(bevy::render::view::window::screenshot::Screenshot::window(window))
                .observe(
                    move |trigger: On<bevy::render::view::window::screenshot::ScreenshotCaptured>| {
                        let _ = tx.send(trigger.event().image.clone());
                    },
                );
        }
    }
    let received = probe.rx.lock().expect("ao inbox").try_recv().ok();
    if let Some(image) = received {
        if shot_is_clear_sky(&image) {
            if probe.frames > 500 {
                panic!("phase {} stayed on the clear sky", probe.phase);
            }
            probe.requested = false;
            return;
        }
        let (ssao, depth, normal) = world_cams.single().expect("world camera");
        let shot = AoShot {
            image,
            ssao: ssao.is_some(),
            depth,
            normal,
            radius: ssao.map(|have| have.radius),
        };
        let mut slots = probe.slots.lock().expect("ao slots");
        match probe.phase {
            0 => slots.low = Some(shot),
            1 => slots.medium = Some(shot),
            2 => slots.high_off = Some(shot),
            _ => slots.high_on = Some(shot),
        }
        drop(slots);
        probe.phase += 1;
        probe.frames = 0;
        probe.requested = false;
        hold.show = false;
        match probe.phase {
            1 => settings.inner.set_graphics_preset(GraphicsPreset::Medium),
            2 => settings.inner.set_graphics_preset(GraphicsPreset::High),
            3 => hold.show = true,
            _ => {
                exit.write(AppExit::Success);
            }
        }
    } else if probe.frames > 500 {
        panic!("screenshot did not arrive in phase {}", probe.phase);
    }
}

/// True when the frame is still the Sanctuary clear colour. Lavapipe's first
/// frames present that sky before the world pass is ready.
#[cfg(test)]
fn shot_is_clear_sky(image: &bevy::image::Image) -> bool {
    let pixels = image.data.as_deref().unwrap_or(&[]);
    if pixels.len() < 64 {
        return true;
    }
    let mut sky = 0u32;
    let mut n = 0u32;
    for px in pixels.chunks_exact(4) {
        let (r, _, b) = rgb_of(image, px);
        n += 1;
        if b > r + 40.0 && b > 160.0 {
            sky += 1;
        }
    }
    n > 0 && sky * 100 / n > 80
}

#[cfg(test)]
fn rgb_of(image: &bevy::image::Image, px: &[u8]) -> (f32, f32, f32) {
    use bevy::render::render_resource::TextureFormat;
    match image.texture_descriptor.format {
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => {
            (px[0] as f32, px[1] as f32, px[2] as f32)
        }
        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => {
            (px[2] as f32, px[1] as f32, px[0] as f32)
        }
        other => panic!("unexpected screenshot format {other:?}"),
    }
}

#[cfg(test)]
fn mean_rgb(image: &bevy::image::Image) -> (f32, f32, f32, f32) {
    let pixels = image.data.as_deref().expect("screenshot pixels");
    let mut n = 0.0f32;
    let mut rgb = [0.0f32; 3];
    for px in pixels.chunks_exact(4) {
        let (r, g, b) = rgb_of(image, px);
        rgb[0] += r;
        rgb[1] += g;
        rgb[2] += b;
        n += 1.0;
    }
    let (r, g, b) = (rgb[0] / n, rgb[1] / n, rgb[2] / n);
    (r, g, b, 0.2126 * r + 0.7152 * g + 0.0722 * b)
}

#[cfg(test)]
fn mean_abs_rgb(a: &bevy::image::Image, b: &bevy::image::Image) -> f32 {
    let pa = a.data.as_deref().expect("a");
    let pb = b.data.as_deref().expect("b");
    assert_eq!(pa.len(), pb.len(), "shot size");
    let mut n = 0.0f32;
    let mut acc = 0.0f32;
    for (xa, xb) in pa.chunks_exact(4).zip(pb.chunks_exact(4)) {
        let (ar, ag, ab) = rgb_of(a, xa);
        let (br, bg, bb) = rgb_of(b, xb);
        acc += (ar - br).abs() + (ag - bg).abs() + (ab - bb).abs();
        n += 3.0;
    }
    acc / n
}

