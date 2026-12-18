; =====================================================================
; play_user.asm -- p_user.c and p_tick.c (module p1_)
; =====================================================================


section .bss
alignb 4
onground:       resd 1
leveltime:      resd 1
thinkercap:     resb thinker_size

section .text

; ---------------------------------------------------------------------
; P_Thrust(player, angle, move)
P_Thrust:
        mov     ecx, [rdi+player.mo]
        shr     esi, ANGLETOFINESHIFT
        mov     r8d, edx
        mov     eax, r8d
        imul    dword [finecosine+rsi*4]
        shrd    eax, edx, 16
        add     [rcx+mobj.momx], eax
        mov     eax, r8d
        imul    dword [finesine+rsi*4]
        shrd    eax, edx, 16
        add     [rcx+mobj.momy], eax
        ret

; P_CalcHeight(player)
P_CalcHeight:
        mov     ecx, [rdi+player.mo]
        mov     eax, [rcx+mobj.momx]
        imul    eax
        shrd    eax, edx, 16
        mov     r8d, eax
        mov     eax, [rcx+mobj.momy]
        imul    eax
        shrd    eax, edx, 16
        add     eax, r8d
        sar     eax, 2
        cmp     eax, P1_MAXBOB
        jle     .a
        mov     eax, P1_MAXBOB
.a:     mov     [rdi+player.bob], eax
        test    dword [rdi+player.cheats], CF_NOMOMENTUM
        jnz     .air
        cmp     dword [onground], 0
        jne     .ground
.air:   mov     eax, [rcx+mobj.z]
        add     eax, [rdi+player.viewheight]
        mov     [rdi+player.viewz], eax
        ret
.ground:
        mov     eax, [leveltime]
        imul    eax, eax, FINEANGLES/20
        and     eax, FINEMASK
        mov     r9d, eax
        mov     eax, [rdi+player.bob]
        cdq
        sub     eax, edx
        sar     eax, 1
        imul    dword [finesine+r9*4]
        shrd    eax, edx, 16
        mov     r8d, eax                ; bob
        cmp     dword [rdi+player.playerstate], PST_LIVE
        jne     .v
        mov     eax, [rdi+player.viewheight]
        add     eax, [rdi+player.deltaviewheight]
        mov     [rdi+player.viewheight], eax
        cmp     eax, VIEWHEIGHT
        jle     .b
        mov     dword [rdi+player.viewheight], VIEWHEIGHT
        mov     dword [rdi+player.deltaviewheight], 0
.b:     cmp     dword [rdi+player.viewheight], VIEWHEIGHT/2
        jge     .c
        mov     dword [rdi+player.viewheight], VIEWHEIGHT/2
        cmp     dword [rdi+player.deltaviewheight], 0
        jg      .c
        mov     dword [rdi+player.deltaviewheight], 1
.c:     mov     eax, [rdi+player.deltaviewheight]
        test    eax, eax
        jz      .v
        add     eax, FRACUNIT/4
        jnz     .e
        mov     eax, 1
.e:     mov     [rdi+player.deltaviewheight], eax
.v:     mov     eax, [rcx+mobj.z]
        add     eax, [rdi+player.viewheight]
        add     eax, r8d
        mov     edx, [rcx+mobj.ceilingz]
        sub     edx, 4*FRACUNIT
        cmp     eax, edx
        jle     .f
        mov     eax, edx
.f:     mov     [rdi+player.viewz], eax
        ret

; P_MovePlayer(player)
P_MovePlayer:
        push    rbx
        mov     rbx, rdi
        mov     ecx, [rbx+player.mo]
        movsx   eax, word [rbx+player.cmd+ticcmd.angleturn]
        shl     eax, 16
        add     [rcx+mobj.angle], eax
        xor     edx, edx
        mov     eax, [rcx+mobj.z]
        cmp     eax, [rcx+mobj.floorz]
        setle   dl
        mov     [onground], edx
        movsx   eax, byte [rbx+player.cmd+ticcmd.forwardmove]
        test    eax, eax
        jz      .s
        test    edx, edx
        jz      .s
        mov     rdi, rbx
        mov     esi, [rcx+mobj.angle]
        mov     edx, eax
        shl     edx, 11
        call    P_Thrust
.s:     movsx   eax, byte [rbx+player.cmd+ticcmd.sidemove]
        test    eax, eax
        jz      .st
        cmp     dword [onground], 0
        je      .st
        mov     ecx, [rbx+player.mo]
        mov     rdi, rbx
        mov     esi, [rcx+mobj.angle]
        sub     esi, ANG90
        mov     edx, eax
        shl     edx, 11
        call    P_Thrust
.st:    cmp     byte [rbx+player.cmd+ticcmd.forwardmove], 0
        jne     .run
        cmp     byte [rbx+player.cmd+ticcmd.sidemove], 0
        je      .ret
.run:   mov     ecx, [rbx+player.mo]
        cmp     dword [rcx+mobj.state], states + P1_S_PLAY*state_t_size
        jne     .ret
        mov     rdi, rcx
        mov     esi, P1_S_PLAY_RUN1
        call    P_SetMobjState
