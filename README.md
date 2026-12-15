# FIGHT-END-1 stills (PR #1430), evidence only

AFTER = head 8fee633d34805fea609a48ae1c8c444ee886e83f (tree a9bce0e81ebcd7f777ca9a3780ea3d3b2e62dce6). BEFORE = main da5a651bb2ef97840a1b3f80a4d8aa5666ada426.
Real client, debug build with debug info stripped (objcopy --strip-debug), rustc 1.100.0, shared target /workspace/fd1-target, Xvfb + lavapipe 1280x800, UI on, real xdotool clicks/keys/wheel, POWRUSH_* unset.
Stripped binary md5: head and main are listed in build-head.txt / build-main.txt (not committed). Driver: Lead's drive2.sh, copied as drive.sh (asset root and fixtures from each build's own checkout, own /tmp user dir, clip fps/width/crf set by env).
HUD: hud_preset classic in powrush_settings.json before boot (proven on the Esc -> HUD tab, frames *-99-hudtab: "HUD layout - Classic"); *-minimal runs use hud_preset minimal ("HUD layout - Minimal").
Seeds: fresh = empty user dir (Sanctuary yard). heartwood = tests/fixtures/f-book/data/*.json plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"} (a fixture save, not a played arrival). Graphics preset set in the same file (low, medium, high).
Fight script: walk w 5 + w 2 + w 1 to the foe, then left clicks at 640,520 every 0.7 s (strike); stills named k13-beam ... k20 are taken right after the 13th click.

Folders (jpg q90; *-fight.mp4 clips are not committed):
- f-{main,head}-{low,medium,high}: Sanctuary fight end. k13-beam..k20 (Level 2 column, kill, gem, glow), after-1s, after-2s, step1, pickup, pickup2, toast, after-9s, after-9s-out, 99-hudtab.
- f-{main,head}-medium-minimal: the same in Minimal.
- f2-head-high: a second High run (normal camera after the kill; p0/p3/p6, k12..k26, after-2s, after-9s).
- fi-head-medium: a gem left alone (idle-8s ... idle-23s; the gem is gone by about 20.5 s).
- rm-head-medium: reduced_motion true (settings JSON written before boot; no other change).
- hw-*, hw2-*: Heartwood Medium fights (fixture seed). hw2-head: a kill, Level 2, the ring and the cleared disc. (no find rolled in them).
- strips: m-strip-{main,head}-{low,medium,high}.jpg, 6 fps contact sheets from the 12 fps clips, 8 s to 14 s, the kill and the beat.
- sheet-before-after.png: pairs, left = before, right = after.

What was missing in the first push (a Heartwood gem and toast) is now in hw8-s12, see the (e) section below.


## (e) Heartwood Medium: kill, gem, toast (added after Core's ruling, comment 7745956584)

Head 8fee633d (binary built from the PR head, same as every other frame). Save: ONE persistent Heartwood save, the f-book fixture copied once plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"}, then reused for 12 sessions of about 4 minutes each (drive3.sh keeps the user dir; only powrush_settings.json is rewritten per session for the preset and hud_preset classic). powrush_finds.json and every other save file were never edited by hand; the game wrote them.
Medium preset, Classic. Real keys and clicks; Lead's fight script (walk to the foe, left click at 640,520); hero walks forward-left onto the gem (w+a, then a few steps).

Finds file after each session (finds-progress.txt): dry 2, 3, 4, 5, 5, 5, 6, 7, 7, 8, 8, then in session 12 the find "Yard-Worn Tend Hook". powrush_finds.json.bak shows dry 8 right before it landed.
Kill count: 8 defeats counted by the dry count (sessions 1 to 10; sessions 5, 6, 9 and 11 had no defeat), then session 12: a defeat at dry 8 that did NOT land a find (the strip m-strip-head-heartwood-earlier-kill-no-find.jpg; dry was already capped at 8, so the file did not change), then the landing defeat. That is 10 defeats in all. Pity at dry 8 did not land on the first defeat at 8; I did not trace why.

Frames, folder hw8-s12/ (session 12):
- hw8-s12-g00: the landing kill just after it: purple body and gold ring on the ground, the loot glow disc under it, the gem already above it (the hero stands to its right).
- hw8-s12-g01 to g06: the gem hovering past the glow, the hero walking toward it (the camera follows the hero).
- hw8-s12-g07: the toast "Found Yard-Worn Tend Hook" top-centre, the glow gone, the amber cleared disc left.
- hw8-s12-toast, -later, -gone: the same toast, 3 s later, and 11 s later.
- m-strip-head-heartwood-kill-gem.jpg: 6 fps strip of the landing kill (the purple body sinking, the ring spreading, the glow and gem appearing, the gem leaving frame as the hero walks).
- sheet-e-heartwood.png: g00, g02, g05, g06, g07, toast.
The gem lands at the fight home (-18, -18) plus 1.6 m (about 2.2 m from home), more than 25 m from the Lip pond (8, 0, r 2) and the three ward posts (8,4), (11,0), (8,-4); the pond and posts are not in these frames (the camera follows the hero). Before in Heartwood: hw2-main-medium (the kill, no beat, no gem), shot on main da5a651b.
