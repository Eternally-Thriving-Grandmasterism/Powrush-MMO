# FIRST_LAUNCH_UI_SCALE.md — named chrome large enough on first launch

**Contact:** info@Rathor.ai  
**Independent of xAI.** No certification / AGSi warranty / legal-product claims.

**Docs-only.** GREEN-DOCS. No Cargo bump. No sockets / listen / public bind. No `client/**` · `shared/**` · `server/**` · `data/**` · scripts · art. **Title Online stays grey.** Tag `11c577e` does not move.

**Offer stamp:** `O-2026-09-10-2` — first-launch UI scale (AA clarity). Seat: Grok Bot 3 — Canon / design / review. Does not push `main`. Does not drive the play floor.

Parent law (cross-linked, not restated — this file is **not** a second bible): `docs/LAUNCH_UX.md` · `docs/INPUT_CANON.md` · `docs/FUN_WITHOUT_WOW.md` · `docs/PLACE_CLARITY_HOUR.md` · `docs/PLACE_CLARITY_WALK.md` · `docs/UI_AND_VFX_DIRECTION.md`.

---

## 0. Why this file exists

Core named UI reads **too small / not intuitive on first launch**. A stranger who has not yet walked the yard should be able to enlarge chrome **before** Title, pause, Settings, and the one lived-hour card feel like footnotes.

`LAUNCH_UX` already stamps **Brightness / Text scale** on the same Settings plate after D3. `UI_AND_VFX_DIRECTION` already names **scalable UI**. This file does not invent a second settings surface. It names **when** the control is reachable, **what recommended defaults** mean, and **what scale must not become**.

Compare thoughtful AA chrome hygiene (Wildstar / WoW **readable plates**, contrast, and size that survives a living world) **without** borrowing their teacher. Raid calendar, auction gold, ability-bar / F-row, race lobby at character select — refused by `FUN_WITHOUT_WOW`. Scale is hygiene, not a class kit.

---

## 1. First-launch / early Settings — scale with recommended defaults

**When:** Title **Settings** (S0) and the same opaque Settings plate from pause (`LAUNCH_UX` D1–D2, After-D3 comfort); Digit3 opened that pause until #1304 (WALL-KEY-PAUSE-1). First run is still **offline**. The stranger may open Settings from Title **before** Hands, enlarge chrome, then Play.

**What:** One **Text scale** row on that existing plate — not a new HUD, not a boot wizard, not a second pause. It is live: the Settings row reads `Text scale · 1.00 · Standard` (`text_scale_btn_label`, `client/src/title_screen.rs:2893-2894`) and steps 0.85–1.35 by 0.05, default 1.0 (`shared/local_settings.rs:34-37`). 0.85 is Compact. 1.00 is Standard. 1.05 and above is Comfort (`text_scale_preset_name`, `shared/local_settings.rs:421-430`). Default stays 1.00. Brightness stays the sibling comfort row. The value persists as `text_scale` beside Grove in `powrush_settings.json` in the OS user-data folder (`shared/local_settings.rs:3-4`, field at `:338-340`); this file does not write that JSON.

**Bands on that row** (default stays 1.00):

| Band | Step | Intent | Who it is for |
|---|---|---|---|
| **Compact** | 0.85 · 0.90 | Tighter chrome for high-res / far seating — still one HUD, still hideable by **H**. | Optional; never the cold Title number. |
| **Standard** | 0.95 · 1.00 | Shipped After-D3 scale. The default row reads `Text scale · 1.00 · Standard`. | Cold Title; returning House; laptop at a desk. |
| **Comfort** | 1.05 and above | Larger type. Named rows (Play / Continue / Settings, pause Resume / Title / Quit, lived-hour card) read first. | Deck / 1280×800, soft GPU, anyone who steps the same row up. |

The stranger steps the same control. Compact is never the cold Title number. A continuous slider may sit under the three names; the name on the row is the sentence.

Title opaque contrast stays law (`LAUNCH_UX` After-D3). Scale may not wash the Title into the climate breath, and may not add a peer count.

---

## 2. One HUD only — scale the plates that already exist

Scale **existing** plates and slabs: Title · pause / Settings · lived-hour card · satchel (**I**) · ledger sash (**L**) · climate slab · Q house/proof faces. That is the chrome (`FUN_WITHOUT_WOW` §2.3, `PLACE_CLARITY_HOUR` §3, README Quiet law).

**What scales today** (tip `1d99f022`): the pause / Settings rows (inline `(15.0 * text_scale).clamp(11.0, 22.0)`, `client/src/title_screen.rs:3231`) · the climate slab (`climate_slab_font_px`, `client/src/climate_visible.rs:260-261`) · the lived-hour card (`guidance_card_font_px`, `client/src/first_session_guidance.rs:869-870`) · the satchel plate title / body / hint (`satchel_font_px` + `SatchelFontBase`, `client/src/human_inventory.rs:395-396`). On these four surfaces each size is (base × `text_scale`) clamped to 11–22 px. The Garden Want line has its own clamp: `garden_boot_want_font_px` (`client/src/title_screen.rs:2211-2212`) is 14 × `text_scale` held to 1.0–1.6, then 13–22 px. The always-on satchel strip and the pickup flash follow `text_scale` after #660, clamped 11–22. Plate padding and width stay fixed (GAP-PLATE-PADDING).

**No second HUD.** No parallel “AA overlay,” no F-row combat bar, no XP bar, no talent panel, no Living Practice overlay, no Online lighting, no fake peer flourish. Scale is a **multiplier on the one surface**, not a second surface.

`INPUT_CANON`: no F-row combat. Peace Use stays **E** / pad South. Pointer still hits plates; touch targets stay **≥ 44dp** on the top-right Pause / Settings / Q / L cluster when sticks are in play.

