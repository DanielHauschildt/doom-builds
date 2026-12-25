#!/usr/bin/env python3
"""Combine the hand-written hex sources into one image source and check it with zero.

This script only places bytes the author wrote: it copies each .hex file to its fixed file offset, fills the
gaps with trap padding (cc) or zero data, writes project.json (metadata), and then runs `zero pack`,
`zero verify-elf` and `zero lint-offsets`. It never creates, changes or relocates an instruction.
"""
import json, os, re, subprocess, sys, shutil, glob

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CODE = os.path.join(ROOT, 'src', 'code')
DATA = os.path.join(ROOT, 'src', 'data', 'data.hex')
ZERO = os.environ.get('ZERO', '/opt/zerolang/bin/zero')

NSLOTS = 160
SLOT_FILE0 = 0x2000          # file offset of slot 1
SLOT_VA0 = 0x4000            # VA of slot 1
DATA_FILE = 0xA2000
DATA_MAX = 0x50000
FILE_END = DATA_FILE + DATA_MAX
SYSCALLS = ["read", "write", "openat", "close", "lseek", "mmap", "exit_group", "ioctl", "fcntl",
            "clock_gettime", "nanosleep", "socket", "connect"]

RULER = re.compile(r'^\s*(?:0x)?[0-9a-fA-F]{1,8}:')


def parse(path):
    """Return (lines, bytes) where lines = [(byte_offset_or_None, comment_text, bytes)] per source line."""
    out = []
    data = bytearray()
    for n, raw in enumerate(open(path, encoding='utf-8').read().splitlines(), 1):
        cut = len(raw)
        for ch in ';#':
            i = raw.find(ch)
            if i >= 0:
                cut = min(cut, i)
        code, comment = raw[:cut], raw[cut:]
        code = RULER.sub('', code, count=1)
        bs = bytearray()
        for tok in code.split():
            if len(tok) % 2 or not re.fullmatch(r'[0-9a-fA-F]+', tok):
                sys.exit(f'{path}:{n}: bad hex token {tok!r}')
            bs += bytes.fromhex(tok)
        out.append((len(data) if bs else None, comment, bytes(bs)))
        data += bs
    return out, bytes(data)


def emit(lines, base, srcname, dst):
    dst.append(f'; ---- {srcname} at file offset {base:#x}')
    for off, comment, bs in lines:
        if bs:
            dst.append(f'{base + off:08x}: ' + ' '.join(f'{b:02x}' for b in bs) + (' ' + comment if comment else ''))
        elif comment.strip():
            dst.append(comment)


def pad(dst, start, end, byte):
    while start < end:
        n = min(16, end - start)
        if start % 16:
            n = min(n, 16 - start % 16)
        dst.append(f'{start:08x}: ' + ' '.join([byte] * n))
        start += n


