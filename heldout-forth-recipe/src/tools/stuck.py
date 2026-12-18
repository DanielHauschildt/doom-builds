import sys,re,subprocess
sys.path.insert(0,'/home/doombuild97/work/forth-recipe/tools')
log=open(sys.argv[1]).read().split('\n')
pl=int(sys.argv[2]) if len(sys.argv)>2 else 0
pos=[]
for l in log:
    m=re.match(r'\s+player (\d) health (-?\d+) kills (\d+) items (\d+).*pos (-?\d+),(-?\d+) state (\d)',l)
    if m and int(m.group(1))==pl: pos.append((int(m.group(5)),int(m.group(6)),int(m.group(2)),int(m.group(3)),int(m.group(4))))
last=None; run=0
for t,p in enumerate(pos):
    if last and p[:2]==last[:2]: run+=1
    else:
        if run>=35: print('still from',t-run,'to',t,last)
        run=0
    if last and (p[2]!=last[2] or p[3]!=last[3] or p[4]!=last[4]): print('tic',t,'health/kills/items',p[2:],'pos',p[:2])
    last=p
