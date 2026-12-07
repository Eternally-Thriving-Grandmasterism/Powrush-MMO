# CONSUMABLE_TRADEOFFS.md — honest trade-offs on food and drink (CONSUMABLE-TRADEOFFS-1)

**Docs only. No code, no game string, no behaviour.** Card AMEND-122 CONSUMABLE-TRADEOFFS-1, read against `main` at `36d56020`. Offline-first: nothing here needs Online and nothing changes play today. The seven consumables already exist as a design in `docs/design/COMBAT_AND_PVP.md` §15 (line 497), and none is in the game yet. This card does not change §15. It records how what they give and what they cost is shown, and what the numbers already say.

**Status.** CONSUMABLE-TRADEOFFS-1 is a council proposal from the 2026-12-06 desirability pass. Sherif has not approved it. Every reading in §2 was deliberated by the councils under his standing delegation (t1767u, t1948u, t2247u, t2890u, t2915u). Each is a COUNCIL CHOICE, flagged for his veto.

**What this is, and is not.** A record of how the trade-offs are shown. It is play only. It makes no health claim and no claim about real food or drink, gives no advice about real eating or drinking, and never calls an item healthy or unhealthy. It adds no item, no number and no meter.

## 1. Sherif's words, verbatim

- t2899u: "Gameplay should make sense, because Powrush-MMO is trying to gamify in a fun way how to enlighten players to lead their best and healthiest possible lives to ultimately have positive valence and thriving for everyone by showing them how and why to adopt and improve their real life from their experience in Powrush-MMO; without turning the game, into a set of boring chores, Mate!"
- 2026-10-27, 8:03 PM ET: "Rewards which cannot be exploited are expected everywhere where they should belong in the universe of Powrush-MMO thoughtfully, wisely and rationally for logical use throughout the game. Leveling and exp are fine throughout I suppose for everything which is worth leveling up like Conquer Online, Runesscape, LOTRO, World of Warcraft and other similar MMOs as we have been discussing throughout development, Mate!"

His t2899u line is the bar for every row below: it makes sense, and it never becomes a chore. His 2026-10-27 line is the bar for anything an item gives: it cannot be exploited.

## 2. Council readings (each a COUNCIL CHOICE; Sherif may veto)

| # | Question | Reading |
|---|---|---|
| CT1 | What does honest mean? | COUNCIL CHOICE: before a player uses an item, its line shows what it gives and what it costs as numbers, in the same type and weight, with no colour that says good or bad. Nothing the item does is hidden. There is no lecture text: no advice, no warning sentence, and no word that calls an item healthy or unhealthy. |
| CT2 | The quick boost, then the dip | COUNCIL CHOICE: that is the Catalyst Draught and the two stims, as they already stand in `docs/design/COMBAT_AND_PVP.md` §15 (lines 507-509). No new item and no new number. Read as written, one Catalyst Draught fills Surge to 40, which is below the 60 line, so on its own it carries no crash. The crash comes when something else pushes Surge past 60 and Surge then runs out. The item line says so in numbers (L7). Whether a single draught should dip is Sherif's (§4, §5). |
| CT3 | The steady items | COUNCIL CHOICE: the plain items are the Hydration pack and the Ration bar. They fill no Surge, so they carry no boost and no dip. The Hydration pack costs nothing at all. The Ration bar costs something only when it is over-used, on a fourth bar inside 10 minutes. The Electrolyte pack sits between: faster breath for 30 s and a little Surge, with a cramp on a third dose inside 10 minutes. |
| CT4 | Breath, not stamina | COUNCIL CHOICE: players see breath. The game has no stamina bar (`docs/FIRST_HOUR_PLAYTEST.md:126`, "Not a stamina HUD"); sprint spends breath and standing still recovers it (`client/src/living_body.rs:22`). Where §15 says stamina, an item line says breath. No stamina word appears in an item line. Fixing §15's own wording is a later docs card (§3). |
| CT5 | What can lower anything | COUNCIL CHOICE: only the item a player chose, and only for the time on its line. A long session, a tired well, using no item and skipping a meal never lower anything. There is no hunger or thirst meter and this card adds none: §15's "clears thirst" and "clears hunger" say what the item is for, not a bar to keep full. A meter that must be fed would be a chore (his t2899u line), and nothing in the game tracks one. Running out of items stays the tactical part (§15, line 519). |
| CT6 | How long a cost lasts | COUNCIL CHOICE: every dip in §15 ends by itself within 30 s. The nano-medkit's 60 s wait is a wait before the next one, not a dip. Nothing a dip does is saved, and none carries into the next session. |
| CT7 | No claim about real bodies | COUNCIL CHOICE: the game teaches by what happens, not by what it says. The items are invented and the numbers are play. The game never says or implies that any item is good or bad for a real body, makes no health claim, and gives no advice about real eating or drinking. His t2899u line asks for play that helps real life; how far the game may say so is his (§4). |
| CT8 | Equal, and not for sale | COUNCIL CHOICE: the numbers are the same for every player and both factions, and quality changes use time, never damage (§15, line 517); Faction quality also adds 5 Surge fill on drinks and stims. An item cannot be bought with money or match points, which §21 already refuses (lines 643-644). The same kind of item fills less each time inside 10 minutes (tolerance, line 515), so stacking gains no more than that, which is his 2026-10-27 line. |
| CT9 | When | COUNCIL CHOICE: not in the first hour and not before offline PvE combat. Consumables are step 2 of the build order (§20, line 628), after the PvE combat core, and the first hour has no combat key. Offline only. A server sharing anything about items waits behind "Online yes" (§3). |
| CT10 | Where the line shows | COUNCIL CHOICE: on the item's own line in the satchel, once, as plain text. No pop-up, no warning, no confirm step and no new screen. Where it sits in the layout is a later card and his veto. |

