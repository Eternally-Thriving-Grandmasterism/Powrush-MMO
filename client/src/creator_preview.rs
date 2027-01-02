//! CREATOR-PREVIEW-1 — the character creator shows the character the player will wear.
//!
//! Sherif, 2026-12-23 11:24 AM ET: "Character creator requires visible character to see
//! changes live as they're made for preview before confirmation." / "World of Warcraft does it well".
//!
//! While the creator is open, the licensed Quaternius rig wearing the Merge 106 hero armour kit
//! stands on a small stage, rendered by its own camera on its own render layer into an offscreen
//! image. That image is shown beside the creator menu. The stage lives far below the world and on
//! render layer 1, so neither the world camera nor the preview camera sees the other's scene.
//! Everything spawned here is despawned when the creator closes, so nothing leaks into the world.
//!
//! The preview shows the same body the world shows: the rig's outfit painted with the player's
//! lineage tint and the hero armour with its lineage cloth. The preview follows the draft
//! Peoples choice, and CREATOR-PREVIEW-1 r2 makes the in-world body match it: a committed
//! character, and a returning saved character on launch, wear the lineage of their Peoples.
//! Peoples, Class, and Appearance (skin tone, freckles, hair curl) preview live.
//! Heritage is an optional ancestry tag with no colour-coding (docs/CHARACTER_IDENTITY.md).

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};

use crate::human_presence::{
    traveler_body_lane, PLAYER_BODY_GLB, STAND_HEIGHT,
};
use crate::player_lineage::{outfit_color, outfit_for_material};
use crate::title_screen::{PersonaCreatorRoot, PersonaCreatorState};

/// Render layer used only by the creator preview stage, camera and lights.
pub const PREVIEW_LAYER: usize = 1;
/// Offscreen preview image size in pixels (portrait, so the figure reads large).
pub const PREVIEW_W: u32 = 420;
pub const PREVIEW_H: u32 = 620;
/// The stage sits far below the world, so even a stray layer-0 view never frames it.
const STAGE_Y: f32 = 0.0;
/// Radians per second the preview turns while a rotate button is held.
const TURN_RATE: f32 = 1.6;
/// Radians per pixel of horizontal drag on the preview.
const DRAG_RATE: f32 = 0.012;

/// Root of everything the preview spawns in the 3D world (stage, body, camera, lights).
#[derive(Component, Debug)]
pub struct CreatorPreviewStage;

/// The preview body root, turned by drag or the rotate buttons.
#[derive(Component, Debug)]
pub struct CreatorPreviewBody;

/// The UI image that shows the preview render.
#[derive(Component, Debug)]
pub struct CreatorPreviewImage;

/// Rotate buttons under the preview: `-1.0` turns one way, `1.0` the other.
#[derive(Component, Debug, Clone, Copy)]
pub struct CreatorPreviewTurnBtn(pub f32);

/// Marks the preview camera so it can be held on the stage.
#[derive(Component, Debug)]
pub struct CreatorPreviewCamera;

/// CREATOR-PREVIEW-1: the existing in-world lineage look for a creator Peoples choice. The five
/// Peoples are the five lineages, and each lineage already has its own outfit and hero cloth tint.
pub fn preview_lineage(race: shared::persona::MechanicalRace) -> crate::player_lineage::Lineage {
    use crate::player_lineage::Lineage;
    use shared::persona::MechanicalRace as R;
    match race {
        R::Human => Lineage::Human,
        R::Cydruid => Lineage::Cydruid,
        R::Quellorian => Lineage::Quellorian,
        R::Draek => Lineage::Draek,
        R::Ambrosian => Lineage::Ambrosian,
    }
}

/// CREATOR-PREVIEW-1 r2: set the in-world lineage to the lineage of `race`, the same mapping
/// the preview paints with ([`preview_lineage`]). Does nothing when the lineage is not present.
fn wear_peoples(lineage: Option<&mut crate::player_lineage::PlayerLineage>, race: shared::persona::MechanicalRace) {
    if let Some(lineage) = lineage {
        let want = preview_lineage(race);
        if lineage.current != want {
            lineage.current = want;
        }
    }
}

/// CREATOR-PREVIEW-1 r2: on launch, a returning saved character wears the lineage of its saved
/// Peoples. With no saved character the lineage keeps its default.
fn wear_saved_peoples_lineage(lineage: Option<ResMut<crate::player_lineage::PlayerLineage>>) {
    let Some(mut lineage) = lineage else { return };
    if let Some(saved) = shared::persona::PersonaCommit::load_or_none() {
        wear_peoples(Some(&mut lineage), saved.persona.mechanical_race);
        lineage.from_character = true;
    }
}

/// CREATOR-PREVIEW-1 r2: when a character is committed from the creator, the in-world body
/// takes the lineage of the committed Peoples, so the world shows what the preview showed.
/// Runs once per commit.
fn wear_committed_peoples_lineage(
    persona: Res<PersonaCreatorState>,
    mut lineage: Option<ResMut<crate::player_lineage::PlayerLineage>>,
    mut was_committed: Local<bool>,
) {
    let committed_now = persona.committed && !persona.open;
    let just_committed = committed_now && !*was_committed;
    *was_committed = committed_now;
    if just_committed {
        wear_peoples(lineage.as_deref_mut(), persona.draft.mechanical_race);
        if let Some(lineage) = lineage.as_deref_mut() {
            lineage.from_character = true;
        }
    }
}

