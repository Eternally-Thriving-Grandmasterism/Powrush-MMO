# LEVEL-3-GOAL-1 stills (Hands) - PR #1435, head 9b9471be2e5ca070c66c343c7b62c15fa6ae7aab, before = main 62033cbe438f6771c1b29c2d467f457e0ef58ce6

Stills only. Nothing here is in the PR commit. Real client (not the capture build), UI on, 1280x800, lavapipe on Xvfb, real keys and clicks via xdotool.

## Build
- Debug (dev) profile, `cargo build -j2 -p powrush-client --bin powrush-client`, shared target /workspace/fd1-target, debug info stripped (objcopy --strip-debug), POWRUSH_* unset, POWRUSH_NET=off.
- head binary md5 2a646bd695d3f394dac857991b0219f8 (tree a71c0bdc05490eba836e0580f5b26c32e509b46f); main binary md5 9276504c48f2aefd699ec86841d9a93b (tree 99a688aa79c0d58272aa0c9867f4178386701469). The head binary contains "on key 3." and main's does not (checked on each build, because the shared target raced once).
- Graphics level (Low / Medium / High) and the HUD layout (Classic / Minimal) are proved per run: `*-99-comfort.jpg` is the Esc Comfort tab ("Graphics - Low/Medium/High"), `*-99-hudtab.jpg` is the Esc HUD tab ("HUD layout - Classic" or "Minimal"). Classic/Minimal came from "hud_preset" in powrush_settings.json before boot; Low/Medium/High (graphics_preset) and Classic/Minimal (hud_preset) are both set in powrush_settings.json before boot. No other setting touched.

## Seeds and what is organic
- **Fixture save (named plainly):** Level 2 and Level 3 are reached with a saved Combat XP fixture, as the CUT allows: a fresh character folder with powrush_local_session.json holding only combat_xp = 200 (Level 2) or 300 (Level 3), everything else zero. Nothing else seeded or edited. The d runs use no seed (combat_xp 0).
- **Organic play in every run:** character creation, walking, one real tend (hold E at a glow; this is what raises the reveal ladder so the "· J Goals" cue shows - without it the card shows no cue), walking to the Prowler (the "approach" step walks until the "Strike:" tip shows), striking with real clicks, the kill, the level-up moment, key 2 presses, opening J.
- Level 2 -> 3: a-*-medium crosses Level 3 in play from the 200 fixture by landing hits: the crossing lands on the 10th hit (200 + 10 x 10 XP = 300; the 11th hit ends the run at 310). f-head-l3 starts at the 300 fixture (Level 3 from the start).
- Session JSON read at the end of each run (in each run folder, not an on-screen read): Low, Medium and Minimal a/c runs (head and main): combat_xp 200 -> 310 with 11 hits (10 XP a hit, no kill in those runs); High a runs: 200 -> 342 with 13 hits (the Prowler went down, +12 kill); d runs: 0 -> 142 with 13 hits (kill); f runs: no strikes, xp unchanged (200 / 200 / 300).
- Heartwood is not used.

## Frames (see raw names in stills/<run>/)
- **a) Level 2 in a fight, Low/Medium/High, Classic:** `a-{head,main}-{low,medium,high}/*-02-reach.jpg`. After: Now card "Level 3 opens Plate and Wall · J Goals" on one line, tip "Strike: click, trigger or 1" with no second line. Before: "Strike on to Level 3 · J Goals" and tip "Strike: click, trigger or 1" / "2 Plate · 3 Wall".
- **b) Level 3 crossing:** `a-head-medium/*-h10a..h16c.jpg`: hit count 10 at the crossing, XP 200 -> 300 (read from the session file, 310 after the 11th hit). The same "Combat · level 3" bar, gold column and "Level 3" float appear on head and main (a-main-medium h10c is the same frame before); afterwards the card reads "Tend three glows · J Goals" and the tip reads "Strike: click, trigger or 1" / "2 Plate · 3 Wall". Main for the same sequence: `a-main-medium/*-h10a..h16c.jpg`.
- **c) Minimal, Medium:** `c-{head,main}-medium-minimal/*-02-reach.jpg`. The card shows top right in Minimal: "Level 3 opens Plate and Wall · J Goals" after; "Strike on to Level 3 · J Goals" before. Tip as in a.
- **d) Level 1 unchanged, Medium, Classic:** `d-{head,main}-medium/*-02-reach.jpg`: head: card "Strike the Prowler" and the tip strike-only, "Strike: click, trigger or 1" (one line). main (before): same card, tip "Strike: click, trigger or 1" / "2 Plate · 3 Wall".
- **e) J Goals step at Level 2, Medium, after:** `a-head-medium/*-01-jbook.jpg`: title "Level 3 opens Plate and Wall", how "Level 2 is yours. Keep landing hits.", Gives "Plate on key 2 and Wall on key 3."; three open goals (Tend three glows, Level 3 opens Plate and Wall, Answer the muster beacon).
- **f) Key 2:** `f-head-l2/*-p*.jpg` (Level 2, head): 18 presses of key 2 in the fight; the hero never changes (stays blue), no Plate, nothing greyed in the tip. `f-head-l3/*-p*.jpg` (Level 3, head): key 2 gives Plate (the hero turns gold and the Prowler's hit reads "Took 11" against "Took 15" at Level 2; no separate ring is visible at this size, the gold hero is the Plate tell), tip shows "2 Plate" greyed during cooldown and "3 Wall" lit. `f-main-l2` (before): key 2 works at Level 2 on main (Plate, gold hero). Only p01/p03/p06/p10/p18 kept.
- **g) No tree people:** looked at every kept frame; no leaf, bark or green on any body. The only body colour change is the gold Plate at Level 3 (and main Level 2).
- h-k: not shot (i, key 3 at Level 2, not tested; Core's l3g_w1 covers key 2 only).

## Not in these frames
Nothing for key 3 at Level 2 in the live yard (Core's note 9).
