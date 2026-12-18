# i_sound.s - sound output: virtio-sound device (virtio-mmio id 25), a mixer of
# 8-bit sound lumps into 16-bit stereo (spec 11 §6), and a simple MUS music
# synthesizer (spec 11 §7; square/triangle/saw voices, percussion as noise bursts).
# Without a device everything runs silently; sound channels then end by wall-clock time.
.include "defs.inc"

# virtio-mmio registers
.equ VM_INTSTATUS, 0x060
.equ VM_INTACK, 0x064
.equ VM_QUEUENOTIFY, 0x050
.equ VM_CONFIG, 0x100
# virtio-sound
.equ SND_DEVID, 25
.equ VSND_STREAMS, VM_CONFIG+4
.equ R_PCM_INFO, 0x0100
.equ R_PCM_SET_PARAMS, 0x0101
.equ R_PCM_PREPARE, 0x0102
.equ R_PCM_START, 0x0104
.equ S_OK, 0x8000
.equ FMT_S16, 5
.equ MAXSTREAMS, 8

.equ CTLQ_NUM, 4
.equ NBUF, 8                    # buffers in flight
.equ PERIOD, 256                # frames per buffer
.equ TXQ_NUM, 2*NBUF
.equ TXDATA, 4+PERIOD*4         # stream id + samples
.equ TXBUFSZ, 1040

# mixer channel (32 bytes)
.equ MX_DATA, 0                 # d  first playable sample, 0 = not playing
.equ MX_POS, 8                  # d  position, 16 fraction bits
.equ MX_LEN, 16                 # w  playable samples
.equ MX_STEP, 20                # w  16.16 step per output frame
.equ MX_LVOL, 24
.equ MX_RVOL, 28
.equ MIX_CHANNELS, 32
.equ MIX_AUDIBLE, 16

# music voice (48 bytes)
.equ VO_STATE, 0                # 0 free, 1 held, 2 released
.equ VO_CHAN, 4
.equ VO_NOTE, 8
.equ VO_WAVE, 12
.equ VO_PHASE, 16
.equ VO_INC, 20
.equ VO_BASEINC, 24
.equ VO_AMP, 28
.equ VO_PEAK, 32
.equ VO_AGE, 36
.equ VO_NOISE, 40
.equ VO_PERC, 44
.equ SIZEOF_VOICE, 48
.equ NVOICES, 16
.equ W_SQUARE, 0
.equ W_TRI, 1
.equ W_SAW, 2
.equ W_NOISE, 3
# MUS channel (16 bytes)
.equ MC_INSTR, 0
.equ MC_VOL, 4
.equ MC_BEND, 8
.equ MC_MIDI, 12
# MIDI track (48 bytes)
.equ TR_PTR, 0
.equ TR_END, 8
.equ TR_NEXT, 16               # d  absolute tick of the next event, -1 = ended
.equ TR_BEGIN, 24
.equ TR_STATUS, 32             # running status
.equ SIZEOF_TRACK, 48
.equ MID_MAXTRACKS, 64

.section .data
.balign 8
snd_base:      .dword 0
snd_rate:      .word 22050
snd_on:        .word 0          # device running
snd_inited:    .word 0
snd_nosfx:     .word 0
snd_nomus:     .word 0
snd_stream:    .word 0
tx_free:       .word 0          # bit mask of free buffers
snd_lasttime:  .dword 0
snd_timeacc:   .dword 0
mus_volume:    .word 64
mus_on:        .word 0
mus_loop:      .word 0
mus_pausedf:   .word 0
mus_wait:      .word 0
mus_ticklen:   .word 0
mus_tickfrac:  .word 0
mus_age:       .word 0
mus_nextmidi:  .word 0
mus_lfsr:      .word 0x1234567
mus_kind:      .word 0          # 0 = MUS, 1 = MIDI file
mid_ntracks:   .word 0
mid_division:  .word 96
mid_tempo:     .word 500000
.balign 8
mid_cur:       .dword 0
mid_acc:       .dword 0
.balign 8
mus_start:     .dword 0
mus_pos:       .dword 0
ctl_lastused:  .half 0
tx_lastused:   .half 0

.section .rodata
.balign 4
# frequencies of notes 120..131 in millihertz
mus_freqmhz:
    .word 8372018, 8869844, 9397273, 9956063, 10548082, 11175303
    .word 11839822, 12543854, 13289750, 14080000, 14917240, 15804264
# waveform per instrument group (program / 8)
mus_wavetab:
    .byte W_SQUARE, W_TRI, W_SQUARE, W_SAW, W_TRI, W_SAW, W_SAW, W_SAW
    .byte W_SQUARE, W_TRI, W_SQUARE, W_TRI, W_SAW, W_TRI, W_TRI, W_NOISE
# rate candidates: virtio rate code, Hz
snd_rates:
    .word 4, 22050, 6, 44100, 7, 48000, 5, 32000, 3, 16000, -1, 0
s_nosound:  .asciz "-nosound"
s_nosfx:    .asciz "-nosfx"
s_nomusic:  .asciz "-nomusic"

.section .bss
.balign 16
ctl_desc:   .space 16*CTLQ_NUM
.balign 16
ctl_avail:  .space 6+2*CTLQ_NUM
.balign 16
ctl_used:   .space 6+8*CTLQ_NUM
.balign 16
ctl_req:    .space 64
.balign 16
ctl_resp:   .space 4+32*MAXSTREAMS+16
.balign 16
tx_desc:    .space 16*TXQ_NUM
.balign 16
tx_avail:   .space 6+2*TXQ_NUM
.balign 16
tx_used:    .space 6+8*TXQ_NUM
.balign 16
tx_status:  .space 8*NBUF
.balign 16
tx_bufs:    .space TXBUFSZ*NBUF
.balign 16
mix_acc:    .space 8*PERIOD
.balign 16
mix_ch:     .space 32*MIX_CHANNELS
mus_voices: .space SIZEOF_VOICE*NVOICES
mus_chan:   .space 16*16
mus_lastvol: .space 4*16
mus_topinc: .space 4*12
.balign 8
mid_tracks: .space SIZEOF_TRACK*MID_MAXTRACKS

.section .text

# ---------------------------------------------------------------- control queue
# ctl_cmd(a0 = request length, a1 = response length) -> a0 = status (0 on timeout)
ctl_cmd:
    FENTER 2
    la t0, ctl_desc
    la t1, ctl_req
    sd t1, 0(t0)
    sw a0, 8(t0)
    li t2, 1                    # NEXT
    sh t2, 12(t0)
    sh t2, 14(t0)
    la t1, ctl_resp
    sd t1, 16(t0)
    sw a1, 24(t0)
    li t2, 2                    # WRITE
    sh t2, 28(t0)
    sh zero, 30(t0)
    sw zero, 0(t1)
    la t0, ctl_avail
    lhu t1, 2(t0)
    andi t2, t1, CTLQ_NUM-1
    slli t2, t2, 1
    add t2, t2, t0
    sh zero, 4(t2)
    fence
    addi t1, t1, 1
    sh t1, 2(t0)
    fence
    la t0, snd_base
    ld t0, 0(t0)
    sw zero, VM_QUEUENOTIFY(t0)
    call I_GetTimeUS
    mv s0, a0
