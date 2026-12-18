; =====================================================================
; sound.asm -- s_sound.c (chapter 11 §1-§5): channels, priorities,
; volume / separation, display draws, music selection.
; Hardware side (SB16 mixer, OPL music) is in soundhw.asm / soundmus.asm.
; =====================================================================

%define S_NORM_SEP      128
%define S_CLIPPING_DIST (1200*FRACUNIT)
%define S_CLOSE_DIST    (200*FRACUNIT)
%define S_ATTENUATOR    1000
%define S_SFX_ITEMUP    32
%define S_SFX_TINK      87
%define S_MUS_INTRO     29
%define S_MUS_INTROA    32
%define S_MUS_RUNNIN    33
%define S_NUMMUSIC      68

; one channel (game state + the mixer voice of that channel), 64 bytes
struc s_chan
  .sfxinfo: resd 1      ; -> S_sfx entry, 0 = free
  .origin:  resd 1      ; mobj / degenmobj pointer, 0 = nowhere
  .active:  resd 1      ; mixer: sound still playing
  .data:    resd 1      ; first sample played
  .len:     resd 1      ; number of samples played
  .step:    resd 1      ; 16.16 source samples per output sample
  .lvol:    resd 1      ; 0..254
  .rvol:    resd 1
  .pos:     resq 1      ; 48.16 position
  .pad:     resd 6
endstruc

section .data
snd_SfxVolume:   dd 8           ; menu setting 0..15 (volume used = setting*8)
snd_MusicVolume: dd 8
numChannels:     dd 8
s_sx_nosound:    db '-nosound',0
s_sx_nosfx:      db '-nosfx',0
s_sx_nomusic:    db '-nomusic',0
s_sx_badsfx:     db 'Bad sfx #',0
s_sx_badvol:     db 'Attempt to set sfx volume out of range',0
s_sx_badmvol:    db 'Attempt to set music volume out of range',0
s_sx_badmus:     db 'Bad music number',0
s_sx_introa:     db 'd_introa',0
; spmus: episode 4 level music
s_sx_spmus:      dd 22, 20, 21, 5, 16, 13, 15, 14, 9
; dummy entry for sound number 109 (beyond the table): silent
align 4
s_sx_sfx109:     times 8 db 0
                 dd 0, -1, -1, -1, -2, 0

section .bss
alignb 4
mus_playing:     resd 1         ; music number playing (0 = none)
mus_paused:      resd 1
s_sx_channels:   resd 1         ; -> numChannels s_chan entries
s_sx_numch:      resd 1         ; number of channels in use (>= 0)
s_sx_nosfx_f:    resd 1
s_sx_nomus_f:    resd 1
s_sx_inited:     resd 1
s_sx_name:       resb 16

section .text

; ---------------------------------------------------------------------
; S_Init(edi = sfxVolume (0..127), esi = musicVolume (0..127))
; The volumes actually used are always snd_SfxVolume*8 / snd_MusicVolume*8.
; ---------------------------------------------------------------------
S_Init:
        push    rbx
        push    r12
        mov     ebx, edi
        mov     r12d, esi
        lea     rdi, [s_sx_nosound]
        call    M_CheckParm
        test    eax, eax
        jz      .s1
        mov     dword [s_sx_nosfx_f], 1
        mov     dword [s_sx_nomus_f], 1
.s1:    lea     rdi, [s_sx_nosfx]
        call    M_CheckParm
        test    eax, eax
        jz      .s2
        mov     dword [s_sx_nosfx_f], 1
.s2:    lea     rdi, [s_sx_nomusic]
        call    M_CheckParm
        test    eax, eax
        jz      .s3
        mov     dword [s_sx_nomus_f], 1
.s3:    mov     edi, ebx
        call    S_SetSfxVolume
        mov     edi, r12d
        call    S_SetMusicVolume
        cmp     dword [s_sx_inited], 0
        jne     .done
        mov     dword [s_sx_inited], 1
        mov     eax, [numChannels]
        test    eax, eax
        jg      .n1
        xor     eax, eax
