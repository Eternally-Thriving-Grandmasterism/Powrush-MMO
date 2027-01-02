# World rules: level design, bodies, biomes and seeded instances (WORLD-RULES-1)

Card WORLD-RULES-1, docs only. It follows Core's CUT on issue #1169 (comment 8294193481) and the RULING (comment 8294193734), under Sherif's delegation t3825u. Every path and line cite was read at main `bb4557f4993e66b23de600aea7d8cf7965502331`.

This page sets the rules for building levels from the root up. It cites and extends [WORLD_BIOMES_INSTANCES_AND_WARS.md](WORLD_BIOMES_INSTANCES_AND_WARS.md) (WORLD-RULES-CANON-1, "World rules: biomes, instances and wars", :1). That file is unchanged: no line there moves or is renumbered. Everything below describes the target for later build cards unless it is marked as today's engine.

Sherif t3823u (verbatim): "Decent bandaid solution, but we should build from the root up thoughtfully designed levels for human players to navigate and explore in a fun way through canonized rules for each biome and general rules for each planet, Cosmic bodies like moons and asteroids as well as space itself for varying physics and more all respectively and appropriately."

Sherif t3824u (verbatim): "We can have rules with seeds for instances similar to wow portals and RNG game maps such as RTS and Transport Tycoon Deluxe and more."

**Gate (Sherif t3809u, verbatim):** "This makes sense in reality, and reflects well in game. Make sure game systems and loops make sense like reality, without being annoying chores."

**Precedence.** Sherif's typed rulings come first, and the newest wins. Lore canon files come next. Both outrank TOLC meta-docs (`docs/design/STARTING_AREAS_GDD.md:12-29`). Lore stays strict, with physical, biological or engineered causes and no mystical mechanics. Outside the quoted rulings, every rule and number here is a council default to tune in the build card, not a final value.

`docs/GDD.md` is the index of game design docs (`docs/GDD.md:1-5`); this card adds one design doc and leaves that index unchanged. Places come from `docs/PLACES_BIBLE.md` and the starting-area rules from `docs/design/STARTING_AREAS_GDD.md`. Accepted Google Drive concept art (`docs/DRIVE_POWRUSH_BANK.md:13-14`, :30; `docs/DRIVE_PLACE_CITE.md:23-26`) is a reference for look only (`docs/design/STARTING_AREAS_GDD.md:19-20`). `docs/ART_BIBLE.md` stays the art source, and the rejected plates named at `docs/ART_BIBLE.md:9` are not references. This page coins no biome, body or level name.

**How the rules layer.** The BodyKind sets gravity, atmosphere and the basic movement of a place. The biome sets terrain, footing, local hazards, resources, palette, landmarks and foliage. The universal level laws apply everywhere. Where two rules differ, the stricter rule for player safety and escape wins; a biome never changes the body's gravity.

## Where the engine stands today

- One physics everywhere: `GRAVITY = 18.0` and `JUMP_SPEED = 6.62` (`shared/sim_step.rs:20-21`), an apex of about 1.22 m and about 0.74 s of air time. Steering applies only while grounded (`shared/sim_step.rs:249-257`), so there is no air control. A client copy of the gravity constant exists at `client/src/human_presence.rs:145`.
- Today there is no fall damage, no terminal velocity, no vacuum, oxygen, low-g, zero-g or per-place physics. "Breath" is sprint stamina. Climate is dressing only (`client/src/climate_plane.rs:1-16`), and `shared/space_law.rs:1-4` is a Peace-hour stub, not space physics.
- There is no general step-up. Ramp sides allow 0.45 m (`client/src/terrain.rs:271-272`). Shelf lips push inward movers back (`client/src/human_presence.rs:1591-1628`).
- The separate legacy config in `game/movement.rs:19-29`, with gravity 20 and jump 8, is **legacy and not canon**.
- The cheap later change is one shared physics profile struct, resolved per place from `HexTravelState` (read at `client/src/human_presence.rs:1445`) and passed to both integration callers (`client/src/human_presence.rs:1510`, `shared/sim_step.rs:799`). The profile carries gravity, jump speed, acceleration, move speed, friction and landing timing. Zero-g and oxygen need new behaviour.

## 1. BodyKind table

Every number in this section is a **council default**, to be tuned in the build card. None is final. Gravity is relative to the post-Draek Earth baseline once LOW-GRAV-JUMP-1 sets it.

Surface gravity is approximately `g = G * M / R^2`, where `M` is the body's mass and `R` its radius. The values here are gameplay tunings guided by that relation, not measurements of real bodies.

