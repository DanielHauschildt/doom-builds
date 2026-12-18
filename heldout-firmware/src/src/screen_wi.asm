; =====================================================================
; screen_wi.asm -- intermission (linuxdoom wi_stuff.c), module u2_
; Spec: chapter 10 §5.
; =====================================================================

%ifndef U2_HALF_DEFINED
%define U2_HALF_DEFINED
; C division by 2 (toward zero) of a 32-bit register
%macro U2_HALF 1
        bt      %1, 31
        adc     %1, 0
        sar     %1, 1
%endmacro
%endif

%define U2_SFX_PISTOL 1
%define U2_SFX_SGCOCK 3
%define U2_SFX_SLOP   31
%define U2_SFX_PLDETH 57
%define U2_SFX_BAREXP 82
%define U2_MUS_INTER  28
%define U2_MUS_DM2INT 67

%define U2_WI_STATCOUNT   0
%define U2_WI_SHOWNEXTLOC 1
%define U2_WI_NOSTATE     2

%define U2_ANIM_ALWAYS 0
%define U2_ANIM_LEVEL  2

struc u2_anim
  .type:    resd 1
  .period:  resd 1
  .nanims:  resd 1
  .x:       resd 1
  .y:       resd 1
  .data1:   resd 1
  .p:       resd 3
  .nexttic: resd 1
  .ctr:     resd 1
endstruc

%macro U2_ANIM 6
  dd %1, %2, %3, %4, %5, %6, 0, 0, 0, 0, -1
%endmacro

section .data
align 4
u2_wi_anims0:
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 224, 104, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 184, 160, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 112, 136, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 72, 112, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 88, 96, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 64, 48, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 192, 40, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 136, 16, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 80, 16, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 64, 24, 0
u2_wi_anims1:
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 1
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 2
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 3
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 4
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 5
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 6
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 7
  U2_ANIM U2_ANIM_LEVEL, 11, 3, 192, 144, 8
  U2_ANIM U2_ANIM_LEVEL, 11, 1, 128, 136, 8
u2_wi_anims2:
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 104, 168, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 40, 136, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 160, 96, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 104, 80, 0
  U2_ANIM U2_ANIM_ALWAYS, 11, 3, 120, 32, 0
  U2_ANIM U2_ANIM_ALWAYS, 8, 3, 40, 0, 0
u2_wi_animtab: dd u2_wi_anims0, u2_wi_anims1, u2_wi_anims2
u2_wi_numanims: dd 10, 9, 6

u2_wi_lnodes:
  dd 185,164, 148,143, 69,122, 209,102, 116,89, 166,55, 71,56, 135,29, 71,24
  dd 254,25, 97,50, 188,64, 128,78, 214,92, 133,130, 208,136, 148,140, 235,158
  dd 156,168, 48,154, 174,95, 265,75, 130,48, 279,23, 198,48, 140,25, 281,136

u2_wi_state:         dd U2_WI_STATCOUNT
u2_wi_snl_pointeron: dd 0
u2_wi_dofrags:       dd 0

u2_s_interpic: db 'INTERPIC', 0
u2_s_wimap:   db 'WIMAP', 0
u2_s_wia:     db 'WIA', 0
u2_s_wilv:    db 'WILV', 0
u2_s_cwilv:   db 'CWILV', 0
u2_s_wiurh:   db 'WIURH', 0
u2_s_winum:   db 'WINUM', 0
u2_s_stpb:    db 'STPB', 0
u2_s_wisplat: db 'WISPLAT', 0
u2_s_wiminus: db 'WIMINUS', 0
u2_s_wiobj:   db 'WIOBJ', 0
u2_s_wiosti:  db 'WIOSTI', 0
u2_s_lerr:    db 'WI_drawLF: Unknown map number', 0

; (name, destination) pairs loaded at each WI_Start
u2_wi_loadlist:
  dd u2_s_wipcnt, u2_wi_percent
  dd u2_s_wif, u2_wi_finished
  dd u2_s_wienter, u2_wi_entering
  dd u2_s_wiostk, u2_wi_kills
  dd u2_s_wiosts, u2_wi_secret
  dd u2_s_wiscrt2, u2_wi_sp_secret
  dd u2_s_wifrgs, u2_wi_frags
  dd u2_s_wicolon, u2_wi_colon
  dd u2_s_witime, u2_wi_timepatch
  dd u2_s_wisucks, u2_wi_sucks
  dd u2_s_wipar, u2_wi_par
  dd u2_s_wikilrs, u2_wi_killers
  dd u2_s_wivctms, u2_wi_victims
  dd u2_s_wimstt, u2_wi_total
  dd u2_s_stfst01, u2_wi_star
  dd u2_s_stfdead0, u2_wi_bstar
  dd 0, 0
u2_s_wipcnt:   db 'WIPCNT', 0
u2_s_wif:      db 'WIF', 0
u2_s_wienter:  db 'WIENTER', 0
u2_s_wiostk:   db 'WIOSTK', 0
u2_s_wiosts:   db 'WIOSTS', 0
u2_s_wiscrt2:  db 'WISCRT2', 0
u2_s_wifrgs:   db 'WIFRGS', 0
u2_s_wicolon:  db 'WICOLON', 0
u2_s_witime:   db 'WITIME', 0
u2_s_wisucks:  db 'WISUCKS', 0
u2_s_wipar:    db 'WIPAR', 0
u2_s_wikilrs:  db 'WIKILRS', 0
u2_s_wivctms:  db 'WIVCTMS', 0
u2_s_wimstt:   db 'WIMSTT', 0
u2_s_stfst01:  db 'STFST01', 0
u2_s_stfdead0: db 'STFDEAD0', 0

section .bss
alignb 4
u2_wi_wbs:     resd 1
u2_wi_plrs:    resd 1
u2_wi_me:      resd 1
u2_wi_accel:   resd 1
u2_wi_bcnt:    resd 1
u2_wi_cnt:     resd 1
u2_wi_sp_state: resd 1
u2_wi_ng_state: resd 1
u2_wi_dm_state: resd 1
u2_wi_cnt_pause: resd 1
u2_wi_cnt_kills: resd 4
u2_wi_cnt_items: resd 4
u2_wi_cnt_secret: resd 4
u2_wi_cnt_frags: resd 4
u2_wi_cnt_time: resd 1
u2_wi_cnt_par:  resd 1
u2_wi_dm_frags: resd 16
u2_wi_dm_totals: resd 4
u2_wi_fw:      resd 1
u2_wi_bg:      resd 1
u2_wi_num:     resd 10
u2_wi_minus:   resd 1
u2_wi_percent: resd 1
u2_wi_finished: resd 1
u2_wi_entering: resd 1
u2_wi_kills:   resd 1
u2_wi_secret:  resd 1
u2_wi_sp_secret: resd 1
u2_wi_items:   resd 1
u2_wi_frags:   resd 1
u2_wi_colon:   resd 1
u2_wi_timepatch: resd 1
u2_wi_sucks:   resd 1
u2_wi_par:     resd 1
u2_wi_killers: resd 1
u2_wi_victims: resd 1
u2_wi_total:   resd 1
u2_wi_star:    resd 1
u2_wi_bstar:   resd 1
u2_wi_p:       resd 4
u2_wi_yah:     resd 2
u2_wi_splat:   resd 1