.n1:    mov     ebx, eax
        lea     edi, [rax+1]
        shl     edi, 6
        call    Z_Malloc
        mov     [s_sx_channels], eax
        mov     [s_sx_numch], ebx
        call    I_InitSound
        call    I_InitMusic
        mov     edi, [snd_MusicVolume]
        shl     edi, 3
        call    s_mus_setvolume
        lea     rdi, [s_timerhook]
        call    I_SetTimerHook
.done:  mov     dword [mus_paused], 0
        pop     r12
        pop     rbx
        ret

; S_SetSfxVolume(edi = volume 0..127): validity check (volume read from snd_SfxVolume)
S_SetSfxVolume:
        cmp     edi, 127
        ja      .bad
        mov     eax, [snd_SfxVolume]
        shl     eax, 3
        cmp     eax, 127
        ja      .bad
        ret
.bad:   lea     rdi, [s_sx_badvol]
        jmp     I_Error

; S_SetMusicVolume(edi = volume 0..127)
S_SetMusicVolume:
        cmp     edi, 127
        ja      .bad
        mov     eax, [snd_MusicVolume]
        shl     eax, 3
        cmp     eax, 127
        ja      .bad
        mov     edi, eax
        jmp     s_mus_setvolume
.bad:   lea     rdi, [s_sx_badmvol]
        jmp     I_Error

; eax = current sound volume (setting * 8)
s_sx_vol:
        mov     eax, [snd_SfxVolume]
        shl     eax, 3
        ret


; ---------------------------------------------------------------------
; S_StopChannel(edi = cnum)
; ---------------------------------------------------------------------
S_StopChannel:
        mov     eax, edi
        shl     rax, 6
        mov     ecx, [s_sx_channels]
        add     rax, rcx
        cmp     dword [rax+s_chan.sfxinfo], 0
        je      .r
        mov     dword [rax+s_chan.active], 0
        mov     dword [rax+s_chan.sfxinfo], 0
.r:     ret

; ---------------------------------------------------------------------
; S_StopSound(rdi = origin): stop the sound on the lowest channel of this origin
; ---------------------------------------------------------------------
S_StopSound:
        mov     ecx, [s_sx_channels]
        xor     edx, edx
.l:     cmp     edx, [s_sx_numch]
        jge     .r
        mov     eax, edx
        shl     rax, 6
        add     rax, rcx
        cmp     dword [rax+s_chan.sfxinfo], 0
        je      .n
        cmp     [rax+s_chan.origin], edi
        jne     .n
        mov     dword [rax+s_chan.active], 0
        mov     dword [rax+s_chan.sfxinfo], 0
        ret
.n:     inc     edx
        jmp     .l
.r:     ret

; ---------------------------------------------------------------------
; s_sx_getchannel(edi = origin, rsi = sfxinfo) -> eax cnum or -1
; ---------------------------------------------------------------------
s_sx_getchannel:
        mov     r8d, [s_sx_channels]
        mov     r9d, [s_sx_numch]
        xor     edx, edx
.l1:    cmp     edx, r9d
        jge     .full
        mov     eax, edx
        shl     rax, 6
        add     rax, r8
        cmp     dword [rax+s_chan.sfxinfo], 0
        je      .take
        test    edi, edi
        jz      .n1
        cmp     [rax+s_chan.origin], edi
        jne     .n1
        mov     dword [rax+s_chan.active], 0
        mov     dword [rax+s_chan.sfxinfo], 0
        jmp     .take
.n1:    inc     edx
        jmp     .l1
.full:  mov     r10d, [rsi+sfxinfo.priority]
        xor     edx, edx
.l2:    cmp     edx, r9d
        jge     .none
        mov     eax, edx
        shl     rax, 6
        add     rax, r8
        mov     ecx, [rax+s_chan.sfxinfo]
        cmp     [rcx+sfxinfo.priority], r10d
        jge     .stop
        inc     edx
        jmp     .l2
.stop:  mov     dword [rax+s_chan.active], 0
        mov     dword [rax+s_chan.sfxinfo], 0
.take:  mov     [rax+s_chan.sfxinfo], esi
        mov     [rax+s_chan.origin], edi
        mov     eax, edx
        ret
.none:  mov     eax, -1
        ret

