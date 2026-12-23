# WORLD-ART-HERO-1 r1 — Hands Phase 2 live-client stills (PR #1493)

Evidence only. This branch is an orphan and is not part of PR #1493.

## Pins
- Repo: Eternally-Thriving-Grandmasterism/Powrush-MMO, PR #1493
- BASE (origin/main): 4ee90e203374b1c593e422e911b88b1fa4329854
- HEAD (origin/world-art-hero-1): 89da95486aa003848bc7d975ba5a721456f64fb7
- TREE: e253be8177f3242d3f3920a6e3442fca62b7a0fc
- PATCH-ID: d8f462b387826524a9e077b95c2c444f4a74ef81
- SQUASH.txt sha256: 569553454a6b4b8ac9e95d68858ddc3118aac7183f1eedfb7ce181ec73ff6620 (0 trailers)
- Diff: 17 files, +972/-38; diff --check clean
- PR state at verification: OPEN, draft, MERGEABLE, no labels, 4/4 CI SUCCESS

## Build
- rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target, -j2
- /workspace/fd1-target/debug/powrush-client sha256: bac1f16353bd06a9f55b9a69d4a33142d77aaa8749dbc1a70b9f7d716deade85
- Binary string counts: HeroArmourRoot 1112, HeroArmourCuirass 1, SanctuaryLanternRoot 1459, SanctuaryLanternPlinth 1

## Tests
- clippy -p powrush-client --lib --tests --no-deps: rc 0, 0 errors; 0 prod warnings on changed lines; 2 test-only warnings on changed lines (title_screen.rs:9920, waypoint.rs:538)
- wah1_ x3: 8 passed / 0 failed / 0 ignored each run
- client lib (POWRUSH_* unset): first run 3616 passed / 1 failed (living_ecology::tests::yr1_no_rig_wears_the_sapling_leaf_or_bark, a file not changed by this PR); rerun 3617 passed / 0 failed / 4 ignored
- client lib (POWRUSH_AUDIO=on): 3617 passed / 0 failed / 4 ignored
- workspace: 4751 passed / 0 failed / 4 ignored

## Stills setup
- 1280x800, Xvfb :291, lavapipe software Vulkan, POWRUSH_NET=off, SEED=none
- Isolated POWRUSH_USER_DIR and HOME under /tmp/hands-wah1-r1-stills/; BEVY_ASSET_ROOT=/tmp/hands-wah1-r1 so the licensed ko-traveler rig loads
- 01-creator-name-h-classic.png: Character Creator, Name field focused, typed "Hero" then "h" -> "Heroh"; guidance rows stay visible; "Online play is off" grey
- 02-hero-armour-closeup-classic.png: Classic HUD, close-up of the armoured hero from behind (obsidian-indigo cuirass, gold pauldrons, purple cape, diagonal forged-steel weapon)
- 03-sanctuary-lanterns-beacon-classic.png: Classic HUD, Sanctuary plaza with obsidian-and-gold torch lanterns, the compact floating runestone beacon (no tall shaft), gold mast at right edge
- 04-keybinds-replaced-by-map.png: Classic HUD, O opened Keybinds, then Y: World Map shown alone, Keybinds not stacked
- 05-minimal-hud-hero.png: Minimal HUD, set live on Pause > HUD tab ("HUD layout · Minimal"), armoured hero and plaza lanterns in frame
- 06-esc-pause-online-grey.png: Esc pause menu, "Online — off (no listen)" grey
- sheet-2x3.png: labeled 2x3 contact sheet

## Runtime checks
- ss -tunap sampled every 2 s while the client ran: 0 TCP/UDP sockets, 0 listeners in every sample
- Client logs: 0 panics, 0 ERROR lines
