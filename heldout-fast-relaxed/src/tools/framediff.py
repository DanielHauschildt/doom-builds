import sys
# usage: framediff.py a.rgb b.rgb -> number of differing frames and pixels
a=open(sys.argv[1],'rb'); b=open(sys.argv[2],'rb'); F=192000; nf=0; npx=0; i=0
while True:
    x=a.read(F); y=b.read(F)
    if not x and not y: break
    if x!=y:
        nf+=1
        npx+=sum(1 for j in range(0,F,3) if x[j:j+3]!=y[j:j+3])
    i+=1
print(f"frames {i} differing {nf} pixels {npx}")
