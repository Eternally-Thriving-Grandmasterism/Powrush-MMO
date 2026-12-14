# FIRST-FIGHT-SIGNPOST-1 stills, re-shot on 6defda55 (evidence, not part of the PR)

PR #1421 (supersedes #1420) · head 6defda5532353a6d799a4877ac3c4a4482ac271e · parent cdc8c001 · tree 4f073d38d3f12ee410135621cf18a3aec813252d.
Nothing here comes from 056a2678 or b1dbd1ad. Real client (dev build of the exact head), 1280x800, lavapipe on Xvfb, UI on, fresh save each run, POWRUSH_* unset (POWRUSH_NET=off). JPEG q88.
Every frame is real input (xdotool keys and clicks) with no scratch keys. "hud_preset" is written into powrush_settings.json before boot.

- after-{low,medium,high}/ (Classic): a-approach ("Prowler" + "Click or 1 to strike", no bar), b-engaged (bar + prompt before the hit), b-hit ("+10 XP", "Hit Prowler 8", "Took 15" in three separate rows, none over the plate; bar showing, prompt gone), c-after (prompt gone, bar down: 67 of 72 px red), e-hud (Esc > HUD tab, "HUD layout · Classic", same session).
- before-medium/: main cdc8c001 at Medium, same input path: the capsule at the same spot (a-approach, b-hit, c-after).
- minimal-medium/ (Minimal, Medium, PR head): a, b-hit (three rows, plate and bar in view), c-after, e-hud-min ("HUD layout · Minimal", same session), f-min-plate.
- heartwood-medium/e-heartwood-prowler: f-book fixtures seed (book done), Continue > Esc > Comfort > Places > Heartwood > Leave · enter, then walked to the foe: the tan "Heartwood Prowler" with plate, bar and prompt.
- sheet-before-after.jpg: main vs head, a/b/c at Medium.

The approach path varies by about a metre run to run (High runs at about 1-2 fps), so Medium/Low/Minimal/High came from separate scripted runs and the frames were picked from shots taken every 0.15-0.3 s; each preset's frames and its HUD proof come from one session.
Known gaps (as in the CUT): engaged, the over-the-shoulder camera leaves the body mostly behind the player and the floats sit over the player's torso; Heartwood tan is unpinned by a test.
