// Chapter 14: FNV-1a state hash. One line = 16 words at out[HASHOUT + 16*n]:
// gametic, episode, map, leveltime, R raw, R, P, M, S, L, T, ALL.
// hash_enum numbers the mobjs, hash_main runs one workgroup per section, hash_fin combines.
const HASHOUT = 16;
var<private> h: u32;

fn hb(v: u32) { h = (h ^ v) * 0x01000193u; }
fn hi(v: i32) {
  let u = u32(v);
  var x = (h ^ (u & 255u)) * 0x01000193u;
  x = (x ^ ((u >> 8u) & 255u)) * 0x01000193u;
  x = (x ^ ((u >> 16u) & 255u)) * 0x01000193u;
  h = (x ^ (u >> 24u)) * 0x01000193u;
}
fn midx(m: i32) -> i32 {
  if (m <= 0) { return -1; }
  if (th[m].func != FN_MOBJ) { return -1; }
  return mo[m].idx;
}

@compute @workgroup_size(1)
fn hash_enum() {
  if (g.hashed == 0) { return; }
  var n = 0; var t = th[0].next;
  loop {
    if (t == 0) { break; }
    if (th[t].func == FN_MOBJ) { mo[t].idx = n; n++; }
    t = th[t].next;
  }
  out[0] = u32(n);
}

fn hash_players() {
  for (var i = 0; i < 4; i++) {
    hi(b2i(g.playeringame[i] != 0));
    if (g.playeringame[i] == 0) { continue; }
    let m = pl[i].mo;
    hi(pl[i].playerstate); hi(midx(m));
    hi(mo[m].x); hi(mo[m].y); hi(mo[m].z); hi(i32(mo[m].angle)); hi(mo[m].momx); hi(mo[m].momy); hi(mo[m].momz);
    hi(pl[i].viewz); hi(pl[i].viewheight); hi(pl[i].deltaviewheight); hi(pl[i].bob);
    hi(pl[i].health); hi(pl[i].armorpoints); hi(pl[i].armortype); hi(pl[i].readyweapon); hi(pl[i].pendingweapon);
    for (var k = 0; k < 4; k++) { hi(pl[i].ammo[k]); }
    for (var k = 0; k < 4; k++) { hi(pl[i].maxammo[k]); }
    for (var k = 0; k < 9; k++) { hi(pl[i].weaponowned[k]); }
    for (var k = 0; k < 6; k++) { hi(pl[i].cards[k]); }
    for (var k = 0; k < 6; k++) { hi(pl[i].powers[k]); }
    hi(pl[i].backpack); hi(pl[i].killcount); hi(pl[i].itemcount); hi(pl[i].secretcount);
    hi(pl[i].damagecount); hi(pl[i].bonuscount); hi(pl[i].extralight); hi(pl[i].fixedcolormap);
    hi(pl[i].refire); hi(pl[i].attackdown); hi(pl[i].usedown); hi(pl[i].cheats); hi(midx(pl[i].attacker));
    for (var k = 0; k < 2; k++) {
      hi(pl[i].psp[k].state); hi(pl[i].psp[k].tics); hi(pl[i].psp[k].sx); hi(pl[i].psp[k].sy);
    }
  }
}

fn hash_mobjs() {
  hi(i32(out[0]));
  var t = th[0].next;
  loop {
    if (t == 0) { break; }
    if (th[t].func == FN_MOBJ) {
      hi(mo[t].ty); hi(mo[t].x); hi(mo[t].y); hi(mo[t].z); hi(i32(mo[t].angle));
      hi(mo[t].momx); hi(mo[t].momy); hi(mo[t].momz); hi(mo[t].floorz); hi(mo[t].ceilingz);
      hi(mo[t].radius); hi(mo[t].height); hi(mo[t].health); hi(mo[t].state); hi(mo[t].tics);
      hi(mo[t].sprite); hi(mo[t].frame); hi(mo[t].flags); hi(mo[t].movedir); hi(mo[t].movecount);
      hi(mo[t].reactiontime); hi(mo[t].threshold); hi(mo[t].lastlook);
      hi(midx(mo[t].tgt)); hi(midx(mo[t].tracer)); hi(mo[t].player - 1);
    }
    t = th[t].next;
  }
}

fn hash_sectors() {
  for (var s = 0; s < g.numsectors; s++) {
    hi(w.sectors[s].floorheight); hi(w.sectors[s].ceilingheight); hi(w.sectors[s].lightlevel);
    hi(w.sectors[s].special); hi(w.sectors[s].tag); hi(w.sectors[s].floorpic); hi(w.sectors[s].ceilingpic);
    hi(b2i(w.sectors[s].specialdata != 0)); hi(w.sectors[s].soundtraversed); hi(midx(w.sectors[s].soundtarget));
  }
}

