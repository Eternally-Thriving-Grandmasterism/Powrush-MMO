set -e
V=/workspace/reports/loot-plus-1/v1/raw
E=/workspace/cook/lp1-ev
if [ ! -d $E ]; then git clone -q --no-checkout /workspace/cook/lp1 $E; fi
cd $E
git checkout -q --orphan evidence/loot-plus-1-stills
git rm -rq --cached . 2>/dev/null || true
D=loot-plus-1/hands-a5c5c7fc
mkdir -p $D/runs
cp_() { cp "$1" "$D/$2"; }
for p in low:lp-head-low med:probe-med high:lp-head-high; do
  s=${p%%:*}; n=${p##*:}
  cp_ $V/$n/$n-01-inv-before-combine.jpg a-head-$s-inv.jpg
  cp_ $V/$n/$n-02-inv-after-plus1.jpg b-head-$s-plus1.jpg
  cp_ $V/$n/$n-03-inv-after-plus3.jpg c-head-$s-plus3.jpg
done
cp_ $V/lp-head-low/lp-head-low-04b-strike-plus3.jpg d-head-low-hit15.jpg
cp_ $V/probe-med/probe-med-04c-strike-plus3.jpg d-head-med-hit15.jpg
cp_ $V/lp-head-high/lp-head-high-04c-strike-plus3.jpg d-head-high-hit15.jpg
cp_ $V/lp-e-click/lp-e-click-01-inv-before-combine.jpg e-head-med-before.jpg
cp_ $V/lp-e-click/lp-e-click-02-inv-after-plus1.jpg e-head-med-click-plus1.jpg
cp_ $V/lp-f-find/lp-f-find-01-inv-find-before.jpg f-head-med-find-before.jpg
cp_ $V/lp-f-find/lp-f-find-02-inv-find-plus1.jpg f-head-med-find-plus1.jpg
cp_ $V/lp-f-find/lp-f-find-03-inv-find-plus3.jpg f-head-med-find-plus3.jpg
cp_ $V/lp-head-min/lp-head-min-01-inv-before-combine.jpg g-head-minimal-before.jpg
cp_ $V/lp-head-min/lp-head-min-02-inv-after-plus1.jpg g-head-minimal-plus1.jpg
cp_ $V/lp-head-min/lp-head-min-03-inv-after-plus3.jpg g-head-minimal-plus3.jpg
cp_ $V/lp-main-med/lp-main-med-01-inv-before-combine.jpg h-main-med-inv.jpg
cp_ $V/lp-main-med/lp-main-med-03-inv-after-plus3.jpg h-main-med-after-key5.jpg
cp_ $V/lp-main-med/lp-main-med-04b-strike-plus3.jpg h-main-med-hit12.jpg
cp_ $V/lp-i-first/lp-i-first-03-inv-plus3.jpg i-head-med-before-quit.jpg
cp_ $V/lp-i-reload/lp-i-reload-04-inv-reload.jpg i-head-med-reload-inv.jpg
cp_ $V/lp-j-kill/lp-j-kill-01-inv-before-combine.jpg j-head-med-before-kill.jpg
cp_ $V/lp-j-kill/lp-j-kill-02-kill-10.jpg j-head-med-prowler-down.jpg
cp_ $V/lp-j-kill/lp-j-kill-04-inv-after-kill.jpg j-head-med-after-kill-inv.jpg
cp_ $V/lp-l-plus9/lp-l-plus9-01-inv-before-combine.jpg l-head-med-plus9-before.jpg
cp_ $V/lp-l-plus9/lp-l-plus9-03-inv-after-plus3.jpg l-head-med-plus9-after-key5.jpg
cp_ $V/lp-m-audio/lp-m-audio-02-inv-after-plus1.jpg m-head-med-audio-plus1.jpg
cp_ $V/lp-m-audio/lp-m-audio-03-inv-after-plus3.jpg m-head-med-audio-plus3.jpg
cp_ $V/lp-n-old/lp-n-old-01-inv-before-combine.jpg n-head-med-oldsave-inv.jpg
cp_ $V/lp-n-old/lp-n-old-02-inv-after-key5.jpg n-head-med-oldsave-after-key5.jpg
cp /workspace/reports/loot-plus-1/sheet.jpg $D/sheet.jpg
for n in lp-head-low probe-med lp-head-high lp-e-click lp-f-find lp-head-min lp-main-med lp-i-first lp-i-reload lp-j-kill lp-l-plus9 lp-m-audio lp-n-old; do
  mkdir -p $D/runs/$n
  cp $V/$n/$n.session.json $V/$n/$n.client.log $D/runs/$n/
  cp $V/$n/*.jpg $D/runs/$n/
done
cp $V/lp-i-first/saved-before-reload.json $D/runs/lp-i-first/
cp -r /workspace/reports/loot-plus-1/v1/seeds $D/seeds
cp -r /workspace/reports/loot-plus-1/v1/tools $D/tools
du -sh $D; ls $D
