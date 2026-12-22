# AIM-ASSIST-1 r1 — Hands real-client stills (PR #1480, Phase B Card 7)

## Pins
- Head: `c6dd41397c5c120c95e84e2d3eaaaf6375994b9c` (`origin/aim-assist-1`)
- Base: `5822a8f036fc1bfd01a63d924937cbaf5d007b5b` (`origin/main`)
- Tree: `80c076675c97c1a237b0d5be36b5d68afe6793c7`
- Patch-id (`git patch-id --stable`): `0f757d8ee48c8910b7f0b6a76ff13a5dd026edb0`
- Numstat: 6 files, +1,370 / −5
- Binary: `powrush-client` debug, sha256 `aa56d4ae27346ff75e5605e58beb12e890233f55503c85970dbc7e113c5f2306`; `strings` contains `powrush_aim_assist.json`, `[;] Aim: `, `Aim Assist`

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target)
- `cargo test -p powrush-client --lib aim_assist:: -- --test-threads=16` x3: 25/0/0 each
- same with `POWRUSH_AUDIO=on`: 25/0/0
- `cargo test -j2 -p powrush-client --lib` (unset): 3,514/0/4
- `cargo test -j2 --workspace` (unset): client lib 3,514/0/4, workspace 4,638/0/4
- `POWRUSH_AUDIO=on cargo test -j2 --workspace`: first run FAILED 3,513/1/4 on `living_ecology::tests::yr1_no_rig_wears_the_sapling_leaf_or_bark` (not touched by this PR); rerun passed, client lib 3,514/0/4, workspace 4,638/0/4. The single test alone passed 3/3 unset and 3/3 audio=on.
- `cargo clippy -p powrush-client --lib --tests --no-deps`: exit 0, 0 errors, 0 diagnostics in `client/src/aim_assist.rs`

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan (`LIBGL_ALWAYS_SOFTWARE=1`, `VK_ICD_FILENAMES=lvp_icd.json`), Graphics Medium, real built client. Isolated HOME + `POWRUSH_USER_DIR` per preset: `/tmp/hands-aa1-classic`, `/tmp/hands-aa1-minimal`. SEED=none.

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` copied from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}` (skip intro)
- `powrush_settings.json` with `"hud_preset": "classic"` / `"minimal"`

No aim-assist state was seeded: `powrush_aim_assist.json` did not exist before boot and was written only by the client after real `;` presses.

## Default level note
On keyboard and mouse the default level is **Light** (`aim_assist.rs`: "Default `Light` on keyboard and mouse, `Standard` on controller"); `;` cycles Off → Light → Standard → Off. So the Standard ring shots (01, 04) were reached with one real `;` press from the Light default, then the 4 s selector was allowed to close.

## Route
- Classic: `1` Play → hold `W` 3 s north to the Sanctuary Prowler (Z ≈ −11) → `;` (Standard) → wait → `01` → `;` `;` (Off, Light) → `02` → `;` `;` (Standard, Off) → `03` → Esc → click HUD tab.
- Minimal: `1` Play → hold `W` 3 s → `;` (Standard) → wait → `04` → `;` `;` (Off, Light) → `05` → Esc → click HUD tab → `06`.

## Stills
| File | Content |
|---|---|
| `01-classic-assist-ring.png` | Classic, Standard: gold ground ring on the Prowler + thin gold aim line, `[;] Aim: Standard · KBM` under `[X] Codex` |
| `02-classic-selector-light.png` | Classic, Aim Assist selector with Light highlighted, `[;] Aim: Light · KBM` |
| `03-classic-off-manual.png` | Classic, selector with Off highlighted, `[;] Aim: Off · KBM`, no gold ring/line on the Prowler |
| `04-minimal-assist-ring.png` | Minimal, Standard: gold ring + aim line, `[;] Aim: Standard · KBM` |
| `05-minimal-selector.png` | Minimal, selector open with Light highlighted, `[;] Aim: Light · KBM` |
| `06-esc-hud-minimal.png` | Minimal, Esc pause menu HUD tab: "HUD layout · Minimal", "Online — off (no listen)" grey |
| `sheet-2x3.png` | labelled 2x3 contact sheet |

## powrush_aim_assist.json written by the client
- Classic: after `;` #1 `{"v":1,"level":"standard"}`, after #3 `{"v":1,"level":"light"}`, after #5 and at exit `{"v":1,"level":"off"}`
- Minimal: after `;` #1 `{"v":1,"level":"standard"}`, after #3 and at exit `{"v":1,"level":"light"}`

Logs: `aa1-classic.log` 0 panics / 0 ERROR; `aa1-minimal.log` 0 panics / 0 ERROR (only two startup WARN lines mentioning "error": XSETTINGS and software-rendering adapter).
