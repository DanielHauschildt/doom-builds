"""Lint: `with c.when(X): ... c.ret/goto/call/tailcall` followed (in the same block) by state writes that are not inside
another `with c.when`. In the DSL a ret doesn't end the phase: later writes still happen unless masked."""
import ast, sys, glob
CTRL = {'ret', 'goto', 'call', 'tailcall'}
WRITES = {'s', 'set', 'setfl', 'aset', 'vset', 'setr', 'ret', 'goto', 'call', 'tailcall'}
WRITEF = {'setpl', 'mvset', 'sound', 'ssound', 'call_setstate', 'call_trymove', 'request_sight', 'request_spawn',
          'move_call', 'chsec_select', 'ncd_next', 'move_use', 'seeyou', 'lookp_inline', 'chase_snd'}

def is_when(st):
    return isinstance(st, ast.With) and any(isinstance(i.context_expr, ast.Call) and isinstance(i.context_expr.func, ast.Attribute)
                                            and i.context_expr.func.attr == 'when' for i in st.items)

def ends_ctrl(body):
    last = body[-1]
    if isinstance(last, ast.Expr) and isinstance(last.value, ast.Call):
        f = last.value.func
        return isinstance(f, ast.Attribute) and f.attr in CTRL
    return False

def writes(st):
    for m in ast.walk(st):
        if isinstance(m, ast.Call):
            f = m.func
            if isinstance(f, ast.Attribute) and f.attr in WRITES: return m.lineno
            if isinstance(f, ast.Name) and f.id in WRITEF: return m.lineno
    return None

def check(body, fn, path):
    for i, st in enumerate(body):
        if is_when(st) and ends_ctrl(st.body):
            for nx in body[i + 1:]:
                if is_when(nx): continue
                ln = writes(nx)
                if ln: print('%s:%d %s: when-block ending in control flow at line %d, unmasked write after it at %d' % (path, st.lineno, fn, st.lineno, ln))
        for field in ('body', 'orelse'):
            sub = getattr(st, field, None)
            if isinstance(sub, list) and sub and isinstance(sub[0], ast.stmt):
                check(sub, fn, path)

for path in sys.argv[1:] or sorted(glob.glob('src/game/*.py')):
    for f in ast.walk(ast.parse(open(path).read())):
        if isinstance(f, ast.FunctionDef): check(f.body, f.name, path)