1:  fence
    la t0, ctl_used
    lhu t1, 2(t0)
    la t2, ctl_lastused
    lhu t3, 0(t2)
    bne t1, t3, 2f
    call I_GetTimeUS
    sub t0, a0, s0
    li t1, 500000
    bltu t0, t1, 1b
    li a0, 0
    j 9f
2:  addi t3, t3, 1
    sh t3, 0(t2)
    fence
    la t0, ctl_resp
    lwu a0, 0(t0)
9:  FLEAVE 2

# ctl_simple(a0 = code) : request {code, stream id} -> a0 = 1 if OK
ctl_simple:
    FENTER 0
    la t0, ctl_req
    sw a0, 0(t0)
    la t1, snd_stream
    lw t1, 0(t1)
    sw t1, 4(t0)
    li a0, 8
    li a1, 4
    call ctl_cmd
    li t0, S_OK
    xor a0, a0, t0
    seqz a0, a0
    FLEAVE 0

# mus_setrate(): note increments for the output rate
mus_setrate:
    la t0, snd_rate
    lw t1, 0(t0)
    li t2, 1000
    mul t1, t1, t2
    la t3, mus_freqmhz
    la t4, mus_topinc
    li t5, 12
1:  lwu t2, 0(t3)
    slli t2, t2, 32
    divu t2, t2, t1
    sw t2, 0(t4)
    addi t3, t3, 4
    addi t4, t4, 4
    addi t5, t5, -1
    bnez t5, 1b
    ret

# I_SfxEnabled() -> 1 if sound effects are output
.globl I_SfxEnabled
I_SfxEnabled:
    la t0, snd_on
    lw a0, 0(t0)
    la t0, snd_nosfx
    lw t1, 0(t0)
    beqz t1, 1f
    li a0, 0
1:  ret

# ---------------------------------------------------------------- init
.globl I_InitSound
I_InitSound:
    FENTER 6
    la t0, snd_inited
    li t1, 1
    sw t1, 0(t0)
    la t0, mus_lastvol
    li t1, 127
    li t2, 16
1:  sw t1, 0(t0)
    addi t0, t0, 4
    addi t2, t2, -1
    bnez t2, 1b
    call mus_resetchannels
    call mus_setrate
    call I_GetTimeUS
    la t0, snd_lasttime
    sd a0, 0(t0)
    la a0, s_nosound
    call M_CheckParm
    beqz a0, 2f
    la t0, snd_nosfx
    li t1, 1
    sw t1, 0(t0)
    la t0, snd_nomus
    sw t1, 0(t0)
2:  la a0, s_nosfx
    call M_CheckParm
    beqz a0, 3f
    la t0, snd_nosfx
    li t1, 1
    sw t1, 0(t0)
3:  la a0, s_nomusic
    call M_CheckParm
    beqz a0, 4f
    la t0, snd_nomus
    li t1, 1
    sw t1, 0(t0)
4:  la t0, snd_nosfx
    lw t1, 0(t0)
    la t0, snd_nomus
    lw t2, 0(t0)
    and t1, t1, t2
    bnez t1, 99f
    li a0, SND_DEVID
    call virtio_find
    beqz a0, 99f
    mv s0, a0
    la t0, snd_base
    sd s0, 0(t0)
    call virtio_begin
    beqz a0, 99f
    mv a0, s0
    li a1, 0
    la a2, ctl_desc
    la a3, ctl_avail
    la a4, ctl_used
    li a5, CTLQ_NUM
    call virtio_queue
    mv a0, s0
    li a1, 2
    la a2, tx_desc
    la a3, tx_avail
    la a4, tx_used
    li a5, TXQ_NUM
    call virtio_queue
    mv a0, s0
    call virtio_ready
    # query the streams
    lwu s1, VSND_STREAMS(s0)
    beqz s1, 99f
    li t0, MAXSTREAMS
    bleu s1, t0, 5f
    mv s1, t0
5:  la t0, ctl_req
    li t1, R_PCM_INFO
    sw t1, 0(t0)
    sw zero, 4(t0)
    sw s1, 8(t0)
    li t1, 32
    sw t1, 12(t0)
    li a0, 16
    slli a1, s1, 5
    addi a1, a1, 4
    call ctl_cmd
    li t0, S_OK
    bne a0, t0, 99f
    # first output stream with S16 and 2 channels
    li s2, 0
6:  bgeu s2, s1, 99f
    la t0, ctl_resp+4
    slli t1, s2, 5
    add s3, t0, t1
    lbu t1, 24(s3)              # direction
    bnez t1, 7f
    lwu t1, 8(s3)               # formats (low word)
    srli t1, t1, FMT_S16
    andi t1, t1, 1
    beqz t1, 7f
    lbu t1, 25(s3)
    li t2, 2
    bgtu t1, t2, 7f
    lbu t1, 26(s3)
    bltu t1, t2, 7f
    j 8f
7:  addi s2, s2, 1
    j 6b
8:  la t0, snd_stream
    sw s2, 0(t0)
    lwu s4, 16(s3)              # supported rates (low word)
    la s5, snd_rates
10: lw t0, 0(s5)
    bltz t0, 99f
    srl t1, s4, t0
    andi t1, t1, 1
    beqz t1, 11f
    la t2, ctl_req
    li t1, R_PCM_SET_PARAMS
    sw t1, 0(t2)
    sw s2, 4(t2)
    li t1, NBUF*PERIOD*4
    sw t1, 8(t2)
    li t1, PERIOD*4
    sw t1, 12(t2)
    sw zero, 16(t2)
    li t1, 2
    sb t1, 20(t2)
    li t1, FMT_S16
    sb t1, 21(t2)
    sb t0, 22(t2)
    sb zero, 23(t2)
    li a0, 24
    li a1, 4
    call ctl_cmd
    li t0, S_OK
    beq a0, t0, 12f
    beqz a0, 99f
11: addi s5, s5, 8
    j 10b
12: lw t0, 4(s5)
    la t1, snd_rate
    sw t0, 0(t1)
    call mus_setrate
    li a0, R_PCM_PREPARE
    call ctl_simple
    beqz a0, 99f
    li a0, R_PCM_START
    call ctl_simple
    beqz a0, 99f
    # transmit descriptors: pair (2i, 2i+1) = buffer i, status i
    la t0, tx_desc
    la t1, tx_bufs
    la t2, tx_status
    la t6, snd_stream
    lw t6, 0(t6)
    li t3, 0
