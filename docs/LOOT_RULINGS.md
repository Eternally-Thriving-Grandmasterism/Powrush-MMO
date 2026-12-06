# LOOT_RULINGS.md — Sherif's loot rulings of 2026-12-05

**Stamp:** Docs only. Design tick, not a Cargo bump. Title Online stays grey.

**Contact:** info@Rathor.ai

Code cites re-read against main at a61d012a.

Sherif's loot rulings of 2026-12-05 and the laws they change. Where this file and an older doc differ, this file wins for loot.

---

## 1. Rulings, verbatim

- 2026-12-05, 3:08 PM ET: "1b 2b 3a 4c with trade enabled for party to share loot if something is messed up or change their minds later."
- 2026-12-05, 3:15 PM ET: "5c 6b"
- 2026-12-05, 5:26 PM ET (direction): "Let's have loot tables and systems like World of Warcraft:TBC × Conquer Online:Classic"
- 2026-12-05, 6:12 PM ET: "1a 2b×c 3all options combined thoughtfully 4a 5all options where they belong wisely"
- 2026-12-05, 6:17 PM ET: "1c 2max"

Quotes are Sherif's words. Nothing inside a quote is paraphrased.

## 2. What each answer means

The explanatory column is a council reading; Sherif may veto.

### Q1–Q6

Answered at 3:08 PM ET (Q1–Q4) and 3:15 PM ET (Q5–Q6).

