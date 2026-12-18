// sec_a.wgsl — section A (chapters 06, 07, player of 04): interface labels and the dispatch switch.
// Files: enemy.wgsl (monsters), pspr.wgsl (player tic, weapons), inter.wgsl (items).
const L_PLAYERTHINK: i32 = 200;   // ar: player
const L_SETPSPR: i32 = 300;       // ar: player, position (0 weapon, 1 flash), state

fn dispatch_a(p: i32) {
  switch (p) {
    case L_PLAYERTHINK: { p_playerthink(); }
    case L_PT_1: { p_pt_1(); }
    case L_PT_2: { p_pt_2(); }
    case L_PT_3: { p_pt_3(); }
    case L_PT_USE: { p_pt_use(); }
    case L_MOVE_USE: { p_move_use(); }
    case L_MOVE_USE_1: { p_move_use_1(); }
    case L_PT_DEAD: { p_pt_dead(); }
    case L_CHASE: { p_chase(); }
    case L_CHASE_2: { p_chase_2(); }
    case L_CHASE_3: { p_chase_3(); }
    case L_CHASE_4: { p_chase_4(); }
    case L_MOVE: { p_move(); }
    case L_MOVE_1: { p_move_1(); }
    case L_TRYWALK: { p_trywalk(); }
    case L_TRYWALK_1: { p_trywalk_1(); }
    case L_NEWCHASEDIR: { p_newchasedir(); }
    case L_NCD_STEP: { p_ncd_step(); }
    case L_NCD_RET: { p_ncd_ret(); }
    case L_FIREWEAPON: { p_fireweapon(); }
    case L_FIREWEAPON_1: { p_fireweapon_1(); }
    case L_FIREWEAPON_2: { p_fireweapon_2(); }
    case L_FIREWEAPON_3: { p_fireweapon_3(); }
    case L_CHECKAMMO: { p_checkammo(); }
    case L_CHECKAMMO_1: { p_checkammo_1(); }
    case L_MELMIS: { p_melmis(); }
    case L_MONGUN: { p_mongun(); }
    case L_MONGUN_LOOP: { p_mongun_loop(); }
    case L_REFIRE: { p_refire(); }
    case L_FATVOL: { p_fatvol(); }
    case L_FATVOL_1: { p_fatvol_1(); }
    case L_FATVOL_2: { p_fatvol_2(); }
    case L_SHOOTSKULL: { p_shootskull(); }
    case L_SHOOTSKULL_1: { p_shootskull_1(); }
    case L_PAINDIE_1: { p_paindie_1(); }
    case L_PAINDIE_2: { p_paindie_2(); }
    case L_REVLAUNCH_1: { p_revlaunch_1(); }
    case L_VILECHASE_LOOP: { p_vilechase_loop(); }
    case L_VILECHASE_CHK: { p_vilechase_chk(); }
    case L_VILECHASE_2: { p_vilechase_2(); }
    case L_VILECHASE_3: { p_vilechase_3(); }
    case L_VILEATK_1: { p_vileatk_1(); }
    case L_SPAWNFLY: { p_spawnfly(); }
    case L_SPAWNFLY_1: { p_spawnfly_1(); }
    case L_SPAWNFLY_2: { p_spawnfly_2(); }
    case L_BRAINSPIT_1: { p_brainspit_1(); }
    case L_BRAINSCREAM_LOOP: { p_brainscream_loop(); }
    case L_BRAINSCREAM_1: { p_brainscream_1(); }
    case L_BRAINEXPL_1: { p_brainexpl_1(); }
    case L_BFGSPRAY_LOOP: { p_bfgspray_loop(); }
    case L_PGUN: { p_pgun(); }
    case L_PGUN_1: { p_pgun_1(); }
    case L_PGUN_2: { p_pgun_2(); }
    case L_PGUN_LOOP: { p_pgun_loop(); }
    case L_PMELEE: { p_pmelee(); }
    case L_PMELEE_1: { p_pmelee_1(); }
    case L_PPLASMA_1: { p_pplasma_1(); }
    case L_SETPSPR: { p_setpspr(); }
    case L_SETPSPR_LOOP: { p_setpspr_loop(); }
    case L_SETPSPR_2: { p_setpspr_2(); }
    case L_MOVEPSPR: { p_movepspr(); }
    case L_MOVEPSPR_LOOP: { p_movepspr_loop(); }
    case L_WREADY_1: { p_wready_1(); }
    case L_GUNFLASH_1: { p_gunflash_1(); }
    default: { dispatch_a_bad(p); }
  }
}
// lavapipe mis-selects cases of switches spanning wide value ranges: one switch per label range
fn dispatch_a_bad(p: i32) {
  // an action given to a state it doesn't belong to (possible only through a patch) does nothing
  if (p >= L_ACT && p < L_PACT + 1000) { mret(0); } else { fatal_error_code(9000); }
}
fn dispatch_act(p: i32) {
  switch (p) {
    case L_ACT + ACT_LOOK_FOR_A_TARGET: { act_look(); }
    case L_ACT + ACT_CHASE: { act_chase(); }
    case L_ACT + ACT_CHASE_WITH_HOOF_STEP: { act_chase_hoof(); }
    case L_ACT + ACT_CHASE_WITH_METAL_STEP: { act_chase_metal(); }
    case L_ACT + ACT_CHASE_WITH_ARACHNOTRON_STEP: { act_chase_arach(); }
    case L_ACT + ACT_ZOMBIEMAN_SHOT: { act_zombieman_shot(); }
    case L_ACT + ACT_SHOTGUN_GUY_SHOT: { act_shotgun_guy_shot(); }
    case L_ACT + ACT_CHAINGUNNER_SHOT: { act_chaingunner_shot(); }
    case L_ACT + ACT_CHAINGUNNER_KEEPS_FIRING: { act_chaingunner_refire(); }
    case L_ACT + ACT_MASTERMIND_KEEPS_FIRING: { act_mastermind_refire(); }
    case L_ACT + ACT_IMP_ATTACK: { act_imp_attack(); }
    case L_ACT + ACT_DEMON_BITE: { act_demon_bite(); }
    case L_ACT + ACT_CACODEMON_ATTACK: { act_cacodemon_attack(); }
    case L_ACT + ACT_BARON_ATTACK: { act_baron_attack(); }
    case L_ACT + ACT_REVENANT_PUNCH: { act_revenant_punch(); }
    case L_ACT + ACT_CYBERDEMON_ROCKET: { act_cyberdemon_rocket(); }
    case L_ACT + ACT_ARACHNOTRON_SHOT: { act_arachnotron_shot(); }
    case L_ACT + ACT_MANCUBUS_VOLLEY_1: { act_volley1(); }
    case L_ACT + ACT_MANCUBUS_VOLLEY_2: { act_volley2(); }
    case L_ACT + ACT_MANCUBUS_VOLLEY_3: { act_volley3(); }
    case L_ACT + ACT_EXPLODE: { act_explode(); }
    case L_ACT + ACT_CUBE_FLIES: { act_cube_flies(); }
    case L_ACT + ACT_CUBE_FLIES_WITH_SOUND: { act_cube_flies_sound(); }
    case L_ACT + ACT_SPIT_CUBE: { act_spit_cube(); }
    case L_ACT + ACT_ICON_DEATH_EXPLOSIONS: { act_icon_death_explosions(); }
    case L_ACT + ACT_ICON_EXPLOSION_AGAIN: { act_icon_explosion_again(); }
    case L_ACT + ACT_BFG_RAYS: { act_bfg_rays(); }
    case L_ACT + ACT_PAIN_ELEMENTAL_ATTACK: { act_pain_attack(); }
    case L_ACT + ACT_PAIN_ELEMENTAL_DEATH: { act_pain_death(); }
    case L_ACT + ACT_REVENANT_LAUNCH: { act_revenant_launch(); }
    case L_ACT + ACT_ARCH_VILE_CHASE: { act_vile_chase(); }
    case L_ACT + ACT_ARCH_VILE_BLAST: { act_vile_blast(); }
    default: { dispatch_a_bad(p); }
  }
}
fn dispatch_pact(p: i32) {
  switch (p) {
    case L_PACT + ACT_WEAPON_READY: { pact_weapon_ready(); }
    case L_PACT + ACT_REFIRE: { pact_refire(); }
    case L_PACT + ACT_CHECK_RELOAD: { pact_check_reload(); }
    case L_PACT + ACT_CLOSE_SUPER_SHOTGUN: { pact_close_ssg(); }
    case L_PACT + ACT_LOWER_WEAPON: { pact_lower(); }
    case L_PACT + ACT_RAISE_WEAPON: { pact_raise(); }
    case L_PACT + ACT_GUN_FLASH: { pact_gun_flash(); }
    case L_PACT + ACT_LIGHT_OFF, L_PACT + ACT_LIGHT_1, L_PACT + ACT_LIGHT_2, L_PACT + ACT_OPEN_SUPER_SHOTGUN,
         L_PACT + ACT_LOAD_SUPER_SHOTGUN, L_PACT + ACT_BFG_CHARGE_SOUND: { pact_simple(); }
    case L_PACT + ACT_FIRE_PISTOL: { pact_fire_pistol(); }
    case L_PACT + ACT_FIRE_SHOTGUN: { pact_fire_shotgun(); }
    case L_PACT + ACT_FIRE_SUPER_SHOTGUN: { pact_fire_ssg(); }
    case L_PACT + ACT_FIRE_CHAINGUN: { pact_fire_chaingun(); }
    case L_PACT + ACT_PUNCH: { pact_punch(); }
    case L_PACT + ACT_SAW: { pact_saw(); }
    case L_PACT + ACT_FIRE_ROCKET: { pact_fire_rocket(); }
    case L_PACT + ACT_FIRE_PLASMA: { pact_fire_plasma(); }
    case L_PACT + ACT_FIRE_BFG: { pact_fire_bfg(); }
    default: { dispatch_a_bad(p); }
  }
}
