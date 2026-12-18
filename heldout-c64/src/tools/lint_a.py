#!/usr/bin/env python3
"""heuristic: A loaded, then a macro that clobbers A, then A used"""
import re, sys, glob
MAC = set('MOV32 MOV16 LDI32 LDI16 CLR32 CLR16 ADD32 SUB32 ADDI32 SUBI32 ADD16 SUB16 NEG32 NEGTO32 ASR32 FTOI ITOF16 SEXT16 ISZ32 SCMP32 SCMPI32 UCMP32 UCMPI32 EQ32 FMUL FDIV INC32 RGET RPUT OGET OPUT RGETI PUSHV POPV INC16 DEC16 EQ16 ISZ16 SCMP16 ASL32 LSR32 ADDI16 SETSTATE SETSTATEV CINFO TINFO SND SETPSP SETPSP_TAB BLT32 BGE32 BGT32 BLE32 JLT32 JGE32 JGT32 JLE32'.split())
LOAD = re.compile(r'^\s*(?:[@\w]+:)?\s*(lda|txa|tya|pla)\b', re.I)
USE = re.compile(r'^\s*(?:[@\w]+:)?\s*(sta|cmp|and|ora|eor|adc|sbc|tax|tay|pha|asl a|lsr a|rol a|ror a|jsr|jmp|beq|bne|bmi|bpl|rts)\b', re.I)
for f in sorted(glob.glob('src/*.s')):
    L = open(f).read().split('\n')
    for i, l in enumerate(L):
        if not LOAD.match(l):
            continue
        mac = None
        for j in range(i + 1, min(i + 8, len(L))):
            s = L[j].split(';')[0]
            if not s.strip():
                continue
            w = s.split()
            tok = w[0] if not w[0].endswith(':') else (w[1] if len(w) > 1 else '')
            if re.match(r'^[:@\w]+:$', s.strip()):
                break
            if tok in MAC:
                mac = (j, tok)
                continue
            if re.match(r'^\s*(?:[@\w]+:)?\s*(lda|txa|tya|pla)\b', s, re.I):
                break
            if USE.match(s):
                if mac and not tok.lower() in ('rts', 'jmp'):
                    print('%s:%d: A from line %d clobbered by %s (line %d) before %s' % (f, j + 1, i + 1, mac[1], mac[0] + 1, s.strip()))
                break
