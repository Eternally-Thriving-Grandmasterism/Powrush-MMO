# BANDAGE-USE-1 #1449 — Hands real-client stills @ 1d99fdfa133d066d19037aaf095f65c4d159a49b

Before = main aa24f95343ef51f2b7d3c19f584b2ce6d749710c binary; after = head 1d99fdfa binary. SEED=none, Xvfb :337, 1280x800.
Minimal set via "hud_preset":"minimal" in powrush_settings.json before boot.

- a Inventory injured, Low/Medium/High Classic: "Use Bandage" live, "Hide 1 · Ore 1 · Bandage 1" (no Scrap 0), new legend.
- b B with Inventory open: "Bandage used · +30 HP", You 200 / 200, Use Bandage hidden (High: late shot 02b).
- c B in-world, Inventory closed, Medium: toast and 170 -> 200.
- d B at full HP and with 0 Bandages: no change, no toast.
- e Step 2 crimson Low/Medium/High: clear space below the Now card (main overlaps).
- f Use Bandage click, Medium.
- g Minimal at Medium: button, legend, toast.
- h main: no Use Bandage button, B does nothing.
- i reload: Bandage 2 -> 1, 200/200 saved; after quit and reload Bandage 1 and full HP stay.
- j no tree people; hero in blue hoodie, Prowler.
- k partial cap: "Inventory full", Forged Blade +3 stays.
- l Inventory rebound to B: B opens/closes Inventory, Bandage 1 not used.
- m POWRUSH_AUDIO=on: same as a/b, 0 panics.
All capture logs: 0 panics, 0 ERROR.
