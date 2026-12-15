"""sheet.py <video.raw> <out.png> <cols> <frame>... : contact sheet of RGB24 320x200 frames (needs ffmpeg)."""
import sys,subprocess
v,out,cols,*fr=sys.argv[1:]; cols=int(cols); f=open(v,'rb'); fr=[int(x) for x in fr]
ims=[]
for n in fr:
    f.seek(n*192000); ims.append(f.read(192000).ljust(192000,b'\0'))
while len(ims)%cols: ims.append(bytes(192000))
rows=len(ims)//cols; b=bytearray()
for r in range(rows):
    for y in range(200):
        for c in range(cols): b+=ims[r*cols+c][y*960:(y+1)*960]
subprocess.run(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{320*cols}x{200*rows}','-i','-','-frames:v','1',out],input=bytes(b),check=True)
