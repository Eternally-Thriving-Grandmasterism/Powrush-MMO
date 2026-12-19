#!/bin/bash
# run <side> <preset> <hudp> <name> <actions> [seed]
V=/workspace/reports/salvage-1/v1; T=$V/tools
side=$1; preset=$2; hudp=$3; name=$4; act=$5; seed=${6:-$V/seeds/sv1.json}
root=/workspace/cook/sv1; [ "$side" = main ] && root=/workspace/cook/sv1-main
rm -rf "$V/raw/$name"; mkdir -p "$V/raw/$name"
SESSION="$seed" HUDP="$hudp" ROOT="$root" bash "$T/drive.sh" "/workspace/cook/sv1-bins/$side" "$V/raw/$name" "$name" "$preset" "$T/$act" :336 > "$V/raw/drive-$name.log" 2>&1
echo "$(date +%T) $name $(ls "$V/raw/$name"/*.jpg 2>/dev/null | wc -l) shots panic=$(grep -ci panic "$V/raw/$name/$name.client.log") err=$(grep -c ERROR "$V/raw/$name/$name.client.log") $(python3 -c "import json; j=json.load(open('$V/raw/$name/$name.session.json')); print({k:j.get(k) for k in ['scrap','bandages','plus1_drops','plus2_drops','crafted_gear','equipped_crafted','gear_temper']})" 2>/dev/null) $(python3 -c "import json; j=json.load(open('$V/raw/$name/$name.settings.json')); print({k:j.get(k) for k in ['hud_preset','salvage_double_confirm']})" 2>/dev/null)" | tee -a "$V/runs.log"
