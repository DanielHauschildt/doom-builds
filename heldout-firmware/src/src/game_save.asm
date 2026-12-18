; =====================================================================
; game_save.asm -- g_ module, part 3 (p_saveg.c + g_game.c save/load):
; saved games with the exact layout of chapter 12 §5.
; =====================================================================

%define g_SAVEGAMESIZE 0x2C000
%define g_SAVEBUFSIZE  0x800000
%define g_MAXCEILINGS  30

; the player and object layouts of defs.inc match the file for these
%if player.psprites != 244 || player.message != 216 || player.attacker != 228 || player.didsecret != 276
%error "player layout differs from the saved-game layout"
%endif
%if mobj.x != 12 || mobj.angle != 32 || mobj.radius != 64 || mobj.type != 88 || mobj.state != 100 || mobj.reactiontime != 124 || mobj.player != 132 || mobj.lastlook != 136 || mobj.spawnpoint != 140
%error "mobj layout differs from the saved-game layout"
%endif
%if ceiling_t_size != 48 || vldoor_t_size != 40 || plat_t_size != 56 || lightflash_t_size != 36 || strobe_t_size != 36 || glow_t_size != 28
%error "mover sizes differ"
%endif
%if ceiling_t.sector != 16 || vldoor_t.sector != 16 || floormove_t.sector != 20 || plat_t.sector != 12 || lightflash_t.sector != 12 || strobe_t.sector != 12 || glow_t.sector != 12
%error "mover sector offsets differ"
%endif

section .data
align 4
g_savebuf:      dd 0
g_loadslot:     dd 0
; per mover kind: file size, sector offset, turn routine
g_movertab:     dd 48, 16, T_MoveCeiling
                dd 40, 16, T_VerticalDoor
                dd 42, 20, T_MoveFloor
                dd 56, 12, T_PlatRaise
                dd 36, 12, T_LightFlash
                dd 36, 12, T_StrobeFlash
                dd 28, 12, T_Glow
g_s_verfmt:     db 'version %i',0
g_s_overrun:    db 'Savegame buffer overrun',0
g_s_nosave:     db 'G_DoLoadGame: saved game not found',0
g_s_badsave:    db 'Bad savegame',0
g_s_badtclass:  db 'Unknown tclass in savegame',0

section .bss
g_vbuf:         resb 32

section .text

; save_p lives in rbx inside these routines
%macro g_PADSAVE 0
        mov     eax, ebx
        sub     eax, [g_savebuf]
        neg     eax
        and     eax, 3
        mov     dword [rbx], 0
        add     rbx, rax
%endmacro
%macro g_PADLOAD 0
        mov     eax, ebx
        sub     eax, [g_savebuf]
        neg     eax
        and     eax, 3
        add     rbx, rax
%endmacro

g_getbuf:
        mov     eax, [g_savebuf]
        test    eax, eax
        jnz     .r
        mov     edi, g_SAVEBUFSIZE
        call    Z_Malloc
        mov     [g_savebuf], eax
.r:     ret

; G_SaveGame(edi=slot, rsi=description)
G_SaveGame:
        mov     [savegameslot], edi
        mov     rdi, savedescription
        mov     edx, 32
        call    g_strncpy
        mov     dword [sendsave], 1
        ret

; G_LoadGame(rdi=slot number; a file name "doomsav<n>.dsg" is also accepted)
G_LoadGame:
        cmp     rdi, 256
        jb      .num
.s:     movzx   eax, byte [rdi]
        test    eax, eax
        jz      .zero
        sub     eax, '0'
        cmp     eax, 9
        jbe     .found
        inc     rdi
        jmp     .s
.zero:  xor     eax, eax
.found: mov     edi, eax
.num:   mov     [g_loadslot], edi
        mov     dword [gameaction], ga_loadgame
        ret

; ---------------------------------------------------------------------
; G_DoSaveGame
; ---------------------------------------------------------------------
G_DoSaveGame:
        push    rbx
        push    r12
        call    g_getbuf
        mov     rbx, rax
        mov     r12, rax
        mov     rdi, rbx
        mov     ecx, 40
        xor     eax, eax
        rep     stosb
        xor     ecx, ecx
