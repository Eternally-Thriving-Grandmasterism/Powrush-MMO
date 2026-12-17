from PIL import Image, ImageDraw, ImageFont
import os
os.chdir('/workspace/reports/find-pickup-2/v2/raw')
F=ImageFont.load_default()
def im(r,f): return Image.open(f'{r}/{r}-{f}.jpg').convert('RGB')
gem=(320,180,960,500); jb=(850,0,1280,260); cardC=(10,145,450,205); cardM=(840,172,1272,232); full=(0,0,1280,800)
rows=[
 ('a Medium: right after the kill, no step (head shows E Take; one E then takes it)', [('before: main','a-main-medium','p2',gem),('after: head','a-head-medium','p2',gem),('after: head, one E','a-head-medium','e1b',(0,0,1280,200))]),
 ('a Low', [('before: main','a-main-low','p2',gem),('after: head','a-head-low','p2',gem),('after: head, one E','a-head-low','e1b',(0,0,1280,200))]),
 ('a High', [('before: main','a-main-high','p2',gem),('after: head','a-head-high','p2',gem),('after: head, one E','a-head-high','e1b',(0,0,1280,200))]),
 ('b/c High: standing in the loot glow with the gem (main pulls in; head steady) + g walk-over takes it with no E', [('before: main','a-main-high','c2',full),('after: head','a-head-high','c2',full),('g: head Medium, walk-over, no E: Found','g-head-medium','c1',(0,0,1280,300))]),
 ('d Medium: Level 2 kept save, J Goals', [('before: main','d-main-medium-kept','01-jbook',jb),('after: head','d-head-medium-kept','01-jbook',jb),('control: fresh, kit_keys_kept false (head)','d-head-medium-control','01-jbook',jb)]),
 ('d Low: kept save, Now card', [('before: main','d-main-low-kept','04-fight',cardC),('after: head','d-head-low-kept','04-fight',cardC),('after: head Medium tip','d-head-medium-kept','04-fight',(1000,590,1280,670))]),
 ('e Minimal at Medium: gem label', [('before: main','e-main-medium-minimal','p2',gem),('after: head','e-head-medium-minimal','p2',gem),('after: head, one E','e-head-medium-minimal','e1b',(0,0,1280,200))]),
 ('e Minimal kept-save Now card + HUD tab', [('before: main','e-main-medium-minimal-kept','04-fight',cardM),('after: head','e-head-medium-minimal-kept','04-fight',cardM),('HUD tab (head)','e-head-medium-minimal-kept','99-hudtab',(440,60,840,200))]),
]
W=520; PAD=4; LH=18
imgs=[]; H=0
for title,cols in rows:
    ri=[]
    for lab,r,f,box in cols:
        c=im(r,f).crop(box); c=c.resize((W,int(c.height*W/c.width))); ri.append((lab,c))
    h=max(c.height for _,c in ri)+LH; imgs.append((title,ri,h)); H+=h+LH+PAD
S=Image.new('RGB',(3*W+4*PAD,H+30),(20,20,20)); d=ImageDraw.Draw(S)
d.text((PAD,4),'FIND-PICKUP-2 #1441: before = main fe300e17, after = head 34a97054 (real client, 1280x800, lavapipe, Classic unless noted)',fill=(255,255,255),font=F)
y=24
for title,ri,h in imgs:
    d.text((PAD,y+2),title,fill=(255,220,120),font=F); y+=LH
    for i,(lab,c) in enumerate(ri):
        x=PAD+i*(W+PAD); d.text((x,y),lab,fill=(160,220,255),font=F); S.paste(c,(x,y+LH-4))
    y+=h+PAD
S=S.crop((0,0,S.width,y)); S.save('/workspace/reports/find-pickup-2/sheet.jpg',quality=88); print(S.size)
