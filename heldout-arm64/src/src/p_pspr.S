// p_pspr.S - weapon pictures and weapon actions (spec chapter 07 §1-§3, §10)
// Weapon actions: A_xxx(x0 = player, x1 = pspdef).  Object action A_BFG_rays(x0 = mobj).
.include "doom.inc"

.equ WEAPONTOP, 32*FRACUNIT
.equ WEAPONBOTTOM, 128*FRACUNIT
.equ LOWERSPEED, 6*FRACUNIT
.equ RAISESPEED, 6*FRACUNIT
.equ BFGCELLS, 40
.equ BULLETRANGE, 16*64*FRACUNIT      // aiming range of bullets (1024 units)

// ---------------------------------------------------------------- globals
    .data
    .balign 4
// "the slope that a player's gun found with its last aim" (ch 05 §14.2, 143rd crossing may overwrite it)
    .global bulletslope
bulletslope: .word 0

    .bss
    .balign 16
// stand-in shooter for a BFG shot without one (ch 07 §3.7): x 0, y 0, z 0, height 0
pspr_noshooter: .space MOBJ_SIZE

    .text
    .balign 4
// ---------------------------------------------------------------- helpers
// x0 = player -> x0 = &weaponinfo[player->readyweapon]   (clobbers x9-x11, x16)
pspr_winfo:
    ldr  w9, [x0, #PL_READYWEAPON]
    adrl x10, weaponinfo
    mov  w11, #WI_SIZE
    umaddl x0, w9, w11, x10
    ret

// x0 = player, w1 = count: the ammo of the carried weapon goes down by count (§3.3 step 4, §3.6)
pspr_UseAmmo:
    ldr  w9, [x0, #PL_READYWEAPON]
    adrl x10, weaponinfo
    mov  w11, #WI_SIZE
    umaddl x10, w9, w11, x10
    ldr  w9, [x10, #WI_AMMO]
    add  x10, x0, #PL_AMMO
    ldr  w11, [x10, w9, uxtw #2]
    sub  w11, w11, w1
    str  w11, [x10, w9, uxtw #2]
    ret

// -> w0 = first draw minus second draw (spread before shifting, ch 00 §3)
pspr_Spread:
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    bl   P_Random
    mov  w19, w0
    bl   P_Random
    sub  w0, w19, w0
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- §1.1 entering a state
// P_SetPsprite(x0 player, w1 position, w2 state)
func P_SetPsprite
    fenter
    mov  x19, x0
    mov  w9, #PSP_SIZE
    add  x20, x19, #PL_PSPRITES
    umaddl x20, w1, w9, x20                 // psp
    mov  w21, w2
.Lsp_loop:
    cbz  w21, .Lsp_null                     // step 1: state 0 -> empty
    adrl x9, states
    mov  w10, #STATE_SIZE
    umaddl x22, w21, w10, x9
    str  x22, [x20, #PSP_STATE]             // step 2
    ldr  w9, [x22, #ST_TICS]
    str  w9, [x20, #PSP_TICS]
    ldr  w9, [x22, #ST_MISC1]               // step 3: offsets in whole pixels
    cbz  w9, 1f
    lsl  w9, w9, #FRACBITS
    str  w9, [x20, #PSP_SX]
    ldr  w9, [x22, #ST_MISC2]
    lsl  w9, w9, #FRACBITS
    str  w9, [x20, #PSP_SY]
1:  ldr  x9, [x22, #ST_ACTION]              // step 4: the action
    cbz  x9, 2f
    mov  x0, x19
    mov  x1, x20
    blr  x9
    ldr  x9, [x20, #PSP_STATE]
    cbz  x9, .Lsp_done                      // empty afterwards: done
2:  ldr  x9, [x20, #PSP_STATE]              // step 5: state it has now
    ldr  w21, [x9, #ST_NEXTSTATE]
    ldr  w10, [x20, #PSP_TICS]
    cbz  w10, .Lsp_loop
    b    .Lsp_done
.Lsp_null:
    str  xzr, [x20, #PSP_STATE]
.Lsp_done:
    fexit

// ---------------------------------------------------------------- §1.2 each tic
// P_MovePsprites(x0 player)
func P_MovePsprites
    fenter
    mov  x19, x0
    mov  w21, #0                            // position
.Lmp_loop:
    mov  w9, #PSP_SIZE
    add  x20, x19, #PL_PSPRITES
    umaddl x20, w21, w9, x20
    ldr  x9, [x20, #PSP_STATE]
    cbz  x9, .Lmp_next
    ldr  w10, [x20, #PSP_TICS]
    cmn  w10, #1
    b.eq .Lmp_next
    subs w10, w10, #1
    str  w10, [x20, #PSP_TICS]
    b.ne .Lmp_next
    ldr  w2, [x9, #ST_NEXTSTATE]
    mov  x0, x19
    mov  w1, w21
    bl   P_SetPsprite
.Lmp_next:
    add  w21, w21, #1
    cmp  w21, #NUMPSPRITES
    b.lt .Lmp_loop
    // flash takes over x, y of the weapon picture
    ldr  w9, [x19, #PL_PSPRITES + PSP_SX]
    str  w9, [x19, #PL_PSPRITES + PSP_SIZE + PSP_SX]
    ldr  w9, [x19, #PL_PSPRITES + PSP_SY]
    str  w9, [x19, #PL_PSPRITES + PSP_SIZE + PSP_SY]
    fexit

// ---------------------------------------------------------------- §2.1 bringing up a weapon
// x0 = player
pspr_BringUpWeapon:
    fenter
    mov  x19, x0
    ldr  w9, [x19, #PL_PENDINGWEAPON]
    cmp  w9, #wp_nochange                   // step 1
    b.ne 1f
    ldr  w9, [x19, #PL_READYWEAPON]
    str  w9, [x19, #PL_PENDINGWEAPON]
1:  cmp  w9, #wp_chainsaw                   // step 2
    b.ne 2f
    ldr  x0, [x19, #PL_MO]
    mov  w1, #sfx_sawup
    bl   S_StartSound
2:  ldr  w9, [x19, #PL_PENDINGWEAPON]
    adrl x10, weaponinfo
    mov  w11, #WI_SIZE
    umaddl x10, w9, w11, x10
    ldr  w2, [x10, #WI_UPSTATE]
    mov  w9, #wp_nochange                   // step 3
    str  w9, [x19, #PL_PENDINGWEAPON]
    mov  w9, #WEAPONBOTTOM
    str  w9, [x19, #PL_PSPRITES + PSP_SY]
    mov  x0, x19                            // step 4
    mov  w1, #ps_weapon
    bl   P_SetPsprite
    fexit

// ---------------------------------------------------------------- §2.5 checking the ammo
// x0 = player -> w0 = 1 if enough
pspr_CheckAmmo:
    fenter
    mov  x19, x0
    bl   pspr_winfo
    ldr  w20, [x0, #WI_AMMO]
    ldr  w9, [x19, #PL_READYWEAPON]
    mov  w21, #1                            // used per shot (§0.1)
    cmp  w9, #wp_bfg
    b.ne 1f
    mov  w21, #BFGCELLS
1:  cmp  w9, #wp_supershotgun
    b.ne 2f
    mov  w21, #2
2:  cmp  w20, #am_noammo
    b.eq .Lca_ok
    add  x9, x19, #PL_AMMO
    ldr  w10, [x9, w20, uxtw #2]
    cmp  w10, w21
    b.ge .Lca_ok
    // choose a new next weapon, first that qualifies
    ldrw w12, gamemode
    add  x13, x19, #PL_WEAPONOWNED
    add  x14, x19, #PL_AMMO
    // 1 plasma rifle
    ldr  w9, [x13, #wp_plasma*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_cell*4]
    cbz  w9, 1f
    cmp  w12, #GM_SHAREWARE
    b.eq 1f
    mov  w15, #wp_plasma
    b    .Lca_set
1:  // 2 super shotgun: more than 2 shells, Doom II
    ldr  w9, [x13, #wp_supershotgun*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_shell*4]
    cmp  w9, #2
    b.le 1f
    cmp  w12, #GM_COMMERCIAL
    b.ne 1f
    mov  w15, #wp_supershotgun
    b    .Lca_set
1:  // 3 chaingun
    ldr  w9, [x13, #wp_chaingun*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_clip*4]
    cbz  w9, 1f
    mov  w15, #wp_chaingun
    b    .Lca_set
1:  // 4 shotgun
    ldr  w9, [x13, #wp_shotgun*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_shell*4]
    cbz  w9, 1f
    mov  w15, #wp_shotgun
    b    .Lca_set
1:  // 5 pistol, need not be owned
    ldr  w9, [x14, #am_clip*4]
    cbz  w9, 1f
    mov  w15, #wp_pistol
    b    .Lca_set
1:  // 6 chainsaw
    ldr  w9, [x13, #wp_chainsaw*4]
    cbz  w9, 1f
    mov  w15, #wp_chainsaw
    b    .Lca_set
1:  // 7 rocket launcher
    ldr  w9, [x13, #wp_missile*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_misl*4]
    cbz  w9, 1f
    mov  w15, #wp_missile
    b    .Lca_set
1:  // 8 BFG: more than 40 cells, not shareware
    ldr  w9, [x13, #wp_bfg*4]
    cbz  w9, 1f
    ldr  w9, [x14, #am_cell*4]
    cmp  w9, #BFGCELLS
    b.le 1f
    cmp  w12, #GM_SHAREWARE
    b.eq 1f
    mov  w15, #wp_bfg
    b    .Lca_set
1:  mov  w15, #wp_fist                      // 9 fist
.Lca_set:
    str  w15, [x19, #PL_PENDINGWEAPON]
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_DOWNSTATE]
    mov  x0, x19
    mov  w1, #ps_weapon
    bl   P_SetPsprite
    mov  w0, #0
    fexit
.Lca_ok:
    mov  w0, #1
    fexit

// ---------------------------------------------------------------- §2.4 firing
// x0 = player
pspr_FireWeapon:
    fenter
    mov  x19, x0
    bl   pspr_CheckAmmo                     // step 1
    cbz  w0, 1f
    ldr  x0, [x19, #PL_MO]                  // step 2
    mov  w1, #S_PLAYER_ATTACK_1
    bl   P_SetMobjState
    mov  x0, x19                            // step 3
    bl   pspr_winfo
    ldr  w2, [x0, #WI_ATKSTATE]
    mov  x0, x19
    mov  w1, #ps_weapon
    bl   P_SetPsprite
    ldr  x0, [x19, #PL_MO]                  // step 4
    mov  x1, x0
    bl   P_NoiseAlert
1:  fexit

// ---------------------------------------------------------------- §1.3 entering a level
// P_SetupPsprites(x0 player)
func P_SetupPsprites
    str  xzr, [x0, #PL_PSPRITES + PSP_STATE]
    str  xzr, [x0, #PL_PSPRITES + PSP_SIZE + PSP_STATE]
    ldr  w9, [x0, #PL_READYWEAPON]
    str  w9, [x0, #PL_PENDINGWEAPON]
    b    pspr_BringUpWeapon

// P_DropWeapon(x0 player): weapon picture enters the lower state of the carried weapon
func P_DropWeapon
    stp  x29, x30, [sp, #-32]!
    mov  x29, sp
    str  x19, [sp, #16]
    mov  x19, x0
    bl   pspr_winfo
    ldr  w2, [x0, #WI_DOWNSTATE]
    mov  x0, x19
    mov  w1, #ps_weapon
    bl   P_SetPsprite
    ldr  x19, [sp, #16]
    ldp  x29, x30, [sp], #32
    ret

// ---------------------------------------------------------------- §2.3 ready
func A_weapon_ready
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  x21, [x19, #PL_MO]
    // step 1
    ldr  x9, [x21, #MO_STATE]
    adrl x10, states
    mov  x11, #(S_PLAYER_ATTACK_1*STATE_SIZE)
    add  x11, x10, x11
    cmp  x9, x11
    b.eq 1f
    add  x11, x11, #STATE_SIZE              // player attack 2
    cmp  x9, x11
    b.ne 2f
1:  mov  x0, x21
    mov  w1, #S_PLAYER
    bl   P_SetMobjState
2:  // step 2
    ldr  w9, [x19, #PL_READYWEAPON]
    cmp  w9, #wp_chainsaw
    b.ne 3f
    ldr  x9, [x20, #PSP_STATE]
    adrl x10, states
    mov  x11, #(S_CHAINSAW_READY*STATE_SIZE)
    add  x11, x10, x11
    cmp  x9, x11
    b.ne 3f
    mov  x0, x21
    mov  w1, #sfx_sawidl
    bl   S_StartSound
3:  // step 3
    ldr  w9, [x19, #PL_PENDINGWEAPON]
    cmp  w9, #wp_nochange
    b.ne .Lwr_lower
    ldr  w9, [x19, #PL_HEALTH]
    cbz  w9, .Lwr_lower
    // step 4/5
    ldrb w9, [x19, #PL_CMD_BUTTONS]
    tbz  w9, #0, .Lwr_notpressed            // BT_ATTACK
    ldr  w9, [x19, #PL_ATTACKDOWN]
    cbz  w9, .Lwr_fire
    ldr  w9, [x19, #PL_READYWEAPON]
    cmp  w9, #wp_missile
    b.eq .Lwr_bob
    cmp  w9, #wp_bfg
    b.eq .Lwr_bob
.Lwr_fire:
    mov  w9, #1
    str  w9, [x19, #PL_ATTACKDOWN]
    mov  x0, x19
    bl   pspr_FireWeapon
    b    .Lwr_ret
.Lwr_notpressed:
    str  wzr, [x19, #PL_ATTACKDOWN]
.Lwr_bob:
    // step 6
    ldrw w9, leveltime
    lsl  w9, w9, #7
    and  w9, w9, #FINEMASK
    ldr  w12, [x19, #PL_BOB]
    adrl x10, finesine
    add  x11, x10, #(2048*4)                // finecosine
    ldr  w13, [x11, w9, uxtw #2]
    fmul w13, w12, w13
    add  w13, w13, #FRACUNIT
    str  w13, [x20, #PSP_SX]
    and  w9, w9, #(FINEANGLES/2-1)
    ldr  w13, [x10, w9, uxtw #2]
    fmul w13, w12, w13
    add  w13, w13, #WEAPONTOP
    str  w13, [x20, #PSP_SY]
    b    .Lwr_ret
.Lwr_lower:
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_DOWNSTATE]
    mov  x0, x19
    mov  w1, #ps_weapon
    bl   P_SetPsprite
.Lwr_ret:
    fexit

// ---------------------------------------------------------------- §2.6 keeping on firing
func A_refire
    fenter
    mov  x19, x0
    ldrb w9, [x19, #PL_CMD_BUTTONS]
    tbz  w9, #0, 1f
    ldr  w9, [x19, #PL_PENDINGWEAPON]
    cmp  w9, #wp_nochange
    b.ne 1f
    ldr  w9, [x19, #PL_HEALTH]
    cbz  w9, 1f
    ldr  w9, [x19, #PL_REFIRE]
    add  w9, w9, #1
    str  w9, [x19, #PL_REFIRE]
    mov  x0, x19
    bl   pspr_FireWeapon
    fexit
1:  str  wzr, [x19, #PL_REFIRE]
    mov  x0, x19
    bl   pspr_CheckAmmo
    fexit

// check reload: §2.5
func A_check_reload
    b    pspr_CheckAmmo

// ---------------------------------------------------------------- §2.2 lowering
func A_lower_weapon
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  w9, [x20, #PSP_SY]
    add  w9, w9, #LOWERSPEED
    str  w9, [x20, #PSP_SY]
    mov  w10, #WEAPONBOTTOM
    cmp  w9, w10
    b.lt .Llw_ret
    ldr  w11, [x19, #PL_PLAYERSTATE]        // step 1
    cmp  w11, #PST_DEAD
    b.ne 1f
    str  w10, [x20, #PSP_SY]
    b    .Llw_ret
1:  ldr  w11, [x19, #PL_HEALTH]             // step 2
    cbnz w11, 2f
    mov  x0, x19
    mov  w1, #ps_weapon
    mov  w2, #S_NONE
    bl   P_SetPsprite
    b    .Llw_ret
2:  ldr  w9, [x19, #PL_PENDINGWEAPON]       // step 3
    str  w9, [x19, #PL_READYWEAPON]
    mov  x0, x19
    bl   pspr_BringUpWeapon
.Llw_ret:
    fexit

// ---------------------------------------------------------------- §2.1 each raise state
func A_raise_weapon
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  w9, [x20, #PSP_SY]
    sub  w9, w9, #RAISESPEED
    str  w9, [x20, #PSP_SY]
    mov  w10, #WEAPONTOP
    cmp  w9, w10
    b.gt 1f
    str  w10, [x20, #PSP_SY]
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_READYSTATE]
    mov  x0, x19
    mov  w1, #ps_weapon
    bl   P_SetPsprite
1:  fexit

// ---------------------------------------------------------------- §2.7 flash
func A_gun_flash
    fenter
    mov  x19, x0
    ldr  x0, [x19, #PL_MO]
    mov  w1, #S_PLAYER_ATTACK_2
    bl   P_SetMobjState
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    fexit

func A_light_off
    str  wzr, [x0, #PL_EXTRALIGHT]
    ret

func A_light_1
    mov  w9, #1
    str  w9, [x0, #PL_EXTRALIGHT]
    ret

func A_light_2
    mov  w9, #2
    str  w9, [x0, #PL_EXTRALIGHT]
    ret

// ---------------------------------------------------------------- §3.4 fist
func A_punch
    fenter
    mov  x19, x0
    ldr  x21, [x19, #PL_MO]
    bl   P_Random                           // step 1: roll 10 x 2
    mov  w9, #10
    udiv w10, w0, w9
    msub w0, w10, w9, w0
    add  w0, w0, #1
    lsl  w22, w0, #1
    ldr  w9, [x19, #PL_POWERS + pw_strength*4]
    cbz  w9, 1f
    mov  w9, #10
    mul  w22, w22, w9
1:  bl   pspr_Spread                        // step 2
    ldr  w9, [x21, #MO_ANGLE]
    add  w23, w9, w0, lsl #18
    mov  x0, x21                            // step 3
    mov  w1, w23
    mov  w2, #MELEERANGE
    bl   P_AimLineAttack
    mov  w3, w0
    mov  x0, x21
    mov  w1, w23
    mov  w2, #MELEERANGE
    mov  w4, w22
    bl   P_LineAttack
    adrl x9, linetarget                     // step 4
    ldr  x24, [x9]
    cbz  x24, 2f
    mov  x0, x21
    mov  w1, #sfx_punch
    bl   S_StartSound
    ldr  w0, [x21, #MO_X]
    ldr  w1, [x21, #MO_Y]
    ldr  w2, [x24, #MO_X]
    ldr  w3, [x24, #MO_Y]
    bl   R_PointToAngle2
    str  w0, [x21, #MO_ANGLE]
2:  fexit

// ---------------------------------------------------------------- §3.5 chainsaw
func A_saw
    fenter
    mov  x19, x0
    ldr  x21, [x19, #PL_MO]
    bl   P_Random                           // step 1
    mov  w9, #10
    udiv w10, w0, w9
    msub w0, w10, w9, w0
    add  w0, w0, #1
    lsl  w22, w0, #1
    bl   pspr_Spread                        // step 2
    ldr  w9, [x21, #MO_ANGLE]
    add  w23, w9, w0, lsl #18
    mov  x0, x21                            // step 3
    mov  w1, w23
    ldr  w2, =(MELEERANGE+1)
    bl   P_AimLineAttack
    mov  w3, w0
    mov  x0, x21
    mov  w1, w23
    ldr  w2, =(MELEERANGE+1)
    mov  w4, w22
    bl   P_LineAttack
    adrl x9, linetarget
    ldr  x24, [x9]
    cbnz x24, 1f
    mov  x0, x21                            // step 4
    mov  w1, #sfx_sawful
    bl   S_StartSound
    b    .Lsaw_ret
1:  mov  x0, x21                            // step 5
    mov  w1, #sfx_sawhit
    bl   S_StartSound
    ldr  w0, [x21, #MO_X]                   // step 6
    ldr  w1, [x21, #MO_Y]
    ldr  w2, [x24, #MO_X]
    ldr  w3, [x24, #MO_Y]
    bl   R_PointToAngle2
    ldr  w9, [x21, #MO_ANGLE]
    sub  w10, w0, w9                        // D, unsigned
    ldr  w12, =0x03333333                   // ANG90/20
    ldr  w13, =0x030C30C3                   // ANG90/21
    mov  w11, #ANG180
    cmp  w10, w11
    b.ls 3f
    ldr  w11, =0xFCCCCCCD                   // -ANG90/20
    cmp  w10, w11
    b.hs 2f
    add  w9, w0, w13
    b    5f
2:  sub  w9, w9, w12
    b    5f
3:  cmp  w10, w12
    b.ls 4f
    sub  w9, w0, w13
    b    5f
4:  add  w9, w9, w12
5:  str  w9, [x21, #MO_ANGLE]
    ldr  w9, [x21, #MO_FLAGS]               // step 7
    orr  w9, w9, #MF_JUST_ATTACKED
    str  w9, [x21, #MO_FLAGS]
.Lsaw_ret:
    fexit

// ---------------------------------------------------------------- §3.1 aiming bullets
// x0 = mo; sets bulletslope
pspr_BulletSlope:
    fenter
    mov  x19, x0
    ldr  w20, [x19, #MO_ANGLE]
    mov  x0, x19
    mov  w1, w20
    mov  w2, #BULLETRANGE
    bl   P_AimLineAttack
    mov  w21, w0
    adrl x9, linetarget
    ldr  x9, [x9]
    cbnz x9, 1f
    mov  w9, #0x04000000
    add  w20, w20, w9
    mov  x0, x19
    mov  w1, w20
    mov  w2, #BULLETRANGE
    bl   P_AimLineAttack
    mov  w21, w0
    adrl x9, linetarget
    ldr  x9, [x9]
    cbnz x9, 1f
    mov  w9, #0x08000000
    sub  w20, w20, w9
    mov  x0, x19
    mov  w1, w20
    mov  w2, #BULLETRANGE
    bl   P_AimLineAttack
    mov  w21, w0
    adrl x9, linetarget
    ldr  x9, [x9]
    cbnz x9, 1f
    mov  w21, #0                            // nothing found: slope 0
1:  adrl x9, bulletslope
    str  w21, [x9]
    fexit

// §3.2 one bullet. x0 = mo, w1 = accurate. Slope from bulletslope.
pspr_GunShot:
    fenter
    mov  x19, x0
    mov  w20, w1
    bl   P_Random                           // damage roll 3 x 5 first
    mov  w9, #3
    udiv w10, w0, w9
    msub w0, w10, w9, w0
    add  w0, w0, #1
    add  w22, w0, w0, lsl #2
    ldr  w23, [x19, #MO_ANGLE]
    cbnz w20, 1f
    bl   pspr_Spread                        // inaccurate: spread 18
    add  w23, w23, w0, lsl #18
1:  mov  x0, x19
    mov  w1, w23
    mov  w2, #MISSILERANGE
    adrl x9, bulletslope
    ldr  w3, [x9]
    mov  w4, w22
    bl   P_LineAttack
    fexit

// ---------------------------------------------------------------- §3.3 pistol, shotguns, chaingun
func A_fire_pistol
    fenter
    mov  x19, x0
    ldr  x21, [x19, #PL_MO]
    mov  x0, x21
    mov  w1, #sfx_pistol
    bl   S_StartSound
    mov  x0, x21
    mov  w1, #S_PLAYER_ATTACK_2
    bl   P_SetMobjState
    mov  x0, x19
    mov  w1, #1
    bl   pspr_UseAmmo
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    mov  x0, x21
    bl   pspr_BulletSlope
    ldr  w9, [x19, #PL_REFIRE]
    cmp  w9, #0
    cset w1, eq                             // accurate if no refire
    mov  x0, x21
    bl   pspr_GunShot
    fexit

func A_fire_shotgun
    fenter
    mov  x19, x0
    ldr  x21, [x19, #PL_MO]
    mov  x0, x21
    mov  w1, #sfx_shotgn
    bl   S_StartSound
    mov  x0, x21
    mov  w1, #S_PLAYER_ATTACK_2
    bl   P_SetMobjState
    mov  x0, x19
    mov  w1, #1
    bl   pspr_UseAmmo
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    mov  x0, x21
    bl   pspr_BulletSlope
    mov  w22, #7
1:  mov  x0, x21
    mov  w1, #0
    bl   pspr_GunShot
    subs w22, w22, #1
    b.ne 1b
    fexit

func A_fire_super_shotgun
    fenter
    mov  x19, x0
    ldr  x21, [x19, #PL_MO]
    mov  x0, x21
    mov  w1, #sfx_dshtgn
    bl   S_StartSound
    mov  x0, x21
    mov  w1, #S_PLAYER_ATTACK_2
    bl   P_SetMobjState
    mov  x0, x19
    mov  w1, #2
    bl   pspr_UseAmmo
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    mov  x0, x21
    bl   pspr_BulletSlope
    mov  w22, #20
1:  bl   P_Random                           // damage roll 3 x 5
    mov  w9, #3
    udiv w10, w0, w9
    msub w0, w10, w9, w0
    add  w0, w0, #1
    add  w23, w0, w0, lsl #2
    bl   pspr_Spread                        // angle + spread 19
    ldr  w9, [x21, #MO_ANGLE]
    add  w24, w9, w0, lsl #19
    bl   pspr_Spread                        // slope + spread 5
    adrl x9, bulletslope
    ldr  w9, [x9]
    add  w3, w9, w0, lsl #5
    mov  x0, x21
    mov  w1, w24
    mov  w2, #MISSILERANGE
    mov  w4, w23
    bl   P_LineAttack
    subs w22, w22, #1
    b.ne 1b
    fexit

func A_fire_chaingun
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  x21, [x19, #PL_MO]
    mov  x0, x21                            // step 1
    mov  w1, #sfx_pistol
    bl   S_StartSound
    mov  x0, x19                            // step 2
    bl   pspr_winfo
    ldr  w9, [x0, #WI_AMMO]
    add  x10, x19, #PL_AMMO
    ldr  w10, [x10, w9, uxtw #2]
    cbz  w10, .Lcg_ret
    mov  x0, x21                            // step 3
    mov  w1, #S_PLAYER_ATTACK_2
    bl   P_SetMobjState
    mov  x0, x19                            // step 4
    mov  w1, #1
    bl   pspr_UseAmmo
    // step 5: flash state + (current state - chaingun fire 1)
    ldr  x9, [x20, #PSP_STATE]
    adrl x10, states
    sub  x9, x9, x10
    mov  x10, #STATE_SIZE
    sdiv x9, x9, x10
    sub  w22, w9, #S_CHAINGUN_FIRE_1
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    add  w2, w2, w22
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    mov  x0, x21                            // step 6
    bl   pspr_BulletSlope
    ldr  w9, [x19, #PL_REFIRE]
    cmp  w9, #0
    cset w1, eq
    mov  x0, x21
    bl   pspr_GunShot
.Lcg_ret:
    fexit

// super shotgun reload sounds
func A_open_super_shotgun
    ldr  x0, [x0, #PL_MO]
    mov  w1, #sfx_dbopn
    b    S_StartSound

func A_load_super_shotgun
    ldr  x0, [x0, #PL_MO]
    mov  w1, #sfx_dbload
    b    S_StartSound

func A_close_super_shotgun
    fenter
    mov  x19, x0
    mov  x20, x1
    ldr  x0, [x19, #PL_MO]
    mov  w1, #sfx_dbcls
    bl   S_StartSound
    mov  x0, x19
    mov  x1, x20
    bl   A_refire
    fexit

// ---------------------------------------------------------------- §3.6 missiles
func A_fire_rocket
    fenter
    mov  x19, x0
    mov  w1, #1
    bl   pspr_UseAmmo
    ldr  x0, [x19, #PL_MO]
    mov  w1, #MT_ROCKET
    bl   P_SpawnPlayerMissile
    fexit

func A_fire_plasma
    fenter
    mov  x19, x0
    mov  w1, #1
    bl   pspr_UseAmmo
    bl   P_Random
    and  w20, w0, #1
    mov  x0, x19
    bl   pspr_winfo
    ldr  w2, [x0, #WI_FLASHSTATE]
    add  w2, w2, w20
    mov  x0, x19
    mov  w1, #ps_flash
    bl   P_SetPsprite
    ldr  x0, [x19, #PL_MO]
    mov  w1, #MT_PLASMA_SHOT
    bl   P_SpawnPlayerMissile
    fexit

func A_BFG_charge_sound
    ldr  x0, [x0, #PL_MO]
    mov  w1, #sfx_bfg
    b    S_StartSound

func A_fire_BFG
    fenter
    mov  x19, x0
    mov  w1, #BFGCELLS
    bl   pspr_UseAmmo
    ldr  x0, [x19, #PL_MO]
    mov  w1, #MT_BFG_SHOT
    bl   P_SpawnPlayerMissile
    fexit

// ---------------------------------------------------------------- §3.7 BFG rays (object action, x0 = BFG shot)
func A_BFG_rays
    fenter
    mov  x19, x0
    ldr  x25, [x19, #MO_TARGET]             // shooter (cause and attacker), may be 0
    mov  x20, x25
    cbnz x20, 1f
    adrl x20, pspr_noshooter
1:  mov  w21, #0                            // ray i
.Lbfg_loop:
    ldr  w9, [x19, #MO_ANGLE]
    mov  w10, #ANG45
    sub  w9, w9, w10
    ldr  w10, =0x01999999
    madd w1, w21, w10, w9
    mov  x0, x20
    mov  w2, #BULLETRANGE
    bl   P_AimLineAttack
    adrl x9, linetarget
    ldr  x22, [x9]
    cbz  x22, .Lbfg_next
    ldr  w0, [x22, #MO_X]
    ldr  w1, [x22, #MO_Y]
    ldr  w2, [x22, #MO_Z]
    ldr  w3, [x22, #MO_HEIGHT]
    add  w2, w2, w3, asr #2
    mov  w3, #MT_BFG_HIT
    bl   P_SpawnMobj
    mov  w23, #0                            // damage
    mov  w24, #15
2:  bl   P_Random
    and  w0, w0, #7
    add  w23, w23, w0
    add  w23, w23, #1
    subs w24, w24, #1
    b.ne 2b
    mov  x0, x22
    mov  x1, x25
    mov  x2, x25
    mov  w3, w23
    bl   P_DamageMobj
.Lbfg_next:
    add  w21, w21, #1
    cmp  w21, #40
    b.lt .Lbfg_loop
    fexit

    .ltorg
