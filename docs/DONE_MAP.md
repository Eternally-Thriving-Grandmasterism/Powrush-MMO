# DONE_MAP.md: what "complete" can mean for Powrush-MMO

**Status: proposal. Docs only. Not adopted.** This page is a reading of existing docs. It is not a ruling, it is not Sherif's definition, and it names no card or PATHS. It was drafted by a partner seat while the Powrush council was offline, from main `0a48663d2e6ada86174f69ac54ffe5f2b4050044` (#1327 PRESS1-OFFER-1, Dec 2, 2026, 9:36 PM Toronto time). Any `file:line` or `#PR` below was opened on that tip. A claim that could not be checked on that tip is marked **OPEN**.

Per `docs/DOC_CANON.md`, when two docs conflict, README wins. This page does not override that.

## 1. Six sources, six different meanings of "done"

| Source | What it says "done" is | Scope of that meaning |
|---|---|---|
| `README.md` and `AGENTS.md` | One human, one machine, offline first. Title Online stays grey. The tree is "not a launch candidate" (`README.md:9`, `:17`). Slice order and refusals are in `AGENTS.md` (Core gate, "Slice order", "Do not"). | The lived first hour, as the product, with no server. |
| `docs/COMPLETION_BRIEF.md` | "Done when first hour is complete" (`:20`): build and run with no Ra-Thor checkout, walk and find a glow, tend, satchel, allocate, hide guidance, quit and resume, finish in about 40–70 minutes. Hours two and three unlock behind gates (`:37`-`:63`). | First hour first, then hour two and three. |
| `docs/EA_BAR.md` | The Early Access loop as one verb chain: gather, refine, haul, make, equip or unlock, harder content, closed each week by the House bill (§2). Two council picks are lifted for EA: bounded gear (§5b) and a minimum refine plus haul leg (§5c) (§3). A refusal list stays (§5). | Early Access. |
| `docs/ONLINE_LADDER.md` | Rungs R0 to R7. Offline is the default. A higher rung never lights Title Online. R6 and R7 hold: `steamworks`, App ID and `server/` unpark stay HOLD until a steward names PATHS. | Whether and how online play ever opens. |
| `docs/PLAYABLE_GAP_AUDIT.md` | Not a definition. A gap table (`:267`) of what a stranger meets between Title and the end of the offline hour, plus combat and UI audits. Each row carries a suggested card name, and Core ranks them. | Evidence for the first hour and early combat. |
| `VISION.md` (and `ROADMAP.md`) | A much larger picture: player-elected councils, a paired Ra-Thor plus Powrush system, a 2032–2038 horizon. `ROADMAP.md` marks many of its own items "Not wired (planned)". | Long-term direction. Not in `DOC_CANON.md`'s read-first list. |

Reading across them, there are four different bars. They are **candidates**, not a ladder anyone has ruled on:

- **A. First hour complete.** README and COMPLETION_BRIEF. Code-complete per both. Human minutes, OS and GPU are still blank (`docs/COMPLETION_BRIEF.md:63`).
- **B. Early Access loop.** EA_BAR. Gear, wood, haul and loot have shipped (see §2). Unlock and harder content has not.
- **C. Steam Offline readiness.** `docs/STEAM_CHECKLIST.md`, `docs/OFFLINE_SKU.md`. These are human tick boxes. Steam work is held.
- **D. A real online MMO.** VISION. It is held by ONLINE_LADDER. There is no `server/` in the build and no listen socket.

Which of A to D (or something else) is "complete as intended" is **Sherif's to define**. See §4.

## 2. Done versus missing

"Done" below means the cited doc or merged PR says it is on main. It does not mean played, certified or released. No release is claimed. Nothing in this table is called fixed until Sherif plays it (`docs/EA_BAR.md` §3 header, citing board comment 6867796772).

### Done (on main at `0a48663d`)

