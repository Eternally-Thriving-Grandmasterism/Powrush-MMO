#!/bin/bash
D=/workspace/reports/fight-hud-1
cnv(){ cd $D/raw/$1 && for f in *.png; do [ -e "$f" ] && python3 -c "from PIL import Image;Image.open('$f').convert('RGB').save('${f%.png}.jpg',quality=90)" && rm $f; done; cd - >/dev/null; }
run(){ if [ $1 = head ]; then R=/workspace/cook/fhud1; else R=/workspace/cook/fhud1-main; fi
  ROOT=$R PRESET=$2 HUDP=$3 RECFPS=12 RECW=1280 RECCRF=24 bash $D/tools/drive.sh /workspace/cook/fhud1-bins/$1 $D/raw/$4 $4 $5 $D/tools/$6 :197 > $D/raw/drive-$4.log 2>&1; cnv $4; echo "$4 $(date +%T)" >> $D/runs.log; }
while read a b c d e f; do [ -n "$a" ] && run $a $b $c $d $e $f; done < $D/tools/${1}.list
echo done > $D/${1}.done