def main():
    out = ROOT + '/src'
    args = sys.argv[1:]
    if '--help' in args:
        sys.exit('build.py [--out DIR] [--placeholder 10,30] [--override N=path.hex]... [--quiet]')
    quiet = '--quiet' in args
    if '--out' in args:
        out = os.path.abspath(args[args.index('--out') + 1])
    os.makedirs(out, exist_ok=True)
    src = []
    ranges = []
    # headers
    lines, b = parse(os.path.join(CODE, 'elf.hex'))
    emit(lines, 0, 'elf.hex', src)
    pad(src, len(b), 0x1000, '00')
    lines, b = parse(os.path.join(CODE, 'envelope.hex'))
    src.append('; code:')
    emit(lines, 0x1000, 'envelope.hex', src)
    pad(src, 0x1000 + len(b), 0x1100, 'cc')
    lines, b = parse(os.path.join(CODE, 's000_main.hex'))
    if len(b) > 0xF00:
        sys.exit('s000_main too large')
    emit(lines, 0x1100, 's000_main.hex', src)
    pad(src, 0x1100 + len(b), 0x2000, 'cc')
    ranges.append({"range_id": "leaf_main", "file_offset": 0x1100, "capacity": 0xF00, "used_length": len(b),
                   "allowed_edges": []})
    total_code = len(b)
    # slots
    files = {}
    for p in sorted(glob.glob(os.path.join(CODE, 's[0-9][0-9][0-9]*.hex'))):
        name = os.path.basename(p)
        m = re.fullmatch(r's(\d{3})(?:_o([0-9a-fA-F]{4}))?(?:_[A-Za-z0-9_.-]+)?\.hex', name)
        if not m:
            sys.exit(f'bad slot file name {name}')
        n = int(m.group(1))
        if n == 0:
            continue
        if not 1 <= n <= NSLOTS:
            sys.exit(f'{name}: slot out of range')
        sub = int(m.group(2), 16) if m.group(2) else None
        files.setdefault(n, []).append((sub, p, name))
    # --placeholder 10,30 : use the placeholder for these slots;  --override N=path (repeatable): use this file
    forced = set()
    if '--placeholder' in args:
        forced = {int(x) for x in args[args.index('--placeholder') + 1].split(',') if x}
    for i, a in enumerate(args):
        if a == '--override':
            n, p = args[i + 1].split('=', 1)
            files[int(n)] = [(None, os.path.abspath(p), os.path.basename(p))]
    for p in glob.glob(os.path.join(CODE, 'placeholder', 's[0-9][0-9][0-9].hex')):
        n = int(os.path.basename(p)[1:4])
        if n not in files or n in forced:
            files[n] = [(None, p, 'placeholder/' + os.path.basename(p))]
    for n in range(1, NSLOTS + 1):
        fbase = SLOT_FILE0 + (n - 1) * 0x1000
        items = files.get(n, [])
        if not items:
            pad(src, fbase, fbase + 0x1000, 'cc')
            continue
        if any(s is None for s, _, _ in items) and len(items) > 1:
            sys.exit(f'slot {n}: a whole-slot file and other files')
        items.sort(key=lambda t: (t[0] or 0))
        pos = fbase
        for i, (sub, p, name) in enumerate(items):
            off = sub or 0
            cap = (items[i + 1][0] if i + 1 < len(items) else 0x1000) - off
            lines, b = parse(p)
            if len(b) > cap:
                sys.exit(f'{name}: {len(b)} bytes, capacity {cap}')
            if len(b) == 0:
                continue
            pad(src, pos, fbase + off, 'cc')
            emit(lines, fbase + off, name, src)
            pos = fbase + off + len(b)
            rid = f's{n:03d}' + (f'_o{off:04x}' if sub is not None else '')
            ranges.append({"range_id": rid, "file_offset": fbase + off, "capacity": cap, "used_length": len(b),
                           "allowed_edges": []})
            total_code += len(b)
        pad(src, pos, fbase + 0x1000, 'cc')
    # data
    src.append('; data:')
    if os.path.exists(DATA):
        lines, b = parse(DATA)
        if len(b) > DATA_MAX:
            sys.exit(f'data blob {len(b)} bytes > {DATA_MAX}')
        emit(lines, DATA_FILE, 'data.hex', src)
    else:
        b = b''
    pad(src, DATA_FILE + len(b), FILE_END, '00')
    gh = os.path.join(out, 'game.hex')
    open(gh, 'w').write('\n'.join(src) + '\n')
    proj = {"schema": "zerolang-project-v1", "target": "linux-x86_64", "abi": "zerolang-func-v2",
            "ranges": ranges, "allowed_syscalls": SYSCALLS}
    json.dump(proj, open(os.path.join(out, 'project.json'), 'w'), indent=2)
    for f in ('intent.md', 'tests/public.json'):
        if not os.path.exists(os.path.join(out, f)):
            os.makedirs(os.path.dirname(os.path.join(out, f)), exist_ok=True)
            shutil.copy(os.path.join(ROOT, 'src', f), os.path.join(out, f))
    app = os.path.join(out, 'app')
    r = subprocess.run([ZERO, 'pack', '--file', gh, '--out', app, '--executable'], capture_output=True, text=True)
    if r.returncode:
        sys.exit('pack failed: ' + r.stdout + r.stderr)
    r = subprocess.run([ZERO, 'verify-elf', '--elf', app, '--project', out], capture_output=True, text=True)
    v = json.loads(r.stdout)
    ok = v.get('ok')
    print(f'code bytes {total_code}, ranges {len(ranges)}, data {len(b)}; verify-elf: {v.get("code")}'
          + ('' if ok else f' -- {v.get("message")} offset={v.get("offset")}'))
    r = subprocess.run([ZERO, 'lint-offsets', '--file', gh], capture_output=True, text=True)
    lv = json.loads(r.stdout)
    probs = lv.get('problems', [])
    if probs:
        print(f'lint-offsets: {len(probs)} problem(s)')
        for p in probs[:40]:
            print('  ', p.get('message'), '| intended', p.get('intendedOffset'), 'actual', p.get('actualTarget'))
    else:
        print('lint-offsets: clean')
    r = subprocess.run([sys.executable, os.path.join(ROOT, 'tools', 'checkasm.py'), gh], capture_output=True, text=True)
    cl = r.stdout.strip().splitlines()
    for l in cl[-41:]:
        print('  ' + l if not l.startswith('checkasm') else l)
    casm_ok = cl and cl[-1].endswith(' 0 problems')
    sys.exit(0 if ok and not probs and casm_ok else 1)


if __name__ == '__main__':
    main()
