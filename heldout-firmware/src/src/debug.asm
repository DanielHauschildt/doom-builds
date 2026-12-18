; debug.asm -- state summary on the serial port (level start, completion, end of recordings)
section .data
dbg_s_tic:  db ' tic=',0
dbg_s_map:  db ' map=',0
dbg_s_lt:   db ' leveltime=',0
dbg_s_hp:   db ' health=',0
dbg_s_xy:   db ' x,y,z=',0
dbg_s_k:    db ' kills,items,secrets=',0
dbg_s_rnd:  db ' prnd=',0
dbg_s_c:    db ',',0
dbg_s_load: db '[level start]',0
dbg_s_done: db '[level completed]',0
dbg_s_dend: db '[recording ends]',0
section .text
%macro DBGNUM 2
        mov     rdi, %1
        call    I_Print
        mov     edi, %2
        call    I_PrintDec
%endmacro
; dbg_state(rdi = tag)
dbg_state:
        push    rbx
        call    I_Print
        DBGNUM  dbg_s_tic, [gametic]
        DBGNUM  dbg_s_map, [gamemap]
        DBGNUM  dbg_s_lt, [leveltime]
        DBGNUM  dbg_s_rnd, [prndindex]
        mov     ebx, [players + player.mo]
        test    ebx, ebx
        jz      .nomo
        DBGNUM  dbg_s_hp, [players + player.health]
        DBGNUM  dbg_s_xy, [rbx + mobj.x]
        DBGNUM  dbg_s_c, [rbx + mobj.y]
        DBGNUM  dbg_s_c, [rbx + mobj.z]
        DBGNUM  dbg_s_k, [players + player.killcount]
        DBGNUM  dbg_s_c, [players + player.itemcount]
        DBGNUM  dbg_s_c, [players + player.secretcount]
.nomo:  mov     rdi, s_nl
        call    I_Print
        pop     rbx
        ret
section .data
dbg_s_trace: db '-trace',0
dbg_tracing: dd -1
dbg_s_t: db 'T',0
section .text
; dbg_trace: with -trace on the command line, one line per level tic:
; T gametic leveltime prnd x y z angle health momx momy fwd side turn buttons
dbg_trace:
        push    rbx
        cmp     dword [dbg_tracing], -1
        jne     .k
        mov     rdi, dbg_s_trace
        call    M_CheckParm
        mov     [dbg_tracing], eax
.k:     cmp     dword [dbg_tracing], 0
        je      .r
        mov     ebx, [players + player.mo]
        test    ebx, ebx
        jz      .r
        mov     rdi, dbg_s_t
        call    I_Print
        DBGNUM  dbg_s_spc, [gametic]
        DBGNUM  dbg_s_spc, [leveltime]
        DBGNUM  dbg_s_spc, [prndindex]
        DBGNUM  dbg_s_spc, [rbx + mobj.x]
        DBGNUM  dbg_s_spc, [rbx + mobj.y]
        DBGNUM  dbg_s_spc, [rbx + mobj.z]
        mov     rdi, dbg_s_spc
        call    I_Print
        mov     edi, [rbx + mobj.angle]
        call    I_PrintHex
        DBGNUM  dbg_s_spc, [players + player.health]
        DBGNUM  dbg_s_spc, [rbx + mobj.momx]
        DBGNUM  dbg_s_spc, [rbx + mobj.momy]
        movsx   eax, byte [players + player.cmd + ticcmd.forwardmove]
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        movsx   eax, byte [players + player.cmd + ticcmd.sidemove]
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        movsx   eax, word [players + player.cmd + ticcmd.angleturn]
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        movzx   eax, byte [players + player.cmd + ticcmd.buttons]
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        mov     rdi, s_nl
        call    I_Print
.r:     pop     rbx
        ret
section .data
dbg_s_spc: db ' ',0
section .text
section .bss
dbg_tmp: resq 1
section .text
section .data
dbg_s_selftest: db '-selftest',0
dbg_seed: dd 12345
section .text
; xorshift random for tests -> eax
dbg_rand:
        mov     eax, [dbg_seed]
        mov     ecx, eax
        shl     ecx, 13
        xor     eax, ecx
        mov     ecx, eax
        shr     ecx, 17
        xor     eax, ecx
        mov     ecx, eax
        shl     ecx, 5
        xor     eax, ecx
        mov     [dbg_seed], eax
        ret
; dbg_rarg: random value with random magnitude
dbg_rarg:
        call    dbg_rand
        push    rax
        call    dbg_rand
        and     eax, 31
        mov     ecx, eax
        pop     rax
        sar     eax, cl
        ret
dbg_selftest:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rdi, dbg_s_selftest
        call    M_CheckParm
        test    eax, eax
        jz      .out
        mov     ebx, 3000
