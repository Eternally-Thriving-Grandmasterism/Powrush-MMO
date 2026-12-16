import sys,glob,os
from PIL import Image, ImageChops, ImageStat
R='/workspace/reports/kill-xp-1/raw/'
ref=Image.open(R+'a-head-medium/a-head-medium-h13b.jpg').convert('L').crop((540,22,740,46))
def cls(f):
    im=Image.open(f).convert('L')
    box=ImageStat.Stat(im.crop((380,20,520,48))).mean[0]
    if box>45: return '.'
    d=ImageStat.Stat(ImageChops.difference(im.crop((540,22,740,46)),ref)).mean[0]
    return 'K' if d<12 else 'o'
for run in sys.argv[1:]:
    fs=sorted(glob.glob(R+run+'/'+run+'-*.jpg'))
    print(run, ' '.join(os.path.basename(f)[len(run)+1:-4]+':'+cls(f) for f in fs if '-99-' not in f and 'spawn' not in f))