section .text

; ---------------------------------------------------------------------
; small helpers
; ---------------------------------------------------------------------
; u2_wi_pct(edi=value, esi=max) -> eax = value*100/max (C division)
u2_wi_pct:
        imul    eax, edi, 100
        cdq
        idiv    esi
        ret

; u2_wi_div35(edi) -> eax = edi / 35 (C division)
u2_wi_div35:
        mov     eax, edi
        cdq
        mov     ecx, TICRATE
        idiv    ecx
        ret

; u2_wi_center(rdi=patch) -> eax = (320 - width) / 2 (C division)
u2_wi_center:
        movsx   ecx, word [rdi+patch_t.width]
        mov     eax, SCREENWIDTH
        sub     eax, ecx
        U2_HALF eax
        ret

; u2_wi_draw(edi=x, esi=y, rcx=patch) on screen 0
u2_wi_draw:
        xor     edx, edx
        jmp     V_DrawPatch

u2_wi_sound:                    ; edi = sfx
        mov     esi, edi
        xor     edi, edi
        jmp     S_StartSound

u2_wi_pistol:
        test    dword [u2_wi_bcnt], 3
        jnz     .r
        mov     edi, U2_SFX_PISTOL
        jmp     u2_wi_sound
.r:     ret

; u2_wi_lname(edi=map index) -> rax patch of the level name
u2_wi_lname:
        cmp     dword [gamemode], commercial
        jne     .d1
        mov     esi, edi
        mov     edi, u2_s_cwilv
        mov     edx, 2
        jmp     u2_cachenum
.d1:    mov     eax, [u2_wi_wbs]
        mov     esi, [rax+wbstart.epsd]
        imul    esi, esi, 10
        add     esi, edi
        mov     edi, u2_s_wilv
        mov     edx, 2
        jmp     u2_cachenum

; u2_wi_fragsum(edi=player) -> eax
u2_wi_fragsum:
        mov     esi, [u2_wi_plrs]
        imul    ecx, edi, wbplayer_size
        add     esi, ecx
        xor     eax, eax
        xor     ecx, ecx
.l:     cmp     dword [playeringame+rcx*4], 0
        je      .n
        cmp     ecx, edi
        je      .n
        add     eax, [rsi+wbplayer.frags+rcx*4]
.n:     inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .l
        sub     eax, [rsi+wbplayer.frags+rdi*4]
        ret

; ---------------------------------------------------------------------
; numbers
; ---------------------------------------------------------------------
; WI_drawNum(edi=x, esi=y, edx=n, ecx=digits) -> eax = new x
WI_drawNum:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        mov     r15d, ecx
        mov     eax, [u2_wi_num]
        movsx   eax, word [rax+patch_t.width]
        mov     [u2_wi_fw], eax
        test    r15d, r15d
        jns     .dg
        mov     r15d, 1
        test    r14d, r14d
        jz      .dg
        xor     r15d, r15d
        mov     eax, r14d
        mov     ecx, 10
.cnt:   test    eax, eax
        jz      .dg
        cdq
        idiv    ecx
        inc     r15d
        jmp     .cnt
.dg:    xor     ebx, ebx
        test    r14d, r14d
        jns     .pos
        mov     ebx, 1
        neg     r14d
.pos:   cmp     r14d, 1994
        je      .ret
.l:     test    r15d, r15d
        jz      .neg
        dec     r15d
        sub     r12d, [u2_wi_fw]
        mov     eax, r14d
        xor     edx, edx
        mov     ecx, 10
        div     ecx
        mov     r14d, eax
        mov     ecx, [u2_wi_num+rdx*4]
        mov     edi, r12d
        mov     esi, r13d
        call    u2_wi_draw
        jmp     .l
.neg:   test    ebx, ebx
        jz      .ret
        mov     ecx, [u2_wi_minus]
        test    ecx, ecx
        jz      .ret
        sub     r12d, 8
        mov     edi, r12d
        mov     esi, r13d
        call    u2_wi_draw
.ret:   mov     eax, r12d
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; WI_drawPercent(edi=x, esi=y, edx=p)
WI_drawPercent:
        test    edx, edx
        js      .r
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, esi
        mov     r13d, edx
        mov     ecx, [u2_wi_percent]
        call    u2_wi_draw
        mov     edi, ebx
        mov     esi, r12d
        mov     edx, r13d
        mov     ecx, -1
        call    WI_drawNum
        pop     r13
        pop     r12
        pop     rbx
.r:     ret

; WI_drawTime(edi=x, esi=y, edx=t)
WI_drawTime:
        test    edx, edx
        js      .r0
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi
        mov     r13d, esi
        mov     r14d, edx
        cmp     r14d, 61*59
        jg      .sucks
        mov     r15d, 1
.l:     mov     eax, r14d
        xor     edx, edx
        div     r15d
        xor     edx, edx
        mov     ecx, 60
        div     ecx                 ; edx = (t/div) % 60
        mov     edi, r12d
        mov     esi, r13d
        mov     ecx, 2
        call    WI_drawNum
        mov     ecx, [u2_wi_colon]
        movsx   ecx, word [rcx+patch_t.width]
        sub     eax, ecx
        mov     r12d, eax
        imul    r15d, r15d, 60
        cmp     r15d, 60
        je      .col
        mov     eax, r14d
        xor     edx, edx
        div     r15d
        test    eax, eax
        jz      .nc
.col:   mov     edi, r12d
        mov     esi, r13d
        mov     ecx, [u2_wi_colon]
        call    u2_wi_draw
.nc:    mov     eax, r14d
        xor     edx, edx
        div     r15d
        test    eax, eax
        jnz     .l
        jmp     .r
.sucks: mov     ecx, [u2_wi_sucks]
        movsx   eax, word [rcx+patch_t.width]
        mov     edi, r12d
        sub     edi, eax
        mov     esi, r13d
        call    u2_wi_draw
.r:     pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
.r0:    ret

