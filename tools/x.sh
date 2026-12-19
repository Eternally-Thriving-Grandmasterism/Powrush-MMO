#!/bin/bash
D=/workspace/reports/hunt-skin-1/v2
cnv(){ cd $D/raw/$1 && for f in *.png; do [ -e "$f" ] && python3 -c "from PIL import Image;Image.open('$f').convert('RGB').save('${f%.png}.jpg',quality=88)" && rm $f; done; cd - >/dev/null; }
run(){ grep -q "^$4 " $D/runs.log 2>/dev/null && { echo "skip $4"; return; }
  LVLXP=$7 HWLVLXP=${HW:-} SESS="${SESSX:-}" ROOT=/workspace/cook/hs1-$1 PRESET=$2 HUDP=$3 bash $D/tools/drive.sh /workspace/cook/hs1-bins/$1 $D/raw/$4 $4 $5 $D/tools/$6 :261 > $D/raw/drive-$4.log 2>&1; cnv $4; echo "$4 $(date +%T)" >> $D/runs.log; }
mkdir -p $D/raw
while read a b c d e f g; do [ -n "$a" ] && run $a $b $c $d $e $f $g; done < $D/tools/$1.list
echo done > $D/$1.done
