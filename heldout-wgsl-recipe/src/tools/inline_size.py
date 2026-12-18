# Development aid: estimates how many statements an entry point has after the GPU compiler inlines every call.
# usage: python3 tools/inline_size.py <generated module .wgsl> [entry point]
import re,sys
from collections import Counter
src=open(sys.argv[1]).read()
funcs={}
for m in re.finditer(r'\bfn (\w+)\s*\([^)]*\)[^{]*\{', src):
    name=m.group(1); i=m.end(); depth=1
    while depth>0:
        c=src[i]
        if c=='{': depth+=1
        elif c=='}': depth-=1
        i+=1
    funcs[name]=src[m.end():i-1]
own={n:len(re.findall(r';',b)) for n,b in funcs.items()}
calls={n:[c for c in re.findall(r'\b(\w+)\s*\(',b) if c in funcs and c!=n] for n,b in funcs.items()}
memo={}
def size(n,stack=()):
    if n in memo: return memo[n]
    if n in stack: return 0
    s=own[n]+sum(size(c,stack+(n,)) for c in calls[n]); memo[n]=s; return s
root=sys.argv[2] if len(sys.argv)>2 else 'frame_main'
print(root, size(root))
segs=[]
for d in ['dispatch_map','dispatch_a','dispatch_b','dispatch_c']:
    for c in calls.get(d,[]): segs.append((size(c),c))
segs.sort(reverse=True)
print(segs[:30])
other=[(size(c),c) for c in calls['frame_main']]
print(sorted(other,reverse=True)[:10])
copies=Counter(); copies[root]=1
order=[]; seen=set()
def topo(n):
    if n in seen: return
    seen.add(n)
    for c in calls[n]: topo(c)
    order.append(n)
topo(root)
for n in reversed(order):
    for c in calls[n]: copies[c]+=copies[n]
ex=sorted([((copies[n]-1)*size(n),copies[n],size(n),n) for n in order if size(n)>60],reverse=True)
print(ex[:25])
