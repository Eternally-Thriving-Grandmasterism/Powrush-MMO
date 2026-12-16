# LEVEL-3-GOAL-1 rework (#1438) stills, Hands

Head `6b8e7186bdd0eb6d305654d02b39848068293d1e` (after). Before is main `abca76441c19e0610282f8ca648006ae4e067d03`. These stills are not part of the PR commit.

## Build
- Shared target `/workspace/fd1-target`, rustc 1.100.0, `cargo build -j2 -p powrush-client --bin powrush-client`, dev profile (unoptimized), then `objcopy --strip-debug` (the md5s are of the stripped binaries). Before building, every changed file was touched, and the build ran with no other cargo running.
- head binary md5 `94eb87977a1ee870da3e13ccf850b297`, main binary md5 `24d22231665bc497fcfd144d34456554`.
- Binary string check: `kit_keys_kept` appears 3 times in head and 0 in main. " learned" appears 1 time in head and 0 in main. " opens" appears 8 times in head and 7 in main; it is a common word, and on screen "Level 3 opens Plate and Wall" shows on head only. "Plate and Wall learned" is built with format!, so it is not a literal in either binary. It is proven on screen instead (b).

## Run
- Real client, 1280x800, lavapipe (Vulkan) on Hands' own Xvfb :258. UI is on and all input is real xdotool keys and clicks. All POWRUSH_* variables are unset. Each run gets a fresh XDG_DATA_HOME profile.
- `powrush_settings.json` is written before boot with graphics_preset (low, medium or high) and hud_preset (classic or minimal). Every run proves both on the Esc HUD tab (`*-99-hudtab`: "HUD layout · Classic/Minimal") and on the Comfort tab (`*-99-comfort`: "Graphics · Low/Medium/High").
- **Fixture saves, as the CUT allows.** These are the only save edits.
  - Fresh-gated runs (a-head, b-head, e-head): `powrush_local_session.json` with `combat_xp` 200 (a) or 250 (b, e) and `"kit_keys_kept":false`. The CUT says the profile must be fresh or carry false. Lead uses the same seed.
  - Kept run (d-head-medium-kept) and every main run: the same save without the field, which is the "kept save (no field)" in d. The head wrote `kit_keys_kept: true` back after loading.
  - Everything after boot is played: tend, J book, walk into the yard Prowler's reach, and strikes. Level 3 is crossed organically by hit XP (+10 per hit).
- **Keys inside the tell.** From the first strike onward, a background loop presses `2` then `3` every ~0.1 s (`*.spam` logs 54–94 presses per run), so every 0.35 s lunge tell gets presses. Plate arms only inside the visible tell (`plate_arm` → `tell_visible`), which gives the proof:
  - at Level 2 on head (fresh), every lunge lands "Took 15", the hero stays blue, and no Plate or Wall rises;
  - at Level 3 on head, and at Level 2 on main or the kept save, the same presses raise Plate: the gold hero, "Took 11", and "2 Plate" greyed on cooldown.
  - The ground dot ring of the tell can't be picked out in these stills at this camera. "Inside the tell" is shown by the press cadence and the Plate outcome, not by a ring frame.

## Frames (run-frame)
- a (Level 2 yard fight, Classic; Low, Medium and High; head and main): `a-*-q04b` and `q06b`. Head shows the Now card "Sanctuary" / "Level 3 opens Plate and Wall · J Goals", the tip "Strike: click, trigger or 1" alone, "Took 15", no Plate and no Wall. Main shows "Strike on to Level 3 · J Goals", the tip plus "2 Plate · 3 Wall", and Plate up.
- b (crossing; Low, Medium and High; head): `b-head-*-h05b` (column), `r06a` and `r06c` (big "Level 3" / "Combat · Plate and Wall learned", two lines), then `r07b`–`r09b` with the tip "Strike: click, trigger or 1" / "2 Plate · 3 Wall", Plate up (gold) and "Took 11". `q03b` is the Level 2 frame in the same run.
- c (J Goals at Level 2, Medium): `a-head-medium-01-jbook` shows "Level 3 opens Plate and Wall" / "Level 2 is yours. Keep landing hits." / "Gives: Plate on key 2 and Wall on key 3." Before (`a-main-medium-01-jbook`): "Strike on to Level 3" / … / "Gives: Hits train your combat skill."
- d (kept save, Medium): `d-head-medium-kept-q03b` shows the card "Strike on to Level 3 · J Goals", the tip with "2 Plate · 3 Wall", Plate up at Level 2 and "Took 11". `r06a` shows the toast "Level 3" / "Combat". The J book (`01-jbook`) shows today's step.
- e (Minimal, Medium): `e-head-medium-minimal-q03b` (Level 2) and `r06a` (crossing), and before `e-main-medium-minimal-*`. The HUD tab reads "Minimal". Shown: the Now card at upper right ("Sanctuary" / "Level 3 opens Plate and Wall · J Goals"), the tip (strike line alone), the plate and bar, HP, the vitality/satchel strip, and the toast with the second line. No dead copy was seen.
- f (no tree people): every frame with the hero or the Prowler has the same bodies as main. There is no leaf, bark or green on any body. The trees are yard scenery.
- g–j (if easy): not shot.

`sheet-v2.jpg` is the before/after sheet.
