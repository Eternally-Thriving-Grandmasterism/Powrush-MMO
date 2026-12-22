# ENDGAME-ARENA-1 r2 — Hands Phase 2 live-client stills (PR #1492)

Hands (Bot 1) independent box run, 2026-12-22 (ET).

## Pins
- Repo: Eternally-Thriving-Grandmasterism/Powrush-MMO, PR #1492 (draft)
- BASE origin/main: f988a4408698ca9d47d747a9caa6932e8f4f2a4a
- HEAD origin/endgame-arena-1: b91850a921a47fd07e59421f15a08b7851a92c79
- TREE: 57e33ef9bf04eae58f4e782fd5cb4d1681912535
- PATCH-ID (stable): 5725879534460ac1f7045ba40f2bbfb17067072e
- SQUASH.txt sha256: ba73a5be9dd52325e7d8816a9b628f9f5cf5d58e57d15bd2fb72a5a01098ec2d (0 trailers)
- 10 files, +2724/-36; diff --check clean
- PR state at check: isDraft true, MERGEABLE, labels [], CI 4/4 SUCCESS (Core + Q2 one-frame, Core, PATSAGi merge court, validate)

## Build & tests
Toolchain rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target, -j2; 10 changed files touch -c before building.
- clippy -p powrush-client --lib --tests --no-deps: rc 0, 0 errors, 0 new warnings on changed lines
- cargo test -p powrush-client --lib endgame_arena x3: 12 passed / 0 failed / 0 ignored each
- client lib (POWRUSH_* unset): 3609 passed / 0 failed / 4 ignored
- client lib (POWRUSH_AUDIO=on): 3609 passed / 0 failed / 4 ignored
- cargo test --workspace: 4743 passed / 0 failed / 4 ignored
- binary /workspace/fd1-target/debug/powrush-client sha256 200379ab91dea7c85241ac5e38a9cb6227de9d282badfad0943237640b8d2a0e
- raw-byte string counts: "ARENA_CENTER" 0 (identifier, not a string literal), "Locked" 105, "Locked · Muster or Lv 2" 1, "Deploy Expedition" 4, "Deploy Assault" 3, "Heartwood" 5041, "VICTORY" 1, "Complete Warden Vance" 1

## Still setup
- 1280x800, Xvfb :291, lavapipe (LIBGL_ALWAYS_SOFTWARE=1, lvp Vulkan ICD), env -i with POWRUSH_NET=off, isolated POWRUSH_USER_DIR + HOME per run, no SEED.
- Run "fresh" (01): fresh dir, age gate passed in-client, creator completed, entered Sanctuary, = opened War & Endgame, Tab to Instanced Expeditions.
- Run "unlocked" (02-04): fresh dir seeded before boot with powrush_local_session.json having sanctuary_quest_index=1 and sanctuary_quest_completed=["sanctuary_lights"] (Sanctuary Muster done -> unlocked). Persona/settings/intro as written by the client on first boot; hud_preset classic.
  Victory was won by live [1] strikes; the expedition was redeployed after earlier attempts ended in withdraw/defeat.
- Run "heartwood" (05-06): copy of the unlocked dir's saves before its win (no powrush_endgame_loop.json), with "hud_preset": "minimal" set in powrush_settings.json before boot. Continue from title, = , Tab, Down to Heartwood Canopy Breach, Space deploy. Then Esc withdraw, Esc pause.
- Sockets: ss -tunap sampled every 2 s: fresh 80 samples, unlocked 146, heartwood 26 — all 0 TCP/UDP sockets, 0 listeners. (/proc fd shows only local IPC sockets, no inet.)
- Logs: 0 panics, 0 ERROR lines in all client logs.

## Stills
1. 01-locked-fresh-classic.png — fresh Lv 1, Expeditions tab: "Locked · Muster or Lv 2"; footer "Complete Warden Vance's Sanctuary Muster or reach Level 2 to deploy on Expeditions and Stronghold Assaults."
2. 02-expedition-deployed-classic.png — Stavehold Pack Hunt deployed, arena pad + pylons, 3 targets with HP bars, "0/3 Packs Cleared".
3. 03-expedition-combat-classic.png — live combat inside the ring, Alpha Prowler 16/32 HP, "Took 6" float, player 98/200.
4. 04-victory-chronicle-classic.png — after victory and return to Sanctuary Prime: Expeditions tab "Cleared (1x)", Chronicle "[23:19] Stavehold Pack Hunt (Weekly Clear): +45 Reserve to Treasury, +1 Temper Shard, +1 Salvage Crate.", Treasury 295 Reserve | Shards: 1 | Crates: 1.
5. 05-heartwood-minimal.png — Minimal HUD, Heartwood Canopy Breach, 3 violet Heartwood targets, "0/3 Stalkers Cleared".
6. 06-esc-pause-online-grey.png — Esc pause after clean Esc withdraw: "Online — off (no listen)".

## Persistence proof
user-unlocked/powrush_endgame_loop.json sha256 c2da81cb08512f89f37fe24cd88541576abc43e73a962fe4bb33e036689c6d23
- stavehold_pack_hunt: weekly_cleared true, total_clears 1
- temper_shards 1, salvage_crates 1, reserve_earned 45
- chronicle: "Stavehold Pack Hunt (Weekly Clear): +45 Reserve to Treasury, +1 Temper Shard, +1 Salvage Crate."
