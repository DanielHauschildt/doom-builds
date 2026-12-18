"""Lint: a Python variable assigned inside `with c.when(...)` and read after that block.
`when` masks only state writes; such a variable carries the unmasked value."""
import ast, sys, glob

def is_when(w):
    return any(isinstance(i.context_expr, ast.Call) and isinstance(i.context_expr.func, ast.Attribute)
               and i.context_expr.func.attr == 'when' for i in w.items)

def assigned(nodes):
    out = set()
    for n in nodes:
        for m in ast.walk(n):
            if isinstance(m, ast.Name) and isinstance(m.ctx, ast.Store):
                out.add(m.id)
    return out

def loaded(nodes):
    out = {}
    for n in nodes:
        for m in ast.walk(n):
            if isinstance(m, ast.Name) and isinstance(m.ctx, ast.Load):
                out.setdefault(m.id, m.lineno)
    return out

def check_block(body, fn, path, rest_after):
    for i, st in enumerate(body):
        after = body[i + 1:] + rest_after
        if isinstance(st, ast.With) and is_when(st):
            a = assigned(st.body)
            # names re-assigned (as a whole) after the block are fine if assigned before use; keep simple
            l = loaded(after)
            for name in sorted(a & set(l)):
                print('%s:%d %s: %r assigned in when (line %d), read at line %d' % (path, st.lineno, fn, name, st.lineno, l[name]))
        for field in ('body', 'orelse', 'finalbody'):
            sub = getattr(st, field, None)
            if isinstance(sub, list) and sub and isinstance(sub[0], ast.stmt):
                check_block(sub, fn, path, after)

for path in sys.argv[1:] or glob.glob('src/game/*.py'):
    tree = ast.parse(open(path).read())
    for f in ast.walk(tree):
        if isinstance(f, ast.FunctionDef):
            check_block(f.body, f.name, path, [])