13: sw t6, 0(t1)                # header: stream id
    sd t1, 0(t0)
    li t4, TXDATA
    sw t4, 8(t0)
    li t4, 1
    sh t4, 12(t0)
    slli t4, t3, 1
    addi t4, t4, 1
    sh t4, 14(t0)
    sd t2, 16(t0)
    li t4, 8
    sw t4, 24(t0)
    li t4, 2
    sh t4, 28(t0)
    sh zero, 30(t0)
    addi t0, t0, 32
    addi t1, t1, TXBUFSZ
    addi t2, t2, 8
    addi t3, t3, 1
    li t4, NBUF
    blt t3, t4, 13b
    la t0, tx_free
    li t1, (1<<NBUF)-1
    sw t1, 0(t0)
    la t0, snd_on
    li t1, 1
    sw t1, 0(t0)
99: FLEAVE 6

# ---------------------------------------------------------------- sound effects
# I_StartSound(a0 = channel, a1 = lump number or -1, a2 = volume 0..127, a3 = direction)
.globl I_StartSound
I_StartSound:
    li t0, MIX_CHANNELS
    bgeu a0, t0, 9f
    la t0, mix_ch
    slli t1, a0, 5
    add t6, t0, t1
    sd zero, MX_DATA(t6)
    bltz a1, 9f
    la t0, lumpinfo
    ld t0, 0(t0)
    li t1, SIZEOF_LUMPINFO
    mul t1, a1, t1
    add t0, t0, t1
    ld t1, LI_DATA(t0)
    lw t2, LI_SIZE(t0)
    li t3, 8
    blt t2, t3, 9f
    lhu t3, 0(t1)
    li t4, 3
    bne t3, t4, 9f
    lhu t3, 2(t1)               # sample rate
    lwu t4, 4(t1)               # sample count
    addi t5, t2, -8
    bgtu t4, t5, 9f
    li t5, 48
    bleu t4, t5, 9f
    addi t4, t4, -32
    sw t4, MX_LEN(t6)
    bnez t3, 1f
    li t3, 11025
1:  slli t3, t3, 16
    la t5, snd_rate
    lw t5, 0(t5)
    divu t3, t3, t5
    sw t3, MX_STEP(t6)
    sd zero, MX_POS(t6)
    addi t1, t1, 8+16
    sd t1, MX_DATA(t6)
    j mix_setvol
9:  ret

# I_UpdateSoundParams(a0 = channel, a1 = volume, a2 = direction)
.globl I_UpdateSoundParams
I_UpdateSoundParams:
    li t0, MIX_CHANNELS
    bgeu a0, t0, 9f
    la t0, mix_ch
    slli t1, a0, 5
    add t6, t0, t1
    mv a3, a2
    mv a2, a1
# mix_setvol(t6 = mixer channel, a2 = volume, a3 = direction)
mix_setvol:
    li t0, 254
    subw t0, t0, a3
    mulw t0, t0, a2
    li t1, 127
    divw t0, t0, t1
    sw t0, MX_LVOL(t6)
    mulw t0, a3, a2
    divw t0, t0, t1
    sw t0, MX_RVOL(t6)
9:  ret

# I_StopSound(a0 = channel)
.globl I_StopSound
I_StopSound:
    li t0, MIX_CHANNELS
    bgeu a0, t0, 9f
    la t0, mix_ch
    slli t1, a0, 5
    add t0, t0, t1
    sd zero, MX_DATA(t0)
9:  ret

# I_SoundIsPlaying(a0 = channel) -> bool
.globl I_SoundIsPlaying
I_SoundIsPlaying:
    li t0, MIX_CHANNELS
    bgeu a0, t0, 8f
    la t0, mix_ch
    slli t1, a0, 5
    add t0, t0, t1
    ld a0, MX_DATA(t0)
    snez a0, a0
    ret
8:  li a0, 0
    ret

# mix_advance(a0 = frames): advance all channels without output
mix_advance:
    la t0, mix_ch
    li t1, MIX_CHANNELS
1:  ld t2, MX_DATA(t0)
    beqz t2, 2f
    lwu t3, MX_STEP(t0)
    mul t3, t3, a0
    ld t4, MX_POS(t0)
    add t4, t4, t3
    sd t4, MX_POS(t0)
    srli t4, t4, 16
    lwu t3, MX_LEN(t0)
    bltu t4, t3, 2f
    sd zero, MX_DATA(t0)
2:  addi t0, t0, 32
    addi t1, t1, -1
    bnez t1, 1b
    ret

# mix_period(a0 = output samples): mixes PERIOD frames of 16-bit stereo
mix_period:
    FENTER 4
    mv s0, a0
    la t0, mix_acc
    li t1, PERIOD
1:  sd zero, 0(t0)
    addi t0, t0, 8
    addi t1, t1, -1
    bnez t1, 1b
    # sound effects
    la s1, mix_ch
    li s2, 0
2:  ld a1, MX_DATA(s1)
    beqz a1, 8f
    li t0, MIX_AUDIBLE
    bge s2, t0, 7f
    la t0, snd_nosfx
    lw t0, 0(t0)
    bnez t0, 7f
    la a0, mix_acc
    lwu a2, MX_LEN(s1)
    lwu a3, MX_STEP(s1)
    ld a4, MX_POS(s1)
    lw a5, MX_LVOL(s1)
    lw a6, MX_RVOL(s1)
    li a7, PERIOD
3:  srli t0, a4, 16
    bgeu t0, a2, 6f
    add t1, a1, t0
    lbu t1, 0(t1)
    addi t1, t1, -128
    mul t2, t1, a5
    lw t3, 0(a0)
    addw t3, t3, t2
    sw t3, 0(a0)
    mul t2, t1, a6
    lw t3, 4(a0)
    addw t3, t3, t2
    sw t3, 4(a0)
    add a4, a4, a3
    addi a0, a0, 8
    addi a7, a7, -1
    bnez a7, 3b
    sd a4, MX_POS(s1)
    srli t0, a4, 16
    bltu t0, a2, 8f
6:  sd zero, MX_DATA(s1)
    j 8f
7:  # inaudible channel: only advance
    lwu t3, MX_STEP(s1)
    li t4, PERIOD
    mul t3, t3, t4
    ld t4, MX_POS(s1)
    add t4, t4, t3
    sd t4, MX_POS(s1)
    srli t4, t4, 16
    lwu t3, MX_LEN(s1)
    bltu t4, t3, 8f
    sd zero, MX_DATA(s1)
8:  addi s1, s1, 32
    addi s2, s2, 1
    li t0, MIX_CHANNELS
    blt s2, t0, 2b
    # music
    la t0, snd_nomus
    lw t0, 0(t0)
    bnez t0, 10f
    la a0, mix_acc
    li a1, PERIOD
    call mus_render
