#!/bin/bash
V=/workspace/reports/loot-plus-1/v1; T=$V/tools
run(){
  local side=$1 preset=$2 hudp=$3 name=$4 act=$5 seed=$6 finds=$7
  local root=/workspace/cook/lp1; [ "$side" = main ] && root=/workspace/cook/lp1-main
  rm -rf "$V/raw/$name"
  SESSION="$V/seeds/$seed" FINDS="$finds" HUDP="$hudp" ROOT="$root" bash "$T/drive.sh" "/workspace/cook/lp1-bins/$side" "$V/raw/$name" "$name" "$preset" "$T/$act" :335 > "$V/raw/drive-$name.log" 2>&1
  echo "$(date +%T) $name $(ls "$V/raw/$name"/*.jpg 2>/dev/null | wc -l) shots $(python3 -c "import json; j=json.load(open('$V/raw/$name/$name.session.json')); print({k:j.get(k) for k in ['gear_temper','plus1_drops','plus2_drops','combat_xp']})" 2>/dev/null)" | tee -a "$V/runs.log"
}
run head low classic lp-head-low a-lp1-lowmed-burst.txt blade-drops.json ""
run head high classic lp-head-high a-lp1-high-burst2.txt blade-drops.json ""
run main medium classic lp-main-med a-lp1-lowmed-burst.txt blade-drops.json ""
run head medium minimal lp-head-min a-lp1-lowmed-burst.txt blade-drops.json ""
echo done > "$V/b1.done"
