import sys,glob
from PIL import Image
# usage: mont.py out cols W crop(x0,y0,x1,y1 or full) files...
out,cols,W,crop=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),sys.argv[4]
fs=sys.argv[5:]
ims=[]
for f in fs:
    im=Image.open(f)
    if crop!='full': im=im.crop(tuple(int(v) for v in crop.split(',')))
    ims.append(im.resize((W,int(im.height*W/im.width))))
H=ims[0].height
rows=(len(ims)+cols-1)//cols
s=Image.new('RGB',(W*cols,H*rows))
for i,im in enumerate(ims): s.paste(im,((i%cols)*W,(i//cols)*H))
s.save(out,quality=85)
