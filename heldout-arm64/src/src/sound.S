// sound.S - sounds and music (chapter 11): channel logic (exact), virtio-sound output, 8-bit mixer,
// and a small square-wave synthesizer for MUS scores (the synthesizer is free, ch 11 §8).
.include "doom.inc"

.equ NCHAN_MAX, 16
// channel record
.equ CH_ORIGIN, 0        // x  source (0 = nowhere)
.equ CH_SFX, 8           // w  0 = free
.equ CH_DONE, 12         // w  reached its end (freed by the next update, §4)
.equ CH_DATA, 16         // x  first playable sample (0 = silent/invalid)
.equ CH_LEN, 24          // w  playable samples
.equ CH_STEP, 28         // w  16.16 source samples per output frame
.equ CH_POS, 32          // x  16.16 position
.equ CH_LVOL, 40         // w
.equ CH_RVOL, 44         // w
.equ CH_PRIO, 48         // w
.equ CH_SIZE, 64

.equ OUTRATE, 22050
.equ PERIOD_FRAMES, 512
.equ PERIOD_BYTES, PERIOD_FRAMES*4
.equ NBUF, 6

// virtio-mmio registers (same as platform.S)
.equ VIRTIO_BASE, 0x0a000000
.equ VIO_MAGIC, 0x000
.equ VIO_VERSION, 0x004
.equ VIO_DEVID, 0x008
.equ VIO_DRVFEAT, 0x020
.equ VIO_DRVFEATSEL, 0x024
.equ VIO_QSEL, 0x030
.equ VIO_QNUMMAX, 0x034
.equ VIO_QNUM, 0x038
.equ VIO_QREADY, 0x044
.equ VIO_QNOTIFY, 0x050
.equ VIO_STATUS, 0x070
.equ VIO_QDESCLO, 0x080
.equ VIO_QDESCHI, 0x084
.equ VIO_QDRVLO, 0x090
.equ VIO_QDRVHI, 0x094
.equ VIO_QDEVLO, 0x0a0
.equ VIO_QDEVHI, 0x0a4
.equ VQN, 32
.equ AV_OFS, 1024
.equ US_OFS, 2048
// queue memory: desc at 0, avail at AV_OFS, used at US_OFS

// ================================================================ init
// S_Init(w0 sfxvol, w1 musvol)
func S_Init
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     w20, w1
    mov     w0, w19
    bl      S_SetSfxVolume
    mov     w0, w20
    bl      S_SetMusicVolume
    mov     w0, #127
    adrl    x1, mus_lastvol
    mov     x2, #0
1:  strb    w0, [x1, x2]
    add     x2, x2, #1
    cmp     x2, #16
    b.lo    1b
    bl      snd_hw_init
    bl      I_GetTimeMS
    strw    w0, snd_lastms
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

func S_SetSfxVolume
    cmp     w0, #15
    b.hi    9f
    strw    w0, snd_SfxVolume
    ret
9:  adrl    x0, .Lmsg_badvol
    b       I_Error

func S_SetMusicVolume
    cmp     w0, #15
    b.hi    9f
    strw    w0, snd_MusicVolume
    ret
9:  adrl    x0, .Lmsg_badvol
    b       I_Error

// ================================================================ level start (ch 03 §3 step 3, ch 11 §4, §5.2)
func S_Start
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    // all sounds stop
    adrl    x0, snd_channels
    mov     x1, #0
    mov     x2, #NCHAN_MAX*CH_SIZE
    bl      memset
    // a new level isn't paused
    strw    wzr, mus_paused
    // level music
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    1f
    ldrw    w1, gamemap
    add     w0, w1, #mus_runnin - 1
    b       3f
1:  ldrw    w1, gameepisode
    ldrw    w2, gamemap
    cmp     w1, #4
    b.lt    2f
    adrl    x3, .Le4music
    sub     w2, w2, #1
    ldrb    w0, [x3, w2, uxtw]
    b       3f
2:  sub     w1, w1, #1
    mov     w3, #9
    madd    w0, w1, w3, w2
    add     w0, w0, #mus_e1m1 - 1
