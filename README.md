# CLASS-KIT-1 stills (evidence only, not part of the card commit)

PR #1409, card head 1c27cfe22951ef5d732467b07290e2333136c565, expected tree 0e21e63c18700a060e1a7b6b1cfd2414d7b4ea6e. Baseline main 8924dd55faa42fd8340af70b068cb00f925c6e99.

Shipped binaries only, no scratch patch. Real client, Xvfb + lavapipe, 1280x800, UI on, seeded f-book save.
- Class set by a saved powrush_persona.json (presentation.class "Skylance" or "Legionnaire"), copied into the user dir before boot.
- Shell find set by powrush_finds.json {"names":["Yard-Worn Tend Hook"],"equipped":"Yard-Worn Tend Hook"} (after-legshell-medium).
- HUD preset by save edit "hud_preset":"classic" (or "minimal" for after-sky-medium-minimal), proven by each run's 10-hud frame (Esc, HUD tab).
- 01-tip: key tip near the Prowler. 06-lance-strip: the grey lance strip during the tell after key 2. 07a-tip-ready / 07-tip-dimmed: the tip before key 2 and during the rest (Line lance dimmed).
- after-class-btn-cls1 / cls3: the persona screen class button cycled to Legionnaire and Skylance.
- after-leg-high: the Prowler stayed out of reach, so no tip frame at High for the Legionnaire.

## Added for Core's VOTE HOLD 7672225474: Legionnaire at High (SCRATCH BUILD)
stills-scratch-tp/scratch-tp-leg-high-*: head 1c27cfe2 plus the scratch F10 teleport patch (stills-scratch-tp/scratch-tp.diff, client/src/lib.rs only), built in the throwaway worktree /workspace/cook/ck1-tp and never committed to the PR. F10 puts the player 2.2 m from the Prowler's home. Legionnaire persona, High, Classic by save edit; 10-hud from the same run shows "HUD layout · Classic".
