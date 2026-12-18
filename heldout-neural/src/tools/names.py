import re, sys
names = {}
for l in open('/home/doombuild58/work/neural/build/phases.txt'):
    a, b = l.split(); names[int(a)] = b
for l in sys.stdin:
    m = re.search(r' pc (\d+)', l)
    if m: l = l.replace(' pc %s' % m.group(1), ' pc %s(%s)' % (m.group(1), names.get(int(m.group(1)), '?')), 1)
    print(l.rstrip())