; ---------------------------------------------------------------------
; s_sx_adjust(rdi = listener mobj, rsi = source) -> eax audible, edx vol, ecx sep
; (S_AdjustSoundParams)
; ---------------------------------------------------------------------
s_sx_adjust:
        push    rbx
        push    r12
        push    r13
        push    r14
        mov     rbx, rdi
        mov     r12, rsi
        mov     eax, [rbx+mobj.x]
        sub     eax, [r12+mobj.x]
        cdq
        xor     eax, edx
        sub     eax, edx                ; adx
        mov     ecx, [rbx+mobj.y]
        sub     ecx, [r12+mobj.y]
        mov     r8d, ecx
        sar     r8d, 31
        xor     ecx, r8d
        sub     ecx, r8d                ; ady
        mov     r13d, eax
        add     r13d, ecx
        cmp     eax, ecx
        jl      .amin
        mov     eax, ecx
.amin:  sar     eax, 1
        sub     r13d, eax               ; approx_dist
        cmp     dword [gamemap], 8
        je      .near
        cmp     r13d, S_CLIPPING_DIST
        jg      .silent
.near:  mov     edi, [rbx+mobj.x]
        mov     esi, [rbx+mobj.y]
        mov     edx, [r12+mobj.x]
        mov     ecx, [r12+mobj.y]
        call    R_PointToAngle2
        mov     edx, [rbx+mobj.angle]
        cmp     eax, edx
        jbe     .a2
        sub     eax, edx
        jmp     .a3
.a2:    not     edx
        add     eax, edx
.a3:    shr     eax, ANGLETOFINESHIFT
        mov     eax, [finesine+rax*4]
        imul    eax, eax, 96
        sar     eax, 16
        mov     r14d, S_NORM_SEP
        sub     r14d, eax               ; sep
        call    s_sx_vol
        cmp     r13d, S_CLOSE_DIST
        jl      .vdone
        mov     ecx, S_CLIPPING_DIST
        cmp     dword [gamemap], 8
        jne     .far
        cmp     r13d, ecx
        jle     .m8
        mov     r13d, ecx
.m8:    sub     ecx, r13d
        sar     ecx, 16
        sub     eax, 15
        imul    eax, ecx
        cdq
        mov     ecx, S_ATTENUATOR
        idiv    ecx
        add     eax, 15
        jmp     .vdone
.far:   sub     ecx, r13d
        sar     ecx, 16
        imul    eax, ecx
        cdq
        mov     ecx, S_ATTENUATOR
        idiv    ecx
.vdone: mov     edx, eax
        mov     ecx, r14d
        xor     eax, eax
        test    edx, edx
        setg    al
        jmp     .out
.silent:
        xor     eax, eax
        xor     edx, edx
        mov     ecx, S_NORM_SEP
.out:   pop     r14
        pop     r13
        pop     r12
        pop     rbx
        ret

; rax = listener mobj (players[consoleplayer].mo), may be 0
s_sx_listener:
        mov     eax, [consoleplayer]
        imul    eax, eax, player_size
        mov     eax, [players+rax+player.mo]
        ret

; ---------------------------------------------------------------------
; S_StartSound(rdi = origin or 0, esi = sfx_id)
; ---------------------------------------------------------------------
S_StartSound:
        mov     eax, [snd_SfxVolume]
        shl     eax, 3
        mov     edx, eax
        ; fall through

; S_StartSoundAtVolume(rdi = origin, esi = sfx_id, edx = volume)
S_StartSoundAtVolume:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        push    r15
        mov     r12d, edi               ; origin
        mov     r13d, esi               ; sfx id
        mov     r14d, edx               ; volume
        cmp     esi, 1
        jl      .bad
        cmp     esi, NUMSFX
        jg      .bad
        lea     rbx, [s_sx_sfx109]
        je      .h
        mov     eax, esi
        shl     eax, 5
        lea     rbx, [S_sfx+rax]
.h:     mov     eax, [rbx+sfxinfo.link]
        test    eax, eax
        jle     .nolink
        add     r14d, [rbx+sfxinfo.volume]
        cmp     r14d, 1
        jl      .ret
        call    s_sx_vol
        cmp     r14d, eax
        jle     .nolink
        mov     r14d, eax
