; ===========================================================================
; s_sound.asm - sound channels and music logic (s_sound.c), spec 11 §2-§5,
; plus the output: DP* lumps on the PC speaker (PIT channel 2, port 0x61),
; driven from timer_hook (1 kHz). Music is silent (synthesizer is free).
; ===========================================================================
section .text

%define MAXCHANNELS 32
%define S_CLIPPING_DIST (1200*FRACUNIT)
%define S_CLOSE_DIST    (200*FRACUNIT)
%define NORM_SEP 128

struc channel_t
  .sfx    resd 1
  .origin resd 1
  .endms  resd 1
  .pad    resd 1
endstruc

; S_Init(sfxVolume 0..127, musicVolume 0..127)
FUNC S_Init
    push dword [esp+4]
    call S_SetSfxVolume
    add esp, 4
    push dword [esp+8]
    call S_SetMusicVolume
    add esp, 4
    mov eax, [numChannels]
    cmp eax, 1
    jge .a
    mov eax, 1
.a: cmp eax, MAXCHANNELS
    jle .b
    mov eax, MAXCHANNELS
.b: mov [s_numch], eax
    mov dword [s_mus_paused], 0
    mov dword [timer_hook], s_spk_tick
    ret

; s_stopchannel: ecx = channel number
s_stopchannel:
    mov eax, ecx
    shl eax, 4
    mov dword [s_channels + eax + channel_t.sfx], 0
    cmp ecx, [s_spk_chan]
    jne .r
    call s_spk_stop
.r: ret

; S_Start() - level start: stop all sounds, level music (11 §4, §5.2)
FUNC S_Start
    push ebx
    xor ebx, ebx
.l: mov eax, ebx
    shl eax, 4
    cmp dword [s_channels + eax + channel_t.sfx], 0
    je .n
    mov ecx, ebx
    call s_stopchannel
.n: inc ebx
    cmp ebx, MAXCHANNELS
    jb .l
    mov dword [s_mus_paused], 0
    cmp dword [gamemode], commercial
    jne .d1
    mov eax, [gamemap]
    add eax, mus_runnin-1
    jmp .go
.d1: mov eax, [gameepisode]
    cmp eax, 4
    jge .e4
    dec eax
    imul eax, 9
    add eax, [gamemap]
    add eax, mus_e1m1-1
    jmp .go
.e4: mov eax, [gamemap]
    mov eax, [s_spmus + eax*4 - 4]
.go:
    ccall S_ChangeMusic, eax, 1
    pop ebx
    ret

; s_adjust: esi = listener, edi = source -> eax = volume (0 = not audible), edx = sep
s_adjust:
    push ebx
    mov eax, [esi+mobj_t.x]
    sub eax, [edi+mobj_t.x]
    mov ecx, [esi+mobj_t.y]
    sub ecx, [edi+mobj_t.y]
    ccall P_AproxDistance, eax, ecx
    mov ebx, eax                    ; dist
    cmp dword [gamemap], 8
    je .m8
    cmp ebx, S_CLIPPING_DIST
    jg .no
.m8:
    ccall R_PointToAngle2, dword [esi+mobj_t.x], dword [esi+mobj_t.y], dword [edi+mobj_t.x], dword [edi+mobj_t.y]
    mov ecx, [esi+mobj_t.angle]
    cmp eax, ecx
    jbe .le
    sub eax, ecx
    jmp .an
.le: add eax, 0xffffffff
    sub eax, ecx
.an: shr eax, ANGLETOFINESHIFT
    mov eax, [finesine + eax*4]
    mov ecx, 96*FRACUNIT
    imul ecx
    shrd eax, edx, 16
    sar eax, FRACBITS
    mov edx, NORM_SEP
    sub edx, eax
    push edx
    cmp ebx, S_CLOSE_DIST
    jge .far
    mov eax, [s_sfxvol]
    jmp .vol
.far:
    cmp dword [gamemap], 8
    jne .norm
    cmp ebx, S_CLIPPING_DIST
    jle .m8b
    mov ebx, S_CLIPPING_DIST
.m8b:
    mov eax, S_CLIPPING_DIST
    sub eax, ebx
    sar eax, FRACBITS
    mov ecx, [s_sfxvol]
    sub ecx, 15
    imul eax, ecx
    cdq
    mov ecx, 1000
    idiv ecx
    add eax, 15
    jmp .vol
