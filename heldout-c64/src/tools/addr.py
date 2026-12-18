import sys
lab=[]
for l in open('build/doom.lbl'):
    p=l.split(); lab.append((int(p[1],16),p[2]))
lab.sort()
for a in sys.argv[1:]:
    a=int(a,16); best=None
    for v,n in lab:
        if v<=a and not n.startswith('.__') and not n.startswith('.@'): best=(v,n)
    print('%04x %s+%d'%(a,best[1],a-best[0]))
