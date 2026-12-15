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
- hw-*, hw2-*: Heartwood Medium fights (fixture seed). hw2-head: a kill, Level 2, the ring and the cleared disc. No gem and no toast appeared in them (see below).
- strips: m-strip-{main,head}-{low,medium,high}.jpg, 6 fps contact sheets from the 12 fps clips, 8 s to 14 s, the kill and the beat.
- sheet-before-after.png: pairs, left = before, right = after.

What is NOT here: a Heartwood frame with the gem and the "Found {name}" toast. A Heartwood defeat only rolls a find (12.5 percent base chance, pity after 8 misses, loot_drops.rs); the Heartwood kills I shot (about 6 across 4 sessions) rolled no find, so there was no gem. I did not seed or edit any save to force one.
