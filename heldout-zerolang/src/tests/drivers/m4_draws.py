# read-only: log every P_Random draw (prndindex write, hw watchpoint) with source file+offset and rbx/rsi/rdi. usage: m4_draws.py WAD DEMO T0 T1 (runs /tmp/dbg/app)
# read-only: log each prndindex write (draw) with code location. rtrace.py WAD DEMO T0 T1
import ctypes,os,sys,struct,glob,re
libc=ctypes.CDLL(None,use_errno=True)
libc.ptrace.argtypes=[ctypes.c_long,ctypes.c_long,ctypes.c_void_p,ctypes.c_void_p]
libc.ptrace.restype=ctypes.c_long
wad,demo,t0,t1=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4])
if os.environ.get("ALL"): pass
files={}
for f in glob.glob('/home/doombuild121/work/zerolang/src/code/s*.hex'):
  m=re.match(r's(\d+)(?:_o([0-9a-fA-F]{4}))?_',os.path.basename(f))
  if m: files.setdefault(int(m.group(1)),[]).append((int(m.group(2) or '0',16),os.path.basename(f)))
def where(va):
  s=(va-0x4000)//0x1000+1; o=(va-0x4000)%0x1000
  c=[x for x in sorted(files.get(s,[])) if x[0]<=o]
  return '%s+%x'%(c[-1][1],o-c[-1][0]) if c else 'slot%d+%x'%(s,o)
pid=os.fork()
if pid==0:
  libc.ptrace(0,0,None,None); fd=os.open('/dev/null',os.O_RDWR); os.dup2(fd,0); os.dup2(fd,1); os.dup2(fd,2)
  os.execv('/tmp/dbg/app',['app','-iwad',wad,'-timedemo',demo,'-nodraw'])
os.waitpid(pid,0)
libc.ptrace(0x4200,pid,None,ctypes.c_void_p(0x100000))
base=min(int(l.split('-')[0],16) for l in open(f'/proc/{pid}/maps') if '/tmp/dbg/app' in l)
libc.ptrace(6,pid,ctypes.c_void_p(848),ctypes.c_void_p(0x10000000))
libc.ptrace(6,pid,ctypes.c_void_p(848+8),ctypes.c_void_p(0x10000080))
libc.ptrace(6,pid,ctypes.c_void_p(848+7*8),ctypes.c_void_p(0x1D0005))
mem=open(f'/proc/{pid}/mem','rb',0)
def rd(a): mem.seek(a); return struct.unpack('<i',mem.read(4))[0]
regs=(ctypes.c_ulonglong*27)()
while True:
  libc.ptrace(7,pid,None,None); _,st=os.waitpid(pid,0)
  if os.WIFEXITED(st): break
  g=rd(0x10000000)
  if g>t1: break
  if g<t0: continue
  libc.ptrace(12,pid,None,ctypes.byref(regs)); rip=regs[16]
  va=rip-base
  if 0x4000<=va<0x200000: print(g, rd(0x10000080)&255, hex(va), where(va), 'rbx=%x rsi=%x rdi=%x'%(regs[5],regs[13],regs[14]))
os.kill(pid,9)
