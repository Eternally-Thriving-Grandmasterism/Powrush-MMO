# ECONOMY_CANON.md - Powrush-MMO economy canon

ECONOMY-CANON-1. Docs only. This file changes no code, save or behaviour.

It records the council decision of 2026-12-28 on the economy, under Sherif's delegation t3716u, Sherif's naming at t3721u, the build-order and multiplayer decision under t3725u (ratified by Wild, Hands, Clerk and Core), and Sherif's internal testing decision t3731u. Sherif may veto or amend.

This file amends the existing economy design in [CREDIT_RESERVE_LOGISTICS.md](CREDIT_RESERVE_LOGISTICS.md), [LAYERED_GAMES_AND_SERVER.md](LAYERED_GAMES_AND_SERVER.md) and [RBE_RA_THOR.md](design/RBE_RA_THOR.md). It plugs into the economy owner in `docs/SYSTEMS_SPINE.md:72-80` and `docs/SYSTEMS_SPINE.md:279-289`; it does not create a parallel economy. Current behaviour is marked as current; the decided rules that code does not yet apply are requirements for later cards. Values the decision did not set are listed as open in section 9 and are not filled in here.

Line numbers refer to main `45ff87b078d5b58e1f52239586075297be0d887b`.

## 1. Currency

- There is no coin and no new currency. One ledger, with no separate currency or token per layer (`docs/LAYERED_GAMES_AND_SERVER.md:157`).
- Barter goods are the medium of exchange. The Salvage Compact at Rustgate is neutral, offline-honest, material-for-material barter (`docs/design/UNPLAYABLE_FACTIONS.md:63-71`; `client/src/salvage_compact.rs:68-74`). Differences between peoples create comparative advantage, which creates trade (`docs/LAYERED_GAMES_AND_SERVER.md:149`).
- Power cells are the cross-species trade good. They are physical goods from the logistics layer, already named as droid upkeep (`docs/LAYERED_GAMES_AND_SERVER.md:433-434`). Electricity remains a resource, not a currency (`docs/design/SERVER_MORALITY.md:176-178`, `docs/design/SERVER_MORALITY.md:346`). Power cells are in the current material set as one stacked count under Materials, cap 50 (`client/src/hunt_skin.rs:65-66`, `shared/economy_intent.rs:17`).
- Reserve credit is the single repair-rights ledger. Reserve is a take kept as repair-rights to spend later; Flow restores the field (`docs/CREDIT_RESERVE_LOGISTICS.md:24`, `docs/CREDIT_RESERVE_LOGISTICS.md:59`, `docs/RBE_FIRST_HOUR.md:9-11`). The week score remains tons plus restored (`docs/CREDIT_RESERVE_LOGISTICS.md:25`, `docs/SYSTEMS_SPINE.md:281`).

Current Rustgate deals, both one-way: 3 Scrap for 1 Ore, and 4 Scrap for +1 Temper on equipped gear, up to +9 (`client/src/salvage_compact.rs:71-74`, `client/src/salvage_compact.rs:132-169`, `shared/temper.rs:12`).

Several separate Reserve values exist in current code: climate allocation (`shared/climate_node.rs:180`), the allocate panel (`client/src/rbe_allocate_choice.rs:125`), the fabricator (`shared/fabricator.rs:73-76`, `docs/LOOP_MAP.md:35`), the ledger binder (`shared/ledger_bind.rs:80`) and the guild treasury and purse (`client/src/guild_group.rs:570-572`). They must be unified into the single Reserve ledger by a later card. The shared double-entry ledger is an existing starting point (`shared/ledger_tx.rs:1-5`, `shared/ledger_tx.rs:45`). This card does not define the migration.

## 2. Regional abundance

- Regional abundance eases NPC fees in bounded steps. Bounded NPC ratio drift already exists in design (`docs/LAYERED_GAMES_AND_SERVER.md:273`), as does a cost that falls as trust grows (`docs/PLAYABLE_RACES.md:259`).
- Regional abundance can regress through war, raids or neglect. Existing design already allows regimes to sit side by side and to regress, and names extraction, war attrition and other recoverable failures (`docs/LAYERED_GAMES_AND_SERVER.md:225-236`).

