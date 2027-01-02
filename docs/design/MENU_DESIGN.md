# Menu design: Title, character creator, pause, settings, keybinds and credits (MENU-DESIGN-1)

Card MENU-DESIGN-1, docs only. It follows Core's CUT on issue #1169 (comment [8295633714](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/1169#issuecomment-8295633714)) and the Lead RETURN (comment [8295711484](https://github.com/Eternally-Thriving-Grandmasterism/Powrush-MMO/issues/1169#issuecomment-8295711484)), under Sherif's delegation t3825u. The RETURN takes precedence where it settles or changes a point in the CUT. Sherif keeps the veto through merge-note stills. Every path and line cite was read at main `90f7a0186e9629101e323ad7ac99b8eb72dfcb35`.

This page sets the requirements for later menu build cards. Nothing below changes the game by itself. A card claims an improvement only with the tests and stills in section 5 and the measurements in section 6.

## 1. Directives, scope and gate

Sherif's directives (verbatim):

- t3836u: "Cool. The menu should be similar to MMOs such as World of Warcraft, Conquer Online, Wildstar and similar, but Best in all regards in comparison to deliver the ultimate experience to end users of Powrush-MMO!"
- t3837u: "As we polish graphics of game also do same for UI and UX overall."
- t3838u: "For AAA look with themes, styles, details all matching the inmersive universe of Powrush-MMO properly throughout everything similar to how Diablo 2 did it for itself and World of Warcraft."
- t2772u: full tutorials for new players, which can be hidden and restored from Settings. Tips stay off by default.

**Gate (Sherif t3809u, verbatim):** "This makes sense in reality, and reflects well in game. Make sure game systems and loops make sense like reality, without being annoying chores."

The t2772u entry is recorded as a summary, as the CUT records it; the other four are word-for-word quotations.

**Scope.** MENU-DESIGN-1 is docs only: this design doc and one index line in `docs/GDD.md`. No code, assets, networking, `server/` or save change. No new player-facing copy. No `client/**` change. No test removed. Lore canon files and Sherif's rulings outrank TOLC meta-docs. t3836u is the design goal; this page claims no superiority over another game. This page invents no theme, copy, name or threshold.

## Where the menus stand today

1. **Start.** Splash, then the age gate, then Title. A first run opens the persona creator once the age gate clears (`client/src/launch_menu.rs:603-622`).
2. **Title.** Play, Continue, Settings, Character, Credits and Quit, then the Online row, which is grey (`client/src/title_screen.rs:1931-1945`). Credits and Quit appear only with `LaunchMenuPlugin`, which owns their handlers (`client/src/title_screen.rs:1941-1944`).
3. **Character.** There is no separate character select (`docs/PHASE_U.md:5`). The persona creator has a live 3D preview (`client/src/creator_preview.rs:1-16`), and a class is required before Play (`client/src/title_screen.rs:1186`, `client/src/title_screen.rs:1629-1650`).
4. **Esc menu.** Esc opens the pause plate "the yard is waiting" with Comfort, Controls, HUD and Guide tabs (`client/src/title_screen.rs:216`, `client/src/title_screen.rs:776-800`). When a modal panel is open, one Esc closes only that panel (`client/src/ui_modal_esc.rs:1-12`).
5. **Settings.** Settings stay one plate, reachable from Title and from pause, with no second settings door (`docs/BLIZZARD_CRAFT_UX.md:54-56`). The HUD tab holds Edit HUD and Reset UI (`client/src/title_screen.rs:2732-2733`).
6. **Keybinds.** The keybind panel opens on O by default (`client/src/keybind_remap.rs:51`).
7. **Credits and licences.** The Title Credits row opens the licences screen on page 0 and is refused while the age gate holds (`client/src/launch_menu.rs:135-150`, `client/src/launch_menu.rs:305-321`). Licences also open from Guide (`client/src/title_screen.rs:2763`).

## 3. Benchmark

Final Fantasy XIV is added for its keyboard, mouse and gamepad menus and per-element HUD layout. Guild Wars 2 is added for its stepped character creation and interface-size options. Third-party game names are used as TM references only. Cells describe the version in the cited source; some official guides are older.