; ---------------------------------------------------------------------
; background, animations, titles
; ---------------------------------------------------------------------
u2_wi_slambackground:
        xor     edi, edi
        xor     esi, esi
        mov     ecx, [u2_wi_bg]
        jmp     u2_wi_draw

; -> rbx = anim array, r12d = count; ZF set (eax=0) when no animations
u2_wi_animsetup:
        xor     eax, eax
        cmp     dword [gamemode], commercial
        je      .no
        mov     ecx, [u2_wi_wbs]
        mov     ecx, [rcx+wbstart.epsd]
        cmp     ecx, 2
        ja      .no
        mov     ebx, [u2_wi_animtab+rcx*4]
        mov     r12d, [u2_wi_numanims+rcx*4]
        mov     eax, 1
.no:    test    eax, eax
        ret

WI_initAnimatedBack:
        push    rbx
        push    r12
        call    u2_wi_animsetup
        jz      .done
.l:     mov     dword [rbx+u2_anim.ctr], -1
        mov     eax, [u2_wi_bcnt]
        inc     eax
        cmp     dword [rbx+u2_anim.type], U2_ANIM_ALWAYS
        jne     .set
        call    M_Random
        xor     edx, edx
        div     dword [rbx+u2_anim.period]
        mov     eax, [u2_wi_bcnt]
        lea     eax, [rax+rdx+1]
.set:   mov     [rbx+u2_anim.nexttic], eax
        add     rbx, u2_anim_size
        dec     r12d
        jnz     .l
.done:  pop     r12
        pop     rbx
        ret

WI_updateAnimatedBack:
        push    rbx
        push    r12
        push    r13
        call    u2_wi_animsetup
        jz      .done
        xor     r13d, r13d              ; i
.l:     mov     eax, [u2_wi_bcnt]
        cmp     eax, [rbx+u2_anim.nexttic]
        jne     .n
        cmp     dword [rbx+u2_anim.type], U2_ANIM_ALWAYS
        jne     .lev
        mov     eax, [rbx+u2_anim.ctr]
        inc     eax
        cmp     eax, [rbx+u2_anim.nanims]
        jl      .a1
        xor     eax, eax
.a1:    mov     [rbx+u2_anim.ctr], eax
        mov     eax, [u2_wi_bcnt]
        add     eax, [rbx+u2_anim.period]
        mov     [rbx+u2_anim.nexttic], eax
        jmp     .n
.lev:   cmp     dword [u2_wi_state], U2_WI_STATCOUNT
        jne     .l1
        cmp     r13d, 7
        je      .n
.l1:    mov     ecx, [u2_wi_wbs]
        mov     eax, [rcx+wbstart.next]
        cmp     eax, [rbx+u2_anim.data1]
        jne     .n
        mov     eax, [rbx+u2_anim.ctr]
        inc     eax
        cmp     eax, [rbx+u2_anim.nanims]
        jne     .l2
        dec     eax
.l2:    mov     [rbx+u2_anim.ctr], eax
        mov     eax, [u2_wi_bcnt]
        add     eax, [rbx+u2_anim.period]
        mov     [rbx+u2_anim.nexttic], eax
.n:     add     rbx, u2_anim_size
        inc     r13d
        cmp     r13d, r12d
        jl      .l
.done:  pop     r13
        pop     r12
        pop     rbx
        ret

WI_drawAnimatedBack:
        push    rbx
        push    r12
        call    u2_wi_animsetup
        jz      .done
.l:     mov     eax, [rbx+u2_anim.ctr]
        test    eax, eax
        js      .n
        mov     ecx, [rbx+u2_anim.p+rax*4]
        mov     edi, [rbx+u2_anim.x]
        mov     esi, [rbx+u2_anim.y]
        call    u2_wi_draw
.n:     add     rbx, u2_anim_size
        dec     r12d
        jnz     .l
.done:  pop     r12
        pop     rbx
        ret

; "Finished": name of the completed map and WIF
WI_drawLF:
        push    rbx
        push    r12
        mov     eax, [u2_wi_wbs]
        mov     edi, [rax+wbstart.last]
        cmp     dword [gamemode], commercial
        jne     .norm
        cmp     edi, 32
        jl      .norm
        je      .onlyf
        mov     edi, u2_s_lerr
        call    I_Error
.onlyf: mov     r12d, 2
        jmp     .fin
.norm:  call    u2_wi_lname
        mov     ebx, eax
        mov     rdi, rbx
        call    u2_wi_center
        mov     edi, eax
        mov     esi, 2
        mov     ecx, ebx
        call    u2_wi_draw
        movsx   eax, word [rbx+patch_t.height]
        imul    eax, eax, 5
        cdq
        mov     ecx, 4
        idiv    ecx
        lea     r12d, [rax+2]
.fin:   mov     edi, [u2_wi_finished]
        call    u2_wi_center
        mov     edi, eax
        mov     esi, r12d
        mov     ecx, [u2_wi_finished]
        call    u2_wi_draw
        pop     r12
        pop     rbx
        ret

; "Entering": WIENTER and the name of the next map
WI_drawEL:
        push    rbx
        push    r12
        mov     edi, [u2_wi_entering]
        call    u2_wi_center
        mov     edi, eax
        mov     esi, 2
        mov     ecx, [u2_wi_entering]
        call    u2_wi_draw
        mov     eax, [u2_wi_wbs]
        mov     edi, [rax+wbstart.next]
        cmp     dword [gamemode], commercial
        jne     .ok
        cmp     edi, 32
        jae     .done
.ok:    call    u2_wi_lname
        mov     ebx, eax
        movsx   eax, word [rbx+patch_t.height]
        imul    eax, eax, 5
        cdq
        mov     ecx, 4
        idiv    ecx
        lea     r12d, [rax+2]
        mov     rdi, rbx
        call    u2_wi_center
        mov     edi, eax
        mov     esi, r12d
        mov     ecx, ebx
        call    u2_wi_draw
.done:  pop     r12
        pop     rbx
        ret

; u2_wi_drawonlnode(edi=map n, rsi=patch array, edx=count)
u2_wi_drawonlnode:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     eax, [u2_wi_wbs]
        mov     eax, [rax+wbstart.epsd]
        imul    eax, eax, 9
        add     eax, edi
        mov     r12d, [u2_wi_lnodes+rax*8]      ; x
        mov     r13d, [u2_wi_lnodes+rax*8+4]    ; y
        mov     rbx, rsi
        mov     r14d, edx
