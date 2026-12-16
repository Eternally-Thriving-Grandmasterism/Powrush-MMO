from PIL import Image, ImageDraw
rows=[
 ('a Low  tip in reach','n-main-low/n-main-low-reach','n-head-low/n-head-low-reach',(640,400,1280,800)),
 ('a Medium tip','n-main-medium/n-main-medium-reach','n-head-medium/n-head-medium-reach',(640,400,1280,800)),
 ('a High tip','n-main-high/n-main-high-reach','n-head-high/n-head-high-reach',(640,400,1280,800)),
 ('b Minimal tip','n-main-medium-minimal/n-main-medium-minimal-reach','n-head-medium-minimal/n-head-medium-minimal-reach',(640,400,1280,800)),
 ('c Low kill','n-k-main-low/n-k-main-low-k3','n-k-head-low/n-k-head-low-k3',None),
 ('c Medium kill','n-k-main-medium/n-k-main-medium-k3','n-k-head-medium/n-k-head-medium-k3',None),
 ('c High kill','n-k-main-high/n-k-main-high-k3','n-k-head-high/n-k-head-high-k3',None),
 ('c Minimal kill','n-k-main-medium-minimal/n-k-main-medium-minimal-k3','n-k-head-medium-minimal/n-k-head-medium-minimal-k3',None),
 ('d Spawn Classic','n-main-medium/n-main-medium-spawn','n-head-medium/n-head-medium-spawn',None),
 ('d Spawn Minimal','n-main-medium-minimal/n-main-medium-minimal-spawn','n-head-medium-minimal/n-head-medium-minimal-spawn',None),
 ('e Plate dim (after 2)','n-e2-main/n-e2-main-p3','n-e2-head/n-e2-head-p3',(640,400,1280,800)),
 ('e Wall dim (after 3)  MISSING',None,None,None),
 ('f Vaultlance tip','n-f-main/n-f-main-reach','n-f2-head/n-f2-head-reach',(640,400,1280,800)),
 ('g Heartwood Classic','n-g-main/n-g-main-02-8s','n-g-head/n-g-head-02-8s',None),
 ('g Heartwood Minimal','n-g-main-minimal/n-g-main-minimal-02-8s','n-g-head-minimal/n-g-head-minimal-02-8s',None),
]
W,H=560,350
s=Image.new('RGB',(180+2*W,60+len(rows)*H//1)) if False else Image.new('RGB',(2*W,30+len(rows)*(H+18)),(10,10,20))
d=ImageDraw.Draw(s); d.text((6,8),'BEFORE  main fe48f614',fill=(255,200,100)); d.text((W+6,8),'AFTER  head e4a798ad',fill=(120,255,160))
y=30
for lab,m,h,crop in rows:
  d.text((6,y),lab,fill=(255,255,0)); y+=16
  for j,p in enumerate([m,h]):
    if p is None: 
      d.rectangle((j*W,y,j*W+W-2,y+H-2),outline=(255,0,0)); d.text((j*W+20,y+H//2),'no frame',fill=(255,80,80)); continue
    im=Image.open(f'{p}.jpg').convert('RGB')
    if crop: im=im.crop(crop)
    im=im.resize((W-2,H-2),Image.LANCZOS); s.paste(im,(j*W,y))
  y+=H
s=s.crop((0,0,2*W,y)); s.save('/workspace/reports/fight-hud-1/sheet-before-after.png'); print(s.size)
