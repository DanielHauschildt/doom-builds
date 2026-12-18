#!/usr/bin/env python3
"""Checks a FORTDOOM_TBDEBUG=2 trace (stderr of the game) against the rules of VARIANT.md, with an independent
re-implementation of the decisions. Usage: check_variant.py trace.txt [states.json]. Prints a summary of the rules
reached and every violation; exit status 1 if any rule is broken."""
import json, sys, collections

trace = sys.argv[1]
sj = sys.argv[2] if len(sys.argv) > 2 else '/home/doombuild91/spec/data/states.json'
action = {s['state']: (s['action'] or '') for s in json.load(open(sj))['data']}

ANG45 = 8192  # in units of the trace (angle >> 16)

def parse(line):
    w = line.split()
    d = {'mode': w[3]}
    for kv in w[1:]:
        if '=' in kv:
            k, v = kv.split('=', 1)
            d[k] = v
    for k in ('gt', 'lt', 'act', 'n', 'ang', 'anc', 'x', 'y', 'hp', 'wst', 'st'):
        d[k] = int(d[k])
    d['cmd'] = [int(v) for v in d['cmd'].split(',')]
    d['eff'] = [int(v) for v in d['eff'].split(',')]
    return d

rows = [parse(l) for l in open(trace) if l.startswith('TB ') and ' eff=' in l]
reached = collections.Counter()
errors = []
def err(d, msg):
    errors.append('gt=%d: %s' % (d['gt'], msg))

def startkind(cmd, ang, anchor):
    f, s, t, b = cmd
    if b & 128: return 0
    if b & 1 or b & 4: return 2
    if f or s: return 1
    if b & 2 or b & 64: return 1
    d = (ang + t - anchor) % 65536          # trace angles have 16 bits; turn is in the same units
    if ANG45 < d < 65536 - ANG45: return 1
    return 0

kind = 0; n = 0; first = None; blocked = False
prev = None
for d in rows:
    newlevel = prev is None or d['lt'] < prev['lt'] or (d['lt'] <= 1 and prev['lt'] > 1)
    if newlevel:
        kind = 0; n = 0; blocked = False
        if prev is not None: reached['level start ends action, anchor reset'] += 1
        if d['mode'] == 'WAIT' and d['anc'] != (d['ang'] - d['cmd'][2]) % 65536:
            err(d, 'anchor at level start is not the body angle')
        prev = d
        continue
    alive = prev['st'] == 0
    if not alive:
        exp = 'RUN'; kind = 0
        reached['dead: every tic runs'] += 1
        if d['eff'] != d['cmd']: err(d, 'dead player must use the delivered command')
    elif kind:
        exp = 'RUN'; n += 1
        f0, s0, t0, b0 = first
        b = b0
        if kind == 2 and (b0 & 1) and n > 8 and blocked: b = b0 & ~1
        want = [f0, s0, 0, b]
        if d['eff'] != want: err(d, 'repeated command %s, expected %s' % (d['eff'], want))
        reached['repeated command (tic %s)' % ('2-8' if n <= 8 else '9+')] += 1
        if kind == 2 and (b0 & 1) and n > 8: reached['weapon action: fire %s after tic 8' % ('dropped' if blocked else 'kept')] += 1
        if d['cmd'] != first and d['cmd'] != [0, 0, 0, 0]: reached['delivered command ignored during action'] += 1
    else:
        k = startkind(d['cmd'], prev['ang'], prev['anc'])
        if k:
            exp = 'RUN'; kind = k; n = 1; first = d['cmd'][:]; blocked = False
            f, s, t, b = d['cmd']
            why = 'fire' if b & 1 else 'change weapon' if b & 4 else 'move' if (f or s) else 'use' if b & 2 else 'wait button' if b & 64 else 'turn > 45'
            reached['action start by ' + why] += 1
            if d['eff'] != d['cmd']: err(d, 'first tic must use the delivered command')
        else:
            exp = 'WAIT'
            reached['waiting tic'] += 1
            if d['cmd'][2]: reached['free turn'] += 1
            if d['cmd'][3] & 128: reached['special command waits'] += 1
            if d['ang'] != (prev['ang'] + d['cmd'][2]) % 65536: err(d, 'free turn wrong')
            if (d['lt'], d['x'], d['y'], d['hp']) != (prev['lt'], prev['x'], prev['y'], prev['hp']): err(d, 'world changed in a waiting tic')
            if d['anc'] != prev['anc']: err(d, 'anchor changed in a waiting tic')
    if d['mode'].strip() != exp:
        err(d, 'expected %s, got %s' % (exp, d['mode'])); prev = d; continue
    if exp == 'RUN':
        if d['lt'] != prev['lt'] + 1: err(d, 'level clock must count running tics')
        if d['anc'] != d['ang']: err(d, 'anchor must be the angle after a running tic')
        if kind:
            a = action.get(d['wst'], '')
            if kind == 2 and a not in ('weapon ready', 'raise weapon'): blocked = True
            ended = False
            if d['st'] != 0: ended = True; reached['death ends action'] += 1
            elif kind == 1 and n >= 8: ended = True; reached['step lasts 8 tics'] += 1
            elif kind == 2 and ((n >= 8 and a == 'weapon ready') or n >= 105):
                ended = True; reached['weapon action ends at ready (n=%s)' % ('8' if n == 8 else '>8' if n < 105 else '105')] += 1
            if ended: kind = 0
        if d['act'] != kind: err(d, 'action kind %d, expected %d (n=%d)' % (d['act'], kind, n))
        if kind and d['n'] != n: err(d, 'action tic %d, expected %d' % (d['n'], n))
    prev = d

print('tics checked:', len(rows))
for k in sorted(reached): print('  %-45s %d' % (k, reached[k]))
print('violations:', len(errors))
for e in errors[:30]: print('  ' + e)
sys.exit(1 if errors else 0)
