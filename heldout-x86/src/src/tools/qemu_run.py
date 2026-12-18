#!/usr/bin/env python3
"""Headless QEMU test driver.

usage: qemu_run.py [--img doom.img] [--out DIR] [--time SECONDS] [script...]
Script items (run in order, times in seconds since start):
  @T           wait until T seconds after start
  key:NAME     QEMU sendkey (e.g. key:ret, key:esc, key:up, key:ctrl, key:y)
  hold:NAME:MS hold a key for MS milliseconds
  shot:NAME    screendump to OUT/NAME.png (converted from PPM)
  type:TEXT    send each character as a key
Serial output goes to OUT/serial.log. QEMU runs without KVM.
"""
import os, socket, subprocess, sys, time, zlib, struct

args = sys.argv[1:]
img = 'doom.img'
out = 'build/run'
total = 30.0
script = []
i = 0
while i < len(args):
    a = args[i]
    if a == '--img': img = args[i + 1]; i += 2; continue
    if a == '--out': out = args[i + 1]; i += 2; continue
    if a == '--time': total = float(args[i + 1]); i += 2; continue
    script.append(a); i += 1
os.makedirs(out, exist_ok=True)
mon = os.path.join(out, 'mon.sock')
if os.path.exists(mon): os.unlink(mon)
serial = os.path.join(out, 'serial.log')
cmd = ['qemu-system-x86_64', '-drive', 'format=raw,file=' + img, '-display', 'none',
       '-serial', 'file:' + serial, '-monitor', 'unix:%s,server,nowait' % mon, '-m', '128']
p = subprocess.Popen(cmd)
t0 = time.time()
for _ in range(100):
    if os.path.exists(mon): break
    time.sleep(0.05)
s = socket.socket(socket.AF_UNIX)
s.connect(mon)
s.settimeout(0.2)

def drain():
    try:
        while s.recv(65536): pass
    except Exception:
        pass

def mcmd(c):
    s.sendall((c + '\n').encode())
    time.sleep(0.05)
    drain()

def ppm_to_png(src, dst):
    d = open(src, 'rb').read()
    parts = d.split(b'\n', 3)
    w, h = map(int, parts[1].split())
    pix = parts[3]
    raw = b''.join(b'\0' + pix[y * w * 3:(y + 1) * w * 3] for y in range(h))
    def chunk(t, b):
        return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
    png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
    png += chunk(b'IDAT', zlib.compress(raw, 6)) + chunk(b'IEND', b'')
    open(dst, 'wb').write(png)

KEYMAP = {' ': 'spc', '-': 'minus', '=': 'equal', '.': 'dot', ',': 'comma', '/': 'slash', '\n': 'ret'}
drain()
for item in script:
    if item.startswith('@'):
        t = float(item[1:])
        while time.time() - t0 < t:
            time.sleep(0.02)
    elif item.startswith('key:'):
        mcmd('sendkey ' + item[4:])
    elif item.startswith('hold:'):
        _, k, ms = item.split(':')
        mcmd('sendkey %s %s' % (k, ms))
    elif item.startswith('type:'):
        for ch in item[5:]:
            mcmd('sendkey ' + KEYMAP.get(ch, ch))
            time.sleep(0.08)
    elif item.startswith('shot:'):
        name = os.path.join(out, item[5:])
        mcmd('screendump %s.ppm' % name)
        time.sleep(0.3)
        try:
            ppm_to_png(name + '.ppm', name + '.png')
            os.unlink(name + '.ppm')
        except Exception as e:
            print('screendump failed', e)
while time.time() - t0 < total and p.poll() is None:
    time.sleep(0.1)
try:
    mcmd('quit')
except Exception:
    pass
try:
    p.wait(3)
except Exception:
    p.kill()
print(open(serial, 'rb').read().decode('latin1')[-3000:])
