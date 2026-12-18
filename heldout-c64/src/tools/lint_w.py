#!/usr/bin/env python3
"""heuristic: macro operands wider than the variable's .res size"""
import re, glob
size = {}
src = {}
for f in sorted(glob.glob('src/*.s')):
    for l in open(f):
        m = re.match(r'^\s*([A-Za-z_]\w*):\s*\.res\s+([^;]+)', l)
        if m:
            try:
                size[m.group(1)] = eval(m.group(2).strip().replace('MAXINTERCEPTS', '255'), {}, {'VIEWW': 40, 'VIEWH': 160})
            except Exception:
                pass
W4 = {'MOV32', 'LDI32', 'CLR32', 'ADD32', 'SUB32', 'ADDI32', 'SUBI32', 'NEG32', 'NEGTO32', 'ASR32', 'ISZ32', 'SCMP32',
      'SCMPI32', 'UCMP32', 'UCMPI32', 'EQ32', 'FMUL', 'FDIV', 'INC32', 'ASL32', 'LSR32', 'BLT32', 'BGE32', 'BGT32', 'BLE32',
      'JLT32', 'JGE32', 'JGT32', 'JLE32', 'FTOI'}
W2 = {'MOV16', 'LDI16', 'CLR16', 'ADD16', 'SUB16', 'INC16', 'DEC16', 'EQ16', 'ISZ16', 'SCMP16', 'ADDI16'}
def chk(f, n, op, width):
    op = op.strip()
    m = re.match(r'^([A-Za-z_]\w*)(?:\s*\+\s*(\d+))?$', op)
    if not m or m.group(1) not in size:
        return
    k = int(m.group(2) or 0)
    if k + width > size[m.group(1)]:
        print('%s:%d: %s used with %d bytes at +%d, declared %d' % (f, n, m.group(1), width, k, size[m.group(1)]))
for f in sorted(glob.glob('src/*.s')):
    for n, l in enumerate(open(f), 1):
        s = l.split(';')[0].strip()
        if not s:
            continue
        w = s.split(None, 1)
        if w[0].endswith(':') and len(w) > 1:
            w = w[1].split(None, 1)
        if len(w) < 2:
            continue
        mac, args = w[0], [a.strip() for a in w[1].split(',')]
        if mac in W4:
            for a in args:
                if not a.startswith('#') and not re.match(r'^-?[\d$]', a) and not a.startswith('@') and not a.startswith(':'):
                    chk(f, n, a, 4)
        elif mac in W2:
            for a in args:
                if not a.startswith('#') and not a.startswith('@') and not a.startswith(':'):
                    chk(f, n, a, 2)
        elif mac in ('RGET', 'OGET') and len(args) >= 4:
            try:
                ln = int(eval(args[-1], {}, {}))
            except Exception:
                ln = None
            if ln:
                chk(f, n, args[0], ln)
            chk(f, n, args[2] if mac == 'RGET' else args[1], 2)
        elif mac in ('RPUT', 'OPUT') and len(args) >= 4:
            try:
                ln = int(eval(args[-2], {}, {}))
            except Exception:
                ln = None
            if ln:
                chk(f, n, args[-1], ln)
        elif mac in ('PUSHV', 'POPV') and len(args) == 2:
            try:
                chk(f, n, args[0], int(eval(args[1], {}, {'DL_SIZE': 1})))
            except Exception:
                pass
        elif mac == 'ITOF16' and len(args) == 2:
            chk(f, n, args[0], 4); chk(f, n, args[1], 2)
