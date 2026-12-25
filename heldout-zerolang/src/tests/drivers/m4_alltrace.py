# read-only: per-tic trace of every player in the game (ptrace + gametic watchpoint, runs /tmp/dbg/app). usage: m4_alltrace.py WAD DEMO OUTPREFIX
# writes OUTPREFIX_pN.txt in the -tracetics format (tic prnd x y angle health); feed to m4_demo_usecheck/stuck/deaths with the player index
import ctypes,os,sys,struct
libc=ctypes.CDLL(None,use_errno=True)
libc.ptrace.argtypes=[ctypes.c_long,ctypes.c_long,ctypes.c_void_p,ctypes.c_void_p]
wad,demo,out=sys.argv[1],sys.argv[2],sys.argv[3]
pid=os.fork()
if pid==0:
  libc.ptrace(0,0,None,None); fd=os.open('/dev/null',os.O_RDWR); os.dup2(fd,0); os.dup2(fd,1); os.dup2(fd,2)
  os.execv('/tmp/dbg/app',['app','-iwad',wad,'-timedemo',demo,'-nodraw'])
os.waitpid(pid,0)
libc.ptrace(0x4200,pid,None,ctypes.c_void_p(0x100000))  # exitkill
libc.ptrace(6,pid,ctypes.c_void_p(848),ctypes.c_void_p(0x10000000))
libc.ptrace(6,pid,ctypes.c_void_p(848+7*8),ctypes.c_void_p(0xD0001))
mem=open(f'/proc/{pid}/mem','rb',0)
def rd(a): mem.seek(a); return struct.unpack("<i",mem.read(4))[0]
F=[open(out+'_p%d.txt'%i,'w') for i in range(4)]
last=-1
while True:
  libc.ptrace(7,pid,None,None); _,st=os.waitpid(pid,0)
  if os.WIFEXITED(st) or os.WIFSIGNALED(st): break
  g=rd(0x10000000)
  if g==last: continue
  last=g
  for i in range(4):
    if not rd(0x10000034+4*i): continue
    P=0x10000400+512*i; pm=rd(P)&0xffffffff
    if pm==0: continue
    F[i].write('%d %d %08x %08x %08x %d\n'%(g-1,rd(0x10000080)&255,rd(pm+12)&0xffffffff,rd(pm+16)&0xffffffff,rd(pm+32)&0xffffffff,rd(P+32)))
try: os.kill(pid,9)
except ProcessLookupError: pass
