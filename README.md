# FIGHT-HUD-1 real-client stills (evidence branch, not part of the commit)

PR: Eternally-Thriving-Grandmasterism/Powrush-MMO#1432 (draft). Head `e4a798ad34fa9ce511889111dee07b55ee4c96f6`, tree `0f138ea66edca25fd50b215f530f20f6e9258c37`, single parent main `fe48f6147d5f0afbbb94acffa693efdbab80a058`.
Before = main fe48f614; after = the head. No image is in the commit.

## Build and rig
- Cargo `dev` profile (unoptimized + debuginfo), rustc 1.100.0, `-j2`, shared target `/workspace/fd1-target`, then `objcopy --strip-debug`. Binary md5 (stripped): head `d7b6996deab46d4e7a69455634626f0f`, main `4c7c9cbb3ea8722fece80b352ec68c57`. Unstripped md5: head `4f1e595cc39c9b50a92c170e7138c882`, main `78d682898020ef89df588f54d6fd8842`.
- Real client under Xvfb 1280x800x24 + lavapipe (Vulkan), UI on, `POWRUSH_NET=off`, real xdotool keys and clicks, one still per frame (ffmpeg grab, JPEG q78 here). Driver: Lead's `drive2.sh` copied as `tools/drive.sh` (same env and seeding rules).
- HUD layout and graphics preset come only from `powrush_settings.json` ({age_confirmed, graphics_preset low|medium|high, brightness 1.0, graphics_banner_seen, hud_preset classic|minimal}); no env var, flag or lever was added. Each run ends with Esc then the HUD tab (`99-hudtab`), which reads "HUD layout · Classic" or "· Minimal".
- Seeds: `fresh` = empty user dir plus that settings file, character made with real clicks. `heartwood` = the existing `tests/fixtures/f-book/data/*.json` plus `powrush_hex_current.json` = {"v":1,"hex_id":"heartwood"}. No save was edited by hand otherwise.

## Frames (folder = run, name = shot)
| Frame | Before (main) | After (head) | What it shows |
|---|---|---|---|
| a Low / Medium / High tip | n-main-{low,medium,high}/*-reach | n-head-{low,medium,high}/*-reach | after: "Strike: click, trigger or 1" over "2 Plate · 3 Wall", two lines; before: four lines |
| b Minimal tip | n-main-medium-minimal/*-reach | n-head-medium-minimal/*-reach | same two lines in Minimal's action bar |
| c after the kill | n-k-main-{low,medium,high,medium-minimal}/*-k1..k4 | n-k-head-.../*-k1..k4 | after: card "Sanctuary / Tend three glows" over bottom "Walk to a glow" (once); before: "Sanctuary · Walk to a glow" on the card and again at the bottom. Minimal's card sits top right |
| d spawn | n-main-medium{,-minimal}/*-spawn | n-head-medium{,-minimal}/*-spawn | bottom prompt shows the walk-and-jump keys; card keeps "Sanctuary · Walk to a glow" |
| e Plate dim | n-e2-main/*-p1..p6 | n-e2-head/*-p1..p6 | key 2 pressed in reach: "2 Plate" dims from p2 on, "3 Wall" stays bright |
| e Wall dim | MISSING | MISSING | see Gaps |
| f Vaultlance tip | n-f-main/*-reach | n-f2-head/*-reach (+p2..p5 show "2 Lance" dim after key 2) | after: "Strike: click, trigger or 1" over "2 Lance · 3 Step" |
| g Heartwood Classic / Minimal | n-g-main{,-minimal}/*-02-8s | n-g-head{,-minimal}/*-02-8s | bottom prompt "Walk to a glow"; Classic card reads "Heartwood / Answer the muster beacon · J Goals" (no repeat); Minimal has no card slot, prompt still says it |
| h no tree people | every frame with the hero or the foe | | hero blue with brown hair, Prowler purple (Sanctuary) or tan (Heartwood): no leaf, bark or green on a body |

`sheet-before-after.jpg` puts main beside head for each row.

## Gaps
- **e, Wall dim (key 3) is missing.** Key 3 only raises the Wall inside the Threshold Sentry droid's shot tell (`wall_raise` needs `droid_tell`), and the droid lives at `DROID_HOME` (0,13) in Heartwood. On the f-book + heartwood seed I walked the hero down the x=0 line to the fence (`wall-search/`) and the droid body never showed and the tip never appeared in its reach, so no real key 3 could dim Wall. I did not fake it. Key 3 pressed against the Prowler (e2 w1..w6) does nothing, so " · 3 Wall" stays bright there.
- The "·" reads close to a dash at 12.9 px (Lead's gap 6).