3:  mov     w1, #1
    bl      S_ChangeMusic
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ §2 volume and direction
// snd_adjust(x0 source) -> w0 audible, w1 volume, w2 direction.  listener in snd_listener.
snd_adjust:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    mov     x19, x0
    adrl    x20, snd_listener
    ldr     x20, [x20]
    ldr     w0, [x20, #MO_X]
    ldr     w1, [x19, #MO_X]
    sub     w0, w0, w1
    ldr     w1, [x20, #MO_Y]
    ldr     w2, [x19, #MO_Y]
    sub     w1, w1, w2
    bl      P_AproxDistance
    mov     w21, w0                         // distance
    ldrw    w22, gamemap
    ldr     w3, =1200*FRACUNIT
    cmp     w22, #8
    b.eq    1f
    cmp     w21, w3
    b.gt    .Ladj_no
1:  // direction (§2.3)
    ldr     w0, [x20, #MO_X]
    ldr     w1, [x20, #MO_Y]
    ldr     w2, [x19, #MO_X]
    ldr     w3, [x19, #MO_Y]
    bl      R_PointToAngle2
    ldr     w1, [x20, #MO_ANGLE]
    sub     w2, w0, w1
    cmp     w0, w1
    b.hi    2f
    sub     w2, w2, #1
2:  lsr     w2, w2, #ANGLETOFINESHIFT
    adrl    x3, finesine
    ldr     w3, [x3, w2, uxtw #2]
    mov     w4, #96*FRACUNIT & 0xffff
    movk    w4, #(96*FRACUNIT) >> 16, lsl #16
    smull   x4, w4, w3
    asr     x4, x4, #16                     // FixedMul
    asr     w4, w4, #16                     // to whole number, rounded down
    mov     w2, #128
    sub     w2, w2, w4
    // volume (§2.2)
    ldrw    w5, snd_SfxVolume
    lsl     w5, w5, #3                      // V
    ldr     w3, =200*FRACUNIT
    cmp     w21, w3
    b.ge    3f
    mov     w1, w5
    b       5f
3:  ldr     w3, =1200*FRACUNIT
    cmp     w22, #8
    b.ne    4f
    cmp     w21, w3
    csel    w21, w3, w21, gt
    sub     w6, w3, w21
    asr     w6, w6, #FRACBITS               // n
    sub     w7, w5, #15
    mul     w7, w7, w6
    mov     w8, #1000
    sdiv    w7, w7, w8
    add     w1, w7, #15
    b       5f
4:  sub     w6, w3, w21
    asr     w6, w6, #FRACBITS
    mul     w7, w5, w6
    mov     w8, #1000
    sdiv    w1, w7, w8
5:  cmp     w1, #0
    cset    w0, gt
    b       9f
.Ladj_no:
    mov     w0, #0
    mov     w1, #0
    mov     w2, #128
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ================================================================ §3 starting a sound
// S_StartSound(x0 origin, w1 sfx)
func S_StartSound
    fenter
    mov     x19, x0                         // origin
    mov     w20, w1                         // sfx
    cmp     w20, #1
    b.lt    .Lss_bad
    cmp     w20, #109
    b.gt    .Lss_bad
    // listener = local player's body
    adrl    x0, players
    ldrw    w1, consoleplayer
    mov     w2, #PLAYER_SIZE
    umaddl  x0, w1, w2, x0
    ldr     x21, [x0, #PL_MO]
    adrl    x0, snd_listener
    str     x21, [x0]
    // step 1: plays instead
    ldrw    w22, snd_SfxVolume
    lsl     w22, w22, #3                    // volume
    mov     w23, #128                       // direction
    adrl    x0, S_sfx
    add     x24, x0, x20, lsl #4            // sfxinfo
    mov     w25, w20                        // sfx whose lump plays
    ldr     w1, [x24, #SFX_LINK]
    cmn     w1, #1
    b.eq    1f
    mov     w25, w1
    ldr     w2, [x24, #SFX_VOLUME]
    add     w22, w22, w2
    cmp     w22, #1
    b.lt    .Lss_ret
    ldrw    w2, snd_SfxVolume
    lsl     w2, w2, #3
    cmp     w22, w2
    csel    w22, w2, w22, gt
1:  // step 2/3: volume and direction for other sources
    cbz     x19, 2f
    cmp     x19, x21
    b.eq    2f
    cbz     x21, 2f
    mov     x0, x19
    bl      snd_adjust
    cbz     w0, .Lss_ret                    // not audible: nothing happens
    mov     w22, w1
    mov     w23, w2
    ldr     w0, [x19, #MO_X]
    ldr     w1, [x21, #MO_X]
    cmp     w0, w1
    b.ne    2f
    ldr     w0, [x19, #MO_Y]
    ldr     w1, [x21, #MO_Y]
    cmp     w0, w1
    b.ne    2f
    mov     w23, #128
2:  // step 4: one display draw, except itemup and tink
    cmp     w20, #sfx_itemup
    b.eq    3f
    cmp     w20, #sfx_tink
    b.eq    3f
    bl      M_Random
3:  // step 5: the sound of the same source stops
    mov     x0, x19
    bl      S_StopSound
    // step 6: choose a channel
    adrl    x26, snd_channels
    ldrw    w27, numChannels
    cmp     w27, #NCHAN_MAX
    mov     w0, #NCHAN_MAX
    csel    w27, w0, w27, gt
    mov     w28, #0
4:  cmp     w28, w27
    b.ge    5f
    mov     w0, #CH_SIZE
    umaddl  x1, w28, w0, x26
    ldr     w2, [x1, #CH_SFX]
    cbz     w2, .Lss_found
    add     w28, w28, #1
    b       4b
5:  ldr     w3, [x24, #SFX_PRIORITY]
    mov     w28, #0
6:  cmp     w28, w27
    b.ge    .Lss_ret                        // none: not played
    mov     w0, #CH_SIZE
    umaddl  x1, w28, w0, x26
    ldr     w2, [x1, #CH_PRIO]
    cmp     w2, w3
    b.ge    .Lss_found
    add     w28, w28, #1
    b       6b
.Lss_found:
    mov     w0, #CH_SIZE
    umaddl  x26, w28, w0, x26               // channel
    mov     x0, x26
    mov     x1, #0
    mov     x2, #CH_SIZE
    bl      memset
    // step 7: start
    str     x19, [x26, #CH_ORIGIN]
    str     w20, [x26, #CH_SFX]
    ldr     w0, [x24, #SFX_PRIORITY]
    str     w0, [x26, #CH_PRIO]
    mov     w0, w22
    mov     w1, w23
    mov     x2, x26
    bl      snd_setvol
    // the lump (§6.1)
    adrl    x0, sfx_lumpnums
    ldr     w1, [x0, x25, lsl #2]
    cbnz    w1, 7f
    adrl    x0, sfx_lumpnames
    add     x0, x0, x25, lsl #3
    adrl    x1, snd_namebuf
    ldr     x2, [x0]
    str     x2, [x1]
    strb    wzr, [x1, #8]
    mov     x0, x1
    bl      W_GetNumForName                 // missing: fatal error
    add     w1, w0, #1
    adrl    x0, sfx_lumpnums
    str     w1, [x0, x25, lsl #2]
7:  sub     w0, w1, #1
    mov     w19, w0
    bl      W_LumpLength
    mov     w20, w0
    mov     w0, w19
    bl      W_CacheLumpNum
    cmp     w20, #8
    b.lt    .Lss_ret
    ldrh    w1, [x0]
    cmp     w1, #3
    b.ne    .Lss_ret
    ldr     w2, [x0, #4]                    // c
    sub     w3, w20, #8
    cmp     w2, w3
    b.hi    .Lss_ret
    cmp     w2, #48
    b.ls    .Lss_ret
    ldrh    w1, [x0, #2]                    // rate
    add     x4, x0, #8+16
    str     x4, [x26, #CH_DATA]
    sub     w2, w2, #32
    str     w2, [x26, #CH_LEN]
    lsl     x1, x1, #16
    mov     x5, #OUTRATE
    udiv    x1, x1, x5
    str     w1, [x26, #CH_STEP]
.Lss_ret:
    fexit
.Lss_bad:
    adrl    x0, .Lmsg_badsfx
    mov     w1, w20
    bl      I_Error

// snd_setvol(w0 vol, w1 sep, x2 channel)  (§6.2)
snd_setvol:
    mov     w3, #254
    sub     w3, w3, w1
    mul     w3, w3, w0
    mov     w4, #127
    sdiv    w3, w3, w4
    str     w3, [x2, #CH_LVOL]
    mul     w5, w1, w0
    sdiv    w5, w5, w4
    str     w5, [x2, #CH_RVOL]
    ret

// S_StopSound(x0 origin): the sound of this source on the lowest channel stops
func S_StopSound
    adrl    x1, snd_channels
    mov     x2, #0
1:  ldr     w3, [x1, #CH_SFX]
    cbz     w3, 2f
    ldr     x4, [x1, #CH_ORIGIN]
    cmp     x4, x0
    b.ne    2f
    str     wzr, [x1, #CH_SFX]
    str     xzr, [x1, #CH_DATA]
    ret
2:  add     x1, x1, #CH_SIZE
    add     x2, x2, #1
    cmp     x2, #NCHAN_MAX
    b.lo    1b
    ret

// ================================================================ §4 while sounds play
// S_UpdateSounds(x0 listener)
func S_UpdateSounds
    fenter
    adrl    x1, snd_listener
    str     x0, [x1]
    mov     x21, x0
    adrl    x19, snd_channels
    mov     w20, #0
1:  ldr     w0, [x19, #CH_SFX]
    cbz     w0, 8f
    ldr     w0, [x19, #CH_DONE]
    ldr     x1, [x19, #CH_DATA]
    cmp     x1, #0
    csinc   w0, w0, wzr, ne                 // invalid lump: freed at this update
    cbz     w0, 2f
    str     wzr, [x19, #CH_SFX]
    str     xzr, [x19, #CH_DATA]
    b       8f
2:  ldr     x0, [x19, #CH_ORIGIN]
    cbz     x0, 8f
    cmp     x0, x21
    b.eq    8f
    cbz     x21, 8f
    bl      snd_adjust
    cbnz    w0, 3f
    str     wzr, [x19, #CH_SFX]
    str     xzr, [x19, #CH_DATA]
    b       8f
3:  mov     w0, w1
    mov     w1, w2
    mov     x2, x19
    bl      snd_setvol
8:  add     x19, x19, #CH_SIZE
    add     w20, w20, #1
    cmp     w20, #NCHAN_MAX
    b.lo    1b
    fexit

// ================================================================ §5 music
func S_StartMusic
    mov     w1, #0
    b       S_ChangeMusic

// S_ChangeMusic(w0 music, w1 looping)
func S_ChangeMusic
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w0
    mov     w20, w1
    cmp     w19, #1
    b.lt    .Lcm_bad
    cmp     w19, #67
    b.gt    .Lcm_bad
    ldrw    w0, mus_current
    cmp     w0, w19
    b.eq    9f
    adrl    x0, music_lumpnames
    add     x0, x0, x19, lsl #3
    adrl    x1, snd_namebuf
    ldr     x2, [x0]
    str     x2, [x1]
    strb    wzr, [x1, #8]
    mov     x0, x1
    bl      W_GetNumForName                 // missing lump: fatal
    bl      W_CacheLumpNum
    strw    w19, mus_current
    strw    w20, mus_looping
    strw    wzr, mus_paused
    bl      mus_load
9:  ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret
.Lcm_bad:
    adrl    x0, .Lmsg_badmus
    mov     w1, w19
    bl      I_Error

func S_StopMusic
    strw    wzr, mus_current
    strw    wzr, mus_playing
    adrl    x0, mus_voices
    mov     x1, #0
    mov     x2, #16*16
    b       memset

func S_PauseSound
    mov     w0, #1
    strw    w0, mus_paused
    ret

func S_ResumeSound
    strw    wzr, mus_paused
    ret

// mus_load(x0 lump): checks the score (§7.2) and starts it; an invalid score plays nothing
mus_load:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    strw    wzr, mus_playing
    adrl    x1, mus_voices
    mov     x2, #0
1:  str     xzr, [x1], #8
    add     x2, x2, #1
    cmp     x2, #32
    b.lo    1b
    ldr     w1, [x0]
    ldr     w2, =0x6468544d                 // "MThd": real MIDI is not supported, stays silent
    cmp     w1, w2
    b.eq    9f
    ldrh    w1, [x0, #6]
    add     x1, x0, x1
    adrl    x2, mus_score
    str     x1, [x2]
    // validate: walk the whole score once
    mov     x3, x1
2:  ldrb    w4, [x3], #1
    ubfx    w5, w4, #4, #3
    cmp     w5, #0
    b.eq    3f
    cmp     w5, #1
    b.eq    4f
    cmp     w5, #2
    b.eq    3f
    cmp     w5, #3
    b.eq    5f
    cmp     w5, #4
    b.eq    6f
    cmp     w5, #6
    b.eq    8f
    b       9f                              // invalid type
3:  add     x3, x3, #1
    b       7f
4:  ldrb    w6, [x3], #1
    tbz     w6, #7, 7f
    add     x3, x3, #1
    b       7f
5:  ldrb    w6, [x3], #1
    cmp     w6, #10
    b.lo    9f
    cmp     w6, #14
    b.hi    9f
    b       7f
6:  ldrb    w6, [x3], #1
    cmp     w6, #9
    b.hi    9f
    add     x3, x3, #1
7:  tbz     w4, #7, 2b
10: ldrb    w6, [x3], #1
    tbnz    w6, #7, 10b
    b       2b
8:  // valid
    adrl    x2, mus_pos
    str     x1, [x2]
    strw    wzr, mus_wait
    mov     w0, #1
    strw    w0, mus_playing
9:  ldp     x29, x30, [sp], #16
    ret

// mus_events: run events at the current position until a waiting time is met
mus_events:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    adrl    x8, mus_pos
    ldr     x3, [x8]
.Lme_loop:
    ldrb    w4, [x3], #1
    ubfx    w5, w4, #4, #3
    and     w9, w4, #15                     // channel
    cmp     w5, #0
    b.eq    .Lme_release
    cmp     w5, #1
    b.eq    .Lme_play
    cmp     w5, #2
    b.eq    .Lme_skip1
    cmp     w5, #3
    b.eq    .Lme_system
    cmp     w5, #4
    b.eq    .Lme_ctrl
    // 6: end of score
    ldrw    w0, mus_looping
    cbnz    w0, 1f
    strw    wzr, mus_playing
    adrl    x0, mus_voices
    mov     x1, #0
2:  str     xzr, [x0], #8
    add     x1, x1, #1
    cmp     x1, #32
    b.lo    2b
    b       .Lme_done
1:  adrl    x0, mus_score
    ldr     x3, [x0]
    b       .Lme_loop
.Lme_release:
    ldrb    w6, [x3], #1
    and     w6, w6, #127
    adrl    x0, mus_voices
    mov     x1, #0
3:  ldrb    w2, [x0, #1]                    // channel
    ldrb    w7, [x0, #2]                    // note
    ldrb    w10, [x0]                       // active
    cbz     w10, 4f
    cmp     w2, w9
    b.ne    4f
    cmp     w7, w6
    b.ne    4f
    strb    wzr, [x0]
4:  add     x0, x0, #16
    add     x1, x1, #1
    cmp     x1, #16
    b.lo    3b
    b       .Lme_next
.Lme_play:
    ldrb    w6, [x3], #1
    adrl    x10, mus_lastvol
    tbz     w6, #7, 5f
    ldrb    w7, [x3], #1
    and     w7, w7, #127
    strb    w7, [x10, x9]
5:  and     w6, w6, #127
    ldrb    w7, [x10, x9]                   // velocity
    adrl    x11, mus_chvol
    ldrb    w12, [x11, x9]
    mul     w7, w7, w12
    lsr     w7, w7, #7                      // 0..127
    // find a voice: a free one, else voice 0 of a round robin
    adrl    x0, mus_voices
    mov     x1, #0
6:  ldrb    w10, [x0]
    cbz     w10, 7f
    add     x0, x0, #16
    add     x1, x1, #1
    cmp     x1, #16
    b.lo    6b
    adrl    x0, mus_rr
    ldr     w1, [x0]
    add     w2, w1, #1
    and     w2, w2, #15
    str     w2, [x0]
    adrl    x0, mus_voices
    add     x0, x0, x1, lsl #4
7:  mov     w10, #1
    strb    w10, [x0]
    strb    w9, [x0, #1]
    strb    w6, [x0, #2]
    strb    w7, [x0, #3]                    // amplitude
    str     wzr, [x0, #4]                   // phase
    // step: octave table
    cmp     w9, #15
    b.ne    8f
    mov     w6, #127                        // percussion: noise burst
    mov     w10, #2
    strb    w10, [x0]
    mov     w10, #0x2345
    str     w10, [x0, #4]
8:  mov     w10, #12
    udiv    w11, w6, w10
    msub    w12, w11, w10, w6
    adrl    x13, mus_notesteps
    ldr     w12, [x13, w12, uxtw #2]
    lsl     w12, w12, w11
    str     w12, [x0, #8]
    str     wzr, [x0, #12]                  // age
    b       .Lme_next
.Lme_skip1:
    add     x3, x3, #1
    b       .Lme_next
.Lme_system:
    ldrb    w6, [x3], #1
    cmp     w6, #11
    b.hi    .Lme_next
    // all sounds / notes off on this channel
    adrl    x0, mus_voices
    mov     x1, #0
9:  ldrb    w2, [x0, #1]
    cmp     w2, w9
    b.ne    10f
    strb    wzr, [x0]
10: add     x0, x0, #16
    add     x1, x1, #1
    cmp     x1, #16
    b.lo    9b
    b       .Lme_next
.Lme_ctrl:
    ldrb    w6, [x3], #1
    ldrb    w7, [x3], #1
    cmp     w6, #3                          // volume
    b.ne    .Lme_next
    cmp     w7, #127
    mov     w10, #127
    csel    w7, w10, w7, hi
    adrl    x11, mus_chvol
    strb    w7, [x11, x9]
.Lme_next:
    tbz     w4, #7, .Lme_loop
    // waiting time
    mov     w5, #0
11: ldrb    w6, [x3], #1
    and     w7, w6, #127
    orr     w5, w7, w5, lsl #7
    tbnz    w6, #7, 11b
    cbz     w5, .Lme_loop
    strw    w5, mus_wait
.Lme_done:
    str     x3, [x8]
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ mixer
// snd_mix(x0 out or 0, w1 frames): advances every channel and the music by `frames`; writes S16 stereo if out != 0
snd_mix:
    fenter
    mov     x19, x0
    mov     w20, w1
    // clear the mix buffer (32-bit accumulators, stereo)
    adrl    x21, mixacc
    cbz     x19, 1f
    mov     x0, x21
    mov     x1, #0
    lsl     x2, x20, #3
    bl      memset
1:  // channels
    adrl    x22, snd_channels
    mov     w23, #0
.Lmx_ch:
    ldr     w0, [x22, #CH_SFX]
    cbz     w0, .Lmx_nextch
    ldr     w0, [x22, #CH_DONE]
    cbnz    w0, .Lmx_nextch
    ldr     x1, [x22, #CH_DATA]
    cbz     x1, .Lmx_nextch
    ldr     w2, [x22, #CH_LEN]
    lsl     x2, x2, #16                     // end in 16.16
    ldr     w3, [x22, #CH_STEP]
    ldr     x4, [x22, #CH_POS]
    ldr     w5, [x22, #CH_LVOL]
    ldr     w6, [x22, #CH_RVOL]
    mov     x7, x21
    mov     w8, w20
    cbnz    x19, 2f
    // no output: just advance
    umaddl  x4, w3, w8, x4
    b       3f
2:  cmp     x4, x2
    b.hs    3f
    lsr     x9, x4, #16
    ldrb    w9, [x1, x9]
    sub     w9, w9, #128
    ldp     w10, w11, [x7]
    madd    w10, w9, w5, w10
    madd    w11, w9, w6, w11
    stp     w10, w11, [x7], #8
    add     x4, x4, x3
    subs    w8, w8, #1
    b.ne    2b
3:  str     x4, [x22, #CH_POS]
    cmp     x4, x2
    b.lo    .Lmx_nextch
    mov     w0, #1
    str     w0, [x22, #CH_DONE]
.Lmx_nextch:
    add     x22, x22, #CH_SIZE
    add     w23, w23, #1
    cmp     w23, #NCHAN_MAX
    b.lo    .Lmx_ch
    // music
    ldrw    w0, mus_playing
    cbz     w0, .Lmx_out
    ldrw    w0, mus_paused
    cbnz    w0, .Lmx_out
    mov     w24, #0                         // frame
.Lmx_mframe:
    cmp     w24, w20
    b.ge    .Lmx_out
    // music clock: 140 ticks per second
    ldrw    w0, mus_frac
    add     w0, w0, #140
    ldr     w1, =OUTRATE
    cmp     w0, w1
    b.lo    4f
    sub     w0, w0, w1
    strw    w0, mus_frac
    ldrw    w2, mus_wait
    subs    w2, w2, #1
    b.gt    5f
    bl      mus_events
    ldrw    w0, mus_playing
    cbz     w0, .Lmx_out
    b       6f
5:  strw    w2, mus_wait
    b       6f
4:  strw    w0, mus_frac
6:  cbz     x19, 8f
    // synthesize this frame
    adrl    x0, mus_voices
    mov     x1, #0
    mov     w2, #0                          // sum
    ldrw    w9, snd_MusicVolume
7:  ldrb    w3, [x0]
    cbz     w3, 71f
    ldr     w4, [x0, #4]
    ldr     w5, [x0, #8]
    add     w4, w4, w5
    str     w4, [x0, #4]
    ldrb    w6, [x0, #3]
    ldr     w7, [x0, #12]                   // age: simple decay
    add     w7, w7, #1
    str     w7, [x0, #12]
    cmp     w3, #2
    b.eq    72f
    lsr     w10, w7, #12
    cmp     w10, #3
    mov     w11, #3
    csel    w10, w11, w10, hi
    lsr     w6, w6, w10
    tst     w4, #0x80000000
    cneg    w6, w6, ne
    b       73f
72: // percussion: short noise burst
    cmp     w7, #2000
    b.lo    74f
    strb    wzr, [x0]
    b       71f
74: eor     w4, w4, w4, lsl #13
    eor     w4, w4, w4, lsr #17
    eor     w4, w4, w4, lsl #5
    str     w4, [x0, #4]
    lsr     w6, w6, #1
    tst     w4, #1
    cneg    w6, w6, ne
73: add     w2, w2, w6
71: add     x0, x0, #16
    add     x1, x1, #1
    cmp     x1, #16
    b.lo    7b
    mul     w2, w2, w9                      // music volume 0..15
    lsl     w2, w2, #1
    adrl    x0, mixacc
    add     x0, x0, w24, uxtw #3
    ldp     w3, w4, [x0]
    add     w3, w3, w2
    add     w4, w4, w2
    stp     w3, w4, [x0]
8:  add     w24, w24, #1
    b       .Lmx_mframe
.Lmx_out:
    cbz     x19, 9f
    // to S16 with clipping
    mov     x0, x21
    mov     x1, x19
    lsl     w2, w20, #1
10: ldr     w3, [x0], #4
    lsl     w3, w3, #1
    mov     w4, #32767
    cmp     w3, w4
    csel    w3, w4, w3, gt
    mov     w4, #-32768
    cmp     w3, w4
    csel    w3, w4, w3, lt
    strh    w3, [x1], #2
    subs    w2, w2, #1
    b.ne    10b
9:  fexit

// ================================================================ output pump (called from I_StartTic)
func S_Pump
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    stp     x21, x22, [sp, #32]
    ldrw    w0, snd_hw_ok
    cbnz    w0, .Lpu_hw
    // no device: advance by elapsed time
    bl      I_GetTimeMS
    ldrw    w1, snd_lastms
    sub     w2, w0, w1
    cmp     w2, #10
    b.lt    9f
    strw    w0, snd_lastms
    ldr     w3, =OUTRATE
    mul     w1, w2, w3
    mov     w3, #1000
    udiv    w1, w1, w3
    mov     x0, #0
    bl      snd_mix
    b       9f
.Lpu_hw:
    adrl    x19, snd_txq
1:  dmb     sy
    add     x1, x19, #US_OFS
    ldrh    w2, [x1, #2]                    // used idx
    ldrw    w3, snd_txlast
    and     w4, w3, #0xffff
    cmp     w2, w4
    b.eq    9f
    and     w5, w3, #VQN-1
    add     x6, x1, #4
    lsl     x5, x5, #3
    ldr     w20, [x6, x5]                   // head descriptor id
    add     w3, w3, #1
    strw    w3, snd_txlast
    cmp     w3, #100
    b.ne    2f
    adrl    x0, .Lmsg_run
    bl      I_Printf
2:  mov     w0, #3
    udiv    w21, w20, w0                    // buffer number
    bl      snd_fill_submit
    b       1b
9:  ldp     x19, x20, [sp, #16]
    ldp     x21, x22, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// snd_fill_submit(w21 = buffer number): mix a period into it and queue it
snd_fill_submit:
    stp     x29, x30, [sp, #-32]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    mov     w19, w21
    adrl    x0, snd_pcm
    mov     w1, #PERIOD_BYTES
    umaddl  x0, w19, w1, x0
    mov     w1, #PERIOD_FRAMES
    bl      snd_mix
    adrl    x0, snd_txq
    add     x1, x0, #AV_OFS                 // avail
    ldrh    w2, [x1, #2]
    and     w3, w2, #VQN-1
    add     x4, x1, #4
    mov     w5, #3
    mul     w5, w19, w5
    strh    w5, [x4, x3, lsl #1]
    dmb     sy
    add     w2, w2, #1
    strh    w2, [x1, #2]
    dsb     sy
    adrl    x0, snd_base
    ldr     x0, [x0]
    mov     w1, #2
    str     w1, [x0, #VIO_QNOTIFY]
    ldp     x19, x20, [sp, #16]
    ldp     x29, x30, [sp], #32
    ret

// ================================================================ virtio-sound
// vq_setup(x0 base, w1 queue, x2 memory)
vq_setup:
    str     w1, [x0, #VIO_QSEL]
    ldr     w3, [x0, #VIO_QNUMMAX]
    cbz     w3, 9f
    mov     w3, #VQN
    str     w3, [x0, #VIO_QNUM]
    str     w2, [x0, #VIO_QDESCLO]
    lsr     x3, x2, #32
    str     w3, [x0, #VIO_QDESCHI]
    add     x3, x2, #AV_OFS
    str     w3, [x0, #VIO_QDRVLO]
    lsr     x3, x3, #32
    str     w3, [x0, #VIO_QDRVHI]
    add     x3, x2, #US_OFS
    str     w3, [x0, #VIO_QDEVLO]
    lsr     x3, x3, #32
    str     w3, [x0, #VIO_QDEVHI]
    mov     w3, #1
    str     w3, [x0, #VIO_QREADY]
9:  ret

// snd_ctl(w0 code, w1 request length): sends snd_req, waits, returns w0 = response code
snd_ctl:
    adrl    x2, snd_req
    str     w0, [x2]
    str     wzr, [x2, #4]                   // stream 0
    adrl    x3, snd_ctlq
    // desc 0: request (readable), desc 1: response (writable)
    str     x2, [x3]
    str     w1, [x3, #8]
    mov     w4, #1                          // NEXT
    strh    w4, [x3, #12]
    mov     w4, #1
    strh    w4, [x3, #14]
    adrl    x5, snd_resp
    str     wzr, [x5]
    str     x5, [x3, #16]
    mov     w4, #4
    str     w4, [x3, #24]
    mov     w4, #2                          // WRITE
    strh    w4, [x3, #28]
    strh    wzr, [x3, #30]
    add     x6, x3, #AV_OFS
    ldrh    w7, [x6, #2]
    and     w8, w7, #VQN-1
    add     x9, x6, #4
    strh    wzr, [x9, x8, lsl #1]
    dmb     sy
    add     w7, w7, #1
    strh    w7, [x6, #2]
    dsb     sy
    adrl    x10, snd_base
    ldr     x10, [x10]
    str     wzr, [x10, #VIO_QNOTIFY]
    ldr     x11, =100000000
1:  dmb     sy
    ldrh    w12, [x3, #US_OFS+2]
    cmp     w12, w7
    b.eq    2f
    subs    x11, x11, #1
    b.ne    1b
    mov     w0, #0
    ret
2:  ldr     w0, [x5]
    ret

snd_hw_init:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x19, x20, [sp, #16]
    str     x21, [sp, #32]
    ldr     x19, =VIRTIO_BASE
    mov     w20, #0
1:  ldr     w2, [x19, #VIO_MAGIC]
    ldr     w3, =0x74726976
    cmp     w2, w3
    b.ne    2f
    ldr     w2, [x19, #VIO_DEVID]
    cmp     w2, #25
    b.eq    3f
2:  add     x19, x19, #0x200
    add     w20, w20, #1
    cmp     w20, #32
    b.lo    1b
    adrl    x0, .Lmsg_nosnd
    bl      I_Printf
    b       9f
3:  ldr     w2, [x19, #VIO_VERSION]
    cmp     w2, #2
    b.ne    9f
    adrl    x0, snd_base
    str     x19, [x0]
    str     wzr, [x19, #VIO_STATUS]
    mov     w2, #1
    str     w2, [x19, #VIO_STATUS]
    mov     w2, #3
    str     w2, [x19, #VIO_STATUS]
    mov     w2, #1
    str     w2, [x19, #VIO_DRVFEATSEL]
    str     w2, [x19, #VIO_DRVFEAT]         // VERSION_1
    str     wzr, [x19, #VIO_DRVFEATSEL]
    str     wzr, [x19, #VIO_DRVFEAT]
    mov     w2, #11
    str     w2, [x19, #VIO_STATUS]
    mov     x0, x19
    mov     w1, #0
    adrl    x2, snd_ctlq
    bl      vq_setup
    mov     x0, x19
    mov     w1, #1
    adrl    x2, snd_evq
    bl      vq_setup
    mov     x0, x19
    mov     w1, #2
    adrl    x2, snd_txq
    bl      vq_setup
    mov     w2, #15
    str     w2, [x19, #VIO_STATUS]
    // SET_PARAMS: buffer, period, features, channels 2, S16 (5), 22050 (4)
    adrl    x0, snd_req
    mov     w1, #PERIOD_BYTES*NBUF
    str     w1, [x0, #8]
    mov     w1, #PERIOD_BYTES
    str     w1, [x0, #12]
    str     wzr, [x0, #16]
    mov     w1, #2
    strb    w1, [x0, #20]
    mov     w1, #5
    strb    w1, [x0, #21]
    mov     w1, #4
    strb    w1, [x0, #22]
    strb    wzr, [x0, #23]
    mov     w0, #0x0101
    mov     w1, #24
    bl      snd_ctl
    cmp     w0, #0x8000
    b.ne    .Lhw_fail
    mov     w0, #0x0102                     // PREPARE
    mov     w1, #8
    bl      snd_ctl
    cmp     w0, #0x8000
    b.ne    .Lhw_fail
    // tx descriptors: buffer i uses 3i (xfer header), 3i+1 (data), 3i+2 (status)
    adrl    x0, snd_txq
    adrl    x1, snd_xfer                    // 4-byte stream id 0
    str     wzr, [x1]
    adrl    x2, snd_pcm
    adrl    x3, snd_status
    mov     x4, #0
4:  mov     x5, #48
    mul     x5, x4, x5
    add     x5, x0, x5
    str     x1, [x5]
    mov     w6, #4
    str     w6, [x5, #8]
    mov     w6, #1
    strh    w6, [x5, #12]
    mov     w6, #3
    mul     w6, w4, w6
    add     w7, w6, #1
    strh    w7, [x5, #14]
    mov     x8, #PERIOD_BYTES
    madd    x8, x4, x8, x2
    str     x8, [x5, #16]
    mov     w8, #PERIOD_BYTES
    str     w8, [x5, #24]
    mov     w8, #1
    strh    w8, [x5, #28]
    add     w7, w6, #2
    strh    w7, [x5, #30]
    add     x8, x3, x4, lsl #3
    str     x8, [x5, #32]
    mov     w8, #8
    str     w8, [x5, #40]
    mov     w8, #2
    strh    w8, [x5, #44]
    strh    wzr, [x5, #46]
    add     x4, x4, #1
    cmp     x4, #NBUF
    b.lo    4b
    mov     w0, #1
    strw    w0, snd_hw_ok
    // queue all buffers, then START
    mov     w21, #0
5:  bl      snd_fill_submit
    add     w21, w21, #1
    cmp     w21, #NBUF
    b.lo    5b
    mov     w0, #0x0104
    mov     w1, #8
    bl      snd_ctl
    cmp     w0, #0x8000
    b.ne    .Lhw_fail
    adrl    x0, .Lmsg_snd
    bl      I_Printf
    b       9f
.Lhw_fail:
    strw    wzr, snd_hw_ok
    adrl    x0, .Lmsg_sndfail
    mov     w1, w0
    bl      I_Printf
9:  ldp     x19, x20, [sp, #16]
    ldr     x21, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ================================================================ data
    .section .rodata
    .balign 4
mus_notesteps: .word 1592507, 1687203, 1787529, 1893821, 2006434, 2125742, 2252146, 2386065, 2527948, 2678268, 2837526, 3006254
.Le4music: .byte mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9
.Lmsg_dbg: .asciz "sound: set_params resp %x used %d\n"
.Lmsg_run: .asciz "sound: 100 periods played\n"
.Lmsg_badvol: .asciz "Attempt to set volume at %d"
.Lmsg_badsfx: .asciz "Bad sfx #: %d"
.Lmsg_badmus: .asciz "Bad music number %d"
.Lmsg_nosnd:  .asciz "sound: no virtio-sound device, running silent\n"
.Lmsg_snd:    .asciz "sound: virtio-sound stream started (22050 Hz, S16 stereo)\n"
.Lmsg_sndfail: .asciz "sound: virtio-sound setup failed, running silent\n"

    .data
    .balign 4
    .global snd_SfxVolume, snd_MusicVolume, numChannels
snd_SfxVolume:   .word 8
snd_MusicVolume: .word 8
numChannels:     .word 8
mus_chvol: .byte 100,100,100,100,100,100,100,100,100,100,100,100,100,100,100,100

    .bss
    .balign 8
snd_listener: .quad 0
snd_base:     .quad 0
mus_score:    .quad 0
mus_pos:      .quad 0
snd_hw_ok:    .word 0
snd_txlast:   .word 0
snd_lastms:   .word 0
mus_current:  .word 0
mus_looping:  .word 0
mus_paused:   .word 0
mus_playing:  .word 0
mus_wait:     .word 0
mus_frac:     .word 0
mus_rr:       .word 0
mus_lastvol:  .space 16
snd_namebuf:  .space 16
sfx_lumpnums: .space 4*128
    .balign 16
snd_channels: .space NCHAN_MAX*CH_SIZE
mus_voices:   .space 16*16              // active(b) channel(b) note(b) amp(b) phase(w) step(w) age(w)
snd_req:      .space 32
snd_resp:     .space 16
snd_xfer:     .space 16
snd_status:   .space 8*NBUF
    .balign 4096
snd_ctlq:     .space 4096
snd_evq:      .space 4096
snd_txq:      .space 4096
snd_pcm:      .space PERIOD_BYTES*NBUF
mixacc:       .space PERIOD_FRAMES*8*16
