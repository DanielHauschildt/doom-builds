# hu_stuff.s - heads-up messages, chat line, map title (spec 10 §0.3, §0.5, §2)
.include "defs.inc"

.equ HU_MAXLINE, 80
.equ HU_MSGTIMEOUT, 140
.equ HU_BROADCAST, 5
.equ QUEUESIZE, 128
# text line: len (w) at 0, text at 4 (81 bytes, zero terminated)
.equ TL_LEN, 0
.equ TL_TEXT, 4
.equ SIZEOF_TL, 88

.section .data
.balign 8
.globl showMessages
showMessages:           .word 1
.globl message_dontfuckwithme
message_dontfuckwithme: .word 0
hu_message_on:          .word 0
hu_nottobe:             .word 0
hu_counter:             .word 0
hu_chat_on:             .word 0
hu_shiftdown:           .word 0
hu_altdown:             .word 0
hu_nobrainers:          .word 0
hu_qhead:               .word 0
hu_qtail:               .word 0
.globl hu_fontheight
hu_fontheight:          .word 7
hu_chat_dest:           .word 0,0,0,0
hu_destkeys:            .byte 'g','i','b','r'
hu_fontname:            .asciz "STCFN000"
# shift table pairs: key, shifted
hu_shiftpairs:
    .byte 0x27,'"', ',','<', '-','_', '.','>', '/','?', 0x5c,'!'
    .byte '1','!', '2','@', '3','#', '4','$', '5','%', '6','^', '7','&'
    .byte '8','*', '9','(', '0',')', ';',':', '=','+', '`',0x27
    .byte 0,0

.section .bss
.balign 8
.globl hu_font
hu_font:        .space 63*8
hu_msgline:     .space SIZEOF_TL
hu_chatline:    .space SIZEOF_TL
hu_titleline:   .space SIZEOF_TL
hu_inbuf:       .space SIZEOF_TL*4
hu_lastmessage: .space 88
hu_queue:       .space QUEUESIZE

.section .text

# ---------------------------------------------------------------- line helpers
# hu_addchar(a0 = line, a1 = char) -> a0 = 1 if added
hu_addchar:
    lw t0, TL_LEN(a0)
    li t1, HU_MAXLINE
    bge t0, t1, 1f
    add t2, a0, t0
    sb a1, TL_TEXT(t2)
    sb zero, TL_TEXT+1(t2)
    addiw t0, t0, 1
    sw t0, TL_LEN(a0)
    li a0, 1
    ret
1:  li a0, 0
    ret

# hu_clearline(a0 = line)
hu_clearline:
    sw zero, TL_LEN(a0)
    sb zero, TL_TEXT(a0)
    ret

# hu_addstring(a0 = line, a1 = zero terminated string)
hu_addstring:
    FENTER 2
    mv s0, a0
    mv s1, a1
1:  lbu a1, 0(s1)
    beqz a1, 2f
    mv a0, s0
    call hu_addchar
    addi s1, s1, 1
    j 1b
2:  FLEAVE 2

# hu_keyinline(a0 = line, a1 = char) -> eaten
hu_keyinline:
    li t0, 32
    blt a1, t0, 1f
    li t0, 95
    bgt a1, t0, 1f
    addi sp, sp, -16
    sd ra, 0(sp)
    call hu_addchar
    ld ra, 0(sp)
    addi sp, sp, 16
    li a0, 1
    ret
1:  li t0, KEY_BACKSPACE
    bne a1, t0, 2f
    lw t0, TL_LEN(a0)
    beqz t0, 3f
    addiw t0, t0, -1
    sw t0, TL_LEN(a0)
    add t1, a0, t0
    sb zero, TL_TEXT(t1)
3:  li a0, 1
    ret
2:  li t0, KEY_ENTER
    bne a1, t0, 4f
    li a0, 1
    ret
4:  li a0, 0
    ret

# hu_shiftxform(a0 = char) -> char
hu_shiftxform:
    li t0, 'a'
    blt a0, t0, 1f
    li t0, 'z'
    bgt a0, t0, 1f
    addi a0, a0, -32
    ret
1:  la t0, hu_shiftpairs
2:  lbu t1, 0(t0)
    beqz t1, 3f
    beq t1, a0, 4f
    addi t0, t0, 2
    j 2b