.ret:   pop     rbx
        ret

; P_DeathThink(player)
P_DeathThink:
        push    rbx
        mov     rbx, rdi
        call    P_MovePsprites
        mov     eax, [rbx+player.viewheight]
        cmp     eax, 6*FRACUNIT
        jle     .a
        sub     eax, FRACUNIT
        mov     [rbx+player.viewheight], eax
.a:     cmp     dword [rbx+player.viewheight], 6*FRACUNIT
        jge     .b
        mov     dword [rbx+player.viewheight], 6*FRACUNIT
.b:     mov     dword [rbx+player.deltaviewheight], 0
        mov     ecx, [rbx+player.mo]
        xor     edx, edx
        mov     eax, [rcx+mobj.z]
        cmp     eax, [rcx+mobj.floorz]
        setle   dl
        mov     [onground], edx
        mov     rdi, rbx
        call    P_CalcHeight
        mov     eax, [rbx+player.attacker]
        test    eax, eax
        jz      .noatt
        mov     ecx, [rbx+player.mo]
        cmp     eax, ecx
        je      .noatt
        mov     edi, [rcx+mobj.x]
        mov     esi, [rcx+mobj.y]
        mov     edx, [rax+mobj.x]
        mov     ecx, [rax+mobj.y]
        call    R_PointToAngle2
        mov     ecx, [rbx+player.mo]
        mov     edx, eax
        sub     edx, [rcx+mobj.angle]
        cmp     edx, P1_ANG5
        jb      .face
        cmp     edx, -P1_ANG5
        ja      .face
        cmp     edx, ANG180
        jae     .cw
        add     dword [rcx+mobj.angle], P1_ANG5
        jmp     .use
.cw:    sub     dword [rcx+mobj.angle], P1_ANG5
        jmp     .use
.face:  mov     [rcx+mobj.angle], eax
.noatt: cmp     dword [rbx+player.damagecount], 0
        je      .use
        dec     dword [rbx+player.damagecount]
.use:   test    byte [rbx+player.cmd+ticcmd.buttons], BT_USE
        jz      .ret
        mov     dword [rbx+player.playerstate], PST_REBORN
.ret:   pop     rbx
        ret

; P_PlayerThink(player)
P_PlayerThink:
        push    rbx
        mov     rbx, rdi
        mov     ecx, [rbx+player.mo]
        test    dword [rbx+player.cheats], CF_NOCLIP
        jz      .nc
        or      dword [rcx+mobj.flags], MF_NOCLIP
        jmp     .ja
.nc:    and     dword [rcx+mobj.flags], ~MF_NOCLIP
.ja:    test    dword [rcx+mobj.flags], MF_JUSTATTACKED
        jz      .d
        mov     word [rbx+player.cmd+ticcmd.angleturn], 0
        mov     byte [rbx+player.cmd+ticcmd.forwardmove], 0xc800/512
        mov     byte [rbx+player.cmd+ticcmd.sidemove], 0
        and     dword [rcx+mobj.flags], ~MF_JUSTATTACKED
.d:     cmp     dword [rbx+player.playerstate], PST_DEAD
        jne     .alive
        mov     rdi, rbx
        call    P_DeathThink
        jmp     .ret
.alive: mov     ecx, [rbx+player.mo]
        cmp     dword [rcx+mobj.reactiontime], 0
        je      .mv
        dec     dword [rcx+mobj.reactiontime]
        jmp     .ch
.mv:    mov     rdi, rbx
        call    P_MovePlayer
.ch:    mov     rdi, rbx
        call    P_CalcHeight
        mov     ecx, [rbx+player.mo]
        mov     ecx, [rcx+mobj.subsector]
        mov     ecx, [rcx+subsector.sector]
        cmp     dword [rcx+sector.special], 0
        je      .sp
        mov     rdi, rbx
        call    P_PlayerInSpecialSector
.sp:    test    byte [rbx+player.cmd+ticcmd.buttons], BT_SPECIAL
        jz      .wc
        mov     byte [rbx+player.cmd+ticcmd.buttons], 0
.wc:    movzx   eax, byte [rbx+player.cmd+ticcmd.buttons]
        test    eax, BT_CHANGE
        jz      .use
        mov     ecx, eax
        and     ecx, BT_WEAPONMASK
        shr     ecx, BT_WEAPONSHIFT
        test    ecx, ecx
        jnz     .w2
        cmp     dword [rbx+player.weaponowned+wp_chainsaw*4], 0
        je      .w2
        cmp     dword [rbx+player.readyweapon], wp_chainsaw
        jne     .saw
        cmp     dword [rbx+player.powers+pw_strength*4], 0
        jne     .w2
.saw:   mov     ecx, wp_chainsaw
.w2:    cmp     dword [gamemode], commercial
        jne     .w3
        cmp     ecx, wp_shotgun
        jne     .w3
        cmp     dword [rbx+player.weaponowned+wp_supershotgun*4], 0
        je      .w3
        cmp     dword [rbx+player.readyweapon], wp_supershotgun
        je      .w3
        mov     ecx, wp_supershotgun
