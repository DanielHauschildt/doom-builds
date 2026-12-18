# s_sound.s - sound and music logic (spec chapter 11).
# Channels, audibility, volume and direction, display draws, source replacement,
# channel stealing, per-picture update, level music selection, pause and volumes.
# Output (mixer, device, music synthesizer) is in i_sound.s.
.include "defs.inc"

.equ S_CLIPPING_DIST, 1200*FRACUNIT
.equ S_CLOSE_DIST, 200*FRACUNIT
.equ S_ATTENUATOR, 1000
.equ NORM_SEP, 128
.equ S_MAXCHANNELS, 32
# channel entry (16 bytes)
.equ CH_SFX, 0          # w  sound number, 0 = free
.equ CH_ORIGIN, 8       # d  source (0 = nowhere)
.equ SIZEOF_CH, 16

.section .data
.balign 4
.globl snd_SfxVolume
snd_SfxVolume:   .word 8
.globl snd_MusicVolume
snd_MusicVolume: .word 8
.globl snd_channels
snd_channels:    .word 8
s_numchan:       .word 8
mus_playing:     .word 0        # music number playing, 0 = none
mus_paused:      .word 0

.section .bss
.balign 8
s_chan:    .space SIZEOF_CH*S_MAXCHANNELS
s_sfxlump: .space 4*NUMSFX      # -2 = not looked up yet, -1 = missing, else lump number
s_name:    .space 16

.section .rodata
s_badsfx:   .asciz "Bad sfx #: %d"
s_badmus:   .asciz "Bad music number %d"
s_badvol:   .asciz "Attempt to set volume at %d"
s_nolump:   .asciz "S_StartSound: sound lump ds%s missing"
# Doom 1 episode 4 music (E4M1..E4M9)
s_spmus:
    .byte MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9

.section .text

# s_normvol(a0 = volume) -> a0 = setting 0..15.  Accepts the menu setting
# (0..15) or the setting times 8 (16..127, as passed by the original D_DoomMain).
s_normvol:
    bltz a0, 1f
    li t0, 127
    bgt a0, t0, 1f
    li t0, 15
    ble a0, t0, 2f
    srliw a0, a0, 3
2:  ret
1:  mv a1, a0
    la a0, s_badvol
    call I_Error

# S_Init(a0 = sfx volume, a1 = music volume)
.globl S_Init
S_Init:
    FENTER 2
    mv s1, a1
    call s_normvol
    la t0, snd_SfxVolume
    sw a0, 0(t0)
    call I_InitSound
    mv a0, s1
    call S_SetMusicVolume
    # number of channels: 1..32
    la t0, snd_channels
    lw t1, 0(t0)
    bgtz t1, 1f
    li t1, 1
1:  li t2, S_MAXCHANNELS
    ble t1, t2, 2f
    mv t1, t2
2:  la t0, s_numchan
    sw t1, 0(t0)
    la a0, s_chan
    li a1, 0
    li a2, SIZEOF_CH*S_MAXCHANNELS
    call memset
    la t0, s_sfxlump
    li t1, NUMSFX
    li t2, -2
3:  sw t2, 0(t0)
    addi t0, t0, 4
    addi t1, t1, -1
    bnez t1, 3b
    la t0, mus_paused
    sw zero, 0(t0)
    la t0, mus_playing
    sw zero, 0(t0)
    FLEAVE 2

# S_SetSfxVolume(a0 = volume)
.globl S_SetSfxVolume
S_SetSfxVolume:
    FENTER 0
    call s_normvol
    la t0, snd_SfxVolume
    sw a0, 0(t0)
    FLEAVE 0

# S_SetMusicVolume(a0 = volume)
.globl S_SetMusicVolume
S_SetMusicVolume:
    FENTER 0
    call s_normvol
    la t0, snd_MusicVolume
    sw a0, 0(t0)
    slliw a0, a0, 3
    call I_SetMusicVolume
    FLEAVE 0

# s_stopchannel(a0 = channel number)
s_stopchannel:
    FENTER 1
    la t0, s_chan
    slli t1, a0, 4
    add s0, t0, t1
    lw t1, CH_SFX(s0)
    beqz t1, 1f
    call I_StopSound
    sw zero, CH_SFX(s0)
1:  FLEAVE 1

# S_StopSound(a0 = origin): stops the sound on the lowest channel from that source
.globl S_StopSound
S_StopSound:
    la t0, s_chan
    la t1, s_numchan
    lw t1, 0(t1)
    li t2, 0