There is still no price ticker and no Market (`docs/CREDIT_RESERVE_LOGISTICS.md:61`, `docs/CREDIT_RESERVE_LOGISTICS.md:93`). Current Rustgate rates do not change with abundance (`client/src/salvage_compact.rs:73-74`).

## 3. Sinks, caps and no arbitrage

- The sinks are upkeep, wear, rising Temper cost and salvage loss. Upkeep and wear are existing ledger sinks (`docs/LAYERED_GAMES_AND_SERVER.md:130`, `docs/LAYERED_GAMES_AND_SERVER.md:433`, `docs/LAYERED_GAMES_AND_SERVER.md:624`).
- Temper cost must rise with Temper level. Current Rustgate Temper is a flat 4 Scrap at every level (`client/src/salvage_compact.rs:145-169`). Temper remains capped at +9 (`shared/temper.rs:12`).
- Salvage returns less than crafting consumed. Salvage returns only Scrap and Bandages, never Ore or Hide (`client/src/salvage.rs:111`, `client/src/salvage.rs:130-146`).
- The stack cap is 50. This matches the existing material cap (`client/src/hunt_skin.rs:27`).
- There is a weekly barter soft cap. Current Rustgate deals have no cooldown or weekly limit (`client/src/salvage_compact.rs:644-655`).

**No arbitrage.** No loop may create net value. The Rustgate exchange of 3 Scrap for 1 Ore and the Temper costs must not round-trip.

Current example: a Forged Blade costs 2 Ore and 1 Hide (`client/src/forge.rs:28-29`). If both Ore come from Rustgate, that is 6 Scrap plus the Hide. Salvaging a crafted blade at any Temper returns at most 3 Scrap and 1 Bandage (`client/src/salvage.rs:136-139`). Each Temper at Rustgate also costs 4 Scrap today (`client/src/salvage_compact.rs:74`). Eased fees, free services and any new power cell deal must preserve the no-arbitrage rule.

## 4. Automation

