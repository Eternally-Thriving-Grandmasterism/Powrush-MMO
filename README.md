# HEARTWOOD-LOOK-2 stills (PR #1429)

Head c1ab6cc27a272b1aaae097fac7787b51e04989ea (tree 7929dd9c24f20417f5ecbb7418bb9dc8051cf2e1) = AFTER. Main 183780bdcaf73a7ac402b58c50318829e3ce5e9a = BEFORE.
Real client, debug build (strip-debug copy of the shared-target build), rustc 1.100.0, Xvfb + lavapipe 1280x800, UI on, real xdotool keys/clicks/wheel, POWRUSH_* unset, JPEG q90.
Binary md5 (stripped): head af0ff6dc1c4f942afddd5c7519e0cee9, main 43a5673faaa54f46b9522f202d7cd647.
Driver: Lead's gameplay-audit-1/heartwood-look-2/tools/drive2.sh, copied as drive.sh (asset root and fixtures from each build's own checkout, own /tmp prefix). Settings JSON written before boot: graphics_preset low/medium/high, hud_preset classic (or minimal for *-minimal). Every hp/yd run ends on 99-hudtab showing "HUD layout · Classic" or "· Minimal".
Seeds: "fresh" = empty user dir (Sanctuary yard). "heartwood" = the repo's tests/fixtures/f-book/data/*.json fixture save plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"} (a fixture save, not a played arrival). Heartwood path is Lead's (Continue, Class, Save character, Continue, 40 s).
Wheel zoom (scroll in) is the only camera control used.

Folders (before = *-main-*, after = *-head-*):
- hp-{main,head}-{low,medium,high}: Heartwood. 01 arrive at the orb, 02 w2, 03 pond whole, 04..08 zoomed in (ward posts, pond edge with the hero), 09 wide.
- hp-{main,head}-medium-minimal: same in Minimal (01 arrive is the g frame).
- yd-{main,head}-{low,medium,high} and yd4-{main,head}-high: Sanctuary. 01 spawn, then walks to the yard rim and zooms.
- fp-{main,head}-{low,medium,high}: yard fence close-ups. Same walk to the rim, zoom 2, then six steps south of 0.6 s each (01-s1..07-s7), so the same post shows before and after. Posts are the short A-braces under the rail.
- x-*, x2-*, yd3-*: scouting runs on head only, kept for the record.
- sheet-before-after.png: pairs, left = before, right = after.

Pairs used for the CUT frames:
a) ward post: hp-*-low-06-zoom3-d2, hp-*-medium-06-zoom3-d2, hp-*-high-06-zoom3-d2 (hero beside it; main high 04/08 also show the khaki post)
b) yard fence post and rail: fp-*-low-03-s3, fp-*-medium-06-s6, fp-*-high-05-s5 (a post and its rail, hero beside it at High)
c) pond whole: hp-*-{low,medium,high}-03-pond; hero at the edge: hp-*-{low,medium,high}-07-zoom3-w / 05-zoom3-d
d) arrival: hp-*-{low,medium,high}-01-arrive, wide: hp-*-medium-09-wide
e) Sanctuary spawn: yd-*-{low,medium,high}-01-spawn
f) crowns: hp-*-medium-01-arrive (spruce left, broadleaf top right), hp-*-low-07-zoom3-w (broadleaf crown at the pond), yd-*-medium-01-spawn
g) hp-*-medium-01-arrive (Classic) and hp-*-medium-minimal-01-arrive (Minimal)

Findings:
- Ward posts: pale khaki/sage before, plum-violet after at all three presets. No tan, khaki or beige post in any head Heartwood frame (checked by eye and a colour scan; the remaining warm hits are the amber orb, the deer, hair and skin).
- Yard fence: tan rail and braces before, royal purple after, at all three presets; a post with its rail at Low, Medium and High.
- Pond: dark see-through teal before, flat opaque sapphire after; reads as water, not a hole. The hero's blue jacket stays readable against it (hp-head-high-05-zoom3-d, hp-head-low-04-zoom3).
- Floor: mean of the bottom-left crop of 01-arrive, before to after: Low 130.7 to 116.1 green, Medium 117.9 to 103.7, High 120.4 to 108.2 (about 11 to 12 percent darker, still green).
- Crowns: broadleaf crown reads greener and cooler than the lime (Low zoom3-w crown mean RGB 59,125,44 to 61,146,53; Medium 22,114,37 to 19,135,51); the change is modest in the frame. The spruce is unchanged. Sanctuary spawn: the left crown mean 50,116,5 to 28,117,8.
- Plates: nothing is hidden. Classic arrival shows the card "Heartwood · E · Tend the glow" and the plate "Hour three held · this book is yours to keep · H hides". Minimal has no Now card (the known gap) and the plate shows.
- No tree people: hero in blue, travelers in dark or orange clothes, the deer orange; no leaf, bark, green or jade on any body.
- Not shot: i) banned-family share; k) crown against the camera; a Sanctuary High before/after pair beyond spawn/yd4.
