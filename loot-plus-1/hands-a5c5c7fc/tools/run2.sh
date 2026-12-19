#!/bin/bash
V=/workspace/reports/loot-plus-1/v1; T=$V/tools
sess(){ python3 -c "import json; j=json.load(open('$1')); print({k:j.get(k) for k in ['gear_temper','plus1_drops','plus2_drops','combat_xp','combat_day_hits']})" 2>/dev/null; }
run(){
  local side=$1 preset=$2 hudp=$3 name=$4 act=$5 seed=$6 finds=$7
  local root=/workspace/cook/lp1; [ "$side" = main ] && root=/workspace/cook/lp1-main
  rm -rf "$V/raw/$name"
  SESSION="$seed" FINDS="$finds" HUDP="$hudp" ROOT="$root" bash "$T/drive.sh" "/workspace/cook/lp1-bins/$side" "$V/raw/$name" "$name" "$preset" "$T/$act" :335 > "$V/raw/drive-$name.log" 2>&1
  echo "$(date +%T) $name $(ls "$V/raw/$name"/*.jpg 2>/dev/null | wc -l) shots $(sess "$V/raw/$name/$name.session.json")" | tee -a "$V/runs.log"
}
run head medium classic lp-e-click a-lp1-e-click-ret.txt "$V/seeds/blade-drops.json" ""
run head medium classic lp-f-find a-lp1-f-find.txt "$V/seeds/find-drops.json" "$(cat $V/seeds/finds-pick.json)"
# reload
U=/tmp/lp1h-reload; rm -rf $U "$V/raw/lp-i-first" "$V/raw/lp-i-reload"
SESSION="$V/seeds/blade-drops.json" USERDIR=$U HUDP=classic ROOT=/workspace/cook/lp1 bash "$T/drive.sh" /workspace/cook/lp1-bins/head "$V/raw/lp-i-first" lp-i-first medium "$T/a-lp1-i-first.txt" :335 > "$V/raw/drive-lp-i-first.log" 2>&1
echo "$(date +%T) lp-i-first $(ls $V/raw/lp-i-first/*.jpg 2>/dev/null | wc -l) shots $(sess $V/raw/lp-i-first/lp-i-first.session.json)" | tee -a "$V/runs.log"
cp $U/powrush_local_session.json "$V/raw/lp-i-first/saved-before-reload.json"
USERDIR=$U HUDP=classic ROOT=/workspace/cook/lp1 bash "$T/drive.sh" /workspace/cook/lp1-bins/head "$V/raw/lp-i-reload" lp-i-reload medium "$T/a-lp1-reload-enter.txt" :335 > "$V/raw/drive-lp-i-reload.log" 2>&1
echo "$(date +%T) lp-i-reload $(ls $V/raw/lp-i-reload/*.jpg 2>/dev/null | wc -l) shots $(sess $V/raw/lp-i-reload/lp-i-reload.session.json)" | tee -a "$V/runs.log"
run head medium classic lp-j-kill a-lp1-j-kill5.txt "$V/seeds/blade-nodrops.json" ""
echo done > "$V/b2.done"
