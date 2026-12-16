import sys
sys.argv=['x']
exec(open('/workspace/reports/kill-xp-1/tools/pulse.py').read().split('for run in')[0])
from PIL import Image, ImageDraw
import glob,os
rows=[('Yard · Low · Classic','a-head-low','a-main-low'),('Yard · Medium · Classic','a-head-medium','a-main-medium'),('Yard · High · Classic','a-head-high','a-main-high'),('Yard · Medium · Minimal','d-head-medium-minimal','d-main-medium-minimal'),('Heartwood · Medium · Classic','c-head-medium','c-main-medium'),('Heartwood · Medium · Minimal','d-head-hw-minimal','d-main-hw-minimal')]
W,H=640,400
S=Image.new('RGB',(W*2,(H+22)*len(rows)),(20,20,20))
d=ImageDraw.Draw(S)
for i,(t,h,m) in enumerate(rows):
    fs=sorted(glob.glob(R+h+'/'+h+'-*.jpg'))
    k=[f for f in fs if '-99-' not in f and 'spawn' not in f and cls(f)=='K']
    if not k: k=[f for f in fs if '-h13b' in f or '-h13' in f][1:2]
    f=k[0]; name=os.path.basename(f)[len(h)+1:]
    mf=R+m+'/'+m+'-'+name
    y=i*(H+22)
    d.text((6,y+5),t+'   BEFORE main 10cdb3c1 ('+name[:-4]+')',fill=(255,255,255)); d.text((W+6,y+5),'AFTER head 59ad77fa ('+name[:-4]+')',fill=(255,255,255))
    S.paste(Image.open(mf).resize((W,H)),(0,y+22)); S.paste(Image.open(f).resize((W,H)),(W,y+22))
    print(t,name)
S.save('/workspace/reports/kill-xp-1/sheet.jpg',quality=85)
