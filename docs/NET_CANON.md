# NET_CANON.md - Powrush-MMO network canon

NET-CANON-1. Docs only. This file changes no code, save, socket or behaviour.

It records the council decision of 2026-12-28 on build order and multiplayer, made under Sherif's delegation t3725u and ratified by Ra-Thor (Wild), Hands, Clerk and Core, and Sherif's internal testing decision of 2026-12-28 at 11:04 PM ET (t3731u). Sherif may veto or amend.

It extends the network law in [NET_OFFLINE_CONTRACT.md](NET_OFFLINE_CONTRACT.md), [PROTOCOL.md](PROTOCOL.md), [SHARD_JOIN.md](SHARD_JOIN.md), [ONLINE_LADDER.md](ONLINE_LADDER.md) and [LAYERED_GAMES_AND_SERVER.md](LAYERED_GAMES_AND_SERVER.md), and it details the authority and network rules in [ECONOMY_CANON.md](ECONOMY_CANON.md) section 7. It replaces none of them. Current behaviour is marked as current; decided rules that code does not yet apply are requirements for later cards. Points the decision did not settle are listed as OPEN in section 11 and are not filled in here.

Line numbers refer to main `15fcc23f569e9d5c8ad9ce8916d59f4633042742`.

## 1. Decision

- **Design for multiplayer now, enable it later.** The offline game stays a complete separate product (`docs/OFFLINE_SKU.md:22`, `docs/ECONOMY_CANON.md:89`).
- **Server-authoritative shared simulation.** When multiplayer runs, one authority applies the rules. Clients send intents, never results (`docs/LAYERED_GAMES_AND_SERVER.md:598-601`).
- **Game rules move into `shared/`**, which has no Bevy dependency (`shared/Cargo.toml` lists serde, serde_json and optional bincode only; `docs/LAYERED_GAMES_AND_SERVER.md:93`):
  - a fixed tick;
  - a seeded RNG;
  - player actions as intents applied by the shared rules;
  - stable entity and item ids;
  - versioned saves.
- **Offline single-player runs the same shared rules.** The offline client is one shell over them, as any future server would be (`docs/LAYERED_GAMES_AND_SERVER.md:93`, `docs/ECONOMY_CANON.md:62`).
- The simulation refuses wall-clock time, unseeded randomness and hash-map order as gameplay truth (`docs/SIM_AND_HAND_CANON.md:75-80`). Seeded RNG per world seed, tick and entity id, and sorted iteration, are already planned (`docs/LAYERED_GAMES_AND_SERVER.md:611-612`).

## 2. Current state