4:  lbu a0, 1(t0)
3:  ret

# hu_drawline(a0 = line, a1 = x, a2 = y, a3 = cursor)
hu_drawline:
    FENTER 7
    mv s0, a0
    mv s1, a1                   # x
    mv s2, a2                   # y
    mv s3, a3
    li s4, 0                    # index
    lw s5, TL_LEN(s0)
1:  bge s4, s5, 5f
    add t0, s0, s4
    lbu t1, TL_TEXT(t0)
    li t2, 'a'
    blt t1, t2, 2f
    li t2, 'z'
    bgt t1, t2, 2f
    addi t1, t1, -32
2:  li t2, '!'
    blt t1, t2, 3f
    li t2, '_'
    bgt t1, t2, 3f
    addi t1, t1, -33
    slli t1, t1, 3
    la t2, hu_font
    add t2, t2, t1
    ld a2, 0(t2)
    lh t3, PATCH_WIDTH(a2)
    add s6, s1, t3              # x + w
    li t4, SCREENWIDTH
    bgt s6, t4, 5f
    mv a0, s1
    mv a1, s2
    call V_DrawPatch
    mv s1, s6
    j 4f
3:  addi s1, s1, 4
    li t4, SCREENWIDTH
    bge s1, t4, 5f
4:  addi s4, s4, 1
    j 1b
5:  beqz s3, 6f
    la t2, hu_font
    ld a2, ('_'-33)*8(t2)
    lh t3, PATCH_WIDTH(a2)
    add t3, t3, s1
    li t4, SCREENWIDTH
    bgt t3, t4, 6f
    mv a0, s1
    mv a1, s2
    call V_DrawPatch
6:  FLEAVE 7

# hu_plr() -> a0 = &players[consoleplayer]
hu_plr:
    la t0, consoleplayer
    lw t0, 0(t0)
    li t1, SIZEOF_PLAYER
    mul t0, t0, t1
    la a0, players
    add a0, a0, t0
    ret

# ---------------------------------------------------------------- HU_Init
.globl HU_Init
HU_Init:
    FENTER 2
    li s0, 33
    la s1, hu_font
1:  la a0, hu_fontname
    li t0, 100
    divuw t1, s0, t0
    remuw t2, s0, t0
    li t0, 10
    divuw t3, t2, t0
    remuw t4, t2, t0
    addi t1, t1, '0'
    addi t3, t3, '0'
    addi t4, t4, '0'
    sb t1, 5(a0)
    sb t3, 6(a0)
    sb t4, 7(a0)
    call W_CacheLumpName
    sd a0, 0(s1)
    addi s1, s1, 8
    addi s0, s0, 1
    li t0, 96
    blt s0, t0, 1b
    la t0, hu_font
    ld t0, 0(t0)
    lh t0, PATCH_HEIGHT(t0)
    la t1, hu_fontheight
    sw t0, 0(t1)
    FLEAVE 2

# ---------------------------------------------------------------- HU_Start
.globl HU_Start
HU_Start:
    FENTER 2
    la t0, hu_message_on
    sw zero, 0(t0)
    la t0, message_dontfuckwithme
    sw zero, 0(t0)
    la t0, hu_nottobe
    sw zero, 0(t0)
    la t0, hu_chat_on
    sw zero, 0(t0)
    la a0, hu_msgline
    call hu_clearline
    la a0, hu_chatline
    call hu_clearline
    la a0, hu_titleline
    call hu_clearline
    la s0, hu_inbuf
    li s1, 4
1:  mv a0, s0
    call hu_clearline
    addi s0, s0, SIZEOF_TL
    addi s1, s1, -1
    bnez s1, 1b
    call hu_plr
    sd zero, PL_MESSAGE(a0)     # a waiting message is lost (10 §2.1)
    # map title
    li a1, -1
    la t0, gamemap
    lw t1, 0(t0)
    la t0, gamemode
    lw t0, 0(t0)
    li t2, GM_COMMERCIAL
    bne t0, t2, 2f
    li t2, 1
    blt t1, t2, 9f
    li t2, 32
    bgt t1, t2, 9f
    addi a1, t1, TXT_TITLE_MAP01-1
    j 8f
2:  la t0, gameepisode
    lw t0, 0(t0)
    li t2, 5
    blt t0, t2, 3f
    li a1, TXT_TITLE_EPISODE_5
    j 8f
