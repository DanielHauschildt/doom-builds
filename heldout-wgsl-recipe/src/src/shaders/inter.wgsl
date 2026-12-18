// inter.wgsl — getting things (chapter 07 §4, §5).

const BONUSADD: i32 = 6;

fn clipammo(a: i32) -> i32 {
  switch (a) { case 0: { return 10; } case 1: { return 4; } case 2: { return 20; } default: { return 1; } }
}

fn P_GiveAmmo(p: i32, a: i32, num_in: i32) -> bool {
  if (a < 0 || a >= 4) { return false; }
  if (G.players[p].ammo[a] == G.players[p].maxammo[a]) { return false; }
  var num = num_in;
  if (num != 0) { num = num * clipammo(a); } else { num = clipammo(a) / 2; }
  if (G.gameskill == 0 || G.gameskill == 4) { num = num << 1u; }
  let old = G.players[p].ammo[a];
  G.players[p].ammo[a] = min(old + num, G.players[p].maxammo[a]);
  if (old != 0) { return true; }
  let rw = G.players[p].readyweapon;
  switch (a) {
    case 0: {
      if (rw == wp_fist) {
        if (G.players[p].weaponowned[wp_chaingun] != 0) { G.players[p].pendingweapon = wp_chaingun; }
        else { G.players[p].pendingweapon = wp_pistol; }
      }
    }
    case 1: { if ((rw == wp_fist || rw == wp_pistol) && G.players[p].weaponowned[wp_shotgun] != 0) { G.players[p].pendingweapon = wp_shotgun; } }
    case 2: { if ((rw == wp_fist || rw == wp_pistol) && G.players[p].weaponowned[wp_plasma] != 0) { G.players[p].pendingweapon = wp_plasma; } }
    default: { if (rw == wp_fist && G.players[p].weaponowned[wp_missile] != 0) { G.players[p].pendingweapon = wp_missile; } }
  }
  return true;
}

fn P_GiveWeapon(p: i32, w: i32, dropped: bool) -> bool {
  let am = weap(w, WI_AMMO);
  if (G.netgame != 0 && G.deathmatch != 2 && !dropped) {
    if (G.players[p].weaponowned[w] != 0) { return false; }
    G.players[p].bonuscount = G.players[p].bonuscount + BONUSADD;
    G.players[p].weaponowned[w] = 1;
    if (G.deathmatch != 0) { P_GiveAmmo(p, am, 5); } else { P_GiveAmmo(p, am, 2); }
    G.players[p].pendingweapon = w;
    if (p == G.consoleplayer) { S_StartSound(-1, SFX_WPNUP); }
    return false;
  }
  var gaveammo = false;
  if (am != am_noammo) { gaveammo = P_GiveAmmo(p, am, select(2, 1, dropped)); }
  var gaveweapon = false;
  if (G.players[p].weaponowned[w] == 0) {
    gaveweapon = true;
    G.players[p].weaponowned[w] = 1;
    G.players[p].pendingweapon = w;
  }
  return gaveweapon || gaveammo;
}

fn P_GiveBody(p: i32, num: i32) -> bool {
  if (G.players[p].health >= 100) { return false; }
  G.players[p].health = min(G.players[p].health + num, 100);
  mo[G.players[p].mo].health = G.players[p].health;
  return true;
}

fn P_GiveArmor(p: i32, t: i32) -> bool {
  let hits = t * 100;
  if (G.players[p].armorpoints >= hits) { return false; }
  G.players[p].armortype = t;
  G.players[p].armorpoints = hits;
  return true;
}

fn P_GivePower(p: i32, pw: i32) -> bool {
  switch (pw) {
    case 0: { G.players[p].powers[pw] = 30 * 35; return true; }
    case 2: { G.players[p].powers[pw] = 60 * 35; let m = G.players[p].mo; mo[m].flags = mo[m].flags | MF_SHADOWED; return true; }
    case 5: { G.players[p].powers[pw] = 120 * 35; return true; }
    case 3: { G.players[p].powers[pw] = 60 * 35; return true; }
    case 1: { P_GiveBody(p, 100); G.players[p].powers[pw] = 1; return true; }
    default: {
      if (G.players[p].powers[pw] != 0) { return false; }
      G.players[p].powers[pw] = 1;
      return true;
    }
  }
}

