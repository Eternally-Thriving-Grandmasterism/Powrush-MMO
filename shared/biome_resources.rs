//! BIOME-RESOURCE-RULES-1: biome-logical wild resource placement rules
//! (docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md §1, Sherif t3387u, 2026-12-20: resources spawn in
//! biome-logical areas, mining and ore around hilly, rocky and underwater areas, herbs and mushrooms in forests).
//!
//! Pure, deterministic data and helpers: a spawn point carries a [`BiomeTag`], a [`TerrainFeature`], an elevation
//! and a water depth. [`spawn_fits`] says whether a wild [`ResourceKind`] belongs there, and
//! [`assert_resource_biome_fit`] is the §1.3 CI invariant over a list of spawns. No clock, no RNG, no hash order.
//! No client wiring yet: tagging and moving the live Ore Veins changes what players see, so that stays a later
//! visual step. Online grey.

/// The biome a spawn point sits in (doc §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BiomeTag {
    /// Rocky hills, ridges, cliff bases, crags and caves.
    RockyHills,
    /// Underwater reefs, lakebeds and trenches.
    Underwater,
    /// Forests, shaded canopies, mossy roots and damp hollows.
    Forest,
    /// Plains, meadows and ruins.
    Plains,
    /// Paved plazas and Sanctuary roads.
    PavedPlaza,
}

/// The ground under a spawn point (doc §1 "Terrain features").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TerrainFeature {
    PavedPlaza,
    FlatGrass,
    RockySlope,
    CliffBase,
    ForestFloor,
    ShadedRoot,
    CoastalShelf,
    DeepWater,
}

impl TerrainFeature {
    /// Every terrain feature, in doc order.
    pub const ALL: [TerrainFeature; 8] = [
        TerrainFeature::PavedPlaza,
        TerrainFeature::FlatGrass,
        TerrainFeature::RockySlope,
        TerrainFeature::CliffBase,
        TerrainFeature::ForestFloor,
        TerrainFeature::ShadedRoot,
        TerrainFeature::CoastalShelf,
        TerrainFeature::DeepWater,
    ];

    /// The habitat row this ground belongs to.
    pub const fn habitat(self) -> BiomeTag {
        match self {
            TerrainFeature::PavedPlaza => BiomeTag::PavedPlaza,
            TerrainFeature::FlatGrass => BiomeTag::Plains,
            TerrainFeature::RockySlope | TerrainFeature::CliffBase => BiomeTag::RockyHills,
            TerrainFeature::ForestFloor | TerrainFeature::ShadedRoot => BiomeTag::Forest,
            TerrainFeature::CoastalShelf | TerrainFeature::DeepWater => BiomeTag::Underwater,
        }
    }
}

/// The water at a spawn point (doc §1.1 "Elevation / water depth" column).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WaterDepth {
    /// Dry or damp ground, no standing water over it.
    Dry,
    /// Shallow water, as on a `CoastalShelf`.
    Shallow,
    /// Below the dive line, as in `DeepWater`.
    BelowDiveLine,
}

/// A wild resource the habitat table (doc §1.1) places.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourceKind {
    /// Ore and crystal veins.
    OreVein,
    /// Loose stone and boulders.
    LooseStone,
    /// Submerged ore and crystal seams.
    SubmergedSeam,
    PearlsAndCoral,
    SunkenSalvage,
    AquaticFlora,
    /// Herbs and medicinal plants.
    Herb,
    /// Mushrooms and fungi.
    Mushroom,
    /// Timber and sap.
    Timber,
    /// Wildlife, for hunting and skinning.
    Wildlife,
    /// Surface fiber and flax.
    SurfaceFiber,
    /// Sentry and ruin scrap.
    Scrap,
}