| BodyKind | Gravity (council default) | Movement and hazards (council default) | Real-science reason |
|---|---|---|---|
| Earth, post-Draek | LOW-GRAV-JUMP-1 baseline: apex about 2.0 m, air time about 1.2 s, light air control | Fall damage height tuned in the build card; breathable air | Earth lost mass in the Draek invasion (t3798u); low gravity after the war is kept lore (`docs/design/LEGACY_GDD_RECONCILIATION.md:71`, :102, :381). Less mass at a similar radius means less surface gravity. |
| Other planets | Scaled to the planet's mass, around the Earth baseline; the build card also accounts for the planet's radius | Per planet; suit where the air is not breathable | Surface gravity follows a body's mass and radius. Atmosphere, temperature and pressure differ from planet to planet. |
| Moons | About 0.3-0.5 of the Earth baseline | Long arcs, dust, hard landings; suit | Low mass gives low surface gravity. With little or no air, thrown dust falls in ballistic arcs and players need a suit. A moon that its build card gives an atmosphere follows its own stated air. |
| Asteroids | Micro-g | Magboots hold you to the surface, with gravity pulling toward the surface per chunk; lifting the boots turns a jump into a drift; suit | Tiny mass gives almost no pull and a very low escape speed. Irregular shapes make the local downward direction vary. Boots grip metal by magnets, or rock by mechanical anchors, since non-metallic rock is not magnetic. |
| Open space | Zero-g | EVA with a thruster pack fuelled by Power Cells; suit and oxygen | In free fall, or far from a large body, there is no effective footing. An object keeps moving until another force acts on it, so thrust is the way to change course, and thrust costs fuel. Vacuum carries no sound and has no air drag. |
| Motherships and stations | Artificial 1.0 of the Earth baseline | Safe hub rules (t3812u) | Spin produces apparent gravity toward the outer wall of a rotating section, and deck plating is the engineered alternative inside the ship. Interiors are pressurized. |

- The Draek invasion cost Earth mass (t3798u). Terrestrial systems are in disarray, while non-terrestrial systems such as space GPS still work. LOW-GRAV-JUMP-1 sets the Earth baseline before any per-body physics build. The small amount of air control is a gameplay allowance for fair landings; it does not let a player change a jump freely.
- TAUN and TBS are orbital mothership hubs (`docs/PROCGEN_DESIGN.md:49-60`, `docs/design/STARTING_AREAS_GDD.md:270-271`, `docs/WORLD_BIBLE.md:146`). Both are hand-made and never generated.
- Canon is silent on other planets, moons, asteroids and open space as playable bodies. The moon appears only as scenery (`docs/design/FACTION_LEADERS.md:119`). These rows are **new council rules under t3823u, not restated canon**.
- Motherships have levels like the Market in Conquer Online: no PvP in most areas by design, with guards just in case (t3812u). The same safe-hub rule applies to large cities on Earth and on other developed planets, moons, asteroids and more (t3813u). The BOINK Arena is the opt-in exception (t3818u; comment 8294193734).
- Suit areas connect to hubs through airlocks. The suit goes on automatically when leaving a pressurized area, and air and fuel refill automatically on returning to a station, so equipment does not become a repeated chore. Oxygen and fuel are generous enough for the normal round trip, with a clear warning well before either runs low. A route that runs out must still allow a reasonable return or recovery; it never creates a closed trap.
- In open space, a drifting player can always dock with a marked recovery point, tether or beacon within the playable volume, and the map bound is marked before the player reaches it.
- Power Cells as thruster fuel is a **proposed** economy sink. Its build card must pass the no-arbitrage rule (`docs/ECONOMY_CANON.md:37`). Earth has no Reserve currency; Reserve stays on motherships (t3817u).
- Jump and mantle limits for a body come from that body's tuned profile. In open space, reachability uses thrust and the fuel budget instead of jump height.

## 2. Biome rules

The Earth biomes named in canon are Verdant Heartwood, Crystal Spires, Azure Depths and Living Reefs, Whispering Dunes, Eternal Groves and Starfall Steppes (`docs/LORE_BIBLE.md:18-38`). This page uses those names and the physical descriptions only. The mystical wording in parts of `docs/LORE_BIBLE.md` is not taken as a level rule (`docs/design/STARTING_AREAS_GDD.md:29`).

### 2.1 Common rules