.nolink:
        mov     ebp, S_NORM_SEP
        call    s_sx_listener
        mov     r15d, eax
        test    r12d, r12d
        jz      .center
        cmp     r12d, r15d
        je      .center
        test    r15d, r15d
        jz      .center
        mov     edi, r15d
        mov     esi, r12d
        call    s_sx_adjust
        mov     r14d, edx
        mov     ebp, ecx
        mov     ecx, [r12+mobj.x]
        cmp     ecx, [r15+mobj.x]
        jne     .rc
        mov     ecx, [r12+mobj.y]
        cmp     ecx, [r15+mobj.y]
        jne     .rc
        mov     ebp, S_NORM_SEP
.rc:    test    eax, eax
        jz      .ret
.center:
        ; display draw for the (never applied) pitch variation
        cmp     r13d, S_SFX_ITEMUP
        je      .nodraw
        cmp     r13d, S_SFX_TINK
        je      .nodraw
        call    M_Random
.nodraw:
        mov     edi, r12d
        call    S_StopSound
        mov     edi, r12d
        mov     rsi, rbx
        call    s_sx_getchannel
        test    eax, eax
        js      .ret
        mov     r15d, eax               ; cnum
        ; lump lookup
        mov     eax, [rbx+sfxinfo.lumpnum]
        cmp     eax, -1
        jne     .havelump
        cmp     dword [s_sx_nosfx_f], 0
        jne     .havelump
        mov     rsi, rbx
        mov     eax, [rbx+sfxinfo.link]
        test    eax, eax
        jle     .nm
        shl     eax, 5
        lea     rsi, [S_sfx+rax]
.nm:    lea     rdi, [s_sx_name]
        mov     word [rdi], 'ds'
        xor     ecx, ecx
.cp:    mov     al, [rsi+rcx]
        mov     [rdi+rcx+2], al
        test    al, al
        jz      .cpd
        inc     ecx
        cmp     ecx, 6
        jb      .cp
        mov     byte [rdi+rcx+2], 0
.cpd:   call    W_GetNumForName
        mov     [rbx+sfxinfo.lumpnum], eax
.havelump:
        ; usefulness
        mov     ecx, [rbx+sfxinfo.usefulness]
        lea     edx, [rcx+1]
        test    ecx, ecx
        jns     .u
        mov     edx, 1
.u:     mov     [rbx+sfxinfo.usefulness], edx
        mov     edi, r15d
        mov     esi, eax
        cmp     dword [s_sx_nosfx_f], 0
        je      .st
        mov     esi, -1
.st:    mov     edx, r14d
        mov     ecx, ebp
        call    s_hw_start
.ret:   pop     r15
        pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret
.bad:   lea     rdi, [s_sx_badsfx]
        call    I_Error

; ---------------------------------------------------------------------
; S_UpdateSounds(rdi = listener mobj)
; ---------------------------------------------------------------------
S_UpdateSounds:
        push    rbx
        push    rbp
        push    r12
        push    r13
        push    r14
        mov     r12d, edi
        xor     ebp, ebp
.l:     cmp     ebp, [s_sx_numch]
        jge     .done
        mov     ebx, ebp
        shl     ebx, 6
        add     ebx, [s_sx_channels]
        mov     r13d, [rbx+s_chan.sfxinfo]
        test    r13d, r13d
        jz      .next
        cmp     dword [rbx+s_chan.active], 0
        je      .stop
        call    s_sx_vol
        mov     r14d, eax
        mov     ecx, [r13+sfxinfo.link]
        test    ecx, ecx
        jle     .nl
        add     r14d, [r13+sfxinfo.volume]
        cmp     r14d, 1
        jl      .stop
        cmp     r14d, eax
        jle     .nl
        mov     r14d, eax
.nl:    mov     esi, [rbx+s_chan.origin]
        test    esi, esi
        jz      .next
        cmp     esi, r12d
        je      .next
        test    r12d, r12d
        jz      .next
        mov     edi, r12d
        call    s_sx_adjust
        test    eax, eax
        jz      .stop
        mov     edi, edx
        mov     esi, ecx
        mov     rdx, rbx
        call    s_hw_setparams
        jmp     .next