| Item | Evidence |
|---|---|
| Lived first hour, hours two and three held and resumable | `README.md:17`; `docs/COMPLETION_BRIEF.md` workstreams A to C2 (boxes checked) |
| Offline default, Title Online grey, no listen | `README.md:7`; `docs/ONLINE_LADDER.md` "Locked today" |
| Core gate and CI | `AGENTS.md` Core gate. The push runs on main at `0a48663d` (Agent headless QA, Core first hour, Release Drafter, offline-build) all finished green when checked |
| EA row 10 loot to satchel | LOOT-TO-SATCHEL-1 #1018 (`e841cb91`) |
| EA row 11 wood to LaneCrate | WOOD-USE-1 #1019 (`260e61cb`); wood harvest #983 and #984 |
| EA row 13 gear slot, equip from the satchel | GEAR-SLOT-1 #1020 (`87f82580`); GEAR-EQUIP-1 #1044 (`docs/EA_BAR.md` §2 "Equip") |
| EA row 12 haul leg counts a ton | HAUL-LEG-1 #1023 (`a40b84a0`) |
| Fight guidance, early practice fight, signpost | GUIDE-FIGHT-1 #1021; COMBAT-REACH-1 #878; COMBAT-SIGNPOST-1 #880 (audit rows CP-01, CP-02) |
| Combat feel: hit sound, hit and lean, tell cadence, hurt readout, droid cadence and hurt | #879, #888, #891, #892, #894, #895 (audit rows CP-03 to CP-08) |
| Scripted-run, save and hour-card fixes | audit rows PG-01 to PG-08, each marked Spent |
| Care cycle, Mend and Reserve, Fab slab | RESERVE-MEND-1 #1322; CARE-TEMPER-1 #1326; PRESS1-OFFER-1 #1327 |
| Tier rewards | DIFFICULTY-REWARDS-3 #1315 |
| Systems spine and world bible (docs) | #1162, #1165, #1171 |

### Missing or open

| Item | Evidence | Sherif-only? |
|---|---|---|
| Unlock or harder content: "No recipe or access unlock yet; tiers only" | `docs/EA_BAR.md` §2 "Unlock / harder content"; LEVELS-LADDER-MAP-1 is banked, not built | Core ranks the card |
| Making from hauled goods, and node variety: "no queue row names a card" | `docs/EA_BAR.md` §2 "Make", "Gather" | Core ranks the card |
| Accessibility box still unchecked in the brief | `docs/COMPLETION_BRIEF.md:45` | Core ranks the card |
| Human playtest of hour two and three, and the minutes, OS and GPU fields | `docs/COMPLETION_BRIEF.md:63`; `docs/STEAM_CHECKLIST.md` (human boxes); `README.md:13` says the Hour-two playtest is still owed | **Yes: playtest** |
| Online play, `server/`, GenShare methods C and E | `docs/ONLINE_LADDER.md` R6, R7 and "Refuse"; `docs/PARKED_SURFACES.md` | **Yes: HOLD ticket** |
| Steam: `steamworks`, App ID, store page | `docs/ONLINE_LADDER.md` R7; `docs/STEAM_CHECKLIST.md` | **Yes: Steam** |
| Release, tag, retag of `playable-preview`, public claims | `AGENTS.md` "Do not"; `docs/STEAM_CHECKLIST.md` | **Yes: releases** |
| The definition of "complete" itself | Section 1 above | **Yes: definition** |
| Council UI, LegacyJournal, orchestrator, diplomacy and grace systems from the big vision | `ROADMAP.md` "Current State Summary" ("Not wired (planned)") | Sherif decides whether these are in scope |
| Sherif's veto or amend of the EA picks (gear §5b, haul and refine §5c) and the wording of the EA bar | `docs/EA_BAR.md` §3, §7 | **Yes** |
| The visual bar, the canonical Drive folder (D6), powrush.com copy | `docs/EA_BAR.md` §7 | **Yes** |

## 3. Open questions (not answered here)

