# COMBAT-BARS-1 stills (PR #1424)

Head `dde0133a3c4131d877d5a8cefe81a3445df1e2e9` (tree d32e3815). Before frames: main `962757cd9798376c7133e50392a5bc5164b17ebe`.
Never part of the commit tree.

- Build: debug (dev profile, CARGO_PROFILE_DEV_DEBUG=0), rustc 1.100.0, POWRUSH_* unset. `cargo build -p powrush-client` in /workspace/cook/cb1 (head) and /workspace/cook/cb1-main (main).
  - head binary md5 `ce8a13ba5ed88a80500b86c4e8f3d54a` (powrush-client.d lists combat_bars.rs)
  - main binary md5 `856b6310ebcbb2e768549ed419845513`
- Rig: Xvfb 1280x800x24, lavapipe (Vulkan), POWRUSH_NET=off. Real keys and clicks by xdotool. Each still is its own single x11grab frame (no video frames). JPEG q88.
- Every run is a fresh user dir (mktemp) with only powrush_settings.json:
  `{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"<low|medium|high>","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"<classic|minimal|management>"}`
  The touch-stick runs also set the existing setting `"on_screen_sticks":"on"`. No scratch key was used. No code was changed.
- Fight path (Lead's angles, tools a-fight.txt): Class, Save character, Play; Esc, HUD tab (shot 0), Esc; hold W 3.5 s (approach), 1.2 s, 0.6 s (at foe); then left click at (640,520) once per strike with a still after each strike; after the foe falls, hold S 6 s, wait 8 s (shot 4).
- The HUD layout is proven by the Esc → HUD tab still at the start of each run ("HUD layout · Classic", "· Minimal", "· Management").

| file | build | preset | HUD | what it shows |
|---|---|---|---|---|
| a-low-* / a-med-* / a-high-* | head | Low/Medium/High | Classic | 0 HUD tab, 1 approach "You 200 / 200" + plate, 2 hit (Hit Prowler 8 right of plate, Took 15 and +10 XP left of hero), 3 bar low, 4 foe defeated, more than 7 s after the last hurt, bar gone |
| a-high-3-bar-low | head | High | Classic | a second High run (strikes paused for 15 s so the foe hits more): "You 20 / 200" |
| b-min-* | head | Medium | Minimal | HUD tab "HUD layout · Minimal", approach, hit. The bar shows in Minimal |
| c-h-1 | head | Medium | Classic | after the first H: "Hidden. Press H to show it again." toast up, "Took 15" landing, both bars up |
| c-h-2 | head | Medium | Classic | after the second H: guidance back, both bars up |
| d-* | main 962757cd | Low/Medium/High | Classic | the same scenes on main: old plate, floats on the chest, no bar |
| e-low / e-high | head | Low / High | Classic | at the foe: the plate sits just above the hero's head and does not cover it |
| g-mgmt-* | head | Medium | Management | HUD tab, then a hit: the bar bottom left, the pulse bottom right |
| g-*-touch-sticks | head | Medium | Management / Classic | on_screen_sticks on: the touch stick pad sits bottom left, and the bar's label overlaps its lower edge |

Not shot: f) Heartwood (the Places row needs Settled plus the book, which a fresh save does not have. The repo's f-book fixture with hex_current heartwood landed in Sanctuary after character creation). h) Sworn (no existing setting sets a tier; Sworn needs total level 15 and a clear here).
No tree people: hero (blue top, dark shorts), yard NPCs, and the purple prowler. No leaf, bark, green or jade on any body.

Sources (raw name to file):
- a-low-0-hudtab-classic.jpg ← card-low-00-hudtab
- a-low-1-approach.jpg ← card-low-01-approach
- a-low-2-hit.jpg ← card-low-h02
- a-low-3-bar-low.jpg ← card-low-h13
- a-low-4-bar-gone.jpg ← card-low-r2-gone
- a-med-0-hudtab-classic.jpg ← card-medium-00-hudtab
- a-med-1-approach.jpg ← card-medium-01-approach
- a-med-2-hit.jpg ← card-medium-h04
- a-med-3-bar-low.jpg ← card-medium-h14
- a-med-4-bar-gone.jpg ← card-medium-r2-gone
- a-high-0-hudtab-classic.jpg ← card-high-00-hudtab
- a-high-1-approach.jpg ← card-high-01-approach
- a-high-2-hit.jpg ← card-high-h03
- a-high-3-bar-low.jpg ← card-high3-h07
- a-high-4-bar-gone.jpg ← card-high-r2-gone
- b-min-0-hudtab-minimal.jpg ← minimal-medium-00-hudtab
- b-min-1-approach.jpg ← minimal-medium-01-approach
- b-min-2-hit.jpg ← minimal-medium-h02
- c-h-1-toast-took15.jpg ← hkey2-medium-k1-04
- c-h-2-second-h.jpg ← hkey2-medium-k2b
- d-low-1-approach.jpg ← main-low-01-approach
- d-low-2-hit.jpg ← main-low-h02
- d-low-3-later.jpg ← main-low-h13
- d-low-4-after.jpg ← main-low-r2-gone
- d-med-1-approach.jpg ← main-medium-01-approach
- d-med-2-hit.jpg ← main-medium-h04
- d-med-3-later.jpg ← main-medium-h14
- d-med-4-after.jpg ← main-medium-r2-gone
- d-high-1-approach.jpg ← main-high-01-approach
- d-high-2-hit.jpg ← main-high-h03
- d-high-3-later.jpg ← main-high-h12
- d-high-4-after.jpg ← main-high-r2-gone
- e-low-plate-clear.jpg ← card-low-03-at-foe
- e-high-plate-clear.jpg ← card-high-03-at-foe
- g-mgmt-0-hudtab.jpg ← mgmt-medium-00-hudtab
- g-mgmt-1-hit.jpg ← mgmt-medium-h02
- g-mgmt-2-touch-sticks.jpg ← sticks-mgmt-medium-h03
- g-classic-touch-sticks.jpg ← sticks-classic-medium-h03