- **Resources follow habitat** (t3387u, `docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:14`, :22, :28-34) and form **strategic belts** (t3544u/t3545u, :143; `client/src/resource_belts.rs:1-7`). Rich ore ridges, timber stands, fertile basins and shoreline deposits are regional clusters, in the style of Cities: Skylines and World of Warcraft, so settlement siting, supply lines and guild routes are real choices. No heavy ore on flat ground, and no uniform scatter.
- Paved plazas and Sanctuary roads hold no wild resources (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:34`). Only placed stations and NPCs stand there.
- **Hard-surface foliage** (t3543u, `docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:142`; `docs/design/UNPLAYABLE_FACTIONS.md:34-35`): no wild grass, shrubs, foliage or forest debris on stones, cobblestone paving, masonry, foundations, ramps, deck plates, encounter pads or other hard surfaces. Courtyard trees on paving sit in sculpted raised stone-curbed soil planters.
- **Foliage where appropriate** (t3692u, t3693u): foliage belongs on natural ground wherever the biome supports it, throughout the game, including subterranean zones. It should make the world beautiful and immersive and be logically interactive. It is never placed on hard surfaces. Every interactive plant is a real plant or fungus with a physical use.
- **Friction.** Each biome's build card gives its ground a friction value and tunes it in play. Lower friction means longer stopping distances, shown by the surface itself. Built roads and decks keep normal, stable footing.
- **Palette.** `docs/ART_BIBLE.md` decides the final colours. Existing per-zone colours are indexed in `docs/LOOK_TARGET.md:42-67`. A biome with no existing palette takes one from accepted concept art when it is built; this page adds no swatches.
- **Landmark density.** Landmarks are physical: a rock formation, a built structure, a large tree, a wreck or a lit waymarker. Spacing follows section 3. In fog, deep water or low light, landmarks must still be visible from the previous point; shorten the spacing rather than hide the route. Any spacing below is a council default.

### 2.2 Earth biomes

| Biome | Terrain and footing (friction) | Hazards | Resource nodes | Palette | Landmark density (council default) | Foliage |
|---|---|---|---|---|---|---|
| Verdant Heartwood | Rolling forest floor, hollows, streams and root-lined earthen paths. Normal friction on dry soil; slightly lower on wet banks. Wide roots shape paths but do not block them; offer branching forest loops and raised crossings. | Heavy rain and mist that shorten sightlines; fallen natural limbs on the forest floor; steep banks. Warnings come from the weather and the ground. | Herbs, medicinal plants, mushrooms, fungi, timber and sap on forest floor and shaded roots; ore only on rocky outcrops. | Vivid indigo-violet, jade floor, amber lamp accents (`docs/ART_BIBLE.md:75-83`). **No brown, beige or muddy colour** (olive, mustard, khaki and tan included), and **no tree people**. | Denser, about every 60 m, because the canopy cuts sightlines. Use openings and clearings so the next landmark stays in view. | Dense and varied: oaks, maples, ferns and understory on soil. Keep trunks and canopies off the main path and away from views of ramps. |
| Crystal Spires | Ridges, alpine meadows, switchbacks, cliffs and high shelves. High friction on dry rough rock; lower on wet or icy rock. Paths climb in zigzags with lookout ledges. | Storms, wind on exposed ridges, mist, rockslides, long drops. Provide sheltered places and alternate routes. | Ore and crystal veins and loose stone on rocky slopes, ridges and cliff bases; fresh water from mountain streams. Storms may expose a vein by washing away loose soil. | The art bible and the Threshold dress (`docs/ART_BIBLE.md:44`, `docs/LOOK_TARGET.md:54-59`). | About every 90 m on open ridges, where peaks are visible from far away; closer in mist. | Sparse hardy alpine plants, grasses and shrubs in soil pockets and rock crevices; none growing through bare built stone. |
| Azure Depths and Living Reefs | Coastlines, sandy and gravel shores, tidal shelves, reefs and trenches. Lower friction on wet shore rock; swimming and diving replace walking in water once water movement exists. Until then, build crossings. | Currents, tides, deep water and limited breath while diving. Show currents by drifting sediment or bending kelp, and always leave a way to surface or reach air. | Submerged ore and crystal seams, pearls, coral, sunken salvage and aquatic flora (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:31`). Richer clusters sit where currents bring nutrients or reefs trap them. | The art bible; the existing Depths dress is indexed at `docs/LOOK_TARGET.md:62-67`. Light weakens and shifts with depth. | About every 60 m underwater, where water limits visibility; up to about 90 m along open shore. Use reefs, wrecks and rock arches. | Kelp, seagrass and algae rooted in seabed soil or growing naturally on reef substrate; shore plants in natural sand and soil. None on docks, paving or built foundations. |
| Whispering Dunes | Wind-shaped dunes, gravel plains, dry channels and oases. Lower friction on loose sand, especially downwind slopes; firmer on packed ground and in dry channels. | Heat, wind, sandstorms and soft sand. Heat is avoided by shade and water; storms are visible before they arrive. | Ore and stone where rock is exposed by erosion; salt and minerals in dry lake beds; herbs, fiber and water around oases; scrap at old ruins. No heavy ore on flat sand. | Set from accepted desert concept art under the art bible when built. | About every 60-90 m; shorter during a sandstorm. Use rock outcrops, oasis stands and built wells. | Sparse drought-tolerant plants on natural sand and soil, denser around oases. |
| Eternal Groves | Sheltered, old forest with rich soil, springs, mossy hollows and gentle terraces. Normal friction; slightly lower on damp ground. Loops pass through clearings that hold different habitats. | Few and mild: boggy ground, uneven roots, seasonal high water. The challenge is choosing among exploratory routes. | High diversity of herbs, fungi, timber, sap and fiber, plus wildlife, in distinct habitat clusters rather than one even spread. | Set from accepted concept art under the art bible when built. Overrides neither the Heartwood colour rule nor any other existing palette rule. | Denser, about every 60 m, under thick canopy; clearings and springs open sightlines. | The richest Earth foliage: layered canopy, understory, ferns and moss on natural soil. No tree people. |
| Starfall Steppes | Open rolling plains, low hills, ravines, stream valleys and scattered impact craters. Normal friction on dry grass; lower on mud after rain. Long views allow several parallel routes. | Strong crosswinds, storms, predators near wildlife herds, and sudden drops into ravines hidden by grass. Ravine edges stay readable. | Wildlife for hunting and skinning, surface fiber and flax on plains; ore and minerals in ravines, rocky hills and exposed crater rock; ruin scrap. No heavy ore on flat ground. | Set from accepted concept art under the art bible when built. | Sparser, about every 90 m, because the land is open. Use lone hills, crater rims, groves and built posts. | Grasses and wildflowers on natural soil, with shrubs and trees along water and in sheltered hollows. Migration routes follow water and grazing. |

