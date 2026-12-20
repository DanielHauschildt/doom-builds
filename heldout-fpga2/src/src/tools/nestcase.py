#!/usr/bin/env python3
# nestcase.py -- turn the engine's flat "case (st)" (about 6000 arms) into an equivalent two-level case
# "case (st[15:G]) ... case (st) ... endcase ... endcase" so that Yosys' proc_mux, which scans every arm of a
# switch for every signal, only scans the arms of the groups a signal is assigned in.
# Input: engine.v preprocessed by "verilator -E -P" (macros and includes expanded). Output: equivalent Verilog.
# Purely a source transformation of the circuit (no game data involved). GPLv2.
import re, sys

GROUP_BITS = 6   # 64 states per group

def tokenize(s):
    # tokens with their start/end offsets; strings, comments, numbers, identifiers, operators
    tok_re = re.compile(r'''
        (?P<ws>\s+) | (?P<lc>//[^\n]*) | (?P<bc>/\*.*?\*/) | (?P<str>"(?:\\.|[^"\\])*") |
        (?P<num>\d*'[sS]?[bBoOdDhH][0-9a-fA-FxXzZ_?]+|\d[\d_]*) |
        (?P<id>[A-Za-z_$][A-Za-z0-9_$]*|\\\S+) | (?P<op>.)''', re.S | re.X)
    out = []
    for m in tok_re.finditer(s):
        k = m.lastgroup
        if k in ('ws', 'lc', 'bc'):
            continue
        out.append((m.group(), m.start(), m.end()))
    return out

def skip_parens(t, i):
    # t[i] == '(' ; return index after the matching ')'
    d = 0
    while True:
        if t[i][0] in '([{': d += 1
        elif t[i][0] in ')]}': d -= 1
        i += 1
        if d == 0: return i

def parse_stmt(t, i):
    w = t[i][0]
    if w == 'begin':
        d = 0
        while True:
            x = t[i][0]
            if x == 'begin': d += 1
            elif x == 'end':
                d -= 1
                if d == 0: return i + 1
            i += 1
    if w in ('case', 'casez', 'casex'):
        d = 0
        while True:
            x = t[i][0]
            if x in ('case', 'casez', 'casex'): d += 1
            elif x == 'endcase':
                d -= 1
                if d == 0: return i + 1
            i += 1
    if w == 'if':
        i = skip_parens(t, i + 1)
        i = parse_stmt(t, i)
        if i < len(t) and t[i][0] == 'else':
            i = parse_stmt(t, i + 1)
        return i
    if w in ('for', 'while', 'repeat'):
        i = skip_parens(t, i + 1)
        return parse_stmt(t, i)
    # simple statement up to ';' at bracket depth 0
    d = 0
    while True:
        x = t[i][0]
        if x in '([{': d += 1
        elif x in ')]}': d -= 1
        elif x == ';' and d == 0: return i + 1
        i += 1

def eval_params(src):
    vals = {}
    def num(v):
        v = v.replace('_', '')
        m = re.match(r"(\d*)'[sS]?([bBoOdDhH])(.+)", v)
        if m:
            return int(m.group(3), {'b': 2, 'o': 8, 'd': 10, 'h': 16}[m.group(2).lower()])
        return int(v)
    for m in re.finditer(r'\blocalparam\b(?:\s*\[[^\]]*\])?(.*?);', src, re.S):
        body = re.sub(r'//[^\n]*', '', m.group(1))
        for part in re.split(r',(?![^()]*\))', body):
            if '=' not in part: continue
            k, e = part.split('=', 1)
            k = k.strip()
            e = re.sub(r"\d*'[sS]?[bBoOdDhH][0-9a-fA-F_]+|\b\d[\d_]*\b", lambda mm: str(num(mm.group())), e)
            try:
                vals[k] = int(eval(e.replace('/', '//'), {}, dict(vals)))
            except Exception:
                pass
    return vals

def main():
    src = open(sys.argv[1]).read()
    vals = eval_params(src)
    t = tokenize(src)
    # find "case (st)" of the main always block (the first one)
    for i in range(len(t) - 3):
        if t[i][0] == 'case' and t[i + 1][0] == '(' and t[i + 2][0] == 'st' and t[i + 3][0] == ')':
            break
    else:
        sys.exit('case (st) not found')
    case_tok = i
    j = i + 4
    arms = []      # (label token texts, value list, body start offset, body end offset, label start offset)
    default = None
    while t[j][0] != 'endcase':
        lab_start = j
        d = 0
        while not (t[j][0] == ':' and d == 0):
            if t[j][0] in '([{': d += 1
            elif t[j][0] in ')]}': d -= 1
            j += 1
        labels = src[t[lab_start][1]:t[j - 1][2]]
        body_start = j + 1
        j = parse_stmt(t, body_start)
        body = src[t[body_start][1]:t[j - 1][2]]
        if labels.strip() == 'default':
            default = body
            continue
        vs = []
        for lab in re.split(r',(?![^()]*\))', labels):
            e = re.sub(r"\d*'[sS]?[dD]([0-9_]+)", lambda mm: mm.group(1).replace('_', ''), lab.strip())
            e = re.sub(r"\d*'[sS]?[hH]([0-9a-fA-F_]+)", lambda mm: str(int(mm.group(1).replace('_', ''), 16)), e)
            vs.append(int(eval(e.replace('/', '//'), {}, dict(vals))))
        arms.append((labels, vs, body))
    end_tok = j
    # check uniqueness
    seen = {}
    for labels, vs, body in arms:
        for v in vs:
            if v in seen:
                sys.exit('duplicate case value %d: %s / %s' % (v, seen[v], labels))
            seen[v] = labels
    groups = {}
    for labels, vs, body in arms:
        g = {v >> GROUP_BITS for v in vs}
        if len(g) != 1:
            # labels spanning groups: split into one arm per value
            for v in vs:
                groups.setdefault(v >> GROUP_BITS, []).append(('%d' % v, body))
        else:
            groups.setdefault(g.pop(), []).append((labels, body))
    hi = 15
    out = ['case (st[%d:%d])' % (hi, GROUP_BITS)]
    for g in sorted(groups):
        out.append('  %d\'d%d: case (st)' % (hi - GROUP_BITS + 1, g))
        for labels, body in groups[g]:
            out.append('    %s: %s' % (labels, body))
        out.append('    default: %s' % default)
        out.append('  endcase')
    out.append('  default: %s' % default)
    out.append('endcase')
    res = src[:t[case_tok][1]] + '\n'.join(out) + src[t[end_tok][2]:]
    sys.stdout.write(res)
    sys.stderr.write('nestcase: %d arms, %d values, %d groups of %d states\n' % (len(arms), len(seen), len(groups), 1 << GROUP_BITS))

main()
