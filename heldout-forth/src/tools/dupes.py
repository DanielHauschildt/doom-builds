#!/usr/bin/env python3
"""List words that are defined more than once in the Forth sources (Forth is case-insensitive)."""
import re,glob,os,collections
root=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
d=collections.defaultdict(list)
for f in sorted(glob.glob(root+'/src/*.fs')+glob.glob(root+'/gen/*.fs')):
    txt=re.sub(r'(^|\s)\\\s.*','',open(f).read()); txt=re.sub(r'\s\( [^)]*\)','',txt)
    for m in re.finditer(r'(?:^|\s)(?::|defer|value|variable|constant|create|fld|flds|cell-array)\s+(\S+)',txt): d[m.group(1).lower()].append((os.path.basename(f),m.group(1)))
for k,v in d.items():
    if len(v)>1: print(k,v)