3:  addi t0, t0, -1
    li t2, 9
    mul t0, t0, t2
    add t0, t0, t1
    addi t0, t0, -1
    bltz t0, 9f
    li t2, 36
    bge t0, t2, 9f
    addi a1, t0, TXT_TITLE_E1M1
8:  la t0, textptrs
    slli a1, a1, 3
    add t0, t0, a1
    ld a1, 0(t0)
    beqz a1, 9f
    la a0, hu_titleline
    call hu_addstring
9:  FLEAVE 2

# ---------------------------------------------------------------- chat queue
.globl HU_queueChatChar
HU_queueChatChar:
    la t0, hu_qhead
    lw t1, 0(t0)
    addi t2, t1, 1
    andi t2, t2, QUEUESIZE-1
    la t3, hu_qtail
    lw t3, 0(t3)
    bne t2, t3, 1f
    addi sp, sp, -16
    sd ra, 0(sp)
    call hu_plr
    la t0, textptrs
    ld t0, TXT_CHAT_UNSENT*8(t0)
    sd t0, PL_MESSAGE(a0)
    ld ra, 0(sp)
    addi sp, sp, 16
    ret
1:  la t3, hu_queue
    add t3, t3, t1
    sb a0, 0(t3)
    sw t2, 0(t0)
    ret

# HU_dequeueChatChar() -> next chat character or 0 (called by G_BuildTiccmd)
.globl HU_dequeueChatChar
HU_dequeueChatChar:
    la t0, hu_qhead
    lw t1, 0(t0)
    la t0, hu_qtail
    lw t2, 0(t0)
    beq t1, t2, 1f
    la t3, hu_queue
    add t3, t3, t2
    lbu a0, 0(t3)
    addi t2, t2, 1
    andi t2, t2, QUEUESIZE-1
    sw t2, 0(t0)
    ret
1:  li a0, 0
    ret

# ---------------------------------------------------------------- HU_Ticker
.globl HU_Ticker
HU_Ticker:
    FENTER 6
    call hu_plr
    mv s0, a0
    # 1. countdown
    la t0, hu_counter
    lw t1, 0(t0)
    beqz t1, 1f
    addiw t1, t1, -1
    sw t1, 0(t0)
    bnez t1, 1f
    la t0, hu_message_on
    sw zero, 0(t0)
    la t0, hu_nottobe
    sw zero, 0(t0)
1:  # 2. show waiting message
    la t0, message_dontfuckwithme
    lw s1, 0(t0)
    la t0, showMessages
    lw t1, 0(t0)
    or t1, t1, s1
    beqz t1, 3f
    ld t2, PL_MESSAGE(s0)
    beqz t2, 3f
    bnez s1, 2f
    la t0, hu_nottobe
    lw t1, 0(t0)
    bnez t1, 3f
2:  la a0, hu_msgline
    call hu_clearline
    la a0, hu_msgline
    ld a1, PL_MESSAGE(s0)
    call hu_addstring
    sd zero, PL_MESSAGE(s0)
    li t1, 1
    la t0, hu_message_on
    sw t1, 0(t0)
    li t1, HU_MSGTIMEOUT
    la t0, hu_counter
    sw t1, 0(t0)
    la t0, hu_nottobe
    sw s1, 0(t0)
    la t0, message_dontfuckwithme
    sw zero, 0(t0)
3:  # 3. incoming chat
    la t0, netgame
    lw t0, 0(t0)
    beqz t0, 9f
    li s1, 0                    # i
4:  la t0, playeringame
    slli t1, s1, 2
    add t0, t0, t1
    lw t0, 0(t0)
    beqz t0, 8f
    la t0, consoleplayer
    lw t0, 0(t0)
    beq t0, s1, 8f
    li t1, SIZEOF_PLAYER
    mul t1, t1, s1
    la s2, players
    add s2, s2, t1              # players[i]
    lbu s3, PL_CMD_CHATCHAR(s2)
    beqz s3, 8f
    li t0, HU_BROADCAST
    bgt s3, t0, 5f
    la t0, hu_chat_dest
    slli t1, s1, 2
    add t0, t0, t1
    sw s3, 0(t0)
    j 7f
5:  li t0, 'a'
    blt s3, t0, 51f
    li t0, 'z'
    bgt s3, t0, 51f
    addi s3, s3, -32
