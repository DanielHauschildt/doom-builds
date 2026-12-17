import sys, subprocess, collections
# usage: symb.py samples.txt [n] -> top outer functions and top source lines
c = collections.Counter(l.strip() for l in open(sys.argv[1]) if l.strip())
n = int(sys.argv[2]) if len(sys.argv) > 2 else 30
addrs = list(c)
out = subprocess.run(['addr2line', '-a', '-f', '-i', '-C', '-e', 'target/release/doom-rs'] + ['0x' + a for a in addrs], capture_output=True, text=True).stdout.splitlines()
chains = {}; cur = None
i = 0
while i < len(out):
    l = out[i]
    if l.startswith('0x'):
        cur = l[2:].lstrip('0') or '0'; chains[cur] = []; i += 1; continue
    chains[cur].append((l, out[i + 1] if i + 1 < len(out) else '')); i += 2
fn = collections.Counter(); ln = collections.Counter(); tot = sum(c.values())
for a, k in c.items():
    ch = chains.get(a.lstrip('0') or '0', [])
    if not ch: fn['??'] += k; continue
    fn[ch[-1][0]] += k
    ln[ch[0][1].split('/')[-1] + ' ' + ch[-1][0][:40]] += k
for f, k in fn.most_common(n): print(f"{100*k/tot:6.2f}% {f}")
print('--- lines')
for f, k in ln.most_common(n): print(f"{100*k/tot:6.2f}% {f}")