/// CREATOR-PREVIEW-1: hero cloth on the preview body, painted from the draft Peoples choice and
/// left alone by the world lineage sync.
#[derive(Component, Debug)]
pub struct CreatorPreviewCloth;

/// Marks a preview outfit mesh that already wears its own cloned, lineage-painted material.
#[derive(Component, Debug)]
struct PreviewOutfitPainted(crate::player_lineage::Lineage);

/// The glTF material a preview outfit mesh started with, so a Peoples change repaints from the original.
#[derive(Component, Debug)]
struct PreviewOutfitSource(Handle<StandardMaterial>);

#[derive(Resource, Default)]
pub struct CreatorPreviewState {
    image: Option<Handle<Image>>,
    yaw: f32,
    dragging: bool,
    last_cursor_x: f32,
}

pub struct CreatorPreviewPlugin;

impl Plugin for CreatorPreviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CreatorPreviewState>()
            .add_systems(Startup, wear_saved_peoples_lineage)
            .add_systems(
            Update,
            (
                sync_creator_preview,
                tag_preview_layers,
                paint_preview_outfit,
                paint_preview_cloth,
                sync_hero_appearance,
                turn_creator_preview,
                hold_preview_camera,
                wear_committed_peoples_lineage,
            )
                .chain(),
        );
    }
}

fn creator_open(persona: &PersonaCreatorState) -> bool {
    persona.open && shared::persona::PERSONA_CREATOR_ENABLED
}

fn preview_layers() -> RenderLayers {
    RenderLayers::layer(PREVIEW_LAYER)
}

/// Assets the preview stage is built from.
#[derive(bevy::ecs::system::SystemParam)]
struct PreviewSpawnAssets<'w> {
    images: Option<ResMut<'w, Assets<Image>>>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
    asset_server: Option<Res<'w, AssetServer>>,
}

/// Spawns the stage while the creator is open and removes all of it when the creator closes.
fn sync_creator_preview(
    mut commands: Commands,
    persona: Res<PersonaCreatorState>,
    mut state: ResMut<CreatorPreviewState>,
    stages: Query<Entity, With<CreatorPreviewStage>>,
    preview_ui: Query<Entity, With<CreatorPreviewImage>>,
    creator_roots: Query<Entity, With<PersonaCreatorRoot>>,
    assets: PreviewSpawnAssets,
) {
    let PreviewSpawnAssets {
        images,
        meshes,
        materials,
        asset_server,
    } = assets;
    let want = creator_open(&persona);
    let have = !stages.is_empty();
    if !want {
        if have {
            for e in &stages {
                commands.entity(e).despawn();
            }
            for e in &preview_ui {
                commands.entity(e).despawn();
            }
            info!(target: "powrush::creator_preview", "creator preview removed");
        }
        state.dragging = false;
        return;
    }
    if have {
        return;
    }
    let (Some(mut images), Some(mut meshes), Some(mut materials), Some(asset_server)) =
        (images, meshes, materials, asset_server)
    else {
        return;
    };
    let Some(creator_root) = creator_roots.iter().next() else {
        return;
    };

    let mut image = Image::new_target_texture(
        PREVIEW_W,
        PREVIEW_H,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(image);
    state.image = Some(image.clone());
    state.yaw = 0.0;

    // UI: the preview image beside the menu, with two plain rotate buttons under it.
    let ui = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                margin: UiRect::left(Val::Px(28.0)),
                ..default()
            },
            CreatorPreviewImage,
            ChildOf(creator_root),
        ))
        .with_children(|col| {
            col.spawn((
                Node {
                    width: Val::Px(PREVIEW_W as f32),
                    height: Val::Px(PREVIEW_H as f32),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BorderColor::all(crate::ui_kit::TITLE_BORDER),
                ImageNode::new(image.clone()),
                CreatorPreviewDragArea,
                crate::ui_theme::RaceChrome,
            ))
            .with_child(crate::ui_theme::class_trim_bar());
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|row| {
                for (glyph, dir) in [("\u{2039}", -1.0_f32), ("\u{203A}", 1.0_f32)] {
                    row.spawn((
                        bevy::ui_widgets::Button,
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor::all(crate::ui_kit::TITLE_BORDER),
                        BackgroundColor(crate::ui_kit::TITLE_BTN_BG),
                        CreatorPreviewTurnBtn(dir),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(glyph),
                            TextFont {
                                font_size: FontSize::Px(16.0 / 1.2),
                                ..default()
                            },
                            TextColor(crate::ui_kit::TITLE_TEXT_PRIMARY),
                        ));
                    });
                }
            });
        })
        .id();
    let _ = ui;

    // 3D stage on the preview layer.
    let stage = commands
        .spawn((
            Transform::from_xyz(0.0, STAGE_Y, 0.0),
            Visibility::default(),
            CreatorPreviewStage,
            preview_layers(),
            Name::new("CreatorPreviewStage"),
        ))
        .id();

    let rig = traveler_body_lane(
        asset_present(PLAYER_BODY_GLB),
        true,
        false,
    );
    let body = if rig {
        let c = commands.spawn((
            Transform::from_xyz(0.0, STAND_HEIGHT, 0.0)
                .with_rotation(Quat::from_rotation_y(state.yaw)),
            Visibility::default(),
            CreatorPreviewBody,
            ChildOf(stage),
            Name::new("CreatorPreviewBody"),
        ));
        let body = c.id();
        commands.spawn((
            WorldAssetRoot(
                asset_server.load(GltfAssetLabel::Scene(0).from_asset(PLAYER_BODY_GLB)),
            ),
            Transform::from_xyz(0.0, -STAND_HEIGHT, 0.0),
            Visibility::default(),
            ChildOf(body),
            Name::new("CreatorPreviewBodyScene"),
        ));
        info!(target: "powrush::creator_preview", "creator preview wears the licensed Quaternius rig");
        body
    } else {
        // No-file fallback: the plain body the world falls back to, dressed by the hero armour.
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.34, 0.80),
            perceptual_roughness: 0.7,
            ..default()
        });
        let hips = meshes.add(Capsule3d::new(0.17, 0.34));
        let head = meshes.add(Sphere::new(0.15));
        let body = commands
            .spawn((
                Mesh3d(hips),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, STAND_HEIGHT, 0.0)
                    .with_rotation(Quat::from_rotation_y(state.yaw)),
                Visibility::default(),
                CreatorPreviewBody,
                ChildOf(stage),
                Name::new("CreatorPreviewBody"),
            ))
            .id();
        commands.spawn((
            Mesh3d(head),
            MeshMaterial3d(mat),
            Transform::from_xyz(0.0, 0.66, 0.0),
            Visibility::default(),
            ChildOf(body),
        ));
        body
    };
    commands.entity(body).insert(CreatorPreviewDress);

    // Grounded stage: a round stone plinth with a gold rim.
    let plinth = meshes.add(Cylinder::new(0.95, 0.10));
    let rim = meshes.add(Cylinder::new(1.0, 0.04));
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.30, 0.40),
        perceptual_roughness: 0.85,
        ..default()
    });
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.69, 0.32),
        metallic: 0.8,
        perceptual_roughness: 0.3,
        ..default()
    });
    commands.spawn((
        Mesh3d(rim),
        MeshMaterial3d(gold),
        Transform::from_xyz(0.0, 0.02, 0.0),
        ChildOf(stage),
        Name::new("CreatorPreviewStageRim"),
    ));
    commands.spawn((
        Mesh3d(plinth),
        MeshMaterial3d(stone),
        Transform::from_xyz(0.0, 0.08, 0.0),
        ChildOf(stage),
        Name::new("CreatorPreviewStagePlinth"),
    ));

    // Camera and lights on the preview layer only.
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.07, 0.05, 0.11)),
            ..default()
        },
        RenderTarget::Image(ImageRenderTarget {
            handle: image,
            scale_factor: 1.0,
        }),
        crate::climate_plane::WORLD_TONEMAPPING,
        crate::climate_plane::world_color_grading(),
        Transform::from_xyz(0.0, STAGE_Y + 2.9, 4.0).looking_at(Vec3::new(0.0, STAGE_Y + 0.85, 0.0), Vec3::Y),
        bevy::render::view::Msaa::Off,
        preview_layers(),
        CreatorPreviewCamera,
        ChildOf(stage),
        Name::new("CreatorPreviewCamera"),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            ..default()
        },
        Transform::from_xyz(2.0, STAGE_Y + 4.0, 3.0).looking_at(Vec3::new(0.0, STAGE_Y + 1.0, 0.0), Vec3::Y),
        preview_layers(),
        ChildOf(stage),
        Name::new("CreatorPreviewKeyLight"),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 3_500.0,
            color: Color::srgb(0.75, 0.78, 1.0),
            ..default()
        },
        Transform::from_xyz(-2.5, STAGE_Y + 2.5, -3.0).looking_at(Vec3::new(0.0, STAGE_Y + 1.0, 0.0), Vec3::Y),
        preview_layers(),
        ChildOf(stage),
        Name::new("CreatorPreviewRimLight"),
    ));
}

