# FIRST-FIGHT-SIGNPOST-1 stills (evidence, not part of the PR)

PR: #1420 · head 056a26783f18475f544c60b22019849d2f46b0b9 · expected tree 09cd1fceb6cf9ac7632de9d107f871d0f2fc14a6 · base main cdc8c001.
Real client (release-free dev build, Bevy 0.14), 1280x800, lavapipe on Xvfb, UI on, fresh save, POWRUSH_* unset. JPEG q88.
No scratch keys or code changes: every frame is driven by real input (xdotool keys/clicks) from a fresh Sanctuary save.

- after-{low,medium,high}/: a-far, a-approach (name + "Click or 1 to strike", no bar), b-engaged (bar + prompt), b-hit2 (hit floats, bar, prompt gone), c-after (prompt gone, bar down), e-hud (Esc > HUD tab "HUD layout · Classic" at that preset).
- before-medium/: same frames on main cdc8c001 (the capsule).
- minimal-medium/: PR head, Minimal layout at Medium: a/b/c with the plate in view, e-hud-min ("HUD layout · Minimal"), f-min-plate.
- heartwood-medium/e-heartwood-prowler: Heartwood at Medium (heartwood fixtures seed with the book done, Esc > Comfort > Places > Heartwood > Leave · enter, then walked to the foe). Shows the tan "Heartwood Prowler" with plate, bar and prompt.
- sheet-before-after.jpg: main vs head, a/b/c at Medium.

High runs about 1-2 fps in the software renderer, so the High frames were picked from several scripted runs of the same input path (approach/hit timing varies by about a metre); Low and Medium are single scripted runs.
Known gaps (also in the CUT): once engaged the camera leaves the body mostly behind the player; the Heartwood tan is not pinned by a test.