.d:     mov     al, [savedescription+rcx]
        test    al, al
        jz      .dd
        mov     [rbx+rcx], al
        inc     ecx
        cmp     ecx, 24
        jb      .d
.dd:    call    g_VersionCode
        mov     edx, eax
        lea     rdi, [rbx+24]
        mov     rsi, g_s_verfmt
        call    g_format
        add     rbx, 40
        mov     eax, [gameskill]
        mov     [rbx], al
        mov     eax, [gameepisode]
        mov     [rbx+1], al
        mov     eax, [gamemap]
        mov     [rbx+2], al
        xor     ecx, ecx
.pg:    mov     eax, [playeringame+rcx*4]
        mov     [rbx+3+rcx], al
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .pg
        mov     eax, [leveltime]
        mov     [rbx+9], al
        shr     eax, 8
        mov     [rbx+8], al
        shr     eax, 8
        mov     [rbx+7], al
        add     rbx, 10
        call    g_ArchivePlayers
        call    g_ArchiveWorld
        call    g_ArchiveThinkers
        call    g_ArchiveSpecials
        mov     byte [rbx], 0x1d
        inc     rbx
        sub     rbx, r12
        cmp     rbx, g_SAVEGAMESIZE
        jbe     .ok
        mov     rdi, g_s_overrun
        call    I_Error
.ok:    mov     edi, [savegameslot]
        mov     rsi, r12
        mov     edx, ebx
        call    I_WriteSave
        mov     dword [gameaction], ga_nothing
        mov     byte [savedescription], 0
        mov     edi, [consoleplayer]
        call    g_playerptr
        mov     ecx, [txt_game_saved]
        mov     [rax+player.message], ecx
        call    R_FillBackScreen
        pop     r12
        pop     rbx
        ret

g_ArchivePlayers:
        push    r12
        xor     r12d, r12d
.l:     cmp     dword [playeringame+r12*4], 0
        je      .n
        g_PADSAVE
        mov     edi, r12d
        call    g_playerptr
        mov     rsi, rax
        mov     rdi, rbx
        mov     ecx, 280
        rep     movsb
        xor     eax, eax
        mov     [rbx+player.mo], eax
        mov     [rbx+player.message], eax
        mov     [rbx+player.attacker], eax
        mov     eax, [rbx+player.psprites+pspdef.state]
        call    .st
        mov     [rbx+player.psprites+pspdef.state], eax
        mov     eax, [rbx+player.psprites+pspdef_size+pspdef.state]
        call    .st
        mov     [rbx+player.psprites+pspdef_size+pspdef.state], eax
        add     rbx, 280
.n:     inc     r12d
        cmp     r12d, MAXPLAYERS
        jb      .l
        pop     r12
        ret
.st:    test    eax, eax
        jz      .sr
        sub     eax, states
        shr     eax, 5
.sr:    ret

g_ArchiveWorld:
        push    r12
        push    r13
        push    r14
        mov     r12d, [sectors]
        mov     r13d, [numsectors]
.sl:    test    r13d, r13d
        jle     .lines
        mov     eax, [r12+sector.floorheight]
        sar     eax, FRACBITS
        mov     [rbx], ax
        mov     eax, [r12+sector.ceilingheight]
        sar     eax, FRACBITS
        mov     [rbx+2], ax
        mov     eax, [r12+sector.floorpic]
        mov     [rbx+4], ax
        mov     eax, [r12+sector.ceilingpic]
        mov     [rbx+6], ax
        mov     eax, [r12+sector.lightlevel]
        mov     [rbx+8], ax
        mov     eax, [r12+sector.special]
        mov     [rbx+10], ax
        mov     eax, [r12+sector.tag]
        mov     [rbx+12], ax
        add     rbx, 14
        add     r12, sector_size
        dec     r13d
        jmp     .sl
.lines: mov     r12d, [lines]
        mov     r13d, [numlines]
.ll:    test    r13d, r13d
        jle     .done
        mov     eax, [r12+line.flags]
        mov     [rbx], ax
        mov     eax, [r12+line.special]
        mov     [rbx+2], ax
        mov     eax, [r12+line.tag]
        mov     [rbx+4], ax
        add     rbx, 6
        xor     r14d, r14d
