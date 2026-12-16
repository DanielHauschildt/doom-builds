#!/usr/bin/env python3
"""Play the terminal front end through a pseudo-terminal: pty_play.py <iwad> <outdir> [engine options]
Sends keys, decodes the 24-bit half-block output and writes PPM pictures of what the terminal shows."""
import os,pty,sys,time,select,struct,fcntl,termios,re
R,C=51,160
exe=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','doom-forth')
pid,fd=pty.fork()
if pid==0: os.execv(exe,[exe,'-iwad',sys.argv[1]]+sys.argv[3:])
fcntl.ioctl(fd,termios.TIOCSWINSZ,struct.pack('HHHH',R,C,0,0))
buf=b''; frames=0; total=0
def pump(t):
    global buf,total
    end=time.time()+t
    while time.time()<end:
        if select.select([fd],[],[],0.02)[0]:
            try: d=os.read(fd,1<<20)
            except OSError: return False
            buf+=d; total+=len(d); buf=buf[-3000000:]
    return True
def shot(name):
    parts=buf.split(b'\x1b[H')
    f=parts[-2]; fg=bg=(0,0,0); rows=[]
    for line in f.split(b'\r\n'):
        u=[];l=[]
        for m in re.finditer(rb'\x1b\[(38|48);2;(\d+);(\d+);(\d+)m|\xe2\x96\x80',line):
            if m.group(1):
                c=tuple(map(int,m.group(2,3,4)))
                if m.group(1)==b'38': fg=c
                else: bg=c
            else: u.append(fg); l.append(bg)
        if u: rows+=[u,l]
    w=len(rows[0]); open(sys.argv[2]+'/'+name+'.ppm','wb').write(b'P6 %d %d 255\n'%(w,len(rows))+b''.join(bytes(p) for r in rows for p in r))
    print(name,w,len(rows))
os.makedirs(sys.argv[2],exist_ok=True)
t0=time.time(); pump(3); shot('1-title')
for k,t in ((b'\x1b',.3),(b'\r',.3)): os.write(fd,k); pump(t)
shot('2-menu'); os.write(fd,b'\r'); pump(.3); os.write(fd,b'\r'); pump(.3); os.write(fd,b'\r'); pump(3); shot('3-level')
for i in range(20): os.write(fd,b'\x1b[A'); pump(.05)
os.write(fd,b'\x1b[C'); pump(.5); os.write(fd,b'f'); pump(.15); shot('4-moved')
os.write(fd,b'\t'); pump(.5); shot('5-map'); os.write(fd,b'\t'); pump(.3)
n=buf.count(b'\x1b[H'); buf=b''; s=time.time(); pump(3); print('frames/s %.1f'%(buf.count(b'\x1b[H')/(time.time()-s)),'bytes',total)
os.write(fd,b'\x1b[21~'); pump(.3); shot('6-quit'); os.write(fd,b'y'); pump(1)
p,st=os.waitpid(pid,os.WNOHANG); print('exited' if p else 'STILL RUNNING',st)
if not p: os.kill(pid,9)
else: print(buf[-200:])
