#!/usr/bin/env python3
# glue: every function carries ";; spec NN §x", ";; VARIANT-companion §x" or ";; glue" on a line above it
# (comments directly above, or the comment that heads a group of small helpers) or on its own line
import glob, re, sys
bad = []
for f in sorted(glob.glob('wat/*.wat')):
    lines = open(f).read().split('\n')
    for i, l in enumerate(lines):
        if re.match(r'\s*\(func ', l):
            ok = False
            if re.search(r';;\s*(spec \d\d|VARIANT-companion|glue)', l): ok = True
            j = i - 1
            while j >= 0 and not ok:
                t = lines[j].strip()
                if re.match(r';;\s*(spec \d\d|VARIANT-companion|glue)', t): ok = True; break
                if t.startswith(';;') or t.startswith('(func ') or t.startswith('(global') or t.startswith('(; str') or t == '': 
                    if t == '' : break
                    j -= 1; continue
                break
            if not ok: bad.append(f'{f}:{i+1}: {l.strip()[:80]}')
print('\n'.join(bad)); print(len(bad), 'functions without a tag', file=sys.stderr)
sys.exit(1 if bad else 0)