Automation boosts groups (guilds, corporations, clans, gangs), not individuals. Those group entities are one unified group system (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:12`, `docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:82`). The existing automation law limits automation to guild-chartered units owned by a registered group, and automated output earns group throughput only (`docs/design/GDD_LOGISTICS_SOCIETY.md:155-162`). This decision does not lift its existing Online or offline restrictions.

## 5. Never purchasable

- These can never be purchased: levels, power past the cap, names, titles, rank, quests, redemption and access. This agrees with existing rules that the rarest chase items are earned and never sold (`docs/LOOT_RULINGS.md:38`), that no purchase moves the morality meter (`docs/design/SERVER_MORALITY.md:271`), and that paying for righteousness sells standing (`docs/design/LEGACY_GDD_RECONCILIATION.md:317`).
- Nothing is ever sold for real money. There is no real-money trading (RMT), no cash shop and no auction house (`docs/FACTION_HERALDRY.md:20`, `docs/design/UNPLAYABLE_FACTIONS.md:30-31`, `docs/LAYERED_GAMES_AND_SERVER.md:889`). Market stays HOLD (`docs/OFFLINE_SKU.md:61`).

## 6. End state

- A maxed region becomes **"the Commons"**, with free services. Regions that reach this before the world-wide shift stay "the Commons". Existing design describes a resource-based regime in which needs are met from commons and contribution earns standing (`docs/LAYERED_GAMES_AND_SERVER.md:221-222`).
- The world-wide shift happens at the **Crownstone ending**. In existing canon, destroying the Crownstone is permanent per server; the credits roll and play continues in a mature world where weekly wars remain possible (`docs/CROWNSTONE_TRILEMMA_PATHS.md:34-36`, `docs/CROWNSTONE_TRILEMMA_PATHS.md:46-51`). Only Destroy rolls the credits; Sabotage and Capture are steps on the way (`docs/CROWNSTONE_TRILEMMA_PATHS.md:61`).
- At that shift, Reserve becomes a **Lineage contribution record**. Existing game canon uses Lineage for a player's people (`client/src/player_lineage.rs:21-28`, `docs/design/LINEAGE_DAY.md:27`), distinct from the Rathor.ai Lineage Day observance in that same doc. **Open:** this decision does not define the record's fields or the conversion.

**Lore term - in-game lore and dialogue ONLY.** The in-world name for the end-state economy, as Sherif named it at t3721u, is **"Artificial Godly intelligence managed resource based economy (AGIMRBE)"**. AGIMRBE and its expansion must never appear in store, marketing or public copy. It is fiction inside the game and makes no claim about the real world (`docs/design/RBE_RA_THOR.md:7`, `docs/design/RBE_RA_THOR.md:12`).

## 7. Authority and network

The game is designed for multiplayer now; multiplayer is enabled later. The authority and save foundation comes before the economy code.

- Every economy action (barter, Temper, salvage, quest reward, Reserve change) is an **intent** applied by shared rules in `shared/` on a **fixed tick**, with **stable ids**. Offline and future online use the same rules.
- Existing basis: game truth is pure functions in engine-free `shared/`, and the client and any future server are shells that call them (`docs/LAYERED_GAMES_AND_SERVER.md:93`). Clients send intents, never results (`docs/LAYERED_GAMES_AND_SERVER.md:598-599`). The simulation runs on a fixed tick and refuses wall-clock time, unseeded randomness and hash-map order as gameplay truth (`docs/SIM_AND_HAND_CANON.md:59-80`). Ledger transactions are idempotent so a retry never pays twice (`docs/LAYERED_GAMES_AND_SERVER.md:610-612`, `docs/LAYERED_GAMES_AND_SERVER.md:624-626`).
- Current gap: much of the economy is client-side, including Rustgate (`client/src/salvage_compact.rs:132-169`), and the built authority today is the offline client (`docs/SYSTEMS_SPINE.md:356-369`). The existing hex protocol has no barter or quest operations (`shared/hex_protocol.rs:57-72`).
- **Saves must be versioned.** There is no canonical save today; existing saves must load after a schema change (`docs/SYSTEMS_SPINE.md:393-397`). The separate shared simulation already stamps its persistence with a version (`shared/net_predict_persist.rs:55-58`).
- **Online stays grey** until Sherif's own words **"online yes"**. Where canon says the Steward, that means Sherif's own word as relayed (`docs/LAYERED_GAMES_AND_SERVER.md:56`, `docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:102`, `docs/NET_OFFLINE_CONTRACT.md:15-17`). The security gate before Online remains (`docs/PRE_RELEASE_LAW.md:50`, `docs/NET_OFFLINE_CONTRACT.md:110`).
- **Internal or simulated multiplayer testing on loopback is permitted** by Sherif at t3731u: "Yeah we can do internal testing with multiplayer even if simulated, after all it's a game, and later when the time is right we will have real servers." This covers simulated players and private loopback (`127.0.0.1`) sessions (`docs/NET_OFFLINE_CONTRACT.md:56-59`, `docs/OFFLINE_SKU.md:31-32`). Real servers come later. LAN, public bind and hosting are not included.
- **NET-CANON-1** will detail networking.

## 8. Reconciliation with earlier canon and current code

Earlier docs keep their history. Where this file settles a point, this file governs the economy from its merge; points marked open remain open.

1. **"No currency" versus Reserve.** Reserve is the single repair-rights ledger. Loot still has no currency, and party trade stays item for item (`docs/LOOT_RULINGS.md:49`, `docs/LOOT_RULINGS.md:93`). "Unlock currency" for restored plus tons (`docs/MERCY_TEMPER_PROGRESSION.md:99`) is loose wording for the week score, not a currency. No second currency is added.
2. **Barter versus Reserve spending.** Trade exchanges goods. Reserve remains repair-rights credit, and upkeep and hiring paid in Reserve (`docs/LAYERED_GAMES_AND_SERVER.md:130`, `docs/LAYERED_GAMES_AND_SERVER.md:426`) belong to that one ledger. The older offline description of trade as sharing Flow or Reserve (`docs/OFFLINE_ECONOMY_COURT.md:23`) remains a separate sharing action and is not the definition of barter.
3. **Buy and sell wording.** Where older text says buy or sell for in-game exchange, it is read as barter with goods or as spending Reserve for the service the existing rule names (`docs/LAYERED_GAMES_AND_SERVER.md:121-122`, `docs/LAYERED_GAMES_AND_SERVER.md:426-427`, `docs/design/GDD_LOGISTICS_SOCIETY.md:167`, `docs/DESIGN_PILLARS.md:62`). There is no price, no sell and no ticker (`docs/CREDIT_RESERVE_LOGISTICS.md:61`, `docs/GDD_IMMERSION_REVISION.md:100`). **Open:** the blueprint described as bought with in-game currency (`docs/design/AUDIO_RADIO_QUEST_DESIGN.md:130`) and the match-only charge shop (`docs/design/COMBAT_AND_PVP.md:394`) are not reconciled by this decision; neither may become a currency.
4. **Dynamic fees versus no price.** Only bounded easing of NPC fees by regional abundance is adopted. The legacy dynamic-pricing line is not adopted (`docs/rbe-implementation-v14.5.md:9`). Exchange (R3) stays HOLD (`docs/LAYERED_GAMES_AND_SERVER.md:220`).
5. **Sinks.** The offline line "No currency sink" (`docs/FUN_WITHOUT_WOW.md:47`) still holds for coin: there is none. The sinks in section 3 consume goods or Reserve credit. Existing secondary sinks, such as insurance and spoilage (`docs/LAYERED_GAMES_AND_SERVER.md:201`, `docs/LAYERED_GAMES_AND_SERVER.md:272`), are neither removed nor expanded here. **Open:** how the weekly barter soft cap fits the offline week, which has no lockout and no server clock (`docs/FUN_WITHOUT_WOW.md:47`).
6. **Emergent economy versus a fixed world-wide ending.** Players still shape regional abundance, and it can regress. The world-wide shift is set at the Crownstone ending rather than chosen by a server (`docs/LAYERED_GAMES_AND_SERVER.md:211`, `docs/CROWNSTONE_TRILEMMA_PATHS.md:51`). **Open:** The Waking is a separate server-wide unlock of the Ra-Thor guide, earned by contributions and explicitly online only (`docs/design/RBE_RA_THOR.md:33-44`). Its relation to the Crownstone ending is not defined, and This decision sets only the Crownstone ending as the point of the world-wide economy shift. **Open:** how the Crownstone ending happens in offline play, and what regional regression does in the Commons or after the world-wide shift.
7. **Terminology.** "After-credits" means after the end credits, not after a credit currency (`docs/CROWNSTONE_TRILEMMA_PATHS.md:34`). Automation rung F, full autonomy (`docs/design/GDD_LOGISTICS_SOCIETY.md:145`), is different from immersion rung F, hub dress (`docs/GDD_IMMERSION_REVISION.md:167`).
8. **End-state charges.** Automation rung F currently pays upkeep in Reserve even though it unlocks after the credits (`docs/design/GDD_LOGISTICS_SOCIETY.md:161-167`). After the Crownstone ending Reserve is a Lineage contribution record, so that charge cannot continue as written. **Open:** which sinks still apply in the Commons, where services are free, and after the world-wide shift.
9. **Legacy RBE docs.** The real-world income line (`docs/rbe.md:8`) and the contribution NFT line (`docs/rbe-implementation-v14.5.md:33`) are not canon; section 5 governs, and NFTs stay refused (`docs/LAYERED_GAMES_AND_SERVER.md:889`). The legacy status claim (`docs/rbe-implementation-v14.5.md:25`) does not describe the current build; `full_rbe` remains off by default (`docs/FULL_RBE_STATUS.md:8`). The vision of no scarcity (`docs/rbe.md:3`) describes an end state, while the first hour teaches Flow and Reserve (`docs/RBE_FIRST_HOUR.md:9-11`).
10. **Four-place limits.** The old four-place limits (`docs/CREDIT_RESERVE_LOGISTICS.md:51`, `docs/GDD_IMMERSION_REVISION.md:170`) were lifted by Sherif (`docs/design/LEGACY_GDD_RECONCILIATION.md:132`). These economy rules are not limited to four places. This file adds no place.
11. **Rustgate and hub rules.** Rustgate remains the neutral barter outpost Sherif named (`docs/design/UNPLAYABLE_FACTIONS.md:63-71`). It is not a hub vendor strip or an auction corner (`docs/GDD_IMMERSION_REVISION.md:170`). The phrase "market plazas" (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:56`) does not lift Market HOLD, and the Sanctuary yard still has no market (`docs/PLACES_BIBLE.md:5`).
12. **Temper costs.** The older Temper table lists other costs (`docs/MERCY_TEMPER_PROGRESSION.md:269-271`); live Rustgate takes a flat 4 Scrap (`client/src/salvage_compact.rs:74`). Under this decision Temper cost rises with level. **Open:** the amount at each level and whether the older gates still apply.
13. **Several Reserve balances.** To be unified, as recorded in section 1.
14. **Repeat rewards.** The layered plan says repeated challenges give story and cosmetics only (`docs/LAYERED_GAMES_AND_SERVER.md:314`), while current code gives 15 Reserve for repeating a cleared weekly expedition (`client/src/endgame_loop.rs:101`). **Open:** the two may cover different scopes; this decision does not settle it. Any quest reward must still be an intent under section 7.
15. **Automation and the first hour.** The first hour still introduces no currency and no auction (`docs/RBE_FIRST_HOUR.md:24-27`). The refusal of automated harvest bots (`docs/OFFLINE_ECONOMY_COURT.md:24`) remains lifted only for group automation as stated in section 4.
16. **Networking.** The offline game remains a complete separate product (`docs/OFFLINE_SKU.md:22`); designing for multiplayer does not change that. **Deferred to NET-CANON-1:** commands and digests versus synchronized positions (`docs/NET_OFFLINE_CONTRACT.md:33-47`, `docs/LAYERED_GAMES_AND_SERVER.md:598-600`), the two existing tick rates (`client/src/feel_move.rs:15`, `shared/net_predict_persist.rs:38`), legacy public hosting text (`docs/FREE_HOSTING_TEST_DEPLOYMENT.md:1`), and binding beyond loopback. None of those older lines enables Online.
17. **Build order.** Earlier roadmaps put first-minute look and feel before some networking work (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:108-119`). The 2026-12-28 decision puts the authority and save foundation before the economy code, consistent with simulation coming first (`docs/STUDIO_ARCHITECTURE_ORDER.md:21-30`).

## 9. Values not set by this decision

- The steps, thresholds and bounds of regional abundance, including what makes a region maxed and how far it regresses.
- The rising Temper cost at each level and the amounts of upkeep and wear.
- The weekly barter threshold, the weekly reset, and what happens after the soft cap.
- Power cell sources and barter ratio (updated by POWER-CELL-2, 4-seat council 2026-12-29 under Sherif t3755u; all values tunable and open to Sherif's veto): random with pity (25% chance per eligible kill plus hidden saved pity after 8 dry eligible kills, via a dedicated counter hash in `shared/economy_intent.rs` with no `sim_rng`) from allowlisted sources (Heartwood Threshold Sentry, arena sentries, and arena Rival defenders; no open-world hostile humanoid exists yet and new ones join by name when built). The camp energy container follows as CELL-RACK-1. The Rustgate Salvage Broker barters 1 Power Cell for 6 Scrap one-way (no salvage back). These are interim first-hour/offline sources; the logistics chain remains the eventual primary source (`docs/LAYERED_GAMES_AND_SERVER.md:434`, section 1 above). Charge decay of stored cells is deferred to the upkeep card.
- The migration that unifies Reserve storage, and the conversion of Reserve into a Lineage contribution record.

## NET-CANON-1

Networking, deferred in section 8 item 16, is detailed in [NET_CANON.md](NET_CANON.md). Points it leaves open stay open. Online stays grey.