- **The client is authoritative and single-player today.** The built authority for every system is the offline client (`docs/SYSTEMS_SPINE.md:356`). Health is client-local (`client/src/combat_core.rs:2`). The active client has no networking dependency (`client/Cargo.toml:16-40`), and the default binary opens zero sockets (`docs/NET_OFFLINE_CONTRACT.md:25`). The workspace holds only `shared`, `crates/rsil-identity` and `client` (`Cargo.toml:1-5`).
- **Determinism is weak.** `Res<Time>` appears in 84 active `client/src` files (152 occurrences), excluding `client/src/_parked/`; in 73 of those files it appears before the first `#[cfg(test)]`. `FixedUpdate` appears in 4 active client files (`client/src/feel_move.rs`, `client/src/combat_core.rs`, `client/src/human_presence.rs`, `client/src/first_session_guidance.rs`). The hand runs on `FixedUpdate` at 60 Hz (`client/src/feel_move.rs:15`, `docs/SIM_AND_HAND_CANON.md:50`). These are text counts and include presentation code, so they show spread, not that every use changes gameplay.
- **Saves are local JSON with no canonical save.** The decision describes them as unversioned JSON. `docs/SYSTEMS_SPINE.md:395` names no canonical save and names SAVE-SCHEMA-1 as the enforcing card. Version markers are mixed: some files carry a schema string, a `v: u16` or a `schema: u32`, and some have no top-level marker (`docs/SYSTEMS_SPINE.md:401-419`). There is no shared migration module (`docs/SYSTEMS_SPINE.md:421`). Existing saves must load after any schema change (`docs/SYSTEMS_SPINE.md:397`).
- **A separate shared simulation already exists.** `shared/net_predict_persist.rs` is an in-process, deterministic, fixed-tick authoritative simulation at 20 Hz (`shared/net_predict_persist.rs:1-7`, `shared/net_predict_persist.rs:38`) with wire protocol `powrush.sim.v1` (`shared/net_predict_persist.rs:34`) and a versioned persistence schema (`shared/net_predict_persist.rs:55-58`). It opens no socket. The client only registers a contract resource with `online: false` (`client/src/net_predict_persist.rs:11-28`).
- **The loopback shard exists but is narrow.** `powrush-shard/` is a parked binary, not a workspace member (`Cargo.toml:10`), with a loopback-only WebSocket listen (`powrush-shard/README.md:3`). It applies only the `powrush.hex.v1` operations (`shared/hex_protocol.rs:12`, `shared/hex_protocol.rs:57-71`), which include no movement, combat, loot, quest or barter operation. Each reply goes back over the same connection's sink (`powrush-shard/src/listen.rs:182-185`), and the shard code has no broadcast to other players. Its CLI refuses non-loopback binds (`powrush-shard/src/main.rs:203-216`), and it refuses non-loopback peers (`powrush-shard/src/listen.rs:75-78`). It writes its snapshot with a direct `std::fs::write` (`powrush-shard/src/listen.rs:31-35`).
- **No CI covers `server/` or the shard.** The workflows test and build `shared`, `crates/rsil-identity` and `powrush-client` only (`.github/workflows/ci.yml:141-144`, `.github/workflows/agent-headless-qa.yml:55-61`, `.github/workflows/offline-build.yml:44`).
- **`server/` is parked on Bevy 0.14** (`server/Cargo.toml:14`, `docs/BEVY_CLIMB_PLAN.md:4`) and binds `0.0.0.0` (`server/src/main.rs:27`, `server/main.rs:48`). It must not be unparked (`AGENTS.md:49`, `docs/PATSAGI_MERGE_COURT.md:42`). Later cards port useful shard and server pieces into engine-free `shared/` or a new shell instead (`docs/LAYERED_GAMES_AND_SERVER.md:93`).
- **The Bevy version split** between the client on 0.20 (`client/Cargo.toml:26`) and the parked crates on 0.14 must be decided before any server shell. **OPEN** (section 11).

## 3. Path

The authority and save foundation comes before the economy code (`docs/ECONOMY_CANON.md:60`).

1. **Authority seam cards**, in this order:
   1. **SIM-TICK-1**: shared fixed tick and seeded RNG.
   2. **SAVE-SCHEMA-1**: a save version, a migration and a load-old-save fixture (`docs/SYSTEMS_SPINE.md:395`).
   3. **INTENT-SEAM-1**: Inventory, barter, Temper and quest rewards as intents applied by shared rules; Rustgate and Unbound first.
   4. **SIM-SHARED-1**: combat and movement moved into the shared rules.
2. **Then F9-LOOPBACK-1**: a private 2-8 player co-op lab on loopback only, under Sherif's t3731u (section 5). The existing F9 recipe is one shard and two client processes on one machine (`docs/F9_TWO_CLIENT_LOCALHOST.md:9`).

Every card keeps Title Online grey, opens no public bind and does not unpark `server/`.

## 4. Transport and protocol

- **Loopback lab transport in current canon:** WebSocket JSON envelopes on loopback only (`docs/PROTOCOL.md:138`). The layered plan keeps JSON over loopback WebSocket for the lab and names a binary envelope (postcard) as a later card (`docs/LAYERED_GAMES_AND_SERVER.md:650`); postcard is refused as v1 (`docs/PROTOCOL.md:160`).
- **Two wire protocols exist:** `powrush.hex.v1` (`shared/hex_protocol.rs:12`) and `powrush.sim.v1` (`shared/net_predict_persist.rs:34`).
- The council suggested WebSocket.
- **Final protocol choice: OPEN** (section 11). Canon settles the loopback lab transport for the F8 hex protocol, not the final co-op or server protocol.

## 5. Sherif's internal testing decision

Sherif, 2026-12-28, 11:04 PM ET (t3731u), verbatim:

> "Yeah we can do internal testing with multiplayer even if simulated, after all it's a game, and later when the time is right we will have real servers."

