#!/usr/bin/env python3
"""Checks paren balance of .wat files: reports funcs that don't end at depth 0 before the next top-level form."""
import sys, re
for fn in sys.argv[1:]:
    src = open(fn).read(); depth = 0; line = 1; i = 0; instr = False; cur = None
    while i < len(src):
        c = src[i]
        if c == '\n':
            line += 1
            # a line starting a top-level form while depth>0 means the previous form is unclosed
            if src[i+1:i+6] in ('(func', '(glob', '(data') and depth != 0:
                print(f'{fn}:{line}: depth {depth} before new form; previous started at {cur}'); depth = 0
        if instr:
            if c == '\\': i += 2; continue
            if c == '"': instr = False
        elif c == ';' and src[i:i+2] == ';;':
            while i < len(src) and src[i] != '\n': i += 1
            continue
        elif c == '"': instr = True
        elif c == '(':
            if depth == 0: cur = line
            depth += 1
        elif c == ')':
            depth -= 1
            if depth < 0: print(f'{fn}:{line}: extra )'); depth = 0
        i += 1
    if depth: print(f'{fn}: final depth {depth}, form started at {cur}')