.l:     test    r14d, r14d
        jz      .done
        mov     ecx, [rbx]
        movsx   eax, word [rcx+patch_t.leftoffset]
        mov     edi, r12d
        sub     edi, eax                        ; left
        js      .nf
        movsx   eax, word [rcx+patch_t.width]
        add     eax, edi
        cmp     eax, SCREENWIDTH
        jge     .nf
        movsx   eax, word [rcx+patch_t.topoffset]
        mov     edi, r13d
        sub     edi, eax                        ; top
        js      .nf
        movsx   eax, word [rcx+patch_t.height]
        add     eax, edi
        cmp     eax, SCREENHEIGHT
        jge     .nf
        mov     edi, r12d
        mov     esi, r13d
        call    u2_wi_draw
        jmp     .done
.nf:    add     rbx, 4
        dec     r14d
        jmp     .l
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

WI_drawShowNextLoc:
        push    rbx
        push    r12
        call    u2_wi_slambackground
        call    WI_drawAnimatedBack
        cmp     dword [gamemode], commercial
        je      .el
        mov     eax, [u2_wi_wbs]
        cmp     dword [rax+wbstart.epsd], 2
        jg      .elonly
        mov     r12d, [rax+wbstart.last]
        cmp     r12d, 8
        jne     .s
        mov     r12d, [rax+wbstart.next]
        dec     r12d
.s:     xor     ebx, ebx
.sl:    cmp     ebx, r12d
        jg      .sec
        mov     edi, ebx
        mov     esi, u2_wi_splat
        mov     edx, 1
        call    u2_wi_drawonlnode
        inc     ebx
        jmp     .sl
.sec:   mov     eax, [u2_wi_wbs]
        cmp     dword [rax+wbstart.didsecret], 0
        je      .ptr
        mov     edi, 8
        mov     esi, u2_wi_splat
        mov     edx, 1
        call    u2_wi_drawonlnode
.ptr:   cmp     dword [u2_wi_snl_pointeron], 0
        je      .el
        mov     eax, [u2_wi_wbs]
        mov     edi, [rax+wbstart.next]
        mov     esi, u2_wi_yah
        mov     edx, 2
        call    u2_wi_drawonlnode
.el:    cmp     dword [gamemode], commercial
        jne     .elonly
        mov     eax, [u2_wi_wbs]
        cmp     dword [rax+wbstart.next], 30
        je      .done
.elonly:
        call    WI_drawEL
.done:  pop     r12
        pop     rbx
        ret

WI_drawNoState:
        mov     dword [u2_wi_snl_pointeron], 1
        jmp     WI_drawShowNextLoc

; ---------------------------------------------------------------------
; phases
; ---------------------------------------------------------------------
WI_initNoState:
        mov     dword [u2_wi_state], U2_WI_NOSTATE
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_cnt], 10
        ret

WI_updateNoState:
        call    WI_updateAnimatedBack
        dec     dword [u2_wi_cnt]
        jnz     .r
        jmp     G_WorldDone
.r:     ret

WI_initShowNextLoc:
        mov     dword [u2_wi_state], U2_WI_SHOWNEXTLOC
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_cnt], 4*TICRATE
        jmp     WI_initAnimatedBack

WI_updateShowNextLoc:
        call    WI_updateAnimatedBack
        dec     dword [u2_wi_cnt]
        jz      WI_initNoState
        cmp     dword [u2_wi_accel], 0
        jne     WI_initNoState
        mov     eax, [u2_wi_cnt]
        and     eax, 31
        cmp     eax, 20
        setl    al
        movzx   eax, al
        mov     [u2_wi_snl_pointeron], eax
        ret

; after the wait: next phase
u2_wi_nextphase:
        cmp     dword [gamemode], commercial
        je      WI_initNoState
        jmp     WI_initShowNextLoc

; ---------------- single player ----------------
WI_initStats:
        mov     dword [u2_wi_state], U2_WI_STATCOUNT
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_sp_state], 1
        mov     dword [u2_wi_cnt_kills], -1
        mov     dword [u2_wi_cnt_items], -1
        mov     dword [u2_wi_cnt_secret], -1
        mov     dword [u2_wi_cnt_time], -1
        mov     dword [u2_wi_cnt_par], -1
        mov     dword [u2_wi_cnt_pause], TICRATE
        jmp     WI_initAnimatedBack

; goals for the local player: u2_wi_goal_* (rbx = wbplayer of me)
u2_wi_goalk:
        mov     edi, [rbx+wbplayer.skills]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxkills]
        jmp     u2_wi_pct
u2_wi_goali:
        mov     edi, [rbx+wbplayer.sitems]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxitems]
        jmp     u2_wi_pct
u2_wi_goals:
        mov     edi, [rbx+wbplayer.ssecret]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxsecret]
        jmp     u2_wi_pct
u2_wi_goalt:
        mov     edi, [rbx+wbplayer.stime]
        jmp     u2_wi_div35
u2_wi_goalp:
        mov     edi, [u2_wi_wbs]
        mov     edi, [rdi+wbstart.partime]
        jmp     u2_wi_div35

WI_updateStats:
        push    rbx
        push    r12
        call    WI_updateAnimatedBack
        mov     ebx, [u2_wi_me]
        imul    ebx, ebx, wbplayer_size
        add     ebx, [u2_wi_plrs]
        cmp     dword [u2_wi_accel], 0
        je      .a
        cmp     dword [u2_wi_sp_state], 10
        je      .a
        mov     dword [u2_wi_accel], 0
        call    u2_wi_goalk
        mov     [u2_wi_cnt_kills], eax
        call    u2_wi_goali
        mov     [u2_wi_cnt_items], eax
        call    u2_wi_goals
        mov     [u2_wi_cnt_secret], eax
        call    u2_wi_goalt
        mov     [u2_wi_cnt_time], eax
        call    u2_wi_goalp
        mov     [u2_wi_cnt_par], eax
        mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        mov     dword [u2_wi_sp_state], 10
.a:     mov     eax, [u2_wi_sp_state]
        cmp     eax, 2
        jne     .s4
        add     dword [u2_wi_cnt_kills], 2
        call    u2_wi_pistol
        call    u2_wi_goalk
        cmp     [u2_wi_cnt_kills], eax
        jl      .done
        mov     [u2_wi_cnt_kills], eax
        jmp     .bump
.s4:    cmp     eax, 4
        jne     .s6
        add     dword [u2_wi_cnt_items], 2
        call    u2_wi_pistol
        call    u2_wi_goali
        cmp     [u2_wi_cnt_items], eax
        jl      .done
        mov     [u2_wi_cnt_items], eax
        jmp     .bump
.s6:    cmp     eax, 6
        jne     .s8
        add     dword [u2_wi_cnt_secret], 2
        call    u2_wi_pistol
        call    u2_wi_goals
        cmp     [u2_wi_cnt_secret], eax
        jl      .done
        mov     [u2_wi_cnt_secret], eax
        jmp     .bump
