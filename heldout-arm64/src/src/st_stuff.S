// st_stuff.S - status bar (chapter 10 §1), colours of the picture (§1.5), cheats (chapter 01 §9).
// The empty bar is kept in screens[4], rows 0..31 (as the classic design).
.include "doom.inc"

.equ ST_Y, 168
.equ BG, 4
.equ FG, 0
.equ AM_MSGHEADER, (('a'<<24)+('m'<<16))
.equ AM_MSGENTERED, (AM_MSGHEADER | ('e'<<8))
// face indices
.equ ST_FACESTRIDE, 8
.equ ST_TURNOFFSET, 3
.equ ST_OUCHOFFSET, 5
.equ ST_EVILGRINOFFSET, 6
.equ ST_RAMPAGEOFFSET, 7
.equ ST_GODFACE, 40
.equ ST_DEADFACE, 41
.equ ST_NUMFACES, 42

// x0 = &players[consoleplayer]
.macro PLYR reg
    ldrw    w9, consoleplayer
    mov     w10, #PLAYER_SIZE
    adrl    \reg, players
    umaddl  \reg, w9, w10, \reg
.endm

// ================================================================ cht_CheckCheat
// cht_CheckCheat(x0 cheat_* data, x1 state {w progress, b param0, b param1}, w2 key, w3 params) -> w0
// chapter 01 §9.1 (and chapter 15 §5 for 'usable' and empty codes)
func cht_CheckCheat
    ldr     w4, [x0]                // usable
    cbz     w4, .Lcc_no
    ldr     w5, [x0, #4]            // length
    ldr     w6, [x1]                // progress
    cmp     w6, w5
    b.ge    2f
    add     x7, x0, #8
    ldrb    w7, [x7, w6, uxtw]
    and     w8, w2, #0xff
    cmp     w8, w7
    b.ne    1f
    cmp     w2, #256
    b.hs    1f
    add     w6, w6, #1
    b       3f
1:  mov     w6, #0                  // wrong key: back to the start, not tried again
    b       3f
2:  cbz     w3, 3f                  // a key after the code: one of the two parameters
    sub     w7, w6, w5
    add     x8, x1, #4
    strb    w2, [x8, w7, uxtw]
    add     w6, w6, #1
3:  add     w7, w5, w3
    cmp     w6, w7
    b.ne    4f
    str     wzr, [x1]               // complete: happens, progress starts again
    mov     w0, #1
    ret
4:  str     w6, [x1]
.Lcc_no:
    mov     w0, #0
    ret

// ================================================================ ST_Init
func ST_Init
    fenter
    adrl    x0, .Lst_s_playpal
    bl      W_CacheLumpName
    strw    x0, st_playpal_p
    adrl    x19, st_pics
    // tall and short digits
    mov     w20, #0
1:  adrl    x0, .Lst_f_tnum
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x19, #STP_TALL]
    adrl    x0, .Lst_f_ynum
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x19, #STP_SHORT]
    add     x19, x19, #8
    add     w20, w20, #1
    cmp     w20, #10
    b.lo    1b
    adrl    x19, st_pics
    adrl    x0, .Lst_s_prcnt
    bl      W_CacheLumpName
    str     x0, [x19, #STP_PERCENT]
    // keys
    mov     w20, #0
2:  adrl    x0, .Lst_f_keys
    mov     w1, w20
    bl      .Lst_load
    add     x1, x19, #STP_KEYS
    str     x0, [x1, w20, uxtw #3]
    add     w20, w20, #1
    cmp     w20, #NUMCARDS
    b.lo    2b
    adrl    x0, .Lst_s_arms
    bl      W_CacheLumpName
    str     x0, [x19, #STP_ARMSBG]
    // weapon numbers: [i][0] not owned = stgnum, [i][1] owned = stysnum
    mov     w20, #0
3:  adrl    x0, .Lst_f_gnum
    add     w1, w20, #2
    bl      .Lst_load
    add     x1, x19, #STP_ARMS
    add     x1, x1, w20, uxtw #4
    str     x0, [x1]
    add     x2, x19, #STP_SHORT
    add     w3, w20, #2
    ldr     x2, [x2, w3, uxtw #3]
    str     x2, [x1, #8]
    add     w20, w20, #1
    cmp     w20, #6
    b.lo    3b
    // face background: player number at program start
    adrl    x0, .Lst_f_fb
    ldrw    w1, consoleplayer
    bl      .Lst_load
    str     x0, [x19, #STP_FACEBACK]
    // empty bar
    adrl    x0, .Lst_s_stbar
    bl      W_CheckNumForName
    tbnz    w0, #31, 4f
    bl      W_CacheLumpNum
    str     x0, [x19, #STP_SBAR]
    b       5f
4:  adrl    x0, .Lst_s_barl
    bl      W_CacheLumpName
    str     x0, [x19, #STP_BARL]
    adrl    x0, .Lst_s_barr
    bl      W_CacheLumpName
    str     x0, [x19, #STP_BARR]
5:  adrl    x0, .Lst_s_minus
    bl      W_CheckNumForName
    tbnz    w0, #31, 6f
    bl      W_CacheLumpNum
    str     x0, [x19, #STP_MINUS]
6:  // faces
    add     x21, x19, #STP_FACES
    mov     w20, #0                 // pain level
7:  mov     w22, #0
8:  adrl    x0, .Lst_f_fst
    mov     w1, w20
    mov     w2, w22
    bl      .Lst_load
    str     x0, [x21], #8
    add     w22, w22, #1
    cmp     w22, #3
    b.lo    8b
    adrl    x0, .Lst_f_ftr
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x21], #8
    adrl    x0, .Lst_f_ftl
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x21], #8
    adrl    x0, .Lst_f_ouch
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x21], #8
    adrl    x0, .Lst_f_evl
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x21], #8
    adrl    x0, .Lst_f_kill
    mov     w1, w20
    bl      .Lst_load
    str     x0, [x21], #8
    add     w20, w20, #1
    cmp     w20, #5
    b.lo    7b
    adrl    x0, .Lst_s_god
    bl      W_CacheLumpName
    str     x0, [x21], #8
    adrl    x0, .Lst_s_dead
    bl      W_CacheLumpName
    str     x0, [x21], #8
    fexit

// .Lst_load(x0 fmt, w1, w2) -> x0 graphic named by the formatted text
.Lst_load:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    mov     w3, w2
    mov     w2, w1
    mov     x1, x0
    adrl    x0, st_namebuf
    bl      M_Sprintf
    adrl    x0, st_namebuf
    bl      W_CacheLumpName
    ldp     x29, x30, [sp], #16
    ret

// ================================================================ ST_Start
// the local player's body was created (§1.2, §1.4, §1.5)
func ST_Start
    fenter
    // palette 0, number forgotten
    ldrw    x0, st_playpal_p
    bl      I_SetPalette
    mov     w0, #-1
    strw    w0, st_palette
    mov     w0, #1
    strw    w0, st_firsttime
    PLYR    x19
    strw    wzr, st_faceindex       // straight 0 of pain level 0
    mov     w0, #-1
    strw    w0, st_oldhealth
    adrl    x1, st_oldweapons
    mov     w2, #0
1:  add     x3, x19, #PL_WEAPONOWNED
    ldr     w4, [x3, w2, uxtw #2]
    str     w4, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #NUMWEAPONS
    b.lo    1b
    // keys none; every picture icon "not drawn yet"
    adrl    x1, st_keyboxes
    mov     w0, #-1
    str     w0, [x1]
    str     w0, [x1, #4]
    str     w0, [x1, #8]
    adrl    x1, st_oldinum          // 6 arms, face, 3 keys
    mov     w2, #0
2:  str     w0, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #10
    b.lo    2b
    strw    wzr, st_fragscount
    fexit

// ================================================================ ST_Responder(x0 ev) -> w0
func ST_Responder
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldr     w1, [x0, #EV_TYPE]
    ldr     w2, [x0, #EV_DATA1]
    cmp     w1, #ev_keyup
    b.ne    1f
    // notice from the automap that it opened: complete drawing (§1.2)
    and     w3, w2, #0xffff0000
    mov     w4, #AM_MSGHEADER & 0xffff0000
    cmp     w3, w4
    b.ne    9f
    mov     w4, #AM_MSGENTERED & 0xffff
    movk    w4, #(AM_MSGENTERED >> 16), lsl #16
    cmp     w2, w4
    b.ne    9f
    mov     w0, #1
    strw    w0, st_firsttime
    b       9f
1:  cmp     w1, #ev_keydown
    b.ne    9f
    mov     w0, w2
    bl      st_Cheats
9:  mov     w0, #0                  // cheats never use up the key
    ldp     x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- the cheats, chapter 01 §9.3/§9.4
// st_Cheats(w0 key)
.macro CHEAT data, state, nparams
    adrl    x0, \data
    adrl    x1, \state
    mov     w2, w20
    mov     w3, #\nparams
    bl      cht_CheckCheat
.endm

st_Cheats:
    fenter
    mov     w20, w0
    ldrw    w0, netgame
    cbnz    w0, .Lch_out            // never in a network game
    PLYR    x19
    ldrw    w0, gameskill
    cmp     w0, #sk_nightmare
    b.eq    .Lch_clev
    // group 1, first only
    CHEAT   cheat_god_mode, chs_god, 0
    cbnz    w0, .Lch_god
    CHEAT   cheat_ammo, chs_fa, 0
    cbnz    w0, .Lch_fa
    CHEAT   cheat_ammo_keys, chs_kfa, 0
    cbnz    w0, .Lch_kfa
    CHEAT   cheat_change_music, chs_mus, 2
    cbnz    w0, .Lch_mus
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    1f
    CHEAT   cheat_no_clipping_1, chs_noclip1, 0
    cbnz    w0, .Lch_noclip
    b       .Lch_group2
1:  CHEAT   cheat_no_clipping_2, chs_noclip2, 0
    cbnz    w0, .Lch_noclip
    b       .Lch_group2

.Lch_god:
    ldr     w0, [x19, #PL_CHEATS]
    eor     w0, w0, #CF_GODMODE
    str     w0, [x19, #PL_CHEATS]
    adrl    x1, txt_cheat_god_mode_off
    tbz     w0, #1, 2f
    ldr     x2, [x19, #PL_MO]
    mov     w3, #100
    cbz     x2, 1f
    str     w3, [x2, #MO_HEALTH]
1:  str     w3, [x19, #PL_HEALTH]
    adrl    x1, txt_cheat_god_mode_on
2:  str     x1, [x19, #PL_MESSAGE]
    b       .Lch_group2

.Lch_fa:
    bl      .Lch_giveall
    adrl    x1, txt_cheat_weapons
    str     x1, [x19, #PL_MESSAGE]
    b       .Lch_group2
.Lch_kfa:
    bl      .Lch_giveall
    mov     w0, #1
    add     x1, x19, #PL_CARDS
    mov     w2, #0
1:  str     w0, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #NUMCARDS
    b.lo    1b
    adrl    x1, txt_cheat_weapons_and_keys
    str     x1, [x19, #PL_MESSAGE]
    b       .Lch_group2

.Lch_noclip:
    ldr     w0, [x19, #PL_CHEATS]
    eor     w0, w0, #CF_NOCLIP
    str     w0, [x19, #PL_CHEATS]
    adrl    x1, txt_cheat_no_clipping_off
    tbz     w0, #0, 1f
    adrl    x1, txt_cheat_no_clipping_on
1:  str     x1, [x19, #PL_MESSAGE]
    b       .Lch_group2

.Lch_mus:   // §9.5
    adrl    x1, txt_cheat_music
    str     x1, [x19, #PL_MESSAGE]
    adrl    x1, chs_mus
    ldrb    w2, [x1, #4]
    ldrb    w3, [x1, #5]
    sub     w2, w2, #'0'            // a
    sub     w3, w3, #'0'            // b
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.eq    1f
    ldrw    w0, gameversion
    cmp     w0, #GV_ULTIMATE
    b.lt    1f
    // Ultimate Doom numbering: n = 9(a-1) + (b-1), from e1m1
    sub     w2, w2, #1
    sub     w3, w3, #1
    mov     w4, #9
    madd    w4, w2, w4, w3
    cmp     w4, #31
    b.gt    .Lch_nomus
    add     w0, w4, #mus_e1m1
    b       2f
1:  // n = 10a + b, n-1 places after runnin
    mov     w4, #10
    madd    w4, w2, w4, w3
    cmp     w4, #35
    b.gt    .Lch_nomus
    add     w0, w4, #mus_runnin - 1
2:  cmp     w0, #1
    b.lt    .Lch_badmus
    mov     w1, #1
    bl      S_ChangeMusic
    b       .Lch_group2
.Lch_nomus:
    adrl    x1, txt_cheat_no_such_music
    str     x1, [x19, #PL_MESSAGE]
    b       .Lch_group2
.Lch_badmus:
    adrl    x0, .Lst_s_badmus
    bl      I_Error

.Lch_group2:    // all six power-ups
    mov     w21, #0
    adrl    x22, .Lch_powertab
3:  ldr     x0, [x22, w21, uxtw #3]
    adrl    x1, chs_power
    add     x1, x1, w21, uxtw #3
    mov     w2, w20
    mov     w3, #0
    bl      cht_CheckCheat
    cbz     w0, 5f
    add     x1, x19, #PL_POWERS
    ldr     w2, [x1, w21, uxtw #2]
    cbnz    w2, 4f
    mov     x0, x19
    mov     w1, w21
    bl      P_GivePower
    b       6f
4:  cmp     w21, #pw_strength
    cset    w2, ne                  // berserk 0, others 1
    str     w2, [x1, w21, uxtw #2]
6:  adrl    x1, txt_cheat_power_up_toggled
    str     x1, [x19, #PL_MESSAGE]
5:  add     w21, w21, #1
    cmp     w21, #6
    b.lo    3b
    // group 3, first only
    CHEAT   cheat_behold_menu, chs_behold, 0
    cbz     w0, 1f
    adrl    x1, txt_cheat_power_up_list
    str     x1, [x19, #PL_MESSAGE]
    b       .Lch_clev
1:  CHEAT   cheat_chainsaw, chs_choppers, 0
    cbz     w0, 2f
    mov     w0, #1
    str     w0, [x19, #PL_WEAPONOWNED + 4*wp_chainsaw]
    str     w0, [x19, #PL_POWERS + 4*pw_invulnerability]
    adrl    x1, txt_cheat_chainsaw
    str     x1, [x19, #PL_MESSAGE]
    b       .Lch_clev
2:  CHEAT   cheat_player_position, chs_mypos, 0
    cbz     w0, .Lch_clev
    ldr     x9, [x19, #PL_MO]
    ldr     w2, [x9, #MO_ANGLE]
    ldr     w3, [x9, #MO_X]
    ldr     w4, [x9, #MO_Y]
    adrl    x0, st_posbuf
    adrl    x1, txt_cheat_position
    bl      M_Sprintf
    adrl    x1, st_posbuf
    str     x1, [x19, #PL_MESSAGE]

.Lch_clev:      // group 4: idclev, also on nightmare (§9.6)
    CHEAT   cheat_level_warp, chs_clev, 2
    cbz     w0, .Lch_out
    adrl    x1, chs_clev
    ldrb    w2, [x1, #4]
    ldrb    w3, [x1, #5]
    sub     w2, w2, #'0'
    sub     w3, w3, #'0'
    ldrw    w0, gamemode
    cmp     w0, #GM_COMMERCIAL
    b.ne    1f
    mov     w4, #10
    madd    w22, w2, w4, w3         // map
    mov     w21, #0                 // episode 0 (decision #12)
    cmp     w22, #1
    b.lt    .Lch_out
    cmp     w22, #40
    b.gt    .Lch_out
    b       2f
1:  mov     w21, w2
    mov     w22, w3
    cmp     w21, #1
    b.lt    .Lch_out
    mov     w4, #3
    ldrw    w0, gameversion
    cmp     w0, #GV_ULTIMATE
    b.lt    3f
    mov     w4, #4
3:  cmp     w21, w4
    b.gt    .Lch_out
    cmp     w22, #1
    b.lt    .Lch_out
    cmp     w22, #9
    b.gt    .Lch_out
2:  adrl    x1, txt_cheat_changing_level
    str     x1, [x19, #PL_MESSAGE]
    ldrw    w0, gameskill
    mov     w1, w21
    mov     w2, w22
    bl      G_DeferedInitNew
.Lch_out:
    fexit

// idfa part: armor 200 class 2, all nine weapons, ammo at maximum (x19 = player)
.Lch_giveall:
    mov     w0, #200
    str     w0, [x19, #PL_ARMORPOINTS]
    mov     w0, #2
    str     w0, [x19, #PL_ARMORTYPE]
    mov     w0, #1
    add     x1, x19, #PL_WEAPONOWNED
    mov     w2, #0
1:  str     w0, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #NUMWEAPONS
    b.lo    1b
    mov     w2, #0
2:  add     x1, x19, #PL_MAXAMMO
    ldr     w0, [x1, w2, uxtw #2]
    add     x1, x19, #PL_AMMO
    str     w0, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #NUMAMMO
    b.lo    2b
    ret

// ================================================================ ST_Ticker  (§1.4)
func ST_Ticker
    fenter
    bl      M_Random                // one display draw, always
    strw    w0, st_randomnumber
    PLYR    x19
    // keys: card, or the skull key if owned
    adrl    x1, st_keyboxes
    mov     w2, #0
1:  add     x3, x19, #PL_CARDS
    ldr     w4, [x3, w2, uxtw #2]
    mov     w5, #-1
    cmp     w4, #0
    csel    w5, w2, w5, ne
    add     w6, w2, #3
    ldr     w4, [x3, w6, uxtw #2]
    cmp     w4, #0
    csel    w5, w6, w5, ne
    str     w5, [x1, w2, uxtw #2]
    add     w2, w2, #1
    cmp     w2, #3
    b.lo    1b
    bl      .Lst_updateFace
    // frags: on the others minus on oneself
    ldrw    w1, consoleplayer
    mov     w0, #0
    mov     w2, #0
2:  add     x3, x19, #PL_FRAGS
    ldr     w4, [x3, w2, uxtw #2]
    cmp     w2, w1
    b.eq    3f
    add     w0, w0, w4
    b       4f
3:  sub     w0, w0, w4
4:  add     w2, w2, #1
    cmp     w2, #MAXPLAYERS
    b.lo    2b
    strw    w0, st_fragscount
    ldr     w0, [x19, #PL_HEALTH]
    strw    w0, st_oldhealth
    fexit

// pain level * 8 of player x19 -> w0
.Lst_painofs:
    ldr     w0, [x19, #PL_HEALTH]
    mov     w1, #100
    cmp     w0, w1
    csel    w0, w1, w0, gt
    sub     w0, w1, w0
    add     w0, w0, w0, lsl #2      // *5
    mov     w1, #101
    sdiv    w0, w0, w1
    lsl     w0, w0, #3
    ret

// the face, §1.4 steps 1..8 (x19 = player)
.Lst_updateFace:
    stp     x29, x30, [sp, #-48]!
    mov     x29, sp
    stp     x21, x22, [sp, #16]
    stp     x23, x24, [sp, #32]
    // 1. dead
    ldrw    w0, st_priority
    cmp     w0, #10
    b.ge    2f
    ldr     w1, [x19, #PL_HEALTH]
    cbnz    w1, 2f
    mov     w0, #9
    strw    w0, st_priority
    mov     w0, #ST_DEADFACE
    strw    w0, st_faceindex
    mov     w0, #1
    strw    w0, st_facecount
2:  // 2. new weapon
    ldrw    w0, st_priority
    cmp     w0, #9
    b.ge    3f
    ldr     w1, [x19, #PL_BONUSCOUNT]
    cbz     w1, 3f
    mov     w21, #0                 // grin
    adrl    x1, st_oldweapons
    add     x2, x19, #PL_WEAPONOWNED
    mov     w3, #0
1:  ldr     w4, [x1, w3, uxtw #2]
    ldr     w5, [x2, w3, uxtw #2]
    cmp     w4, w5
    b.eq    11f
    mov     w21, #1
    str     w5, [x1, w3, uxtw #2]
11: add     w3, w3, #1
    cmp     w3, #NUMWEAPONS
    b.lo    1b
    cbz     w21, 3f
    mov     w0, #8
    strw    w0, st_priority
    mov     w0, #70
    strw    w0, st_facecount
    bl      .Lst_painofs
    add     w0, w0, #ST_EVILGRINOFFSET
    strw    w0, st_faceindex
3:  // 3. attacked
    ldrw    w0, st_priority
    cmp     w0, #8
    b.ge    4f
    ldr     w1, [x19, #PL_DAMAGECOUNT]
    cbz     w1, 4f
    ldr     x22, [x19, #PL_ATTACKER]
    cbz     x22, 4f
    ldr     x23, [x19, #PL_MO]
    cmp     x22, x23
    b.eq    4f
    mov     w0, #7
    strw    w0, st_priority
    mov     w0, #35
    strw    w0, st_facecount
    ldr     w1, [x19, #PL_HEALTH]
    ldrw    w2, st_oldhealth
    sub     w1, w1, w2
    cmp     w1, #20
    b.le    31f
    bl      .Lst_painofs
    add     w0, w0, #ST_OUCHOFFSET
    strw    w0, st_faceindex
    b       4f
31: ldr     w0, [x23, #MO_X]
    ldr     w1, [x23, #MO_Y]
    ldr     w2, [x22, #MO_X]
    ldr     w3, [x22, #MO_Y]
    bl      R_PointToAngle2
    ldr     w1, [x23, #MO_ANGLE]
    cmp     w0, w1
    b.ls    32f
    sub     w21, w0, w1             // diff
    mov     w2, #ANG180
    cmp     w21, w2
    cset    w22, hi
    b       33f
32: sub     w21, w1, w0
    mov     w2, #ANG180
    cmp     w21, w2
    cset    w22, ls
33: bl      .Lst_painofs
    mov     w2, #ANG45
    cmp     w21, w2
    b.hs    34f
    add     w0, w0, #ST_RAMPAGEOFFSET
    b       35f
34: add     w0, w0, #ST_TURNOFFSET
    cbnz    w22, 35f
    add     w0, w0, #1
35: strw    w0, st_faceindex
4:  // 4. other damage
    ldrw    w0, st_priority
    cmp     w0, #7
    b.ge    5f
    ldr     w1, [x19, #PL_DAMAGECOUNT]
    cbz     w1, 5f
    mov     w0, #35
    strw    w0, st_facecount
    ldr     w1, [x19, #PL_HEALTH]
    ldrw    w2, st_oldhealth
    sub     w1, w1, w2
    cmp     w1, #20
    b.le    41f
    mov     w0, #7
    strw    w0, st_priority
    bl      .Lst_painofs
    add     w0, w0, #ST_OUCHOFFSET
    strw    w0, st_faceindex
    b       5f
41: mov     w0, #6
    strw    w0, st_priority
    bl      .Lst_painofs
    add     w0, w0, #ST_RAMPAGEOFFSET
    strw    w0, st_faceindex
5:  // 5. firing
    ldrw    w0, st_priority
    cmp     w0, #6
    b.ge    6f
    ldr     w1, [x19, #PL_ATTACKDOWN]
    cbnz    w1, 51f
    mov     w0, #-1
    strw    w0, st_lastattackdown
    b       6f
51: ldrw    w0, st_lastattackdown
    cmn     w0, #1
    b.ne    52f
    mov     w0, #70
    strw    w0, st_lastattackdown
    b       6f
52: subs    w0, w0, #1
    strw    w0, st_lastattackdown
    b.ne    6f
    mov     w0, #5
    strw    w0, st_priority
    bl      .Lst_painofs
    add     w0, w0, #ST_RAMPAGEOFFSET
    strw    w0, st_faceindex
    mov     w0, #1
    strw    w0, st_facecount
    strw    w0, st_lastattackdown
6:  // 6. god
    ldrw    w0, st_priority
    cmp     w0, #5
    b.ge    7f
    ldr     w1, [x19, #PL_CHEATS]
    tst     w1, #CF_GODMODE
    b.ne    61f
    ldr     w1, [x19, #PL_POWERS + 4*pw_invulnerability]
    cbz     w1, 7f
61: mov     w0, #4
    strw    w0, st_priority
    mov     w0, #ST_GODFACE
    strw    w0, st_faceindex
    mov     w0, #1
    strw    w0, st_facecount
7:  // 7. straight
    ldrw    w0, st_facecount
    cbnz    w0, 8f
    bl      .Lst_painofs
    ldrw    w1, st_randomnumber
    mov     w2, #3
    udiv    w3, w1, w2
    msub    w1, w3, w2, w1
    add     w0, w0, w1
    strw    w0, st_faceindex
    mov     w0, #17
    strw    w0, st_facecount
    strw    wzr, st_priority
8:  // 8. time left goes down
    ldrw    w0, st_facecount
    sub     w0, w0, #1
    strw    w0, st_facecount
    ldp     x21, x22, [sp, #16]
    ldp     x23, x24, [sp, #32]
    ldp     x29, x30, [sp], #48
    ret

// ================================================================ ST_Drawer(w0 fullscreen, w1 refresh)
func ST_Drawer
    fenter
    ldrw    w2, automapactive
    eor     w0, w0, #1
    orr     w0, w0, w2
    strw    w0, st_statusbaron
    ldrw    w2, st_firsttime
    orr     w20, w1, w2
    PLYR    x19
    bl      .Lst_palette
    cbz     w20, 2f
    // complete drawing
    strw    wzr, st_firsttime
    ldrw    w0, st_statusbaron
    cbz     w0, 2f
    adrl    x21, st_pics
    ldr     x3, [x21, #STP_SBAR]
    cbz     x3, 1f
    mov     w0, #0
    mov     w1, #0
    mov     w2, #BG
    bl      V_DrawPatch
    b       11f
1:  ldr     x3, [x21, #STP_BARL]
    mov     w0, #0
    mov     w1, #0
    mov     w2, #BG
    bl      V_DrawPatch
    ldr     x3, [x21, #STP_BARR]
    mov     w0, #104
    mov     w1, #0
    mov     w2, #BG
    bl      V_DrawPatch
11: ldrw    w0, netgame
    cbz     w0, 12f
    ldr     x3, [x21, #STP_FACEBACK]
    mov     w0, #143
    mov     w1, #0
    mov     w2, #BG
    bl      V_DrawPatch
12: mov     w0, #0
    mov     w1, #0
    mov     w2, #BG
    mov     w3, #SCREENWIDTH
    mov     w4, #SBARHEIGHT
    mov     w5, #0
    mov     w6, #ST_Y
    mov     w7, #FG
    bl      V_CopyRect
2:  mov     w0, w20
    bl      .Lst_drawWidgets
    fexit

// §1.5 palette of the picture (x19 = player)
.Lst_palette:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    ldr     w0, [x19, #PL_DAMAGECOUNT]
    ldr     w1, [x19, #PL_POWERS + 4*pw_strength]
    cbz     w1, 1f
    asr     w1, w1, #6
    mov     w2, #12
    sub     w1, w2, w1
    cmp     w1, w0
    csel    w0, w1, w0, gt
1:  cbz     w0, 2f
    add     w0, w0, #7
    asr     w0, w0, #3
    mov     w1, #7
    cmp     w0, w1
    csel    w0, w1, w0, gt
    add     w0, w0, #1
    b       5f
2:  ldr     w0, [x19, #PL_BONUSCOUNT]
    cbz     w0, 3f
    add     w0, w0, #7
    asr     w0, w0, #3
    mov     w1, #3
    cmp     w0, w1
    csel    w0, w1, w0, gt
    add     w0, w0, #9
    b       5f
3:  ldr     w1, [x19, #PL_POWERS + 4*pw_ironfeet]
    mov     w0, #13
    cmp     w1, #128
    b.gt    5f
    tst     w1, #8
    b.ne    5f
    mov     w0, #0
5:  ldrw    w1, st_palette
    cmp     w0, w1
    b.eq    6f
    strw    w0, st_palette
    mov     w1, #768
    ldrw    x2, st_playpal_p
    umaddl  x0, w0, w1, x2
    bl      I_SetPalette
6:  ldp     x29, x30, [sp], #16
    ret

// ---------------------------------------------------------------- §1.2 the parts (w0 = refresh, x19 = player)
.Lst_drawWidgets:
    fenter
    mov     w20, w0
    adrl    x21, st_pics
    ldrw    w22, st_statusbaron
    cbz     w22, .Ldw_arms
    // ammo of the carried weapon
    ldr     w0, [x19, #PL_READYWEAPON]
    adrl    x1, weaponinfo
    mov     w2, #WI_SIZE
    umaddl  x1, w0, w2, x1
    ldr     w1, [x1, #WI_AMMO]
    mov     w2, #1994
    cmp     w1, #am_noammo
    b.eq    1f
    add     x3, x19, #PL_AMMO
    ldr     w2, [x3, w1, uxtw #2]
1:  mov     w0, #44
    mov     w1, #171
    mov     w3, #3
    add     x4, x21, #STP_TALL
    bl      .Lst_drawNum
    // ammo list and maximums, in ammo order (bullets, shells, cells, rockets)
    mov     w23, #0
2:  adrl    x0, .Lst_ammoy
    ldr     w24, [x0, w23, uxtw #2]
    add     x0, x19, #PL_AMMO
    ldr     w2, [x0, w23, uxtw #2]
    mov     w0, #288
    mov     w1, w24
    mov     w3, #3
    add     x4, x21, #STP_SHORT
    bl      .Lst_drawNum
    add     x0, x19, #PL_MAXAMMO
    ldr     w2, [x0, w23, uxtw #2]
    mov     w0, #314
    mov     w1, w24
    mov     w3, #3
    add     x4, x21, #STP_SHORT
    bl      .Lst_drawNum
    add     w23, w23, #1
    cmp     w23, #NUMAMMO
    b.lo    2b
    // health and armor with percent signs
    cbz     w20, 3f
    mov     w0, #90
    mov     w1, #171
    mov     w2, #FG
    ldr     x3, [x21, #STP_PERCENT]
    bl      V_DrawPatch
3:  mov     w0, #90
    mov     w1, #171
    ldr     w2, [x19, #PL_HEALTH]
    mov     w3, #3
    add     x4, x21, #STP_TALL
    bl      .Lst_drawNum
    cbz     w20, 4f
    mov     w0, #221
    mov     w1, #171
    mov     w2, #FG
    ldr     x3, [x21, #STP_PERCENT]
    bl      V_DrawPatch
4:  mov     w0, #221
    mov     w1, #171
    ldr     w2, [x19, #PL_ARMORPOINTS]
    mov     w3, #3
    add     x4, x21, #STP_TALL
    bl      .Lst_drawNum
    // arms panel (complete drawing, not in deathmatch)
    cbz     w20, .Ldw_arms
    ldrw    w0, deathmatch
    cbnz    w0, .Ldw_arms
    mov     w0, #104
    mov     w1, #168
    mov     w2, #FG
    ldr     x3, [x21, #STP_ARMSBG]
    bl      V_DrawPatch
.Ldw_arms:
    // weapon numbers 2..7
    cbz     w22, .Ldw_face
    ldrw    w0, deathmatch
    cbnz    w0, .Ldw_face
    mov     w23, #0
5:  mov     w0, #3
    udiv    w1, w23, w0
    msub    w2, w1, w0, w23
    mov     w3, #12
    mov     w0, #111
    madd    w0, w2, w3, w0          // x
    mov     w3, #10
    mov     w4, #172
    madd    w1, w1, w3, w4          // y
    add     x2, x19, #PL_WEAPONOWNED + 4
    ldr     w2, [x2, w23, uxtw #2]
    adrl    x3, st_oldinum
    add     x3, x3, w23, uxtw #2
    add     x4, x21, #STP_ARMS
    add     x4, x4, w23, uxtw #4
    mov     w5, w20
    bl      .Lst_multIcon
    add     w23, w23, #1
    cmp     w23, #6
    b.lo    5b
.Ldw_face:
    cbz     w22, .Ldw_frags
    mov     w0, #143
    mov     w1, #168
    ldrw    w2, st_faceindex
    adrl    x3, st_oldinum + 4*6
    add     x4, x21, #STP_FACES
    mov     w5, w20
    bl      .Lst_multIcon
    // keys
    mov     w23, #0
6:  mov     w0, #239
    mov     w1, #10
    mov     w2, #171
    madd    w1, w23, w1, w2
    adrl    x2, st_keyboxes
    ldr     w2, [x2, w23, uxtw #2]
    adrl    x3, st_oldinum + 4*7
    add     x3, x3, w23, uxtw #2
    add     x4, x21, #STP_KEYS
    mov     w5, w20
    bl      .Lst_multIcon
    add     w23, w23, #1
    cmp     w23, #3
    b.lo    6b
.Ldw_frags:
    cbz     w22, 7f
    ldrw    w0, deathmatch
    cbz     w0, 7f
    mov     w0, #138
    mov     w1, #171
    ldrw    w2, st_fragscount
    mov     w3, #2
    add     x4, x21, #STP_TALL
    bl      .Lst_drawNum
7:  fexit

// .Lst_drawNum(w0 x, w1 y, w2 num, w3 digits, x4 digit graphics) - §1.3
.Lst_drawNum:
    fenter
    mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     w22, w3
    mov     x23, x4
    ldr     x0, [x23]
    ldrsh   w24, [x0]               // width of the digit 0
    ldrsh   w25, [x0, #2]           // height
    lsr     w26, w21, #31           // negative
    cbz     w26, 1f
    cmp     w22, #2
    b.ne    11f
    cmn     w21, #9
    b.ge    12f
    mov     w21, #-9
    b       12f
11: cmp     w22, #3
    b.ne    12f
    cmn     w21, #99
    b.ge    12f
    mov     w21, #-99
12: neg     w21, w21
1:  // the whole field back from the empty bar
    mul     w3, w24, w22
    sub     w0, w19, w3
    mov     w5, w0
    sub     w1, w20, #ST_Y
    mov     w2, #BG
    mov     w4, w25
    mov     w6, w20
    mov     w7, #FG
    bl      V_CopyRect
    cmp     w21, #1994
    b.eq    9f
    cbnz    w21, 2f
    sub     w0, w19, w24
    mov     w1, w20
    mov     w2, #FG
    ldr     x3, [x23]
    bl      V_DrawPatch
2:  cbz     w21, 3f
    cbz     w22, 3f
    sub     w22, w22, #1
    sub     w19, w19, w24
    mov     w0, #10
    udiv    w1, w21, w0
    msub    w2, w1, w0, w21
    mov     w21, w1
    ldr     x3, [x23, w2, uxtw #3]
    mov     w0, w19
    mov     w1, w20
    mov     w2, #FG
    bl      V_DrawPatch
    b       2b
3:  cbz     w26, 9f
    adrl    x0, st_pics
    ldr     x3, [x0, #STP_MINUS]
    cbz     x3, 9f
    sub     w0, w19, #8
    mov     w1, w20
    mov     w2, #FG
    bl      V_DrawPatch
9:  fexit

// .Lst_multIcon(w0 x, w1 y, w2 index (-1 none), x3 &old index, x4 graphics, w5 refresh) - §1.2
.Lst_multIcon:
    fenter
    cmn     w2, #1
    b.eq    9f
    ldr     w6, [x3]
    cmp     w6, w2
    b.ne    1f
    cbz     w5, 9f
1:  mov     w19, w0
    mov     w20, w1
    mov     w21, w2
    mov     x22, x3
    mov     x23, x4
    cmn     w6, #1
    b.eq    2f
    // the field of the old graphic back from the empty bar
    ldr     x7, [x23, w6, uxtw #3]
    ldrsh   w8, [x7, #4]
    ldrsh   w9, [x7, #6]
    sub     w0, w19, w8
    sub     w6, w20, w9
    mov     w5, w0
    sub     w1, w6, #ST_Y
    mov     w2, #BG
    ldrsh   w3, [x7]
    ldrsh   w4, [x7, #2]
    mov     w7, #FG
    bl      V_CopyRect
2:  mov     w0, w19
    mov     w1, w20
    mov     w2, #FG
    ldr     x3, [x23, w21, uxtw #3]
    bl      V_DrawPatch
    str     w21, [x22]
9:  fexit

// ================================================================ data
    .section .rodata
    .balign 4
.Lst_ammoy:     .word 173, 179, 191, 185
.Lch_powertab:  .quad cheat_invincibility, cheat_berserk, cheat_invisibility
                .quad cheat_radiation_suit, cheat_auto_map, cheat_lite_amp_goggles
.Lst_s_playpal: .asciz "PLAYPAL"
.Lst_f_tnum:    .asciz "STTNUM%d"
.Lst_f_ynum:    .asciz "STYSNUM%d"
.Lst_s_prcnt:   .asciz "STTPRCNT"
.Lst_f_keys:    .asciz "STKEYS%d"
.Lst_s_arms:    .asciz "STARMS"
.Lst_f_gnum:    .asciz "STGNUM%d"
.Lst_f_fb:      .asciz "STFB%d"
.Lst_s_stbar:   .asciz "STBAR"
.Lst_s_barl:    .asciz "STMBARL"
.Lst_s_barr:    .asciz "STMBARR"
.Lst_s_minus:   .asciz "STTMINUS"
.Lst_f_fst:     .asciz "STFST%d%d"
.Lst_f_ftr:     .asciz "STFTR%d0"
.Lst_f_ftl:     .asciz "STFTL%d0"
.Lst_f_ouch:    .asciz "STFOUCH%d"
.Lst_f_evl:     .asciz "STFEVL%d"
.Lst_f_kill:    .asciz "STFKILL%d"
.Lst_s_god:     .asciz "STFGOD0"
.Lst_s_dead:    .asciz "STFDEAD0"
.Lst_s_badmus:  .asciz "idmus: music number before the first piece\n"

// graphics table offsets
.equ STP_TALL, 0                 // 10 x
.equ STP_SHORT, 80               // 10 x
.equ STP_PERCENT, 160
.equ STP_KEYS, 168               // 6 x
.equ STP_ARMSBG, 216
.equ STP_ARMS, 224               // 6 x 2 x
.equ STP_FACEBACK, 320
.equ STP_SBAR, 328
.equ STP_BARL, 336
.equ STP_BARR, 344
.equ STP_MINUS, 352
.equ STP_FACES, 360              // 42 x
.equ STP_SIZE, 360 + 8*ST_NUMFACES

    .data
    .balign 8
st_pics:            .space STP_SIZE
st_playpal_p:       .quad 0
st_namebuf:         .space 16
st_posbuf:          .space 80
    .balign 4
st_firsttime:       .word 1
st_statusbaron:     .word 0
st_palette:         .word -1
st_randomnumber:    .word 0
st_faceindex:       .word 0
st_facecount:       .word 0          // time left
st_priority:        .word 0          // rank
st_lastattackdown:  .word -1         // fire count, -1 = none
st_oldhealth:       .word -1
st_oldweapons:      .space 4*NUMWEAPONS
st_keyboxes:        .word -1, -1, -1
st_oldinum:         .word -1, -1, -1, -1, -1, -1, -1, -1, -1, -1
st_fragscount:      .word 0
// cheat progress: w progress, b param0, b param1
    .balign 8
chs_god:        .quad 0
chs_fa:         .quad 0
chs_kfa:        .quad 0
chs_mus:        .quad 0
chs_noclip1:    .quad 0
chs_noclip2:    .quad 0
chs_power:      .quad 0, 0, 0, 0, 0, 0
chs_behold:     .quad 0
chs_choppers:   .quad 0
chs_mypos:      .quad 0
chs_clev:       .quad 0