1:  bge t2, t1, 9f
    lw t3, CH_SFX(t0)
    beqz t3, 2f
    ld t4, CH_ORIGIN(t0)
    bne t4, a0, 2f
    mv a0, t2
    j s_stopchannel
2:  addi t0, t0, SIZEOF_CH
    addi t2, t2, 1
    j 1b
9:  ret

# s_adjust(a0 = listener, a1 = source) -> a0 = audible, a1 = volume, a2 = direction
s_adjust:
    FENTER 5
    mv s0, a0
    mv s1, a1
    lw t0, MO_X(s0)
    lw t1, MO_X(s1)
    subw t0, t0, t1
    sraiw t2, t0, 31
    xor t0, t0, t2
    subw t0, t0, t2             # adx
    lw t1, MO_Y(s0)
    lw t3, MO_Y(s1)
    subw t1, t1, t3
    sraiw t2, t1, 31
    xor t1, t1, t2
    subw t1, t1, t2             # ady
    mv t2, t1
    bge t0, t1, 1f
    mv t2, t0                   # smaller
1:  addw t3, t0, t1
    sraiw t2, t2, 1
    subw s2, t3, t2             # approx distance
    la t0, gamemap
    lw s4, 0(t0)
    li t1, 8
    beq s4, t1, 2f
    li t0, S_CLIPPING_DIST
    ble s2, t0, 2f
    li a0, 0
    li a1, 0
    li a2, NORM_SEP
    j 9f
2:  lw a0, MO_X(s0)
    lw a1, MO_Y(s0)
    lw a2, MO_X(s1)
    lw a3, MO_Y(s1)
    call R_PointToAngle2
    lw t0, MO_ANGLE(s0)
    bgtu a0, t0, 3f
    subw a0, a0, t0
    addiw a0, a0, -1
    j 4f
3:  subw a0, a0, t0
4:  srliw a0, a0, ANGLETOFINESHIFT
    slli a0, a0, 2
    la t1, finesine
    add t1, t1, a0
    lw t1, 0(t1)
    li t2, 96*FRACUNIT
    mul t1, t1, t2
    srai t1, t1, 16
    sext.w t1, t1
    sraiw t1, t1, FRACBITS
    li t2, NORM_SEP
    subw s3, t2, t1             # direction
    la t0, snd_SfxVolume
    lw t0, 0(t0)
    slliw t0, t0, 3             # V
    li t1, S_CLOSE_DIST
    bge s2, t1, 5f
    mv a1, t0
    j 8f
5:  li t1, S_CLIPPING_DIST
    li t2, 8
    bne s4, t2, 6f
    ble s2, t1, 7f
    mv s2, t1
7:  subw t3, t1, s2
    sraiw t3, t3, FRACBITS
    addiw t0, t0, -15
    mulw t0, t0, t3
    li t2, S_ATTENUATOR
    divw t0, t0, t2
    addiw a1, t0, 15
    j 8f
6:  subw t3, t1, s2
    sraiw t3, t3, FRACBITS
    mulw t0, t0, t3
    li t2, S_ATTENUATOR
    divw a1, t0, t2
8:  sgt a0, a1, zero
    mv a2, s3
9:  FLEAVE 5

# s_lumpfor(a0 = sfx number) -> a0 = lump number or -1 (uses the linked sound's lump)
s_lumpfor:
    FENTER 3
    la t0, sfxinfo
    slli t1, a0, 5
    add t0, t0, t1
    lw t1, SFX_LINK(t0)
    bltz t1, 1f
    mv a0, t1
1:  mv s0, a0
    la t0, s_sfxlump
    slli t1, s0, 2
    add s1, t0, t1
    lw a0, 0(s1)
    li t0, -2
    bne a0, t0, 9f
    # build "ds" + name
    la t0, sfxinfo
    slli t1, s0, 5
    add s2, t0, t1
    ld t2, SFX_NAMEPTR(s2)
    la t3, s_name
    li t4, 'd'
    sb t4, 0(t3)
    li t4, 's'
    sb t4, 1(t3)
    addi t3, t3, 2
    li t5, 6
2:  lbu t4, 0(t2)
    sb t4, 0(t3)
    beqz t4, 3f
    addi t2, t2, 1
    addi t3, t3, 1
    addi t5, t5, -1
    bnez t5, 2b
    sb zero, 0(t3)
3:  la a0, s_name
    call W_CheckNumForName
    sw a0, 0(s1)
    bgez a0, 4f
    call I_SfxEnabled
    beqz a0, 5f
    ld a1, SFX_NAMEPTR(s2)
    la a0, s_nolump
    call I_Error
