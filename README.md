# NET-PREDICT-PERSIST-1 r1 — Hands live-client stills (PR #1488, Merge 95)

## Pins
- Head: `87472fff7e3371f9b45a0c5179a23771b9279c41` (`origin/net-predict-persist-1`)
- Base / single parent: `bfa88cdfe4730eb79f641dd5f071011f90ae72d8`
- Tree: `9de1870b6793cd165f08dfd1c3702863d03b5acc`
- Patch-id (stable): `266e140480d86901743e2357a22003516a251c2a`
- Diff: 4 files, +1,338/−0 (`shared/net_predict_persist.rs` +1,278, `client/src/net_predict_persist.rs` +57, `shared/lib.rs` +1, `client/src/lib.rs` +2); 0 deleted, 0 new `#[allow(`, 0 `"Satchel"`, 0 socket/listener lines, 0 trailers, `git diff --check` clean
- `SQUASH.txt` sha256 `937c2eef9c7535406330d090207ba2b85a3b414dd5dce0307219e617cfde3ccc` = sha256 of PR #1488 title + blank line + body + trailing newline; title and body match verbatim
- `rustfmt --edition 2021 --check shared/net_predict_persist.rs client/src/net_predict_persist.rs`: exit 0
- Binary: `powrush-client` debug, sha256 `9ccaf3fa87abd83ccb746bfb48b652df5da782943472eafe8d0ed32a6a95e2cb`
- `strings`: "powrush.sim.v1" 1, "NetPredictPersistPlugin" 60, "NetPredictPersistContract" 223

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target, -j2)
- `cargo clippy -p shared --lib --tests --no-deps -j2`: exit 0, 0 errors; shared lib 16 warnings, lib test 119 (13 duplicates); 0 diagnostics in net_predict_persist.rs
- `cargo clippy -p powrush-client --lib --tests --no-deps -j2`: exit 0, 0 errors; client lib 611 (15 duplicates), lib test 997 (518 duplicates); 0 diagnostics in net_predict_persist.rs
- `cargo test -p shared --lib`: 1,096/0/0
- `cargo test -p shared --lib net_predict_persist:: -- --test-threads=16` x3: 10/0/0 each
- `cargo test -p powrush-client --lib net_predict_persist::` x3: 1/0/0 each
- client lib, env -u POWRUSH_AUDIO -u POWRUSH_HUD -u POWRUSH_SEED: 3,584/0/4
- client lib, POWRUSH_AUDIO=on: 3,584/0/4
- `cargo test --workspace`: 4,718/0/4

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan, `POWRUSH_NET=off`, SEED=none, Graphics Medium, real built client.
Isolated HOME + `POWRUSH_USER_DIR` per run: `/tmp/hands-npp1-r1-classic/.local/share/powrush`, `/tmp/hands-npp1-r1-minimal/.local/share/powrush`. 01 comes from the earlier Classic probe run `/tmp/hands-npp1-r1-probe/.local/share/powrush` (same binary, same seeds).

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}`
- `powrush_settings.json` with `"hud_preset": "classic"` (Classic) / `"minimal"` (Minimal)

Each still is the highest-detail frame of a 10-frame x11grab burst, because the Xvfb capture sometimes returns a blank clear-colour frame.

## Live actions
- 01: Classic Title at boot, before Play. In the final Classic run the title burst was blank, so 01 is the pre-Play Title frame from the earlier Classic probe run (same binary sha256, same three seeded files, taken before any Play input).
- 02: Classic, click `Play — first Hands`, then yard.
- 03: Minimal, click `Play — first Hands`, then yard.
- 04: Minimal, `Esc` opens pause, then click the `HUD` tab.
- Note: a `1` key press/hold on Title did not leave Title in these runs, so Play was entered by clicking the Play button.

## Stills
| File | Content |
|---|---|
| `01-classic-title-online-grey.png` | Classic Title menu; `Online — off (no listen)` greyed out |
| `02-classic-yard.png` | Classic HUD Sanctuary yard, spawn X 0.0 Z 0.0; right rail 4 chips (Aim, Group, Command, War & Endgame); no new UI |
| `03-minimal-yard.png` | Minimal-preset Sanctuary yard, spawn X 0.0 Z 0.0; no new UI |
| `04-minimal-esc-hud-tab.png` | Minimal, Esc pause on HUD tab: "HUD layout · Minimal"; "Online — off (no listen)" greyed |
| `sheet-2x2.png` | labelled 2x2 contact sheet |

All 4 PNGs are 1280x800 and non-blank (luminance stddev 21–54).

## Sockets and persistence
- `ss -lntup` sampled at boot, at each shot and at end: no listener owned by powrush-client.
- The client holds 2 socket fds; neither appears in `/proc/<pid>/net/tcp`, `tcp6`, `udp` or `udp6` (not TCP/UDP sockets).
- No `powrush_net_sim*` file written in HOME / POWRUSH_USER_DIR in any run.

## Logs
`classic.client.log`: 0 panics / 0 ERROR. `minimal.client.log`: 0 panics / 0 ERROR. Probe run used for 01: 0 panics / 0 ERROR. Startup WARN lines only (XSETTINGS, software adapter, XRandR 0mm, fog waits for camera).

## sha256
- `01-classic-title-online-grey.png` sha256 `70d85792d5f0a500ae9a2bf4982bff33bcd25d27418cec2fc7417e4542ef81ac`
- `02-classic-yard.png` sha256 `59f842aa94a6182b1918f32756c51b4cc26eeaeef13c27ca9385fa7bd1fa795d`
- `03-minimal-yard.png` sha256 `3b951b0834c0dd02eaad56881391ac5192bd1936800b777a294069699e291ba8`
- `04-minimal-esc-hud-tab.png` sha256 `2fd830eb30e720f5f1930f7e45b7bdef877f43fb0414b4c8f542d232c2e90505`
- `sheet-2x2.png` sha256 `68ca55ed67357f9683986b3ea6c29eb0fb3ae412de8db0e1b1caace7ba8a488b`