10: # clip and store
    la t0, mix_acc
    li t1, 2*PERIOD
    li t2, 32767
    li t3, -32768
11: lw t4, 0(t0)
    ble t4, t2, 12f
    mv t4, t2
12: bge t4, t3, 13f
    mv t4, t3
13: sh t4, 0(s0)
    addi t0, t0, 4
    addi s0, s0, 2
    addi t1, t1, -1
    bnez t1, 11b
    FLEAVE 4

# I_UpdateSound(): keeps the device's buffers filled (never blocks)
.globl I_UpdateSound
I_UpdateSound:
    FENTER 4
    la t0, snd_inited
    lw t0, 0(t0)
    beqz t0, 99f
    la t0, snd_on
    lw t0, 0(t0)
    bnez t0, 20f
    # no device: advance the channels by wall-clock time
    call I_GetTimeUS
    la t0, snd_lasttime
    ld t1, 0(t0)
    sd a0, 0(t0)
    sub t1, a0, t1
    bltz t1, 99f
    la t2, snd_rate
    lw t2, 0(t2)
    mul t1, t1, t2
    la t0, snd_timeacc
    ld t3, 0(t0)
    add t3, t3, t1
    li t4, 1000000
    divu a0, t3, t4
    remu t3, t3, t4
    sd t3, 0(t0)
    beqz a0, 99f
    call mix_advance
    j 99f
20: la t0, snd_base
    ld s0, 0(t0)
    lw t1, VM_INTSTATUS(s0)
    sw t1, VM_INTACK(s0)
    fence
    # reclaim finished buffers
    la t0, tx_used
    lhu t1, 2(t0)
    la t2, tx_lastused
    lhu t3, 0(t2)
    la t5, tx_free
    lw t6, 0(t5)
21: beq t1, t3, 22f
    andi t4, t3, TXQ_NUM-1
    slli t4, t4, 3
    add t4, t4, t0
    lwu t4, 4(t4)               # head descriptor id
    srli t4, t4, 1
    li a0, 1
    sll a0, a0, t4
    or t6, t6, a0
    addi t3, t3, 1
    slli t3, t3, 48
    srli t3, t3, 48
    j 21b
22: sh t3, 0(t2)
    sw t6, 0(t5)
    # refill
    li s1, 0                    # buffer index
    li s2, 0                    # submitted any
23: la t5, tx_free
    lw t6, 0(t5)
    srl t0, t6, s1
    andi t0, t0, 1
    beqz t0, 24f
    li t0, 1
    sll t0, t0, s1
    xor t6, t6, t0
    sw t6, 0(t5)
    la a0, tx_bufs+4
    li t0, TXBUFSZ
    mul t0, t0, s1
    add a0, a0, t0
    call mix_period
    la t0, tx_avail
    lhu t1, 2(t0)
    andi t2, t1, TXQ_NUM-1
    slli t2, t2, 1
    add t2, t2, t0
    slli t3, s1, 1
    sh t3, 4(t2)
    fence
    addi t1, t1, 1
    sh t1, 2(t0)
    li s2, 1
24: addi s1, s1, 1
    li t0, NBUF
    blt s1, t0, 23b
    beqz s2, 99f
    fence
    li t0, 2
    sw t0, VM_QUEUENOTIFY(s0)
99: FLEAVE 4

# ---------------------------------------------------------------- music
mus_resetchannels:
    la t0, mus_chan
    li t1, 16
    li t2, 100
    li t3, 128
1:  sw zero, MC_INSTR(t0)
    sw t2, MC_VOL(t0)
    sw t3, MC_BEND(t0)
    addi t0, t0, 16
    addi t1, t1, -1
    bnez t1, 1b
    ret

# mus_allvoices(a0 = new state for every sounding voice: 0 = silence, 2 = release)
mus_allvoices:
    la t0, mus_voices
    li t1, NVOICES
1:  lw t2, VO_STATE(t0)
    beqz t2, 2f
    sw a0, VO_STATE(t0)
2:  addi t0, t0, SIZEOF_VOICE
    addi t1, t1, -1
    bnez t1, 1b
    ret

# mus_chanvoices(a0 = channel, a1 = new state)
mus_chanvoices:
    la t0, mus_voices
    li t1, NVOICES
1:  lw t2, VO_STATE(t0)
    beqz t2, 2f
    lw t2, VO_CHAN(t0)
    bne t2, a0, 2f
    sw a1, VO_STATE(t0)
2:  addi t0, t0, SIZEOF_VOICE
    addi t1, t1, -1
    bnez t1, 1b
    ret

# mus_noteinc(a0 = note 0..127) -> a0 = phase increment
mus_noteinc:
    li t0, 12
    divuw t1, a0, t0
    remuw t2, a0, t0
    la t0, mus_topinc
    slli t2, t2, 2
    add t0, t0, t2
    lwu a0, 0(t0)
    li t0, 10
    sub t1, t0, t1
    srl a0, a0, t1
    ret

# mus_bendinc(a0 = base increment, a1 = bend 0..255) -> a0
mus_bendinc:
    addi a1, a1, -128
    li t0, 63
    bgez a1, 1f
    li t0, 56
1:  mul a1, a1, t0
    li t0, 65536
    add a1, a1, t0
    mul a0, a0, a1
    srli a0, a0, 16
    slli a0, a0, 32
    srli a0, a0, 32
    ret

# mus_rebend(a0 = channel): voices of the channel follow its bend
mus_rebend:
    FENTER 3
    mv s0, a0
    la t0, mus_chan
    slli t1, s0, 4
    add t0, t0, t1
    lw s2, MC_BEND(t0)
    la s1, mus_voices
1:  lw t0, VO_STATE(s1)
    beqz t0, 2f
    lw t0, VO_CHAN(s1)
    bne t0, s0, 2f
    lw t0, VO_PERC(s1)
    bnez t0, 2f
    lwu a0, VO_BASEINC(s1)
    mv a1, s2
    call mus_bendinc
    sw a0, VO_INC(s1)
2:  addi s1, s1, SIZEOF_VOICE
    la t0, mus_voices+SIZEOF_VOICE*NVOICES
    bltu s1, t0, 1b
    FLEAVE 3

# mus_noteoff(a0 = channel, a1 = note)
mus_noteoff:
    la t0, mus_voices
    li t1, NVOICES
1:  lw t2, VO_STATE(t0)
    li t3, 1
    bne t2, t3, 2f
    lw t2, VO_CHAN(t0)
    bne t2, a0, 2f
    lw t2, VO_NOTE(t0)
    bne t2, a1, 2f
    lw t2, VO_PERC(t0)
    bnez t2, 2f
    li t3, 2
    sw t3, VO_STATE(t0)
2:  addi t0, t0, SIZEOF_VOICE
    addi t1, t1, -1
    bnez t1, 1b
    ret

