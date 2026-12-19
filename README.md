# HUNT-SKIN-1 (#1442) stills, Hands (Bot 1)

Evidence only. Nothing here is in the PR branch (cursor/hunt-skin-1, head 8fd72e0f0f93162ff269a36d4865dbe0babea2fc). Before = main 6c31e17dcb41130d93bff6ea414c6cc4f6d92069.

## How these were shot
- Real client, 1280x800, lavapipe (Vulkan) on Xvfb, UI on, real xdotool keys and clicks, ffmpeg x11grab. All POWRUSH_* unset (count 0 in every *.powrush_env_count).
- Binaries: /workspace/cook/hs1-bins/head (md5 b0d563190746649f979005712bee7ba2, built from 8fd72e0f, tree 612b94ba; strings Carcass and ScrapDrop present) and main (md5 78ef24c00cb5af5976b0d42d0e3b3e93, built from 6c31e17d; neither string). Dev profile, debuginfo stripped.
- Each run has a fresh profile unless said. graphics_preset and hud_preset set in powrush_settings.json before boot. Each run ends in the Esc menu: *-99-hudtab (HUD layout) and *-99-comfort (Graphics).
- Run names: a-* first kill-to-skin script (K/Khi: gem take, step back for "far", step in for "near", short hold, full hold); b-* rerun skin script (B/Bhi) and p-* (S); e-* Minimal; h-* Heartwood Sentry runs (H..H7).
- Frame names: k12..k20 fight and kill, g1/g2 body appears, t1 after the gem E, b0/far/near reach, h05 mid short hold, rel after letting go, h1a/h1b second hold, added after the hold, after, satchel (I), skills (M), fin.

## Frames against the CUT
- a) Body, Low/Medium/High, Classic: head g1 shows the royal-purple Prowler body beside the gold gem; the gem is named "Neighbour's Mend Spindle / E Take". Out of reach (far) the body reads "Prowler" alone; in reach after the gem is taken (near) "Prowler / Hold E Skin". Main g1 shows no body. Met.
- b) Skin: Low (a-head-low, b-head-low), Medium (b-head-medium, p-head-medium) and High (a-head-high): mid-hold the body is there, a short hold let go leaves the body (rel), the full hold gives "Hide added" at the top, the body goes, and the satchel reads "Hide 1 · Scrap 0"; session hide 1, skinning_xp 15. Met.
  - Odd runs, hide 0: a-head-medium (first Medium) and e-head-medium-minimal (first Minimal) lost the body during the second hold with no "Hide added"; hide 0, skinning_xp 0. The reruns b-head-medium, p-head-medium and e2-head-medium-minimal skinned normally. b-head-high: the gem was never taken, so the label stayed on the gem ("E Take") and the body was not skinned (staging).
- c) E has one owner: g1 gem named with "E Take" while the body is near; t1 after the gem is taken the body reads "Hold E Skin". Met.
- d) Camera, High and Medium: framing steady through kill, hold and skin; no gold cone or hero head filling the screen. Met.
- e) Minimal, Medium (e2-head-medium-minimal): body, "Hold E Skin", "Hide added", satchel "Hide 1 · Scrap 0"; 99-hudtab reads "HUD layout · Minimal". No dead copy seen. Met.
- f) No tree people in any frame. Met.
- g) Skills: head fresh profile "Skinning · Lv 1" and "Total · Lv 6"; main fresh "Total · Lv 5" with no Skinning line. After the skin the head still reads "Skinning · Lv 1" (15 XP). Level-up "Skinning · level 2" not shot (if easy). Met.
- h) Sentry Scrap, Heartwood, Medium: head s0-s2 shows a steel-blue block by the hero, named "Scrap" (h, h3, h4 runs); main shows none. The take was not shown: after E taps and steps the block is gone in later frames, no "Scrap added" was caught, and every h session reads scrap 0. Part met (drop and colour yes; take and "Scrap added" not shown).
- i, j, k, l (if easy): not shot.

## Look notes
- In Heartwood a large gold disc sits in front of the hero by the Scrap, and the "Scrap" name plate sits on that disc, not over the steel-blue block.
- sheet.jpg is the before/after contact sheet. aborted-* folders are runs stopped because another cargo build overlapped; not used.
