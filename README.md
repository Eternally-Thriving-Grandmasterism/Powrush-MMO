# Powrush-MMO

Human game in the Rathor.ai (formerly Ra-Thor) constellation (Autonomicity Games Inc.).

Walk a climate. Harvest with mercy. Learn a resource-based economy by playing. Earn later by sharing abundance, not by extracting.

**Default:** one human, one machine. Offline first. No dedicated server required. No “12 players online.” Title Online stays grey until a real net mode exists. Rathor.ai may *read* `data/powrush_lived_tick.json`. It does not drive the keys.

**Floor:** stranger/play floor `2163551`; `playable-preview` tag @ walked SHA `11c577e` (steward preview yes; not the glow commit; later tip `3fc46c9` is welcome-back breath only — comfort, not a second launch); L1 hex sign on `7ea48328` is a sign after Settled + book, default off, not a second launch; Online grey; comfort + canons live; not a launch candidate.

**Agent landing (2026-09-09):** Steam Offline first. Title Online stays grey (no listen). LAN default off. `playable-preview` stays `11c577e` until a named Steam retag. Floor `2163551`. Hour-two minutes are human-only — do not invent them. Rathor.ai does not drive WASD. Core gate: `cargo test -p shared -p rsil-identity` and `cargo test -p powrush-client --lib`. Merge only if that Core is green and do-not-ship holds. PATSAGi + Rathor.ai council decides cuts. Agents collaborate; they do not freelance a new product. SKU law: `docs/OFFLINE_SKU.md`. Read `AGENTS.md` and `docs/PATSAGI_MERGE_COURT.md` before any slice. Fill the PR ballot. Label `patsgi-auto` only for AUTO. Steward steers STEER/HOLD. Title Online stays grey.

Already walked — do not rebuild: U0 docs #298 `65458c4`; U1 user-dir saves #299 `a5755e2`; U2 local hex travel #300 `5c754ad` (no-book Places closed, yard Sanctuary); U2 book-survives return #301 `0121433`; U3 Heartwood lamp spatial #302 `76adebe` (no buildings in water or lamp disk); U4 audio #303 `0b73734` (mute silences bed + well sting; no ALSA hang); U5 Deck Title #304 `789529e` (1280x800 click-clean); U6 Heartwood lip #305 `6759b80` (ribs outside disk, water is a bath, book stays); U7 Threshold shelf #307 `c269a89` (look + tend only, session-local); U8 Heartwood Wards #308 `11bc62ee` (Well/Grove/Ember posts outside lamp disk and water; session look/tend only); #306 Cloud Agent env (bootstrap only: `.cursor` install/xvfb/lavapipe, no secrets, no listen); #309 Lived-hour SP HourTwoHeld + NetMode `25aaf575` (Offline default; `title_online_enabled` always false). Human playtest of the Hour-two held card is still owed.

No Always allow. No public bind. No Title Online on. No Depths as boot. No Market. No Threshold as a second product. No second HUD / F-row. No Heartwood mesh on Sanctuary. Isolation gamma 0. Sanctuary isolated. Empty lamp disk is law. Three surfaces stay separate: this human game, Rathor.ai lattice, Powrush-MMO-Simulator browser. Do not fold the player loop into Rathor.ai.

**Status (2026-09-06):** Hours one and two are code-complete. Hours 1–3 on main. Hours 1–3 + Q + R. Standing at `data/powrush_shard_standing.json` — see `docs/PHASE_R.md`. Lived first hour remains the product. This repo compiles without a sibling Ra-Thor checkout (NEVC Mode B). Default binary is the lived hour: `cargo run -p powrush-client`. Title: Play / Continue / Settings — Continue shows House name or *Unnamed House* + *the yard remembers* when local persist exists; House naming is skippable. WASD / E / I / H / R. One card teaches walk · tend · satchel · allocate. Wells speak Idle / Glowing / Tended / Resting / Stressed. After allocate, Tab steps Frontier; Q founds a House; L Bind settles. Quit and rerun: Welcome slab *Welcome back · Hour two held · the yard remembers*. The yard remembers in `data/powrush_hour_two.json`. Not a public launch candidate. Core CI: `shared` + `rsil-identity` + `powrush-client --lib`.