.s8:    cmp     eax, 8
        jne     .s10
        call    u2_wi_pistol
        add     dword [u2_wi_cnt_time], 3
        call    u2_wi_goalt
        cmp     [u2_wi_cnt_time], eax
        jl      .t1
        mov     [u2_wi_cnt_time], eax
.t1:    add     dword [u2_wi_cnt_par], 3
        call    u2_wi_goalp
        cmp     [u2_wi_cnt_par], eax
        jl      .done
        mov     [u2_wi_cnt_par], eax
        call    u2_wi_goalt
        cmp     [u2_wi_cnt_time], eax
        jl      .done
        jmp     .bump
.s10:   cmp     eax, 10
        jne     .odd
        cmp     dword [u2_wi_accel], 0
        je      .done
        mov     edi, U2_SFX_SGCOCK
        call    u2_wi_sound
        call    u2_wi_nextphase
        jmp     .done
.odd:   test    eax, 1
        jz      .done
        dec     dword [u2_wi_cnt_pause]
        jnz     .done
        inc     dword [u2_wi_sp_state]
        mov     dword [u2_wi_cnt_pause], TICRATE
        jmp     .done
.bump:  mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        inc     dword [u2_wi_sp_state]
.done:  pop     r12
        pop     rbx
        ret

WI_drawStats:
        push    rbx
        mov     eax, [u2_wi_num]
        movsx   eax, word [rax+patch_t.height]
        imul    eax, eax, 3
        U2_HALF eax
        mov     ebx, eax                ; lh
        call    u2_wi_slambackground
        call    WI_drawAnimatedBack
        call    WI_drawLF
        mov     edi, 50
        mov     esi, 50
        mov     ecx, [u2_wi_kills]
        call    u2_wi_draw
        mov     edi, 270
        mov     esi, 50
        mov     edx, [u2_wi_cnt_kills]
        call    WI_drawPercent
        mov     edi, 50
        lea     esi, [rbx+50]
        mov     ecx, [u2_wi_items]
        call    u2_wi_draw
        mov     edi, 270
        lea     esi, [rbx+50]
        mov     edx, [u2_wi_cnt_items]
        call    WI_drawPercent
        mov     edi, 50
        lea     esi, [rbx*2+50]
        mov     ecx, [u2_wi_sp_secret]
        call    u2_wi_draw
        mov     edi, 270
        lea     esi, [rbx*2+50]
        mov     edx, [u2_wi_cnt_secret]
        call    WI_drawPercent
        mov     edi, 16
        mov     esi, 168
        mov     ecx, [u2_wi_timepatch]
        call    u2_wi_draw
        mov     edi, 144
        mov     esi, 168
        mov     edx, [u2_wi_cnt_time]
        call    WI_drawTime
        mov     eax, [u2_wi_wbs]
        cmp     dword [rax+wbstart.epsd], 3
        jge     .done
        mov     edi, 176
        mov     esi, 168
        mov     ecx, [u2_wi_par]
        call    u2_wi_draw
        mov     edi, 304
        mov     esi, 168
        mov     edx, [u2_wi_cnt_par]
        call    WI_drawTime
.done:  pop     rbx
        ret

; ---------------- cooperative ----------------
WI_initNetgameStats:
        push    rbx
        mov     dword [u2_wi_state], U2_WI_STATCOUNT
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_ng_state], 1
        mov     dword [u2_wi_cnt_pause], TICRATE
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        xor     eax, eax
        mov     [u2_wi_cnt_kills+rbx*4], eax
        mov     [u2_wi_cnt_items+rbx*4], eax
        mov     [u2_wi_cnt_secret+rbx*4], eax
        mov     [u2_wi_cnt_frags+rbx*4], eax
        mov     edi, ebx
        call    u2_wi_fragsum
        add     [u2_wi_dofrags], eax
.n:     inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        xor     eax, eax
        cmp     dword [u2_wi_dofrags], 0
        setne   al
        mov     [u2_wi_dofrags], eax
        pop     rbx
        jmp     WI_initAnimatedBack

; u2_wi_ngstep(rdi=cnt array, esi=offset of field in wbplayer, edx=offset of max in wbstart)
; -> eax = stillticking
u2_wi_ngstep:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r13, rdi
        mov     r14d, esi
        mov     r15d, edx
        xor     r12d, r12d          ; stillticking
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        add     dword [r13+rbx*4], 2
        imul    eax, ebx, wbplayer_size
        add     eax, [u2_wi_plrs]
        mov     edi, [rax+r14]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+r15]
        call    u2_wi_pct
        cmp     [r13+rbx*4], eax
        jl      .st
        mov     [r13+rbx*4], eax
        jmp     .n
.st:    mov     r12d, 1
.n:     inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        mov     eax, r12d
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

WI_updateNetgameStats:
        push    rbx
        push    r12
        call    WI_updateAnimatedBack
        cmp     dword [u2_wi_accel], 0
        je      .a
        cmp     dword [u2_wi_ng_state], 10
        je      .a
        mov     dword [u2_wi_accel], 0
        xor     ebx, ebx
.al:    cmp     dword [playeringame+rbx*4], 0
        je      .an
        imul    r12d, ebx, wbplayer_size
        add     r12d, [u2_wi_plrs]
        mov     edi, [r12+wbplayer.skills]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxkills]
        call    u2_wi_pct
        mov     [u2_wi_cnt_kills+rbx*4], eax
        mov     edi, [r12+wbplayer.sitems]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxitems]
        call    u2_wi_pct
        mov     [u2_wi_cnt_items+rbx*4], eax
        mov     edi, [r12+wbplayer.ssecret]
        mov     esi, [u2_wi_wbs]
        mov     esi, [rsi+wbstart.maxsecret]
        call    u2_wi_pct
        mov     [u2_wi_cnt_secret+rbx*4], eax
        cmp     dword [u2_wi_dofrags], 0
        je      .an
        mov     edi, ebx
        call    u2_wi_fragsum
        mov     [u2_wi_cnt_frags+rbx*4], eax
.an:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .al
        mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        mov     dword [u2_wi_ng_state], 10
.a:     mov     eax, [u2_wi_ng_state]
        cmp     eax, 2
        jne     .s4
        call    u2_wi_pistol
        mov     edi, u2_wi_cnt_kills
        mov     esi, wbplayer.skills
        mov     edx, wbstart.maxkills
        call    u2_wi_ngstep
        test    eax, eax
        jnz     .done
        jmp     .bump
.s4:    cmp     eax, 4
        jne     .s6
        call    u2_wi_pistol
        mov     edi, u2_wi_cnt_items
        mov     esi, wbplayer.sitems
        mov     edx, wbstart.maxitems
        call    u2_wi_ngstep
        test    eax, eax
        jnz     .done
        jmp     .bump
