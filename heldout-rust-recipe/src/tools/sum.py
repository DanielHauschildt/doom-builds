import sys,collections,statistics
d=collections.defaultdict(list)
for l in open(sys.argv[1]):
    f=l.rstrip('\n').split('|')
    r,drv,scene,b=f[:4]; vals={}
    for x in f[4:]:
        if not x: continue
        k,*v=x.split()
        vals[k]=v
    if 'cpu_ms_per_tic' not in vals: print('BAD',l); continue
    d[(drv,scene,b)].append(vals)
print("%-6s %-30s %-16s %6s | %-20s | %-20s | %6s | %s"%("drv","scene","bin","cpu","ready med/p99/max","wake med/p99/max","load","late/tog/drop"))
for k in sorted(d):
    v=d[k]; m=lambda key,i: statistics.median(float(x[key][i]) for x in v)
    print("%-6s %-30s %-16s %6.3f | %5.2f %5.2f %6.2f | %5.2f %5.2f %6.2f | %6.2f | %s  (n=%d)"%(k[0],k[1],k[2],m('cpu_ms_per_tic',0),m('ready_ms',0),m('ready_ms',1),m('ready_ms',2),m('wake_ms',0),m('wake_ms',1),m('wake_ms',2),m('load_ms',0),
      "/".join(str(sum(int(x['late'][i]) for x in v)) for i in (0,2,4)),len(v)))
