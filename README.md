# TEND-FEEL-2 stills (PR #1427): HELD, Clerk nit 1 at High not met

Head 119dc337189257467636088be6b18e3d179b2fb5 (tree a4ad740d064421d86e281392617151663c937173) vs main fb103c4842ea9463708a1757bca078a551d4a253 (tree 1bffaaa5).
Real client, debug build (CARGO_PROFILE_DEV_DEBUG=0, rustc 1.100.0, own target dir), Xvfb + lavapipe 1280x800, UI on, real xdotool keys and clicks. POWRUSH_* unset.
Binary md5: head 89527e57de5f4a4c4923866182aaf408, main 67c22cd63055f09519448f4215889d33.
Driver: Lead's gameplay-audit-1/tend-feel-2/tools/drive2.sh, copied as drive.sh. Changes: asset root and fixtures come from each build's own checkout, own /tmp prefix, and clip fps/width/crf are env knobs. Scripts are Lead's a-tend / a-fight / a-hw moves, plus extra shots and an Esc→HUD tab shot (99-hudtab).
Settings JSON is written before boot: graphics_preset low/medium/high and hud_preset classic/minimal. Every run ends on 99-hudtab, which shows "HUD layout · Classic" or "· Minimal".
Seeds: "fresh" is an empty user dir (Sanctuary). "heartwood" is the repo's tests/fixtures/f-book/data/*.json save plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"}, a fixture save, not a played arrival.

Folders: tend-{head,main}-{low,medium,high}, hi2-{head,main}-{a,b} (High, full-res clip), fight-{head,main}-medium-classic, fight-head-medium-minimal, fight-head-low-classic, orb-{head,main}-medium-classic, orb-head-medium-minimal. clipframes/ holds frames pulled from the clips (index = frame number in the mp4).
Clip timing: x11grab at 12 fps (hi2 runs about 8.3 fps real at full res). The game renders far slower at High (frames repeat about 5x), so clip-frame times are wall-clock.

Findings:
- a) Medium: the wash reads as a translucent tan/pink disc around the gold glow. A traveler overlaps its edge with their own colours visible: clipframes/tend-head-medium-clipframe068 (about 5.7 s into the clip). Low: a faint ring, clipframes/tend-head-low-*.
  High: in neither head nor main does any still or clip frame show a separable halo. The only visible swell is the glow's own tend burst (mercy_harvest_nodes pulse_harvested_nodes, scale up to 1.38x, same code on both). Travelers are beside the glow at that moment (hi2-head-a clipframes 066–072), but the halo itself cannot be read, so Clerk nit 1 is NOT met.
- b) Tend line "Sanctuary · Tended the glow · +0.4 harmony" (top centre). Low clip: on for 32 frames, about 2.67 s, for the second tend; the first tend's line ran 45 frames, about 3.75 s (first-session calm queue 3.4 s). Medium clip: 31 frames, about 2.58 s. High: only the first-session line shows (hi2-head-a 05–09 on, 10 gone); the second tend hit a Resting glow, so a 2.6 s High clear is not shown.
- c) Fight, Medium: approaching shows card "Sanctuary · Walk to a glow" + plate "Walk to a glow" + foe plate "Click or 1 to strike". In reach: card "Sanctuary / Tend three glows", bottom-right AbilityTip "Strike: left click, right trigger or 1 / Plate, 3 s, incoming damage reduced by 30%. / Wall, 4 m, 4 s, blocks shots." Strikes land (04-first-hit). Same in Minimal (card top right). Main in reach still shows "Walk to a glow" on the card and plate.
- d) Orb, Medium: card "Heartwood · E · Tend the glow" + plate "Hour three held · this book is yours to keep · H hides" (main: "Walk to a glow"). A glow in reach keeps "tap E take · hold E tend" under "Heartwood · Hold E · Tend" (02-hw-walk). Minimal: no Now card (known gap), strip and prompt show.
- e) Sanctuary: "tap E take · hold E tend" in reach (tend 01-near-glow). Out of reach, no foe or orb: "Walk to a glow" (fight 01-approach-sign). At spawn the plate is "WASD walk · Space jump · Shift sprint".
- f) No tree people: hero in blue, travelers in dark, maroon or orange clothes.
- g) H in a fight leaves the AbilityTip up. H at the orb hides the strip. h) Low fight shot. i) AbilityTip and strip both show in Minimal. Rebound Use key not shot.
