# read-only: at gametic==T dump player 0 state and all mobjs within R of player 0. usage: m4_mobjs.py WAD DEMO T1,T2.. R (runs /tmp/dbg/app)
# read-only ptrace dumper: pdump.py WAD DEMO TIC[,TIC..] RADIUS  -> mobjs/thinkers when gametic becomes TIC
import ctypes,os,sys,struct
libc=ctypes.CDLL(None,use_errno=True)
libc.ptrace.argtypes=[ctypes.c_long,ctypes.c_long,ctypes.c_void_p,ctypes.c_void_p]
wad,demo,tics,rad=sys.argv[1],sys.argv[2],[int(v) for v in sys.argv[3].split(',')],float(sys.argv[4])
pid=os.fork()
if pid==0:
  libc.ptrace(0,0,None,None); fd=os.open('/dev/null',os.O_RDWR); os.dup2(fd,0); os.dup2(fd,1); os.dup2(fd,2)
  os.execv('/tmp/dbg/app',['app','-iwad',wad,'-timedemo',demo,'-nodraw'])
os.waitpid(pid,0)
libc.ptrace(0x4200,pid,None,ctypes.c_void_p(0x100000))  # exitkill
libc.ptrace(6,pid,ctypes.c_void_p(848),ctypes.c_void_p(0x10000000))
libc.ptrace(6,pid,ctypes.c_void_p(848+7*8),ctypes.c_void_p(0xD0001))
mem=open(f'/proc/{pid}/mem','rb',0)
def rd(a): mem.seek(a); return struct.unpack('<i',mem.read(4))[0]
while tics:
  libc.ptrace(7,pid,None,None); _,st=os.waitpid(pid,0)
  if os.WIFEXITED(st): break
  if rd(0x10000000)!=tics[0]: continue
  tics.pop(0)
  pm=rd(0x10000400); px,py=rd(pm+12)/65536,rd(pm+16)/65536
  P=0x10000400;print('   plr ready',rd(P+112),'pend',rd(P+116),'ammo',[rd(P+156+4*i) for i in range(4)],'own',[rd(P+120+4*i) for i in range(9)],'psp',(rd(P+244)-0x10210110)//32,rd(P+248),rd(P+256)/65536,'atkdown',rd(P+188),'cmdbtn',rd(P+12)>>24 &255,'refire',rd(P+200),'cards',[rd(P+68+4*i) for i in range(6)],'hp',rd(P+32),'armor',rd(P+36),rd(P+40),'kills',rd(P+204),'items',rd(P+208),'max',[rd(P+172+4*i) for i in range(4)],'clip',[rd(0x10000158+4*i) for i in range(4)])
  print('== gametic',rd(0x10000000),'prnd',rd(0x10000080)&255,'player %.3f %.3f'%(px,py),'mom %.3f %.3f'%(rd(pm+72)/65536,rd(pm+76)/65536))
  t=rd(0x10000108); cnt={}
  while t!=0x10000104:
    f=rd(t+8); cnt[f]=cnt.get(f,0)+1
    if f==1:
      x,y=rd(t+12)/65536,rd(t+16)/65536
      if abs(x-px)<rad and abs(y-py)<rad:
        print(hex(t),'type',rd(t+88),'xy %.2f %.2f z %.1f'%(x,y,rd(t+20)/65536),'r',rd(t+64)>>16,'fl',hex(rd(t+104)&0xffffffff),'hp',rd(t+108),'st',hex(rd(t+100)),'tics',rd(t+96),'tgt',hex(rd(t+120)&0xffffffff),'mdir',rd(t+112),'mcnt',rd(t+116),'rt',rd(t+124))
    t=rd(t+4)
  print('thinker counts',cnt)
os.kill(pid,9)