# mus_noteon(a0 = channel, a1 = note, a2 = note volume)
mus_noteon:
    beqz a2, mus_noteoff
    FENTER 5
    mv s0, a0
    mv s1, a1
    mv s2, a2
    li t0, 15
    bne s0, t0, 1f
    li t0, 35
    blt s1, t0, 99f
    li t0, 81
    bgt s1, t0, 99f
1:  # choose a voice: a free one, else the oldest
    la t0, mus_voices
    li t1, NVOICES
    mv s3, t0
    li t4, -1
2:  lw t2, VO_STATE(t0)
    beqz t2, 4f
    lwu t2, VO_AGE(t0)
    bgeu t2, t4, 3f
    mv t4, t2
    mv s3, t0
3:  addi t0, t0, SIZEOF_VOICE
    addi t1, t1, -1
    bnez t1, 2b
    j 5f
4:  mv s3, t0
5:  la t0, mus_age
    lw t1, 0(t0)
    addi t1, t1, 1
    sw t1, 0(t0)
    sw t1, VO_AGE(s3)
    sw s0, VO_CHAN(s3)
    sw s1, VO_NOTE(s3)
    sw zero, VO_PHASE(s3)
    la t0, mus_chan
    slli t1, s0, 4
    add s4, t0, t1              # channel
    lw t0, MC_VOL(s4)
    mulw t0, t0, s2
    srliw t0, t0, 3             # amplitude
    li t1, 15
    bne s0, t1, 6f
    # percussion
    li t1, 1
    sw t1, VO_PERC(s3)
    li t1, 36
    bgt s1, t1, 7f
    li t1, W_TRI                # bass drum: low thump
    sw t1, VO_WAVE(s3)
    li a0, 33
    j 8f
7:  li t1, W_NOISE
    sw t1, VO_WAVE(s3)
    srliw t0, t0, 1
    addi a0, s1, 40
    li t1, 127
    ble a0, t1, 8f
    mv a0, t1
8:  sw t0, VO_AMP(s3)
    sw t0, VO_PEAK(s3)
    call mus_noteinc
    sw a0, VO_BASEINC(s3)
    sw a0, VO_INC(s3)
    j 9f
6:  sw zero, VO_PERC(s3)
    lw t1, MC_INSTR(s4)
    srli t1, t1, 3
    la t2, mus_wavetab
    add t2, t2, t1
    lbu t1, 0(t2)
    sw t1, VO_WAVE(s3)
    li t2, W_SAW
    beq t1, t2, 61f
    li t2, W_TRI
    beq t1, t2, 61f
    srliw t0, t0, 1             # square and noise: half amplitude
61: sw t0, VO_AMP(s3)
    sw t0, VO_PEAK(s3)
    mv a0, s1
    call mus_noteinc
    sw a0, VO_BASEINC(s3)
    lw a1, MC_BEND(s4)
    call mus_bendinc
    sw a0, VO_INC(s3)
9:  li t0, 1
    sw t0, VO_STATE(s3)
99: FLEAVE 5

# mus_midich(a0 = MUS channel) -> a0 = MIDI channel (assigned on first appearance)
mus_midich:
    li t0, 15
    bne a0, t0, 1f
    li a0, 9
    ret
1:  la t0, mus_chan
    slli t1, a0, 4
    add t0, t0, t1
    lw a0, MC_MIDI(t0)
    bgez a0, 9f
    la t1, mus_nextmidi
    lw a0, 0(t1)
    li t2, 9
    bne a0, t2, 2f
    li a0, 10
2:  addi t2, a0, 1
    sw t2, 0(t1)
    sw a0, MC_MIDI(t0)
9:  ret

# mus_validate(a0 = lump, a1 = length) -> a0 = score start or 0 if invalid
mus_validate:
    li t0, 16
    blt a1, t0, 8f
1:  lhu t0, 6(a0)
    add a2, a0, t0              # start
    add a3, a0, a1              # end
    mv t6, a2
2:  bgeu t6, a3, 8f
    lbu t0, 0(t6)
    addi t6, t6, 1
    srli t1, t0, 4
    andi t1, t1, 7
    beqz t1, 3f                 # release: 1 byte
    li t2, 1
    beq t1, t2, 4f
    li t2, 2
    beq t1, t2, 3f
    li t2, 3
    beq t1, t2, 5f
    li t2, 4
    beq t1, t2, 6f
    li t2, 6
    beq t1, t2, 9f
    j 8f
3:  bgeu t6, a3, 8f
    addi t6, t6, 1
    j 7f
4:  bgeu t6, a3, 8f
    lbu t2, 0(t6)
    addi t6, t6, 1
    andi t2, t2, 0x80
    beqz t2, 7f
    j 3b
5:  bgeu t6, a3, 8f
    lbu t2, 0(t6)
    addi t6, t6, 1
    addi t2, t2, -10
    li t3, 5
    bgeu t2, t3, 8f
    j 7f
6:  addi t2, t6, 1
    bgeu t2, a3, 8f
    lbu t2, 0(t6)
    addi t6, t6, 2
    li t3, 9
    bgtu t2, t3, 8f
7:  andi t0, t0, 0x80
    beqz t0, 2b
71: bgeu t6, a3, 8f
    lbu t2, 0(t6)
    addi t6, t6, 1
    andi t2, t2, 0x80
    bnez t2, 71b
    j 2b
8:  li a0, 0
    ret
9:  mv a0, a2
    ret

# mus_tick(): one 1/140 s step: envelopes, then score events
mus_tick:
    FENTER 6
    la t0, mus_voices
    li t1, NVOICES
1:  lw t2, VO_STATE(t0)
    beqz t2, 5f
    lw t3, VO_AMP(t0)
    lw t4, VO_PERC(t0)
    beqz t4, 2f
    sraiw t5, t3, 3
    j 4f
2:  li t4, 2
    bne t2, t4, 3f
    sraiw t5, t3, 2
    addi t5, t5, 1
    j 4f
3:  lw t4, VO_PEAK(t0)
    sraiw t4, t4, 2
    li t5, 0
    ble t3, t4, 4f
    sraiw t5, t3, 7
4:  subw t3, t3, t5
    sw t3, VO_AMP(t0)
    li t4, 4
    bge t3, t4, 5f
    sw zero, VO_STATE(t0)
5:  addi t0, t0, SIZEOF_VOICE
    addi t1, t1, -1
    bnez t1, 1b
    # events
    la t0, mus_on
    lw t0, 0(t0)
    beqz t0, 99f
    la t0, mus_pausedf
    lw t0, 0(t0)
    bnez t0, 99f
    la t0, mus_kind
    lw t0, 0(t0)
    beqz t0, 6f
    call mid_tick
    j 99f
6:  la t0, mus_wait
    lw t1, 0(t0)
    blez t1, 10f
    addi t1, t1, -1
    sw t1, 0(t0)
    bnez t1, 99f