51: li t0, SIZEOF_TL
    mul t0, t0, s1
    la s4, hu_inbuf
    add s4, s4, t0
    mv a0, s4
    mv a1, s3
    call hu_keyinline
    beqz a0, 7f
    li t0, KEY_ENTER
    bne s3, t0, 7f
    lw t0, TL_LEN(s4)
    beqz t0, 6f
    la t0, hu_chat_dest
    slli t1, s1, 2
    add t0, t0, t1
    lw t0, 0(t0)
    li t1, HU_BROADCAST
    beq t0, t1, 52f
    la t1, consoleplayer
    lw t1, 0(t1)
    addi t1, t1, 1
    bne t0, t1, 6f
52: la a0, hu_msgline
    call hu_clearline
    la t0, textptrs
    addi t1, s1, TXT_CHAT_PLAYER_0
    slli t1, t1, 3
    add t0, t0, t1
    ld a1, 0(t0)
    la a0, hu_msgline
    call hu_addstring
    la a0, hu_msgline
    addi a1, s4, TL_TEXT
    call hu_addstring
    li t1, 1
    la t0, hu_nottobe
    sw t1, 0(t0)
    la t0, hu_message_on
    sw t1, 0(t0)
    li t1, HU_MSGTIMEOUT
    la t0, hu_counter
    sw t1, 0(t0)
    li a0, 0
    li a1, SFX_TINK
    la t0, gamemode
    lw t0, 0(t0)
    li t1, GM_COMMERCIAL
    bne t0, t1, 53f
    li a1, SFX_RADIO
53: call S_StartSound
6:  mv a0, s4
    call hu_clearline
7:  sb zero, PL_CMD_CHATCHAR(s2)
8:  addi s1, s1, 1
    li t0, MAXPLAYERS
    blt s1, t0, 4b
9:  FLEAVE 6

# ---------------------------------------------------------------- HU_Drawer
.globl HU_Drawer
HU_Drawer:
    FENTER 1
    la t0, hu_message_on
    lw t0, 0(t0)
    beqz t0, 1f
    la a0, hu_msgline
    li a1, 0
    li a2, 0
    li a3, 0
    call hu_drawline
1:  la t0, hu_chat_on
    lw t0, 0(t0)
    beqz t0, 2f
    la a0, hu_chatline
    li a1, 0
    la t0, hu_fontheight
    lw a2, 0(t0)
    addi a2, a2, 1
    li a3, 1
    call hu_drawline
2:  la t0, automapactive
    lw t0, 0(t0)
    beqz t0, 3f
    la a0, hu_titleline
    li a1, 0
    la t0, hu_fontheight
    lw t0, 0(t0)
    li a2, 167
    sub a2, a2, t0
    li a3, 0
    call hu_drawline
3:  FLEAVE 1

# ---------------------------------------------------------------- HU_Erase
# Restores the border behind the message and chat lines (10 §0.5), using
# R_VideoErase (copies from the background buffer). Keeps the low detail bug.
.globl HU_Erase
HU_Erase:
    FENTER 4
    la t0, automapactive
    lw t0, 0(t0)
    bnez t0, 9f
    la t0, viewwindowx
    lw t0, 0(t0)
    beqz t0, 9f
    li s2, 0                    # pass: 0 = message line, 1 = chat line
1:  la t0, hu_fontheight
    lw t0, 0(t0)
    addi t1, t0, 1
    mul s0, s2, t1              # first row
    add s1, s0, t1              # end row (exclusive)
2:  bge s0, s1, 8f
    li t0, SCREENWIDTH
    mul s3, s0, t0              # offset
    la t0, viewwindowy
    lw t0, 0(t0)
    blt s0, t0, 3f
    la t1, viewheight
    lw t1, 0(t1)
    add t0, t0, t1
    bge s0, t0, 3f
    mv a0, s3
    la t0, viewwindowx
    lw a1, 0(t0)
    call R_VideoErase
    la t0, viewwindowx
    lw a1, 0(t0)
    la t1, viewwidth
    lw t1, 0(t1)
    add a0, s3, a1
    add a0, a0, t1
    call R_VideoErase
    j 4f
3:  mv a0, s3
    li a1, SCREENWIDTH
    call R_VideoErase
4:  addi s0, s0, 1
    j 2b