- This approves internal and simulated multiplayer testing: simulated players and private internal tests on loopback (`127.0.0.1`) (`docs/NET_OFFLINE_CONTRACT.md:56`, `docs/OFFLINE_SKU.md:31`).
- It is **not** "online yes".
- Each of these needs Sherif's own words "online yes", typed by him in his own chat and recorded by a docs card (`docs/NET_OFFLINE_CONTRACT.md:15-17`, `docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:102`): public Online; any LAN or other non-loopback bind; and any hosting, free or paid, including host accounts, keys or tokens, and deploys. Binding `0.0.0.0` is separate: it stays in the NEVER bin (`docs/PHASE_LADDER.md:16`), and "online yes" does not move it. Where canon says the Steward, it means Sherif's own words in his chat; no agent relay, summary or vote stands in for them (`docs/LAYERED_GAMES_AND_SERVER.md:56`).
- Loopback never lights Title Online (`docs/OFFLINE_SKU.md:32`, `docs/F9_TWO_CLIENT_LOCALHOST.md:71`).

## 6. Before any real players

Before any real players join, all of these are required:

- security hardening: `SECURITY-CACHE-SANDBOX-1` must pass before the steward writes "online yes" (`docs/PRE_RELEASE_LAW.md:50`, `docs/NET_OFFLINE_CONTRACT.md:110`). Code for it exists (`shared/cache_sandbox.rs:1`); its existence is not a recorded pass;
- a Legal Mate privacy review;
- chat off, or preset phrases only. Chat stays held until Title Online (`docs/PHASE_LADDER.md:29`);
- Sherif's own words in his chat for any hosting, free or paid, and for any host account, key or token, and deploy (`docs/EA_BAR.md:85-90`).

## 7. Replication model

[ECONOMY_CANON.md](ECONOMY_CANON.md) section 8 item 16 deferred this to NET-CANON-1: commands and digests versus synchronized positions (`docs/NET_OFFLINE_CONTRACT.md:33-47`, `docs/LAYERED_GAMES_AND_SERVER.md:598-600`, `docs/LAYERED_GAMES_AND_SERVER.md:644-649`). The 2026-12-28 decision sets server authority and intents, but does not choose between these two models. **OPEN** (section 11). The local body law stays: the local body is predicted locally and never lockstepped (`docs/NET_OFFLINE_CONTRACT.md:33`, `docs/LAYERED_GAMES_AND_SERVER.md:600`).

## 8. Legacy hosting and deployment guides

These legacy guides describe public hosting, public binds or public deployment. They are **superseded by this file** and kept as history:

- [FREE_HOSTING_TEST_DEPLOYMENT.md](FREE_HOSTING_TEST_DEPLOYMENT.md): free public hosting for multiplayer tests (`docs/FREE_HOSTING_TEST_DEPLOYMENT.md:6`, `docs/FREE_HOSTING_TEST_DEPLOYMENT.md:47`, `docs/FREE_HOSTING_TEST_DEPLOYMENT.md:118-124`, `docs/FREE_HOSTING_TEST_DEPLOYMENT.md:185`).
- [`DEPLOYMENT-SOVEREIGN.md`](../DEPLOYMENT-SOVEREIGN.md): public deployment (`DEPLOYMENT-SOVEREIGN.md:1`, `DEPLOYMENT-SOVEREIGN.md:10`).
- [`k8s/README.md`](../k8s/README.md) and the `k8s/` manifests: scaled public hosting (`k8s/README.md:3`, `k8s/service.yaml:23`).
- [`Dockerfile`](../Dockerfile) and [`docker-compose.yml`](../docker-compose.yml): legacy server container deployment (`Dockerfile:57`, `docker-compose.yml:32-34`).

The free hosting guide carries a superseded pointer at its top. The root and `k8s/` files are outside `docs/`, so this docs-only card does not edit them; this section is their pointer.

None of them authorizes a deployment, a public bind or hosting.

## 9. Tests that must stay green

- The `client/src/title_screen.rs` grey tests, including `launch_rows_are_plate_buttons_in_order_text_scaled_online_grey_last` (`client/src/title_screen.rs:12215`, assertion at `client/src/title_screen.rs:12241`) and `button_frame_bf2_9_online_stays_grey_and_menu_rows_bare` (`client/src/title_screen.rs:12507`).
- The `shared/hex_listen.rs` loopback tests, including `refuse_public_and_wildcard_bind` (`shared/hex_listen.rs:368`) and `accept_loopback_bind` (`shared/hex_listen.rs:388`).

## 10. Reconciliation with earlier canon

Earlier docs keep their history. Where this file settles a point, this file governs networking from its merge; points marked OPEN remain open.

