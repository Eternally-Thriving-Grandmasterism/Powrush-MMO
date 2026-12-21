#!/usr/bin/env bash
T=/workspace/reports/water-weather-1/hands/tools; R=/workspace/reports/water-weather-1/hands/raw; B=/workspace/cook/ww1-bins
pgrep -af cargo && { echo cargo active; exit 1; }
export GFX=Medium
WW=shower bash $T/drive.sh /workspace/cook/ww1 $B/powrush-client-head $R/hc hc Classic $T/act.txt :291
WW=shower bash $T/drive.sh /workspace/cook/ww1 $B/powrush-client-head $R/hm hm Minimal $T/act.txt :291
WW= bash $T/drive.sh /workspace/cook/ww1 $B/powrush-client-main $R/mc mc Classic $T/act.txt :291
WW= bash $T/drive.sh /workspace/cook/ww1 $B/powrush-client-main $R/mm mm Minimal $T/act.txt :291
echo RUNSDONE