/// The preview image area accepts a horizontal drag to turn the character.
#[derive(Component, Debug)]
pub struct CreatorPreviewDragArea;

/// Marks the preview body so the hero armour kit dresses it like the world body.
#[derive(Component, Debug)]
pub struct CreatorPreviewDress;

fn asset_present(path: &str) -> bool {
    crate::title_screen::gltf_integration::asset_file_present(path)
}

/// Render layers are not inherited, so every descendant of the stage joins the preview layer.
fn tag_preview_layers(
    mut commands: Commands,
    stages: Query<Entity, With<CreatorPreviewStage>>,
    children: Query<&Children>,
    layers: Query<Option<&RenderLayers>>,
) {
    let want = preview_layers();
    for stage in &stages {
        for e in children.iter_descendants(stage) {
            if layers.get(e).ok().flatten() != Some(&want) {
                commands.entity(e).insert(want.clone());
            }
        }
    }
}

/// Paints the preview rig's outfit with the player's lineage tint, on its own cloned materials,
/// exactly as `paint_traveler_outfit` paints the world body.
fn paint_preview_outfit(
    mut commands: Commands,
    persona: Res<PersonaCreatorState>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bodies: Query<Entity, With<CreatorPreviewBody>>,
    children: Query<&Children>,
    cloth: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    marks: Query<(Option<&PreviewOutfitPainted>, Option<&PreviewOutfitSource>)>,
) {
    let lin = preview_lineage(persona.draft.mechanical_race);
    for body in &bodies {
        for desc in children.iter_descendants(body) {
            let Ok((name, handle)) = cloth.get(desc) else { continue };
            let Some(part) = outfit_for_material(&name.0) else { continue };
            let (painted, shared_src) = marks.get(desc).unwrap_or((None, None));
            if painted.is_some_and(|p| p.0 == lin) {
                continue;
            }
            let src = shared_src.map_or_else(|| handle.0.clone(), |s| s.0.clone());
            let Some(base) = materials.get(&src).cloned() else { continue };
            let want = outfit_color(part, lin, false);
            let mine = materials.add(StandardMaterial { base_color: want, ..base });
            commands.entity(desc).insert((
                MeshMaterial3d(mine),
                part,
                PreviewOutfitPainted(lin),
                PreviewOutfitSource(src),
            ));
        }
    }
}