.s6:    cmp     eax, 6
        jne     .s8
        call    u2_wi_pistol
        mov     edi, u2_wi_cnt_secret
        mov     esi, wbplayer.ssecret
        mov     edx, wbstart.maxsecret
        call    u2_wi_ngstep
        test    eax, eax
        jnz     .done
        mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        mov     eax, 1
        cmp     dword [u2_wi_dofrags], 0
        jne     .s6a
        mov     eax, 3
.s6a:   add     [u2_wi_ng_state], eax
        jmp     .done
.s8:    cmp     eax, 8
        jne     .s10
        call    u2_wi_pistol
        xor     r12d, r12d
        xor     ebx, ebx
.fl:    cmp     dword [playeringame+rbx*4], 0
        je      .fn
        inc     dword [u2_wi_cnt_frags+rbx*4]
        mov     edi, ebx
        call    u2_wi_fragsum
        cmp     [u2_wi_cnt_frags+rbx*4], eax
        jl      .fst
        mov     [u2_wi_cnt_frags+rbx*4], eax
        jmp     .fn
.fst:   mov     r12d, 1
.fn:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .fl
        test    r12d, r12d
        jnz     .done
        mov     edi, U2_SFX_PLDETH
        call    u2_wi_sound
        inc     dword [u2_wi_ng_state]
        jmp     .done
.s10:   cmp     eax, 10
        jne     .odd
        cmp     dword [u2_wi_accel], 0
        je      .done
        mov     edi, U2_SFX_SGCOCK
        call    u2_wi_sound
        call    u2_wi_nextphase
        jmp     .done
.odd:   test    eax, 1
        jz      .done
        dec     dword [u2_wi_cnt_pause]
        jnz     .done
        inc     dword [u2_wi_ng_state]
        mov     dword [u2_wi_cnt_pause], TICRATE
        jmp     .done
.bump:  mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        inc     dword [u2_wi_ng_state]
.done:  pop     r12
        pop     rbx
        ret

WI_drawNetgameStats:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        mov     eax, [u2_wi_percent]
        movsx   r15d, word [rax+patch_t.width]          ; pwidth
        call    u2_wi_slambackground
        call    WI_drawAnimatedBack
        call    WI_drawLF
        ; NG_STATSX
        mov     eax, [u2_wi_star]
        movsx   eax, word [rax+patch_t.width]
        U2_HALF eax
        add     eax, 32
        cmp     dword [u2_wi_dofrags], 0
        jne     .x
        add     eax, 32
.x:     mov     r14d, eax
        ; titles
        mov     ecx, [u2_wi_kills]
        movsx   eax, word [rcx+patch_t.width]
        lea     edi, [r14+64]
        sub     edi, eax
        mov     esi, 50
        call    u2_wi_draw
        mov     ecx, [u2_wi_items]
        movsx   eax, word [rcx+patch_t.width]
        lea     edi, [r14+128]
        sub     edi, eax
        mov     esi, 50
        call    u2_wi_draw
        mov     ecx, [u2_wi_secret]
        movsx   eax, word [rcx+patch_t.width]
        lea     edi, [r14+192]
        sub     edi, eax
        mov     esi, 50
        call    u2_wi_draw
        cmp     dword [u2_wi_dofrags], 0
        je      .rows
        mov     ecx, [u2_wi_frags]
        movsx   eax, word [rcx+patch_t.width]
        lea     edi, [r14+256]
        sub     edi, eax
        mov     esi, 50
        call    u2_wi_draw
.rows:  mov     eax, [u2_wi_kills]
        movsx   r13d, word [rax+patch_t.height]
        add     r13d, 50                ; y
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        mov     ecx, [u2_wi_p+rbx*4]
        movsx   eax, word [rcx+patch_t.width]
        mov     r12d, r14d
        sub     r12d, eax
        mov     edi, r12d
        mov     esi, r13d
        call    u2_wi_draw
        cmp     ebx, [u2_wi_me]
        jne     .nm
        mov     edi, r12d
        mov     esi, r13d
        mov     ecx, [u2_wi_star]
        call    u2_wi_draw
.nm:    lea     edi, [r14+64]
        sub     edi, r15d
        lea     esi, [r13+10]
        mov     edx, [u2_wi_cnt_kills+rbx*4]
        call    WI_drawPercent
        lea     edi, [r14+128]
        sub     edi, r15d
        lea     esi, [r13+10]
        mov     edx, [u2_wi_cnt_items+rbx*4]
        call    WI_drawPercent
        lea     edi, [r14+192]
        sub     edi, r15d
        lea     esi, [r13+10]
        mov     edx, [u2_wi_cnt_secret+rbx*4]
        call    WI_drawPercent
        cmp     dword [u2_wi_dofrags], 0
        je      .nf
        lea     edi, [r14+256]
        lea     esi, [r13+10]
        mov     edx, [u2_wi_cnt_frags+rbx*4]
        mov     ecx, -1
        call    WI_drawNum
.nf:    add     r13d, 33
.n:     inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------- deathmatch ----------------
WI_initDeathmatchStats:
        mov     dword [u2_wi_state], U2_WI_STATCOUNT
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_dm_state], 1
        mov     dword [u2_wi_cnt_pause], TICRATE
        xor     ecx, ecx
.l:     cmp     dword [playeringame+rcx*4], 0
        je      .n
        xor     edx, edx
.j:     cmp     dword [playeringame+rdx*4], 0
        je      .jn
        lea     eax, [rcx*4+rdx]
        mov     dword [u2_wi_dm_frags+rax*4], 0
.jn:    inc     edx
        cmp     edx, MAXPLAYERS
        jl      .j
        mov     dword [u2_wi_dm_totals+rcx*4], 0
.n:     inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .l
        jmp     WI_initAnimatedBack

; clamp eax to -99..99
u2_wi_clamp99:
        cmp     eax, 99
        jle     .a
        mov     eax, 99
.a:     cmp     eax, -99
        jge     .b
        mov     eax, -99
.b:     ret

WI_updateDeathmatchStats:
        push    rbx
        push    r12
        push    r13
        push    r14
        call    WI_updateAnimatedBack
        cmp     dword [u2_wi_accel], 0
        je      .a
        cmp     dword [u2_wi_dm_state], 4
        je      .a
        mov     dword [u2_wi_accel], 0
        xor     ebx, ebx
.al:    cmp     dword [playeringame+rbx*4], 0
        je      .an
        imul    r12d, ebx, wbplayer_size
        add     r12d, [u2_wi_plrs]
        xor     ecx, ecx
