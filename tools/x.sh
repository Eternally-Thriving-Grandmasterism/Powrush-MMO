#!/bin/bash
D=/workspace/reports/sentry-visible-1
cnv(){ cd $D/raw/$1 && for f in *.png; do [ -e "$f" ] && python3 -c "from PIL import Image;Image.open('$f').convert('RGB').save('${f%.png}.jpg',quality=88)" && rm $f; done; cd - >/dev/null; }
run(){ if [ $1 = head ]; then R=/workspace/cook/sv1-head; else R=/workspace/cook/sv1-main; fi
  ROOT=$R PRESET=$2 HUDP=$3 bash $D/tools/drive.sh /workspace/cook/sv1-bins/$1 $D/raw/$4 $4 heartwood $D/tools/$5 :231 > $D/raw/drive-$4.log 2>&1; cnv $4; echo "$4 $(date +%T)" >> $D/runs.log; }
mkdir -p $D/raw
while read a b c d e; do [ -n "$a" ] && run $a $b $c $d $e; done < $D/tools/${1}.list
echo done > $D/${1}.done
