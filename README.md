# KILL-XP-1 (#1434) real-client stills: evidence branch, NOT in the PR commit

PR #1434, head 59ad77fad4e68b4efe1b3bf9368d14caf613796c (tree 99a688aa...), parent main 10cdb3c15219bb4bd83c75d398a37b2c9cb854a5.
Before = main 10cdb3c1 (dir names a-main-*, c-main-*, d-main-*, f-main-*). After = head 59ad77fa (a-head-*, ...).
Shot by Hands (Powrush · Hands, Bot 1). Nothing here is certification or a legal claim.

## Player-side proof
Player-side proof: none can be shot; no live player-kill code exists offline. Core's proof is kx1_k6 and its mutant.

## Build and display
- Same box, shared cargo target /workspace/fd1-target, -j2, rustc 1.100.0, POWRUSH_* unset, dev profile (unoptimized + debuginfo), binary then objcopy --strip-debug.
- Binary md5 (stripped, as run): head c03b66c26975ceeb6881183185b81bea, main b13d3785a59807c43252526176556457. (Unstripped: head 9967a18d8b25b23309f8964251e0f83a, main 5db31042901bc04aa7b900ed28211284.)
- 1280x800, own Xvfb :247 with lavapipe (VK_ICD_FILENAMES lvp_icd.json, WGPU_BACKEND=vulkan), UI on (no POWRUSH_CAPTURE_NO_UI), POWRUSH_NET=off, real xdotool keys and clicks, ffmpeg x11grab, converted to JPG q88. Driver: tools/drive.sh (Lead's drive2.sh path as used for #1433), batch wrapper tools/x.sh, action files tools/*.txt, run lists tools/b*.list.
- Each run gets a fresh temp POWRUSH_USER_DIR with only powrush_settings.json: {"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"low|medium|high","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"classic|minimal"}. No save was seeded or edited to force a frame.
- Preset proof in every run: Esc then the HUD tab frame (*-99-hudtab) reads "HUD layout · Classic" or "HUD layout · Minimal", and the Comfort tab frame (*-99-comfort) reads "Graphics · Low/Medium/High". In a-head-high only, the two tab clicks landed one tab off (the High run boots slower), so its *-99-hudtab frame shows "Graphics · High" and its *-99-comfort frame shows "HUD layout · Classic"; both facts are present.
- Fixture save (not a played arrival): the Heartwood runs (c-*, d-*-hw-*) copy tests/fixtures/f-book/data/*.json into the temp user dir and write powrush_hex_current.json = {"v":1,"hex_id":"heartwood"}. This is a FIXTURE SAVE, said plainly. The yard runs (a-*, d-*-medium-minimal, f-*) are a fresh seed: no save files, character creation by real clicks, first yard fight (Sanctuary Prowler, Sheltered).
- Hero strikes with left click, blue tunic; no leaf/bark/green/jade on any body (g).

## How the fights were driven
- Yard: after char-create clicks, hold w 5.0 + 2.0 + 1.0 s to the Prowler, then 13 left-clicks at 0.7 s spacing (frames h05 after 5 hits, h10a-e around hit 10, h12, then h13a-c, h14a-c ... after the 13th click, each shot 0.1/0.4/0.7 s after the click), then k3s / k8s (3 s and 8 s after the kill), M panel (m-skills), Esc HUD tab, Comfort tab. High runs use a longer boot sleep and the kill lands later (h16).
- Heartwood (fixture): hold w 6.0, a 6.0, w 1.5, a 1.5, d 1.0, d 1.0 (the Heartwood Prowler is a wanderer and sits at about [-18,-18]), then the same 13 clicks. 02-reach shows the foe plate.
- f runs: Esc, HUD tab, click "Floating numbers" (frame 01-floatoff reads "Floating numbers · off"), Esc, then the same yard fight.
- a/c/d/f label letters follow the CUT: a yard kill (Low/Medium/High), b bonus once, c Heartwood, d Minimal, e level-up, f float gate, g no tree people. Before frames are the same-named *-main-* run and frame.

## (b) exact numbers
- Hit count: 13 paid hits per fight (13 clicks; combat_day_hits = 13 in every run's own save written at exit, logs/*.session.json).
- Combat XP read: main 130 (all 7 main runs: a-main-low/medium/high, d-main-medium-minimal, d-main-hw-minimal, c-main-medium, f-main-floatoff) vs head 142 (all head runs). 130 -> 142 = +12 kill XP, paid once.
- Where it was read: the in-game M / Skills view shows levels only ("Combat · Lv 2", "Total · Lv 6"), not an XP number, so the XP figure was NOT readable on screen. It is read from the game's own powrush_local_session.json (combat_xp) written by the client at exit, saved as logs/<run>.session.json. Nothing was edited. The Pulse line "+12 kill XP" and the float frames are the on-screen halves.
- Last-blow float: the +XP float at the killing blow reads "+10 XP" (the hit's own XP). No "+22 XP" was seen in the head frames I looked at (a-head-medium and c-head-medium h12-h15, floats on).
- The kill did not cross a level: the level crossing was hit 10 (Combat XP 100); the kill takes 130 -> 142 inside level 2.

## Frames (head = after; main = before). "kill line" = Pulse text at top centre
- a) Yard kill, Classic. Low a-head-low h13b..h15b; Medium a-head-medium h13b..h15b; High a-head-high h16a..h21b. All read "Prowler is down · +12 kill XP"; bottom prompt back to "Walk to a glow" (k3s); no new plate or action bar element. Before (a-main-*): nothing on the Pulse at the same frames.
- b) see above (130 -> 142, 13 hits, float +10).
- c) Heartwood Medium Classic: c-head-medium h13b..h15c reads "Heartwood Prowler is down · +12 kill XP" on one line, no wrap. Fixture save, fresh character; the kill did NOT cross a level (level 2 came at hit 10, whose column is still fading in some kill frames). Before c-main-medium: no kill line.
- d) Minimal at Medium: yard d-head-medium-minimal h14c..h15c reads "Prowler is down · +12 kill XP"; Heartwood d-head-hw-minimal h13b..h15c reads "Heartwood Prowler is down · +12 kill XP". Both runs' *-99-hudtab reads "HUD layout · Minimal". Before (d-main-*): nothing.
- e) Level-up unchanged: hit 10 frames h10a-e on head and main look the same: Pulse "Combat · level 2", "Level 2 / Combat" column, goals plate "Strike on to Level 3". Compare a-head-medium-h10c with a-main-medium-h10d.
- f) Float gate: f-head-floatoff: 01-floatoff reads "Floating numbers · off"; at the kill (h13a..h15c) no +XP float and no other float shows, and the kill line reads. Floats on (the a-head-* runs): one "+10 XP" per hit, last blow "+10 XP".
- g) No tree people: every frame with the hero or a foe was looked at: hero is a human in a blue tunic, foes are the purple Prowler (yard) and the tan animal Prowler (Heartwood). No leaf, bark, green or jade on bodies.

## Look notes
- The level column from hit 10 can still be on screen at the kill (Lead's gap 7): seen in Heartwood and High frames.
- Optional frames h-l were not shot.

## Checks on this box
- clippy -p powrush-client --lib --tests: head 1545 warnings, main 1545 (lib 583 + lib test 946 + shared 16 each), 0 errors. cargo fmt --all --check ("Diff in" blocks): head 5567, main 5551, +16, all in client/src/combat_core.rs (353 vs 337). Counted, not reformatted.
- gh pr checks 1434 on 59ad77fa: Core, Core + Q2 one-frame, PATSAGi merge court, validate: all pass.