/// Turns the preview: drag across the image, or hold a rotate button.
fn turn_creator_preview(
    persona: Res<PersonaCreatorState>,
    (time, buttons): (Res<Time>, Res<ButtonInput<MouseButton>>),
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    area: Query<Option<&bevy::picking::hover::Hovered>, With<CreatorPreviewDragArea>>,
    turns: Query<(&CreatorPreviewTurnBtn, Has<bevy::ui::Pressed>)>,
    mut state: ResMut<CreatorPreviewState>,
    mut bodies: Query<&mut Transform, With<CreatorPreviewBody>>,
) {
    if !creator_open(&persona) {
        return;
    }
    let mut delta = 0.0;
    for (t, pressed) in &turns {
        if pressed {
            delta += t.0 * TURN_RATE * time.delta_secs();
        }
    }
    let cursor_x = windows.iter().next().and_then(|w| w.cursor_position()).map(|p| p.x);
    let over = area.iter().any(|h| h.is_some_and(|h| h.get()));
    if buttons.just_pressed(MouseButton::Left) && over {
        state.dragging = true;
        state.last_cursor_x = cursor_x.unwrap_or(state.last_cursor_x);
    }
    if !buttons.pressed(MouseButton::Left) {
        state.dragging = false;
    }
    if state.dragging {
        if let Some(x) = cursor_x {
            delta += (x - state.last_cursor_x) * DRAG_RATE;
            state.last_cursor_x = x;
        }
    }
    if delta != 0.0 {
        state.yaw += delta;
        for mut tf in &mut bodies {
            tf.rotation = Quat::from_rotation_y(state.yaw);
        }
    }
}

/// The world's follow-camera systems move every Camera3d. Keep the preview camera framed on its stage.
fn hold_preview_camera(mut cams: Query<&mut Transform, With<CreatorPreviewCamera>>) {
    let want = Transform::from_xyz(0.0, STAGE_Y + 2.9, 4.0)
        .looking_at(Vec3::new(0.0, STAGE_Y + 0.85, 0.0), Vec3::Y);
    for mut tf in &mut cams {
        if *tf != want {
            *tf = want;
        }
    }
}

/// Paints the preview's hero cape and tabard with the draft Peoples lineage cloth colour.
fn paint_preview_cloth(
    mut commands: Commands,
    persona: Res<PersonaCreatorState>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bodies: Query<Entity, With<CreatorPreviewBody>>,
    children: Query<&Children>,
    cloth: Query<
        (&MeshMaterial3d<StandardMaterial>, Has<CreatorPreviewCloth>),
        With<crate::hero_armour::HeroLineageCloth>,
    >,
    mut last: Local<Option<crate::player_lineage::Lineage>>,
) {
    let lin = preview_lineage(persona.draft.mechanical_race);
    let want = crate::hero_armour::hero_cloth_color(lin);
    for body in &bodies {
        for desc in children.iter_descendants(body) {
            let Ok((h, marked)) = cloth.get(desc) else {
                continue;
            };
            if !marked || *last != Some(lin) {
                if let Some(mut m) = materials.get_mut(&h.0) {
                    m.base_color = want;
                }
            }
            if !marked {
                commands.entity(desc).insert(CreatorPreviewCloth);
            }
        }
    }
    *last = Some(lin);
}

// ---- CREATOR-APPEARANCE-LOOK-1: the Appearance row shows live on the hero -------------------

/// CREATOR-APPEARANCE-LOOK-1: the five canon skin tone words of the Appearance row
/// (`skin_tone_word`), each with its own skin colour. "medium" is the rig's own authored
/// Skin colour, so a default character looks exactly as before.
pub fn appearance_skin_color(skin_melanin: f32) -> Color {
    match crate::title_screen::skin_tone_word(skin_melanin) {
        "fair" => Color::srgb(0.93, 0.80, 0.70),
        "light" => Color::srgb(0.84, 0.71, 0.58),
        "medium" => Color::srgb(0.731, 0.613, 0.474),
        "tan" => Color::srgb(0.56, 0.40, 0.28),
        _ => Color::srgb(0.36, 0.24, 0.16),
    }
}

/// CREATOR-APPEARANCE-LOOK-1: the Appearance the world body wears: the kept or committed
/// draft, else the saved character, else the default.
fn world_appearance(persona: &PersonaCreatorState) -> shared::persona::Phenotype {
    if persona.kept_local || persona.committed {
        return persona.draft.presentation.phenotype.clone();
    }
    shared::persona::PersonaCommit::load_or_none()
        .map_or_else(shared::persona::Phenotype::default, |c| c.persona.presentation.phenotype)
}

/// Marks a rig Skin mesh painted by CREATOR-APPEARANCE-LOOK-1 and the tone it wears.
#[derive(Component, Debug, Clone, Copy)]
struct AppearanceSkinPainted(usize);

/// The rig's own shared Skin material, kept so repaints never clone a clone.
#[derive(Component, Debug, Clone)]
struct AppearanceSkinSource(Handle<StandardMaterial>);

