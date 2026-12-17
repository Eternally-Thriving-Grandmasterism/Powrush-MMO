# FIND-PICKUP-2 (#1441) stills, Hands (Bot 1)

Evidence only. Nothing here is in the PR branch (cursor/find-pickup-2, head 34a9705473e8d37c2bd217138993541c6368f777). Before = main fe300e1725f1359883496e154693ed55dd2dd87d.

## How these were shot
- Real client, 1280x800, lavapipe (Vulkan) on my own Xvfb :261 (not :211), UI on, real xdotool keys and clicks, ffmpeg x11grab. All POWRUSH_* unset (count 0 in each *.powrush_env_count).
- Build: cargo dev profile (unoptimized + debuginfo, debuginfo stripped with objcopy --strip-debug afterwards), -j2, rustc 1.100.0, shared /workspace/fd1-target, touch -c on the 5 changed files before each build.
- Binaries (md5): head 76f8f40765dec13f3e0e32d16fd1c5f4, main 34a04fe9aa48c090f6c6fe474f65fae5. Checked by strings: head CamSeeThrough x2, no "Strike on to Level"; main CamSeeThrough x0, "Strike on to Level" present. Note: the bare string keys_open is in BOTH binaries (it is the class_kits::keys_open fn symbol from #1438); the new GoalsSnapshot.keys_open field leaves no string, so CamSeeThrough and "Strike on to Level" are the head/main proof.
- Each run has a fresh XDG_DATA_HOME. powrush_settings.json is written before boot with graphics_preset (low/medium/high) and hud_preset (classic/minimal). Every run ends with the Esc menu: *-99-hudtab (HUD layout line reads Classic or Minimal) and *-99-comfort (Graphics line reads Low, Medium or High).
- Frame names: 00-spawn, 02-reach (at the Prowler), h10/k11a..k17b (the fight and the kill), p0-p2 (right after the kill, no key pressed), e1a-e1c (first E), e2a-e2b (second E), c1-c4/c9 (small steps after), 99-* menu proofs.

## Seeds
- a, b, c, e, g, f: fresh profile, organic play (walk to the Prowler, click to strike, kill).
- d kept save (the CUT's fixture, FIXTURE SAVE, not played): powrush_local_session.json = schema powrush_local_session_v1 with combat_xp 200 (Level 2) and NO kit_keys_kept field. Nothing else seeded.
- d control (FIXTURE SAVE): the same file plus "kit_keys_kept":false.
- No other save edits, no invented settings or levers.

## Frames against the CUT
- a (Low, Medium, High, Classic): a-{main,head}-{low,medium,high}: p2 shows the gem name; head also shows "E Take" with no step; e1b head: gem gone and "Found Neighbour's Mend Spindle" at the top. Main shows the name only and E does nothing.
- b (camera): in the glow and at the gem the head stays steady at Medium, High and Low; main at Medium (c2) and High (c2, c3) pulls in to the hero's head with the gold cone filling the screen. CAVEAT: in both main and head a one-frame pull-in with the gold Level 2 level-up beam still shows during the fight, before the kill (head Medium k13a, head High k14a, main High k14a). That beam is not a loot glow, gem or defeat beat and is not in this card's diff.
- c (glow disc and defeat beat): k17a/k17b (kill), p0-p2, e1a-e2b (standing in the glow with the gem) in a-head-medium and a-head-high are steady.
- d: d-{main,head}-{medium,low}-kept, d-head-high-kept, d-head-medium-control: head Now card "Tend three glows . J Goals", J Goals has no combat step, tip "2 Plate . 3 Wall"; main "Strike on to Level 3"; control reads "Level 3 opens Plate and Wall". (High: the head frames are there; no main at High.)
- e (Minimal, Medium): e-{main,head}-medium-minimal (label, E Take, Found) and e-{main,head}-medium-minimal-kept (Now card). HUD tab reads "HUD layout . Minimal". No dead copy seen.
- f: no tree people on the hero or the Prowler in any frame.
- g (if easy): g-{head,main}-medium: no E pressed; walking over the gem takes it ("Found Neighbour's Mend Spindle").
- h, i, j: not shot.
## Notes
- Some kept-save runs first came out without the Esc menu (a bottom "Esc dismiss" prompt ate the first Escape); the four affected runs (d-head-low-kept, d-main-low-kept, d-main-medium-kept, e-head-medium-minimal-kept) were re-shot with the same fixture and an Escape check. Nothing else changed.
- sheet.jpg is the before/after contact sheet.
