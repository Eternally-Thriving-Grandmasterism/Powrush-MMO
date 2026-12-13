# COMBAT-FEEL-1 stills (evidence only, not part of the card commit)

PR #1408, card head e5c53069f7552dc40099562391321e9a4c5133b0, expected tree 778baf0094e081d95916e18782469880fec9a287. Baseline main 21253ceaa404ab47828cbfb78e084dc377ce93a0.

Real client, Xvfb + lavapipe, 1280x800, UI on, seeded f-book save. HUD preset applied by save edit before boot: "hud_preset":"classic" (or "minimal" for after-medium-minimal), proven by 10-hud frames (Esc, HUD tab, "HUD layout · Classic" / "· Minimal").
- {after,before}-{low,medium,high}-00-standing / 03-after / 09-settings / 10-hud: shipped binaries (after = exact head, before = main).
- after-*-20-counter: real-time frame from a natural jump dodge then strike: "Counter" above "Hit Heartwood Prowler 8". after-medium-21-counter-zoom is a crop.
- before-*-20-fight: a baseline fight frame.
- slow-{medium,low}-s1..s4 and slow-*-00/07/10: SLOW-MOTION CAPTURE from a scratch build (exact head + F9 0.1x time patch in client/src/lib.rs, throwaway worktree, never pushed): standing, hit-stop + shove, wind-up crouch, Counter.
- The save edit sets graphics_preset only; reduced_motion stays at its default (off), so the Low frames show the full Low values, not the Comfort Low bundle's halved stop and no shove.