fn skin_tone_index(skin_melanin: f32) -> usize {
    match crate::title_screen::skin_tone_word(skin_melanin) {
        "fair" => 0,
        "light" => 1,
        "medium" => 2,
        "tan" => 3,
        _ => 4,
    }
}

/// Freckle spots on the face, in the Head bone's space (metres once the bone scale is undone).
const FRECKLE_SPOTS: [Vec3; 8] = [
    Vec3::new(0.0415, 0.0664, 0.1120),
    Vec3::new(0.0526, 0.1053, 0.1120),
    Vec3::new(0.0300, 0.0800, 0.1120),
    Vec3::new(0.0470, 0.0870, 0.1120),
    Vec3::new(-0.0485, 0.0666, 0.1120),
    Vec3::new(-0.0594, 0.1056, 0.1120),
    Vec3::new(-0.0360, 0.0800, 0.1120),
    Vec3::new(-0.0530, 0.0870, 0.1120),
];

type AppearanceSkinQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static GltfMaterialName,
        &'static MeshMaterial3d<StandardMaterial>,
        Option<&'static AppearanceSkinPainted>,
        Option<&'static AppearanceSkinSource>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct AppearanceBodies<'w, 's> {
    preview: Query<'w, 's, Entity, With<CreatorPreviewBody>>,
    world: Query<
        'w,
        's,
        Entity,
        (
            With<crate::human_presence::HumanPresence>,
            With<crate::human_presence::TravelerBodyRoot>,
        ),
    >,
    children: Query<'w, 's, &'static Children>,
    skins: AppearanceSkinQuery<'w, 's>,
    names: Query<'w, 's, &'static Name>,
    heads_with: Query<'w, 's, (), With<AppearanceFreckles>>,
    hair: Query<'w, 's, &'static AppearanceHair>,
}

/// CREATOR-HAIR-LOOK-1: the four canon hair curl words, as a style index.
pub fn hair_curl_index(hair_curl: f32) -> u8 {
    match crate::title_screen::hair_curl_word(hair_curl) {
        "straight" => 0,
        "wavy" => 1,
        "curly" => 2,
        _ => 3,
    }
}

/// Marks the sculpted hair group under a Head bone, and the style it shows.
#[derive(Component, Debug, Clone, Copy)]
struct AppearanceHair(u8);

/// CREATOR-HAIR-LOOK-1: the rig's authored Hair colour, warm dark brown.
fn authored_hair_color() -> Color {
    Color::linear_rgb(0.0534, 0.0219, 0.0072)
}

/// Hair lobes in the Head bone's space (metres once the bone scale is undone):
/// centre, then radii. Each lobe overlaps the authored hair so the form stays snug.
fn hair_lobes(style: u8) -> Vec<(Vec3, Vec3)> {
    match style {
        // Sleek straight crown, close to the skull, with two straight side locks.
        0 => vec![
            (Vec3::new(0.0, 0.214, -0.010), Vec3::new(0.120, 0.074, 0.132)),
            (Vec3::new(0.112, 0.100, -0.020), Vec3::new(0.018, 0.088, 0.034)),
            (Vec3::new(-0.112, 0.100, -0.020), Vec3::new(0.018, 0.088, 0.034)),
        ],
        // Flowing wavy volume: a crown close to straight, with longer side waves that stay joined to the head.
        1 => vec![
            (Vec3::new(0.0, 0.208, -0.010), Vec3::new(0.118, 0.070, 0.128)),
            (Vec3::new(0.108, 0.095, -0.012), Vec3::new(0.026, 0.100, 0.046)),
            (Vec3::new(-0.108, 0.095, -0.012), Vec3::new(0.026, 0.100, 0.046)),
            (Vec3::new(0.100, 0.155, 0.028), Vec3::new(0.024, 0.042, 0.036)),
            (Vec3::new(-0.100, 0.155, 0.028), Vec3::new(0.024, 0.042, 0.036)),
            (Vec3::new(0.070, 0.160, -0.078), Vec3::new(0.040, 0.058, 0.046)),
            (Vec3::new(-0.070, 0.160, -0.078), Vec3::new(0.040, 0.058, 0.046)),
        ],
        // Sculpted rounded curls: a rounded crown over the bangs, with curl bumps merged into
        // the outline and side curls that carry the hair down beside the temples.
        2 => vec![
            (Vec3::new(0.0, 0.200, 0.010), Vec3::new(0.122, 0.076, 0.140)),
            (Vec3::new(0.062, 0.236, 0.018), Vec3::new(0.034, 0.028, 0.034)),
            (Vec3::new(-0.062, 0.236, 0.018), Vec3::new(0.034, 0.028, 0.034)),
            (Vec3::new(0.0, 0.246, -0.028), Vec3::new(0.036, 0.026, 0.036)),
            (Vec3::new(0.100, 0.160, -0.006), Vec3::new(0.030, 0.052, 0.046)),
            (Vec3::new(-0.100, 0.160, -0.006), Vec3::new(0.030, 0.052, 0.046)),
            (Vec3::new(0.058, 0.168, 0.078), Vec3::new(0.030, 0.026, 0.028)),
            (Vec3::new(-0.058, 0.168, 0.078), Vec3::new(0.030, 0.026, 0.028)),
        ],
        // Fuller coiled crown, lowered onto the skull. One rounded mass carries the front
        // hairline forward and down over the bangs. Side and back lobes wrap down the skull
        // so the outline stays one rounded mass instead of a cap with a rim.
        _ => vec![
            (Vec3::new(0.0, 0.198, 0.018), Vec3::new(0.128, 0.084, 0.146)),
            (Vec3::new(0.0, 0.186, -0.070), Vec3::new(0.110, 0.070, 0.066)),
            (Vec3::new(0.096, 0.150, -0.006), Vec3::new(0.036, 0.064, 0.078)),
            (Vec3::new(-0.096, 0.150, -0.006), Vec3::new(0.036, 0.064, 0.078)),
            (Vec3::new(0.0, 0.150, -0.090), Vec3::new(0.096, 0.060, 0.050)),
            (Vec3::new(0.0, 0.092, -0.112), Vec3::new(0.086, 0.066, 0.058)),
            (Vec3::new(0.046, 0.236, -0.010), Vec3::new(0.040, 0.026, 0.040)),
            (Vec3::new(-0.046, 0.236, -0.010), Vec3::new(0.040, 0.026, 0.040)),
        ],
    }
}

