# PLACEHOLDER-SWEEP-1 stills

Card PR: https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/pull/1422
After = head `b5425e619c390a5bb9d90633cbc2ead3b2897e32` (one commit; parent `270e3225e7d14e70a16a6b89bb7062ef907d4419` = main; tree `a4163c31dbc58ce67d828b773c62f2f8366f7705`).
Before = main `270e3225`.

Rig: Xvfb + lavapipe, 1280x800, real client binary (debug build), Classic HUD layout in every frame, fresh Play (Sanctuary) unless noted, preset set in powrush_settings.json. Frames are real screen grabs (JPEG q88). Files named "crop-" are enlarged crops of a full frame, not new captures. No tree people in any frame: every hero and traveler body is blue, skin or cloth; the deer is orange.

| Letter | File(s) | What it shows |
|---|---|---|
| a | a-hero-path-{low,medium,high}-after.jpg | Hero from behind on the stone path. Low: licensed rig, no shadow. Medium/High: rig with cast shadow. Purple path stones. |
| b | b-deer-{low,medium,high}-after.jpg | Orange four-legged deer, purple stones, green strip behind the fence. |
| c | c-stones-{low,medium}-crop.jpg (+high) | Crops of the a frames: slab stones at Low, purple Kenney stone at Medium. The camera's zoom pitches up over the hero, so a ground close-up cannot be framed; these are crops. |
| d | d-rock-low-crop.jpg, d-rock-medium-crop.jpg, d-rock-medium-main-crop.jpg | Grove-edge rock at (9.5,-7.0), crops. Low: lumpy boulder. Medium: a small dark flat stone in shade, identical on main (Kenney stone, unchanged by the card); it is barely visible. |
| e | e-before-{a,b}-{low,medium,high}.jpg | Same two scenes on main: blue capsule mannequin at Low, capsule deer, beige stones. |
| f | f-heartwood-medium-{1,2}.jpg | Heartwood at Medium (rig hero, purple stones, orange deer). Realm 1 / 4 yard rock: NOT reachable, see below. |
| g | g-mobile-hero.jpg | Mobile preset: rig hero, no cast shadow. |

Realm 1 / 4 (yard rock boulder): not reachable in the real client. The realm is read from data/powrush_local_session.json, but at boot sync_place_dress_from_travel resets the dress realm from the place (Sanctuary 0, Heartwood 2, Depths 3). I seeded realm 1 and realm 4 saves; the log said "local session restored" and the yard stayed realm 0 with no yard rocks. No frame faked.

Sheet: sheet-before-after.png (rows: before a, after a, before b, after b; columns Low, Medium, High).