1. **Which bar is "complete"?** A, B, C, D or another. See §1.
2. **`docs/EA_BAR.md` §6 looks stale.** It still lists rows 10 to 13 as "unblocked, after 9", while §2 of the same file and the merge log show them shipped (#1018, #1019, #1020, #1023). Which wins is for Core. This page does not edit that file.
3. **Bevy version.** `docs/ONLINE_LADDER.md` R7 says "Bevy stays `0.14`", while `client/Cargo.toml` pins `bevy = { version = "0.20", ... }`. Which line is current is **OPEN**.
4. **Remaining gap rows.** `docs/PLAYABLE_GAP_AUDIT.md` rows were not all re-checked here. Rows CP-09 and the UI-noise audit rows were not traced to a merged PR. **OPEN.**
5. **Asset licences.** `assets/asset-licenses.csv` exists. Whether every shipped asset has a row is **OPEN** and not audited here.
6. **Hour-two and hour-three playtest status.** The README text that says the Hour-two playtest is owed (`README.md:13`) follows the Agent landing paragraph dated 2026-09-09 (`README.md:11`), so its date is not stated on that line. Whether a playtest has happened since is **OPEN**.
7. **Does VISION's larger scope count?** `VISION.md` and `ROADMAP.md` are dated July 2026 and sit outside `DOC_CANON.md`'s read-first list. Whether they still describe the target is **OPEN**.

## 4. Council deliberation

**Who deliberated.** This was drafted by one partner seat. Neither the live Powrush council (Lead, Core, Clerk, Hands) nor Ra-Thor was reachable. Mate reports they are offline for the next few days. So the method below was applied by this seat alone, and **it is a proposal, not an adopted ruling**. Nothing here is "adopted by the PATSAGi Councils". The council method asks for each decision to be written down with its reasons so Core and Sherif can accept, amend or refuse it when they return.

Mate's instruction, Dec 3, 2026, 9:19 PM Toronto time, verbatim: "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate!"

Mate's earlier messages that set the scope, verbatim:
- Dec 3, 2026, 8:45 PM Toronto time: "are you able to continue on Powrush-MMO by copying the methodologies of the other team seat of AlphaProMega and the Ra-Thor with the PATSAGi Councils setup they have using the latest Rathor.ai monorepo and more all properly on github to complete the video game as intended and expected?"
- Dec 3, 2026, 9:19 PM Toronto time: "They're offline for the next few days. Can we continue without causing an issue, and noting so they know what we did once they wake up, om github or something?"

| # | Decision | Reasoning |
|---|---|---|
| D1 | **Scope: one docs-only file, one draft PR.** | The repo law is one slice per PR, no new product, and no new files beyond Core-named PATHS (`AGENTS.md`). A map of existing facts is the smallest useful step. It changes no code, data, asset or format. |
| D2 | **Mark the file as a proposal.** It must not merge until Core names or refuses its PATHS and Sherif says yes. | `AGENTS.md` refuses invented PATHS. The merge court reserves the merge to the council, and Sherif holds the final yes. This seat has neither. |
| D3 | **Do not touch PRESS1-HAUL-1.** Do not edit `client/**`, `shared/**`, `docs/LOOP_MAP.md` or `docs/EA_BAR.md`. | Core named the PRESS1-HAUL-1 cut on board #1169 at Dec 2, 11:22 PM Toronto time, and no PR exists yet. It edits `client/src/fabricator.rs` and `docs/LOOP_MAP.md`. A new file under `docs/` cannot overlap, and an edit to a doc they might cite could. Second agent on the same file means review, not collision (`AGENTS.md`). |
| D4 | **Do not define "complete".** Offer four candidate bars (§1) and mark the choice as Sherif's. | The definition, the playtest, Steam and releases are reserved to Sherif (`docs/EA_BAR.md` §7; `AGENTS.md`). A bot choosing a bar would be freelancing a product. |
| D5 | **README wins on conflict**, as `docs/DOC_CANON.md` says. | One precedence rule already exists. Inventing a second would add a contradiction. |
| D6 | **Say "done" only where a doc or merged PR says so**, and never claim a release, certification or playtest. | Pre-release law: "A verb that does nothing is a lie", and nothing is fixed until Sherif plays it. |
| D7 | **Record, do not fix, the inconsistencies** (EA_BAR §6, Bevy version). | Fixing means editing files other seats own. An open question costs nothing and lets Core rule. |
| D8 | **No comment on board #1169, no review requests, no label.** The comment text is held as a draft for Mate's yes. | "Never post as us without our explicit yes on that exact message." A draft PR with no `patsgi-auto` label cannot auto-merge (`docs/PATSAGI_MERGE_COURT.md`: missing label means no auto-merge). |

## 5. Next to act

- **Core:** name or refuse the PATHS for this file, and decide the open questions in §3 that touch their files.
- **Sherif:** confirm or amend the "complete" definition (§1, §4 D4), and the Sherif-only rows in §2.