8:  addi s2, s2, 1
    li t0, 2
    blt s2, t0, 1b
9:  FLEAVE 4

# ---------------------------------------------------------------- HU_Responder
.globl HU_Responder
HU_Responder:
    FENTER 5
    lw s0, EVT_TYPE(a0)
    lw s1, EVT_DATA1(a0)
    li t0, KEY_RSHIFT
    bne s1, t0, 1f
    seqz t1, s0                 # EV_KEYDOWN == 0
    la t0, hu_shiftdown
    sw t1, 0(t0)
    j 90f
1:  li t0, KEY_RALT
    bne s1, t0, 2f
    seqz t1, s0
    la t0, hu_altdown
    sw t1, 0(t0)
    j 90f
2:  bnez s0, 90f                # not a key down
    call hu_plr
    mv s2, a0
    la t0, hu_chat_on
    lw t0, 0(t0)
    bnez t0, 30f
    # ---- chat closed
    li t0, KEY_ENTER
    bne s1, t0, 3f
    li t1, 1
    la t0, hu_message_on
    sw t1, 0(t0)
    li t1, HU_MSGTIMEOUT
    la t0, hu_counter
    sw t1, 0(t0)
    j 91f
3:  la t0, netgame
    lw t0, 0(t0)
    beqz t0, 90f
    li t0, 't'
    bne s1, t0, 4f
    li a0, HU_BROADCAST
    j 6f
4:  # number of players
    la t0, playeringame
    lw t1, 0(t0)
    lw t2, 4(t0)
    add t1, t1, t2
    lw t2, 8(t0)
    add t1, t1, t2
    lw t2, 12(t0)
    add t1, t1, t2
    li t2, 2
    ble t1, t2, 90f
    li s3, 0
5:  la t0, hu_destkeys
    add t0, t0, s3
    lbu t0, 0(t0)
    bne t0, s1, 59f
    la t0, consoleplayer
    lw t0, 0(t0)
    la t1, playeringame
    slli t2, s3, 2
    add t1, t1, t2
    lw t1, 0(t1)
    beqz t1, 51f
    beq t0, s3, 51f
    addi a0, s3, 1
    j 6f
51: bne t0, s3, 59f
    la t0, hu_nobrainers
    lw t1, 0(t0)
    addiw t1, t1, 1
    sw t1, 0(t0)
    li a1, TXT_CHAT_TO_YOURSELF_1
    li t2, 3
    blt t1, t2, 52f
    li a1, TXT_CHAT_TO_YOURSELF_2
    li t2, 6
    blt t1, t2, 52f
    li a1, TXT_CHAT_TO_YOURSELF_3
    li t2, 9
    blt t1, t2, 52f
    li a1, TXT_CHAT_TO_YOURSELF_4
    li t2, 32
    blt t1, t2, 52f
    li a1, TXT_CHAT_TO_YOURSELF_5
52: la t0, textptrs
    slli a1, a1, 3
    add t0, t0, a1
    ld t0, 0(t0)
    sd t0, PL_MESSAGE(s2)
59: addi s3, s3, 1
    li t0, MAXPLAYERS
    blt s3, t0, 5b
    j 90f
6:  # open chat, queue address a0
    mv s3, a0
    li t1, 1
    la t0, hu_chat_on
    sw t1, 0(t0)
    la a0, hu_chatline
    call hu_clearline
    mv a0, s3
    call HU_queueChatChar
    j 91f
30: # ---- chat open
    andi s1, s1, 0xff
    la t0, hu_altdown
    lw t0, 0(t0)
    beqz t0, 40f
    addi s1, s1, -'0'
    andi s1, s1, 0xff
    li t0, 9
    bgt s1, t0, 90f
    la t0, textptrs
    addi t1, s1, TXT_CHAT_MACRO_0
    slli t1, t1, 3
    add t0, t0, t1
    ld s3, 0(t0)                # macro text
    li a0, KEY_ENTER
    call HU_queueChatChar
    mv s4, s3
31: lbu a0, 0(s4)
    beqz a0, 32f
    call HU_queueChatChar
    addi s4, s4, 1
    j 31b
32: li a0, KEY_ENTER
    call HU_queueChatChar
    la t0, hu_chat_on
    sw zero, 0(t0)
    # copy macro into lastmessage (at most 80 characters)
    la t0, hu_lastmessage
    li t2, HU_MAXLINE