.w3:    cmp     dword [rbx+player.weaponowned+rcx*4], 0
        je      .use
        cmp     ecx, [rbx+player.readyweapon]
        je      .use
        cmp     ecx, wp_plasma
        je      .sw
        cmp     ecx, wp_bfg
        jne     .set
.sw:    cmp     dword [gamemode], shareware
        je      .use
.set:   mov     [rbx+player.pendingweapon], ecx
.use:   test    byte [rbx+player.cmd+ticcmd.buttons], BT_USE
        jz      .nouse
        cmp     dword [rbx+player.usedown], 0
        jne     .mp
        mov     rdi, rbx
        call    P_UseLines
        mov     dword [rbx+player.usedown], 1
        jmp     .mp
.nouse: mov     dword [rbx+player.usedown], 0
.mp:    mov     rdi, rbx
        call    P_MovePsprites
        lea     rcx, [rbx+player.powers]
        cmp     dword [rcx+pw_strength*4], 0
        je      .p1
        inc     dword [rcx+pw_strength*4]
.p1:    cmp     dword [rcx+pw_invulnerability*4], 0
        je      .p2
        dec     dword [rcx+pw_invulnerability*4]
.p2:    cmp     dword [rcx+pw_invisibility*4], 0
        je      .p3
        dec     dword [rcx+pw_invisibility*4]
        jnz     .p3
        mov     eax, [rbx+player.mo]
        and     dword [rax+mobj.flags], ~MF_SHADOW
.p3:    cmp     dword [rcx+pw_infrared*4], 0
        je      .p4
        dec     dword [rcx+pw_infrared*4]
.p4:    cmp     dword [rcx+pw_ironfeet*4], 0
        je      .p5
        dec     dword [rcx+pw_ironfeet*4]
.p5:    cmp     dword [rbx+player.damagecount], 0
        je      .p6
        dec     dword [rbx+player.damagecount]
.p6:    cmp     dword [rbx+player.bonuscount], 0
        je      .p7
        dec     dword [rbx+player.bonuscount]
.p7:    mov     eax, [rcx+pw_invulnerability*4]
        test    eax, eax
        jz      .ir
        cmp     eax, 4*32
        jg      .inv
        test    eax, 8
        jnz     .inv
        mov     dword [rbx+player.fixedcolormap], 0
        jmp     .ret
.inv:   mov     dword [rbx+player.fixedcolormap], P1_INVERSECOLORMAP
        jmp     .ret
.ir:    mov     eax, [rcx+pw_infrared*4]
        test    eax, eax
        jz      .none
        cmp     eax, 4*32
        jg      .lit
        test    eax, 8
        jnz     .lit
.none:  mov     dword [rbx+player.fixedcolormap], 0
        jmp     .ret
.lit:   mov     dword [rbx+player.fixedcolormap], 1
.ret:   pop     rbx
        ret

; ---------------------------------------------------------------------
; p_tick.c
P_InitThinkers:
        mov     dword [thinkercap+thinker.prev], thinkercap
        mov     dword [thinkercap+thinker.next], thinkercap
        ret

; P_AddThinker(thinker)
P_AddThinker:
        mov     eax, [thinkercap+thinker.prev]
        mov     [rax+thinker.next], edi
        mov     dword [rdi+thinker.next], thinkercap
        mov     [rdi+thinker.prev], eax
        mov     [thinkercap+thinker.prev], edi
        ret

; P_RemoveThinker(thinker)
P_RemoveThinker:
        mov     dword [rdi+thinker.function], -1
        ret

; P_RunThinkers()
P_RunThinkers:
        push    rbx
        mov     ebx, [thinkercap+thinker.next]
.l:     cmp     ebx, thinkercap
        je      .ret
        mov     eax, [rbx+thinker.function]
        cmp     eax, -1
        jne     .run
        mov     ecx, [rbx+thinker.next]
        mov     edx, [rbx+thinker.prev]
        mov     [rcx+thinker.prev], edx
        mov     [rdx+thinker.next], ecx
        jmp     .nx
.run:   test    eax, eax
        jz      .nx
        mov     rdi, rbx
        call    rax
.nx:    mov     ebx, [rbx+thinker.next]
        jmp     .l
.ret:   pop     rbx
        ret

; P_Ticker()
P_Ticker:
        cmp     dword [paused], 0
        jne     .ret
        cmp     dword [netgame], 0
        jne     .run
        cmp     dword [menuactive], 0
        je      .run
        cmp     dword [demoplayback], 0
        jne     .run
        mov     eax, [consoleplayer]
        imul    eax, eax, player_size
        cmp     dword [players+rax+player.viewz], 1
        je      .run
.ret:   ret
.run:   push    rbx
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        imul    edi, ebx, player_size
        lea     rdi, [players+rdi]
        call    P_PlayerThink
.n:     inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        call    P_RunThinkers
        call    P_UpdateSpecials
        call    P_RespawnSpecials
        inc     dword [leveltime]
        pop     rbx
        ret
