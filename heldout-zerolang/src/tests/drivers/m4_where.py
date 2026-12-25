# m4 debug helper (read-only): run the app under ptrace; at a fatal signal or at exit print the slot VA, registers, stack and PEEK=addr,addr dwords
import ctypes,os,sys,struct
libc=ctypes.CDLL(None,use_errno=True)
pid=os.fork()
if pid==0:
    libc.ptrace(0,0,0,0); fd=os.open('/dev/null',os.O_RDONLY); os.dup2(fd,0)
    os.execv(sys.argv[1],sys.argv[1:])
os.waitpid(pid,0)
maps=open(f'/proc/{pid}/maps').read()
libc.ptrace(0x4200,pid,0,0x40)
base=min(int(l.split('-')[0],16) for l in maps.splitlines() if sys.argv[1].split('/')[-1] in l)
while True:
    libc.ptrace(7,pid,0,0)
    _,st=os.waitpid(pid,0)
    if os.WIFEXITED(st): print('exit',os.WEXITSTATUS(st)); break
    sig=os.WSTOPSIG(st)
    regs=(ctypes.c_ulonglong*27)(); libc.ptrace(12,pid,0,ctypes.byref(regs))
    names='r15 r14 r13 r12 rbp rbx r11 r10 r9 r8 rax rcx rdx rsi rdi orig_rax rip cs eflags rsp ss'.split()
    r=dict(zip(names,regs))
    print('signal',sig,'VA',hex(r['rip']-base),' '.join(f'{n}={r[n]:x}' for n in 'rax rbx rcx rdx rsi rdi rbp rsp r11'.split()))
    stack=[]
    for i in range(8):
        w=libc.ptrace(2,pid,ctypes.c_void_p(r['rsp']+8*i),0); stack.append(hex(w&0xffffffffffffffff))
    print("stack",stack)
    for a in os.environ.get("PEEK","").split(","):
        if a: w=libc.ptrace(2,pid,ctypes.c_void_p(int(a,16)),0); print("peek",a,hex(w&0xffffffff),w&0xffffffff)
    break