### 2.1 Words players see (⚑ marks a new name or string)

⚑ marks a name or string that is new to the game and council-proposed. Each row says what the word means in plain words. That plain-words rule is the councils' extension of t2905u, whose own words are about age, so it is a paraphrase of his rule and not his quote. Surge, Crash, Tolerance, Cramp, Tremor and Tunnel are §15's own design words, so they carry no ⚑, but none is in the game yet, so their six meaning sentences are new player-facing strings too, each a COUNCIL CHOICE.

| # | Word | Meaning shown to players |
|---|---|---|
| T1 | Gives ⚑ | COUNCIL CHOICE: "Gives is what the item does for you." |
| T2 | Costs ⚑ | COUNCIL CHOICE: "Costs is what the item takes back, and for how long. Costs: nothing means it takes nothing back." |
| T3 | Use ⚑ | COUNCIL CHOICE: "Use is how long you spend using the item. If you are hit during that time, the item stops and is still spent." |
| T4 | Surge | COUNCIL CHOICE: "Surge is the boost meter, from 0 to 100. Drinks and stims fill it. While it is above 0 it drains and gives a little health back and a little speed." |
| T5 | Crash | COUNCIL CHOICE: "A crash is a short slow-down that comes when a big boost runs out. It ends by itself." |
| T6 | Tolerance | COUNCIL CHOICE: "Tolerance means the same kind of item fills less each time you use it again within 10 minutes. After 10 minutes without that kind, it fills in full again." |
| T7 | Cramp | COUNCIL CHOICE: "A cramp is a short slow-down from taking electrolyte packs too fast. It ends by itself." |
| T8 | Tremor | COUNCIL CHOICE: "A tremor is a short spell of wider aim after an adrenaline stim. It ends by itself." |
| T9 | Tunnel | COUNCIL CHOICE: "A tunnel is a short spell after a focus stim when the place-name chip hides. Your own mark stays." |

### 2.2 The seven item lines (⚑ new strings; every number is §15's)

Each line is built from one row of `docs/design/COMBAT_AND_PVP.md` §15 (lines 503-509) and uses only that row's numbers. "Costs: nothing" appears only where §15 says extra doses do nothing harmful. The lines show Sound-quality values, which is what §15's table gives (line 517): Rough adds 20% to use time, Fine takes 20% off, and Faction keeps Fine's use time and adds 5 Surge fill on drinks and stims.