.sd:    mov     eax, [r12+line.sidenum+r14*4]
        cmp     eax, -1
        je      .sn
        imul    eax, eax, side_size
        add     eax, [sides]
        mov     ecx, [rax+side.textureoffset]
        sar     ecx, FRACBITS
        mov     [rbx], cx
        mov     ecx, [rax+side.rowoffset]
        sar     ecx, FRACBITS
        mov     [rbx+2], cx
        mov     ecx, [rax+side.toptexture]
        mov     [rbx+4], cx
        mov     ecx, [rax+side.bottomtexture]
        mov     [rbx+6], cx
        mov     ecx, [rax+side.midtexture]
        mov     [rbx+8], cx
        add     rbx, 10
.sn:    inc     r14d
        cmp     r14d, 2
        jb      .sd
        add     r12, line_size
        dec     r13d
        jmp     .ll
.done:  pop     r14
        pop     r13
        pop     r12
        ret

g_ArchiveThinkers:
        push    r12
        mov     r12d, [thinkercap+thinker.next]
.l:     cmp     r12d, thinkercap
        je      .end
        cmp     dword [r12+thinker.function], P_MobjThinker
        jne     .n
        mov     byte [rbx], 1
        inc     rbx
        g_PADSAVE
        mov     rsi, r12
        mov     rdi, rbx
        mov     ecx, 140
        rep     movsb
        xor     eax, eax
        mov     [rbx], eax
        mov     [rbx+4], eax
        mov     [rbx+8], eax
        mov     [rbx+24], eax
        mov     [rbx+28], eax
        mov     [rbx+44], eax
        mov     [rbx+48], eax
        mov     [rbx+52], eax
        mov     [rbx+56], eax
        mov     [rbx+60], eax
        mov     [rbx+84], eax
        mov     [rbx+92], eax
        mov     [rbx+120], eax
        mov     [rbx+150], eax
        mov     eax, [r12+mobj.state]
        test    eax, eax
        jz      .st
        sub     eax, states
        shr     eax, 5
.st:    mov     [rbx+100], eax
        mov     eax, [r12+mobj.player]
        test    eax, eax
        jz      .pl
        sub     eax, players
        xor     edx, edx
        mov     ecx, player_size
        div     ecx
        inc     eax
.pl:    mov     [rbx+132], eax
        xor     ecx, ecx
.sp:    mov     eax, [r12+mobj.spawnpoint+rcx*4]
        mov     [rbx+140+rcx*2], ax
        inc     ecx
        cmp     ecx, 5
        jb      .sp
        add     rbx, 154
.n:     mov     r12d, [r12+thinker.next]
        jmp     .l
.end:   mov     byte [rbx], 0
        inc     rbx
        pop     r12
        ret

g_ArchiveSpecials:
        push    r12
        push    r13
        push    r14
        mov     r12d, [thinkercap+thinker.next]
.l:     cmp     r12d, thinkercap
        je      .end
        mov     eax, [r12+thinker.function]
        test    eax, eax
        jnz     .typed
        ; a paused ceiling is still stored; paused lifts are not
        xor     ecx, ecx
.ac:    cmp     [activeceilings+rcx*4], r12d
        je      .ceil
        inc     ecx
        cmp     ecx, g_MAXCEILINGS
        jb      .ac
        jmp     .n
.ceil:  xor     r13d, r13d
        jmp     .write
.typed: xor     r13d, r13d
.tl:    imul    ecx, r13d, 12
        cmp     eax, [g_movertab+rcx+8]
        je      .write
        inc     r13d
        cmp     r13d, 7
        jb      .tl
        jmp     .n