.norm:
    mov eax, S_CLIPPING_DIST
    sub eax, ebx
    sar eax, FRACBITS
    imul eax, [s_sfxvol]
    cdq
    mov ecx, 1000
    idiv ecx
.vol:
    pop edx
    test eax, eax
    jg .r
.no: xor eax, eax
    mov edx, NORM_SEP
.r: pop ebx
    ret

FUNC S_StartSound
    push dword [s_sfxvol]
    push dword [esp+12]
    push dword [esp+12]
    call S_StartSoundAtVolume
    add esp, 12
    ret

; S_StartSoundAtVolume(origin, sfx_id, volume) - 11 §3
FUNC S_StartSoundAtVolume
    PROLOGUE 4
    mov ebx, [ebp+12]
    cmp ebx, 1
    jl .bad
    cmp ebx, NUMSFX
    jle .ok
.bad:
    push ebx
    push s_s_badsfx
    call I_Error
.ok:
    imul edi, ebx, sfxinfo_t_size
    add edi, S_sfx                  ; edi = sfx
    mov eax, [ebp+16]
    cmp dword [edi+sfxinfo_t.link], 0
    je .nolink
    add eax, [edi+sfxinfo_t.volume]
    cmp eax, 1
    jl .ret
    cmp eax, [s_sfxvol]
    jle .nolink
    mov eax, [s_sfxvol]
.nolink:
    mov [ebp-4], eax
    ; audibility
    mov eax, [ebp+8]
    test eax, eax
    jz .aud
    mov esi, [consoleplayer]
    imul esi, player_t_size
    mov esi, [players + esi + player_t.mo]
    test esi, esi
    jz .aud
    cmp eax, esi
    je .aud
    push edi
    mov edi, eax
    call s_adjust
    pop edi
    test eax, eax
    jz .ret
    mov [ebp-4], eax
.aud:
    ; one display draw, except itemup and tink (11 §3 step 4)
    cmp ebx, sfx_itemup
    je .nodraw
    cmp ebx, sfx_tink
    je .nodraw
    call M_Random
.nodraw:
    push dword [ebp+8]
    call S_StopSound
    add esp, 4
    ; choose a channel
    mov esi, [ebp+8]
    xor ecx, ecx
.c1: cmp ecx, [s_numch]
    jge .full
    mov eax, ecx
    shl eax, 4
    cmp dword [s_channels + eax + channel_t.sfx], 0
    je .got
    test esi, esi
    jz .c1n
    cmp [s_channels + eax + channel_t.origin], esi
    jne .c1n
    call s_stopchannel
    jmp .got
.c1n: inc ecx
    jmp .c1
.full:
    xor ecx, ecx
    mov edx, [edi+sfxinfo_t.priority]
.c2: cmp ecx, [s_numch]
    jge .ret
    mov eax, ecx
    shl eax, 4
    mov eax, [s_channels + eax + channel_t.sfx]
    cmp [eax+sfxinfo_t.priority], edx
    jge .stop2
    inc ecx
    jmp .c2
.stop2:
    push ecx
    call s_stopchannel
    pop ecx
.got:
    mov eax, ecx
    shl eax, 4
    mov [s_channels + eax + channel_t.sfx], edi
    mov [s_channels + eax + channel_t.origin], esi
    push ecx
    push eax
    call s_soundlength               ; eax = ms
    mov ebx, eax
    call I_GetMs
    add eax, ebx
    pop edx
    mov [s_channels + edx + channel_t.endms], eax
    pop ecx
    call s_spk_start
.ret:
    EPILOGUE

; s_soundlength: edi = sfx -> eax = duration in ms (0 for an invalid lump)
s_soundlength:
    push esi
    mov esi, edi
    mov eax, [esi+sfxinfo_t.link]
    test eax, eax
    jz .nl
    mov esi, eax
.nl:
    mov eax, [esi+sfxinfo_t.lumpnum]
    cmp eax, -1
    jne .have
    ccall M_Sprintf, s_namebuf, s_s_ds, dword [esi+sfxinfo_t.name]
    ccall W_GetNumForName, s_namebuf
    mov [esi+sfxinfo_t.lumpnum], eax