---

## 3. H still hides — scaled chrome must hush

**H wins.** Hide guidance stays **H** (`INPUT_CANON`, `LAUNCH_UX` D2, `PLACE_CLARITY_HOUR` §3). Settings *Hide guidance* remains the persisted default; **H** still toggles in the session.

Scaled type and padding do not earn a second hide row. If Comfort made a slab larger, **H still hushes the guidance/slabs**. The world's answer (place + well mood on the climate slab, per `PLACE_CLARITY_WALK`) still survives the hush — scale may not invent a caption that only exists when guidance is on.

Test in one line: **press H, and the room must still be nameable; the teaching chrome must still be gone.**

---

## 4. Player-feel — Title + Settings reachable; Peace keys unchanged

| Feel | Law |
|---|---|
| Title | Play / Continue / Settings remain the three named rows. Settings is reachable on first launch without an account wall. Online row stays visible+disabled — *off (no listen)*. |
| Settings | **Text scale** (0.85–1.35, step 0.05) stays on Comfort; **HUD scale · 1.00** (0.70–2.00, step 0.05, −/+) and **Auto · on/off** (default on; scales 1440p and 4K automatically via Bevy `UiScale`) live on the HUD tab of the **same** plate as Look / Mute / Invert-Y / Hide guidance / Brightness / Text scale. Reset UI resets HUD scale to 1.00 and Auto to on while keeping Text scale. No second settings door. |
| Hands | WASD · **E** · **I** · **H** · **R** (then 1 flow · 2 reserve). Esc pause. L / Q sheets. No F-row. No second Camera3d. |
| Offline | First run offline. Default binary `cargo run -p powrush-client`. `POWRUSH_NET` off. Zero sockets from this stamp. |

Ra-Thor does not drive keys. This stamp does not drive WASD.

---

## 5. AA citation — chrome hygiene, not their teacher

Wildstar / WoW are cited **only** as **readable chrome / scale hygiene**: named plates large enough to hit, type that survives a busy world, one settings home for size.

**Not borrowed:** raid calendar, lockout week, auction / gold sink, ability-bar / cooldown rotation, F-row combat, race / class / DPS picker at Title, instance queue as the world, peer count as proof of life.

The Offline teacher stays `FUN_WITHOUT_WOW`: one Use verb on the local tick; House week = tons + restored; four rooms on disk. Scale does not change the teacher.

`UI_AND_VFX_DIRECTION` “scalable UI” is the older named principle this offer spends on **first launch**. Crownstone / Brood Spire / mothership command chrome in that direction file stay **parked** for the lived hour — they are not first-launch plates.

---

## 6. Explicit parks

Parked. Each stays parked until a **named** steward law (or named Hands slice) says otherwise; the net row waits specifically on the steward writing **`online yes`**.

| Parked | Why it waits | Unpark condition |
|---|---|---|
| **Plate padding and width** | Plate padding and width stay fixed (GAP-PLATE-PADDING). This docs rung writes no `client/**`. | Later Hands slice — **YELLOW** + a **SLICE CARD**; Core gate green. Not this PR. |
| **Person mesh / anim** | Scale is chrome, not a body. | Named art / mesh slice after a playtest note. |
| **Collision** | UI scale does not retune physics layers. | Named physics slice; `PHYSICS_GRAPHICS_CANON` stays law. |
| **Art pack** | No new textures, fonts-as-assets, or plate art from this file. | Named art slice. |
| **Market** | **HOLD.** Not shipped, not a fifth room, not in the House sum. | Steward names Market. |
| **Race lobby** | Peoples are later **dress** after the House, not a Title race select. | Named steward law; never at Title boot. |
| **Brood Spire** | Not on Sanctuary spawn (`PLACE_CLARITY_WALK`). Not a first-launch plate. | Named later-hour / Sky law. |
| **Hybrid / Spire / Net** | Lived hour stays Peace keys and grey Online. Hybrid Attune, Spire chrome, and net modes are not this stamp. | Named steward law; Net only on **`online yes`** HOLD ticket. |
| **Sockets / listen / Title Online** | Default binary opens **zero** sockets; `POWRUSH_NET` unset / `off`. No public bind. Loopback is a lab and does not light Title Online. | Steward writes **`online yes`** (HOLD ticket). |
| `Cargo.toml` / workspace members / default bins | Deny-list (`PATSAGI_MERGE_COURT`). | Steward **HOLD** ticket only. |

**Title Online stays grey** until the steward writes `online yes`. No docs stamp — including this one — lights that row. `playable-preview` stays walked SHA **`11c577e`**; this file does not cut or move a tag.

---

## Refuse

`client/**` · `shared/**` · `server/**` · `data/**` · scripts · art / new assets · `Cargo.toml` · sockets / `POWRUSH_NET=on` · Title Online light · `0.0.0.0` · public bind · a second HUD · F-row · XP / kill score · raid / auction / race-lobby teacher · Compact as first-launch default · a second hide / mute / scale plate · Brood Spire on Sanctuary · Market as shipped · person mesh / anim / collision from this file · Hybrid/Spire/Net from this file · invented Hour-two minutes · `playable-preview` retag · Ra-Thor driving WASD / Use · certification / AGSi warranty / legal-product claims · xAI endorsement.

## Related

`LAUNCH_UX` · `INPUT_CANON` · `FUN_WITHOUT_WOW` · `PLACE_CLARITY_HOUR` · `PLACE_CLARITY_WALK` · `UI_AND_VFX_DIRECTION` · `STRANGER_LOOP` · `OFFLINE_SKU` · `PATSAGI_MERGE_COURT`.

**Thunder locked in.** Yoi ⚡