fn hash_lines() {
  for (var i = 0; i < g.numlines; i++) { hi(w.lines[i].special); hi(w.lines[i].flags & ~0x100); }
  for (var i = 0; i < g.numsides; i++) {
    hi(w.sides[i].textureoffset); hi(w.sides[i].rowoffset);
    hi(w.sides[i].toptexture); hi(w.sides[i].bottomtexture); hi(w.sides[i].midtexture);
  }
}

fn hash_specials() {
  var t = th[0].next;
  loop {
    if (t == 0) { break; }
    if (t >= MAXMOBJ && th[t].func != FN_REMOVED) {
      let i = t - MAXMOBJ; let k = sp[i].kind;
      hi(k - 1);
      switch k {
        case FN_DOOR: {
          hi(sp[i].ty); hi(sp[i].sector); hi(sp[i].topheight); hi(sp[i].speed); hi(sp[i].direction); hi(sp[i].topwait); hi(sp[i].topcountdown);
        }
        case FN_FLOOR: {
          hi(sp[i].ty); hi(sp[i].crush); hi(sp[i].sector); hi(sp[i].direction); hi(sp[i].newspecial); hi(sp[i].texture); hi(sp[i].dest); hi(sp[i].speed);
        }
        case FN_CEILING: {
          hi(sp[i].ty); hi(sp[i].sector); hi(sp[i].bottomheight); hi(sp[i].topheight); hi(sp[i].speed); hi(sp[i].crush);
          hi(sp[i].direction); hi(sp[i].tag); hi(sp[i].olddirection);
        }
        case FN_PLAT: {
          hi(sp[i].sector); hi(sp[i].speed); hi(sp[i].low); hi(sp[i].high); hi(sp[i].wait); hi(sp[i].count);
          hi(sp[i].status); hi(sp[i].oldstatus); hi(sp[i].crush); hi(sp[i].tag); hi(sp[i].ty);
        }
        case FN_FLASH: { hi(sp[i].sector); hi(sp[i].count); hi(sp[i].maxlight); hi(sp[i].minlight); hi(sp[i].maxtime); hi(sp[i].mintime); }
        case FN_STROBE: { hi(sp[i].sector); hi(sp[i].count); hi(sp[i].minlight); hi(sp[i].maxlight); hi(sp[i].darktime); hi(sp[i].brighttime); }
        case FN_GLOW: { hi(sp[i].sector); hi(sp[i].minlight); hi(sp[i].maxlight); hi(sp[i].direction); }
        default: { hi(sp[i].sector); hi(sp[i].count); hi(sp[i].maxlight); hi(sp[i].minlight); }
      }
    }
    t = th[t].next;
  }
  hi(g.numspechit);
}

@compute @workgroup_size(1)
fn hash_main(@builtin(workgroup_id) id: vec3<u32>) {
  if (g.hashed == 0) { return; }
  h = 0x811C9DC5u;
  switch id.x {
    case 0u: { hash_players(); }
    case 1u: { hash_mobjs(); }
    case 2u: { hash_sectors(); }
    case 3u: { hash_lines(); }
    default: { hash_specials(); }
  }
  out[1u + id.x] = h;
}

@compute @workgroup_size(1)
fn hash_fin() {
  if (g.hashed != 0) {
    let o = HASHOUT + 16 * g.nhash;
    g.nhash++;
    out[o] = u32(g.gametic); out[o + 1] = u32(g.gameepisode); out[o + 2] = u32(g.gamemap); out[o + 3] = u32(g.leveltime);
    h = 0x811C9DC5u;
    hi(g.prndindex);
    out[o + 4] = u32(g.prndindex); out[o + 5] = h;
    for (var k = 0; k < 5; k++) { out[o + 6 + k] = out[1 + k]; }
    h = 0x811C9DC5u;
    hi(g.leveltime); hi(g.gametic); hi(g.gameepisode); hi(g.gamemap);
    for (var k = 0; k < 6; k++) { hi(i32(out[o + 5 + k])); }
    out[o + 11] = h;
  }
}

// last kernel of every tic
@compute @workgroup_size(1)
fn tic_end() {
  if (g.done == 0) {
    g.gametic++;
    if (g.framevalid != 0 && g.gamestate == 0) { g.nframes++; }
  }
}