33: lbu t1, 0(s3)
    beqz t1, 34f
    beqz t2, 34f
    sb t1, 0(t0)
    addi t0, t0, 1
    addi s3, s3, 1
    addi t2, t2, -1
    j 33b
34: sb zero, 0(t0)
    la t0, hu_lastmessage
    sd t0, PL_MESSAGE(s2)
    j 91f
40: la t0, hu_shiftdown
    lw t0, 0(t0)
    bnez t0, 41f
    li t0, 'a'
    blt s1, t0, 42f
    li t0, 'z'
    bgt s1, t0, 42f
41: mv a0, s1
    call hu_shiftxform
    mv s1, a0
42: la a0, hu_chatline
    mv a1, s1
    call hu_keyinline
    mv s3, a0
    beqz s3, 43f
    mv a0, s1
    call HU_queueChatChar
43: li t0, KEY_ENTER
    bne s1, t0, 45f
    la t0, hu_chat_on
    sw zero, 0(t0)
    la t0, hu_chatline
    lw t1, TL_LEN(t0)
    beqz t1, 49f
    la t2, hu_lastmessage
    addi t0, t0, TL_TEXT
44: lbu t1, 0(t0)
    sb t1, 0(t2)
    addi t0, t0, 1
    addi t2, t2, 1
    bnez t1, 44b
    la t0, hu_lastmessage
    sd t0, PL_MESSAGE(s2)
    j 49f
45: li t0, KEY_ESCAPE
    bne s1, t0, 49f
    la t0, hu_chat_on
    sw zero, 0(t0)
49: mv a0, s3
    FLEAVE 5
90: li a0, 0
    FLEAVE 5
91: li a0, 1
    FLEAVE 5

# ---------------------------------------------------------------- hu_sprintf
# hu_sprintf(a0 = buf, a1 = fmt, a2..a5 = arguments): %s %d %x %% supported.
.globl hu_sprintf
hu_sprintf:
    addi sp, sp, -48
    sd a2, 0(sp)
    sd a3, 8(sp)
    sd a4, 16(sp)
    sd a5, 24(sp)
    mv t6, sp                   # next argument
1:  lbu t0, 0(a1)
    addi a1, a1, 1
    beqz t0, 90f
    li t1, '%'
    bne t0, t1, 80f
    lbu t0, 0(a1)
    addi a1, a1, 1
    beqz t0, 90f
    li t1, 's'
    bne t0, t1, 10f
    ld t2, 0(t6)
    addi t6, t6, 8
    beqz t2, 1b
2:  lbu t3, 0(t2)
    beqz t3, 1b
    sb t3, 0(a0)
    addi a0, a0, 1
    addi t2, t2, 1
    j 2b
10: li t1, 'd'
    bne t0, t1, 20f
    ld t2, 0(t6)
    addi t6, t6, 8
    sext.w t2, t2
    bgez t2, 11f
    li t3, '-'
    sb t3, 0(a0)
    addi a0, a0, 1
    neg t2, t2                  # 64-bit, so -2^31 is fine
11: li t4, 10
    addi t5, sp, 47             # digits backwards into 32..47
    mv t3, t5
12: remu a6, t2, t4
    divu t2, t2, t4
    addi a6, a6, '0'
    sb a6, 0(t3)
    addi t3, t3, -1
    bnez t2, 12b
13: addi t3, t3, 1
    lbu a6, 0(t3)
    sb a6, 0(a0)
    addi a0, a0, 1
    bne t3, t5, 13b
    j 1b
20: li t1, 'x'
    bne t0, t1, 80f
    ld t2, 0(t6)
    addi t6, t6, 8
    slli t2, t2, 32
    srli t2, t2, 32             # unsigned 32 bit
    addi t5, sp, 47
    mv t3, t5
21: andi a6, t2, 15
    srli t2, t2, 4
    li a7, 10
    blt a6, a7, 22f
    addi a6, a6, 'a'-10-'0'
22: addi a6, a6, '0'
    sb a6, 0(t3)
    addi t3, t3, -1
    bnez t2, 21b
    j 13b
80: sb t0, 0(a0)
    addi a0, a0, 1
    j 1b
90: sb zero, 0(a0)
    addi sp, sp, 48
    ret
