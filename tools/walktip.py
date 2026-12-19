import sys
from PIL import Image, ImageStat
im=Image.open(sys.argv[1]).convert('L')
m=ImageStat.Stat(im.crop((850,610,1000,640))).mean[0]
print('walk' if m<85 else 'other', round(m,1))