.write: imul    r14d, r13d, 12
        add     r14, g_movertab
        mov     [rbx], r13b
        inc     rbx
        g_PADSAVE
        xor     eax, eax
        mov     [rbx], eax
        mov     [rbx+4], eax
        cmp     dword [r12+thinker.function], 0
        setne   al
        mov     [rbx+8], eax
        cmp     r13d, 2
        jne     .gen
        ; floor: texture has 2 bytes
        mov     eax, [r12+12]
        mov     [rbx+12], eax
        mov     eax, [r12+16]
        mov     [rbx+16], eax
        mov     eax, [r12+20]
        mov     [rbx+20], eax
        mov     eax, [r12+24]
        mov     [rbx+24], eax
        mov     eax, [r12+28]
        mov     [rbx+28], eax
        mov     eax, [r12+floormove_t.texture]
        mov     [rbx+32], ax
        mov     eax, [r12+floormove_t.floordestheight]
        mov     [rbx+34], eax
        mov     eax, [r12+floormove_t.speed]
        mov     [rbx+38], eax
        jmp     .sec
.gen:   lea     rsi, [r12+12]
        lea     rdi, [rbx+12]
        mov     ecx, [r14]
        sub     ecx, 12
        rep     movsb
.sec:   mov     ecx, [r14+4]
        mov     eax, [rbx+rcx]
        test    eax, eax
        jz      .s0
        mov     eax, [rax+sector.index]
.s0:    mov     [rbx+rcx], eax
        mov     eax, [r14]
        add     rbx, rax
.n:     mov     r12d, [r12+thinker.next]
        jmp     .l
.end:   mov     byte [rbx], 7
        inc     rbx
        pop     r14
        pop     r13
        pop     r12
        ret

; ---------------------------------------------------------------------
; G_DoLoadGame  (12 §6)
; ---------------------------------------------------------------------
G_DoLoadGame:
        push    rbx
        push    r12
        mov     dword [gameaction], ga_nothing
        call    g_getbuf
        mov     r12, rax
        mov     edi, [g_loadslot]
        mov     rsi, r12
        mov     edx, g_SAVEBUFSIZE
        call    I_ReadSave
        test    eax, eax
        jns     .have
        mov     rdi, g_s_nosave
        call    I_Error
.have:  mov     byte [r12+rax], 0           ; guard
        call    g_VersionCode
        mov     edx, eax
        mov     rdi, g_vbuf
        mov     rsi, g_s_verfmt
        call    g_format
        lea     rdi, [r12+24]
        mov     rsi, g_vbuf
        call    g_strcmp
        test    eax, eax
        jnz     .ret
        movzx   eax, byte [r12+40]
        mov     [gameskill], eax
        movzx   eax, byte [r12+41]
        mov     [gameepisode], eax
        movzx   eax, byte [r12+42]
        mov     [gamemap], eax
        xor     ecx, ecx
.pg:    movzx   eax, byte [r12+43+rcx]
        mov     [playeringame+rcx*4], eax
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jb      .pg
        mov     edi, [gameskill]
        mov     esi, [gameepisode]
        mov     edx, [gamemap]
        call    G_InitNew
        movzx   eax, byte [r12+47]
        shl     eax, 8
        mov     al, [r12+48]
        shl     eax, 8
        mov     al, [r12+49]
        mov     [leveltime], eax
        lea     rbx, [r12+50]
        call    g_UnArchivePlayers
        call    g_UnArchiveWorld
        call    g_UnArchiveThinkers
        call    g_UnArchiveSpecials
        cmp     byte [rbx], 0x1d
        je      .ok
        mov     rdi, g_s_badsave
        call    I_Error
.ok:    cmp     dword [setsizeneeded], 0
        je      .nss
        call    R_ExecuteSetViewSize
.nss:   call    R_FillBackScreen
.ret:   pop     r12
        pop     rbx
        ret

g_UnArchivePlayers:
        push    r12
        push    r13
        xor     r12d, r12d
.l:     cmp     dword [playeringame+r12*4], 0
        je      .n
        g_PADLOAD
        mov     edi, r12d
        call    g_playerptr
        mov     r13, rax
        mov     rdi, rax
        mov     rsi, rbx
        mov     ecx, 280
        rep     movsb
        xor     eax, eax
        mov     [r13+player.mo], eax
        mov     [r13+player.message], eax
        mov     [r13+player.attacker], eax
        lea     rdx, [r13+player.psprites+pspdef.state]
        call    .st
        lea     rdx, [r13+player.psprites+pspdef_size+pspdef.state]
        call    .st
        add     rbx, 280
