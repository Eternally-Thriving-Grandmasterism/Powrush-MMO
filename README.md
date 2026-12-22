# UI-MODAL-ESC-1 r1 — Hands Phase 2 stills (PR #1490, Merge 97)

## Pins
- Head: `389e609a03e624f517adf5d8be819c7264372d72` (`origin/ui-modal-esc-1`)
- Base / single parent: `55e91e20b46022784d0865c468646bfb69f3201d` (`origin/main`)
- Tree: `51507f54722ad706a7d3d04cf599b756988e4df5`
- Patch-id (stable): `bfd325d99d74481f10d61478cdcb733ad386d085`
- 6 files, +658/−65: `endgame_loop.rs` +7/−4, `guild_command_deck.rs` +13/−6, `guild_group.rs` +12/−9, `lib.rs` +2/−0, `ui_modal_esc.rs` +530/−0 (new), `world_stream_lod.rs` +94/−46 (all under `client/src/`)
- 0 new `#[allow(`, 0 trailers, `git diff --check` clean, 0 added "Satchel", 0 added socket/listener lines
- rustfmt 1.100.0 `--check`: `endgame_loop.rs`, `guild_command_deck.rs`, `guild_group.rs`, `ui_modal_esc.rs`, `world_stream_lod.rs` clean. `lib.rs` has 18 pre-existing rustfmt hunks (module ordering), the same 18 on base; the 2 added lines are unchanged by rustfmt.

## Build and tests (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target, -j2)
- `cargo clippy -p powrush-client --lib --tests`: exit 0, 0 errors. Touched files: 0 warnings in the 5 non-lib files; `lib.rs` has 8 pre-existing warnings (1 never-read field at :172, 7 constant assertions), none on the added lines.
- `cargo test -p powrush-client --lib ui_modal_esc::` ×3: 7 passed / 0 failed / 0 ignored each
- `cargo test -p powrush-client --lib world_stream_lod::`: 11 / 0 / 0
- `cargo test -p powrush-client --lib` (unset): 3591 / 0 / 4
- `POWRUSH_AUDIO=on cargo test -p powrush-client --lib`: 3591 / 0 / 4
- `cargo test --workspace`: 9 suites, 4725 passed / 0 failed / 4 ignored
- Binary `/workspace/fd1-target/debug/powrush-client`: sha256 `f6b4d4aa07a3fa0ebd9d073f4ab11f022bad3b1c8e48933988a71900c2e4ea9f`; strings: "Horizon & Region Survey" 1, "Charter seal marks your banner's tradition. Guild, Corporation, Clan and Gang hold equal standing across the Reach." 1, "Vista Detail" 4

## Stills
Live client on Hands Xvfb `:291` (1280x800), lavapipe, `POWRUSH_NET=off`. Each run used an isolated `POWRUSH_USER_DIR` seeded with `powrush_persona.json`, `powrush_racial_intro.json` and `powrush_settings.json`.
Seed note: the settings were seeded with `"hud_preset": "Classic"` and `"hud_preset": "Minimal"` as asked. `canonical_hud_preset` lowercases the value on load, so these resolve to classic and minimal. The HUD tab in still 06 reads "HUD layout · Minimal".
Entered play with Continue/"Play" on the title, then keys as below.

| File | Setup | What it shows |
|---|---|---|
| `01-classic-worldmap-over-inventory.png` | Classic: `I`, then `Y` | World Map · Sanctuary open alone; Inventory closed |
| `02-classic-esc-closes-vance-no-pause.png` | Classic: `E` at Warden Vance, then `Esc` | Dialogue closed; yard with no pause plate |
| `03-classic-horizon-survey.png` | Classic: `/` | "Horizon & Region Survey", "Vista Detail", Habitats/Horizons line naming Crystal Spires, Verdant Heartwood and The Threshold Horizon |
| `04-classic-group-charter.png` | Classic: `'`, `Tab`, `Tab` | Charter & Treasury: "Charter seal marks your banner's tradition. Guild, Corporation, Clan and Gang hold equal standing across the Reach." |
| `05-minimal-horizon-survey.png` | Minimal: `/` | Horizon & Region Survey renders cleanly |
| `06-minimal-esc-pause.png` | Minimal: `Esc` closes `/`, `Esc` on empty yard, HUD tab | Pause plate on the HUD tab, "HUD layout · Minimal" |

## Logs and sockets
- Client logs (classic, minimal, plus 2 probe runs): 0 panics, 0 ERROR. 4 WARN per run, all startup environment warnings (XSETTINGS, software adapter, XRandR 0mm, fog waits for camera).
- Socket monitor every 2 s: client held 2 socket fds, 0 matched TCP/UDP sockets in its net tables, 0 powrush listeners in `ss -lntup`. No `powrush_net_sim` files written.

## sha256
- `01-classic-worldmap-over-inventory.png` `c082c0064bd39b27a3062add06de22a4fd6aab2401804ddef96d70ee4e13ce3a`
- `02-classic-esc-closes-vance-no-pause.png` `bb3791d9b50f6e723ae25a96ece7be51c550eec669afc3c7cb35fefc6c8ddeea`
- `03-classic-horizon-survey.png` `d0ac2b59338b5edd6f88328027497869086b17aeabb2225274cc1f3987a9b8ec`
- `04-classic-group-charter.png` `77204206f68deaad4e112c7cf1c003df7c8b512b94aa5e812db8020fa856a333`
- `05-minimal-horizon-survey.png` `2afcc4f85987cf3f2975aedc304986089e2f0148d50dc6b569e8fca77bfe3f5f`
- `06-minimal-esc-pause.png` `641ef36acd3679e9457981d86c8bc12fd481d31058cc928288525d02ac3d6ae7`
- `sheet-2x3.png` (3 columns × 2 rows, 1944x816) `b94a4b9bd1cbf4df8942b7d1204b1b6505ca413481425fb7ea85c640b028dc03`