**Version:** workspace `21.88.0` (Cargo.toml). Lived-hour design tick `23.2.59` — not a Cargo bump. See `CHANGELOG.md` and `docs/WORK_PACK_NATIVE.md`. Historical launch docs: `docs/archive/README.md`. README wins conflicts.

### What a human does in the first hour

WASD walk · Space jump · Shift sprint · **E** harvest / tend (glow, camera punch, first-take rumble) · **I** satchel · **H** hide guidance · **R** allocate (**1** flow · **2** reserve). One card, one sentence. Wells speak Idle / Glowing / Tended / Resting / Stressed. Peace: W is silent 0. **Tab / G / L / Q** stay dead until Charter + Frontier. Peace visitor on Frontier: E is *Not your charter*. Frontier **Q**: House tutorial until a crate arrives. **G** Voice: E aye on the beacon card. Frontier yard: an Offline extractor with spill is the witness (I2 pack). **L** Ledger: E Bind, then escort (purse = flow + repair-rights). After Settled the slab says *Hour two held · the yard remembers*. After arrival, **Q** Proof Pack then Embassy **E** seat — *Hour three held · the book is yours*. After arrival, **Q** plants a fabricator (MendSpool + LaneCrate → Proof Pack). Embassy lamp: E Request seat (blueprints in the book). **Tab** Chart: War week score = tons + restored. Ledger **3**: opt-in DeclaredLethal + hunter blood tariff (Bind stays default). After the embassy seat, Crownstone: **E** Witness (path Unset). After the stone is seen, Sylvaris: **E** Offer a tend. After the tend, Hybrid: **E** Attune (stability 1). Compass speaks at live W 20 and 60 (Peace silent). First well: **E** Contest (dawn after loss; Mira steps back).

Lived-tick ingest (`POWRUSH_INGEST`) is **off** on a first-hour Peace boot — L3 is absent until a human turns it on. `POWRUSH_NET` defaults **off** (zero sockets). Settings **LAN · off|loopback** is a loopback lab beside Grove (default **off**; unknown → off): loopback is **127.0.0.1** only, never a public bind, and never lights Title Online. Title Online stays grey. G0 light gen is **off** by default — hex-seed scatter + climate fog behind UI; enable via Settings **Grove · light** or env `POWRUSH_GEN=light` (OR; same path) for F3 re-walk (safer lavapipe door).

### Verify (no client window)

```bash
cargo test -p shared -p rsil-identity
cargo test -p powrush-client --lib
cargo run -p powrush-client
```

RBE oxygen demo (`simulation --bin rbe_oxygen_demo`) stays on disk. `simulation` is not a workspace member until its crates.io graph resolves (`shamirs-secret-sharing` is not a published crate). High-valence grant vs low-valence restriction is the teaching claim; it is not the first-hour client.

### Constellation (keep separate)