.have:
    push eax
    call W_LumpLength
    mov ecx, eax
    call W_CacheLumpNum
    add esp, 4
    cmp ecx, 8
    jl .inv
    cmp word [eax], 3
    jne .inv
    mov edx, [eax+4]
    sub ecx, 8
    cmp edx, ecx
    ja .inv
    cmp edx, 48
    jle .inv
    movzx ecx, word [eax+2]
    test ecx, ecx
    jz .inv
    lea eax, [edx-32]
    imul eax, 1000
    xor edx, edx
    div ecx
    pop esi
    ret
.inv:
    xor eax, eax
    pop esi
    ret

; S_StopSound(origin) - stops the sound on the lowest channel of this source
FUNC S_StopSound
    mov edx, [esp+4]
    xor ecx, ecx
.l: cmp ecx, [s_numch]
    jge .r
    mov eax, ecx
    shl eax, 4
    cmp dword [s_channels + eax + channel_t.sfx], 0
    je .n
    cmp [s_channels + eax + channel_t.origin], edx
    jne .n
    call s_stopchannel
    ret
.n: inc ecx
    jmp .l
.r: ret

; S_UpdateSounds(mobj_t *listener) - 11 §4
FUNC S_UpdateSounds
    PROLOGUE
    call I_GetMs
    mov [s_now], eax
    xor ebx, ebx
.l: cmp ebx, [s_numch]
    jge .d
    mov eax, ebx
    shl eax, 4
    mov edi, [s_channels + eax + channel_t.sfx]
    test edi, edi
    jz .n
    mov ecx, [s_now]
    cmp ecx, [s_channels + eax + channel_t.endms]
    jge .stop
    mov ecx, [s_sfxvol]
    cmp dword [edi+sfxinfo_t.link], 0
    je .nl
    add ecx, [edi+sfxinfo_t.volume]
    cmp ecx, 1
    jl .stop
.nl:
    mov edi, [s_channels + eax + channel_t.origin]
    test edi, edi
    jz .n
    mov esi, [ebp+8]
    test esi, esi
    jz .n
    cmp edi, esi
    je .n
    call s_adjust
    test eax, eax
    jnz .n
.stop:
    mov ecx, ebx
    call s_stopchannel
.n: inc ebx
    jmp .l
.d: EPILOGUE

; ---- music (11 §5): logic only, no synthesizer
FUNC S_StartMusic
    push 0
    push dword [esp+8]
    call S_ChangeMusic
    add esp, 8
    ret

FUNC S_ChangeMusic
    push ebx
    mov ebx, [esp+8]
    cmp ebx, 1
    jl .bad
    cmp ebx, NUMMUSIC
    jl .ok
.bad:
    push ebx
    push s_s_badmus
    call I_Error
.ok:
    cmp ebx, [s_mus_playing]
    je .r
    call S_StopMusic
    imul eax, ebx, musicinfo_t_size
    ccall M_Sprintf, s_namebuf, s_s_d, dword [S_music + eax + musicinfo_t.name]
    ccall W_GetNumForName, s_namebuf
    imul ecx, ebx, musicinfo_t_size
    mov [S_music + ecx + musicinfo_t.lumpnum], eax
    mov [s_mus_playing], ebx
    mov eax, [esp+12]
    mov [s_mus_looping], eax
.r: pop ebx
    ret

FUNC S_StopMusic
    mov dword [s_mus_playing], 0
    mov dword [s_mus_paused], 0
    ret

FUNC S_PauseSound
    cmp dword [s_mus_playing], 0
    je .r
    mov dword [s_mus_paused], 1
.r: ret

FUNC S_ResumeSound
    cmp dword [s_mus_playing], 0
    je .r
    mov dword [s_mus_paused], 0
.r: ret

FUNC S_SetMusicVolume
    mov eax, [esp+4]
    cmp eax, 127
    ja .bad
    mov [s_musvol], eax
    ret
.bad:
    push eax
    push s_s_badmvol
    call I_Error

FUNC S_SetSfxVolume
    mov eax, [esp+4]
    cmp eax, 127
    ja .bad
    mov [s_sfxvol], eax
    ret
.bad:
    push eax
    push s_s_badsvol
    call I_Error

; ---- PC speaker output ----------------------------------------------------
; s_spk_start: ecx = channel, edi = sfx. Plays its DP lump if the speaker is
; idle or the new sound is at least as important.
s_spk_start:
    cmp dword [s_sfxvol], 0
    je .r
    cmp dword [s_spk_ptr], 0
    je .go
    mov eax, [edi+sfxinfo_t.priority]
    cmp eax, [s_spk_prio]
    jg .r
