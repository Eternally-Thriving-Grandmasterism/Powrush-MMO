# CREATOR-PLAYER-POLISH-1 r1 — Hands Phase 2 stills (PR #1491, Merge 98)

## Pins
- Head: `3243dc6e56b1e55b4678c00d2f799311415291c3` (`origin/creator-player-polish-1`)
- Base / single parent: `7229ba6bc93ee1278bbe149cb270a2f42b34133e` (`origin/main`)
- Tree: `4d365515f168dc5f5e8909c4102c6ee683a4b677`
- Patch-id (stable): `0395c6c517e7abf549be2af61e9ea809212f168c`
- 4 files, +625/−132, 0 deleted: `client/src/title_screen.rs` +437/−109, `client/src/ui_modal_esc.rs` +167/−10, `shared/persona.rs` +12/−11, `client/src/human_inventory.rs` +9/−2
- 0 new `#[allow(`, 0 trailers, `git diff --check` clean

## Build and tests (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target)
- `cargo clippy -p powrush-client --lib --tests --no-deps -j2`: exit 0, 0 errors, 0 warnings on lines this PR added.
- rustfmt 1.100.0 edition 2021 --check: ui_modal_esc.rs clean on head and base. title_screen.rs (258 hunks), shared/persona.rs (28) and human_inventory.rs (128) drift on both head and base, with the same hunk counts. Of the lines this PR added, rustfmt would rewrite 123 of 437 in title_screen.rs (mostly layout and moved closers; including 1341, 2880, 5851, 9877, 9889, 9968) and 2 closing braces in human_inventory.rs (832-833); 0 in shared/persona.rs. Nothing was reformatted.
- `cargo test -p powrush-client --lib cpp1_ -- --test-threads=16` ×3: 6 passed / 0 failed / 0 ignored each
- `env -u POWRUSH_AUDIO cargo test -p powrush-client --lib -j2`: 3597 / 0 / 4
- `POWRUSH_AUDIO=on cargo test -p powrush-client --lib -j2`: 3597 / 0 / 4
- `cargo test --workspace -j2`: 9 suites, 4731 passed / 0 failed / 4 ignored
- Binary `/workspace/fd1-target/debug/powrush-client` sha256 `e5e2d46a18379a4eea94a1d274a44b1f0f4fc3f1bb7b0950f8fe529267c0390f`
- Byte counts in the binary: "1 · Peoples" 1, "2 · Heritage" 1, "3 · Appearance" 1, "5 · Class" 1, "6 · Ready to begin" 1, "Name · click here or press Tab to type a name" 2, "Online story help · not available yet" 1, "Enter the Reach" 2, "PersonaNameFieldBtn" 1590, "SalvageEscAnswered" 1097; "1 · Lattice module (not people / not matchmaking)" 0, "Name · (empty = nameless Steward)" 0, "online picker off" 0. (GNU `strings` splits on the non-ASCII "·", so counts were taken by searching the raw bytes.)

## Stills
Live client on Hands Xvfb `:291` (1280x800), lavapipe, `POWRUSH_NET=off`.

- **Creator frames 01–04:** fresh, empty `POWRUSH_USER_DIR` (nothing seeded). The age gate was passed by setting month 1 / year 1997 and pressing Continue.
  - `01-creator-clean-copy.png`: creator right after the age gate. Name reads "Name · click here or press Tab to type a name" (unfocused); player-facing copy, "Online story help · not available yet".
  - `02-creator-after-1-unfocused.png`: after pressing `1` with Name unfocused. Name unchanged; the file is byte-identical to 01.
  - `03-creator-name-typing-caret.png`: `Tab`, then typed `mira`. Field reads "Name · mira| (typing · Enter when done)" with the caret and the active highlight.
  - `04-creator-named-class-ready.png`: `Enter` finished the name ("Name · mira · click to edit"); one click on Class picked "Class · Legionnaire · Bulwark". Ready for Enter the Reach.
- **05 Classic yard:** continued in the same creator run: Enter the Reach, then "Play — first Hands". Settings default to `"hud_preset": "classic"`. Inventory was open on entering the yard; `I` closed it, `I` opened it again, then `O`.
  - `05-classic-keybinds-over-inventory.png`: KEYBINDS panel open alone, Inventory closed.
- **06 Minimal yard:** separate isolated `POWRUSH_USER_DIR`, seeded before boot with `powrush_persona.json` and the settings written by the creator run, with `hud_preset` changed to `"Minimal"`, plus `powrush_racial_intro.json` (`{"v":1,"seen":["Human"]}`). Entered with "Play — first Hands". `I` opened Inventory, `O` replaced it with Keybinds, `Esc` closed Keybinds with no pause, `Esc` again opened Pause, then the HUD tab.
  - `06-minimal-esc-pause-hud.png`: Pause plate on the HUD tab, "HUD layout · Minimal".

## Logs and sockets
- Client logs (creator probe, creator-final, minimal): 0 panics, 0 ERROR. 4 WARN per run, all startup environment warnings (XSETTINGS, software adapter, XRandR 0mm, fog waits for camera).
- `ss -tunap` sampled every 2 s while each client ran (71, 78 and 34 samples): 0 TCP/UDP sockets and 0 listeners on the client pid in every sample.

## sha256
- `01-creator-clean-copy.png` `5ae886b016552a9edc033ba88de033eb0d8196b205848915f56817efa15a6671`
- `02-creator-after-1-unfocused.png` `5ae886b016552a9edc033ba88de033eb0d8196b205848915f56817efa15a6671`
- `03-creator-name-typing-caret.png` `98244b7c75039c55e186169f07042716d194a440382a72f528b941166e496cb8`
- `04-creator-named-class-ready.png` `63fadb22f41ba9dce424f7bce0a3734b88a7d730ee1742cea53751f8256b2a59`
- `05-classic-keybinds-over-inventory.png` `4348606a35b84b96da1c037b0a09393acf140783de56fbb2156fc5a91f96507c`
- `06-minimal-esc-pause-hud.png` `8f71f334451b375492ec4eb0038f642a5f91c286a77b7194480c6c8ff8225d52`
- `sheet-2x3.png` (3 columns × 2 rows, titles above each frame, 1944x904) `d5a5a8afb35b7e272e297bd3eb20efd280513607efeecbc3bc2ef30849149b2f`
