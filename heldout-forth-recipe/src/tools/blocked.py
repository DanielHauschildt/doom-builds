import sys,re,ast,subprocess
wad,demo,log,pl=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
out=subprocess.run(['python3','/home/doombuild97/work/forth-recipe/tools/demoinfo.py',wad,demo,'0:99999'],capture_output=True,text=True).stdout.split('\n')[2:]
cmds=[ast.literal_eval(l.split(' ',1)[1]) for l in out if l.strip()]
pos=[]
for l in open(log):
    m=re.match(r'\s+player (\d) health (-?\d+).*pos (-?\d+),(-?\d+) state (\d)',l)
    if m and int(m.group(1))==pl: pos.append((int(m.group(3)),int(m.group(4)),int(m.group(2)),int(m.group(5))))
plist=sorted(set(range(4)))
idx=None
run=0
for t in range(1,min(len(pos),len(cmds))):
    c=cmds[t][pl if len(cmds[t])>pl else 0]
    dx=abs(pos[t][0]-pos[t-1][0])+abs(pos[t][1]-pos[t-1][1])
    if abs(c[0])>=25 and dx==0 and pos[t][3]==0: run+=1
    else:
        if run>=6: print('blocked',t-run,'-',t,'at',pos[t-1][:2])
        run=0