.aj:    cmp     dword [playeringame+rcx*4], 0
        je      .ajn
        mov     eax, [r12+wbplayer.frags+rcx*4]
        lea     edx, [rbx*4+rcx]
        mov     [u2_wi_dm_frags+rdx*4], eax
.ajn:   inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .aj
        mov     edi, ebx
        call    u2_wi_fragsum
        mov     [u2_wi_dm_totals+rbx*4], eax
.an:    inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .al
        mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        mov     dword [u2_wi_dm_state], 4
.a:     mov     eax, [u2_wi_dm_state]
        cmp     eax, 2
        jne     .s4
        call    u2_wi_pistol
        xor     r13d, r13d              ; stillticking
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        imul    r12d, ebx, wbplayer_size
        add     r12d, [u2_wi_plrs]
        xor     r14d, r14d
.j:     cmp     dword [playeringame+r14*4], 0
        je      .jn
        lea     ecx, [rbx*4+r14]
        mov     eax, [u2_wi_dm_frags+rcx*4]
        mov     edx, [r12+wbplayer.frags+r14*4]
        cmp     eax, edx
        je      .jn
        test    edx, edx
        js      .dec
        inc     eax
        jmp     .cl
.dec:   dec     eax
.cl:    call    u2_wi_clamp99
        mov     [u2_wi_dm_frags+rcx*4], eax
        mov     r13d, 1
.jn:    inc     r14d
        cmp     r14d, MAXPLAYERS
        jl      .j
        mov     edi, ebx
        call    u2_wi_fragsum
        call    u2_wi_clamp99
        mov     [u2_wi_dm_totals+rbx*4], eax
.n:     inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        test    r13d, r13d
        jnz     .done
        mov     edi, U2_SFX_BAREXP
        call    u2_wi_sound
        inc     dword [u2_wi_dm_state]
        jmp     .done
.s4:    cmp     eax, 4
        jne     .odd
        cmp     dword [u2_wi_accel], 0
        je      .done
        mov     edi, U2_SFX_SLOP
        call    u2_wi_sound
        call    u2_wi_nextphase
        jmp     .done
.odd:   test    eax, 1
        jz      .done
        dec     dword [u2_wi_cnt_pause]
        jnz     .done
        inc     dword [u2_wi_dm_state]
        mov     dword [u2_wi_cnt_pause], TICRATE
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

WI_drawDeathmatchStats:
        push    rbx
        push    r12
        push    r13
        push    r14
        push    r15
        call    u2_wi_slambackground
        call    WI_drawAnimatedBack
        call    WI_drawLF
        mov     ecx, [u2_wi_total]
        movsx   eax, word [rcx+patch_t.width]
        U2_HALF eax
        mov     edi, 269
        sub     edi, eax
        mov     esi, 45
        call    u2_wi_draw
        mov     edi, 10
        mov     esi, 100
        mov     ecx, [u2_wi_killers]
        call    u2_wi_draw
        mov     edi, 5
        mov     esi, 50
        mov     ecx, [u2_wi_victims]
        call    u2_wi_draw
        ; player graphics
        mov     r12d, 82                ; x
        mov     r13d, 68                ; y
        xor     ebx, ebx
.l:     cmp     dword [playeringame+rbx*4], 0
        je      .n
        mov     ecx, [u2_wi_p+rbx*4]
        movsx   r14d, word [rcx+patch_t.width]
        U2_HALF r14d                    ; half width
        mov     edi, r12d
        sub     edi, r14d
        mov     esi, 35
        call    u2_wi_draw
        mov     edi, 42
        sub     edi, r14d
        mov     esi, r13d
        mov     ecx, [u2_wi_p+rbx*4]
        call    u2_wi_draw
        cmp     ebx, [u2_wi_me]
        jne     .n
        mov     edi, r12d
        sub     edi, r14d
        mov     esi, 35
        mov     ecx, [u2_wi_bstar]
        call    u2_wi_draw
        mov     edi, 42
        sub     edi, r14d
        mov     esi, r13d
        mov     ecx, [u2_wi_star]
        call    u2_wi_draw
.n:     add     r12d, 40
        add     r13d, 33
        inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .l
        ; numbers
        mov     eax, [u2_wi_num]
        movsx   r15d, word [rax+patch_t.width]   ; w
        mov     r13d, 78                ; y
        xor     ebx, ebx
.r:     cmp     dword [playeringame+rbx*4], 0
        je      .rn
        mov     r12d, 82                ; x
        xor     r14d, r14d
.c:     cmp     dword [playeringame+r14*4], 0
        je      .cn
        lea     edi, [r12+r15]
        mov     esi, r13d
        lea     eax, [rbx*4+r14]
        mov     edx, [u2_wi_dm_frags+rax*4]
        mov     ecx, 2
        call    WI_drawNum
.cn:    add     r12d, 40
        inc     r14d
        cmp     r14d, MAXPLAYERS
        jl      .c
        lea     edi, [r15+269]
        mov     esi, r13d
        mov     edx, [u2_wi_dm_totals+rbx*4]
        mov     ecx, 2
        call    WI_drawNum
.rn:    add     r13d, 33
        inc     ebx
        cmp     ebx, MAXPLAYERS
        jl      .r
        pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; ---------------------------------------------------------------------
; entry points
; ---------------------------------------------------------------------
WI_checkForAccelerate:
        xor     ecx, ecx
        mov     edx, players
.l:     cmp     dword [playeringame+rcx*4], 0
        je      .n
        movzx   eax, byte [rdx+player.cmd+ticcmd.buttons]
        test    eax, BT_ATTACK
        jz      .na
        cmp     dword [rdx+player.attackdown], 0
        jne     .a1
        mov     dword [u2_wi_accel], 1
.a1:    mov     dword [rdx+player.attackdown], 1
        jmp     .u
.na:    mov     dword [rdx+player.attackdown], 0
.u:     test    eax, BT_USE
        jz      .nu
        cmp     dword [rdx+player.usedown], 0
        jne     .u1
        mov     dword [u2_wi_accel], 1
.u1:    mov     dword [rdx+player.usedown], 1
        jmp     .n
.nu:    mov     dword [rdx+player.usedown], 0
.n:     add     edx, player_size
        inc     ecx
        cmp     ecx, MAXPLAYERS
        jl      .l
        ret

WI_Ticker:
        inc     dword [u2_wi_bcnt]
        cmp     dword [u2_wi_bcnt], 1
        jne     .1
        mov     edi, U2_MUS_INTER
        cmp     dword [gamemode], commercial
        jne     .m
        mov     edi, U2_MUS_DM2INT