10: la t0, mus_pos
    ld s0, 0(t0)
    li s5, 4096                 # guard against scores without waiting times
11: addi s5, s5, -1
    beqz s5, 90f
    lbu s3, 0(s0)
    addi s0, s0, 1
    andi s2, s3, 15
    mv a0, s2
    call mus_midich
    mv s4, a0
    la t0, mus_chan
    slli t1, s2, 4
    add s1, t0, t1              # channel entry
    srli t0, s3, 4
    andi t0, t0, 7
    beqz t0, 20f
    li t1, 1
    beq t0, t1, 21f
    li t1, 2
    beq t0, t1, 22f
    li t1, 3
    beq t0, t1, 23f
    li t1, 4
    beq t0, t1, 24f
    # 6: end of score
    la t0, mus_loop
    lw t0, 0(t0)
    beqz t0, 26f
    la t0, mus_start
    ld s0, 0(t0)
    call mus_resetchannels
    j 11b
26: la t0, mus_on
    sw zero, 0(t0)
    li a0, 2
    call mus_allvoices
    j 99f
20: lbu a1, 0(s0)
    addi s0, s0, 1
    andi a1, a1, 127
    mv a0, s2
    call mus_noteoff
    j 30f
21: lbu a1, 0(s0)
    addi s0, s0, 1
    la t0, mus_lastvol
    slli t1, s4, 2
    add t0, t0, t1
    andi t2, a1, 0x80
    beqz t2, 211f
    lbu t2, 0(s0)
    addi s0, s0, 1
    andi t2, t2, 127
    sw t2, 0(t0)
211: lw a2, 0(t0)
    andi a1, a1, 127
    mv a0, s2
    call mus_noteon
    j 30f
22: lbu t0, 0(s0)
    addi s0, s0, 1
    sw t0, MC_BEND(s1)
    mv a0, s2
    call mus_rebend
    j 30f
23: lbu t0, 0(s0)
    addi s0, s0, 1
    li t1, 10
    bne t0, t1, 231f
    mv a0, s2
    li a1, 0
    call mus_chanvoices
    j 30f
231: li t1, 11
    bne t0, t1, 232f
    mv a0, s2
    li a1, 2
    call mus_chanvoices
    j 30f
232: li t1, 14
    bne t0, t1, 30f
    li t0, 128
    sw t0, MC_BEND(s1)
    mv a0, s2
    call mus_rebend
    j 30f
24: lbu t0, 0(s0)
    lbu t1, 1(s0)
    addi s0, s0, 2
    bnez t0, 241f
    andi t1, t1, 127
    sw t1, MC_INSTR(s1)
    j 30f
241: li t2, 3
    bne t0, t2, 30f
    li t2, 127
    ble t1, t2, 242f
    mv t1, t2
242: sw t1, MC_VOL(s1)
30: andi t0, s3, 0x80
    beqz t0, 11b
    li t1, 0
31: lbu t2, 0(s0)
    addi s0, s0, 1
    slliw t1, t1, 7
    andi t3, t2, 127
    or t1, t1, t3
    andi t2, t2, 0x80
    bnez t2, 31b
    beqz t1, 11b
    la t0, mus_wait
    sw t1, 0(t0)
90: la t0, mus_pos
    sd s0, 0(t0)
99: FLEAVE 6

# mus_synth(a0 = accumulator, a1 = frames): adds the sounding voices
mus_synth:
    FENTER 4
    mv s0, a0
    mv s1, a1
    la s2, mus_voices
    la t0, mus_volume
    lw s3, 0(t0)
1:  lw t0, VO_STATE(s2)
    beqz t0, 9f
    lw a2, VO_AMP(s2)
    mulw a2, a2, s3
    sraiw a2, a2, 7             # effective amplitude
    lw a3, VO_PHASE(s2)
    lw a4, VO_INC(s2)
    mv a0, s0
    mv a1, s1
    lw t0, VO_WAVE(s2)
    li t1, W_TRI
    beq t0, t1, 30f
    li t1, W_SAW
    beq t0, t1, 40f
    li t1, W_NOISE
    beq t0, t1, 50f
    # square
20: addw a3, a3, a4
    mv t0, a2
    bgez a3, 21f
    neg t0, a2
21: lw t1, 0(a0)
    addw t1, t1, t0
    sw t1, 0(a0)
    lw t1, 4(a0)
    addw t1, t1, t0
    sw t1, 4(a0)
    addi a0, a0, 8
    addi a1, a1, -1
    bnez a1, 20b
    j 8f
30: addw a3, a3, a4
    sraiw t0, a3, 15
    sraiw t1, t0, 31
    xor t0, t0, t1
    sub t0, t0, t1              # 0..65536
    addi t0, t0, -2048
    addi t0, t0, -2048
    li t1, 32768-4096
    sub t0, t0, t1
    mulw t0, t0, a2
    sraiw t0, t0, 15
    lw t1, 0(a0)
    addw t1, t1, t0
    sw t1, 0(a0)
    lw t1, 4(a0)
    addw t1, t1, t0
    sw t1, 4(a0)
    addi a0, a0, 8
    addi a1, a1, -1
    bnez a1, 30b
    j 8f
40: addw a3, a3, a4
    sraiw t0, a3, 16
    mulw t0, t0, a2
    sraiw t0, t0, 15
    lw t1, 0(a0)
    addw t1, t1, t0
    sw t1, 0(a0)
    lw t1, 4(a0)
    addw t1, t1, t0
    sw t1, 4(a0)
    addi a0, a0, 8
    addi a1, a1, -1
    bnez a1, 40b
    j 8f
50: lw a5, VO_NOISE(s2)
    la t2, mus_lfsr
    lw a6, 0(t2)
    li a7, 1103515245
51: slli t0, a3, 32
    srli t0, t0, 32
    addw a3, a3, a4
    slli t1, a3, 32
    srli t1, t1, 32
    bgeu t1, t0, 52f            # no wrap: hold the value
    mulw a6, a6, a7
    addiw a6, a6, 1234
    sraiw t0, a6, 16
    mulw a5, t0, a2
    sraiw a5, a5, 15
52: lw t1, 0(a0)
    addw t1, t1, a5
    sw t1, 0(a0)
    lw t1, 4(a0)
    addw t1, t1, a5
    sw t1, 4(a0)
    addi a0, a0, 8
    addi a1, a1, -1
    bnez a1, 51b
    sw a5, VO_NOISE(s2)
    la t2, mus_lfsr
    sw a6, 0(t2)
8:  sw a3, VO_PHASE(s2)
9:  addi s2, s2, SIZEOF_VOICE
    la t0, mus_voices+SIZEOF_VOICE*NVOICES
    bltu s2, t0, 1b
    FLEAVE 4

# mus_render(a0 = accumulator, a1 = frames)
mus_render:
    FENTER 3
    mv s0, a0
    mv s1, a1