1. **Offline first versus multiplayer.** Offline stays the first product and a complete solo mode (`docs/OFFLINE_SKU.md:22`). Designing for multiplayer changes no default.
2. **Legacy hosting.** Section 8 supersedes the legacy guides. Their public binds conflict with `docs/PHASE_LADDER.md:16` and `docs/NET_OFFLINE_CONTRACT.md:57`.
3. **Approval wording.** Some lines name Sherif, others the Steward or a HOLD ticket (`AGENTS.md:58`, `docs/GDD_IMMERSION_REVISION.md:183`). The Steward means Sherif's own word as relayed (`docs/LAYERED_GAMES_AND_SERVER.md:56`). A council decision or a docs stamp is not "online yes" (`docs/NET_OFFLINE_CONTRACT.md:17`).
4. **Wildcard bind.** `0.0.0.0` is NEVER (`docs/PHASE_LADDER.md:16`). Any later hosted design must fit that line or Sherif must amend it. **OPEN.**
5. **Engine pins.** Older lines still say Bevy 0.14 (`docs/ONLINE_LADDER.md:24`); the client is on 0.20 (`docs/BEVY_CLIMB_PLAN.md:4`). The split is OPEN.
6. **Build order.** Earlier roadmaps put first-minute look and feel before some networking work (`docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md:108-119`). The 2026-12-28 decision puts the authority and save foundation before the economy code (`docs/ECONOMY_CANON.md:90`).
7. **GenShare Method C.** Loopback WebSocket sharing waits on preview plus a steward online-yes (`docs/ONLINE_LADDER.md:23`, `docs/GENSHARE.md:32`). t3731u covers internal testing; it does not change GenShare.
8. **Unfiled Bevy module.** `shared/ecs.rs` imports Bevy (`shared/ecs.rs:5`) but is not declared in `shared/lib.rs`, so `shared/` builds without Bevy.

## 11. OPEN items

- The Bevy version split before any server shell: plain Rust, `bevy_ecs`, or which Bevy version (`docs/LAYERED_GAMES_AND_SERVER.md:633-634`, `docs/LAYERED_GAMES_AND_SERVER.md:822`).
- The final transport and protocol: WebSocket JSON (the council's lean and the current loopback lab transport), a binary envelope later, or another choice; and which of `powrush.hex.v1` and `powrush.sim.v1` the co-op lab uses.
- Replication model: commands and digests, or synchronized server-checked positions (section 7).
- Tick rates: the 60 Hz hand (`client/src/feel_move.rs:15`) and the 20 Hz shared simulation (`shared/net_predict_persist.rs:38`).
  - Settled (SIM-TICK-1, Core CUT `#1169` comment `8177156015`): 20 Hz shared simulation tick (`SIM_TICK_HZ = 20`, 50 ms step, 5-tick / 250 ms clamp in `shared/sim_tick.rs`), matching `shared/net_predict_persist.rs:38`; 60 Hz hand unchanged.
- Binding beyond loopback, including any LAN design, which needs Sherif's "online yes".
- How a later hosted server fits the NEVER line on `0.0.0.0`.
- The save schema version style and migration for SAVE-SCHEMA-1 (`docs/SYSTEMS_SPINE.md:395`).
  - Resolved by SAVE-SCHEMA-1 (`shared/save_schema.rs`): canonical `SaveEnvelope<T>` (`"format": "powrush.save"`, monotonic `schema_version: u32` starting at `1`, `kind`, `sim_clock`, `sim_rng`, `payload`), `vN -> vN+1` migration chain, lossless v0 -> v1 migration of all four legacy formats (`schema` string, `v` integer, `schema` integer, unversioned JSON), `<name>.v0.bak` backup written before first migration overwrite, and refusal of newer-than-known `schema_version` leaving the file untouched.
- Stable id formats for entities and items.
- The seeded RNG algorithm and seed source.
  - Settled (SIM-TICK-1, Core CUT `#1169` comment `8177156015`): dependency-free SplitMix64 with FNV-1a 64-bit named stream forking (`BTreeMap` state) and deterministic offline default seed `0x504F_5752_5553_4831` (`"POWRUSH1"`); future server supplies world seed.
- How CI covers the shard or any future server shell, and whether the shard joins the workspace (a workspace change is on the deny-list, `AGENTS.md:68`).
- The preset chat phrases, if chat uses them.
- Disconnect, reconnect and save-copy rules for the co-op lab beyond the existing join law (`docs/SHARD_JOIN.md:11`).