impl ResourceKind {
    /// Every wild resource kind, in habitat-table order.
    pub const ALL: [ResourceKind; 12] = [
        ResourceKind::OreVein,
        ResourceKind::LooseStone,
        ResourceKind::SubmergedSeam,
        ResourceKind::PearlsAndCoral,
        ResourceKind::SunkenSalvage,
        ResourceKind::AquaticFlora,
        ResourceKind::Herb,
        ResourceKind::Mushroom,
        ResourceKind::Timber,
        ResourceKind::Wildlife,
        ResourceKind::SurfaceFiber,
        ResourceKind::Scrap,
    ];

    /// The habitat rows this resource belongs to. No kind lists `PavedPlaza`: no wild resources spawn on paved ground.
    pub const fn habitats(self) -> &'static [BiomeTag] {
        match self {
            ResourceKind::OreVein => &[BiomeTag::RockyHills, BiomeTag::Underwater],
            ResourceKind::LooseStone => &[BiomeTag::RockyHills],
            ResourceKind::SubmergedSeam | ResourceKind::PearlsAndCoral | ResourceKind::SunkenSalvage | ResourceKind::AquaticFlora => {
                &[BiomeTag::Underwater]
            }
            ResourceKind::Herb | ResourceKind::Mushroom | ResourceKind::Timber => &[BiomeTag::Forest],
            ResourceKind::Wildlife | ResourceKind::SurfaceFiber | ResourceKind::Scrap => &[BiomeTag::Plains],
        }
    }
}

/// One resource spawn point: what grows there and where it sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResourceSpawn {
    /// Stable label for reports (for example `"Sanctuary Ore Vein 1"`).
    pub id: &'static str,
    pub kind: ResourceKind,
    pub biome: BiomeTag,
    pub terrain: TerrainFeature,
    /// Ground height in metres relative to the local ground level; informational, the habitat row reads terrain and depth.
    pub elevation_m: f32,
    pub depth: WaterDepth,
}

/// Why a spawn does not fit its habitat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Misfit {
    /// The `BiomeTag` disagrees with the habitat row of the `TerrainFeature`.
    BiomeMismatch,
    /// The resource does not belong on this habitat row (for example ore on `FlatGrass`, a mushroom on a plaza).
    WrongHabitat,
    /// The water depth disagrees with the terrain (dry ground under water, wet ground on land, `CoastalShelf`
    /// below the dive line, or `DeepWater` above it).
    DepthMismatch,
}

/// The water depth a terrain feature carries.
pub const fn depth_of(terrain: TerrainFeature) -> WaterDepth {
    match terrain {
        TerrainFeature::CoastalShelf => WaterDepth::Shallow,
        TerrainFeature::DeepWater => WaterDepth::BelowDiveLine,
        _ => WaterDepth::Dry,
    }
}

/// `Ok(())` when the spawn sits where its habitat row allows, else the first reason it does not.
pub fn spawn_fit(spawn: &ResourceSpawn) -> Result<(), Misfit> {
    let habitat = spawn.terrain.habitat();
    if spawn.biome != habitat {
        return Err(Misfit::BiomeMismatch);
    }
    if !spawn.kind.habitats().contains(&habitat) {
        return Err(Misfit::WrongHabitat);
    }
    if spawn.depth != depth_of(spawn.terrain) {
        return Err(Misfit::DepthMismatch);
    }
    Ok(())
}

/// Spawn eligibility: true when this resource may spawn on this spawn point.
pub fn spawn_fits(spawn: &ResourceSpawn) -> bool {
    spawn_fit(spawn).is_ok()
}

/// Every spawn that breaks the habitat table, in input order, with its reason.
pub fn biome_misfits(spawns: &[ResourceSpawn]) -> Vec<(ResourceSpawn, Misfit)> {
    spawns.iter().filter_map(|s| spawn_fit(s).err().map(|m| (*s, m))).collect()
}

/// Doc §1.3 CI invariant: panics naming every spawn that sits on a terrain feature or depth its habitat row
/// does not allow.
pub fn assert_resource_biome_fit(spawns: &[ResourceSpawn]) {
    let bad = biome_misfits(spawns);
    assert!(
        bad.is_empty(),
        "resource spawns break the biome habitat table (WORLD_BIOMES_INSTANCES_AND_WARS.md §1.1): {:?}",
        bad.iter().map(|(s, m)| (s.id, s.kind, s.terrain, *m)).collect::<Vec<_>>()
    );
}