.l:     call    dbg_rarg
        mov     r12d, eax
        call    dbg_rarg
        mov     r13d, eax
        mov     rdi, dbg_s_t
        call    I_Print
        DBGNUM  dbg_s_spc, r12d
        DBGNUM  dbg_s_spc, r13d
        mov     edi, r12d
        mov     esi, r13d
        call    FixedMul
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        mov     edi, r12d
        mov     esi, r13d
        call    P_AproxDistance
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
        xor     edi, edi
        xor     esi, esi
        mov     edx, r12d
        mov     ecx, r13d
        call    R_PointToAngle2
        mov     [dbg_tmp], eax
        mov     rdi, dbg_s_spc
        call    I_Print
        mov     edi, [dbg_tmp]
        call    I_PrintHex
        cmp     r13d, 0
        je      .nodiv
        cmp     r12d, 0x80000000
        je      .nodiv
        mov     edi, r12d
        mov     esi, r13d
        call    FixedDiv
        mov     [dbg_tmp], eax
        DBGNUM  dbg_s_spc, [dbg_tmp]
.nodiv: mov     rdi, s_nl
        call    I_Print
        dec     ebx
        jnz     .l
        jmp     I_Quit
.out:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret
section .data
dbg_s_dmg: db 'D',0
section .text
; dbg_damage: rbx=target r12=inflictor r13=source r14d=damage (called from P_DamageMobj)
dbg_damage:
        cmp     dword [dbg_tracing], 0
        jle     .r
        mov     rdi, dbg_s_dmg
        call    I_Print
        DBGNUM  dbg_s_spc, [gametic]
        DBGNUM  dbg_s_spc, [rbx+mobj.type]
        DBGNUM  dbg_s_spc, [rbx+mobj.health]
        DBGNUM  dbg_s_spc, r14d
        mov     dword [dbg_tmp], -1
        test    r12, r12
        jz      .a
        mov     eax, [r12+mobj.type]
        mov     [dbg_tmp], eax
.a:     DBGNUM  dbg_s_spc, [dbg_tmp]
        mov     dword [dbg_tmp], -1
        test    r13, r13
        jz      .b
        mov     eax, [r13+mobj.type]
        mov     [dbg_tmp], eax
.b:     DBGNUM  dbg_s_spc, [dbg_tmp]
        DBGNUM  dbg_s_spc, [prndindex]
        test    r12, r12
        jz      .ni
        DBGNUM  dbg_s_spc, [r12+mobj.x]
        DBGNUM  dbg_s_spc, [r12+mobj.y]
        DBGNUM  dbg_s_spc, [r12+mobj.z]
        DBGNUM  dbg_s_spc, [rbx+mobj.x]
        DBGNUM  dbg_s_spc, [rbx+mobj.y]
        DBGNUM  dbg_s_spc, [rbx+mobj.z]
        DBGNUM  dbg_s_spc, [rbx+mobj.momx]
        DBGNUM  dbg_s_spc, [rbx+mobj.momy]
        mov     eax, [rbx+mobj.player]
        test    eax, eax
        jz      .ni
        mov     [dbg_tmp], rax
        mov     rax, [dbg_tmp]
        DBGNUM  dbg_s_pw, [rax+player.powers]
        mov     rax, [dbg_tmp]
        DBGNUM  dbg_s_spc, [rax+player.cheats]
        mov     rax, [dbg_tmp]
        DBGNUM  dbg_s_spc, [rax+player.armortype]
        mov     rax, [dbg_tmp]
        DBGNUM  dbg_s_spc, [rax+player.armorpoints]
.ni:    mov     rdi, s_nl
        call    I_Print
.r:     ret
section .data
dbg_s_x: db 'X',0
section .text
; rbx = line, r13 = thing
dbg_cross:
        cmp     dword [dbg_tracing], 0
        jle     .r
        mov     rdi, dbg_s_x
        call    I_Print
        DBGNUM  dbg_s_spc, [gametic]
        DBGNUM  dbg_s_spc, [rbx+line.index]
        DBGNUM  dbg_s_spc, [rbx+line.special]
        DBGNUM  dbg_s_spc, [r13+mobj.type]
        mov     rdi, s_nl
        call    I_Print
.r:     ret

section .data
dbg_s_r: db 'R',0
dbg_rlo: dd 1940
dbg_rhi: dd 2040
section .text
; log a P_Random call: tic, index, caller (all registers kept)
dbg_prandom:
        push    rax
        push    rcx
        push    rdx
        push    rsi
        push    rdi
        push    r8
        push    r9
        push    r10
        push    r11
        mov     eax, [gametic]
        cmp     eax, [dbg_rlo]
        jl      .x
        cmp     eax, [dbg_rhi]
        jg      .x
        mov     rdi, dbg_s_r
        call    I_Print
        DBGNUM  dbg_s_spc, [gametic]
        DBGNUM  dbg_s_spc, [prndindex]
        mov     rdi, dbg_s_spc
        call    I_Print
        mov     rdi, [rsp+10*8]         ; return address into the caller of P_Random
        call    I_PrintHex
        mov     rdi, s_nl
        call    I_Print
.x:     pop     r11
        pop     r10
        pop     r9
        pop     r8
        pop     rdi
        pop     rsi
        pop     rdx
        pop     rcx
        pop     rax
        ret
section .data
dbg_s_pw: db ' pw/cheat/armor: ',0
section .text