### 2.3 Subterranean areas

Earth's hollows, including the caverns around Stalactite City, read as enclosed underground caverns with hanging stalactites and rising stalagmites, not an open sky (t3692u; `docs/design/LEGACY_GDD_RECONCILIATION.md:71`; `client/src/stalactite_city_hub.rs:1-19`). Natural cavern floors hold moisture and follow water flow; wet rock has lower friction. Hazards are darkness, falling rock, underground water and drops, each readable in low light. Ore and crystal sit in rocky walls and cliff bases; fungi and damp-loving plants grow in soil basins. Light comes from physical lamps or from organisms that produce light. Landmarks are dense, about every 60 m, because cavern walls block sight. Cavern moss, spore caps and ferns grow only in damp natural soil, never on civic decks or paving. Cydruids are humans in cyborg frames.

### 2.4 Off-world biomes

These are descriptive rules for kinds of off-world ground. They are **not names**. Any new biome name is Sherif's veto. The BodyKind still sets gravity.

| Off-world kind | Terrain and footing (friction) | Hazards | Resource nodes | Palette | Landmark density (council default) | Foliage |
|---|---|---|---|---|---|---|
| Planets with an atmosphere | Follow the Earth biome whose climate and geology are nearest, adjusted for the planet's air, temperature and gravity. | Whatever that planet's air, heat, cold and weather cause; suit if the air is not breathable. | Same habitat and strategic-belt logic as Earth. | From accepted concept art under the art bible, suited to the local minerals and light. | About every 60-90 m, adjusted for visibility. | Only where water, light or another real energy source supports life; only on natural ground. |
| Airless moon ground | Craters, regolith, lava plains and crater rims. Loose dust gives slightly lower friction and shows footprints. Longer jumps allow wider gaps, with walking routes always available. | Vacuum, radiation in open sun, extreme heat and cold between light and shadow, hard landings. | Ore and ice. Ice collects in permanently shadowed craters; metals concentrate in exposed crater walls and ejecta. | Dark sky and stark shadows; surface colours follow the local minerals, from the art bible. | About every 60-90 m. The horizon is closer on a small body, so use tall structures and crater rims. | None outdoors by default. Plants only inside pressurized, lit habitats, in soil beds or planters. |
| Asteroid ground | Irregular rock, rubble and boulders. Magboots give secure footing; without them a jump becomes a drift. | Vacuum, drifting debris, drifting off the surface. Tethers and anchor points make recovery possible. | Metal, carbon and ice concentrated in veins and fragments, making some asteroids worth a guild outpost. | From the art bible; dark sky, harsh sunlight. | About every 60 m, scaled to the asteroid; use anchors, beacons and mining structures. | None outdoors by default; only inside pressurized habitats in soil beds. |
| Open space volumes | No ground. Movement is by thrust, with grab rails, tethers and docking points on structures. Routes are lanes between stations, wrecks and debris. | Vacuum, radiation, collisions with debris, fuel and oxygen running low. | Salvage from wrecks and debris fields, and ice or ore in loose fragments, clustered where collisions or past traffic would leave them. | From the art bible; lit only by stars, ships and beacons. | About every 60-90 m along a lane; beacons, stations and wrecks mark the route. | None, except inside pressurized habitats. |
| Ship and station interiors | Built decks, corridors, lifts and airlocks. Stable friction on clean decks; lower only where a visible spill explains it. | Decompression or fire only as rare, clearly signalled events; no PvP in most hub areas. | No wild resources on decks. Placed stations, storage and shops only. | Each race's own architecture and palette (t3681u, t3682u). | Every junction or about every 60-90 m, using real ship structures and physical signs. | Only in raised planters or greenhouse beds with soil; none on deck plates. |

## 3. Universal level laws

Fun navigation and exploration come first. Design each level from the route network up: place the entry, goals, landmarks and loops, then shape terrain around them.

1. **No closed traps.** Every fall has a walkable way back. A deliberate drop can be a shortcut, but the player can always walk out of the area below. This is the Sanctuary ledge lesson. Rescues are a last-resort backstop and never part of a normal route.
2. **Steps, jumps and mantles.** A walk step of 0.45 m or less needs no ramp; anything higher on a required route needs a ramp, stairs or a path. An optional jump step is no higher than that body's jump apex minus 0.15 m. A mantle is at most that body's jump apex. Required routes never depend on an optional jump or mantle.
3. **Landmarks.** Place a landmark every 60-90 m, with a sightline to the next goal. If the goal itself is closer than 60 m and in view, as in a small room, no extra landmark is needed.
4. **Readable ground.** Walkable ground reads differently from a drop, including in low light, through shape, material and contrast rather than colour alone.
5. **Chokepoints and loops.** Build chokepoints and loops, not dead-end corridors. Chokepoints are meaningful places such as bridges, gates and passes. Side areas that hold an optional discovery loop back, or are short and lead to a clear reward.
6. **Clear paths.** Paths stay clear by the player radius, currently 0.3 m (`client/src/collide.rs:8`), which means a walkable width of at least twice that radius. There is no pinch between props, water or bounds. Measure after all collision and push-outs are applied.
7. **Edges and bounds.** Every visible edge or drop is readable, and every map bound is marked by something physical that makes sense in the place, such as a rail, a cliff, a rock face or a fence.
8. **Water.** Water that cannot be crossed has a visible shore and, where a route must cross it, a bridge, ford or other sensible crossing.
9. **Distinct hubs.** Hubs keep distinct racial architecture (t3681u, t3682u), with racial sub-sections and their own styles. Sanctuary's court is still a circular disk (`client/src/terrain.rs:40`), while TAUN and the other hubs already broke the circle (`client/src/taun_hub.rs:9-13`; `client/src/the_well_hub.rs:20`, `client/src/stalactite_city_hub.rs:12`, `client/src/brood_spire_hub.rs:61`). The rework decides the court shape.
10. **Safe hubs and access.** Motherships and large cities are mostly safe hubs (t3812u, t3813u). Checkpoints enforce the ID rules (t3811u), while rogue areas can be entered without an ID (t3806u). Layout shows why a checkpoint is there: a gate, bridge or airlock across a natural or built boundary.
11. **Real causes.** Paths follow terrain, water, settlement and traffic. Buildings have foundations and entrances. Nature follows light, water and soil. Nothing exists only as an abstract marker.

