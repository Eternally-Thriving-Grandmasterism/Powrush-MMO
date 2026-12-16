# GEM-CALL-1 (#1436) stills · head c75477ce46d043049550a4816716d8e6b2a52072 · before = main 62033cbe438f6771c1b29c2d467f457e0ef58ce6

Hands (Bot 1). Not in the PR commit. Real client, UI on, 1280x800, Xvfb (own display :252) + lavapipe (VK_ICD lvp_icd.json, WGPU_BACKEND=vulkan), POWRUSH_NET=off, real xdotool keys and clicks.

## Build
- `cargo build -j2 -p powrush-client --bin powrush-client` (dev profile, debug info stripped with objcopy), shared target /workspace/fd1-target, rustc 1.100.0.
- head binary md5 `7025f4d91f80b6907d318c0cd90e2722` (contains "Walk to the find"); main binary md5 `10af29067d73a77d897da5e333dbfdc9` (does not).

## Settings and saves
- Each run starts from a fresh empty POWRUSH_USER_DIR with only `powrush_settings.json` written before boot: `{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"<low|medium|high>","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"<classic|minimal>"}`.
- **No fixture save in any run; every frame is organic play** (new character, walk to the yard Prowler, strike it down with left clicks, then walk or stand). No session seed. Seed: none (fresh). j (Heartwood) not shot, so the f-book fixture was not used.
- Every run ends on Esc → HUD tab ("HUD layout · Classic/Minimal", `*-99-hudtab.jpg`) and Comfort tab ("Graphics · Low/Medium/High", `*-99-comfort.jpg`). All 11 runs read the expected preset.

## Runs (stills/<run>/)
| run | build | Graphics | HUD |
|---|---|---|---|
| a-main-low / a-head-low | main / head | Low | Classic |
| a-main-medium / a-head-medium | main / head | Medium | Classic |
| a-main-high / a-head-high | main / head | High | Classic |
| c-main-medium-minimal / c-head-medium-minimal | main / head | Medium | Minimal |
| b-head-medium | head | Medium | Classic |
| x-head-medium (f) | head | Medium | Classic |
| h-head-medium (h) | head | Medium | Classic |

## Frames
- **a** (just after the first yard kill; Pulse "Prowler is down · +12 kill XP" on every run, gold gem in view):
  - Low: before `a-main-low-k14b` prompt "Walk to a glow"; after `a-head-low-k14b` "Walk to the find".
  - Medium: before `a-main-medium-k17a` "Walk to a glow"; after `a-head-medium-k17a` "Walk to the find".
  - High: before `a-main-high-p1` "Walk to a glow" (Level 2 toast also up); after `a-head-high-k16b` "Walk to the find".
  - Crops with the card, top line and prompt: `crops/`.
- **b** (head, Medium): `b-head-medium-b1a` call up with the gem; walked onto it with W; next frame `b1b` gem gone, prompt "Walk to a glow"; `b3a` Pulse "Found Neighbour's Mend Spindle".
- **c** (head, Minimal, Medium): `c-head-medium-minimal-k16b` prompt "Walk to the find" in the bottom-right slot, Pulse kill line, card top right "Sanctuary / Tend three glows" (no walk suffix), HUD tab "Minimal". Before `c-main-medium-minimal-k17a` "Walk to a glow". No dead copy seen in Minimal.
- **d** (Classic, Medium): card "Sanctuary / Tend three glows" while the call shows (`a-head-medium-k17a`), no " · Walk to a glow"; before (`a-main-medium-k17a`) the same card, because main's prompt says the walk line there.
- **f** (if easy, head, Medium): `x-head-medium-x00` call up; one H → `f2` Pulse "Hidden. Press H to show it again", prompt gone, gem still there.
- **h** (if easy, head, Medium): gem left alone, hero standing still. Call up through `t13` (about 18 s after the last blow's frame); at `t14` (about 19.4 s) the gem and the call are gone, prompt "Walk to a glow". Note: the Pulse then reads "Found Neighbour's Mend Spindle" although the hero did not walk onto the gem (the gem hovered about 1 m in front of him). That is outside this diff ("Found {name}" unchanged); flagged for Core.
- **g**: no leaf, bark, green or jade on the hero or the Prowler in any frame.
- **e, i, j**: not shot.

## Timing
`<run>.times` gives the Unix time of each shot; `<run>.session.json` is the session saved at exit.