// the toucher picks up the special (chapter 07 §5)
fn P_TouchSpecialThing(special: i32, toucher: i32) {
  let delta = mo[special].z - mo[toucher].z;
  if (delta > mo[toucher].height || delta < -8 * FRACUNIT) { return; }
  let p = mo[toucher].player;
  if (p < 0) { return; }
  if (mo[toucher].health <= 0) { return; }
  var sound = SFX_ITEMUP;
  var msg = -1;
  let dropped = (mo[special].flags & MF_DROPPED) != 0;
  let spr = mo[special].sprite;
  var card = -1;
  var give = 0; var ga = 0; var gn = 0; var gcount = 1; var gw = 0; var gdrop = false; var gpw = 0; var need = true; var medikit = false;
  switch (spr) {
    case SPR_ARM1: { give = 1; ga = 1; msg = TXT_PICKUP_GREEN_ARMOR; }
    case SPR_ARM2: { give = 1; ga = 2; msg = TXT_PICKUP_BLUE_ARMOR; }
    case SPR_BON1: {
      G.players[p].health = min(G.players[p].health + 1, 200);
      mo[G.players[p].mo].health = G.players[p].health;
      msg = TXT_PICKUP_HEALTH_BONUS;
    }
    case SPR_BON2: {
      G.players[p].armorpoints = min(G.players[p].armorpoints + 1, 200);
      if (G.players[p].armortype == 0) { G.players[p].armortype = 1; }
      msg = TXT_PICKUP_ARMOR_BONUS;
    }
    case SPR_SOUL: {
      G.players[p].health = min(G.players[p].health + 100, 200);
      mo[G.players[p].mo].health = G.players[p].health;
      msg = TXT_PICKUP_SOULSPHERE; sound = SFX_GETPOW;
    }
    case SPR_MEGA: {
      if (G.gamemode != GM_COMMERCIAL) { return; }
      G.players[p].health = 200;
      mo[G.players[p].mo].health = 200;
      give = 1; ga = 2; need = false;
      msg = TXT_PICKUP_MEGASPHERE; sound = SFX_GETPOW;
    }
    case SPR_BKEY: { card = 0; msg = TXT_PICKUP_BLUE_KEYCARD; }
    case SPR_YKEY: { card = 1; msg = TXT_PICKUP_YELLOW_KEYCARD; }
    case SPR_RKEY: { card = 2; msg = TXT_PICKUP_RED_KEYCARD; }
    case SPR_BSKU: { card = 3; msg = TXT_PICKUP_BLUE_SKULL_KEY; }
    case SPR_YSKU: { card = 4; msg = TXT_PICKUP_YELLOW_SKULL_KEY; }
    case SPR_RSKU: { card = 5; msg = TXT_PICKUP_RED_SKULL_KEY; }
    case SPR_STIM: { give = 2; gn = 10; msg = TXT_PICKUP_STIMPACK; }
    case SPR_MEDI: {
      give = 2; gn = 25; medikit = true;
    }
    case SPR_PINV: { give = 5; gpw = pw_invulnerability; msg = TXT_PICKUP_INVULNERABILITY; sound = SFX_GETPOW; }
    case SPR_PSTR: {
      give = 5; gpw = pw_strength; msg = TXT_PICKUP_BERSERK_PACK;
      if (G.players[p].readyweapon != wp_fist) { G.players[p].pendingweapon = wp_fist; }
      sound = SFX_GETPOW;
    }
    case SPR_PINS: { give = 5; gpw = pw_invisibility; msg = TXT_PICKUP_PARTIAL_INVISIBILITY; sound = SFX_GETPOW; }
    case SPR_SUIT: { give = 5; gpw = pw_ironfeet; msg = TXT_PICKUP_RADIATION_SUIT; sound = SFX_GETPOW; }
    case SPR_PMAP: { give = 5; gpw = pw_allmap; msg = TXT_PICKUP_COMPUTER_MAP; sound = SFX_GETPOW; }
    case SPR_PVIS: { give = 5; gpw = pw_infrared; msg = TXT_PICKUP_LIGHT_VISOR; sound = SFX_GETPOW; }
    case SPR_CLIP: { give = 3; ga = 0; gn = select(1, 0, dropped); msg = TXT_PICKUP_CLIP; }
    case SPR_AMMO: { give = 3; ga = 0; gn = 5; msg = TXT_PICKUP_BOX_OF_BULLETS; }
    case SPR_ROCK: { give = 3; ga = 3; gn = 1; msg = TXT_PICKUP_ROCKET; }
    case SPR_BROK: { give = 3; ga = 3; gn = 5; msg = TXT_PICKUP_BOX_OF_ROCKETS; }
    case SPR_CELL: { give = 3; ga = 2; gn = 1; msg = TXT_PICKUP_ENERGY_CELL; }
    case SPR_CELP: { give = 3; ga = 2; gn = 5; msg = TXT_PICKUP_CELL_PACK; }
    case SPR_SHEL: { give = 3; ga = 1; gn = 1; msg = TXT_PICKUP_SHELLS; }
    case SPR_SBOX: { give = 3; ga = 1; gn = 5; msg = TXT_PICKUP_BOX_OF_SHELLS; }
    case SPR_BPAK: {
      if (G.players[p].backpack == 0) {
        for (var i = 0; i < 4; i++) { G.players[p].maxammo[i] = G.players[p].maxammo[i] * 2; }
        G.players[p].backpack = 1;
      }
      give = 3; ga = 0; gn = 1; gcount = 4; need = false;
      msg = TXT_PICKUP_BACKPACK;
    }
    case SPR_BFUG: { give = 4; gw = wp_bfg; gdrop = false; msg = TXT_PICKUP_BFG; sound = SFX_WPNUP; }
    case SPR_MGUN: { give = 4; gw = wp_chaingun; gdrop = dropped; msg = TXT_PICKUP_CHAINGUN; sound = SFX_WPNUP; }
    case SPR_CSAW: { give = 4; gw = wp_chainsaw; gdrop = false; msg = TXT_PICKUP_CHAINSAW; sound = SFX_WPNUP; }
    case SPR_LAUN: { give = 4; gw = wp_missile; gdrop = false; msg = TXT_PICKUP_ROCKET_LAUNCHER; sound = SFX_WPNUP; }
    case SPR_PLAS: { give = 4; gw = wp_plasma; gdrop = false; msg = TXT_PICKUP_PLASMA_RIFLE; sound = SFX_WPNUP; }
    case SPR_SHOT: { give = 4; gw = wp_shotgun; gdrop = dropped; msg = TXT_PICKUP_SHOTGUN; sound = SFX_WPNUP; }
    case SPR_SGN2: { give = 4; gw = wp_supershotgun; gdrop = dropped; msg = TXT_PICKUP_SUPER_SHOTGUN; sound = SFX_WPNUP; }
    default: { fatal_error_code(9110); return; }
  }
  // one call of each giving rule (keeps the compiled shader small)
  var ok = true;
  if (give == 1) { ok = P_GiveArmor(p, ga); }
  else if (give == 2) { ok = P_GiveBody(p, gn); }
  else if (give == 3) { for (var i = 0; i < gcount; i++) { let r = P_GiveAmmo(p, ga + i, gn); if (i == 0) { ok = r; } } }
  else if (give == 4) { ok = P_GiveWeapon(p, gw, gdrop); }
  else if (give == 5) { ok = P_GivePower(p, gpw); }
  if (!ok && need) { return; }
  if (medikit) { if (G.players[p].health < 25) { msg = TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT; } else { msg = TXT_PICKUP_MEDIKIT; } }
  if (card >= 0) {
    if (G.players[p].cards[card] == 0) {
      G.players[p].message = msg;
      G.players[p].bonuscount = BONUSADD;
      G.players[p].cards[card] = 1;
    }
    if (G.netgame != 0) { return; }
  } else {
    G.players[p].message = msg;
  }
  if (sound == SFX_GETPOW && G.gameversion == EXE_1_2) { sound = SFX_ITEMUP; }
  if ((mo[special].flags & MF_COUNTS_AS_ITEM) != 0) { G.players[p].itemcount = G.players[p].itemcount + 1; }
  P_RemoveMobj(special);
  G.players[p].bonuscount = G.players[p].bonuscount + BONUSADD;
  if (p == G.consoleplayer) { S_StartSound(-1, sound); }
}