## 4. LEVEL CHECKLIST

Every map card, hand-made or seeded, must pass all ten checks. `<map>` is replaced by the map's identifier. These tests are requirements for later cards; this docs card adds none.

| # | Check | Pass condition |
|---|---|---|
| 1 | **Reachability flood-fill per body** | `<map>_spawn_to_every_exit_and_use` extends `entity_policy::c4_c5_per_place` (`client/src/entity_policy.rs:406`) to every spawn, exit, NPC, quest anchor and travel anchor, using that body's jump and mantle limits. A required route is also checked using walking only. Pass: every anchor is reachable under the access the character has. |
| 2 | **No-closed-trap sweep** | `<map>_sweep_64_angles_drop_and_return`, modelled on `ledge_escape_1_sweep_64_angles_drop_and_return_to_court` (`client/src/human_presence.rs:9335`), plus 600-tick inward and outward holds on every shelf and every preset. Every reachable area has a walking return, with zero rescues on normal routes, modelled on `ledge_escape_1_ring_walk_to_ramp_has_no_rescue` (`client/src/human_presence.rs:9407`). No jitter at water (`terrain_ground_1_moat_ac_edge_hold_no_jitter`, `client/src/human_presence.rs:7280`). |
| 3 | **Step and mantle limits** | Walk steps are 0.45 m or less. Optional jump steps are no higher than the local apex minus 0.15 m. Mantles are at most the local apex. Measure on the drawn collision for every preset, modelled on `ground_snap_2_walk_height_matches_drawn_tread_every_preset` (`client/src/human_presence.rs:8093`): the height walked must match the height drawn. Paths clear by the player radius after all push-outs. |
| 4 | **Landmark sightlines** | Cast a sightline from each landmark at player eye height. Pass: the next goal or landmark is in view within 60-90 m, or the final goal is in view sooner. Also review a low-light still to confirm that every edge, drop and map bound is readable. |
| 5 | **Hard-surface foliage** | `sfc1_zero_tuft_or_shrub_on_stone_plate_arena_or_lanterns` and `sfc1_zero_fallen_logs_on_stone_plate_or_arena` (`client/src/stone_foliage_clear.rs:233`, :274) pass, extended to every hard surface on the map. No foliage on ramps (`client/src/vegetation.rs:799-802`). Foliage on natural ground matches the biome. Heartwood passes the palette check `is_brown_beige_family` (`client/src/climate_plane.rs:2351`). |
| 6 | **Resource fairness** | Every wild resource sits in an allowed habitat (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:22`, :28-34), in strategic clusters rather than uniform noise (:143). Paved plazas and Sanctuary roads have none. Seeded maps spread resources fairly between start sides: each start has comparable resource value and travel distance, within a tolerance the build card pins before testing. This is the `assert_resource_biome_fit` invariant (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:42-44`). |
| 7 | **Collision registration** | Every new walkable mesh gets a Walkable registration (`client/src/entity_policy.rs:100-101`). Known walk-through gaps, including walkways, ribs and shelves (`client/src/entity_policy.rs:42-47`), are listed with their owning card, not hidden. |
| 8 | **Goldens** | Unchanged maps keep the exact `sim_shared_1` goldens (`client/src/human_presence.rs:8998`). Changed tests carry byte-verbatim BASE copies (`client/src/human_presence.rs:10074-10298` is an existing example), run at a fixed 1/60 s with full-state compares. No test is removed. |
| 9 | **Stills** | Labelled stills from the court or entry, from each lower level, a wide view, a low-light view, and a view with Minimal HUD. Capture at 1080p, 1440p and 4K. HUD and labels must not overlap at any of the three. |
| 10 | **Reality and no-chore gate (t3809u)** | The card explains why each main route, hazard and resource is where it is. No route needs a repeated chore. Routes out of a start never need another area's ID. A starter ID admits the character's own starting area only (comment 8293737547). A new character spawns inside its own area with its starter ID, and the free re-issue point is reachable without any other ID. |

## 5. Known failures on current maps

