#!/bin/bash
D=/workspace/reports/kill-xp-1
cnv(){ cd $D/raw/$1 && for f in *.png; do [ -e "$f" ] && python3 -c "from PIL import Image;Image.open('$f').convert('RGB').save('${f%.png}.jpg',quality=88)" && rm $f; done; cd - >/dev/null; }
run(){ ROOT=/workspace/cook/kx1-$1 PRESET=$2 HUDP=$3 bash $D/tools/drive.sh /workspace/cook/kx1-bins/$1 $D/raw/$4 $4 $5 $D/tools/$6 :247 > $D/raw/drive-$4.log 2>&1; cnv $4; echo "$4 $(date +%T)" >> $D/runs.log; }
mkdir -p $D/raw
while read a b c d e f; do [ -n "$a" ] && run $a $b $c $d $e $f; done < $D/tools/${1}.list
echo done > $D/${1}.done
