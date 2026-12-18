import json,struct,sys
sys.path.insert(0,'/home/doombuild97/work/forth-recipe/tools')
def wadlumps(path):
    d=open(path,'rb').read(); n,off=struct.unpack('<4xii',d[:12]); out=[]
    for i in range(n):
        o,s,name=struct.unpack('<ii8s',d[off+16*i:off+16*i+16]); out.append((name.rstrip(b'\0').decode(),d[o:o+s]))
    return out
wad,mapname,skill,netgame=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4])
L=wadlumps(wad); idx=[n for n,_ in L].index(mapname)
things=L[idx+1][1]; sectors=L[idx+8][1]
T=json.load(open('/home/doombuild97/spec/data/things.json'))['data']
S=json.load(open('/home/doombuild97/spec/data/states.json'))['data']
tics={s['state'] if 'state' in s else i:s for i,s in enumerate(S)}
bynum={t['thing number']:t for t in T if t['thing number'] is not None}
bit={0:1,1:1,2:2,3:4,4:4}[skill]
draws=0
for i in range(len(things)//10):
    x,y,a,ty,op=struct.unpack('<hhhhh',things[i*10:i*10+10])
    if ty==11: continue
    if ty<=0: continue
    if ty<=4: draws+=1; continue
    if not netgame and op&16: continue
    if not op&bit: continue
    t=bynum[ty]
    draws+=1
    fs=t['first state']
    st=S[fs['state']] if fs else None
    tc=(st.get('duration', st.get('tics')) if st else -1)
    if tc>0: draws+=1
for i in range(len(sectors)//26):
    sp=struct.unpack('<h',sectors[i*26+22:i*26+24])[0]
    if sp in (1,2,3,4): draws+=1
print('expected draws',draws)
print(list(S[0].keys()))