.go:
    push ecx
    mov eax, edi
    cmp dword [eax+sfxinfo_t.link], 0
    je .nl
    mov eax, [eax+sfxinfo_t.link]
.nl:
    ccall M_Sprintf, s_namebuf, s_s_dp, dword [eax+sfxinfo_t.name]
    ccall W_CheckNumForName, s_namebuf
    pop ecx
    cmp eax, 0
    jl .r
    push ecx
    push eax
    call W_LumpLength
    mov edx, eax
    call W_CacheLumpNum
    add esp, 4
    pop ecx
    cmp edx, 4
    jb .r
    movzx edx, word [eax+2]
    add edx, 4
    add edx, eax
    add eax, 4
    cli
    mov [s_spk_ptr], eax
    mov [s_spk_end], edx
    mov dword [s_spk_acc], 1000-140
    mov [s_spk_chan], ecx
    mov eax, [edi+sfxinfo_t.priority]
    mov [s_spk_prio], eax
    sti
.r: ret

s_spk_stop:
    cli
    mov dword [s_spk_ptr], 0
    mov dword [s_spk_chan], -1
    in al, 0x61
    and al, 0xfc
    out 0x61, al
    sti
    ret

; timer_hook: called every ms from IRQ0 (interrupts off). 140 tones per second.
s_spk_tick:
    mov esi, [s_spk_ptr]
    test esi, esi
    jz .r
    add dword [s_spk_acc], 140
    cmp dword [s_spk_acc], 1000
    jb .r
    sub dword [s_spk_acc], 1000
    cmp esi, [s_spk_end]
    jae .end
    movzx eax, byte [esi]
    inc esi
    mov [s_spk_ptr], esi
    and eax, 127
    jz .quiet
    movzx ecx, word [s_spk_div + eax*2]
    mov al, 0xb6
    out 0x43, al
    mov al, cl
    out 0x42, al
    mov al, ch
    out 0x42, al
    in al, 0x61
    or al, 3
    out 0x61, al
    ret
.end:
    mov dword [s_spk_ptr], 0
    mov dword [s_spk_chan], -1
.quiet:
    in al, 0x61
    and al, 0xfc
    out 0x61, al
.r: ret

section .data
align 4
s_spmus: dd mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9
s_spk_chan: dd -1
; PIT divisors for the 128 tone values of DP lumps
s_spk_div:
    dw 0
    dw 6818, 6628, 6449, 6279, 6087, 5906, 5736, 5575, 5423, 5279, 5120, 4971, 4830, 4697, 4554, 4435
    dw 4307, 4186, 4058, 3950, 3836, 3728, 3615, 3519, 3418, 3323, 3224, 3131, 3043, 2960, 2875, 2794
    dw 2711, 2633, 2560, 2485, 2415, 2348, 2281, 2213, 2153, 2089, 2032, 1975, 1918, 1864, 1810, 1757
    dw 1709, 1659, 1612, 1565, 1521, 1478, 1435, 1395, 1355, 1316, 1280, 1242, 1207, 1173, 1140, 1107
    dw 1075, 1045, 1015, 986, 959, 931, 905, 879, 854, 829, 806, 783, 760, 739, 718, 697
    dw 677, 658, 640, 621, 604, 586, 570, 553, 538, 522, 507, 493, 479, 465, 452, 439
    dw 427, 415, 403, 391, 380, 369, 359, 348, 339, 329, 319, 310, 302, 293, 285, 276
    dw 269, 261, 253, 246, 239, 232, 226, 219, 213, 207, 201, 195, 190, 184, 179
s_s_badsfx:  db "Bad sfx #: %d", 0
s_s_badmus:  db "Bad music number %d", 0
s_s_badmvol: db "Attempt to set music volume at %d", 0
s_s_badsvol: db "Attempt to set sfx volume at %d", 0
s_s_ds: db "ds%s", 0
s_s_dp: db "dp%s", 0
s_s_d:  db "d_%s", 0

section .bss
alignb 4
s_channels: resb MAXCHANNELS*channel_t_size
s_numch:       resd 1
s_sfxvol:      resd 1
s_musvol:      resd 1
s_mus_playing: resd 1
s_mus_looping: resd 1
s_mus_paused:  resd 1
s_now:         resd 1
s_spk_ptr:  resd 1
s_spk_end:  resd 1
s_spk_acc:  resd 1
s_spk_prio: resd 1
s_namebuf:  resb 16
section .text