5:  li a0, -1
    j 9f
4:  mv s0, a0
    call W_CacheLumpNum
    sd a0, SFX_DATA(s2)
    mv a0, s0
9:  FLEAVE 3

# S_StartSound(a0 = origin or 0, a1 = sound number)
.globl S_StartSound
S_StartSound:
    FENTER 8
    mv s0, a0
    mv s1, a1
    li t0, 1
    blt s1, t0, 90f
    li t0, NUMSFX
    bgt s1, t0, 90f
    beq s1, t0, 99f             # 109: no such entry, nothing to play
    la t0, sfxinfo
    slli t1, s1, 5
    add s2, t0, t1              # sfxinfo entry
    la t0, snd_SfxVolume
    lw s7, 0(t0)
    slliw s7, s7, 3             # V
    mv s3, s7                   # volume
    lw t1, SFX_LINK(s2)
    bltz t1, 1f
    lw t2, SFX_VOLUME(s2)
    addw s3, s3, t2
    blez s3, 99f
    ble s3, s7, 1f
    mv s3, s7
1:  li s4, NORM_SEP
    la t0, consoleplayer
    lw t0, 0(t0)
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la t1, players
    add t0, t0, t1
    ld s5, PL_MO(t0)            # listener
    beqz s0, 2f
    beq s0, s5, 2f
    beqz s5, 2f
    mv a0, s5
    mv a1, s0
    call s_adjust
    mv s3, a1
    mv s4, a2
    lw t0, MO_X(s0)
    lw t1, MO_X(s5)
    bne t0, t1, 3f
    lw t0, MO_Y(s0)
    lw t1, MO_Y(s5)
    bne t0, t1, 3f
    li s4, NORM_SEP
3:  beqz a0, 99f
2:  # display draw (pitch variation; pitch itself is never used)
    li t0, SFX_ITEMUP
    beq s1, t0, 4f
    li t0, SFX_TINK
    beq s1, t0, 4f
    call M_Random
4:  mv a0, s0
    call S_StopSound
    # choose a channel
    la s6, s_chan
    la t0, s_numchan
    lw t6, 0(t0)
    li t2, 0
5:  bge t2, t6, 6f
    slli t3, t2, 4
    add t3, t3, s6
    lw t4, CH_SFX(t3)
    beqz t4, 8f
    beqz s0, 51f
    ld t5, CH_ORIGIN(t3)
    bne t5, s0, 51f
    mv s5, t2
    mv a0, t2
    call s_stopchannel
    mv t2, s5
    j 8f
51: addi t2, t2, 1
    j 5b
6:  # none free: lowest channel whose priority number >= the new one's
    lw t5, SFX_PRIORITY(s2)
    la t0, sfxinfo
    li t2, 0
7:  bge t2, t6, 99f
    slli t3, t2, 4
    add t3, t3, s6
    lw t4, CH_SFX(t3)
    slli t4, t4, 5
    add t4, t4, t0
    lw t4, SFX_PRIORITY(t4)
    bge t4, t5, 71f
    addi t2, t2, 1
    j 7b
71: mv s5, t2
    mv a0, t2
    call s_stopchannel
    mv t2, s5
8:  mv s5, t2                   # channel number
    slli t3, t2, 4
    add t3, t3, s6
    sw s1, CH_SFX(t3)
    sd s0, CH_ORIGIN(t3)
    mv a0, s1
    call s_lumpfor
    mv a1, a0
    mv a0, s5
    mv a2, s3
    mv a3, s4
    call I_StartSound
99: FLEAVE 8
90: la a0, s_badsfx
    mv a1, s1
    call I_Error

# S_UpdateSounds(a0 = listener mobj): once per displayed picture
.globl S_UpdateSounds
S_UpdateSounds:
    FENTER 6
    mv s0, a0
    li s1, 0
    la s2, s_chan
1:  la t0, s_numchan
    lw t0, 0(t0)
    bge s1, t0, 9f
    lw t1, CH_SFX(s2)
    beqz t1, 8f
    mv a0, s1
    call I_SoundIsPlaying
    beqz a0, 7f
    lw t1, CH_SFX(s2)
    la t0, sfxinfo
    slli t1, t1, 5
    add t0, t0, t1
    lw t1, SFX_LINK(t0)
    bltz t1, 2f
    la t2, snd_SfxVolume
    lw t2, 0(t2)
    slliw t2, t2, 3
    lw t3, SFX_VOLUME(t0)
    addw t3, t3, t2
    blez t3, 7f
