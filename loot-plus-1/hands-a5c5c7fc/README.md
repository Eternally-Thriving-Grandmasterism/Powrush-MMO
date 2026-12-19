# LOOT-PLUS-1 (#1447) stills, Hands (Bot 1)

Evidence only. Nothing here is in the PR branch (loot-plus-1, head a5c5c7fcc06550a0c5b0a6f3acd6985c4dba758f). Before = main b5d6c5e70a6048ff4ed1a4af8889040129437080.

## How these were shot
- Real client, 1280x800, lavapipe (Vulkan) on Xvfb :335, real xdotool keys and clicks, ffmpeg x11grab. POWRUSH_* unset (m: POWRUSH_AUDIO=on).
- SEED=none: no tests/fixtures/f-book data. Sessions seeded as in seeds/ (Forged Blade equipped, plus1_drops 1, plus2_drops 1 unless noted).
- Binaries: /workspace/cook/lp1-bins head a333ff49... sha256, main e0e007bb...; built -j2, rustc 1.100.0, shared /workspace/fd1-target.
- runs/ holds every captured frame, saved session and client log of each run (0 panics, 0 ERROR lines in all logs).

## Frames against the CUT
- a: a-head-{low,med,high}-inv: "Gear: Forged Blade (+4 strike)", "Forged Blade · Equipped", "Plain Blade +1", "Plain Blade +2", Equip and Combine live.
- b: b-head-{low,med,high}-plus1: toast "Forged Blade +1 · combined", "Gear: Forged Blade +1 (+5 strike)", "Forged Blade +1 · Equipped", "Plain Blade +2" left, Combine live.
- c: c-head-{low,med,high}-plus3: toast "Forged Blade +3 · combined", "Gear: Forged Blade +3 (+7 strike)", "Forged Blade +3 · Equipped", no drops, Combine hidden.
- d: d-head-{low,med,high}-hit15: "Hit Prowler 15", "+19 XP"; sessions combat_xp 19.
- e: e-head-med-click-plus1: clicking Combine gives "Forged Blade +1 · combined", same as b.
- f: f-head-med-find-*: Steady Climate Pick equipped; "Steady Climate Pick +1 · combined", "Gear: Steady Climate Pick +1 (+2 strike)"; session gear_temper {"Steady Climate Pick": 3}.
- g: g-head-minimal-*: Minimal HUD (top-left Sanctuary banner hidden, place label moved); +N GEAR line, drop rows, Combine and combine toast show.
- h: h-main-med-*: main loads the same session, "Gear: Forged Blade (+4 strike)", Equip only, no drop rows; key 5 changes nothing; strike "Hit Prowler 12", "+15 XP".
- i: i-head-med-before-quit -> i-head-med-reload-inv: after quit and relaunch, "Gear: Forged Blade +3 (+7 strike)"; session gear_temper {"Forged Blade": 3}.
- j: j-head-med-*: no drops seeded; "Prowler is down · +12 kill XP"; after-kill Inventory lists "Plain Blade +1" with Combine live; session plus1_drops 1.
- k: no tree people in any frame.
- l: l-head-med-plus9-*: +9 with both drops held, Combine hidden; key 5 twice spends nothing (drops still 1/1, temper 9).
- m: m-head-med-audio-*: POWRUSH_AUDIO=on, same as b/c, 0 panics.
- n: n-head-med-oldsave-*: old GEAR-FELT-1 save loads "Gear: Forged Blade (+4 strike)", no drops, Equip only; key 5 does nothing.
- sheet.jpg: before/after contact sheet.