| Surface | Repo | Role |
|---|---|---|
| **Game (this repo)** | [Powrush-MMO](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO) | Hands, feel, first hour |
| Lattice | [Rathor.ai](https://github.com/Eternally-Thriving-Grandmasterism/Rathorai) | PATSAGi, TOLC 8, policy hints |
| Browser client | [Powrush-MMO-Simulator](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO-Simulator) | Web view, not the lived hour |

Shared across repos: NEVC + telemetry JSON + policy hints only. Do not fold the player loop into Rathor.ai.

**NEVC class (Contributor / Zombie).** `RbeAction` lifts alignment onto the valence floor; grief decides class — **Contributor** or **Zombie**; Compassion-gate recovery stays **Open**. This is a harvest teaching signal, not wages: it is not an abundance score and not in-world pay.

### Not in the first hour

NFT / chain mint, k8s, payments, P2W, a second HUD, corpse-grey, fake presence, lighting title Online, public bind.

Workspace Core members: `shared`, `crates/rsil-identity`, `client`. Parked on disk: `server/`, `simulation/`, `host/`, `game/`, `powrush-divine-module/`, `powrush-shard/` (dev recipe only — see Dev).

### Commercial & licensing

| Use | Path |
|-----|------|
| This repository's licence | [AG-SML v1.1](LICENSE) — Autonomicity Games Sovereign Mercy License |
| Personal / research / evaluation play | Contact for terms; constellation governed with Rathor.ai under PATSAGi / TOLC 8 |
| **Commercial / organizational / revenue use** | Paid arrangement — see [Rathor.ai COMMERCIAL_LICENSE](https://github.com/Eternally-Thriving-Grandmasterism/Ra-Thor/blob/main/COMMERCIAL_LICENSE.md) and [Constellation commercial map](https://github.com/Eternally-Thriving-Grandmasterism/Ra-Thor/blob/main/docs/CONSTELLATION_COMMERCIAL.md) |
| Pilots | Fixed-fee pilots via the same path |

**Contact:** [info@Rathor.ai](mailto:info@Rathor.ai)

Independent project. No xAI endorsement claimed. No ISO/IEC 42001, EU AI Act, or AGSi-warranty claims. Human override on every output.

See `CHANGELOG.md`, `docs/PATSAGI_v23.2_ARCHITECTURE.md`, `docs/HUMAN_PLAYABILITY_v21.94.md`.

### Builders

Start here if you want to complete the game:

- `docs/COMPLETION_BRIEF.md` — what “done” means
- `docs/FIRST_HOUR_PLAYTEST.md` — PLAYTEST-1 stranger hour note (keys, <20 min take → tend → allocate; minutes blank)
- `docs/STRANGER_LOOP.md` — cold stranger, keys only (Title → Continue / Unnamed House → yard)
- `docs/PREVIEW_CHECKLIST.md` — human tick boxes; ticking ≠ cutting a `playable-preview` tag
- `docs/INPUT_CANON.md` — one Use verb; keyboard / touch / gamepad; Controls next to Grove
- `docs/PLACES_BIBLE.md` — Heartwood rings; Sanctuary Prime = yard only until after preview
- `docs/GENSHARE.md` — GenShare = recipe not triangles (A–E methods; Online grey)
- `docs/LAVAPIPE_CLICK_CLEAN.md` — soft GPU first-class walk proof (five checks)
- `docs/HOUR_TWO.md` — Charter door after allocate
- `docs/HOUR_TWO_PLAYTEST.md` — Tab → Settled → quit → welcome slab
- `docs/RBE_FIRST_HOUR.md` — economy in the hands
- `docs/LAUNCH_UX.md` — steward Title → Hands → House → Online grey
- `docs/PARKED_SURFACES.md` — what not to wire into the default binary
- `docs/DOC_CANON.md` — which docs are current
- `docs/PHYSICS_GRAPHICS_CANON.md` — Sanctuary surfaces, physics layers, Crownstone Witness-only
- `docs/GDD_ADAPTATION.md` — GDD 1.5–2.0 name map / keep·transform·refuse
- `docs/MERCY_PERSONA_CREATION.md` — Persona/people/story is spec-only; mechanical race unchanged
- `docs/PLACE_DRESS_SPEC.md` — Place dress (rung F); four Places; one material each; Sanctuary greybox first
- `docs/archive/README.md` — historical. README is canonical.

### Dev

Localhost two-client same-hex recipe (not a title/store feature; Online stays grey):

- `docs/F9_TWO_CLIENT_LOCALHOST.md` — `powrush-shard --listen 127.0.0.1:7788` + two `POWRUSH_NET=localhost` clients from separate CWDs
- `POWRUSH_GEN=light` or Settings **Grove · light** — optional G0 hex-seed scatter + climate fog (default **off**; OR; world Camera3d fog only; cull when Title/pause/Settings/L/Q open)
> **PLAYTEST-STRAFE-FIX-1 (render interpolation).** Locomotion still ticks on
> FixedUpdate at 60 Hz; the body and follow camera now render at
> `prev.lerp(curr, Time<Fixed>::overstep_fraction())` and `look_at` that same
> point, which removes the strafe shimmer on Medium/High. If Low still
> shimmers, that is a future Candidate-C card (not in this change).
