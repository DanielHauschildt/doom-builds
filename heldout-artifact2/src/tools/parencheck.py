#!/usr/bin/env python3
# Paren check for module fragments: a line indented by exactly 2 spaces that starts with '(' must start
# at depth 0, and each file must be balanced.
import re, sys
bad = 0
for fn in sys.argv[1:]:
    s = open(fn).read()
    s = re.sub(r'"(\\.|[^"\\])*"', '""', s)
    s = re.sub(r';;[^\n]*', '', s)
    d = 0
    for i, line in enumerate(s.split('\n'), 1):
        if re.match(r'  \(', line) and d != 0:
            print('%s:%d: form starts at depth %d (paren error in the form above)' % (fn, i, d)); bad = 1; d = 0
        for c in line:
            if c == '(': d += 1
            elif c == ')':
                d -= 1
                if d < 0: print('%s:%d: extra closing paren' % (fn, i)); bad = 1; d = 0
    if d: print('%s: unbalanced at end (%d)' % (fn, d)); bad = 1
sys.exit(bad)