| Id | Answer | Council reading; Sherif may veto |
|---|---|---|
| Q1 | b | Soft Leads: drop odds lean toward a find's home, learned through play. Nothing is guaranteed. No table, no timers, no menu. `ROLE_SKEW` (`client/src/loot_drops.rs:10`) is the one lever, and the lean follows the role the player's own play used most in the win (COUNCIL CHOICE, §9 E1). |
| Q2 | b | A find is shown with a glow plus a standing-height pillar. |
| Q3 | a | The four standings are Worn, Kept, Proven and Storied (`shared/temper.rs:205-210`). |
| Q4 | c | One shared roll, plus party-only trade. Online. The player words are Need · Want · Pass (COUNCIL CHOICE, §9 R7). The roll has a confirmation window (Sherif's word, §9, t2892u); its length is PARTY-ROLL-1's. |
| Q5 | c | Civic finds come from civic acts. Combat finds come from fights. |
| Q6 | b | One rarest chase per region, by first clear, plus a very rare top drop. Earned. Never sold. The chase item is bound to its earner and is called Firstlamp in Heartwood (COUNCIL CHOICE, §9 R1, R8). The top drop is party-tradable under §4 (COUNCIL CHOICE, §9 R2): the option picked said it is never traded, and Q4 c allows party trade. |

### F1–F5

Answered at 6:12 PM ET, after the 5:26 PM ET direction.

| Id | Answer | Council reading; Sherif may veto |
|---|---|---|
| F1 | a | No published tables. |
| F2 | b×c | The Online top drop and one deeper tier of Places need a group (group attunement). The offline game stays complete. The deeper tier is the Depths beyond the landing; a group is at least 2 players who each took part (COUNCIL CHOICE, §9 E3). |
| F3 | all options combined thoughtfully | Earned Temper and Lumen seats, plus a rare +1 head-start that is never above Kept (COUNCIL CHOICE), plus composition by remnants once a Place's whole family is owned. Player words: a remnant is a Spare; two Spares Temper a find one step (COUNCIL CHOICE, §9 R9). |
| F4 | a | No currency. Pity does the job. |
| F5 | all options where they belong wisely | Ground rules by zone. Never money. |

### G1–G2

Answered at 6:17 PM ET.

| Id | Answer | Council reading; Sherif may veto |
|---|---|---|
| G1 | c | +1-marked finds and remnants are party-tradable. A Spare has one hand-off, and a player receives at most 2 Spares per find (COUNCIL CHOICE, §9 R4, R5). |
| G2 | max | Composition goes up to Storied. The temper ceiling is `TEMPER_MAX` (`shared/temper.rs:12`). A saved Temper offset is capped at `TEMPER_MAX` too (COUNCIL CHOICE, LOOT-FIND-TEMPER-1); the council reads "max" as the composition ceiling. |

## 3. Laws and refusals changed or clarified

"Solitude is complete" now holds for the offline game. The refused list in `docs/JOY_WITHOUT_MALL.md:22` stands. The vendor law stands, and remnants become Temper only, never a find.

LC1–LC14 are the law changes, with repo cites. LC15 is the internal decision log, outside the repo.

| Id | Law or line | Was | Now |
|---|---|---|---|
| LC1 | "Solitude is complete." (`docs/JOY_WITHOUT_MALL.md:46`) | Groups are never a necessity. | **Superseded in part:** the Online top drop and the Online deeper tier need a group. The offline game stays complete. |
| LC2 | The refused list, "perfect-or-trash trading" (`docs/JOY_WITHOUT_MALL.md:22`) | The refusal stands. | **Tension (G1 c):** +1-marked finds are now party-tradable. With the +1 capped at Kept (COUNCIL CHOICE), it adds no power, so two copies differ only in progress. The refusal is kept and the gambling and real-money-trading review checks it (§7 T4). The mark is shown as "Head start +1" (COUNCIL CHOICE, §9 R6, R11). |
| LC3 | "Named finds: at most 6" (`docs/JOY_WITHOUT_MALL.md:28`) | At most 6. | At most 6 **per Place family** (COUNCIL CHOICE; Place families come with LOOT-FAMILY-1, and the code has 6 finds in all today). |
| LC4 | The vendor law, "nothing converts into a find" (`docs/JOY_WITHOUT_MALL.md:29`; `shared/temper.rs:251-253`) | Stands. | **Added:** remnants become Temper only, never a find, never sold. Party-tradable per G1 c, under party trade (§4, parked). |
| LC5 | "a record with no stats" (`client/src/loot_drops.rs:62`) | Names only. | Plus a per-find **Temper offset** (built: LOOT-FIND-TEMPER-1, #1363) and **remnant count** (not built; keyed per find, COUNCIL CHOICE, §9 R9) (save shape; forward-compatible). |
| LC6 | LOOT-NOREPEAT-1, merged (#1356): with every find owned, the roll yields none (`client/src/loot_drops.rs:37`) | None. | A complete family yields a remnant (LOOT-COMPOSE-1). That card changes the no-repeat tests on purpose (`nr1` :458, `nr3` :490) and renames the stale wire test (:237). |
| LC7 | Finds are consts (`shared/temper.rs:241-248`); the strike bonus reads the find's standing (`client/src/combat_core.rs:371-377`) | Static. | The strike bonus reads the saved offset (LOOT-FIND-TEMPER-1, built, #1363). Capping a saved offset at `TEMPER_MAX` is a COUNCIL CHOICE, not his word. |
| LC8 | "No paid randomness." (`docs/POWRUSH_LOOP_NOTES.md:104`) | Stands. | **Restated for +1 and composition:** never sold, boosted or bought. |
| LC9 | "Trophy ≠ strongest." (`docs/JOY_WITHOUT_MALL.md:14`; `docs/POWRUSH_LOOP_NOTES.md:91`) | Stands. | The +1 **cap Kept** (COUNCIL CHOICE). Composition **cap Storied** (G2 max): every find can reach the top, so the rarest find is not the uniquely strongest, and the law holds. See §7 T1. |
| LC10 | "Failure never deletes the item" (`shared/temper.rs:95`) | Stands. | Composition has no failure; it consumes remnants only. |
| LC11 | Honest numbers (council restatement; no single repo line) | — | The +1 chance is shown honestly; no near-miss or "lucky" effect (COUNCIL CHOICE). |
| LC12 | `docs/design/COMBAT_AND_PVP.md:244-265` and `:83-92` | Carried goods only; zone tags. | Zone rules b and c (§5) need an amendment and the PvP review. |
| LC13 | The shared roll auto-passes a member who already owns the find (COUNCIL CHOICE, a reading of Q4 c) | Auto-pass. | Remnants are **personal** and outside the shared roll (COUNCIL CHOICE). |
| LC14 | The chase item's party trade (Q7) | Chase bound. | G1 c: +1-marked finds and remnants are **party-tradable**, not bound. The chase item itself is bound (COUNCIL CHOICE, §9 R1). |
| LC15 | Internal decision log, outside the repo. | — | — |

## 4. Party trade (Online, parked)

Party trade is Online only. It is not built until Online is opened and the gambling and real-money-trading review is done.

Scope for finds won in a party roll, with each number marked COUNCIL CHOICE:

- Inside the roll party only.
- Not between characters on one account. COUNCIL CHOICE.
- Item for item. No currency.
- Two-party confirm, logged. COUNCIL CHOICE.
- 7 real days. COUNCIL CHOICE.
- At most 2 transfers, then bound. COUNCIL CHOICE.
- Lineage travels with the item.
- Never a market.

+1-marked finds won in a party roll fall under this scope (G1 c, 6:17 PM ET). Remnants are party-tradable by G1 c, but they are personal rolls with no roll party, so the numbers above do not cover them; their scope is a COUNCIL CHOICE in §9 (R4, R5). The very rare top drop falls under this scope (COUNCIL CHOICE, §9 R2).

## 5. Ground rules by zone

Never money. Never a find the shared roll covers, inside a party.

| Id | Where | Council reading; Sherif may veto |
|---|---|---|
| a | Normal areas (offline and online) | No money. A find belongs to its earner or its eligible party (the shared roll window). Materials are first in reach within the same party. |
| b | PvP-tagged wilds (`docs/design/COMBAT_AND_PVP.md:83-92` tags) | Materials first come, first served. **Finds never.** Online, plus the PvP review. |
| c | A few marked contested spots | Online, plus the PvP review. Never money. |

`docs/design/COMBAT_AND_PVP.md:244-265` needs an amendment for b and c, after the PvP review, in a later card.

## 6. Review scope

These six are in review. Not a legal opinion.

| In review |
|---|
| +1 head-start |
| composition |
| party trade |
| group-only top drop |
| contested spots |
| deeper tier |

## 7. OPEN — not decided, never filled in

Each line is the question only. No answer is written here. The council's answers under t2890u are in §9; Sherif may veto.

- T1. The chase item and the top drop no longer have a power edge, since composition can raise any find to Storied.
- T2. Remnant trade has no defined scope (which party, how long, how many times).
- T3. Tradable remnants sit close to "no currency"; a party could funnel them to one player.
- T4. +1-marked finds are tradable; two copies of one find can differ by a step.
- Q7. Can the rarest chase item be traded inside a party?
- Top drop. Can the very rare top drop be traded inside a party? (The option picked for Q6 said it is never traded; Q4 c allows party trade. Never sold stands either way.)
- The chase item's name (Sherif's).
- The player-facing words for need, greed and pass (Sherif's).
- The words for a remnant, for composing, and for the "family complete" line (Sherif's).
- Lore gaps: combat-role finds; Place family names and finds; region list and what a first clear is; which Places form the deeper tier; group size; how a +1 mark is shown; which spots are contested; a boss-tier foe; the Unbroken cosmetic pool; names for what sits in a Lumen seat.

## 8. Status of the cards

Names only.

- LOOT-NOREPEAT-1 (#1356), LOOT-PITY-1 (#1360), LOOT-GLOW-1 (#1362) and LOOT-FIND-TEMPER-1 (#1363) merged. The order below is the t2890u council order (COUNCIL CHOICE).
- Then LOOT-LEAD-1, LOOT-FAMILY-1, FIND-CIVIC-1, LOOT-PLUS1-1, LOOT-COMPOSE-1, REGION-CHASE-1 (offline Heartwood only).
- Parked with Online: PARTY-ROLL-1, PARTY-TRADE-1, TOP-DROP-1, ZONE-LOOT-RULES-1, PLACE-ENTRY-1 (was PLACE-GATE-1).

## 9. Council choices under t2890u

Sherif, 2026-12-06, 9:31 AM ET (t2890u): "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:"

Under that delegation the councils answered every §7 line. Each answer below is a COUNCIL CHOICE, not Sherif's word, and he may veto any of them. §1 holds only his words.

### Sherif's own word on the roll

- t2892u: "Regarding rolling 4. have a confirmation window" This is Sherif's word, not a council choice. The shared roll (Q4 c) has a confirmation window before a roll choice locks. Its length is set in PARTY-ROLL-1.

### Answers to §7

| Id | Question (§7) | COUNCIL CHOICE under t2890u; Sherif may veto |
|---|---|---|
| R1 | Q7 | COUNCIL CHOICE: the chase item is bound to its earner. Each eligible member earns their own on their own first clear. |
| R2 | Top drop | COUNCIL CHOICE: party-tradable inside its roll party under §4. Never sold. |
| R3 | T1 | COUNCIL CHOICE: accepted. The chase item and top drop have no power edge; their edge is the Lineage line and the yearbook. Four standings, ceiling Storied. |
| R4 | T2 | COUNCIL CHOICE: a Spare trades between members of the party you are in, as a gift or a swap, both confirm, logged, never a market. A received Spare is bound (one hand-off). |
| R5 | T3 | COUNCIL CHOICE: a player receives at most 2 Spares per find, ever (one Temper step). A Spare belongs to one find, so it is not a currency. |
| R6 | T4 | COUNCIL CHOICE: +1-marked finds trade under §4; the trade window shows "Head start +1". |
| R7 | Need, greed and pass words | COUNCIL CHOICE: Need · Want · Pass. Need beats Want; a tie shows an honest roll to the party. |
| R8 | Chase item name; region; first clear | COUNCIL CHOICE: a region is a Place. A first clear is the first time that player defeats the Place's area predator. Offline that is Heartwood, and its chase item is Firstlamp. A later Place's chase item is "First" plus that Place's own feature, named at its card. |
| R9 | Remnant, composing and "family complete" words | COUNCIL CHOICE: a remnant is a Spare. Two Spares Temper a find one step, up to `TEMPER_MAX`. First-time line: "{find} · a spare. Two spares temper it one step." Yearbook line, only once complete: "{Place} finds · complete". The remnant count is keyed per find, with a second count of Spares received. |
| R10 | Combat-role finds; Place family names and finds | COUNCIL CHOICE: names read `{Place word} {what it does} {tool}`. Roles: guard, cleave, reach, chord, scout, plus the existing tend, mend, weave, record, carry, climate; a role is a lean, not a class lock. The Yard family stays the six finds in `shared/temper.rs`. Heartwood: Heart-Lit Chord Reed, Lip-Worn Scout Cloak, Charter-Kept Guard Shield, Tooth-Edged Cleave Hatchet, Threshold-Keen Reach Bow. The Spiral slot stays unnamed until its own card. The Depths has no family yet. |
| R11 | How a +1 mark is shown | COUNCIL CHOICE: "Head start +1" in the find's Lineage line. No glow, sound or flash; the pillar reads the real standing. |
| E1 | LOOT-LEAD-1 lever | COUNCIL CHOICE: `ROLE_SKEW` is the one lever. The lean follows the role the player's own play used most in the win. Nothing shown, nothing guaranteed. |
| E2 | Civic find sources | COUNCIL CHOICE: Yard finds come from civic acts: tending a stressed well, mending a neighbour's, carrying a first take fairly. |
| E3 | Deeper tier; group size | COUNCIL CHOICE: the deeper tier is the Depths beyond the landing. A group is at least 2 players who each took part. |
| E4 | Contested spots | COUNCIL CHOICE: the Threshold shelf only, after the PvP review. |
| E5 | A boss-tier foe | COUNCIL CHOICE: none. The top drop comes from the Place's area predator at the top tier, in a group. |
| E6 | The Unbroken cosmetic pool | COUNCIL CHOICE: earned look-only marks in the yearbook and the Lineage line, never on the field. Never sold. |
| E7 | What sits in a Lumen seat | COUNCIL CHOICE: a Ward (Shell, Dawn, Reserve, Current, Book), as in the Temper canon. |

Still Sherif's, and not answered here: anything about money, prices, stores or accounts; the gambling and real-money-trading review; the PvP review; and Online itself.
