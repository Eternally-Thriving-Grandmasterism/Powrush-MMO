# TEND-FEEL-1 stills

PR: https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/pull/1423
After = head `899d45fa8747cf6babeb3f5dff06e40a68a45584` (one commit, parent `347d53da50fd4cb8b94eaa573f881a4eb2496e5c` = main, tree `ade0f2e26a2811ffad56e1212aaf5a7dd3f30d30`). Before = main `347d53da`.

Rig: Xvfb + lavapipe 1280x800, debug client, fresh save each run, real keys via xdotool, each frame one x11grab still (JPEG q88 here). HUD Classic ("hud_preset":"classic" in powrush_settings.json before boot) unless the name says minimal. Reduced motion = "reduced_motion":true. Mobile = "graphics_preset":"mobile".
Scene: fresh Play, then D taps until the prompt reads "tap E take · hold E tend" (checked from the screen), a small right-drag orbit, then: tap E (0.3 s, a take), the take toast waits for the UI-CALM queue (shows about 8-12 s after the take), then take + hold E (tend) five times with stills after each tend. Lavapipe renders about 5 fps, so a frame trails the tend log by roughly half a second; each "answer" frame was picked because the halo is wide in it, not by a clock.

| Letter | File | Notes |
|---|---|---|
| a | a-answer-{low,medium}.jpg, a-settled-{low,medium}.jpg | Halo, sparks (cubes Low, balls Medium), tend toast. Settled frames are 1.6 s+ later, halo gone. At Medium the travelers inside the halo read gold. |
| a High | a-high-attempt-no-answer.jpg | NOT MET: in three High runs no tend wrote a toast and no frame shows the halo near its widest (High renders slower; the tends that landed did not restore the glow, so no line). |
| b | b-take-{low,medium,high}.jpg | "Taken · +1.2 vitality · hold E to tend". |
| c | c-attempt-18-takes-no-tired-line.jpg | NOT MET: 18 takes at 1.35 s spacing never crossed into tired; credits stayed 1.0-1.2, so the glow never fell below 0.55. |
| d | d-hud-tab-classic.jpg, d-hud-tab-minimal.jpg, d-minimal-take.jpg, d-minimal-tend.jpg | HUD tab shows "HUD layout · Classic" / "HUD layout · Minimal"; take toast and tend moment in Minimal. |
| e | e-plate-closed-after-harvest-and-tend.jpg, e-plate-open-after-R.jpg | No plate after take+tend; R opens "Flow · field restore / Reserve · repair-rights". |
| f | f-reduced-motion-medium.jpg | Halo and toast, no spark ring (the row of dots on the left is the older tend sparks, also on main). |
| g | g-mobile.jpg | Halo with cube sparks. |
| h | h-step-closer-{classic,minimal}.jpg, h-journey-note.jpg, h-compost-moment-classic.jpg | Step-closer: E pressed out of reach; the toast slot stays empty in both layouts (clean-yard hide, as on main). Journey: J panel lists "First mercy harvest at the glow (+1.2)". Compost: the log shows "first compost" at this moment; the Pickup toast is a clean-yard suppressed slot, so no line shows. |
| i | i-before-take-*.jpg, i-before-tend-*.jpg | Main: old take line "Sanctuary ember still glows · +1.2 vitality · hold E to tend"; on tend the credit plate has opened itself and holds the top, so the old tend line does not show; no halo. |

No tree people in any frame: bodies are skin and cloth; the only gold on a body is the halo wash.
Sheet: sheet-before-after.jpg (rows main take, head take, main tend, head tend; columns Low, Medium, High).
