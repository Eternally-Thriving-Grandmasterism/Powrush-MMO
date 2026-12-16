# FIND-PICKUP-1 (#1440) stills, Hands

After = head `4682fcb1ab6192592917a1052be9f0dd1ebcd484`. Before = main `75afafc3a772cc7b0117ae0ab4769e90f5b8b962`. These stills are not part of the PR commit.

## Build
- Shared `/workspace/fd1-target`, rustc 1.100.0, `cargo build -j2 -p powrush-client --bin powrush-client`, dev profile. Then `objcopy --strip-debug`; the md5s are of the stripped binaries. All ten changed files were touched before each build, and no other cargo was running.
- head md5 `333dba91c7e2efa9420737e9848138e9`, main md5 `d9d8de9268baafd6bdd375687ceebcff`.
- Binary strings (`grep -a -c`):
  - head: `find_label` 3, `FindLabel` 2, "Walk to the find" 0, "Take" 19.
  - main: `find_label` 0, `FindLabel` 0, "Walk to the find" 1, "Take" 17.
  - "Take" already appears in other copy on main. "E Take" is built at run time.

## Run
- Real client, 1280x800, lavapipe on Hands' own Xvfb :259. UI on, real xdotool keys and clicks, all POWRUSH_* variables unset.
- Each run starts from a fresh profile (a new XDG_DATA_HOME). No save is seeded or edited; every frame is organic.
- `powrush_settings.json` is written before boot with graphics_preset (low, medium or high) and hud_preset (classic or minimal). Both are proven per run on the Esc HUD tab (`*-99-hudtab`) and the Comfort tab (`*-99-comfort`).
- Script, the same on head and main:
  1. Make the character and walk into the yard Prowler's reach.
  2. Kill it with clicks (`k17b`).
  3. Shoot the gem with the hero still out of E reach (`p2`).
  4. Five times: one 0.1 s step forward (`bNpre`), then one E press with no movement key, then shots at +0.3 s (`bNa`), +1.3 s (`bNb`) and +2.5 s (`bNc`).
  5. Walk on in 0.25 s steps (`w01`…) to show main's walk-over.

## Frames
- **a MET**, Low, Medium and High, Classic. In `a-head-*-p2` the gem floats "Neighbour's Mend Spindle" with no "E Take", and the bottom prompt reads "Walk to a glow". Main (`a-main-*-p2`): no label, and the prompt reads "Walk to the find".
- **b MET**, Low, Medium and High. Once inside 2.85 m, the label adds "E Take":
  - Medium: `a-head-medium-b2pre`.
  - Low: `a-head-low-b1pre`.
  - High: `a-head-high-b4a`. At High the label caught up after the press.
  After one E press and no movement, the gem is gone and the top line reads "Found Neighbour's Mend Spindle": Medium `b2b`, Low `b1b`, High `b4c`. The take lands about 0.3–1.3 s after the press, and later at High (Lead's gap 2). Main has no label, E does nothing, and walk-over takes the gem (`w0*`).
- **c NOT SHOT.** The gem drops by the yard Prowler's home, about 12 m from the nearest glow, so a glow and the gem are never in E reach together in the yard.
  - This is Core's BOX RUN gap 1 (#1440 comment 7787439372). Core ruled c met by its journey-save proxy plus `fp1_p1`, `fp1_e1`, `fp1_l1` and the killed mutants.
  - Hands tried a "book" save run. It boots into character creation, so the script went wrong, and that run is not used.
- **d MET**, Minimal, Medium. The HUD tab reads "HUD layout · Minimal". `d-head-medium-minimal-b1pre` shows name + "E Take"; `b1b` shows the gem gone and "Found Neighbour's Mend Spindle".
  - Also showing: the Now card at upper right ("Sanctuary" / "Tend three glows"), and "Walk to a glow" at the bottom.
  - No "Walk to the find" and no dead copy.
- **e NOT SHOT.** The gem lasts 20 s and the Prowler takes 30 s to return, so a foe and a gem are never in reach together in the yard. This is Core's BOX RUN gap 2; Core ruled e met by `fp1_s1` and the killed `STRIKE_OVER_PROMPT` mutant.
- **f MET.** No leaf, bark or green on any body.
- **g–j** (if easy): not shot.

`sheet.jpg` is the before/after sheet.
