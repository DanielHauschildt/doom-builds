#!/usr/bin/env python3
"""Write src/code/placeholder/sNNN.hex from the hand-typed TEMPLATE.txt: copies its bytes, adds the API names from
docs/API.md as comments, and puts in the two hand-computed displacements below (jmp HUB, jmp BADTOKEN)."""
import re, os
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
D = os.path.join(ROOT, 'src', 'code', 'placeholder')
REL = {  # slot: (jmp HUB rel at +0xe8, jmp BADTOKEN rel at +0xed), typed by hand
    3: ('13 df ff ff', '65 e7 ff ff'), 10: ('13 6f ff ff', '65 77 ff ff'), 30: ('13 2f fe ff', '65 37 fe ff'),
    50: ('13 ef fc ff', '65 f7 fc ff'), 65: ('13 ff fb ff', '65 07 fc ff'), 85: ('13 bf fa ff', '65 c7 fa ff'),
    110: ('13 2f f9 ff', '65 37 f9 ff')}
api = open(os.path.join(ROOT, 'docs', 'API.md')).read()
names = {}
for sec in re.split(r'^## ', api, flags=re.M)[1:]:
    m = re.match(r'Slot (\d+)', sec)
    if not m: continue
    n = int(m.group(1))
    for row in re.findall(r'^\| (\d+) \| (\S+)', sec, flags=re.M):
        names.setdefault(n, {})[int(row[0])] = row[1]
tpl = [l for l in open(os.path.join(D, 'TEMPLATE.txt')).read().splitlines() if not l.startswith(';')]
for n, (hub, bad) in REL.items():
    out = [f'; PLACEHOLDER for API slot {n}: every entry returns 0. Replaced by the module\'s own s{n:03d} file.']
    for i, l in enumerate(tpl):
        off = int(l[:4], 16)
        b = l[6:].replace('HUBREL', hub).replace('BADREL', bad)
        if off == 0: c = f'jmp s{n:03d}.ret'
        elif off < 0xe6:
            k = off // 5; nm = names.get(n, {}).get(k)
            c = (f'{nm}: ' if nm and nm.isidentifier() else '') + f'jmp s{n:03d}.zero'
        elif off == 0xe6: c = f's{n:03d}.zero: xor eax, eax'
        elif off == 0xe8: c = 'jmp HUB'
        else: c = f's{n:03d}.ret: jmp BADTOKEN'
        out.append(f'{off:04x}: {b:<26} ; {c}')
    open(os.path.join(D, f's{n:03d}.hex'), 'w').write('\n'.join(out) + '\n')
print('placeholders:', sorted(REL))
