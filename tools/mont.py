import sys,os
from PIL import Image, ImageDraw
out=sys.argv[1]; cols=int(sys.argv[2]); W=int(sys.argv[3]); fs=sys.argv[4:]
H=W*5//8
rows=(len(fs)+cols-1)//cols
s=Image.new('RGB',(cols*W,rows*H));d=ImageDraw.Draw(s)
for k,f in enumerate(fs):
  s.paste(Image.open(f).convert('RGB').resize((W,H)),((k%cols)*W,(k//cols)*H)); d.text(((k%cols)*W+3,(k//cols)*H+3),os.path.basename(f)[:46],fill=(255,255,0))
s.save(out)
