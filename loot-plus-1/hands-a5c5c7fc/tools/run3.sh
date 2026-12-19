#!/bin/bash
V=/workspace/reports/loot-plus-1/v1; T=$V/tools
cd $T
# l: +9 with drops held, I open, press 5 twice
sed -e 's/^hold w 5.5/sleep 0.1/' a-lp1-lowmed-burst.txt | awk 'BEGIN{skip=0} {print}' > l-plus9.txt
python3 - <<'PY'
src=open("/workspace/reports/loot-plus-1/v1/tools/a-lp1-lowmed-burst.txt").read().splitlines()
out=[]
for l in src:
    if l.startswith("key i") and out and any(x.startswith("shot 03") for x in out):
        break
    out.append(l)
open("/workspace/reports/loot-plus-1/v1/tools/l-plus9.txt","w").write("\n".join(out)+"\n")
# n: old save, I open, one shot
o=[]
for l in src:
    o.append(l)
    if l.startswith("shot 01"): break
o.append("key 5"); o.append("sleep 1.3"); o.append("shot 02-inv-after-key5")
open("/workspace/reports/loot-plus-1/v1/tools/n-old.txt","w").write("\n".join(o)+"\n")
PY
cat l-plus9.txt; echo ---; cat n-old.txt
sess(){ python3 -c "import json; j=json.load(open('$1')); print({k:j.get(k) for k in ['gear_temper','plus1_drops','plus2_drops','combat_xp']})" 2>/dev/null; }
run(){
  local side=$1 preset=$2 hudp=$3 name=$4 act=$5 seed=$6
  rm -rf "$V/raw/$name"
  SESSION="$seed" HUDP="$hudp" ROOT=/workspace/cook/lp1 bash "$T/drive.sh" "/workspace/cook/lp1-bins/$side" "$V/raw/$name" "$name" "$preset" "$T/$act" :335 > "$V/raw/drive-$name.log" 2>&1
  echo "$(date +%T) $name $(ls "$V/raw/$name"/*.jpg 2>/dev/null | wc -l) shots $(sess "$V/raw/$name/$name.session.json")" | tee -a "$V/runs.log"
}
run head medium classic lp-l-plus9 l-plus9.txt "$V/seeds/blade-plus9.json"
AUDIO_ON=1 run head medium classic lp-m-audio a-lp1-lowmed-burst.txt "$V/seeds/blade-drops.json"
run head medium classic lp-n-old n-old.txt "$V/seeds/old-gf1.json"
echo done > "$V/b3.done"
