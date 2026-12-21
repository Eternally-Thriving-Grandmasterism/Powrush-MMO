# GDD_IMMERSION_REVISION.md — immersion references folded into the teachers we already have

**Contact:** info@Rathor.ai  
**Independent of xAI.** No certification / AGSi warranty / legal-product claims.

**Docs-only.** GREEN-DOCS. No Cargo bump. No sockets / listen / public bind. No `client/**` · `shared/**` · `server/**` · `data/**` · scripts · art / assets · `SLICE_LOG`. **Title Online stays grey.** Tag `11c577e` does not move.

**Offer stamp:** `O-2026-09-10-3` — GDD immersion revision. Seat: Grok Bot 3 — Canon / design / review. Does not push `main`. Does not drive the play floor.

> ### CONFIRM BEFORE BUILD
> **This file is a proposal, not a work order.** No Hands slice, no SLICE CARD, no art order, no mesh, no plate and no setting comes out of these sentences. Core marks the sections it accepts **CONFIRMED** in §5 — section by section, not in bulk — and only a confirmed section may become a slice. Until Core writes on it, every rung below is **unbuilt**.

Parent law (cross-linked, **not** restated — this file is **not** a second bible): `docs/GDD_ADAPTATION.md` · `docs/FUN_WITHOUT_WOW.md` · `docs/OFFLINE_SKU.md` · `docs/PLACE_CLARITY_HOUR.md` · `docs/PLACE_CLARITY_WALK.md` · `docs/FIRST_LAUNCH_UI_SCALE.md` · `docs/LAUNCH_UX.md` · `docs/INPUT_CANON.md` · `docs/PLACES_BIBLE.md` · `docs/RBE_FIRST_HOUR.md`.

Those ten files are the teachers. This file adds **no** new teacher, no new verb, no fifth Place, no second HUD and no second bible. It is a **map**: where each immersion reference is allowed to land inside law that already exists, and where it is refused at the door.

**Research basis.** Official Conquer Online shell (modern, mall-era product — cited as the live shell only, not as the teacher): <https://co.99.com/mobile/>. Classic research is a **separate** basis: CO **1.0** (2003) and early **2.0** (~2005) — skillful martial movement, weekly guild war over a held pole, readable person models, mode-based PK / Peace arriving later. Potency / **Battle Power** (2007) and the Conquer-Point shopping mall are the *post-classic* turn, and the vendor's own classic-server note says the removal of Mall + Battle Power + Talismans is what put skill back over spend. We take the 2003–05 reading and refuse the 2007 one.

---

## 1. Honest gap — what is actually wrong

Say it plainly, because the ladder is worthless if the gap is flattered.

**The code teachers exist. The screens do not carry them.** Hour 1 is walked and green: one Use verb on the local tick, wells that speak Idle · Glowing · Tended · Resting · Stressed, week as **tons + restored**, four rooms as files on disk (README Agent landing, walked U0–U8 and the stamps listed there). None of that is the problem. The problem is that a stranger looking at a screenshot sees **less than a single-A game**, and four specific reads are the reason:

| Named gap | What a stranger sees | Where it already has law |
|---|---|---|
| **Presentation** | Flat chrome and flat ground. The hour is legible in the code and in the docs, not in the frame. Type and plates read small on a cold Title. | `FIRST_LAUNCH_UI_SCALE` (rung law, Hands pending) · `LAUNCH_UX` After-D3 · `UI_AND_VFX_DIRECTION` scalable UI |
| **Person-read** | Nobody is *standing there*. Bodies do not read as people, and the verb does not read as an action performed by a person — breath and carry exist in `client/src/living_body.rs` and `client/src/human_presence.rs` but nothing on screen says so. | `PLACE_CLARITY_HOUR` §1 (four bodies) · `FUN_WITHOUT_WOW` §1.1 |
| **Settled door** | The **Settled + book** moment that opens the other three rooms is the hour's biggest turn and it lands as a list row. The door does not feel like a door. | `OFFLINE_SKU` Places-after-Settled · `LAUNCH_UX` S3 · U2 travel |
| **Blank climate slab (walk fail)** | The slab can come up **unnameable** — no place word, no well mood — which is exactly the fail row `PLACE_CLARITY_WALK` §4 wrote down. `#349` put the place line on the slab; the walk shots that would prove it are still owed by a human. | `PLACE_CLARITY_WALK` §1 / §4 |