/// The terrain features a resource may spawn on, in doc order (placement helper for authored and generated spawns).
pub fn allowed_terrain(kind: ResourceKind) -> Vec<TerrainFeature> {
    TerrainFeature::ALL.into_iter().filter(|t| kind.habitats().contains(&t.habitat())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use WaterDepth::{BelowDiveLine, Dry, Shallow};

    fn at(id: &'static str, kind: ResourceKind, terrain: TerrainFeature) -> ResourceSpawn {
        ResourceSpawn { id, kind, biome: terrain.habitat(), terrain, elevation_m: 0.0, depth: depth_of(terrain) }
    }

    #[test]
    fn brr1_terrain_maps_to_its_habitat_row_and_depth() {
        let rows: Vec<(BiomeTag, WaterDepth)> = TerrainFeature::ALL.iter().map(|t| (t.habitat(), depth_of(*t))).collect();
        assert_eq!(
            rows,
            vec![
                (BiomeTag::PavedPlaza, Dry),
                (BiomeTag::Plains, Dry),
                (BiomeTag::RockyHills, Dry),
                (BiomeTag::RockyHills, Dry),
                (BiomeTag::Forest, Dry),
                (BiomeTag::Forest, Dry),
                (BiomeTag::Underwater, Shallow),
                (BiomeTag::Underwater, BelowDiveLine),
            ]
        );
    }

    #[test]
    fn brr1_ore_belongs_on_rocky_and_underwater_ground_never_flat_or_paved() {
        for good in [TerrainFeature::RockySlope, TerrainFeature::CliffBase, TerrainFeature::CoastalShelf, TerrainFeature::DeepWater] {
            assert!(spawn_fits(&at("ore", ResourceKind::OreVein, good)), "{good:?}");
        }
        for bad in [TerrainFeature::FlatGrass, TerrainFeature::PavedPlaza, TerrainFeature::ForestFloor, TerrainFeature::ShadedRoot] {
            assert_eq!(spawn_fit(&at("ore", ResourceKind::OreVein, bad)), Err(Misfit::WrongHabitat), "{bad:?}");
        }
        assert_eq!(
            allowed_terrain(ResourceKind::OreVein),
            vec![TerrainFeature::RockySlope, TerrainFeature::CliffBase, TerrainFeature::CoastalShelf, TerrainFeature::DeepWater]
        );
        assert_eq!(allowed_terrain(ResourceKind::LooseStone), vec![TerrainFeature::RockySlope, TerrainFeature::CliffBase]);
    }

    #[test]
    fn brr1_herbs_and_mushrooms_belong_in_forest_not_on_plazas() {
        for kind in [ResourceKind::Herb, ResourceKind::Mushroom, ResourceKind::Timber] {
            assert_eq!(allowed_terrain(kind), vec![TerrainFeature::ForestFloor, TerrainFeature::ShadedRoot], "{kind:?}");
            assert_eq!(spawn_fit(&at("p", kind, TerrainFeature::PavedPlaza)), Err(Misfit::WrongHabitat));
        }
    }

    #[test]
    fn brr1_underwater_resources_need_water_and_the_right_depth_band() {
        for kind in [ResourceKind::SubmergedSeam, ResourceKind::PearlsAndCoral, ResourceKind::SunkenSalvage, ResourceKind::AquaticFlora] {
            assert!(spawn_fits(&at("shelf", kind, TerrainFeature::CoastalShelf)), "{kind:?}");
            assert!(spawn_fits(&at("deep", kind, TerrainFeature::DeepWater)), "{kind:?}");
            assert_eq!(spawn_fit(&at("dry", kind, TerrainFeature::RockySlope)), Err(Misfit::WrongHabitat));
        }
        let mut shelf_deep = at("shelf deep", ResourceKind::SubmergedSeam, TerrainFeature::CoastalShelf);
        shelf_deep.depth = BelowDiveLine;
        assert_eq!(spawn_fit(&shelf_deep), Err(Misfit::DepthMismatch));
        let mut deep_shallow = at("deep shallow", ResourceKind::PearlsAndCoral, TerrainFeature::DeepWater);
        deep_shallow.depth = Shallow;
        assert_eq!(spawn_fit(&deep_shallow), Err(Misfit::DepthMismatch));
        let mut shelf_dry = at("shelf dry", ResourceKind::PearlsAndCoral, TerrainFeature::CoastalShelf);
        shelf_dry.depth = Dry;
        assert_eq!(spawn_fit(&shelf_dry), Err(Misfit::DepthMismatch));
    }

    #[test]
    fn brr1_plains_hold_wildlife_fiber_and_scrap_only() {
        for kind in [ResourceKind::Wildlife, ResourceKind::SurfaceFiber, ResourceKind::Scrap] {
            assert!(spawn_fits(&at("plain", kind, TerrainFeature::FlatGrass)), "{kind:?}");
        }
        assert_eq!(spawn_fit(&at("ore", ResourceKind::OreVein, TerrainFeature::FlatGrass)), Err(Misfit::WrongHabitat));
        let mut wet = at("wet grass", ResourceKind::Wildlife, TerrainFeature::FlatGrass);
        wet.depth = Shallow;
        assert_eq!(spawn_fit(&wet), Err(Misfit::DepthMismatch));
    }

    #[test]
    fn brr1_paved_plazas_hold_no_wild_resources() {
        for kind in ResourceKind::ALL {
            assert!(!spawn_fits(&at("plaza", kind, TerrainFeature::PavedPlaza)), "{kind:?}");
            assert!(allowed_terrain(kind).iter().all(|t| *t != TerrainFeature::PavedPlaza), "{kind:?}");
        }
    }

    #[test]
    fn brr1_biome_tag_must_agree_with_the_ground() {
        let mut s = at("tagged", ResourceKind::OreVein, TerrainFeature::RockySlope);
        s.biome = BiomeTag::Plains;
        assert_eq!(spawn_fit(&s), Err(Misfit::BiomeMismatch));
    }

    #[test]
    fn brr1_assert_resource_biome_fit_passes_fitting_spawns_and_names_misfits() {
        let good = [
            at("hill vein", ResourceKind::OreVein, TerrainFeature::CliffBase),
            at("forest mushroom", ResourceKind::Mushroom, TerrainFeature::ShadedRoot),
            at("reef seam", ResourceKind::SubmergedSeam, TerrainFeature::CoastalShelf),
            at("meadow scrap", ResourceKind::Scrap, TerrainFeature::FlatGrass),
        ];
        assert_resource_biome_fit(&good);
        assert!(biome_misfits(&good).is_empty());
        let bad = [good[0], at("plaza vein", ResourceKind::OreVein, TerrainFeature::PavedPlaza)];
        let misfits = biome_misfits(&bad);
        assert_eq!(misfits.len(), 1);
        assert_eq!((misfits[0].0.id, misfits[0].1), ("plaza vein", Misfit::WrongHabitat));
        let err = std::panic::catch_unwind(|| assert_resource_biome_fit(&bad)).unwrap_err();
        let msg = err.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(msg.contains("plaza vein"), "{msg}");
    }

    #[test]
    fn brr1_checks_are_deterministic() {
        let list: Vec<ResourceSpawn> =
            ResourceKind::ALL.iter().flat_map(|&k| TerrainFeature::ALL.iter().map(move |&t| at("s", k, t))).collect();
        assert_eq!(biome_misfits(&list), biome_misfits(&list));
        let fitting = list.iter().filter(|s| spawn_fits(s)).count();
        // ore: rocky 2 + underwater 2; stone: rocky 2; underwater kinds: 4 x 2; forest: 3 x 2; plains: 3.
        assert_eq!(fitting, 4 + 2 + 4 * 2 + 3 * 2 + 3);
    }
}