1:  beqz s1, 9f
    la t0, mus_ticklen
    lw t1, 0(t0)
    bnez t1, 2f
    call mus_tick
    la t0, mus_tickfrac
    lw t1, 0(t0)
    la t2, snd_rate
    lw t2, 0(t2)
    add t1, t1, t2
    li t3, 140
    divu t4, t1, t3
    remu t1, t1, t3
    sw t1, 0(t0)
    la t0, mus_ticklen
    sw t4, 0(t0)
    j 1b
2:  mv s2, t1
    bleu s2, s1, 3f
    mv s2, s1
3:  mv a0, s0
    mv a1, s2
    call mus_synth
    la t0, mus_ticklen
    lw t1, 0(t0)
    sub t1, t1, s2
    sw t1, 0(t0)
    slli t0, s2, 3
    add s0, s0, t0
    sub s1, s1, s2
    j 1b
9:  FLEAVE 3

# ---------------------------------------------------------------- MIDI files (spec 11 §7: "MThd", shorter than 98304 bytes)
# mid_be(a0 = pointer, a1 = number of bytes) -> a0 = big-endian value
mid_be:
    li t0, 0
1:  lbu t1, 0(a0)
    slli t0, t0, 8
    or t0, t0, t1
    addi a0, a0, 1
    addi a1, a1, -1
    bnez a1, 1b
    mv a0, t0
    ret

# mid_validate(a0 = lump, a1 = length) -> a0 = 1 if the file can be played
mid_validate:
    FENTER 6
    mv s0, a0
    add s1, a0, a1              # end of lump
    li t0, 14
    blt a1, t0, 8f
    addi a0, s0, 4
    li a1, 4
    call mid_be
    li t0, 6
    bltu a0, t0, 8f
    addi s2, a0, 8
    add s2, s2, s0              # first chunk after the header
    addi a0, s0, 10
    li a1, 2
    call mid_be
    mv s3, a0                   # number of tracks
    addi a0, s0, 12
    li a1, 2
    call mid_be
    beqz a0, 8f
    li t0, 0x8000
    and t0, a0, t0
    bnez t0, 8f                 # SMPTE timing not supported
    la t0, mid_division
    sw a0, 0(t0)
    li s4, 0                    # tracks found
    la s5, mid_tracks
1:  bgeu s4, s3, 5f
    li t0, MID_MAXTRACKS
    bgeu s4, t0, 5f
    addi t0, s2, 8
    bgtu t0, s1, 5f
    addi a0, s2, 4
    li a1, 4
    call mid_be
    addi t2, s2, 8              # chunk data
    add t3, t2, a0              # chunk end
    lbu t0, 0(s2)
    li t1, 'M'
    bne t0, t1, 4f
    lbu t0, 1(s2)
    li t1, 'T'
    bne t0, t1, 4f
    lbu t0, 2(s2)
    li t1, 'r'
    bne t0, t1, 4f
    lbu t0, 3(s2)
    li t1, 'k'
    bne t0, t1, 4f
    mv t4, t3
    bleu t4, s1, 2f
    mv t4, s1
2:  sd t2, TR_BEGIN(s5)
    sd t4, TR_END(s5)
    addi s5, s5, SIZEOF_TRACK
    addi s4, s4, 1
4:  mv s2, t3
    bgeu s2, s1, 5f
    j 1b
5:  la t0, mid_ntracks
    sw s4, 0(t0)
    snez a0, s4
    j 9f
8:  li a0, 0
9:  FLEAVE 6

# mid_var(): reads a variable-length number at s2 (limit s3) -> a0 value, a1 = 1 if ok.
# (private convention: called from functions that keep the read pointer in s2, the end in s3)
mid_var:
    li a0, 0
    li t1, 4
1:  bgeu s2, s3, 8f
    lbu t0, 0(s2)
    addi s2, s2, 1
    slli a0, a0, 7
    andi t2, t0, 127
    or a0, a0, t2
    andi t0, t0, 0x80
    beqz t0, 2f
    addi t1, t1, -1
    bnez t1, 1b
8:  li a1, 0
    ret
2:  li a1, 1
    ret

# mid_restart(): all tracks to their beginning
mid_restart:
    FENTER 5
    la t0, mid_tempo
    li t1, 500000
    sw t1, 0(t0)
    la t0, mid_cur
    sd zero, 0(t0)
    la t0, mid_acc
    sd zero, 0(t0)
    call mus_resetchannels
    la s0, mid_tracks
    la t0, mid_ntracks
    lw s1, 0(t0)
1:  beqz s1, 9f
    ld s2, TR_BEGIN(s0)
    ld s3, TR_END(s0)
    sw zero, TR_STATUS(s0)
    call mid_var
    bnez a1, 2f
    li a0, -1
2:  sd a0, TR_NEXT(s0)
    sd s2, TR_PTR(s0)
    addi s0, s0, SIZEOF_TRACK
    addi s1, s1, -1
    j 1b
9:  FLEAVE 5

# mid_event(a0 = track): plays the track's next event and reads the following waiting time
mid_event:
    FENTER 6
    mv s0, a0
    ld s2, TR_PTR(s0)
    ld s3, TR_END(s0)
    bgeu s2, s3, 80f
    lbu t0, 0(s2)
    li t1, 0x80
    bltu t0, t1, 1f
    addi s2, s2, 1
    li t1, 0xF0
    bgeu t0, t1, 2f
    sw t0, TR_STATUS(s0)
    j 2f
1:  lw t0, TR_STATUS(s0)
    beqz t0, 80f
2:  mv s1, t0                   # status
    li t1, 0xFF
    bne s1, t1, 10f
    # meta event
    bgeu s2, s3, 80f
    lbu s4, 0(s2)
    addi s2, s2, 1
    call mid_var
    beqz a1, 80f
    li t0, 0x2F
    beq s4, t0, 80f
    add t1, s2, a0
    bgtu t1, s3, 80f
    li t0, 0x51
    bne s4, t0, 3f
    li t0, 3
    bltu a0, t0, 3f
    mv s4, t1
    mv a0, s2
    li a1, 3
    call mid_be
    beqz a0, 4f
    la t0, mid_tempo
    sw a0, 0(t0)
4:  mv s2, s4
    j 70f
3:  mv s2, t1
    j 70f
10: li t1, 0xF0
    beq s1, t1, 11f
    li t1, 0xF7
    beq s1, t1, 11f
    li t1, 0xF0
    bgeu s1, t1, 80f
    j 12f
11: call mid_var                # system exclusive: skipped
    beqz a1, 80f
    add s2, s2, a0
    bgtu s2, s3, 80f
    j 70f
12: # channel message
    andi s4, s1, 15
    li t0, 9
    bne s4, t0, 13f
    li s4, 15
    j 14f
13: li t0, 15
    bne s4, t0, 14f
    li s4, 9