2:  ld a1, CH_ORIGIN(s2)
    beqz a1, 8f
    beq a1, s0, 8f
    beqz s0, 8f
    mv a0, s0
    call s_adjust
    beqz a0, 7f
    mv a0, s1
    call I_UpdateSoundParams
    j 8f
7:  mv a0, s1
    call s_stopchannel
8:  addi s1, s1, 1
    addi s2, s2, SIZEOF_CH
    j 1b
9:  FLEAVE 6

# S_Start(): level start - stop all sounds, choose the level music
.globl S_Start
S_Start:
    FENTER 1
    li s0, 0
1:  la t0, s_numchan
    lw t0, 0(t0)
    bge s0, t0, 2f
    mv a0, s0
    call s_stopchannel
    addi s0, s0, 1
    j 1b
2:  call S_ResumeSound
    la t0, gamemap
    lw t1, 0(t0)
    la t0, gamemode
    lw t2, 0(t0)
    li t3, GM_COMMERCIAL
    bne t2, t3, 3f
    addiw a0, t1, MUS_RUNNIN-1
    j 5f
3:  la t0, gameepisode
    lw t2, 0(t0)
    li t3, 4
    bge t2, t3, 4f
    addiw t2, t2, -1
    li t3, 9
    mulw t2, t2, t3
    addw a0, t2, t1             # MUS_E1M1 = 1: 1 + (ep-1)*9 + map-1
    j 5f
4:  addiw t1, t1, -1
    li t3, 9
    bgeu t1, t3, 6f
    la t0, s_spmus
    add t0, t0, t1
    lbu a0, 0(t0)
    j 5f
6:  li a0, -1                   # bad level number: fatal in S_ChangeMusic
5:  li a1, 1
    call S_ChangeMusic
    FLEAVE 1

# S_StartMusic(a0 = music number): play once
.globl S_StartMusic
S_StartMusic:
    li a1, 0
# S_ChangeMusic(a0 = music number, a1 = looping)
.globl S_ChangeMusic
S_ChangeMusic:
    FENTER 4
    mv s0, a0
    mv s1, a1
    blez s0, 90f
    li t0, NUMMUSIC
    bge s0, t0, 90f
    la t0, mus_playing
    lw t1, 0(t0)
    beq t1, s0, 9f
    call S_StopMusic
    # "d_" + name
    la t0, musicnames
    slli t1, s0, 3
    add t2, t0, t1
    la t3, s_name
    li t4, 'd'
    sb t4, 0(t3)
    li t4, '_'
    sb t4, 1(t3)
    li t5, 0
1:  add t4, t2, t5
    lbu t4, 0(t4)
    add t6, t3, t5
    sb t4, 2(t6)
    addi t5, t5, 1
    li t4, 8
    blt t5, t4, 1b
    sb zero, 10(t3)
    la a0, s_name
    call W_GetNumForName
    mv s2, a0
    call W_LumpLength
    mv s3, a0                   # length
    mv a0, s2
    call W_CacheLumpNum
    mv a1, s3
    mv a2, s1
    call I_PlaySong
    la t0, mus_playing
    sw s0, 0(t0)
9:  FLEAVE 4
90: la a0, s_badmus
    mv a1, s0
    call I_Error

# S_StopMusic()
.globl S_StopMusic
S_StopMusic:
    FENTER 0
    la t0, mus_playing
    lw t1, 0(t0)
    beqz t1, 9f
    la t0, mus_paused
    lw t1, 0(t0)
    beqz t1, 1f
    sw zero, 0(t0)
    call I_ResumeSong
1:  call I_StopSong
    la t0, mus_playing
    sw zero, 0(t0)
9:  FLEAVE 0

# S_PauseSound(): pauses the music
.globl S_PauseSound
S_PauseSound:
    FENTER 0
    la t0, mus_playing
    lw t1, 0(t0)
    beqz t1, 9f
    la t0, mus_paused
    lw t1, 0(t0)
    bnez t1, 9f
    li t1, 1
    sw t1, 0(t0)
    call I_PauseSong
9:  FLEAVE 0

# S_ResumeSound(): continues the music
.globl S_ResumeSound
S_ResumeSound:
    FENTER 0
    la t0, mus_paused
    lw t1, 0(t0)
    beqz t1, 9f
    sw zero, 0(t0)
    la t0, mus_playing
    lw t1, 0(t0)
    beqz t1, 9f
    call I_ResumeSong
9:  FLEAVE 0
