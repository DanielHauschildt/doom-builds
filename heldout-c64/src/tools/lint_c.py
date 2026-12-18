#!/usr/bin/env python3
"""heuristic: carry set/cleared as a result, then a macro or jsr before rts"""
import re, glob
MAC = set(open('tools/lint_a.py').read().split("MAC = set('")[1].split("'")[0].split())
for f in sorted(glob.glob('src/*.s')):
    L = open(f).read().split('\n')
    for i, l in enumerate(L):
        s = l.split(';')[0].strip()
        if not re.match(r'^(?:[@\w]+:)?\s*(sec|clc)$', s):
            continue
        for j in range(i + 1, min(i + 6, len(L))):
            t = L[j].split(';')[0].strip()
            if not t:
                continue
            w = t.split()
            tok = w[0] if not w[0].endswith(':') else (w[1] if len(w) > 1 else '')
            if tok in ('rts',):
                break
            if tok in MAC or tok == 'jsr' or tok in ('adc', 'sbc', 'cmp', 'cpx', 'cpy', 'asl', 'lsr', 'rol', 'ror'):
                if tok in ('adc', 'sbc', 'rol', 'ror'):
                    break        # carry used as input: arithmetic
                print('%s:%d: carry from line %d changed by %s' % (f, j + 1, i + 1, t))
                break
            if re.match(r'^[@\w]+:$', t) or tok in ('jmp', 'bcc', 'bcs', 'beq', 'bne', 'bmi', 'bpl', 'jcc', 'jcs'):
                break