| # | Item | Line players would see ⚑ |
|---|---|---|
| L1 | Hydration pack | Hydration pack · Gives: a little breath · Costs: nothing · Use: 1.5 s |
| L2 | Electrolyte pack | Electrolyte pack · Gives: faster breath for 30 s, Surge 10 · Costs: a cramp on a third dose within 10 min, 20% slower for 20 s · Use: 2.0 s |
| L3 | Ration bar | Ration bar · Gives: 20 health over 20 s · Costs: a fourth bar within 10 min, 15% slower for 30 s · Use: 3.0 s |
| L4 | Nano-medkit | Nano-medkit · Gives: 60 health · Costs: a 60 s wait; a second within 3 min gives 30 · Use: 4.0 s |
| L5 | Adrenaline stim | Adrenaline stim · Gives: 15% faster for 8 s, steady hands, Surge 25 · Costs: a tremor, wider aim for 6 s; later doses within 10 min give less and deepen the crash · Use: 1.0 s |
| L6 | Focus stim | Focus stim · Gives: telegraph drawn 0.1 s earlier for 10 s, Surge 15 · Costs: a tunnel, the place-name chip hides for 8 s · Use: 1.0 s |
| L7 | Catalyst Draught | Catalyst Draught · Gives: Surge 40 · Costs: a crash if Surge passes 60 and runs out, 8% slower for 20 s · Use: 1.2 s |

## 3. Parked, and the cards that follow

Suggested internal card names, not player-facing:
- **CONSUMABLE-TRADEOFFS-2**: the §15 wording fixes, docs only and in place. Stamina becomes breath (CT4), the thirst and hunger lines are marked as what an item is for (CT5), and the third-dose and fourth-dose wording is made one rule (§5). `COMBAT_AND_PVP.md` is pinned by line in tests, so each edit keeps its line count. Core CUTs.
- **CONSUMABLE-TRADEOFFS-3**: the item lines in code, read from one table, once the items exist. It needs the consumables and crafting step (§20) first. Runtime and player-facing, so Hands, Clerk and Core vote.
- **CONSUMABLE-TRADEOFFS-4**: only if Sherif wants a lone Catalyst Draught to dip (CT2). That changes §15's numbers, so it is his call and Core votes.
- A server sharing anything about items needs a shared server, so it waits behind **"Online yes"** (`docs/OFFLINE_ECONOMY_COURT.md:20`). Until then it is not built.

## 4. Still Sherif's (not decided here)

Whether this card goes ahead at all. Whether a lone Catalyst Draught should dip (CT2). How far the game may say that a choice helps real life (CT7, his t2899u line). The wording of T1 to T9 and of the seven item lines, and where the line sits. Any public or marketing copy. Money, pricing, stores, Steam and accounts.

## 5. Open (none is invented here)

A lone Catalyst Draught fills Surge to 40 and the crash starts above 60, so a single draught never crashes; the crash comes only when something else pushes Surge past 60 and Surge then runs out. §15 is unclear which dose first triggers the cramp: the Electrolyte row puts it on the third dose, while its tolerance paragraph says the fourth dose applies the side effect once more. §15 says the Hydration pack clears thirst and the Ration bar clears hunger, but the game has no such meter. §15 says stamina where the game says breath. Whether Hydration and Electrolyte really give breath back is a numbers question for the combat card. A native-speaker check of the words. None of the new words is a name, so no trademark question arises.

## 6. Where this meets existing law

Consumables are `docs/design/COMBAT_AND_PVP.md` §15, with Surge at line 513, tolerance at 515 and the satchel rule at 519. They are step 2 of the build order (line 628). §21 refuses pay-to-win and real-brand consumables (lines 643-645). Wells are the only thing the game calls tired, and nothing here lowers anything for a long session (`docs/design/TEND_REST.md` RB2 and RB8). Levels unlock recipes and access, not stats, and every reward must be exploit-proof (`docs/design/LEVELS_CANON.md` R3 and R5). Nothing here lights Title Online.
