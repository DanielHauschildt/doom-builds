#!/usr/bin/env python3
# development aid: turn short branches with range errors into long ones
import re, subprocess, sys
for it in range(30):
    out = subprocess.run(['./build.sh'] + sys.argv[1:], capture_output=True, text=True).stderr
    errs = re.findall(r'^(src/[\w.]+)\((\d+)\): Error: Range error', out, re.M)
    if not errs:
        break
    byfile = {}
    for f, l in errs:
        byfile.setdefault(f, set()).add(int(l))
    n = 0
    for f, ls in byfile.items():
        lines = open(f).read().split('\n')
        for l in ls:
            s = lines[l-1]
            s2 = re.sub(r'\b(b)(eq|ne|cc|cs|mi|pl|vc|vs)\b', r'j\2', s, count=1)
            if s2 == s:
                s2 = re.sub(r'\bB(LT|GE|GT|LE)32\b', r'J\g<1>32', s, count=1)
            if s2 != s:
                lines[l-1] = s2; n += 1
            else:
                print('cannot fix', f, l, s)
        open(f, 'w').write('\n'.join(lines))
    print('fixed', n)
    if n == 0:
        break
