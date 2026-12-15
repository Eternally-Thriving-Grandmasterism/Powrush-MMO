# TEND-FEEL-1 stills

PR: https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/pull/1423
After = head `899d45fa8747cf6babeb3f5dff06e40a68a45584` (one commit, parent `347d53da50fd4cb8b94eaa573f881a4eb2496e5c` = main, tree `ade0f2e26a2811ffad56e1212aaf5a7dd3f30d30`). Before = main `347d53da`.

Rig: Xvfb + lavapipe 1280x800, debug client, fresh save each run, real keys via xdotool, each frame one x11grab still (JPEG q88 here). HUD Classic ("hud_preset":"classic" in powrush_settings.json before boot) unless the name says minimal. Reduced motion = "reduced_motion":true. Mobile = "graphics_preset":"mobile".
Scene: fresh Play, then D taps until the prompt reads "tap E take · hold E tend" (checked from the screen), a small right-drag orbit, then: tap E (0.3 s, a take), the take toast waits for the UI-CALM queue (shows about 8-12 s after the take), then take + hold E (tend) five times with stills after each tend. Lavapipe renders about 5 fps, so a frame trails the tend log by roughly half a second; each "answer" frame was picked because the halo is wide in it, not by a clock.

| Letter | File | Notes |
|---|---|---|
| a | a-answer-{low,medium}.jpg, a-settled-{low,medium}.jpg | Halo, sparks (cubes Low, balls Medium), tend toast. Settled frames are 1.6 s+ later, halo gone. At Medium the travelers inside the halo read gold. |
| a High | a-high-answer.jpg, a-high-settled.jpg | RE-SHOT (second pass). High: halo wide with the toast "Sanctuary · Tended the glow · +0.4 harmony", gold sparks, and a traveler inside the halo washed gold. Settled frame 5 s+ later. |
| b | b-take-{low,medium,high}.jpg | "Taken · +1.2 vitality · hold E to tend". |
| c | c-tired-line-medium.jpg, c-satchel-after-tired.jpg | RE-SHOT. Medium, Classic: "The glow is tired · tend it for more" on the frame 0.4 s after the 9th tap; the next frame's satchel reads vitality 10.1. |
| d | d-hud-tab-classic.jpg, d-hud-tab-minimal.jpg, d-minimal-take.jpg, d-minimal-tend.jpg | HUD tab shows "HUD layout · Classic" / "HUD layout · Minimal"; take toast and tend moment in Minimal. |
| e | e-plate-closed-after-harvest-and-tend.jpg, e-plate-open-after-R.jpg | No plate after take+tend; R opens "Flow · field restore / Reserve · repair-rights". |
| f | f-reduced-motion-medium.jpg | Halo and toast, no spark ring (the row of dots on the left is the older tend sparks, also on main). |
| g | g-mobile.jpg | Halo with cube sparks. |
| h | h-step-closer-{classic,minimal}.jpg, h-journey-note.jpg, h-compost-moment-classic.jpg | Step-closer: E pressed out of reach; the toast slot stays empty in both layouts (clean-yard hide, as on main). Journey: J panel lists "First mercy harvest at the glow (+1.2)". Compost: the log shows "first compost" at this moment; the Pickup toast is a clean-yard suppressed slot, so no line shows. |
| i | i-before-take-*.jpg, i-before-tend-*.jpg | Main: old take line "Sanctuary ember still glows · +1.2 vitality · hold E to tend"; on tend the credit plate has opened itself and holds the top, so the old tend line does not show; no halo. |

No tree people in any frame: bodies are skin and cloth; the only gold on a body is the halo wash.
Sheet: sheet-before-after.jpg (rows main take, head take, main tend, head tend; columns Low, Medium, High).

## Second pass (Core HOLD 7717725306)
Build: debug (dev profile) build of head 899d45fa, binary md5 856b6310ebcbb2e768549ed419845513 (the same binary as the first pass). Not a release build.
- a High: fresh Play at High, Classic, ~12 s after spawn, D taps until the in-range prompt reads "tap E take · hold E tend" (checked from the screen), then per cycle: hold E 0.3 s (the take), 0.5 s later hold E down, 40 single-frame x11grab stills 0.1 s apart (each its own ffmpeg grab; lavapipe at High renders about 1-2 fps, so many consecutive stills are the same render) while E stays held, then release. 3 cycles; 2 tends landed in 3. Frame a-high-answer.jpg is cycle 2, still 38 of 40 (about 4 s after the hold began; at this frame rate the toast and the halo trail the 0.42 s hold by a few seconds).
- c: fresh Play at Medium, Classic, D taps to in range, then a take (hold E 0.25 s) every ~1.35 s, one still 0.4 s after each take from tap 6. First pass at this: the toast is on the still after the 9th tap. Satchel vitality on the next still reads 10.1; with credits of 0.85 + 0.35 x glow vitality that is 9 landed takes (1.2 + 1.17 + ... = 9.96 for 9 with no regen), so the crossing take was the 8th or 9th landed one, a little before the 10th-13th Core expected. A second Medium run (16 taps, 10.5 satchel at the end) never crossed.
- No tree people in any frame (bodies are skin, cloth, orange vest; the deer is orange). The only gold on a body is the halo wash.
- Removed the two earlier attempt frames; sheet-before-after.jpg refreshed (new High tend frame, plus a row for the tired line, High settled, satchel).
