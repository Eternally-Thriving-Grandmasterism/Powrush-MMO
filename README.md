# SENTRY-FIGHT-1 (#1437) stills · head f9824ce12858a10a2649193eb1842b678863c07a · before = main 1c7acd6e609ba0c3f56bf3f7c3c679b18a847ab1

Hands (Bot 1). Not in the PR commit. Real client, UI on, 1280x800, Xvfb (own display :256) + lavapipe (VK_ICD lvp_icd.json, WGPU_BACKEND=vulkan), real xdotool keys and clicks.

## Build
- `cargo build -j2 -p powrush-client --bin powrush-client` (dev profile, debug info stripped with objcopy), shared target /workspace/fd1-target, rustc 1.100.0, POWRUSH_* unset.
- head binary md5 `e82744964f8242e0ae7f1289845cbbe3` (has the `any_foe_in_reach` / `plate_on_sentry` symbols); main binary md5 `e8a30028c225f735dc3a08594fd15f73` (has neither).

## Environment, settings and saves
- **All POWRUSH_* unset** for the client (`<run>.powrush_env_count` = 0 in every run). The save dir is a fresh empty `XDG_DATA_HOME` per run (the client's default OS user-data path, `$XDG_DATA_HOME/powrush`), not POWRUSH_USER_DIR.
- `powrush_settings.json` written before boot: `{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"<low|medium|high>","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"<classic|minimal>"}`.
- **Heartwood runs (a-*, c-*) start from a FIXTURE SAVE, not a played arrival:** the committed f-book fixture (`tests/fixtures/f-book/data/*.json`) copied into the save dir, plus `powrush_hex_current.json` = `{"v":1,"hex_id":"heartwood"}` (Core's ruling, 9:52 AM ET). Nothing else is seeded or edited. Everything after boot is organic play: title clicks, then S held 0.6 s per step toward the Threshold Sentry (6 steps at Low and Medium, 10 at High; the hero stops against the Sentry), then left clicks to strike, then W to step back out of reach.
- **Yard runs (h-*) are fresh**: no fixture, no seed; organic walk to the Prowler and strike it down.
- Every run ends on Esc → HUD tab ("HUD layout · Classic/Minimal", `*-99-hudtab.jpg`) and Comfort tab ("Graphics · Low/Medium/High", `*-99-comfort.jpg`). All 10 runs read the expected preset.

## Runs (stills/<run>/)
| run | build | Graphics | HUD | start |
|---|---|---|---|---|
| a-main-low / a-head-low | main / head | Low | Classic | fixture (Heartwood) |
| a-main-medium / a-head-medium | main / head | Medium | Classic | fixture (Heartwood) |
| a-main-high / a-head-high | main / head | High | Classic | fixture (Heartwood) |
| c-main-medium-minimal / c-head-medium-minimal | main / head | Medium | Minimal | fixture (Heartwood) |
| h-main-medium / h-head-medium | main / head | Medium | Classic | fresh (yard) |

## Frames (hero standing against the Sentry, within its reach, in every 02-reach frame)
- **a** (`a-<build>-<preset>-02-reach`, Low/Medium/High, Classic). After: no bottom prompt; tip "Strike: click, trigger or 1" / "2 Plate · 3 Wall"; plate "Threshold Sentry", red bar, "Click or 1 to strike". Before: bottom prompt "Walk to a glow", no tip, no plate. Crops in `crops/`.
- **b** (Medium, Classic): card "Heartwood" / "Answer the muster beacon · J Goals" in the reach on the head (`a-head-medium-02-reach`), no " · Walk to a glow"; the same card before (`a-main-medium-02-reach`).
- **c** (Minimal, Medium): `c-head-medium-minimal-02-reach` tip in the action-bar slot, plate over the Sentry, no bottom prompt, HUD tab "Minimal". Before `c-main-medium-minimal-02-reach`: "Walk to a glow", no plate. **No Now card shows in Minimal in Heartwood on either build** (ClimateState is the last occupant of Minimal's yielding EDGE_STATUS anchor; same on main), so the card's first line can't be read in Minimal. No dead copy seen.
- **d** (Medium, head): `a-head-medium-02-reach` "Click or 1 to strike" under the plate; after the first click `d1a`/`d1b` the line is gone and the bar shows; the bar's red length drops on each hit: 116 → 110 → 106 → 102 → 96 → 92 px (02-reach, d1b … d5b), so the strikes land. The hero takes "Took 25" from the Sentry's shot meanwhile.
- **e** (if easy, head Medium/Low): `a-head-medium-e1` one W step out of reach: "Walk to a glow" is back, the tip is gone (the plate stays, within 14 m).
- **h** (if easy, Medium, yard): plate "Prowler", "Click or 1 to strike" and the tip read the same on head and main (`h-*-02-reach`); after the kill both show "Walk to the find".
- **g**: no leaf, bark, green or jade on the hero, the Prowler, the Sentry or the townsfolk in any frame.
- **f, i, j**: not shot.

## Timing
`<run>.times` gives the Unix time of each shot; `<run>.session.json` is the session saved at exit; `<run>.userdir.txt` lists the save dir at exit.
An exploratory head run (e0, Medium) used only to find the step count is not part of the evidence.