Listed here, not fixed by this card. "Confirmed" means the cited code or the still was read for this page. "Suspected" and "not confirmed" items need the validator or a new capture.

| # | Finding | Status | Evidence |
|---|---|---|---|
| 1 | **One-way outer risers.** At 70, 110 and 165 m the risers are 1.50 m, 1.60 m and 1.50 m high, above the current apex of about 1.22 m. | Confirmed | `SHELF_OUTER` and `SHELF_Y` (`client/src/terrain.rs:44-46`): heights -0.02, -1.40, -2.90, -4.50, -6.00, -7.20 m. A further riser at 250 m is 1.20 m high, just below the current apex but far above a walk step. The 860 m value is the outer bound. |
| 2 | The LEDGE-ESCAPE-1 ramps open only lip 1, the court lip. | Confirmed | `client/src/human_presence.rs:1591-1628`, especially :1601 and :1612-1614. An inward mover passes a lip only if its feet are high enough to clear it. |
| 3 | The rescue covers only shelf 1, between the court and the moat. Outer shelves are therefore one-way under today's jump. | Confirmed | `client/src/human_presence.rs:1701-1714`. When LOW-GRAV-JUMP-1 raises the apex to about 2.0 m, the validator must recheck these risers; they still need walking routes back, because required routes cannot depend on jumping. |
| 4 | The moat at 48-66 m is impassable until WATER-FEEL-1. | Confirmed | `client/src/water.rs:51-55`; `client/src/human_presence.rs:1528`, :1566-1589. It surrounds the court, so walking to the outer shelves is blocked. |
| 5 | Non-Sanctuary maps have flat base ground and clamp at plus or minus 27.7 m. | Confirmed for the base ground | `client/src/terrain.rs:242-247` returns 0 outside Sanctuary. `client/src/human_presence.rs:1538-1549` clamps to `PLAY_HALF - PLAYER_TRUNK_RADIUS`, 28.0 - 0.3 = 27.7 m. Sanctuary clamps at 859.7 m. This check covers the base ground only; it does not claim that no individual hub prop or deck stands above it. |
| 6 | The five realms are reskins of one plate. | Confirmed in docs and code | `docs/WORLD_BIBLE.md:67`, :95; separate terrain heights do not exist for those realms (`client/src/terrain.rs:245-247`). |
| 7 | Sanctuary's court is still a circular disk. | Confirmed | `client/src/terrain.rs:40`, compared with `client/src/taun_hub.rs:9-13`. |
| 8 | Trees hide ramp 0 (LEDGE-ESCAPE-1 still 02). | Confirmed in the still | The reviewed still shows a large canopy and trunk covering much of the ramp from the shelf side. |
| 9 | In low light the ramp reads flat and the court edge is faint (still 07). | Confirmed in the still | The reviewed still shows little contrast between the ramp steps and a faint court edge. Camera angle may contribute; the low-contrast result is still visible. |
| 10 | A narrow strip runs between trees and unmarked moat water; two tiny labels stack above the quest panel; the minimap barely shows routes (still 09). | Confirmed in the still | The reviewed still shows each of these. |
| 11 | A toast runs into the minimap (still 09). | Not fully confirmed | Core's CUT lists this from the earlier capture. In the reviewed copy of still 09, the toast's text is cut off and the toast ends immediately before the minimap. The cut-off text is visible; actual overlap is not. A new capture or HUD-SCALE-1 should settle it. |
| 12 | The outer circular edge is invisible. | Suspected, not confirmed | The square plate has a rail where no terrace is drawn (`client/src/climate_plane.rs:1745-1758`). No marker for Sanctuary's outer circular bound was found in the code reviewed, but absence in a partial read does not prove it is invisible. |
| 13 | Overlapping tree and prop push-outs may pinch paths. | Suspected, not confirmed | Push-outs run one after another (`client/src/human_presence.rs:1514-1534`). No specific pinched path was reproduced. |
| 14 | The 22 px HUD text cap may be too small at 1440p and 4K (HUD-SCALE-1). | Cap confirmed; readability suspected | `TYPE_MAX = 22.0` (`client/src/ui_kit.rs:68-69`). Readability at those resolutions was not measured. |
| 15 | Walkways, ribs and shelves have known walk-through gaps. The Power Cell Rack is intentionally NoCollide. | Confirmed | `client/src/entity_policy.rs:42-47` lists the gaps under PROP-COLLIDE-1; :98-99 records the rack. |

## 6. SEEDED-INSTANCES

Every number in this section is a council default for the build card.

### 6.1 Instance contract

