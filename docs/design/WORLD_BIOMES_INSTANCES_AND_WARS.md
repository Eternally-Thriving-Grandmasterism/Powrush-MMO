# World rules: biomes, instances and wars (WORLD-RULES-CANON-1)

Card WORLD-RULES-CANON-1 (Merge 73 candidate), docs only. No code, no assets, no new player-facing copy. Online grey.

This page writes down Sherif's rulings on where resources belong, how shared areas and instances fit together, and how unified guilds fight their wars. It is indexed from [`docs/GDD.md`](../GDD.md) §6. Where an older line in another doc disagrees, Sherif's newer word wins, and the clash is named in §5 below.

**Whose words.** The quoted rulings are Sherif's. Everything else on this page is the 4/4 unanimous PATSAGi Council design (Wild, Hands, Clerk, Core) under his standing "deliberate and decide" order, and **Sherif may veto** any of it. Every number on this page is a council placeholder for playtests, not his canon. No new names are coined here; any name a later card needs stays held for Sherif's OK.

## Sherif's rulings this page records

- **2026-12-16, 10:25 AM ET (t3255u):** minions (droids and robots) can be owned by a guild or similar group (corporations, gangs), like ARK's tribe ownership but more intuitive and thoughtfully designed.
- **2026-12-16, 10:28 AM ET (t3256u):** all group entities (guilds, corporations, clans, gangs) are unified into one group system run like Conquer Online's guild system but better, with guilds managing their own diplomacy in real time as needed.
- **2026-12-20, 7:18 PM ET (t3387u), world architecture and wars:** pair efficient World of Warcraft-style instances with Conquer Online-style shared common areas everyone sees together, including dedicated Guild War zones and rules for weekly server wars.
- **2026-12-20, 7:18 PM ET (t3387u), resource placement:** resources must spawn in biome-logical areas: mining and ore around hilly, rocky and underwater areas, herbs and mushrooms in forests, and similar natural habitats inspired thoughtfully by ARK, The Elder Scrolls and World of Warcraft.

Related earlier rulings kept here: mounts and travel (t3254u), smithed gear adding fight power inside the class kit (t3251u, "1a"), and kill XP (t3236u, "1b").

---

## 1. Biome-logical resource rules (ARK / Elder Scrolls / WoW)

**Rule.** A wild resource spawns only where its habitat allows. Placement is data, not per-card taste: each spawn point carries a `BiomeTag` (the biome it sits in) and a `TerrainFeature` (the ground under it), plus elevation and water depth.

**Terrain features.** `PavedPlaza`, `FlatGrass`, `RockySlope`, `CliffBase`, `ForestFloor`, `ShadedRoot`, `CoastalShelf`, `DeepWater`.

### 1.1 Habitat table

| Habitat | Terrain features | Elevation / water depth | Resources that belong there |
|---|---|---|---|
| Rocky hills, ridges, cliff bases, crags and caves | `RockySlope`, `CliffBase` | Raised ground, dry or damp cave floors | Ore and crystal veins, loose stone and boulders |
| Underwater reefs, lakebeds and trenches | `CoastalShelf`, `DeepWater` | `CoastalShelf`: shallow water. `DeepWater`: below the dive line | Submerged ore and crystal seams, pearls and coral, sunken salvage, aquatic flora |
| Forests, shaded canopies, mossy roots and damp hollows | `ForestFloor`, `ShadedRoot` | Ground level under canopy; hollows slightly below | Herbs, medicinal plants, mushrooms and fungi, timber and sap |
| Plains, meadows and ruins | `FlatGrass` | Open, level ground | Wildlife (hunting and skinning), surface fiber and flax, Sentry and ruin scrap. **Never heavy ore on flat ground** |
| Paved plazas and Sanctuary roads | `PavedPlaza` | Built ground | **No wild resources:** zero wild ore and zero forest mushrooms. Only placed stations (forge, crafting) and NPCs |

Habitat rows follow Sherif's t3387u examples and extend them by the same natural logic (council design). A resource not listed in a row is placed by the same logic on its card, and the card names the row it used.

### 1.2 Sanctuary's starter Ore Veins

Sanctuary's 3 starter Ore Veins (`SANCTUARY_VEINS` in `client/src/ore_vein.rs`) stand on the Sanctuary yard today. Under this rule they move onto authored rocky hill-foot outcrops along Sanctuary's perimeter, so a new player still finds them within the opening walk, but on rock. That move is card **BIOME-RESOURCE-RULES-1**, not this docs card. The same card checks Heartwood's 3 veins against the table.

### 1.3 CI invariant contract

Later cards add a test, `assert_resource_biome_fit`, that walks every authored and generated resource spawn and **fails CI** if any spawn sits on a terrain feature or depth its habitat row does not allow (for example an ore vein on `PavedPlaza` or `FlatGrass`, or a mushroom on a plaza). The test is not written by this docs card.

