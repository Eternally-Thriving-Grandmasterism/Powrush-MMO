#!/bin/bash
cd /workspace/reports/bandage-use-1/v1
U=/tmp/bu1h-reload2; rm -rf $U && rm -rf raw/bu-i-first raw/bu-i-reload && mkdir -p raw/bu-i-first raw/bu-i-reload
SESSION=$PWD/seeds/bu1-2band.json USERDIR=$U HUDP=classic ROOT=/workspace/cook/bu1-head bash tools/drive.sh /workspace/cook/bu1-bins/head raw/bu-i-first bu-i-first medium tools/i-first.txt :337
cp $U/powrush_local_session.json raw/bu-i-first/saved-session.json
KEEP_SETTINGS=1 USERDIR=$U HUDP=classic ROOT=/workspace/cook/bu1-head bash tools/drive.sh /workspace/cook/bu1-bins/head raw/bu-i-reload bu-i-reload medium tools/i-reload.txt :337
rm -rf $U
python3 -c "
import json
for p in ['raw/bu-i-first/saved-session.json','raw/bu-i-reload/bu-i-reload.session.json']:
  j=json.load(open(p)); print(p,{k:j.get(k) for k in ['bandages','scrap','hide','ore','vitality']})
" >> runs-extra.log
bash tools/run.sh head medium classic bu-k-cap k-cap.txt seeds/cap.json
AUDIO_ON=1 bash tools/run.sh head medium classic bu-m-audio a-bu1-lowmed.txt
echo ALLDONE >> runs-extra.log