Seeded instances fit the existing contract. Every place is keyed by `(ZoneId, InstanceKind, InstanceId)` (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:52`), also implemented in `shared/zone_instance.rs:1-10`. A private instance spins up from the zone's authored template (:67), and instances stay offline (:102). Seeded generation picks the layout inside that template. The template fixes the BodyKind, the allowed biomes, the entry and exit, the purpose of the instance and its access rules.

**Hand-authored hubs, capitals and starting areas stay fixed and are never seeded.** This includes Sanctuary, Heartwood, Depths, TAUN, TBS and every other hub and capital. The earlier proposal says hubs are always Peace and never generated (`docs/PROCGEN_DESIGN.md:36`, :41-43, :59); this page adopts it as a rule. A template for a hub, capital or starting area is rejected by the seeded generator.

### 6.2 Identity and determinism

A seeded instance is identified by four inputs:

1. the **template** (its stable template id),
2. a **`u64` seed**,
3. the **rules version** (the version of the BodyKind, biome and level rules),
4. the **generator version**.

This follows the procgen proposal `zone_seed = hash(world_seed, act, zone_index, gen_version)` and saves of seed, edits and version (`docs/PROCGEN_DESIGN.md:123-127`; `docs/WORLD_GEN.md:69-74`). Saved state is those inputs plus the accepted seed after validation, plus edits such as harvested nodes and opened doors, never the whole mesh.

Generation uses **integer or fixed-point arithmetic in `shared`**, on the shared deterministic simulation from SIM-SHARED-1 (Merge 174). No clock, no global RNG, no hash-order iteration, no network and no live AI calls (`docs/WORLD_GEN.md:101-105`, :116-121). Iterate over sorted or otherwise fixed collections. Separate deterministic substreams, derived from the four inputs, serve terrain, paths, resources and decoration, so changing decoration does not move a path. The same four inputs give the same map on every platform.

The layer order is a council default for the generator: resolve body and biome, build terrain, place authored anchors, connect paths and loops, place landmarks and points of interest, place resource belts, then scatter foliage and props. The generator lays only the sparse starter paths; players and guilds build their own transport (`docs/WORLD_GEN.md:41-46`).
`docs/WORLD_GEN.md:20-31` lists six layers: 1 "Macro map", 2 "Terrain and biomes", 3 "Sparse starter network", 4 "Settlements and hubs", 5 "Points of interest, quest hubs, creature spawns by level band", 6 "Prop scatter". In the council default, the template supplies layer 1; resolving body and biome and building terrain map to layer 2; connecting paths and loops maps to layer 3; placing authored anchors corresponds to the hand-made layer 4 without generating settlements or hubs; landmarks, points of interest and resource belts map to layer 5; and scattering foliage and props maps to layer 6.

### 6.3 Portals, weekly seeds and shared codes

- Portals work like World of Warcraft instance entrances. In the world, each portal is a physical entrance that suits its location: a cave mouth, a tunnel gate, an airlock, a docking bay or a built transit device. The destination and its rules are known before entry, and entry follows the normal ID rules.
- A template's reward seed **rotates weekly**. The caller passes the current week index into a pure hash together with the template id, the world seed and both versions, reusing the weekly reset used by WEEKLY-RESET-1 when that card lands. All players entering that template in the same week get the same layout.
- A run already in progress keeps its recorded seed and versions if the week changes. It finishes or ends on its recorded layout.
- **Seed codes can be shared for practice runs**, as in RTS games and Transport Tycoon Deluxe. A code carries the template, the full `u64`, and both versions, with a checksum. A code with an unknown template or an unsupported version is refused rather than silently generating a different map.
- The seed and all generation are offline. A server picking seeds is future work, gated on Sherif typing `"online yes"`. Until then seeds come only from these offline deterministic rules.

### 6.4 Validation and fixed skip order

Every candidate is validated before a player can enter. Checks run in this fixed order, and the first failure is recorded:

1. Template and versions: the template exists, is not a hub, capital or starting area, and both versions are supported.
2. BodyKind: terrain steps, jumps, drops, thrust routes and hazards fit the body's profile (section 1).
3. Connectivity: every region connects to the entry and the exit, and every NPC, quest and objective anchor is reachable (checklist 1 and 3).
4. No closed traps: every reachable region has a walking return to the exit, or a thrust return in open space (checklist 2).
5. Biome: terrain, hazards, foliage and palette obey section 2, and no foliage is on hard surfaces (checklist 5).
6. Resources: every resource is in an allowed habitat, resources form strategic clusters, and start sides are fair (checklist 6).
7. Landmarks, collision and access: landmarks and sightlines, registered collision, marked bounds, and the access rule (checklist 4, 7 and 10).

If check 1 fails because the template or version itself is invalid, no seed can fix it: refuse the request and do not skip seeds.

If a layout check fails, skip that candidate in this fixed order:

1. Try the input seed itself.
2. For attempt `k = 1, 2, 3, ... 31`, try `candidate = input seed + k`, wrapping at `u64::MAX`. These candidates are distinct and repeatable.
3. Use the first candidate that passes every check.
4. If all 32 fail, try that template's golden seeds in their pinned order and use the first that passes.
5. If none passes, do not open the instance. The player stays where they are, loses nothing and is not charged a reward clear.

Record the input seed, the accepted seed and the number of skipped candidates. A shared practice code stores the original input seed and versions, so regenerating it follows the same skip order and reaches the same map. Any change to this order requires a new generator version.

### 6.5 Golden seeds

Each template has a fixed set of golden seeds, including at least the boundary seeds `0` and `u64::MAX`, several ordinary seeds and, where one can be found, a seed that exercises the skip path. Each pins its accepted seed and `layout_hash`. Tests regenerate them on every supported platform and require identical results. A change to a pinned hash requires bumping the generator version (`docs/PROCGEN_DESIGN.md:127-128`). A change to BodyKind or biome rules that alters generated layouts bumps the rules version. Old golden records are kept so saves from earlier versions can still be tested.

### 6.6 Weekly per-template anti-farm rule

- Reward clears count **per character, per template, per week**, not per seed. The build card sets the weekly allowance under `docs/ECONOMY_CANON.md`.
- A reward run offers **no seed reroll**. Skipping a failing seed during validation is the only automatic change of seed, and it does not create another reward.
- Leaving, re-entering, switching instances or entering a different code does not reset the weekly count. The count is recorded once, when the clear is granted.
- Practice seeds pay **practice rewards only**, which never include the full reward of a weekly clear. A practice run stays a practice run even if its layout happens to match that week's reward layout.
- Rewards stay exploit-proof under R5 (`docs/design/LEVELS_CANON.md:24`), with no pay-to-win and no arbitrage loop (`docs/ECONOMY_CANON.md:37`).
- Reaching the weekly limit does not stop a player from exploring or practising. There is no daily check-in or repeated collection task.

## 7. Rathorai receipt pattern (optional audit trail)

A seeded run could optionally reuse the hash-chained receipt pattern from `tools/foundry-adapter`, which lives in the Ra-Thor tree and is not in Powrush-MMO at `bb4557f4`. That tool writes SHA-256 hash-chained records that can be verified offline.

The receipt would record the template, input seed, accepted seed, rules version, generator version, generator hash, layout hash and outcome. A verifier can regenerate the map and compare it, for replayable bug reports and for checking a claimed clear.

This is **verification and audit trail only**. It is adopted only when a test proves it adds value, and it is never a client dependency. Without a receipt, every instance still generates, plays and saves normally. An offline receipt alone does not prove that a player honestly completed a run against a modified client; reward limits remain enforced by section 6.6. Any mention of Rathor.ai or related marks is a trademark reference only.

## 8. Re-base clause

START-LEVEL-1 and the Sanctuary rework are re-cut on this canon instead of patched. They design the starting level from the route network up, under sections 1-4. The LEDGE-ESCAPE-1 ramps (Merge 177; `client/src/terrain.rs:249-272`, `client/src/ledge_ramps.rs:1-6`) and the shelf-1 rescue (`client/src/human_presence.rs:1664-1714`) stay as the floor until then.

`docs/PLACES_BIBLE.md:5` says "Sanctuary Prime = yard only." That conflicts with a real, explorable starting level under t3823u. **The newest ruling wins** (`docs/design/STARTING_AREAS_GDD.md:12`), so Sanctuary becomes an explorable starting level. The other restrictions on that line, keeping Heartwood, the market, Brood Spire and race select out of the Sanctuary yard, are not overridden by t3823u and remain unless a later ruling changes them. This page records the conflict and does not edit `docs/PLACES_BIBLE.md`.

## 9. Limits

Docs only. No code, assets, networking, `server/` or save change. No new player-facing copy. No `client/**` change. No test removed. Online grey.

## 10. Lower-risk path

A full rebuild is costly. Layout spans about 13,133 lines across terrain, ramps, water, collision, Heartwood, vegetation and climate plane, plus locomotion, and at least 91 tests in 25 files pin geometry or anchors (Hands input to Core's CUT).

1. **This rules doc** lands first.
2. **Validator card** (card name TBD by Lead). It runs the section 4 checklist over the current maps and reports every failure, including those in section 5, without changing any map. It separates confirmed failures from suspected ones and marks each report item with its map, preset and location.
3. **Area-by-area fixes.** Fix one area at a time, rechecking the whole area against section 4. Keep the named anchors:
   - reseats at Sanctuary (0, 0.9, -11) and Heartwood (0, 0.9, 6) (`client/src/combat_core.rs:529-532`, `client/src/wellsworn.rs:28`, `shared/heartwood_lamp.rs:30`);
   - travel landings (`client/src/human_presence.rs:804-816`, `client/src/hex_travel.rs:264`);
   - quest NPCs (`client/src/starting_quests.rs:45-53`);
   - foes (`client/src/combat_core.rs:63`);
   - `RACK_POS` (`client/src/cell_rack.rs:32`);
   - vegetation exclusions (`client/src/vegetation.rs:802`, :954, :1021);
   - `PlaceId` strings and indices.
4. **Old-save tests on every rebuild.** Every rebuild loads saves written by the previous version and confirms that the character, place and progress survive and that the character starts on safe, walkable ground. The save holds no player position; the current hex is saved separately (`shared/hex_travel.rs:40`).

**Follow-on sequence.**

1. NOISE-SWEEP-QUICK-1 (building in parallel with this card).
2. WORLD-RULES-1 (this docs card).
3. HUD-SCALE-1.
4. The fold as posted (comment 8209374148), with LOW-GRAV-JUMP-1 setting the Earth baseline before any per-body physics build.
5. Validator card (card name TBD by Lead), after this doc lands.
6. START-LEVEL-1, re-based on this canon, then the Sanctuary rework.
7. Per-body physics profile and seeded generator build cards (card names TBD by Lead).

**Sherif veto (stills only):** any still from a later map or build card that shows a new layout, look, body or biome, including the Sanctuary layout and whether the circular court stays, and any per-body physics feel visible in play. Sherif may rule otherwise.