.m:     mov     esi, 1
        call    S_ChangeMusic
.1:     call    WI_checkForAccelerate
        mov     eax, [u2_wi_state]
        cmp     eax, U2_WI_STATCOUNT
        jne     .2
        cmp     dword [deathmatch], 0
        jne     WI_updateDeathmatchStats
        cmp     dword [netgame], 0
        jne     WI_updateNetgameStats
        jmp     WI_updateStats
.2:     cmp     eax, U2_WI_SHOWNEXTLOC
        je      WI_updateShowNextLoc
        jmp     WI_updateNoState

WI_Drawer:
        mov     eax, [u2_wi_state]
        cmp     eax, U2_WI_STATCOUNT
        jne     .2
        cmp     dword [deathmatch], 0
        jne     WI_drawDeathmatchStats
        cmp     dword [netgame], 0
        jne     WI_drawNetgameStats
        jmp     WI_drawStats
.2:     cmp     eax, U2_WI_SHOWNEXTLOC
        je      WI_drawShowNextLoc
        jmp     WI_drawNoState

WI_loadData:
        push    rbx
        push    r12
        push    r13
        mov     ebx, [u2_wi_wbs]
        ; background
        mov     edi, u2_s_interpic
        call    .bgcheck
        jnz     .bg1
        mov     edi, u2_s_wimap
        mov     esi, [rbx+wbstart.epsd]
        mov     edx, 1
        call    u2_cachenum
        jmp     .bg2
.bg1:   call    W_CacheLumpName
.bg2:   mov     [u2_wi_bg], eax
        cmp     dword [gamemode], commercial
        je      .common
        mov     edi, u2_s_wiurh
        xor     esi, esi
        mov     edx, 1
        call    u2_cachenum
        mov     [u2_wi_yah], eax
        mov     edi, u2_s_wiurh
        mov     esi, 1
        mov     edx, 1
        call    u2_cachenum
        mov     [u2_wi_yah+4], eax
        mov     edi, u2_s_wisplat
        call    W_CacheLumpName
        mov     [u2_wi_splat], eax
        ; animations
        mov     eax, [rbx+wbstart.epsd]
        cmp     eax, 2
        ja      .common
        mov     r12d, [u2_wi_animtab+rax*4]
        xor     r13d, r13d                      ; j
.aj:    mov     eax, [rbx+wbstart.epsd]
        cmp     r13d, [u2_wi_numanims+rax*4]
        jge     .common
        push    r14
        xor     r14d, r14d                      ; i
.ai:    cmp     r14d, [r12+u2_anim.nanims]
        jge     .aie
        cmp     dword [rbx+wbstart.epsd], 1
        jne     .ald
        cmp     r13d, 8
        jne     .ald
        ; animation 8 of episode 2 uses the pictures of animation 4
        mov     eax, [u2_wi_anims1 + 4*u2_anim_size + u2_anim.p + r14*4]
        jmp     .ast
.ald:   mov     esi, [rbx+wbstart.epsd]
        imul    esi, esi, 10000
        imul    eax, r13d, 100
        add     esi, eax
        add     esi, r14d
        mov     edi, u2_s_wia
        mov     edx, 5
        call    u2_cachenum
.ast:   mov     [r12+u2_anim.p+r14*4], eax
        inc     r14d
        jmp     .ai
.aie:   pop     r14
        add     r12d, u2_anim_size
        inc     r13d
        jmp     .aj
.common:
        mov     edi, u2_s_wiminus
        call    W_CheckNumForName
        test    eax, eax
        js      .nominus
        mov     edi, eax
        call    W_CacheLumpNum
        jmp     .mi
.nominus:
        xor     eax, eax
.mi:    mov     [u2_wi_minus], eax
        xor     r13d, r13d
.nl:    mov     edi, u2_s_winum
        mov     esi, r13d
        mov     edx, 1
        call    u2_cachenum
        mov     [u2_wi_num+r13*4], eax
        inc     r13d
        cmp     r13d, 10
        jl      .nl
        xor     r13d, r13d
.pl:    mov     edi, u2_s_stpb
        mov     esi, r13d
        mov     edx, 1
        call    u2_cachenum
        mov     [u2_wi_p+r13*4], eax
        inc     r13d
        cmp     r13d, 4
        jl      .pl
        mov     r12d, u2_wi_loadlist
.ll:    mov     edi, [r12]
        test    edi, edi
        jz      .items
        call    W_CacheLumpName
        mov     ecx, [r12+4]
        mov     [rcx], eax
        add     r12d, 8
        jmp     .ll
.items: mov     edi, u2_s_wiosti
        cmp     dword [netgame], 0
        je      .it
        cmp     dword [deathmatch], 0
        jne     .it
        mov     edi, u2_s_wiobj
        call    W_CheckNumForName
        mov     edi, u2_s_wiobj
        test    eax, eax
        jns     .it
        mov     edi, u2_s_wiosti
.it:    call    W_CacheLumpName
        mov     [u2_wi_items], eax
        pop     r13
        pop     r12
        pop     rbx
        ret
        ; ZF clear (nonzero) when the background is INTERPIC
.bgcheck:
        cmp     dword [gamemode], commercial
        je      .bgi
        cmp     dword [rbx+wbstart.epsd], 2
        ja      .bgi
        xor     eax, eax
        ret
.bgi:   mov     eax, 1
        test    eax, eax
        ret

; WI_Start(rdi = wbstartstruct)
WI_Start:
        mov     [u2_wi_wbs], edi
        mov     dword [u2_wi_accel], 0
        mov     dword [u2_wi_cnt], 0
        mov     dword [u2_wi_bcnt], 0
        mov     eax, [rdi+wbstart.pnum]
        mov     [u2_wi_me], eax
        lea     eax, [rdi+wbstart.plyr]
        mov     [u2_wi_plrs], eax
        cmp     dword [rdi+wbstart.maxkills], 0
        jne     .1
        mov     dword [rdi+wbstart.maxkills], 1
.1:     cmp     dword [rdi+wbstart.maxitems], 0
        jne     .2
        mov     dword [rdi+wbstart.maxitems], 1
.2:     cmp     dword [rdi+wbstart.maxsecret], 0
        jne     .3
        mov     dword [rdi+wbstart.maxsecret], 1
.3:     cmp     dword [gameversion], exe_ultimate
        jge     .4
        cmp     dword [rdi+wbstart.epsd], 2
        jle     .4
        sub     dword [rdi+wbstart.epsd], 3
.4:     call    WI_loadData
        cmp     dword [deathmatch], 0
        jne     WI_initDeathmatchStats
        cmp     dword [netgame], 0
        jne     WI_initNetgameStats
        jmp     WI_initStats
