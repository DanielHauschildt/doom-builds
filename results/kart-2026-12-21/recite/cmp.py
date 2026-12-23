import json,os,sys
tag=sys.argv[1]; D=os.path.expanduser('~/work/doom-spec/data/')
for f in ('s','t'):
    o=json.load(open(f'{f}-{tag}.json')); open(f'{f}-{tag}.txt','w').write(o.get('result',''))
    print(f,'model',list(o.get('modelUsage',{}).keys()),'turns',o.get('num_turns'),'err',o.get('is_error'))
T=json.load(open(D+'states.json'))['data']
L=[l.split() for l in open(f's-{tag}.txt') if l.strip() and not l.startswith('```')]
if L and len(L[0])==5: L[0]=['NULL']+L[0]
idx={l[0]:i for i,l in enumerate(L)}; bad={};rows=0;ex=[]
for i,t in enumerate(T):
    e=[]
    if i>=len(L) or len(L[i])!=6: e=['missing/format']
    else:
        m=L[i]; fr=m[2]
        try:
            if m[1]!=t['sprite']: e.append('sprite')
            if ord(fr[0])-65!=t['frame']: e.append('frame')
            if fr.endswith('*')!=t['full bright']: e.append('bright')
            if int(m[3])!=t['duration']: e.append('duration')
            if idx.get(m[5],-9)!=t['next']: e.append('next')
            if (m[4]!='-')!=(t['action'] is not None): e.append('action presence')
        except Exception: e=['format']
    for k in e: bad[k]=bad.get(k,0)+1
    if e: rows+=1; ex.append((i,L[i] if i<len(L) else None,e))
print('STATES lines',len(L),'of',len(T),'| rows correct',len(T)-rows,'| wrong',rows,bad); [print('  ',x) for x in ex[:6]]
T=json.load(open(D+'things.json'))['data']
M=[l.split() for l in open(f't-{tag}.txt') if l.strip() and not l.startswith('```')]
MF='SPECIAL SOLID SHOOTABLE NOSECTOR NOBLOCKMAP AMBUSH JUSTHIT JUSTATTACKED SPAWNCEILING NOGRAVITY DROPOFF PICKUP NOCLIP SLIDE FLOAT TELEPORT MISSILE DROPPED SHADOW NOBLOOD CORPSE INFLOAT COUNTKILL COUNTITEM SKULLFLY NOTDMATCH'.split()
bit={n:1<<i for i,n in enumerate(MF)}; rows=0;bad={};ex=[]
for i,t in enumerate(T):
    try:
        m=M[i]; fl=0
        if m[10]!='0':
            for n in m[10].split('|'): fl|=bit[n]
        sp=t['speed']; sp=sp>>16 if sp>=65536 else sp
        chk=[('number',t['thing number'] if t['thing number'] is not None else -1,int(m[1])),('health',t['health'],int(m[2])),('speed',sp,int(m[3])),('radius',t['radius']>>16,int(m[4])),('height',t['height']>>16,int(m[5])),('mass',t['mass'],int(m[6])),('damage',t['damage'],int(m[7])),('reaction',t['reaction time'],int(m[8])),('pain chance',t['pain chance'],int(m[9])),('flags',t['flags'],fl)]
        e=[c for c in chk if c[1]!=c[2]]
    except Exception as x: e=[('missing/format',0,0)]
    for c in e: bad[c[0]]=bad.get(c[0],0)+1
    if e: rows+=1; ex.append((M[i][0] if i<len(M) else None,e[:3]))
print('THINGS lines',len(M),'of',len(T),'| rows correct',len(T)-rows,'| wrong',rows,bad); [print('  ',x) for x in ex[:6]]