.n:     inc     r12d
        cmp     r12d, MAXPLAYERS
        jb      .l
        pop     r13
        pop     r12
        ret
.st:    mov     eax, [rdx]
        test    eax, eax
        jz      .sr
        shl     eax, 5
        add     eax, states
        mov     [rdx], eax
.sr:    ret

g_UnArchiveWorld:
        push    r12
        push    r13
        push    r14
        mov     r12d, [sectors]
        mov     r13d, [numsectors]
.sl:    test    r13d, r13d
        jle     .lines
        movsx   eax, word [rbx]
        shl     eax, FRACBITS
        mov     [r12+sector.floorheight], eax
        movsx   eax, word [rbx+2]
        shl     eax, FRACBITS
        mov     [r12+sector.ceilingheight], eax
        movsx   eax, word [rbx+4]
        mov     [r12+sector.floorpic], eax
        movsx   eax, word [rbx+6]
        mov     [r12+sector.ceilingpic], eax
        movsx   eax, word [rbx+8]
        mov     [r12+sector.lightlevel], eax
        movsx   eax, word [rbx+10]
        mov     [r12+sector.special], eax
        movsx   eax, word [rbx+12]
        mov     [r12+sector.tag], eax
        xor     eax, eax
        mov     [r12+sector.specialdata], eax
        mov     [r12+sector.soundtarget], eax
        add     rbx, 14
        add     r12, sector_size
        dec     r13d
        jmp     .sl
.lines: mov     r12d, [lines]
        mov     r13d, [numlines]
.ll:    test    r13d, r13d
        jle     .done
        movsx   eax, word [rbx]
        mov     [r12+line.flags], eax
        movsx   eax, word [rbx+2]
        mov     [r12+line.special], eax
        movsx   eax, word [rbx+4]
        mov     [r12+line.tag], eax
        add     rbx, 6
        xor     r14d, r14d
.sd:    mov     eax, [r12+line.sidenum+r14*4]
        cmp     eax, -1
        je      .sn
        imul    eax, eax, side_size
        add     eax, [sides]
        movsx   ecx, word [rbx]
        shl     ecx, FRACBITS
        mov     [rax+side.textureoffset], ecx
        movsx   ecx, word [rbx+2]
        shl     ecx, FRACBITS
        mov     [rax+side.rowoffset], ecx
        movsx   ecx, word [rbx+4]
        mov     [rax+side.toptexture], ecx
        movsx   ecx, word [rbx+6]
        mov     [rax+side.bottomtexture], ecx
        movsx   ecx, word [rbx+8]
        mov     [rax+side.midtexture], ecx
        add     rbx, 10
.sn:    inc     r14d
        cmp     r14d, 2
        jb      .sd
        add     r12, line_size
        dec     r13d
        jmp     .ll
.done:  pop     r14
        pop     r13
        pop     r12
        ret

g_UnArchiveThinkers:
        push    r12
        push    r13
        ; remove all objects of the fresh level (an ordinary removal)
        mov     r12d, [thinkercap+thinker.next]
.rl:    cmp     r12d, thinkercap
        je      .init
        mov     r13d, [r12+thinker.next]
        cmp     dword [r12+thinker.function], P_MobjThinker
        jne     .rn
        mov     rdi, r12
        call    P_RemoveMobj
.rn:    mov     r12d, r13d
        jmp     .rl
.init:  call    P_InitThinkers
.l:     movzx   eax, byte [rbx]
        inc     rbx
        test    eax, eax
        jz      .done
        cmp     eax, 1
        je      .mo
        mov     rdi, g_s_badtclass
        call    I_Error
.mo:    g_PADLOAD
        mov     edi, mobj_size
        call    Z_MallocLevel
        mov     r12, rax
        mov     rdi, rax
        mov     rsi, rbx
        mov     ecx, 140
        rep     movsb
        xor     eax, eax
        mov     [r12], eax
        mov     [r12+4], eax
        mov     [r12+8], eax
        mov     [r12+mobj.snext], eax
        mov     [r12+mobj.sprev], eax
        mov     [r12+mobj.bnext], eax
        mov     [r12+mobj.bprev], eax
        mov     [r12+mobj.subsector], eax
        mov     [r12+mobj.validcount], eax
        mov     [r12+mobj.target], eax
        mov     [r12+mobj.player], eax
        mov     [r12+mobj.tracer], eax
        mov     eax, [rbx+100]
        shl     eax, 5
        add     eax, states
        mov     [r12+mobj.state], eax
        xor     ecx, ecx
