# CAMERA-CO-1 stills (PR #1425)

Head `be8fbab7545928415008fe940f59b15117a95b62` (tree dbda8eeb). Before frames: main `f7bbcf57860d5817f2be1384567b3bea50c307e6`. These files are never in the commit tree.

- **Build:** debug (dev profile, CARGO_PROFILE_DEV_DEBUG=0), rustc 1.100.0, POWRUSH_* unset, `cargo build -p powrush-client`.
  - head binary md5 `a6afa5ec5d13f214a0a1c14f46a75d80` (built in /workspace/cook/cc1 at be8fbab7)
  - main binary md5 `ce8a13ba5ed88a80500b86c4e8f3d54a` (built in a worktree at f7bbcf57; the same md5 as the COMBAT-BARS-1 head build, tree d32e3815)
- **Rig:** Xvfb 1280x800x24, lavapipe, POWRUSH_NET=off. Real keys, clicks, right-drag and wheel by xdotool. Each still is a single x11grab frame, saved as JPEG q88. No scratch key and no code change.
- **Fresh user dir per run.** Only powrush_settings.json is written: `{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"<preset>","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"<classic|minimal|management>"}`. The touch runs add the existing `"on_screen_sticks":"on"`.
- **Path (Lead's):** Class, Save character, Play. Then: yard still (f); Esc, HUD tab still, Esc. Then hold W 3.5 s (approach), 1.2 s, 0.6 s (at foe). Then one left click per strike at (640,520), with a still after each.
- **HUD layout:** proven on the Esc → HUD tab ("HUD layout · Classic", "· Minimal", "· Management").

| file | build | preset | HUD | setup |
|---|---|---|---|---|
| a-* | main | L/M/H | Classic | approach, at foe, hit (strike 4 at Low, 7 at Medium, 5 at High), later (strike 10) |
| b-* | head | L/M/H | Classic | the same frames |
| f-* | main and head | L/M/H | Classic | the yard right after Play, before any step |
| c-* | head | Medium | Classic / Minimal | HUD tab, approach, hit |
| d-1 | head | Medium | Classic | at the foe after 2 strikes, right-drag 300 px: the foe at the hero's side |
| d-2 | head | Medium | Classic | 12 wheel-out notches (clamped at 16 m), taken after a 175 px upward drag |
| d-3 | head | Medium | Classic | from default: K on and off, 5 wheel-in notches, right-drag 175 px up: sky and mountains back, the hero closer than the old 6.8 m |
| d-4 | head | Medium | Classic | K close-up from default |
| e-* | head | Medium | Classic | after 2 strikes, A/D walks: the foe right of the hero (e-1) and left (e-2) |
| g-1/g-3 | head | Medium | Classic / Management | on_screen_sticks on: the bar sits above the stick zone |
| g-2/g-4 | head | Medium | Classic / Management | sticks off: the bar at the bottom |
| h-* | head | Medium | Classic / Minimal | 2 strikes, then no strikes, a still every ~1 s until defeat. The stills are just before (You 5 / 200) and just after the wake (You 200 / 200) |

**Not shot**
- i) Heartwood: the pause Places row needs Settled plus the book; a fresh save has neither. In COMBAT-BARS-1 the repo's f-book fixture landed in Sanctuary.
- j) Tree crown: one try walking left past the spawn trees met no crown (raw tree-medium, not kept).

**No tree people** in any frame: the hero, the yard NPCs, and the purple prowler. On a hit the prowler flashes gold-tan for a moment (seen in d-1 and some raw hit stills); that is the hit flash, not a body material.

Sources:
- a-low-1-approach.jpg ← main-low-01-approach
- a-low-2-at-foe.jpg ← main-low-03-at-foe
- a-low-3-hit.jpg ← main-low-h04
- a-low-4-later.jpg ← main-low-h10
- f-low-before-yard.jpg ← main-low-00b-yard
- a-med-1-approach.jpg ← main-medium-01-approach
- a-med-2-at-foe.jpg ← main-medium-03-at-foe
- a-med-3-hit.jpg ← main-medium-h07
- a-med-4-later.jpg ← main-medium-h10
- f-med-before-yard.jpg ← main-medium-00b-yard
- a-high-1-approach.jpg ← main-high-01-approach
- a-high-2-at-foe.jpg ← main-high-03-at-foe
- a-high-3-hit.jpg ← main-high-h05
- a-high-4-later.jpg ← main-high-h10
- f-high-before-yard.jpg ← main-high-00b-yard
- b-low-1-approach.jpg ← head-low-01-approach
- b-low-2-at-foe.jpg ← head-low-03-at-foe
- b-low-3-hit.jpg ← head-low-h04
- b-low-4-later.jpg ← head-low-h10
- f-low-after-yard.jpg ← head-low-00b-yard
- b-med-1-approach.jpg ← head-medium-01-approach
- b-med-2-at-foe.jpg ← head-medium-03-at-foe
- b-med-3-hit.jpg ← head-medium-h07
- b-med-4-later.jpg ← head-medium-h10
- f-med-after-yard.jpg ← head-medium-00b-yard
- b-high-1-approach.jpg ← head-high-01-approach
- b-high-2-at-foe.jpg ← head-high-03-at-foe
- b-high-3-hit.jpg ← head-high-h05
- b-high-4-later.jpg ← head-high-h10
- f-high-after-yard.jpg ← head-high-00b-yard
- c-classic-0-hudtab.jpg ← head-medium-00-hudtab
- c-minimal-0-hudtab.jpg ← minimal-medium-00-hudtab
- c-minimal-1-approach.jpg ← minimal-medium-01-approach
- c-minimal-2-hit.jpg ← minimal-medium-h03
- d-1-drag-side.jpg ← orbit-medium-d1-drag-side
- d-2-wheel-out-16m.jpg ← orbit2-medium-d2b-wheelout
- d-3-near-old-look.jpg ← orbit2-medium-d3-oldlook
- d-4-k-close-up.jpg ← orbit2-medium-d4-k-close
- e-1-foe-right.jpg ← circle-medium-e4
- e-2-foe-left.jpg ← circle-medium-e6
- g-1-classic-sticks-on.jpg ← sticks-classic-medium-h03
- g-2-classic-sticks-off.jpg ← head-medium-h05
- g-3-mgmt-sticks-on.jpg ← sticks-mgmt-medium-h03
- g-4-mgmt-sticks-off.jpg ← mgmt-medium-h03
- h-1-classic-before-defeat.jpg ← defeat-classic-q14
- h-2-classic-after-wake.jpg ← defeat-classic-q15
- h-3-minimal-before-defeat.jpg ← defeat-minimal-q14
- h-4-minimal-after-wake.jpg ← defeat-minimal-q15