---

## 2. Hybrid shared common areas + WoW-style instances

Sherif (t3387u): pair efficient World of Warcraft-style instances with Conquer Online-style shared common areas everyone sees together.

Every place a player stands is keyed by **`(ZoneId, InstanceKind, InstanceId)`**. `InstanceKind` is one of the three classes below. `InstanceId` is `0` for a shared common area.

| Class | `InstanceKind` | Where | Who sees whom |
|---|---|---|---|
| **A · Shared common** | `SharedCommon` | Sanctuary hubs, market plazas, diplomacy squares, main roads, open gathering frontiers | Everyone on the shard together, the Conquer Online / WoW hub and frontier feel |
| **B · Private instance** | `PrivateInstance` | Dungeons, boss lairs, story and redemption trials, personal or party caves | Only the player or party that entered |
| **C · War zone** | `WarZone` (`WarInstance`) | Dedicated Guild War and Weekly Server War maps | The guilds and allies signed into that war |

### 2.1 Class A · SharedCommon

- All players in the zone share one world. Interest is managed by a 2D spatial-hash area of interest, so each client only receives what is near it.
- Soft overflow sharding only above a player cap. When it happens, party and guild members are kept together on the same shard.

### 2.2 Class B · PrivateInstance

- Spins up when the player or party enters, from the zone's authored template.
- Clean idle teardown: when the last member leaves and the idle time passes, the instance is torn down, and the next entry gets a fresh reset.
- Zero spawn-camping: entry points are protected, and no player can wait at another party's entry.

### 2.3 Class C · WarZone

- Dedicated war maps isolate siege load from the peaceful hubs, so a big war never slows Sanctuary.
- Runs under the war rules in §3.

---

## 3. Unified guilds, Guild War zones and Weekly Server Wars

### 3.1 One guild system

- All group entities (guilds, corporations, clans, gangs) are **one** guild system, run like Conquer Online's guilds but better (t3256u). "Kind" stays a role-play label only, with no stat bonus.
- Guilds manage their own diplomacy **in real time**: each pair of guilds is `Allied`, `Neutral`, `Hostile` or `War`.
- Diplomacy changes carry a cooldown during an active war, so no guild flips sides mid-fight (matches the no-mid-war-flip proposal in [GDD_LOGISTICS_SOCIETY](GDD_LOGISTICS_SOCIETY.md) §2.3).
- Droids and robots (minions) can be owned by a guild (t3255u). Each instance class has per-instance caps on players and minions.

### 3.2 The war map and the weekly window

- The Guild War map is a dedicated Citadel / Gates map with the **Charter Pole** ([COMBAT_AND_PVP](COMBAT_AND_PVP.md) :68, "The held objective in a guild-war instance").
- Weekly Server Wars run on a fixed weekly prime-time window, configurable per shard, with an in-game countdown. Existing window and score rules stay in [COMBAT_AND_PVP](COMBAT_AND_PVP.md) §10 unless a later card changes them.

### 3.3 Hard rules

- **0 PvP hit XP.** A hit on another player never pays XP, in or out of war.
- **Zero PK infamy inside active war zones.** Fighting there is the war, not a crime.
- **Live diplomacy governs friendly fire.** Allied guild members cannot harm each other; Hostile and War guilds can, inside war rules.
- **Sanctuary Domes stay 100% safe.** No war or PvP reaches inside a dome.
- **Victory rewards:** a guild banner, Sanctuary prestige, and territory or resource perks that are **not pay-to-win**. No Battle Power, no P2W mall, no cash-shop power.

### 3.4 Online grey guardrail

All live multiplayer, PvP and network flips stay **HOLD until Sherif says `"online yes"`**. Until then, guild diplomacy, war rules and instances are built as offline deterministic simulation and tests only. Nothing on this page lights Title Online, opens a socket or unparks `server/`.

---

## 4. Implementation card queue

In order, after Merge 72 (`SFX-CORE-1`):

1. **WORLD-RULES-CANON-1** (this card, docs only).
2. **BIOME-RESOURCE-RULES-1**: move Sanctuary's 3 starter Ore Veins to rocky hill-foot outcrops, tag spawns with `BiomeTag` + `TerrainFeature`, add `assert_resource_biome_fit` to CI.
3. **ZONE-INSTANCE-CONTRACT-1**: the `(ZoneId, InstanceKind, InstanceId)` contract, the three zone classes, offline only.
4. **GUILD-WAR-RULES-SIM-1**: unified guild diplomacy and war rules as a deterministic offline simulation.
5. **The 3-phase AAA MMO roadmap** Sherif approved (t3397u):
   - **Phase A, first-minute feel, look and sound:** `COMBAT-FEEL-VFX-1` + `CAM-MOVE-POLISH-1`; `ATMOS-LIGHT-SKY-1` + `WATER-WEATHER-1`; `AUDIO-AMBIENCE-MUSIC-1`; `ANIM-PIPELINE-1`.
   - **Phase B, modern UI, navigation and living world:** `UI-TOOLTIP-COMPARE-1`, `KEYBIND-REMAP-1`, `MAP-MINIMAP-1`, `WORLD-MAP-FOG-1`; `NPC-DIALOGUE-PORTRAIT-1`, `LIVING-HUB-1`, `RACIAL-STARTERS-1`, `CODEX-BESTIARY-1`.
   - **Phase C, social spine, endgame and MMO scale (pre-Online gate):** `SOCIAL-CHAT-LOG-1`, `GUILD-ROSTER-UI-1`, `SOCIAL-ECON-1`; `ENDGAME-LOOP-1`; `WORLD-STREAM-LOD-1`, `NET-PREDICT-PERSIST-1`.

