#!/bin/bash
# run <side> <preset> <hudp> <name> <actions> [seed]
V=/workspace/reports/bandage-use-1/v1; T=$V/tools
side=$1; preset=$2; hudp=$3; name=$4; act=$5; seed=${6:-$V/seeds/bu1.json}
root=/workspace/cook/bu1-head; [ "$side" = main ] && root=/workspace/cook/bu1-main
rm -rf "$V/raw/$name"; mkdir -p "$V/raw/$name"
SESSION="$seed" HUDP="$hudp" ROOT="$root" bash "$T/drive.sh" "/workspace/cook/bu1-bins/$side" "$V/raw/$name" "$name" "$preset" "$T/$act" :337 > "$V/raw/drive-$name.log" 2>&1
echo "$(date +%T) $name $(ls "$V/raw/$name"/*.jpg 2>/dev/null | wc -l) shots panic=$(grep -ci panic "$V/raw/$name/$name.client.log") err=$(grep -c ERROR "$V/raw/$name/$name.client.log") $(python3 -c "import json; j=json.load(open('$V/raw/$name/$name.session.json')); print({k:j.get(k) for k in ['vitality','hide','scrap','ore','bandages','crafted_gear','equipped_crafted']})" 2>/dev/null) $(python3 -c "import json; j=json.load(open('$V/raw/$name/$name.settings.json')); print({k:j.get(k) for k in ['hud_preset','salvage_double_confirm','key_satchel']})" 2>/dev/null)" | tee -a "$V/runs.log"
