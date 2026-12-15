# HEARTWOOD-LOOK-1 stills (PR #1426)

Head df3f6224da371090e4fd27ba513b6202b6cbdb2b (tree 1bffaaa5f8590b9947afafdb386cd27ecbbd7ad6) vs main 060a6d2479db83b35962efe8a857161c40f4367f.
Real client, debug build (CARGO_PROFILE_DEV_DEBUG=0, toolchain 1.100.0), Xvfb + lavapipe, 1280x800, JPEG q88.
Binary md5: head 67c22cd63055f09519448f4215889d33, main a6afa5ec5d13f214a0a1c14f46a75d80.
POWRUSH_* unset. Settings JSON written per run: quality preset (low/medium/high) and hud_preset (classic/minimal).

Seed: the repo's tests/fixtures/f-book/data/*.json save, plus powrush_hex_current.json {"v":1,"hex_id":"heartwood"}. This is a fixture save, not a fresh player.
Path into Heartwood (Lead's): Continue, Class, Save character, Continue, wait 40 s (22 s start at High).

Folders:
- hw-{head,main}-{low,medium,high}: Lead's six frames per level (01 arrive at orb, 02 walk, 03 east = wide, 04 back, 05 west = away, 06 north). Classic.
- faces-classic, faces-minimal (Medium): 00 Esc->HUD tab, 01/02 arrive, 03/03b after one E, 04/04b after second E, 05 H pressed (prompt hidden), 06 H again, 07/08 walked away.
- keyf-classic (Medium): settings key_use "f"; 01 arrive, 03/03b after one F.
- sanc-{head,main} (Medium): fresh save, Sanctuary spawn and five turns.

Findings:
- Classic: card reads "Heartwood · E · Tend the glow" / "Heartwood · Tended · let it breathe" / "Heartwood · Tired · let it breathe", goal line "Answer the muster beacon · J Goals" under it; away "Heartwood · Walk to a glow". Bottom-right prompt "Walk to a glow" at the orb.
- Minimal: the Now card (ClimateState) does NOT show in any frame (01-08); HUD tab confirms "HUD layout · Minimal". Main's own test hud_bare_hbr7_minimal_well_and_climate_stay_hidden pins ClimateState hidden InYard on Minimal.
- Crownstone slab: not shown on head in any frame (f-book always has a goal waiting). "E · See the Crownstone" not reached.
- key_use f: card follows ("Heartwood · F · Tend the glow").
- Sanctuary head vs main: same layout and words; only walker positions differ.

- faces-minimal-main (main 060a6d24, Medium, Minimal, f-book Heartwood, same path): 01 arrive at the orb. The old "Threshold node" card is hidden too; the slab "Crownstone · integrity 1 · path Unset · E Witness" shows top right. Added after Core ruling 7728844436 (b is Classic only).
