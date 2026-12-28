# glue: report top-level forms whose parentheses don't balance
import sys,re
src=open(sys.argv[1]).read()
src=re.sub(r'\(;.*?;\)','',src,flags=re.S)
depth=0;line=1;start=None
i=0
while i<len(src):
    c=src[i]
    if c=='\n': line+=1
    elif c==';' and src[i:i+2]==';;':
        j=src.find('\n',i); i=j; continue
    elif c=='"':
        j=i+1
        while src[j]!='"':
            if src[j]=='\\': j+=1
            j+=1
        i=j
    elif c=='(':
        depth+=1
        if depth==2: start=line
    elif c==')':
        depth-=1
        if depth==1: pass
        if depth<1 and i<len(src)-2: print('closes module early at line',line, 'form started', start); break
    i+=1
print('final depth',depth)