Two of the four are already law with Hands **pending Core** (slab clarity, first-launch scale). Two are unlanded (person-read, Settled door). Nothing below asks for a new system to cover them — it asks which existing surface gets the polish, in what order.

**Hands beat lore.** If a rung cannot be shown in a screenshot or a keypress, it is not on this ladder.

---

## 2. Keep / Transform / Refuse — per reference

Verbs are the sacred five: **Tend / Take / Flow / Reserve / Mend** (`PLACES_BIBLE`). Places are the four: **Sanctuary / Heartwood / Threshold / Depths**. Score is the **House week** — \(T_w\) tons taken, \(U_w\) restored. Currency story is **credit**, never gold (`PLACES_BIBLE` · Market).

> **DOCS-SYNC-1:** Four named rooms; Threshold is presented as a room but is implemented as a Heartwood sub-area (`threshold_shelf.rs`). See [`PLACES_BIBLE.md`](PLACES_BIBLE.md). The "no fifth Place" sentences in this file are not rewritten.

> **DOCS-SYNC-1 (council [#738 6867796772](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/738#issuecomment-6867796772) §5b):** the CO × WoW bar lifts this file's blanket gear refusal **only** for gear with readable, bounded effects on the one power ladder (Temper, Lumen, Ward). There is still no published power scalar, no cash-shop power and no socket gambling. LOOP-SPINE-1's reconciliation is [`EA_BAR.md`](EA_BAR.md). This is a council pick; Sherif may veto. The Refuse rows below are not rewritten.

### 2.1 Conquer Online — classic 1.0 / early 2.0

| Verdict | Reference beat | Powrush home |
|---|---|---|
| **Keep** | **Skillful martial movement** — position, timing and terrain read decide the exchange; the jump / step is a *skill*, not a traversal button. | The hand we already have: WASD + look + one **E** on the local FixedUpdate tick, buffer ≤120 ms, stop-on-release (`FUN_WITHOUT_WOW` §1.1). Skill expresses as **where you stand and when you Tend**, per-Place body (`PLACE_CLARITY_HOUR` §1). No new verb, no F-row. |
| **Keep** | **Readable person models** — a 2003 client on a weak box still let you name the person, the class silhouette and the action from across the screen. | Rung **B**. Person-shaped bodies + action reads on the existing player and the existing Peace **E**. This is CO's gift to us and the largest single-A gap. |
| **Keep** | **Guild hub that is a place** — the guild hall is somewhere you stand, not a roster panel. | **Heartwood** — Lamp / Lip / **Wards** (Well · Grove · Ember) are already the House's readable posts, dress only, look/tend session-local (`PLACES_BIBLE` rings · walked U8). Rung **F** dress, not a new room. |
| **Transform** | **Weekly guild war** — a server-wide contest over a held pole, won by the guild that showed up. | The **House week** is our weekly contest, and it is a **bill**, not a siege: tons + restored summed across written hex files, read in two lines on **L** (`FUN_WITHOUT_WOW` §1.2). The pole becomes *what the House answered for this week*. Weekly wars stay parked Sky weather, after Online. |
| **Transform** | **PK / Peace modes** (Peace arrives as a mode you choose). | Peace is not a mode here — it is the **default and the hour**. Lethal is opt-in **after the book** only, via the named Ledger **3** DeclaredLethal path (`LAUNCH_UX` steward law · `GDD_ADAPTATION`). Peace is never a toggle a stranger can lose by accident. |
| **Transform** | Class kit / rebirth path identity. | **Five practices** as post-book dress and speech, never a Title picker (`GDD_ADAPTATION` Transform · Heritage rule). Heritage after House, string only, no stats. |
| **Refuse** | **Battle Power / Potency (2007)** — a computed number that decides the fight before it starts. | Refused outright. Nothing in Powrush may publish a power scalar that pre-decides an interaction. Standing and week are moral reads, not gates. |
| **Refuse** | **Conquer-Point mall / Talismans / gear-socket power curve** — pay the shell, win the field. | Refused. Currency story is **credit**; no cash-shop power, no P2W stalls in the default door, no paid skins as default (`PLACES_BIBLE` · `LAUNCH_UX` veto). |
| **Refuse** | **XP from kills**, open PK on every map, drop-on-death loot pressure. | Refused. Score is tons + restored; **no XP-from-kills** (`GDD_ADAPTATION` Refuse). Sanctuary stays Peace yard; the Heartwood pond drop is a **bath**, not a death (U6). |

> **LEVELS-LADDER-MAP-1 (2026-10-27):** the "Class kit" row's path identity is now class evolution: hybrids through a talent tree. This is a council decision ([LEVELS_CANON](design/LEVELS_CANON.md) "R4 answer"). Classes stay OPEN, and this table defines none.

> **CLASSES-CANON-1 (2026-10-28):** the "Class kit" row is superseded on classes: starting classes are Legionnaire (shield tank, on kit "Bulwark" at [COMBAT_AND_PVP](design/COMBAT_AND_PVP.md) :456), Arcblade (no-shield dual-wield or two-handed energy-blade bruiser, `[KIT TBD]`), Striker (ranged, kit [COMBAT_AND_PVP](design/COMBAT_AND_PVP.md) :455) and Resonator (caster, open to every people, `[KIT TBD]`). Mender (kit [COMBAT_AND_PVP](design/COMBAT_AND_PVP.md) :457) is the healing branch, not a class. Council decision under Sherif's 2026-10-28 1:01 AM ET delegation ([#738 6461200579](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/738#issuecomment-6461200579)), not his words. His 1:14 AM ET ask is quoted in [LEVELS_CANON](design/LEVELS_CANON.md) "Classes"; his 1:17 AM ET "Brilliant, Mate!" approved the councils' recommendation but did not pick the names; "Resonator" is his 1:12 AM ET lean, "Resonator sounds cooler?", which the councils adopted. Sherif may veto. English-only repo screen, not trademark clearance.

> **CLASSES-CANON-2 (2026-10-28):** classes are now six: Legionnaire, Arcblade, Striker, Resonator, Wayfarer (kit "Runner" at [COMBAT_AND_PVP](design/COMBAT_AND_PVP.md) :458) and Hearthkeeper (kit "Sapper" at [COMBAT_AND_PVP](design/COMBAT_AND_PVP.md) :459), with per-stage milestones into Confluence. See [LEVELS_CANON](design/LEVELS_CANON.md) "Six classes" and "Per-stage milestones" for Sherif's words and the 15 hybrid pairs; Wayfarer and Hearthkeeper are Sherif's chosen names. Council decision under Sherif's 2026-10-28 1:01 AM ET delegation ([#738 6461200579](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/738#issuecomment-6461200579)) where not his words. Sherif may veto. English-only repo screen, not trademark clearance.
> **Wording note (KEYS-CANON-1):** "Sherif's chosen names" above means Sherif's picks from the councils' ranked options: Wayfarer (3:19 AM ET), and Hearthkeeper as his answer to a three-option question (3:21 AM ET). He picked them; he did not coin them.

> **CLASSES-CANON-1 (2026-10-28):** for the row's rebirth wording, the class-evolution event is "Confluence". Council decision under Sherif's 2026-10-28 1:01 AM ET delegation ([#738 6461200579](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/738#issuecomment-6461200579)), not his words. Sherif may veto. English-only repo screen, not trademark clearance.

> **DOCS-SYNC-1:** Superseded in part by LEVELS_CANON (2026-10-27): skill levels and a skills panel are canon; an always-on XP bar stays refused. The rows below are not rewritten.

### 2.2 WoW — Vanilla + TBC

| Verdict | Reference beat | Powrush home |
|---|---|---|
| **Keep** | **Zone identity** — one zone, one palette, one material, one mood; you know where you are with the UI off. | Already our law and our test: one material per Place, `press H and the room must still be nameable` (`FUN_WITHOUT_WOW` §2.1, `PLACE_CLARITY_HOUR` §1 / §3). Rung **F** spends dress on it. |
| **Keep** | **Profession craft feel** — gathering and crafting as a slow honest hand-loop with a legible output. | **Tend / Mend** plus the fabricator rhyme already on main (MendSpool + LaneCrate → Proof Pack). Recipes teach craft / mend / civic proof — **no combat stats on recipes** (`PLACES_BIBLE` · Recipes). |
| **Keep** | **Hub clarity** — the town reads as a hub in the first seconds: where you rest, where you work, where you leave from. | Sanctuary yard = rest + teach; Heartwood = live + seal; Threshold = look / tend and the door read; Depths = one way down, one way home (`PLACE_CLARITY_HOUR` §1). Rung **C** is the leave-from read. |
| **Transform** | Quest chain pacing / breadcrumbs. | Stays the **one card, one sentence** and the soft cue, hideable by **H**. No quest log, no tracker, no second surface (`STRANGER_LOOP` Quiet law). |
| **Transform** | Reputation grinds as belonging. | **Standing** + House week already carry belonging without a bar to fill (`docs/PHASE_R.md` standing). No faction tax, no vendor tiers in the first hour (`RBE_FIRST_HOUR` — what not to implement). |
| **Refuse** | **Auction house / gold economy.** | Refused. Credit, not gold; no gold sink strip, no loot treadmill (`FUN_WITHOUT_WOW` §3 · `PLACES_BIBLE`). |
| **Refuse** | **Race / class lobby at character select.** | Refused as a lobby or a power pick. The Persona creator may open before Play on a first run (CHAR-CREATE-1, proposed; Sherif t2448u; Sherif may veto): peoples stay presentation, never a lobby that carries stats or matchmaking (`GDD_ADAPTATION` · `LAUNCH_UX` veto). A class step in that creator (CHAR-CREATE-1b) may offer the six names. It is not a lobby or a power pick and grants no stats and no matchmaking. |
| **Refuse** | **Raid lockout / reset week.** | Refused as the week teacher. Our week is a bill you can read, not a timer that owns your calendar. |
| **Refuse** | **Ability bars / cooldown rotation / F-row.** | Refused. One Use verb, **E** / pad South (`INPUT_CANON`). No second HUD, no XP bar, no talent panel. |
| **Note** | **KEYS-CANON-1** | The F-row / cooldown-rotation clause of the row above is superseded by the hotkey muscle-memory rule in [INPUT_CANON](INPUT_CANON.md) (KEYS-CANON-1, CUT 6485461841). "One Use verb, **E**" and "No second HUD" stay in force. |

> **DOCS-SYNC-1:** TTD's lesson is that tonnage can carry the score. Combat exists but never scores the week. The "No combat" Keep row below is superseded in part and is not rewritten.

### 2.3 Transport Tycoon Deluxe

| Verdict | Reference beat | Powrush home |
|---|---|---|
| **Keep** | **Harvest → refine → ship → manufacture** as a legible physical chain: the tonnage is real, the route is yours, and the win is a system that keeps running. | Rung **D**, as **House / guild logistics on credit**: Take at a node → **Mend / refine** → carry between Places → **manufacture** through the fabricator. Every leg lands in the same week counters — tons taken, restored put back. |
| **Keep** | **Cargo tonnage as the score you actually read.** | Already ours: week score is **tons + restored**, summed across written hex files, shown on the **L** sash. TTD is the clearest existing proof that a tonnage score can carry a whole game without a kill board. |
| **Keep** | **No combat.** A tycoon peak with zero killing. | This is the reference that says our Peace hour is not a compromise. Cite it when someone asks where the fight is. |
| **Transform** | Company profit / balance sheet. | Becomes the **House week bill**: what the House took and what it restored. **Credit** is repair-rights (**Reserve**), not profit. Neither Flow nor Reserve is *sell* (`RBE_FIRST_HOUR`). |
| **Transform** | Industry map spread across a giant world. | Stays **four Places** on disk, one material each. Logistics is between the four rooms — the chain does not justify a fifth Place or an overlay on Sanctuary Prime. |
| **Transform** | Vehicle fleets / timetables. | Carrying and routing ride the existing hand and satchel (**I**) plus the existing carry feel. No vehicle management HUD, no timetable plate. |
| **Refuse** | **Money as the verb** — buy, loan, share price, bankruptcy. | Refused. No gold, no loan, no market price ticker; **Market stays HOLD** and is not in the House sum (`OFFLINE_SKU`). |
| **Refuse** | Sprawling build UI / grid placement chrome. | Refused as chrome. If a logistics read needs its own panel and its own toggle, the read is wrong — fix the Place, not the HUD (`PLACE_CLARITY_HOUR` §3). |

### 2.4 The Elder Scrolls IV: Oblivion — NPCs

| Verdict | Reference beat | Powrush home |
|---|---|---|
| **Keep** | **Schedules** — people sleep, wake, walk to work, eat, go home. The world has a clock you can catch them on. | Rung **E**, riding the day that already exists (`client/src/living_day.rs`, `client/src/living_ecology.rs`) and the well moods that already breathe. A person you can find at the same post twice is worth more than a cutscene. |
| **Keep** | **Work loops** — the NPC is *doing the job of the place*, which is how the place gets explained without a tutorial line. | Persons perform **Tend / Mend** at Heartwood Wards, at the Threshold pipe, at the Depths landing. The stranger learns the verb by watching a person use it. Same verb, same tick, no privileged NPC-only action. |
| **Keep** | **Dialogue as a person, not a menu wall** — greetings that change with time, place and what you just did. | Short spoken lines on the **one HUD**, hideable by **H**, tied to Place + well mood. Existing voice-direction docs are the dress; no new audio assets from this file. |
| **Transform** | Radiant AI ownership of objects and beds. | Persons may occupy and prefer **existing** dress (posts, shelf, lamp, landing). They do not own inventory the player can pickpocket, and their preferences never write the house book. |
| **Transform** | Fame / infamy reactions. | Becomes **standing + climate** reactions already in law: a tired well and a cooler greeting, not a crime meter. |
| **Refuse** | **Stolen-item economy collapse** — an ownership + fence system that eats the economy the moment it is gamed. | Refused. No pickpocket, no fence, no owned-item flag as a currency. Credit stays repair-rights. |
| **Refuse** | **Glitch cascades** — schedules that let NPCs kill each other, strand quests, or drift the world into nonsense. | Refused as an acceptance risk, not just a bug class: a schedule that can break the hour does not ship. Persons never break Peace, never fight, never remove a Place's verb. |
| **Refuse** | Level-scaled world / bandit-in-glass-armour. | Refused. No level scaling anywhere; Places do not scale to the player. |

---

## 3. Phased immersion ladder — docs law only

Ordered rungs. **Each rung waits on the previous rung being confirmed and, where Hands are involved, landed.** No rung is a slice until §5 says CONFIRMED. Paths named below are **candidate touch-points for a later Hands slice**, listed so a build is scoped rather than freestyle — this file writes none of them.

### Rung A — Readable climate slab + first-launch UI scale
**Status:** already law. Hands **YELLOW pending Core**.  
**Ask:** the slab names place + well mood in the first seconds, and a cold Title can be enlarged before the yard feels tiny.  
**Law:** `PLACE_CLARITY_HOUR` · `PLACE_CLARITY_WALK` · `FIRST_LAUNCH_UI_SCALE` (Comfort / Standard / Compact; Compact never the first-launch default).  
**Owed:** the human walk shots from `PLACE_CLARITY_WALK` §3 — Title, Sanctuary slab, Other Place slab, post-**H**. Bots invent no screenshots.  
**Candidate paths:** `client/src/climate_visible.rs` · `client/src/local_settings.rs` · `client/src/settings.rs`.  
**Gate:** Core posts the shots. A fail row in `PLACE_CLARITY_WALK` §4 is the only thing that earns the next feel.

### Rung B — Person-shaped bodies + action reads (the CO gift)
**Rung B law:** `docs/PERSON_READ_SPEC.md` (Core Confirmed `"2 B proceed"` — this rung only; Hands still wait on a named YELLOW SLICE).  
**Status:** **not law.** Proposal. YELLOW Hands **later**, after A's shots.  
**Ask:** a stranger names *a person standing in a room* and can read the action being performed, from a still frame, at Sanctuary's default camera distance. Breath / carry / heavy already exist in sim — make them visible on the body.  
**Scope guard:** one player body read plus the Peace **E** action read. **No art-pack freestyle** — no new mesh set, no texture pack, no animation library, no character creator, no silhouette that implies a class kit or a weapon.  
**Candidate paths:** `client/src/living_body.rs` · `client/src/human_presence.rs` · `client/src/local_player.rs` · `client/src/harvest_feel.rs` · `client/src/feel_move.rs`.  
**Refuse inside the rung:** second Camera3d · F-row · combat pose · gear slots · race silhouette · person mesh on Sanctuary that reads as Heartwood dress.

> **DOCS-SYNC-1:** "gear slots" in the line above is superseded in part by the §2.1 gear banner (6867796772 §5b). That line is not rewritten.  
**Gate:** Core confirms §3 rung B **and** names the asset budget. Any mesh or texture add is its own named art slice with its own ballot.

### Rung C — Settled + book Other Place door clarity
**Rung C law:** `docs/SETTLED_DOOR_CLARITY.md` (post-`#360` next step — this rung only; Hands still wait on a named YELLOW SLICE).  
**Status:** not law. Proposal.  
**Ask:** the **Settled + book** turn reads as a door being opened, and the Places plate reads as *four rooms on your disk* — not a menu of teleports. Arriving in another room should land as arrival.  
**Constraints:** four rooms and only four. Play still always boots Sanctuary; Continue loads last hex (`OFFLINE_SKU`). Places stays the one dedicated plate above the world; no second HUD, no fifth row, no Market row.  
**Candidate paths:** `client/src/hex_travel.rs` · `client/src/ledger_bind.rs` · `client/src/world_answer.rs`.  
**Gate:** rung A shots landed; Core confirms.

### Rung D — Guild / House logistics (TTD) on credit
**Status:** not law. Proposal, and the largest of the six.  
**Ask:** harvest → refine → ship → manufacture as a House-scale loop whose only score is **tons + restored**, with **credit** (repair-rights via **Reserve**) as the currency story.  
**Hard shape:** not a gold Market. No price, no sell, no ticker, no stall, no auction. Market stays **HOLD** and stays out of the House sum. Every leg must be expressible in the sacred five verbs and must land in the week counters.  
**Order:** after B and C. A logistics chain performed by unreadable bodies in rooms whose doors do not read is not immersion, it is a spreadsheet.  

> **LOOP-SPINE-1 (council [#738 6867796772](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/738#issuecomment-6867796772) §5c):** the minimum TTD for EA is one refine leg (wood to output) plus one haul leg that counts tons. Carts and vehicles come after EA. The queue sequences those two legs "After 9" (6867796772 §4, rows 11–12), not after rungs B and C. This records the EA minimum only: it confirms no rung and marks no §5 row, and the hard shape above and the Gate below still bind. This is a council pick; Sherif may veto. See [`EA_BAR.md`](EA_BAR.md). The Order line above is not rewritten.

**Gate:** Core confirms §2.3 and §3 rung D, then a SLICE CARD splits it — one leg per PR, `shared` sim first, client read second.

### Rung E — NPC schedules (Oblivion-grade) without the broken economy
**Rung E law:** `docs/NPC_SCHEDULE_SPEC.md` (post-`#367` D4 allocate @ `459ffcf0` — this rung only; Hands still wait on a named YELLOW SLICE).  
**Status:** docs law. Hands **unbuilt**. **After** persons (B) and logistics (D).  
**Ask:** persons with schedules and work loops on the existing day, performing the same verbs at the same posts, greeting by Place and mood.  
**Hard shape:** no ownership economy, no theft, no fence, no crime meter, no combat between persons, no schedule that can strand the hour. Persons never write the house book and never gate a Place.  
**Candidate paths:** `client/src/living_day.rs` · `client/src/living_ecology.rs` · `client/src/human_presence.rs`.  
**Gate:** Core confirms; acceptance must include *the hour still finishes if every person is removed*.

### Rung F — Vanilla / TBC hub identity as Place dress
**Status:** SPEC landed in `PLACE_DRESS_SPEC` (docs-only). Hands HOLD until Core names a YELLOW SLICE with exact paths. Last rung, on purpose — dress is cheapest to change once the bodies, doors and loops read.  
**Ask:** each Place's palette, material and mood say its name before any slab does, at zone-identity strength.  
**Hard shape:** **still four Places. No fifth. No race select.** No hub vendor strip, no auction corner, no flight-master node, no instance portal. One material per Place — a room needing two materials is a failed read, not an argument for a room.  
**Gate:** Core confirms; any new asset is a named art slice after a playtest note.

---

## 4. Hard refuse — no rung, no slice, no confirm can carry these

| Refused | Because |
|---|---|
| **Battle Power / power scalar** | A number that pre-decides the exchange kills the skill teacher we are borrowing CO for (2007 turn, refused). |
| **Cash-shop power / mall / Talisman-grade paid advantage** | Currency story is **credit**. No P2W stalls in the default door. |
| **WoW auction gold economy** | Credit, not gold. No sink strip, no loot treadmill, no price ticker. |
| **Race lobby / class select at Title** | Peoples are post-House dress. A Title class select stays refused. CHAR-CREATE-1b may offer the six names in the first-run Persona creator before Play; it is not a Title class select and grants no stats and no matchmaking. |
| **Title Online lit** | Stays grey until the steward writes `online yes` on a **HOLD** ticket. No docs stamp lights that row — including this one. |
| **Sockets / listen / public bind** | Default binary opens **zero** sockets; `POWRUSH_NET` unset / `off`; never `0.0.0.0`. Loopback is a lab and does not light Title. (The CO gear-socket power curve is refused too — see Battle Power.) |
| **Brood Spire on Sanctuary** | Sanctuary Prime is **yard only** (`PLACES_BIBLE` · `PLACE_CLARITY_WALK`). |
| **XP-from-kills** | Score is tons + restored (`GDD_ADAPTATION` Refuse). |
| **A second HUD** | One HUD: satchel **I** · ledger **L** · climate slab · one card · Q faces. No F-row, no XP bar, no talent panel, no Living Practice overlay in the Offline door. |
| **Peace / PK as a default toggle** | Peace is the hour, not a mode. Lethal is opt-in after the book, on the named Ledger **3** path only. |
| **NFT / chain mint / P2W** | Refused product-wide (README · `GDD_ADAPTATION`). |
| **Nested universe dump** | No lore-bible paste, no nested routine, no second bible. Ten parents above stay the law; this file cross-links and does not restate. |
| **Fifth Place · Market as shipped · `Cargo.toml` edits · `playable-preview` retag · Ra-Thor driving keys · certification / AGSi / xAI claims** | Standing law (`OFFLINE_SKU` · `PATSAGI_MERGE_COURT` · AGENTS.md deny-list). |

---

## 5. Confirm protocol

**This PR is a proposal.** Draft. Do not merge on a bot's word. Nothing here is a slice, an art order, or a Hands claim.

Core (steward) writes one of **CONFIRMED / STEER / HOLD** against each row. A row left blank is **HOLD** by default.

| Row | What confirming it means | Verdict |
|---|---|---|
| §1 Honest gap | The four named gaps are the right four, in that reading. | _______ |
| §2.1 CO map | Keep the 2003–05 skill/person/hub teacher; refuse the 2007 turn. | _______ |
| §2.2 Vanilla / TBC map | Keep zone identity, craft feel, hub clarity; refuse gold / lobby / lockout / bars. | _______ |
| §2.3 TTD map | Logistics is a credit + tons chain, never a gold Market. | _______ |
| §2.4 Oblivion map | Schedules and work loops without an ownership economy. | _______ |
| §3 rung A | Already law — Core posts the human walk shots. | _______ |
| §3 rung B | Person-read may become a YELLOW Hands slice, within the listed paths and a named asset budget. | _______ |
| §3 rung C | Settled-door clarity may become a slice. | _______ |
| §3 rung D | Logistics law may be written, then split one leg per PR. | _______ |
| §3 rung E | Person schedules may be designed after B and D. | _______ |
| §3 rung F | Place dress may be spent last, still four Places. | _______ |
| §4 Hard refuse | The refuse list stands as written. | _______ |

**Sequence after a CONFIRMED row — in this order, no skipping:**

1. Core marks the row **CONFIRMED** (comment on this PR or a follow-up docs line).
2. A **SLICE CARD** is written for that row alone — one slice, files claimed up front.
3. Feature branch, **YELLOW** Hands, one slice per PR, ballot filled (`.github/pull_request_template.md`).
4. Core gate green: `cargo test -p shared -p rsil-identity` and `cargo test -p powrush-client --lib`. Never `--workspace` as product-green.
5. Human playtest note where the rung claims a feel. Bots invent no playtest and no screenshots.
6. Verdict per `docs/PATSAGI_MERGE_COURT.md`. Label `patsgi-auto` only on AUTO.

**No CONFIRMED row, no build.** A rung Core did not mark stays unbuilt, and a bot that builds it anyway is out of seat (AGENTS.md).

---

## Refuse

`client/**` · `shared/**` · `server/**` · `data/**` · scripts · art / new assets · `Cargo.toml` · `SLICE_LOG` · sockets / `POWRUSH_NET=on` · Title Online light · `0.0.0.0` · public bind · Battle Power / power scalar · cash-shop power · auction gold · race lobby · XP-from-kills · Peace-PK default toggle · second HUD · F-row · fifth Place · Market as shipped · Brood Spire on Sanctuary · NFT / P2W · nested universe dump · a second bible · art-pack freestyle · `playable-preview` retag · invented Hour-two minutes · invented playtests or screenshots · Ra-Thor driving WASD / Use · certification / AGSi warranty / legal-product claims · xAI endorsement.

## Related

`GDD_ADAPTATION` · `FUN_WITHOUT_WOW` · `OFFLINE_SKU` · `PLACE_CLARITY_HOUR` · `PLACE_CLARITY_WALK` · `FIRST_LAUNCH_UI_SCALE` · `LAUNCH_UX` · `INPUT_CANON` · `PLACES_BIBLE` · `RBE_FIRST_HOUR` · `SIM_AND_HAND_CANON` · `STRANGER_LOOP` · `PERSON_READ_SPEC` · `SETTLED_DOOR_CLARITY` · `CREDIT_RESERVE_LOGISTICS` · `NPC_SCHEDULE_SPEC` · `PATSAGI_MERGE_COURT`.

**Thunder locked in.** Yoi ⚡

> **WORLD-RULES-CANON-1 reconciliation (Merge 73 candidate):** the §2.1 "Weekly guild war" row (:55), where the weekly war becomes the House week bill, "not a siege", and weekly wars stay parked Sky weather, is superseded in part by Sherif's newer ruling (2026-12-20 7:18 PM ET, t3387u): efficient World of Warcraft-style instances pair with Conquer Online-style shared common areas everyone sees together, including dedicated Guild War zones and rules for weekly server wars. See [design/WORLD_BIOMES_INSTANCES_AND_WARS.md](design/WORLD_BIOMES_INSTANCES_AND_WARS.md). The :58-59 refusals (Battle Power, P2W mall) and Title Online grey (:183) stay intact.
