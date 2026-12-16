import sys,os,glob
from PIL import Image, ImageDraw
run=sys.argv[1]; out=sys.argv[2]; pre=sys.argv[3:]
fs=[]
for p in pre: fs+=sorted(glob.glob(f'{run}/{run}-{p}*.jpg'))
cols=6; W,H=250,64
rows=(len(fs)+cols-1)//cols
s=Image.new('RGB',(cols*(W),rows*(H+14)));d=ImageDraw.Draw(s)
for i,f in enumerate(fs):
  im=Image.open(f).convert('RGB').crop((1020,596,1270,660))
  x=(i%cols)*W; y=(i//cols)*(H+14)
  s.paste(im,(x,y+14)); d.text((x+2,y+1),os.path.basename(f).replace(run+'-','').replace('.jpg',''),fill=(255,255,0))
s.save(out)
