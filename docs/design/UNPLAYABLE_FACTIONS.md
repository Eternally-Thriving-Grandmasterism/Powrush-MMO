# Unplayable canon NPC factions

Card: UNPLAYABLE-FACTIONS-CANON-1 (Merge 161). GREEN-DOCS. Docs only: no
client or shared code changes. Title Online stays grey.

Sherif, 2026-12-27 (t3681u, t3682u), directed that Powrush-MMO include
unplayable canon NPC factions with their own distinct styles, themes,
headquarters, questlines and world roles, for example neutral trade hubs
(like the WoW Goblins), strongholds with unique loot (like the WoW Ogres)
and specialist guild headquarters and questlines (like The Elder Scrolls).
He directed that this distinct-style rule apply throughout the game, drawn
from the Powrush Google Drive concept art, `docs/GDD.md` and the
powrush.com visual direction.

This file records the canon lock for those factions. It builds nothing.
Sherif locked the faction names on 2026-12-28 (t3711u, "1a 2a 3b 4a"):
The Salvage Compact at Rustgate, the Korrath Broken-Blade Warband at
Bladehold, and The Quiet Hand. The Severed Signal is dropped. See the
Sherif name table at the end.

## 1. Hard gates (all hubs)

- No sixth People. These are unplayable NPC factions, never a new playable
  People (`PLAYABLE_RACES.md`, D0 stamp and the HUB-CANON-DOCS-1 note).
- In-realm camps and enclaves on existing `PlaceId`s only. No new
  `PlaceId` variant is added for an NPC faction hub.
- `Market` stays HOLD (`OFFLINE_SKU.md` line 61). No hub adds a Market
  variant to `PlaceId`.
- Online stays grey. No sockets, order books or online-only trade.
- No auction house, no mall, no RMT, no transmog, no second currency and
  no stat cosmetics (`FACTION_HERALDRY.md` section 1;
  `JOY_WITHOUT_MALL.md`).
- Every in-client visual passes `!is_brown_beige_family`.
- No foliage or debris on hard stone, paving or deck plates (Sherif,
  2026-12-22, t3543u).
- Only canon names on screen. A faction or office without a canon name is
  shown by a working name only after Sherif locks it
  (`STARTING_AREAS_GDD.md` section 1.3).
- Enslaved species are victims to free. A whole people is not a burn list
  (`LEGACY_GDD_RECONCILIATION.md` line 76).
- Lore stays grounded in Powrush canon. No invented gimmicks and no
  woo-woo copy.

## 2. The Unbound (live, Merge 160 UNBOUND-CAMP-1, #1553)

- Status: live on main (`f64ec2f5`).
- Place: `PlaceId::Depths`, camp centre `[-16.0, 15.0]`, on the
  fractured Earth fringe. Not a new Place.
- Leader: Vrendak the Unbound (`FACTION_LEADERS.md` section 8).
- Liaison: Camp Keeper, an Unbound office listed in
  `FACTION_LEADERS.md` section 8. Talk opens on E.
- Canon: `WORLD_BIBLE.md` line 121.

## 3. Neutral barter and salvage outpost (WoW Goblin role)

- Name, locked by Sherif on 2026-12-28 (t3711u, 1a): **The Salvage Compact**.
  Outpost name, locked by Sherif on 2026-12-28 (t3711u, 1a): **Rustgate**.
- Placement: outer fringe of the Threshold shelf, the neutral Earth
  borderland, on `PlaceId::Heartwood`. The Threshold shelf rides the
  Heartwood hex; `PlaceId` has no separate Threshold variant
  (`STARTING_AREAS_GDD.md` lines 168-169). This keeps the Sanctuary yard
  clean and leaves `Market` on HOLD.
- Role: offline-honest, material-for-material barter, salvage exchange,
  and physical bench or workshop finish and wear-maintenance services
  (`FACTION_HERALDRY.md` lines 18-20: real work at a bench, wear and
  maintenance). Neutral to every race and guild.
- Not allowed: no auction house, no listing board, no Market, no mall,
  no RMT, no second currency.
- Canon note: canon had no named neutral NPC trade faction before the
  lock. Neutral is a player stance, and trade stays barter. Sherif named
  the faction and its outpost on 2026-12-28 (t3711u, 1a).

## 4. Contested stronghold loot faction (WoW Ogre role)

- Name, locked by Sherif on 2026-12-28 (t3711u, 2a): the
  **Korrath Broken-Blade Warband**. Only the Korrath species is canon
  (`ENSLAVED_MINION_SPECIES.md` section 2.2).
- Stronghold name, locked by Sherif on 2026-12-28 (t3711u, 2a):
  **Bladehold**.