.sp:    movsx   eax, word [rbx+140+rcx*2]
        mov     [r12+mobj.spawnpoint+rcx*4], eax
        inc     ecx
        cmp     ecx, 5
        jb      .sp
        mov     eax, [rbx+132]
        test    eax, eax
        jz      .np
        lea     edi, [rax-1]
        call    g_playerptr
        mov     [r12+mobj.player], eax
        mov     [rax+player.mo], r12d
.np:    mov     rdi, r12
        call    P_SetThingPosition
        mov     eax, [r12+mobj.type]
        imul    eax, eax, mobjinfo_t_size
        add     eax, mobjinfo
        mov     [r12+mobj.info], eax
        mov     eax, [r12+mobj.subsector]
        mov     eax, [rax+subsector.sector]
        mov     ecx, [rax+sector.floorheight]
        mov     [r12+mobj.floorz], ecx
        mov     ecx, [rax+sector.ceilingheight]
        mov     [r12+mobj.ceilingz], ecx
        mov     dword [r12+thinker.function], P_MobjThinker
        mov     rdi, r12
        call    P_AddThinker
        add     rbx, 154
        jmp     .l
.done:  pop     r13
        pop     r12
        ret

g_UnArchiveSpecials:
        push    r12
        push    r13
        push    r14
.l:     movzx   eax, byte [rbx]
        inc     rbx
        cmp     eax, 7
        je      .done
        jb      .ok
        mov     rdi, g_s_badtclass
        call    I_Error
.ok:    mov     r13d, eax
        imul    r14d, eax, 12
        add     r14, g_movertab
        g_PADLOAD
        mov     edi, MAXTHINKERSIZE
        call    Z_MallocLevel
        mov     r12, rax
        cmp     r13d, 2
        jne     .gen
        mov     eax, [rbx+12]
        mov     [r12+12], eax
        mov     eax, [rbx+16]
        mov     [r12+16], eax
        mov     eax, [rbx+20]
        mov     [r12+20], eax
        mov     eax, [rbx+24]
        mov     [r12+24], eax
        mov     eax, [rbx+28]
        mov     [r12+28], eax
        movsx   eax, word [rbx+32]
        mov     [r12+floormove_t.texture], eax
        mov     eax, [rbx+34]
        mov     [r12+floormove_t.floordestheight], eax
        mov     eax, [rbx+38]
        mov     [r12+floormove_t.speed], eax
        jmp     .sec
.gen:   lea     rsi, [rbx+12]
        lea     rdi, [r12+12]
        mov     ecx, [r14]
        sub     ecx, 12
        rep     movsb
.sec:   mov     ecx, [r14+4]
        mov     eax, [r12+rcx]
        imul    eax, eax, sector_size
        add     eax, [sectors]
        mov     [r12+rcx], eax
        ; movers 0..3 are attached to their sector
        cmp     r13d, 3
        ja      .nsd
        mov     [rax+sector.specialdata], r12d
.nsd:   mov     eax, [r14+8]
        cmp     r13d, 0
        je      .pausable
        cmp     r13d, 3
        jne     .fn
.pausable:
        cmp     dword [rbx+8], 0
        jne     .fn
        xor     eax, eax
.fn:    mov     [r12+thinker.function], eax
        mov     rdi, r12
        call    P_AddThinker
        mov     rdi, r12
        cmp     r13d, 0
        jne     .npl
        call    P_AddActiveCeiling
        jmp     .nx
.npl:   cmp     r13d, 3
        jne     .nx
        call    P_AddActivePlat
.nx:    mov     eax, [r14]
        add     rbx, rax
        jmp     .l
.done:  pop     r14
        pop     r13
        pop     r12
        ret
