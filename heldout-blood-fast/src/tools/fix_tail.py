import re,glob,sys
files=glob.glob('src/*.blood')
ret=set()
for f in files:
    for m in re.finditer(r'^\s*(?:pub )?fn (\w+)\([^)]*\)\s*->\s*[\w<>\[\]; ]+',open(f).read(),re.M):
        ret.add(m.group(1))
cnt=0
for f in files:
    L=open(f).read().split('\n')
    for i,l in enumerate(L):
        m=re.match(r'^(\s*)(\w+)\(',l)
        if not m or m.group(2) not in ret: continue
        ind=len(m.group(1))
        # next non-empty line
        j=i+1
        while j<len(L) and L[j].strip()=='' : j+=1
        if j<len(L) and L[j].strip().startswith('}') and (len(L[j])-len(L[j].lstrip()))<ind:
            # make sure the statement is complete on one line (balanced parens)
            if l.count('(')==l.count(')'):
                L[i]=m.group(1)+'let _ = '+l.strip(); cnt+=1
    open(f,'w').write('\n'.join(L))
print(cnt)
