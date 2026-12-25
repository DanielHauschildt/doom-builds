#!/usr/bin/env python3
"""CHECK ONLY: decode every instruction line of DIR/game.hex with objdump and compare it with the author's
mnemonic comment (operands normalised).  Produces no bytes.  Usage: checkasm.py [game.hex] [--all]"""
import re, subprocess, sys, tempfile, os
path = next((a for a in sys.argv[1:] if not a.startswith('--')), 'src/game.hex')
show_all = '--all' in sys.argv
lines = open(path).read().splitlines()
recs = []
code = False
for n, l in enumerate(lines, 1):
    if l.startswith('; code:'): code = True
    if l.startswith('; data:'): code = False
    m = re.match(r'^([0-9a-f]{8}): ((?:[0-9a-f]{2} ?)+)(;.*)?$', l)
    if not m or not code: continue
    bs = bytes.fromhex(m.group(2).replace(' ', ''))
    com = (m.group(3) or '')[1:].strip()
    if all(b == 0xcc for b in bs): continue
    recs.append((n, int(m.group(1), 16), bs, com))
blob = b''.join(r[2] for r in recs)
with tempfile.NamedTemporaryFile(delete=False) as f: f.write(blob)
out = subprocess.run(['objdump', '-D', '-b', 'binary', '-mi386:x86-64', '-Mintel', f.name], capture_output=True, text=True).stdout
os.unlink(f.name)
dis = {}
for l in out.splitlines():
    m = re.match(r'^\s*([0-9a-f]+):\t([0-9a-f ]+)\t(.*)$', l)
    if m: dis[int(m.group(1), 16)] = m.group(3).strip()
REG32 = {'eax','ebx','ecx','edx','esi','edi','ebp','esp'}
def norm(s):
    s = s.lower()
    s = re.sub(r'#.*', '', s)
    s = re.sub(r'\b(dword|qword|word|byte) ptr\b', r'\1', s)
    s = re.sub(r'\s+', ' ', s).strip()
    return s
def num(t):
    try:
        v = int(t, 0)
    except ValueError:
        return t
    return str(v & 0xffffffffffffffff if v >= 0 else v)
def opnorm(s):
    s = norm(s).replace('movabs', 'mov').replace('ptr ', '')
    s = re.sub(r'ds:(0x[0-9a-f]+)', r'[\1]', s)
    s = re.sub(r"'(.)'", lambda m: str(ord(m.group(1))), s)
    s = re.sub(r'\b(dword|qword|word|byte)\b', '', s)
    s = s.replace('*1]', ']').replace('*1+', '+').replace('*1-', '-')
    s = s.replace(' ', '')
    toks = re.findall(r'0x[0-9a-f]+|\d+|[a-z_][a-z0-9_]*|[^a-z0-9_]', s)
    out = []
    for i, t in enumerate(toks):
        if re.fullmatch(r'0x[0-9a-f]+|\d+', t):
            v = int(t, 0)
            if out and out[-1] == '-':
                v = -v
                if len(out) > 1 and out[-2] not in (',', ' '): out[-1] = '+'
                else: out.pop()
            out.append(str(v & 0xffffffff))
        else:
            out.append(t)
    return ''.join(out)
def mn(s):
    return s.split(' ')[0] if s else ''
pos = 0; bad = 0
for n, off, bs, com in recs:
    # strip label
    c = com
    mm = re.match(r'^[A-Za-z_][\w.]*:\s*(.*)$', c)
    if mm: c = mm.group(1)
    c = c.split('(')[0].strip()
    d = dis.get(pos)
    # instruction(s) covered by this line
    covered = []
    p = pos
    while p < pos + len(bs):
        if p not in dis: covered.append('?'); break
        covered.append(dis[p])
        nxt = min([q for q in dis if q > p] + [pos + len(bs) + 1])
        p = nxt
    if p > pos + len(bs) + (1 if pos + len(bs) == len(blob) else 0) or (p < pos + len(bs) and covered[-1] != '?'): print(f'line {n} @{off:08x}: instruction boundary mismatch: {covered} | {com}'); bad += 1
    else:
        dm = mn(norm(covered[0])).replace('movabs', 'mov'); cm = mn(norm(c))
        alias = {'je':'jz','jz':'je','jne':'jnz','jnz':'jne','jb':'jc','jae':'jnb','jnb':'jae','jc':'jb','sete':'setz','setne':'setnz'}
        if len(covered) == 1 and cm and cm != dm and alias.get(cm) != dm and not (cm == 'nop'):
            print(f'line {n} @{off:08x}: objdump "{covered[0]}" vs comment "{com}"'); bad += 1
        elif len(covered) == 1 and cm and not cm.startswith('j') and cm not in ('call','nop') and '"' not in com and opnorm(c) != opnorm(covered[0]):
            print(f'line {n} @{off:08x}: operands: objdump "{covered[0]}" vs comment "{com}"'); bad += 1
        elif show_all:
            print(f'{off:08x}: {covered} | {com}')
    pos += len(bs)
print(f'checkasm: {len(recs)} lines, {bad} problems')