fn hair_style_mesh(meshes: &mut Assets<Mesh>, style: u8) -> Handle<Mesh> {
    let lobes = hair_lobes(style);
    let mut merged: Option<Mesh> = None;
    for (center, radii) in lobes {
        let mut lobe = Sphere::new(1.0).mesh().uv(20, 12);
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = lobe.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            for p in pos.iter_mut() {
                p[0] = p[0] * radii.x + center.x;
                p[1] = p[1] * radii.y + center.y;
                p[2] = p[2] * radii.z + center.z;
            }
        }
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(nrm)) = lobe.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
            for n in nrm.iter_mut() {
                let v = Vec3::new(n[0] / radii.x, n[1] / radii.y, n[2] / radii.z).normalize_or_zero();
                n[0] = v.x;
                n[1] = v.y;
                n[2] = v.z;
            }
        }
        match &mut merged {
            Some(base) => {
                base.merge(&lobe).expect("hair lobes share one vertex layout");
            }
            None => merged = Some(lobe),
        }
    }
    meshes.add(merged.expect("each hair style has lobes"))
}

/// Marks the freckle group under a Head bone.
#[derive(Component, Debug)]
struct AppearanceFreckles;

/// Paints the rig's Skin with the chosen skin tone and shows freckles when chosen, on the
/// creator preview (following the open draft) and on the world body (following the kept,
/// committed or saved character). Only cloned materials are written, so townsfolk that share
/// the rig file keep their own look.
fn sync_hero_appearance(
    mut commands: Commands,
    persona: Option<Res<PersonaCreatorState>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    bodies_q: AppearanceBodies,
    mut freckle_mesh: Local<Option<Handle<Mesh>>>,
) {
    let AppearanceBodies { preview, world, children, skins, names, heads_with, hair } = bodies_q;
    let Some(persona) = persona else { return };
    let world_look = world_appearance(&persona);
    let draft = persona.draft.presentation.phenotype.clone();
    let bodies = preview
        .iter()
        .map(|e| (e, draft.clone()))
        .chain(world.iter().map(|e| (e, world_look.clone())));
    for (body, look) in bodies {
        let tone = skin_tone_index(look.skin_melanin);
        let want = appearance_skin_color(look.skin_melanin);
        let mut head = None;
        for desc in children.iter_descendants(body) {
            if names.get(desc).is_ok_and(|n| n.as_str() == "Head") {
                head = Some(desc);
            }
            let Ok((name, handle, painted, source)) = skins.get(desc) else { continue };
            if name.0 != "Skin" {
                continue;
            }
            if painted.is_some_and(|p| p.0 == tone) {
                continue;
            }
            if painted.is_some() {
                if let Some(mut m) = materials.get_mut(&handle.0) {
                    m.base_color = want;
                }
                commands.entity(desc).insert(AppearanceSkinPainted(tone));
                continue;
            }
            let src = source.map_or_else(|| handle.0.clone(), |s| s.0.clone());
            let Some(base) = materials.get(&src).cloned() else { continue };
            let mine = materials.add(StandardMaterial { base_color: want, ..base });
            commands.entity(desc).insert((
                MeshMaterial3d(mine),
                AppearanceSkinPainted(tone),
                AppearanceSkinSource(src),
            ));
        }
        let Some(head) = head else { continue };
        let existing: Vec<Entity> = children
            .get(head)
            .map(|c| c.iter().filter(|&k| heads_with.contains(k)).collect())
            .unwrap_or_default();
        if !look.freckles {
            for g in existing {
                commands.entity(g).despawn();
            }
        } else if existing.is_empty() {
            let mesh = freckle_mesh
                .get_or_insert_with(|| meshes.add(Sphere::new(0.0065).mesh().ico(1).unwrap()))
                .clone();
            let skin = appearance_skin_color(look.skin_melanin).to_srgba();
            let mat = materials.add(StandardMaterial {
                base_color: Color::srgb(skin.red * 0.55, skin.green * 0.42, skin.blue * 0.36),
                perceptual_roughness: 0.8,
                ..default()
            });
            commands.entity(head).with_children(|h| {
                h.spawn((
                    Transform::from_scale(Vec3::splat(0.01)),
                    Visibility::Inherited,
                    AppearanceFreckles,
                    Name::new("HeroAppearanceFreckles"),
                ))
                .with_children(|g| {
                    for (i, spot) in FRECKLE_SPOTS.iter().enumerate() {
                        g.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_translation(*spot).with_scale(Vec3::new(1.0, 0.8, 0.7)),
                            Name::new(format!("HeroAppearanceFreckle{i}")),
                        ));
                    }
                });
            });
        }
        let style = hair_curl_index(look.hair_curl);
        let worn: Vec<(Entity, u8)> = children
            .get(head)
            .map(|c| {
                c.iter()
                    .filter_map(|k| hair.get(k).ok().map(|h| (k, h.0)))
                    .collect()
            })
            .unwrap_or_default();
        if worn.iter().any(|(_, worn_style)| *worn_style == style) && worn.len() == 1 {
            continue;
        }
        for (g, _) in &worn {
            commands.entity(*g).despawn();
        }
        let mesh = hair_style_mesh(&mut meshes, style);
        let mat = materials.add(StandardMaterial {
            base_color: authored_hair_color(),
            perceptual_roughness: 0.72,
            ..default()
        });
        commands.entity(head).with_children(|h| {
            h.spawn((
                Transform::from_scale(Vec3::splat(0.01)),
                Visibility::Inherited,
                AppearanceHair(style),
                Name::new("HeroAppearanceHair"),
                Mesh3d(mesh),
                MeshMaterial3d(mat),
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::human_presence::{HumanPresence, TravelerBodyRoot};

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<PersonaCreatorState>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_plugins(CreatorPreviewPlugin);
        app.world_mut().spawn((Node::default(), PersonaCreatorRoot));
        app
    }

    #[test]
    fn creator_preview_1_peoples_map_to_the_existing_lineage_looks() {
        use crate::player_lineage::Lineage;
        use shared::persona::MechanicalRace as R;
        let pairs = [
            (R::Human, Lineage::Human),
            (R::Cydruid, Lineage::Cydruid),
            (R::Quellorian, Lineage::Quellorian),
            (R::Draek, Lineage::Draek),
            (R::Ambrosian, Lineage::Ambrosian),
        ];
        for (r, l) in pairs {
            assert_eq!(preview_lineage(r), l);
        }
        let cloths: Vec<_> = pairs.iter().map(|(_, l)| crate::hero_armour::hero_cloth_color(*l).to_srgba()).collect();
        for i in 0..cloths.len() {
            for j in i + 1..cloths.len() {
                assert_ne!(cloths[i], cloths[j], "each Peoples shows its own existing cloth tint");
            }
        }
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).count()
    }

    #[test]
    fn creator_preview_1_shows_only_while_the_creator_is_open_and_cleans_up() {
        let mut app = app();
        app.update();
        assert_eq!(count::<CreatorPreviewStage>(&mut app), 0, "closed creator spawns no preview");
        app.world_mut().resource_mut::<PersonaCreatorState>().open = true;
        app.update();
        app.update();
        assert_eq!(count::<CreatorPreviewStage>(&mut app), 1, "open creator shows one preview stage");
        assert_eq!(count::<CreatorPreviewBody>(&mut app), 1, "one preview body");
        assert_eq!(count::<CreatorPreviewImage>(&mut app), 1, "one preview image beside the menu");
        app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
        app.update();
        app.update();
        assert_eq!(count::<CreatorPreviewStage>(&mut app), 0, "closing removes the stage");
        assert_eq!(count::<CreatorPreviewImage>(&mut app), 0, "closing removes the preview image");
        assert_eq!(count::<CreatorPreviewBody>(&mut app), 0, "closing removes the preview body");
    }

    #[test]
    fn creator_preview_1_preview_is_never_the_world_player() {
        let mut app = app();
        app.world_mut().resource_mut::<PersonaCreatorState>().open = true;
        app.update();
        app.update();
        let mut q = app.world_mut().query_filtered::<Entity, Or<(With<HumanPresence>, With<TravelerBodyRoot>)>>();
        assert_eq!(q.iter(app.world()).count(), 0, "preview carries no world player markers");
    }

    #[test]
    fn creator_preview_1_stage_and_its_children_use_the_preview_layer() {
        let mut app = app();
        app.world_mut().resource_mut::<PersonaCreatorState>().open = true;
        app.update();
        app.update();
        app.update();
        let want = RenderLayers::layer(PREVIEW_LAYER);
        let stage = app.world_mut().query_filtered::<Entity, With<CreatorPreviewStage>>().single(app.world()).unwrap();
        let kids: Vec<Entity> = app.world().get::<Children>(stage).map(|c| c.iter().collect()).unwrap_or_default();
        assert!(!kids.is_empty());
        for k in kids {
            assert_eq!(app.world().get::<RenderLayers>(k), Some(&want), "stage child on the preview layer");
        }
        assert_ne!(PREVIEW_LAYER, 0);
    }

    #[test]
    fn creator_preview_1_r2_committed_peoples_becomes_the_in_world_lineage() {
        use crate::player_lineage::{Lineage, PlayerLineage};
        use shared::persona::MechanicalRace as R;
        let mut app = app();
        app.init_resource::<PlayerLineage>();
        app.update();
        assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human, "no saved character keeps the default");
        {
            let mut p = app.world_mut().resource_mut::<PersonaCreatorState>();
            p.open = true;
            p.draft.mechanical_race = R::Draek;
        }
        app.update();
        assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Human, "an open draft does not touch the world yet");
        {
            let mut p = app.world_mut().resource_mut::<PersonaCreatorState>();
            p.committed = true;
            p.open = false;
        }
        app.update();
        assert_eq!(app.world().resource::<PlayerLineage>().current, preview_lineage(R::Draek), "the committed Peoples becomes the in-world lineage");
        assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Draek);
        // The C cycle stays in place after the commit.
        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Draek.next();
        app.update();
        app.update();
        assert_eq!(app.world().resource::<PlayerLineage>().current, Lineage::Draek.next(), "later frames do not undo a C cycle");
        for r in [R::Human, R::Cydruid, R::Quellorian, R::Draek, R::Ambrosian] {
            let mut l = PlayerLineage::default();
            wear_peoples(Some(&mut l), r);
            assert_eq!(l.current, preview_lineage(r), "saved Peoples {r:?} is worn on launch");
        }
    }

    #[test]
    fn creator_appearance_look_1_five_canon_skin_tones_each_have_their_own_colour() {
        let tones: Vec<Color> = [0.1, 0.3, 0.5, 0.7, 0.9].iter().map(|&v| appearance_skin_color(v)).collect();
        for i in 0..tones.len() {
            for j in (i + 1)..tones.len() {
                assert_ne!(tones[i], tones[j], "skin tones {i} and {j} look different");
            }
        }
        assert_eq!(appearance_skin_color(0.5), Color::srgb(0.731, 0.613, 0.474), "medium keeps the rig's authored Skin colour");
        let words: Vec<&str> = [0.1, 0.3, 0.5, 0.7, 0.9].iter().map(|&v| crate::title_screen::skin_tone_word(v)).collect();
        assert_eq!(words, ["fair", "light", "medium", "tan", "deep"]);
    }

    #[test]
    fn creator_appearance_look_1_appearance_row_cycles_change_the_skin_tone() {
        let mut ph = shared::persona::Phenotype::default();
        let mut seen = vec![skin_tone_index(ph.skin_melanin)];
        for _ in 0..10 {
            crate::title_screen::nudge_phenotype_paint(&mut ph);
            let t = skin_tone_index(ph.skin_melanin);
            if !seen.contains(&t) {
                seen.push(t);
            }
        }
        assert_eq!(seen.len(), 5, "cycling the Appearance row reaches all five canon skin tones");
    }

    #[test]
    fn creator_appearance_look_1_freckle_spots_sit_on_both_cheeks() {
        assert!(FRECKLE_SPOTS.iter().any(|s| s.x > 0.0));
        assert!(FRECKLE_SPOTS.iter().any(|s| s.x < 0.0));
        for s in FRECKLE_SPOTS {
            assert!(s.z > 0.1, "freckles sit in front of the face surface");
        }
    }

    #[test]
    fn creator_hair_look_1_four_canon_curl_words_map_to_distinct_styles() {
        let words: Vec<&str> = [0.1, 0.3, 0.6, 0.9]
            .iter()
            .map(|&v| crate::title_screen::hair_curl_word(v))
            .collect();
        assert_eq!(words, ["straight", "wavy", "curly", "coiled"]);
        let styles: Vec<u8> = [0.1, 0.3, 0.6, 0.9].iter().map(|&v| hair_curl_index(v)).collect();
        assert_eq!(styles, [0, 1, 2, 3]);
        for i in 0..4u8 {
            for j in (i + 1)..4u8 {
                assert_ne!(hair_lobes(i), hair_lobes(j), "styles {i} and {j} share geometry");
            }
            assert!(!hair_lobes(i).is_empty());
        }
    }

    #[test]
    fn creator_hair_look_1_cycling_appearance_reaches_every_hair_curl() {
        let mut ph = shared::persona::Phenotype::default();
        let mut seen = vec![hair_curl_index(ph.hair_curl)];
        for _ in 0..12 {
            crate::title_screen::nudge_phenotype_paint(&mut ph);
            let style = hair_curl_index(ph.hair_curl);
            if !seen.contains(&style) {
                seen.push(style);
            }
        }
        seen.sort();
        assert_eq!(seen, [0, 1, 2, 3], "cycling Appearance reaches straight, wavy, curly and coiled");
    }

    #[test]
    fn creator_hair_look_1_lobes_stay_on_the_head_and_off_the_face() {
        for style in 0..4u8 {
            for (center, radii) in hair_lobes(style) {
                assert!(center.y + radii.y < 0.36, "style {style} floats above the crown");
                // Straight side locks hang beside the ears; crown lobes stay above the jaw.
                let floor = if center.x.abs() > 0.08 { -0.01 } else { 0.02 };
                assert!(center.y - radii.y > floor, "style {style} drops below the jaw");
                assert!(center.x.abs() + radii.x < 0.20, "style {style} sticks out past the head");
                // Front of the face is about z 0.11 at cheek height. Lobes stay above the brow or behind the face.
                let front = center.z + radii.z;
                if center.y < 0.14 {
                    assert!(front < 0.06, "style {style} crosses the face at {center:?}");
                }
            }
        }
    }

    #[test]
    fn creator_hair_look_1_kept_draft_carries_its_hair_curl_into_the_world() {
        let mut persona = PersonaCreatorState::default();
        persona.draft.presentation.phenotype.hair_curl = 0.9;
        persona.kept_local = true;
        let look = world_appearance(&persona);
        assert_eq!(crate::title_screen::hair_curl_word(look.hair_curl), "coiled");
        assert_eq!(hair_curl_index(look.hair_curl), 3);
        persona.draft.presentation.phenotype.hair_curl = 0.1;
        let look = world_appearance(&persona);
        assert_eq!(crate::title_screen::hair_curl_word(look.hair_curl), "straight");
    }
}