| Game | Title screen | Character select/create | Esc menu | Settings and HUD scale | Keybinds | Credits |
|---|---|---|---|---|---|---|
| World of Warcraft | A different login scene per expansion; a Menu button on the login screen since patch 11.0.0 [[1]](https://warcraft.wiki.gg/wiki/Login_screen) [[2]](https://warcraft.wiki.gg/wiki/Game_Menu) | War Within select shows up to four favourites at a live-rendered camp; creation starts from race, which determines available classes and starting area [[3]](https://gamerant.com/wow-tww-what-to-do-first-war-within-pre-patch-guide-start-prepatch/) [[4]](https://warcraft.wiki.gg/wiki/Character_creation) | Esc opens Options, Edit Mode, Log Out, Exit Game and Return to Game [[2]](https://warcraft.wiki.gg/wiki/Game_Menu) | Options gained a search bar in 10.0.0; Edit Mode moves HUD elements and imports or shares layouts; `uiScale` scales the UI [[2]](https://warcraft.wiki.gg/wiki/Game_Menu) [[5]](https://warcraft.wiki.gg/wiki/Patch_10.0.0) [[6]](https://warcraft.wiki.gg/wiki/Edit_Mode) [[7]](https://warcraft.wiki.gg/wiki/CVar_uiScale) | Under Options; nearly every key and action can change, for one character or all characters on the realm [[8]](https://warcraft.wiki.gg/wiki/Key_Bindings) | From the Game Menu on the login or character selection screen [[2]](https://warcraft.wiki.gg/wiki/Game_Menu) |
| Conquer Online | Enter leads to a login server interface; select a server and sign in [[9]](https://co.99.com/guide/faq/createcharacter.shtml) | Choose a profession, preview its actions and read its introduction, then choose an appearance and name; the cited guide then requires a re-login [[9]](https://co.99.com/guide/faq/createcharacter.shtml) | Options has an Exit entry: login or exit the game; Esc-specific behaviour unverified [[10]](https://co.99.com/guide/guides/setupint.shtml) | Separate music and sound volume; window or full screen; the cited official guide requires a restart after a resolution change; HUD scale unverified [[10]](https://co.99.com/guide/guides/setupint.shtml) | Options sets hotkeys for skills, items and actions, including modifier combinations [[10]](https://co.99.com/guide/guides/setupint.shtml) | unverified |
| WildStar | unverified | Select screen with character boosts; creation steps shown along the top: Experience, Race, Class, Path, Customize, Finalize [[11]](https://wildstar.fandom.com/wiki/Character_boost_guide) [[12]](https://wildstar.fandom.com/wiki/Character_creation) | Esc opens the in-game configuration interface [[13]](https://addonstudio.org/wiki/WildStar:CVars) | Esc configuration interface; UI supports user-created modifications [[13]](https://addonstudio.org/wiki/WildStar:CVars) [[14]](https://wildstar.fandom.com/wiki/User_interface); HUD scale details unverified | Wiki lists a Key and an Alt Key for commands, including Game Menu/Close Window [[15]](https://wildstar.fandom.com/wiki/Keybindings) | unverified |
| Diablo II | Original main menu offers Battle.net and Other Multi-player [[16]](https://di.diablowiki.net/Diablo_II_Manual) | Original creation chooses class and name, with a Hardcore checkbox; Character Selection screen chooses difficulty for a completed character [[16]](https://di.diablowiki.net/Diablo_II_Manual) [[17]](https://diablo2.wiki.fextralife.com/Character+Creation) | Esc toggles the Esc menu and exits other menus [[16]](https://di.diablowiki.net/Diablo_II_Manual) | Original settings and HUD scale unverified; Resurrected switches between modern and legacy graphics, with separate settings for each [[19]](https://www.pcgamer.com/diablo-2-resurrected-graphics-settings/) | Original manual lists configurable game controls; Resurrected remaps under Options, Controls [[16]](https://di.diablowiki.net/Diablo_II_Manual) [[20]](https://www.wowhead.com/diablo-2/guide/keyboard-shortcuts-pc) | unverified |
| Final Fantasy XIV | Title screen, then START; since 5.3 players can choose earlier expansions' title screens and music [[21]](https://ffxiv.consolegameswiki.com/wiki/Character_creation) [[22]](https://primagames.com/tips/how-change-your-final-fantasy-xiv-title-screen) | Creator rotates and zooms the preview with mouse or gamepad; background, gear and pose can change; returning to selection discards the unfinished character [[21]](https://ffxiv.consolegameswiki.com/wiki/Character_creation) | Esc opens the System Menu on keyboard; controller Start opens the main menu [[23]](https://www.destructoid.com/how-to-make-the-ui-bigger-in-final-fantasy-xiv/) | Separate Character Configuration and System Configuration; HUD Layout moves, hides, resizes and changes transparency of individual elements [[23]](https://www.destructoid.com/how-to-make-the-ui-bigger-in-final-fantasy-xiv/) [[24]](https://na.finalfantasyxiv.com/uiguide/know/know-hud/hud-layout.html) | System menu, tabbed keybinds; select an entry, then the next key press sets it [[25]](https://na.finalfantasyxiv.com/uiguide/know/know-hb/hotbar_shortcut.html) | unverified |
| Guild Wars 2 | Login screen offers language and selectable or random UI themes [[26]](https://wiki.guildwars2.com/wiki/Login_screen) | Select screen plays, creates or deletes characters and shows progress; creation is a guided ten-step process [[27]](https://wiki.guildwars2.com/wiki/Character_selection_screen) [[28]](https://wiki.guildwars2.com/wiki/Character_creation) | Esc opens Return to game, Options, Log Out and Exit to Desktop [[29]](https://wiki.guildwars2.com/wiki/Game_menu) | Options on F11; Interface Size Small, Normal, Large, Larger, plus DPI scaling; Dynamic HUD presets [[30]](https://wiki.guildwars2.com/wiki/Options) | Controls remappable in Control Options, with Restore Defaults; most mouse camera controls are fixed [[30]](https://wiki.guildwars2.com/wiki/Options) [[31]](https://wiki.guildwars2.com/wiki/Controls) | Separate in-game credits for the original release and expansions [[32]](https://wiki.guildwars2.com/wiki/Game_credits) |

Third-party names, including World of Warcraft, Conquer Online, WildStar, Diablo II, Diablo II: Resurrected, Final Fantasy XIV and Guild Wars 2, are trademarks of their respective owners and are used only as TM references. Later build cards take their fonts, frames, icons, sounds and copy from Powrush lore and art (bound 6).

### Sources

- [1] [WoW login screen](https://warcraft.wiki.gg/wiki/Login_screen)
- [2] [WoW Game Menu](https://warcraft.wiki.gg/wiki/Game_Menu)
- [3] [WoW character screen](https://gamerant.com/wow-tww-what-to-do-first-war-within-pre-patch-guide-start-prepatch/)
- [4] [WoW character creation](https://warcraft.wiki.gg/wiki/Character_creation)
- [5] [WoW patch 10.0.0](https://warcraft.wiki.gg/wiki/Patch_10.0.0)
- [6] [WoW Edit Mode](https://warcraft.wiki.gg/wiki/Edit_Mode)
- [7] [WoW uiScale](https://warcraft.wiki.gg/wiki/CVar_uiScale)
- [8] [WoW key bindings](https://warcraft.wiki.gg/wiki/Key_Bindings)
- [9] [Conquer Online character creation](https://co.99.com/guide/faq/createcharacter.shtml)
- [10] [Conquer Online options](https://co.99.com/guide/guides/setupint.shtml)
- [11] [WildStar character boost guide](https://wildstar.fandom.com/wiki/Character_boost_guide)
- [12] [WildStar character creation](https://wildstar.fandom.com/wiki/Character_creation)
- [13] [WildStar CVars](https://addonstudio.org/wiki/WildStar:CVars)
- [14] [WildStar user interface](https://wildstar.fandom.com/wiki/User_interface)
- [15] [WildStar keybindings](https://wildstar.fandom.com/wiki/Keybindings)
- [16] [Diablo II manual](https://di.diablowiki.net/Diablo_II_Manual)
- [17] [Diablo II character creation](https://diablo2.wiki.fextralife.com/Character+Creation)
- [19] [Diablo II: Resurrected graphics](https://www.pcgamer.com/diablo-2-resurrected-graphics-settings/)
- [20] [Diablo II: Resurrected controls](https://www.wowhead.com/diablo-2/guide/keyboard-shortcuts-pc)
- [21] [FFXIV character creation](https://ffxiv.consolegameswiki.com/wiki/Character_creation)
- [22] [FFXIV title screen](https://primagames.com/tips/how-change-your-final-fantasy-xiv-title-screen)
- [23] [FFXIV system menu](https://www.destructoid.com/how-to-make-the-ui-bigger-in-final-fantasy-xiv/)
- [24] [FFXIV HUD layout](https://na.finalfantasyxiv.com/uiguide/know/know-hud/hud-layout.html)
- [25] [FFXIV keybinds](https://na.finalfantasyxiv.com/uiguide/know/know-hb/hotbar_shortcut.html)
- [26] [GW2 login screen](https://wiki.guildwars2.com/wiki/Login_screen)
- [27] [GW2 character selection](https://wiki.guildwars2.com/wiki/Character_selection_screen)
- [28] [GW2 character creation](https://wiki.guildwars2.com/wiki/Character_creation)
- [29] [GW2 game menu](https://wiki.guildwars2.com/wiki/Game_menu)
- [30] [GW2 options](https://wiki.guildwars2.com/wiki/Options)
- [31] [GW2 controls](https://wiki.guildwars2.com/wiki/Controls)
- [32] [GW2 game credits](https://wiki.guildwars2.com/wiki/Game_credits)

The CUT's source list has no source [18], and its table cites none. The numbering is kept as given.

## 4. Per-surface plan

"Best benchmark" names the behaviour the CUT selected as a reference for that surface; it is not a measured ranking. Numbers in square brackets point to the sources in section 3. Every requirement is for later build cards.

### 4.1 Title

- **Best benchmark.** WoW gives each expansion its own login scene [1], and FFXIV lets players return to earlier expansions' title screens and music [21, 22]; GW2 lets players pick a theme [26].
- **Powrush today.** A 420 px plate sits in a large empty field (`client/src/title_screen.rs:204`), with an 11 px hint (`client/src/title_screen.rs:3197`), and Classic and Minimal look identical.
- **Requirement (TITLE-LAYOUT-1).** Compose the Title across the full screen over the yard already shown on Medium and above (`client/src/launch_menu.rs:51-56`), using Powrush lore and art, with no menu theme invented for an unwritten race. Keep Play, Continue, Settings, Character, Credits and Quit reachable, and keep the Digit1/2/3, Enter and Esc shortcuts (`client/src/title_screen.rs:3506-3540`) alongside arrow-key and pad focus (`client/src/launch_menu.rs:90-130`). Offline Title needs no account login. Keep the Online row visible and disabled (bound 1).

### 4.2 Character select and create

- **Best benchmark.** WildStar and GW2 show creation as a clear sequence [12, 28]; FFXIV gives mouse and gamepad control of the preview [21]; WoW shows saved characters together [3].
- **Powrush today.** The creator has a live 3D preview (`client/src/creator_preview.rs:1-16`): a 420x620 texture (`client/src/creator_preview.rs:34-35`, `client/src/creator_preview.rs:221`) rendered by its own camera (`client/src/creator_preview.rs:392-400`) and shown as an image (`client/src/creator_preview.rs:254`). Back, Next and "Save for later" are hidden behind More options (`client/src/title_screen.rs:6212-6234`). The 14 rows are flat when unfolded. Every step shows the same heading, recorded in the CUT as "CHOOSE A CLASS"; the stored heading is `PERSONA_HEADING` (`client/src/title_screen.rs:1189`). Esc does not close the first-run creator (`client/src/launch_menu.rs:603`, `client/src/launch_menu.rs:622`), and pad East is ignored while the creator is open (`client/src/launch_menu.rs:115`).
- **Requirement (CREATOR-LAYOUT-1, CHAR-SLOTS-1).** Keep the live 3D preview and reuse it for local character slots when CHAR-SLOTS-1 lands. Keep Back, Next and "Save for later" visible on every step. Group the 14 rows by the existing six steps (`client/src/title_screen.rs:1075-1082`) and give each step its own heading instead of "CHOOSE A CLASS" on every step; headings come from Lead (section 9). Remove the dead grey "Online story help · not available yet" row (`client/src/title_screen.rs:10528`). Give keyboard and pad the same back action, including the first-run creator. Keep "Save for later" so leaving doesn't discard progress.

### 4.3 Esc menu

- **Best benchmark.** WoW and GW2 separate return, options, logout and exit into a short list [2, 29].
- **Powrush today.** 14 Comfort rows are squeezed to pad 3/gap 1, and 16 Controls rows to pad 1/gap 1 (`client/src/title_screen.rs:2488-2500`); Resume, Title and Quit are narrow and centred against full-width rows. Pad focus skips Controls bind rows and Edit HUD (`client/src/title_screen.rs:4063`).
- **Requirement (ESC-MENU-1).** Use the shared spacing tokens (`client/src/ui_kit.rs:72-77`) and align the main actions, with Resume first in focus. Preserve UI-MODAL-ESC-1: one Esc closes only the open panel (`client/src/ui_modal_esc.rs:1-12`). Every enabled control is reachable by keyboard and pad.

### 4.4 Settings and HUD scale

- **Best benchmark.** WoW has searchable options and draggable HUD layouts [2, 5, 6]; FFXIV sizes each HUD element [24]; GW2 combines interface-size presets with DPI scaling [30].
- **Powrush today.** `TYPE_MAX` is 22.0 (`client/src/ui_kit.rs:68-69`; `scaled_px` `client/src/ui_kit.rs:85-87`; `title_menu_label_px` `client/src/title_screen.rs:3211-3215`), fit budgets assume 720p (`client/src/title_screen.rs:2488-2500`, `client/src/title_screen.rs:3322`), and `UiScale` is unused. The minus/plus targets are tiny and combat-text chips wrap to 3 lines (`client/src/title_screen.rs:2488-2500`, `client/src/title_screen.rs:2734`). Layout tests cover 1280x720, 1920x1080 and 1280x800 (`client/src/title_screen.rs:12152-12156`), and 2560x1440 at scale 2 (`client/src/launch_menu.rs:557`, `client/src/ui_frame.rs:290`). There is no 3840x2160 layout test.
- **Requirement (HUD-SCALE-1, UI-SETTINGS-1).** HUD-SCALE-1 lifts the 22 px clamp and adds automatic and user scale; text scale stays separate (ruling 2, section 6). Enlarge the tiny minus/plus targets and stop combat-text chips wrapping to 3 lines. Keep one settings plate, with Edit HUD and Reset UI (`client/src/title_screen.rs:2732-2733`). Add 3840x2160 layout tests and keep the existing ones.

### 4.5 Keybinds

- **Best benchmark.** WoW saves bindings per character or for all characters on a realm [8]; FFXIV splits bindings into tabs and captures the next key press [25].
- **Powrush today.** `client/src/keybind_remap.rs` has no pad or arrow navigation. A Dec 22 still showed the journal behind the panel; whether this still happens on current main is unverified.
- **Requirement (KEYBIND-NAV-1).** Add pad and arrow navigation, with the same focus order. Recapture on current main and require the modal to cover or hide what is behind it if the journal still shows. Keep Esc as pause, the defaults and `FIXED_KEYS` (`client/src/keybind_remap.rs:1-18`, `client/src/keybind_remap.rs:259-269`), and fix the K3 naming (ruling 3).

### 4.6 Credits

- **Best benchmark.** WoW keeps Credits on the pre-game menu [2]; GW2 keeps credits for each expansion [32].
- **Powrush today.** The Title already has a Credits row (`client/src/title_screen.rs:223`; `client/src/launch_menu.rs:26`). The CUT left what it shows unverified; on this main, reading the code shows that it opens the licences screen on page 0 (`client/src/launch_menu.rs:135-150`), and the test at `client/src/launch_menu.rs:305-321` covers that. Music credits stay hidden until a track ships (`client/src/title_screen.rs:502-528`), and licences also open from Guide (`client/src/title_screen.rs:2763`; `client/src/licences_screen.rs:12-16`).
- **Requirement.** Lead names the Credits content (section 9). Credits must be readable, scrollable and closable by keyboard and pad, and must pass the dead-copy census. Music stays uncredited before its track ships.

## 5. Bounds for later build cards

Every later build card meets these requirements. Missing any one is a RETURN.

1. **Online grey stays.** The Online row stays visible and disabled on Title and pause, "Online — off (no listen)" (`shared/title_house_proof.rs:30`; `client/src/title_screen.rs:1945`, `client/src/title_screen.rs:2778`; `docs/LAUNCH_UX.md:30`). No change to networking.
2. **Tips.** Full tutorials for new players can be hidden and restored from Settings (t2772u). A fresh profile and a missing key keep tips off (`shared/local_settings.rs:660-662`, `shared/local_settings.rs:2367-2370`, `shared/local_settings.rs:716`, `shared/local_settings.rs:727-728`), and the Settings row (`client/src/title_screen.rs:2612`) restores them.
3. **Creator.** The live-preview creator is kept, with Peoples, Class and Appearance previewing live (`client/src/creator_preview.rs:1-16`). A class is still required before Play. No race or class lobby at character select (`docs/BLIZZARD_CRAFT_UX.md:48`).
4. **Race and class themes.** Quellorian and Draek menus keep their written UI language (`docs/UI_AND_VFX_DIRECTION.md:34-36`). Those are the only written UI themes. **Gap:** Human, Cydruid, Ambrosian and every class have no written UI theme. **RETURN to Lead**, deferred to the card that touches it (section 9); this page invents none. Keep the Cydruid rig tests and existing palette rules, including Korrath tarnished gold and purple (`client/src/bladehold.rs:116-119`) and Heartwood's no-brown rule (`docs/ART_BIBLE.md:77`).
5. **Look source.** The Drive concept bank and powrush.com. Clerk found no menu or UI screen in either: no Drive title names a menu, HUD, settings screen or interface, and the powrush.com titles cited in the repo are world and character art only. Existing plates are look references only; `docs/ART_BIBLE.md` stays the art source. Which plates bind each menu card: RETURN to Lead; Lead decides at each card's CUT (section 9).
6. **Universe coherence (t3838u).** Fonts, frames, icons and sounds come from the Powrush lore and art bank; no generic UI chrome. Each card lists every font, frame, icon and sound it adds or changes and cites its Powrush source. An element without a source is RETURN to Lead. Current fonts are Fira Sans Regular and Cinzel Regular (`client/src/ui_font.rs:17-20`); their grounding is checked by the card that touches them.
7. **UI/UX pass (t3837u).** Every look or graphics card carries a UI/UX pass on the menus, HUD, tooltips and flows it touches, recorded as before and after evidence.
8. **No dead copy.** Each new HUD or menu element shows in both Classic and Minimal. A test or still proves both.
9. **Hard-surface foliage law:** n/a for this docs-only menu card. Any later still or backdrop showing the world still follows it.
10. **Keyboard and pad reach parity.** Every enabled control on Title, creator, pause, settings, keybinds and credits is reachable, activatable and leavable by both keyboard and pad. Only the intentionally disabled Online row is excluded (`client/src/launch_menu.rs:3-4`). Today there is no Bevy InputFocus/TabIndex and no arrow-key focus was found; focus is hand-rolled for pad (`client/src/launch_menu.rs:90-130`; `client/src/title_screen.rs:4050-4095`, `client/src/title_screen.rs:4114+`).
11. **Still matrix.** Classic and Minimal at 1920x1080, 2560x1440 and 3840x2160, for each touched surface, captured with `scripts/capture-packaged-frames.sh` (`scripts/capture-packaged-frames.sh:13`). No clipping and no overlap. Reuse stills on the same head.
12. **Dead-copy census.** A census on the `KNOWN_LEAKS` pattern (`client/src/keys_namehouse_repro.rs:10`) lists player-facing copy on the touched surfaces that is unavailable, hidden or unreachable. New or unlisted dead copy fails the card.
13. **Nav-graph focus-order test.** One test records focus order and back transitions across Title, creator, pause, settings and keybinds, for keyboard and pad, extending the pad tests at `client/src/launch_menu.rs:276-321` and `client/src/title_screen.rs:13046-13070`. It fails on an unreachable enabled control or an unexplained difference between keyboard and pad.
14. **Reality and no-chore gate.** Each menu card says why its flow makes sense in the world. Changing a setting or leaving a screen adds no repeated chore; saved settings persist.
15. **Preserved gates.** Keep the age gate and its order. Splash copy, size, colours and timing remain reserved to Sherif (`client/src/boot_splash.rs:3`, `client/src/boot_splash.rs:10-13`). Missing paths, copy, assets, caps or thresholds: RETURN to Lead.

## 6. Gap rulings

1. **ESC-MENU-1 and UI-SETTINGS-1: un-park both.** Lead reads t3836u as un-parking them; Core rules that both are un-parked. This supersedes their parked state (7998432649). Both are re-based on the merged overlaps: HUD-PRESETS-UI-1 (#687), LAUNCH-MENU-1 (#1011), KEYBIND-REMAP-1 (#1472), UI-MODAL-ESC-1 (#1490), TIPS-OPT-IN-1 (#1510, #1525) and NOISE-SWEEP-QUICK-1 (#1573). The current Comfort, Controls, HUD and Guide tabs are the starting point; the earlier proposed tabs were a proposal and need Lead's new PATHS. Not a blocker; Sherif may rule otherwise.
2. **HUD scale and text scale (HUD-SCALE-1).** HUD-SCALE-1 was decided in 8203937878 item 2; the Lead RETURN 8295711484 sets the exact range and replaces the CUT's open proposal. Not a blocker; Sherif may rule otherwise.
   - HUD scale: user value 0.7–2.0, step 0.05, default 1.0, Auto on by default. Effective `UiScale` = user x Auto, clamped to 0.7–2.0. Lift the 22 px `TYPE_MAX` clamp (`client/src/ui_kit.rs:68-69`, `client/src/ui_kit.rs:85-87`).
   - Text scale: unchanged, 0.85–1.35, step 0.05, default 1.0 (`shared/local_settings.rs:36-39`). It stays a separate setting and a separate row on the same Settings plate (`docs/FIRST_LAUNCH_UI_SCALE.md:71`).
   - Combined: text px = base x UiScale x text_scale.
   - Tests: the four corners (UiScale/text_scale) 0.7/0.85, 0.7/1.35, 2.0/0.85 and 2.0/1.35, at 1280x720 and at 3840x2160, with no clipping or overlap on Title, pause and settings. Any corner that can't fit is a RETURN, not a silent clamp.
   - Migration: `shared/local_settings.rs` has no saved UI/HUD scale key today. A missing key means Auto on with user 1.0. Saved `text_scale` values are kept as they are. Add a round-trip test and a missing-key test.
3. **K3 naming.** K3 says "I stays the satchel" (`docs/INPUT_CANON.md:185`). The player-facing panel is "Inventory" (`client/src/human_inventory.rs:85-86`; `client/src/ui_tooltip_compare.rs:3`). Flag for a copy fix in the card that touches keybinds (Lane F, KEYBIND-NAV-1, below): bring that doc wording in line with "Inventory" and keep the I binding. Not a blocker; Sherif may rule otherwise.
4. **Character slots.** CHAR-SLOTS-1 is decided (8203937878 items 3 and 4): local character slots, today's save migrates into slot 1. `docs/PHASE_U.md:5` "No character select" becomes stale when CHAR-SLOTS-1 merges; that card amends the line and keeps "No second HUD" and no race or class lobby. Until it merges, menus don't assume slots exist. Not a blocker; Sherif may rule otherwise.
5. **Measuring "best in all regards".** Each build card reports before and after on the same resolutions: steps to play (actions from Title to play, first run and returning player, counted separately); reach parity (enabled controls reachable by keyboard and by pad, out of all enabled controls); hit-target size (smallest and median control, from ComputedNode); scale range (values tested for HUD scale and text scale, with clipping); and load-to-title time, only if measured, otherwise reported as unmeasured. Thresholds and any comparison against another game's measured values: RETURN to Lead, resolved by Lead at the CUT of the card that touches it. Until then, metrics are reported as measured, with no thresholds and no superiority claim. Sherif keeps the veto via stills. Not a blocker; Sherif may rule otherwise.

## 7. Card sequence

WORLD-RULES-CHECK-1 is merged (Merge 181, main `90f7a018`). Lead accepted this sequence as posted. This docs-only MENU-DESIGN-1 card lands before the build cards below. Card names are for the councils only and are not player-facing copy. Existing cards keep their decided scope unless a ruling above changes it; Lead confirms each lane mapping in PATHS. Exact lines go in each card's PATHS at build time, from main after the prior merge. AIDS-OFF-1 and CHAR-SLOTS-1 keep their relative order from the fold (8209374148); Lead places this sequence among the rest of that fold without duplicating cards.

| # | Card | Hands lane | Why here | File scope |
|---|---|---|---|---|
| 1 | MENU-HARNESS-1 | G: capture and test harness | Gives every later card the same baseline, still matrix, census and nav test. | `scripts/capture-packaged-frames.sh`; test-only modules in `client/src/launch_menu.rs`, `client/src/title_screen.rs`, `client/src/keybind_remap.rs`; census on the `client/src/keys_namehouse_repro.rs` KNOWN_LEAKS pattern. Tests and script only, no runtime change. Delivers the still matrix (bound 11), dead-copy census (12), nav-graph focus test (13) and the metric harness (ruling 5). |
| 2 | HUD-SCALE-1 | A: scale and tokens for 1440p/4K | Already first among UI cards in the posted queue; every later layout depends on the scale. | `client/src/ui_kit.rs`, `client/src/title_screen.rs`; HUD-SCALE-1 also changes saved settings and migration (ruling 2), for which Lead gives PATHS. |
| 3 | ESC-MENU-1 | B: shared focus/back model; E: Esc portion | One keyboard and pad focus model, then the pause screen, before other screens adopt it. | `client/src/launch_menu.rs`, `client/src/title_screen.rs`, `client/src/keybind_remap.rs` (files named by Hands; Lead gives PATHS). |
| 4 | UI-SETTINGS-1 | E: settings density, hit targets and pad reach | Builds on the re-based Esc menu and keeps one settings plate. | `client/src/title_screen.rs`, `shared/local_settings.rs` (files named by Hands; Lead gives PATHS). |
| 5 | AIDS-OFF-1 | none | Adds the default-off tells toggle and its Settings restore to the finished settings layout. | `client/src/difficulty.rs:37`; PATHS from Lead. |
| 6 | CREATOR-LAYOUT-1 | D: creator layout and back | Fixes the hidden Back/Next buttons every new player meets, using the shared focus model. | `client/src/title_screen.rs`, `client/src/creator_preview.rs`, `client/src/launch_menu.rs` (creator back on Esc and pad East). |
| 7 | CHAR-SLOTS-1 | reuses the Lane D preview | Comes after the creator layout, so character select can reuse its live preview. | PATHS from Lead. |
| 8 | TITLE-LAYOUT-1 | C: title layout | The Title is laid out once scale, focus and the character flow are settled. | `client/src/title_screen.rs`, `client/src/launch_menu.rs`, `client/src/ui_frame.rs`. |
| 9 | KEYBIND-NAV-1 | F: keybinds navigation and overlap, plus the K3 copy fix | Builds on the shared focus model and the existing modal Esc rules. | `client/src/keybind_remap.rs`, `client/src/ui_modal_esc.rs`, `docs/INPUT_CANON.md` (K3: "satchel" becomes "Inventory", I binding kept). |

**Overlaps and one card in flight.** `client/src/title_screen.rs` is hot: lanes A–E all touch it, as do ESC-MENU-1 and UI-SETTINGS-1. `client/src/launch_menu.rs` is shared by B and C; `client/src/keybind_remap.rs` by B and F; `shared/local_settings.rs` by E, HUD-SCALE-1 and UI-SETTINGS-1. One card in flight, docs-only cards included while their PR is open. The next card starts from main after the previous one merges. If a mapped card grows past what one card should carry, RETURN to Lead for a split; no new card name is coined here.

## 8. Card template addendum

Every look or graphics card from now on carries both lines:

- **(a) UI/UX pass (t3837u):** list the menus, HUD, tooltips and flows the card touches, and show the before and after UI/UX pass in Classic and Minimal.
- **(b) Universe coherence (t3838u):** fonts, frames, icons and sounds come from the Powrush lore and art bank, with each source cited; no generic UI chrome.

Not a blocker; Sherif may rule otherwise.

## 9. Open items

Lead deferred these RETURNs to the card that touches each one, and resolves each at that card's CUT. Until then the defaults below hold: no invented theme or copy; the first-run creator gets the same back action on keyboard and pad, with "Save for later" kept so nothing is lost; metrics are reported as measured, with no thresholds and no superiority claim.

| Open item | Decided when | Safe default until then |
|---|---|---|
| Creator step headings | CREATOR-LAYOUT-1 CUT | Invent no heading copy. New headings are added only after Lead decides them; until then the existing heading stays. |
| Credits content | CUT of the card that touches Credits | Keep the existing Credits behaviour (the licences screen on page 0). Invent no Credits content. Keep music credits hidden until a track ships. |
| UI themes for Human, Cydruid, Ambrosian and every class | CUT of the card that touches each one | Invent no theme. Quellorian and Draek menus keep their written UI language (bound 4); keep existing fonts, frames and palette rules. |
| Plates per card | CUT of each menu card | Bind no plate in advance. `docs/ART_BIBLE.md` stays the art source; existing plates are look references only. An added or changed element without a cited Powrush source is RETURN to Lead (bound 6). |
| Metric thresholds | CUT of the card that touches them; the metric harness is MENU-HARNESS-1 | Report metrics as measured. Set no thresholds and make no superiority claim. Report load-to-title time as unmeasured unless it was measured. |
| First-run creator Esc and pad East | CREATOR-LAYOUT-1 CUT | The first-run creator gets the same back action on keyboard and pad. Keep "Save for later" so nothing is lost. A class is still required before Play. |

Other items not settled by this page:

- The Auto value of HUD scale for each resolution is not specified in the CUT or the Lead RETURN. The product is always clamped to 0.7–2.0 (ruling 2); how Auto is computed is RETURN to Lead at the HUD-SCALE-1 CUT.
- Whether the journal still shows behind the keybind panel on current main is unverified; KEYBIND-NAV-1 recaptures it.
- Benchmark cells marked unverified stay unverified.