.stop:  mov     edi, ebp
        call    S_StopChannel
.next:  inc     ebp
        jmp     .l
.done:  pop     r14
        pop     r13
        pop     r12
        pop     rbp
        pop     rbx
        ret

; ---------------------------------------------------------------------
; S_Start: level start
; ---------------------------------------------------------------------
S_Start:
        push    rbx
        xor     ebx, ebx
.l:     cmp     ebx, [s_sx_numch]
        jge     .d
        mov     edi, ebx
        call    S_StopChannel
        inc     ebx
        jmp     .l
.d:     mov     dword [mus_paused], 0
        mov     eax, [gamemap]
        cmp     dword [gamemode], commercial
        jne     .doom
        add     eax, S_MUS_RUNNIN-1
        jmp     .go
.doom:  mov     ecx, [gameepisode]
        cmp     ecx, 4
        jge     .ep4
        dec     ecx
        imul    ecx, ecx, 9
        add     eax, ecx                ; 1 + (ep-1)*9 + map-1
        jmp     .go
.ep4:   dec     eax
        cmp     eax, 8
        ja      .bad
        mov     eax, [s_sx_spmus+rax*4]
.go:    mov     edi, eax
        mov     esi, 1
        call    S_ChangeMusic
        pop     rbx
        ret
.bad:   lea     rdi, [s_sx_badmus]
        call    I_Error

; S_StartMusic(edi = music id)
S_StartMusic:
        xor     esi, esi
        ; fall through

; ---------------------------------------------------------------------
; S_ChangeMusic(edi = musicnum, esi = looping)
; ---------------------------------------------------------------------
S_ChangeMusic:
        push    rbx
        push    r12
        push    r13
        mov     ebx, edi
        mov     r12d, esi
        cmp     ebx, S_MUS_INTRO
        jne     .chk
        lea     rdi, [s_sx_introa]
        call    W_CheckNumForName
        test    eax, eax
        js      .chk
        mov     ebx, S_MUS_INTROA
.chk:   cmp     ebx, 1
        jl      .bad
        cmp     ebx, S_NUMMUSIC
        jge     .bad
        cmp     [mus_playing], ebx
        je      .ret
        call    S_StopMusic
        lea     rdi, [s_sx_name]
        mov     word [rdi], 'd_'
        mov     rax, [S_music+rbx*8]
        mov     [rdi+2], rax
        mov     byte [rdi+10], 0
        call    W_GetNumForName
        mov     r13d, eax
        mov     edi, eax
        call    W_CacheLumpNum
        push    rax
        mov     edi, r13d
        call    W_LumpLength
        mov     esi, eax
        pop     rdi
        mov     edx, r12d
        cmp     dword [s_sx_nomus_f], 0
        jne     .np
        call    s_mus_play
.np:    mov     [mus_playing], ebx
.ret:   pop     r13
        pop     r12
        pop     rbx
        ret
.bad:   lea     rdi, [s_sx_badmus]
        call    I_Error

; S_StopMusic
S_StopMusic:
        cmp     dword [mus_playing], 0
        je      .r
        cmp     dword [mus_paused], 0
        je      .s
        call    s_mus_resume
.s:     call    s_mus_stop
        mov     dword [mus_playing], 0
.r:     ret

; S_PauseSound: pauses the music only
S_PauseSound:
        cmp     dword [mus_playing], 0
        je      .r
        cmp     dword [mus_paused], 0
        jne     .r
        call    s_mus_pause
        mov     dword [mus_paused], 1
.r:     ret

; S_ResumeSound
S_ResumeSound:
        cmp     dword [mus_playing], 0
        je      .r
        cmp     dword [mus_paused], 0
        je      .r
        call    s_mus_resume
        mov     dword [mus_paused], 0
.r:     ret

; i_sound.c entry points that callers may use; mixing is interrupt driven
I_UpdateSound:
I_SubmitSound:
I_ShutdownSound:
        ret
I_ShutdownMusic:
        jmp     s_mus_stop