14: bgeu s2, s3, 80f
    lbu s5, 0(s2)               # first data byte
    addi s2, s2, 1
    andi s5, s5, 127
    srli t0, s1, 4
    li t1, 0xC
    beq t0, t1, 30f
    li t1, 0xD
    beq t0, t1, 70f
    bgeu s2, s3, 80f
    lbu t2, 0(s2)               # second data byte
    addi s2, s2, 1
    andi t2, t2, 127
    li t1, 0x8
    beq t0, t1, 20f
    li t1, 0x9
    beq t0, t1, 21f
    li t1, 0xB
    beq t0, t1, 22f
    li t1, 0xE
    beq t0, t1, 23f
    j 70f                       # aftertouch
20: mv a0, s4
    mv a1, s5
    call mus_noteoff
    j 70f
21: mv a0, s4
    mv a1, s5
    mv a2, t2
    call mus_noteon
    j 70f
22: la t0, mus_chan
    slli t1, s4, 4
    add t0, t0, t1
    li t1, 7
    bne s5, t1, 221f
    sw t2, MC_VOL(t0)
    j 70f
221: li t1, 120
    bne s5, t1, 222f
    mv a0, s4
    li a1, 0
    call mus_chanvoices
    j 70f
222: li t1, 123
    bne s5, t1, 223f
    mv a0, s4
    li a1, 2
    call mus_chanvoices
    j 70f
223: li t1, 121
    bne s5, t1, 70f
    li t1, 128
    sw t1, MC_BEND(t0)
    mv a0, s4
    call mus_rebend
    j 70f
23: slli t2, t2, 7
    or t2, t2, s5
    srli t2, t2, 6
    la t0, mus_chan
    slli t1, s4, 4
    add t0, t0, t1
    sw t2, MC_BEND(t0)
    mv a0, s4
    call mus_rebend
    j 70f
30: la t0, mus_chan
    slli t1, s4, 4
    add t0, t0, t1
    sw s5, MC_INSTR(t0)
70: # waiting time to the next event
    call mid_var
    beqz a1, 80f
    ld t0, TR_NEXT(s0)
    add t0, t0, a0
    sd t0, TR_NEXT(s0)
    sd s2, TR_PTR(s0)
    j 99f
80: li t0, -1
    sd t0, TR_NEXT(s0)
    sd s2, TR_PTR(s0)
99: FLEAVE 6

# mid_tick(): advances the MIDI file by 1/140 s
mid_tick:
    FENTER 6
    la t0, mid_division
    lw t1, 0(t0)
    li t2, 1000000
    mul t1, t1, t2
    la t0, mid_acc
    ld t3, 0(t0)
    add t3, t3, t1
    sd t3, 0(t0)
    li s5, 20000                # guard
    li s4, 0                    # restarted in this tick
1:  addi s5, s5, -1
    beqz s5, 9f
    la t0, mid_tracks
    la t1, mid_ntracks
    lw t1, 0(t1)
    li s1, -1
    li s2, 0
2:  beqz t1, 3f
    ld t2, TR_NEXT(t0)
    bgeu t2, s1, 21f
    mv s1, t2
    mv s2, t0
21: addi t0, t0, SIZEOF_TRACK
    addi t1, t1, -1
    j 2b
3:  bnez s2, 5f
    # all tracks ended
    la t0, mus_loop
    lw t0, 0(t0)
    beqz t0, 4f
    bnez s4, 9f
    li s4, 1
    call mid_restart
    j 1b
4:  la t0, mus_on
    sw zero, 0(t0)
    li a0, 2
    call mus_allvoices
    j 9f
5:  la t0, mid_cur
    ld t1, 0(t0)
    sub t2, s1, t1              # ticks to wait
    la t3, mid_tempo
    lwu t3, 0(t3)
    li t4, 140
    mul t3, t3, t4
    mul t2, t2, t3              # cost
    la t4, mid_acc
    ld t5, 0(t4)
    bgtu t2, t5, 9f
    sub t5, t5, t2
    sd t5, 0(t4)
    sd s1, 0(t0)
    mv a0, s2
    call mid_event
    j 1b
9:  FLEAVE 6

# I_PlaySong(a0 = lump data, a1 = length, a2 = looping)
.globl I_PlaySong
I_PlaySong:
    FENTER 3
    mv s0, a0
    mv s1, a1
    mv s2, a2
    call I_StopSong
    la t0, snd_nomus
    lw t0, 0(t0)
    bnez t0, 9f
    la t0, mus_loop
    snez t1, s2
    sw t1, 0(t0)
    la t0, mus_pausedf
    sw zero, 0(t0)
    # a MIDI file?
    li t0, 98304
    bge s1, t0, 2f
    li t0, 4
    blt s1, t0, 2f
    lbu t0, 0(s0)
    li t1, 'M'
    bne t0, t1, 2f
    lbu t0, 1(s0)
    li t1, 'T'
    bne t0, t1, 2f
    lbu t0, 2(s0)
    li t1, 'h'
    bne t0, t1, 2f
    lbu t0, 3(s0)
    li t1, 'd'
    bne t0, t1, 2f
    mv a0, s0
    mv a1, s1
    call mid_validate
    beqz a0, 9f
    la t0, mus_kind
    li t1, 1
    sw t1, 0(t0)
    call mid_restart
    j 3f
2:  mv a0, s0
    mv a1, s1
    call mus_validate
    beqz a0, 9f
    la t0, mus_kind
    sw zero, 0(t0)
    la t0, mus_start
    sd a0, 0(t0)
    la t0, mus_pos
    sd a0, 0(t0)
    la t0, mus_wait
    sw zero, 0(t0)
    la t0, mus_nextmidi
    sw zero, 0(t0)
    call mus_resetchannels
    la t0, mus_chan
    li t1, 16
    li t2, -1
1:  sw t2, MC_MIDI(t0)
    addi t0, t0, 16
    addi t1, t1, -1
    bnez t1, 1b
3:
    la t0, mus_on
    li t1, 1
    sw t1, 0(t0)
9:  FLEAVE 3

# I_StopSong()
.globl I_StopSong
I_StopSong:
    la t0, mus_on
    sw zero, 0(t0)
    la t0, mus_pausedf
    sw zero, 0(t0)
    li a0, 0
    j mus_allvoices

# I_PauseSong(): halts the clock and silences the notes
.globl I_PauseSong
I_PauseSong:
    la t0, mus_pausedf
    li t1, 1
    sw t1, 0(t0)
    li a0, 2
    j mus_allvoices

# I_ResumeSong()
.globl I_ResumeSong
I_ResumeSong:
    la t0, mus_pausedf
    sw zero, 0(t0)
    ret

# I_SetMusicVolume(a0 = 0..127)
.globl I_SetMusicVolume
I_SetMusicVolume:
    la t0, mus_volume
    sw a0, 0(t0)
    ret