- Placement: outer north-east fringe of `PlaceId::Depths`, opposite the
  Unbound Camp at `[-16.0, 15.0]`, clear of spawn, the Peace node, the
  Dominion Commander, the Deep Lantern, veins, the rail and pre-existing
  Depths ground props.
- Role: a contested rogue or breakaway warband stronghold. It is strictly
  not a whole-species burn list (`LEGACY_GDD_RECONCILIATION.md`
  line 76). Planned content, each in its own later card: repeatable
  honour-duel encounters (`korrath_honor_fragment`), unique
  Temper/Forge-eligible drops (LOOT-VALUE-1), and a Crownstone-break and
  oath redemption questline.
- Note: "stronghold" in `client/src/endgame_loop.rs` means guild-war
  strongholds. This hub is an NPC faction keep and does not change that
  guild-war meaning.

## 5. Specialist and infiltrator guild (Elder Scrolls specialist guild role)

- Name, locked by Sherif on 2026-12-28 (t3711u, 3b): **The Quiet Hand**.
  The Severed Signal, the earlier council working name, is dropped.
- Canon seed: `DRAEK_ORIGIN_AND_THE_GREAT_BETRAYAL.md` line 105 (Draek
  espionage and infiltration) and line 62 (the fled Draek sect, a deep
  secret that stays secret in-world). The guild may draw on renegade
  operatives across the peoples, working against the Crownstone. Nothing
  here reveals the fled-sect secret in play.
- Placement, locked by Sherif on 2026-12-28 (t3711u, 4a): a hidden shadow
  alcove on the `PlaceId::Depths` shadow fringe, kept separate from the
  Unbound Camp and the Korrath stronghold. Stalactite City stays purely
  Cydruid.
- Role: an invite-only or quest-gated covert contract board: scouting,
  Crownstone relay sabotage, extraction and bounties on high-value
  military targets. No assassination-of-innocents framing, no Elder
  Scrolls trademark echoes, no stat cosmetics.

## 6. Council record (Merge 161 consultation, after f64ec2f5)

- Enslaved-species lists: all four seats kept
  `ENSLAVED_MINION_SPECIES.md` as the primary five-species roster and
  reconciled `PLAYABLE_RACES.md` section 7 additively, with no retcon.
- Docs-only first card: Core, Clerk and Hands supported landing this
  canon lock before any client hub card.
- Placement: Clerk, Core and Hands preferred in-realm camps on existing
  `PlaceId`s. Wild proposed new `PlaceId` variants. This file follows
  the existing-`PlaceId` reading.
- Stronghold anchor: Wild, Core and Clerk named a breakaway Korrath
  warband. Hands held that no enslaved people anchors a loot stronghold,
  citing `LEGACY_GDD_RECONCILIATION.md` line 76. This file records the
  Korrath warband only as a rogue or breakaway warband with a redemption
  path. Sherif settled the anchor on 2026-12-28 (t3711u, 2a): the
  Korrath Broken-Blade Warband at Bladehold, a breakaway warband with a
  redemption path, never a whole-species burn list. Hands's dissent stays
  on record above.
- Names: Hands held all three new names for Sherif. Clerk asked that new
  proper names be flagged for Sherif before on-screen copy. All new names
  below were working names until Sherif locked them (t3711u).

## 7. Sherif name table

| Name | Used for | Canon status | Needs Sherif |
|---|---|---|---|
| The Unbound | Unbound Camp, Depths | canon (`FACTION_LEADERS.md` section 8) | no, already canon |
| The Salvage Compact | neutral barter and salvage outpost | locked by Sherif 2026-12-28 (t3711u, 1a) | no, locked |
| Rustgate | outpost of The Salvage Compact | locked by Sherif 2026-12-28 (t3711u, 1a) | no, locked |
| Korrath | stronghold species | canon (`ENSLAVED_MINION_SPECIES.md` section 2.2) | no, already canon |
| Korrath Broken-Blade Warband | stronghold faction label | locked by Sherif 2026-12-28 (t3711u, 2a) | no, locked |
| Bladehold | Korrath stronghold | locked by Sherif 2026-12-28 (t3711u, 2a) | no, locked |
| The Severed Signal | specialist and infiltrator guild | dropped by Sherif 2026-12-28 (t3711u, 3b) | no, dropped |
| The Quiet Hand | specialist and infiltrator guild | locked by Sherif 2026-12-28 (t3711u, 3b) | no, locked |

A dropped name (The Severed Signal) may not appear in client strings.
Role titles coined for an NPC office are listed for Sherif's veto on
their own card.