Every card keeps Online grey until Sherif flips `"online yes"`.

---

## 5. Older lines this page reconciles

These older lines are kept as written (so line-pinned doc tests stay green). Read them with this page:

| Older line | What it says | Read it now as |
|---|---|---|
| [GDD_IMMERSION_REVISION](../GDD_IMMERSION_REVISION.md) :55 | The weekly guild war becomes the House week bill, "not a siege"; weekly wars stay parked Sky weather, after Online | Real weekly Guild Wars and Weekly Server Wars on dedicated war maps, plus WoW-style instances beside shared common areas (t3387u). Still after Online |
| [GDD_IMMERSION_REVISION](../GDD_IMMERSION_REVISION.md) :60, :186 | "no XP-from-kills"; "XP-from-kills" refused | A monster kill pays a small XP bonus on top of hit XP (t3236u). **PvP** kills still pay 0 XP |
| [LEVELS_CANON](LEVELS_CANON.md) :103 | "The kill-XP and HUD refusal lines are unchanged." | Kill XP for monster kills is recorded at [LEVELS_CANON](LEVELS_CANON.md) :15 (t3236u, KILL-XP-1) |
| [GDD_LOGISTICS_SOCIETY](GDD_LOGISTICS_SOCIETY.md) §2.1 | A group registers as one kind: guild, gang, corporation, not-for-profit, or other | One unified guild system (t3256u); kind is a label only |
| [GDD_LOGISTICS_SOCIETY](GDD_LOGISTICS_SOCIETY.md) AL8 (:162) | Offline droids and drones stay refused | Sherif lifted it (2026-12-13, t3136u): offline work is allowed while the server is running. Guild-owned droids follow t3255u |
| `shared/fabricator.rs:7` (code comment) | "Recipes are not +DPS." | Smithed weapons and armour add fight power inside the class kit (t3251u, "1a"). Not edited by this docs card |

---

## 6. Hard-surface foliage realism and strategic resource belts (Dec 22, 2026)

Two standing world-building rules locked by Sherif on 2026-12-22 apply across every biome and zone:

1. **Hard-Surface Foliage Realism (t3543u).** Zero wild grass tufts, shrubs, foliage, or forest debris (such as fallen logs) may grow through or rest across stones, cobblestone paving, masonry, foundations, encounter pads, or other hard surfaces in any biome. Intentional courtyard trees standing on paved stone sit inside sculpted raised stone-curbed soil planter beds so foliage meets earth rather than raw paving.
2. **Strategic Resource Belts (t3544u, t3545u).** Pair World of Warcraft-style biome-logical habitats and rewarding travel routes with modern SimCity / Cities: Skylines-style strategic resource belts. Rich ore ridges, timber stands, fertile basins, and shoreline deposits are sited as meaningful regional clusters that reward settlement placement, supply lines, and guild infrastructure decisions rather than uniform noise.

Still in force, unchanged: no Battle Power and no P2W ([GDD_IMMERSION_REVISION](../GDD_IMMERSION_REVISION.md) :58-59), Sanctuary Domes safe, and Online grey until `"online yes"`.

---

## 7. Identity, modular kit and frontier risk (X-INSPIRE-CANON-1, Dec 25, 2026)

Settled unanimously by Ra-Thor (Wild) and the PATSAGi Councils (Hands, Clerk, Core) from Sherif's @AlphaProMega X posts. Docs only; Sherif may veto or amend.

- **Unmistakable identity.** Powrush reads as itself at a glance, in its peoples, places and gear, within Powrush Lore Canon.
- **Visibly modular kit.** Gear, droids and mounts are visibly modular and kitbashed, so parts and upgrades can be seen on the model.
- **Risky frontier runs.** Travel beyond the safe zones carries real risk and reward, within the zone rules of §2 and the safe Sanctuary Domes of §3.3.
- **Live faction rivalry.** Factions and guilds compete openly, through the unified guild diplomacy and wars of §3.

Still in force: Online grey until `"online yes"`.
