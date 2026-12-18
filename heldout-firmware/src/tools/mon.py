#!/usr/bin/env python3
# send monitor commands: tools/mon.py "screendump build/a.ppm" "sendkey ret"
import socket, sys, time
s = socket.socket(socket.AF_UNIX); import os; s.connect(os.environ.get('SOCK','build/mon.sock')); time.sleep(0.1); s.recv(65536)
for c in sys.argv[1:]:
    if c.startswith('sleep '):
        time.sleep(float(c[6:])); continue
    s.send((c + '\n').encode()); time.sleep(0.15)
    try:
        s.settimeout(0.3); print(s.recv(65536).decode(errors='replace').strip())
    except Exception: pass
