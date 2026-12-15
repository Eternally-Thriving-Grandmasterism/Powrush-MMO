# NEXT-GOAL-1 stills (PR #1431), evidence only

AFTER = head b3475e0349e08b39ebabf269f21c3166017bd29f (tree c994288e164e6d66c7a83270ec2b02cace4786fd). BEFORE = main 7ff0bfaa59a353db0cf615ff0801bef3aeade904 (tree a9bce0e81ebcd7f777ca9a3780ea3d3b2e62dce6).
Real client, debug build with debug info stripped (objcopy --strip-debug), rustc 1.100.0, shared target /workspace/fd1-target, Xvfb + lavapipe 1280x800, UI on, real xdotool clicks and keys, POWRUSH_* unset.
Stripped binary md5: head 910a8006b27809e1f97ee9c90f06d336, main 117b9ad1f848cb38e2d9c5ada5a9127a. Asset root and fixtures come from each build's own checkout; each run has its own /tmp user dir.
HUD layout: hud_preset classic in powrush_settings.json before boot (proof: *-99-hudtab, Esc then HUD tab, "HUD layout - Classic"); n-*-medium-minimal use hud_preset minimal ("HUD layout - Minimal"). Graphics preset (low, medium, high) is in the same file. Nothing else is set.
Seeds: fresh = empty user dir (Sanctuary yard, Human, character made with real clicks). book = tests/fixtures/f-book/data/*.json. heartwood = the same plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"} (a fixture save, not a played arrival). No save was edited, no XP or find was seeded, no setting or lever was invented.

Frames (jpg q90):
- n-{main,head}-{low,medium,high}: (a)(b) fight script: spawn, reach (foe in strike reach), hit5, j-lv1 / j-lv1b (J plate at Level 1), lv2 (Level 2 beat), j-lv2 / j-lv2b (J plate at Level 2), down / down2 (foe down), 99-hudtab (Esc, HUD tab). High J plate: shot both at Level 1 and Level 2 (the first J press at Level 2 caught no plate; j-lv2b is the High Level 2 plate).
- n-{main,head}-medium-minimal: (c) the same in Minimal.
- n-d-{main,head}: (d) pre-book early-gate case, fresh yard, real keys only: w, d, a, s walking, E pressed at the muster beacon (d00, d01-j-road: plate shows "Walk the Coalition road to the gate"), road (d02, d03), gate (d04, d05: line "The gate of Coalition Reach. The way out opens when the first hours are done."), J plate at the gate (d06), then walked back to the Prowler: d25-foe (card in reach), d30-hit, d31-j-hit (J plate in the fight), d32-hit11 (Level 2). Walking frames d07 to d24 are not kept.
- n-e-heartwood, n-e-book: (e) after the book. book = Sanctuary yard with the f-book fixture: J plate (00b), a fight (03-j-fight). heartwood = the f-book fixture plus hex_current heartwood: arrival (00, 00b-j-arrive), Heartwood Prowler fight (03-hit, 04-j-fight, 05-later, 06-j-later, 07-end).
- n-f-s1, s2, s3: (f) Level 3, one real save kept across sessions (a first fight session took it to Level 2, 130 XP; then Continue each time; no save edited). s1 and s2 start at Level 2 (a-j: J plate "Strike on to Level 3"); s2 reaches Level 3 in the fight (c-hit8 shows the "Level 3 Combat" beat); s3 starts at Level 3 (a-j: J plate with the step gone and the tree goal "Chop your tree for wood" back; c-hit8: the card in a fight reads "Tend three glows"). Combat XP in the save at the end: 380.
- sheet-before-after.png: rows = low/medium/high, BEFORE (main) over AFTER (head); columns spawn, hit5, lv2, down.

Not included: (g) is a check on the frames above (no tree people on the hero or the foe in any of them); no mp4 clips.
