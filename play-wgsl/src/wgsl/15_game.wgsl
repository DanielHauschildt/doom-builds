// Chapters 01, 03 (level setup), 10.5/10.6 (intermission and finale tickers), 12 (demo playback).
const GA_NOTHING = 0;
const GA_LOADLEVEL = 1;
const GA_NEWGAME = 2;
const GA_PLAYDEMO = 3;
const GA_COMPLETED = 4;
const GA_VICTORY = 5;
const GA_WORLDDONE = 6;
const GS_LEVEL = 0;
const GS_INTERMISSION = 1;
const GS_FINALE = 2;
const GS_DEMOSCREEN = 3;

fn up8(o: i32) -> u32 {                  // 4 name bytes, upper-cased
  var r = 0u;
  for (var i = 3; i >= 0; i--) {
    var c = u32(wad8(o + i));
    if (c >= 97u && c <= 122u) { c -= 32u; }
    r = (r << 8u) | c;
  }
  return r;
}
// names are zero-filled after the terminator so that they compare as two words
fn name0(o: i32) -> u32 { let a = up8(o); return zterm(a); }
fn name1(o: i32) -> u32 { if (haszero(up8(o))) { return 0u; } return zterm(up8(o + 4)); }
fn haszero(a: u32) -> bool { return (a & 255u) == 0u || (a & 0xff00u) == 0u || (a & 0xff0000u) == 0u || (a >> 24u) == 0u; }
fn zterm(a: u32) -> u32 {
  if ((a & 255u) == 0u) { return 0u; }
  if ((a & 0xff00u) == 0u) { return a & 255u; }
  if ((a & 0xff0000u) == 0u) { return a & 0xffffu; }
  return a;
}
fn namehash(a: u32, b: u32) -> u32 { return (a * 0x9E3779B1u) ^ (b * 0x85EBCA6Bu) ^ (a >> 15u) ^ (b >> 13u); }

fn texnum(o: i32) -> i32 {
  if (wad8(o) == 45) { return 0; }       // "-"
  let a = name0(o); let b = name1(o);
  var h = (namehash(a, b) >> 4u) & 4095u;
  loop {
    let t = T.texhash[h];
    if (t == 0) { fatal(20, o); return 0; }
    if (T.tex[t - 1].name0 == a && T.tex[t - 1].name1 == b) { return t - 1; }
    h = (h + 1u) & 4095u;
  }
  return 0;
}
fn lumpnum(a: u32, b: u32) -> i32 {
  var h = (namehash(a, b) >> 4u) & 16383u;
  loop {
    let t = T.lumphash[h];
    if (t == 0) { return -1; }
    if (T.lumps[t - 1].name0 == a && T.lumps[t - 1].name1 == b) { return t - 1; }
    h = (h + 1u) & 16383u;
  }
  return -1;
}
fn flatnum(o: i32) -> i32 {
  let l = lumpnum(name0(o), name1(o));
  if (l < 0) { fatal(21, o); return 0; }
  return l - T.firstflat;
}

fn maplump() -> i32 {
  var a: u32; var b = 0u;
  if (g.gamemode == GM_COMMERCIAL) {     // MAPnn
    a = 0x50414Du | (u32(48 + g.gamemap / 10) << 24u); b = u32(48 + g.gamemap % 10);
  } else {                               // ExMy
    a = 0x45u | (u32(48 + g.gameepisode) << 8u) | 0x4D0000u | (u32(48 + g.gamemap) << 24u);
  }
  return lumpnum(a, b);
}

// P_SetupLevel steps 5..11: free the old level, load the map lumps, P_GroupLines
fn P_LoadMap() -> i32 {
  for (var i = 0; i < MAXTH; i++) { th[i] = Thinker(); }
  g.mobjcur = 0; g.speccur = 0;
  for (var i = 0; i < 4; i++) { pl[i].attacker = 0; }
  g.leveltime = 0;
  let lump = maplump();
  if (lump < 0) { fatal(22, g.gameepisode * 100 + g.gamemap); return 0; }
  var o = T.lumps[lump + 10].ofs; var n = T.lumps[lump + 10].len / 2;
  for (var i = 0; i < n; i++) { w.bmap[i] = wads16(o + i * 2); }
  g.bmaporgx = w.bmap[0] << 16u; g.bmaporgy = w.bmap[1] << 16u; g.bmapwidth = w.bmap[2]; g.bmapheight = w.bmap[3];
  for (var i = 0; i < g.bmapwidth * g.bmapheight; i++) { w.blocklinks[i] = 0; }
  let vo = T.lumps[lump + 4].ofs;
  // sectors
  o = T.lumps[lump + 8].ofs; n = T.lumps[lump + 8].len / 26; g.numsectors = n;
  for (var i = 0; i < n; i++) {
    let p = o + i * 26;
    w.sectors[i] = Sector();
    w.sectors[i].floorheight = wads16(p) << 16u; w.sectors[i].ceilingheight = wads16(p + 2) << 16u;
    w.sectors[i].floorpic = flatnum(p + 4); w.sectors[i].ceilingpic = flatnum(p + 12);
    w.sectors[i].lightlevel = wads16(p + 20); w.sectors[i].special = wads16(p + 22); w.sectors[i].tag = wads16(p + 24);
    w.sectors[i].bleft = MAXINT; w.sectors[i].bright = MININT; w.sectors[i].bbottom = MAXINT; w.sectors[i].btop = MININT;
  }
  // sides
  o = T.lumps[lump + 3].ofs; n = T.lumps[lump + 3].len / 30; g.numsides = n;
  for (var i = 0; i < n; i++) {
    let p = o + i * 30;
    w.sides[i].textureoffset = wads16(p) << 16u; w.sides[i].rowoffset = wads16(p + 2) << 16u;
    var t = array<i32, 3>();
    for (var k = 0; k < 3; k++) { t[k] = texnum(p + 4 + k * 8); }
    w.sides[i].toptexture = t[0]; w.sides[i].bottomtexture = t[1]; w.sides[i].midtexture = t[2];
    w.sides[i].sector = wads16(p + 28);
  }
  // lines
  o = T.lumps[lump + 2].ofs; n = T.lumps[lump + 2].len / 14; g.numlines = n;
  var total = 0;
  for (var i = 0; i < n; i++) {
    let p = o + i * 14;
    let v1 = vo + 4 * wad16(p); let v2 = vo + 4 * wad16(p + 2);
    let x1 = wads16(v1) << 16u; let y1 = wads16(v1 + 2) << 16u; let x2 = wads16(v2) << 16u; let y2 = wads16(v2 + 2) << 16u;
    let dx = x2 - x1; let dy = y2 - y1;
    let s0 = wads16(p + 10); let s1 = wads16(p + 12);
    var st = ST_NEGATIVE;
    if (dx == 0) { st = ST_VERTICAL; } else if (dy == 0) { st = ST_HORIZONTAL; }
    else if (fixeddiv(dy, dx) > 0) { st = ST_POSITIVE; }
    var fs = -1; var bs = -1;
    if (s0 != -1) { fs = w.sides[s0].sector; }
    if (s1 != -1) { bs = w.sides[s1].sector; }
    w.lines[i] = Line(x1, y1, x2, y2, dx, dy, wads16(p + 4), wads16(p + 6), wads16(p + 8), s0, s1, st,
      max(y1, y2), min(y1, y2), min(x1, x2), max(x1, x2), fs, bs, 0);
    total++; w.sectors[fs].linecount++;
    if (bs != -1 && bs != fs) { total++; w.sectors[bs].linecount++; }
  }
  g.totallines = total;
  // segs, subsectors, nodes
  o = T.lumps[lump + 5].ofs; n = T.lumps[lump + 5].len / 12; g.numsegs = n;
  for (var i = 0; i < n; i++) {
    let p = o + i * 12;
    let v1 = vo + 4 * wad16(p); let v2 = vo + 4 * wad16(p + 2);
    let l = wad16(p + 6); let sd = wads16(p + 8);
    let a = select(w.lines[l].side1, w.lines[l].side0, sd == 0); let b = select(w.lines[l].side0, w.lines[l].side1, sd == 0);
    var bs = -1;
    if ((w.lines[l].flags & ML_TWOSIDED) != 0 && b >= 0) { bs = w.sides[b].sector; }
    w.segs[i] = Seg(wads16(v1) << 16u, wads16(v1 + 2) << 16u, wads16(v2) << 16u, wads16(v2 + 2) << 16u,
      u32(wad16(p + 4)) << 16u, wads16(p + 10) << 16u, l, a, w.sides[a].sector, bs);
  }
  o = T.lumps[lump + 6].ofs; n = T.lumps[lump + 6].len / 4; g.numss = n;
  for (var i = 0; i < n; i++) {
    let f = wad16(o + i * 4 + 2);
    w.ss[i] = Subsector(f, wad16(o + i * 4), w.sides[w.segs[f].side].sector);
  }
  o = T.lumps[lump + 7].ofs; n = T.lumps[lump + 7].len / 28; g.numnodes = n;
  for (var i = 0; i < n; i++) {
    let p = o + i * 28;
    w.nodes[i].x = wads16(p) << 16u; w.nodes[i].y = wads16(p + 2) << 16u;
    w.nodes[i].dx = wads16(p + 4) << 16u; w.nodes[i].dy = wads16(p + 6) << 16u;
    for (var k = 0; k < 8; k++) { w.nodes[i].bbox[k] = wads16(p + 8 + k * 2) << 16u; }
    w.nodes[i].c0 = wad16(p + 24); w.nodes[i].c1 = wad16(p + 26);
  }
  g.rejectofs = T.lumps[lump + 9].ofs; g.rejectlen = T.lumps[lump + 9].len;
  // P_GroupLines: linecount is rebuilt while appending, which keeps index order
  var acc = 0;
  for (var i = 0; i < g.numsectors; i++) {
    w.sectors[i].firstline = acc; acc += w.sectors[i].linecount; w.sectors[i].linecount = 0;
  }
  for (var i = 0; i < g.numlines; i++) {
    for (var k = 0; k < 2; k++) {
      let s = select(w.lines[i].bs, w.lines[i].fs, k == 0);
      if (s == -1 || (k == 1 && s == w.lines[i].fs)) { continue; }
      w.seclines[w.sectors[s].firstline + w.sectors[s].linecount] = i;
      w.sectors[s].linecount++;
      for (var v = 0; v < 2; v++) {      // M_AddToBox, with its else-if
        let x = select(w.lines[i].x2, w.lines[i].x1, v == 0); let y = select(w.lines[i].y2, w.lines[i].y1, v == 0);
        if (x < w.sectors[s].bleft) { w.sectors[s].bleft = x; } else if (x > w.sectors[s].bright) { w.sectors[s].bright = x; }
        if (y < w.sectors[s].bbottom) { w.sectors[s].bbottom = y; } else if (y > w.sectors[s].btop) { w.sectors[s].btop = y; }
      }
    }
  }
  for (var i = 0; i < g.numsectors; i++) {
    let t = w.sectors[i].btop; let b = w.sectors[i].bbottom; let l = w.sectors[i].bleft; let r = w.sectors[i].bright;
    w.sectors[i].sox = (r + l) / 2; w.sectors[i].soy = (t + b) / 2;
    w.sectors[i].btop = min((t - g.bmaporgy + MAXRADIUS) >> 23u, g.bmapheight - 1);
    w.sectors[i].bbottom = max((b - g.bmaporgy - MAXRADIUS) >> 23u, 0);
    w.sectors[i].bright = min((r - g.bmaporgx + MAXRADIUS) >> 23u, g.bmapwidth - 1);
    w.sectors[i].bleft = max((l - g.bmaporgx - MAXRADIUS) >> 23u, 0);
  }
  g.bodyqueslot = 0; g.numdmstarts = 0;
  return lump;
}

// G_InitNew up to G_DoLoadLevel
fn G_InitNew(skill_: i32, ep_: i32, map_: i32) {
  let skill = min(skill_, 4);
  var ep = ep_; var mp = map_;
  if (g.gameversion >= EXE_ULTIMATE) { if (ep == 0) { ep = 4; } } else { ep = clamp(ep, 1, 3); }
  if (ep > 1 && g.gamemode == GM_SHAREWARE) { ep = 1; }
  mp = max(mp, 1);
  if (mp > 9 && g.gamemode != GM_COMMERCIAL) { mp = 9; }
  g.prndindex = 0; g.rndindex = 0;
  g.respawnmonsters = b2i(skill == 4 || g.respawnparm != 0);
  let tofast = g.fastparm != 0 || (skill == 4 && g.gameskill != 4);
  let toslow = !tofast && skill != 4 && g.gameskill == 4;
  if (tofast || toslow) {
    for (var s = S_SARG_RUN1; s <= S_SARG_PAIN2; s++) {
      if (tofast) { T.states[s].tics = T.states[s].tics >> 1u; } else { T.states[s].tics = T.states[s].tics << 1u; }
    }
    T.info[MT_BRUISERSHOT].speed = select(15, 20, tofast) * FRACUNIT;
    T.info[MT_HEADSHOT].speed = select(10, 20, tofast) * FRACUNIT;
    T.info[MT_TROOPSHOT].speed = select(10, 20, tofast) * FRACUNIT;
  }
  for (var i = 0; i < 4; i++) { pl[i].playerstate = PST_REBORN; }
  g.usergame = 1; g.paused = 0; g.demoplayback = 0; g.automapactive = 0; g.viewactive = 1;
  g.gameepisode = ep; g.gamemap = mp; g.gameskill = skill;
  if (g.gamemode == GM_COMMERCIAL) { g.skytexture = T.skytex[select(select(2, 1, mp < 21), 0, mp < 12)]; }
  else { g.skytexture = T.skytex[clamp(ep - 1, 0, 3)]; }
}

fn G_ReadDemoTiccmd(i: i32) -> bool {
  let p = g.demo_p;
  if (p >= g.demo_end) { return false; }
  if (wad8(p) == 0x80) { return false; }
  pl[i].fwd = (wad8(p) << 24u) >> 24u;
  pl[i].side = (wad8(p + 1) << 24u) >> 24u;
  pl[i].turn = (wad8(p + 2) << 24u) >> 16u;
  pl[i].buttons = wad8(p + 3);
  g.demo_p = p + 4;
  return true;
}

// ---- intermission (wi_stuff.c); single-player statistics rules -----------------------------
const WI_NANIMS = array<i32, 3>(10, 9, 6);
fn wi_period(e: i32, i: i32) -> i32 { return select(11, 8, e == 2 && i == 5); }

fn WI_initAnimatedBack() {
  if (g.gamemode == GM_COMMERCIAL || g.wm_epsd > 2) { return; }
  var na = WI_NANIMS;
  for (var i = 0; i < na[g.wm_epsd]; i++) {
    g.wi_ctr[i] = -1;
    g.wi_next[i] = g.wi_bcnt + 1;
    if (g.wm_epsd != 1) { g.wi_next[i] += M_Random() % wi_period(g.wm_epsd, i); }
  }
}
fn WI_updateAnimatedBack() {
  if (g.gamemode == GM_COMMERCIAL || g.wm_epsd > 2) { return; }
  var na = WI_NANIMS;
  for (var i = 0; i < na[g.wm_epsd]; i++) {
    if (g.wi_bcnt != g.wi_next[i]) { continue; }
    if (g.wm_epsd != 1) { g.wi_ctr[i] = (g.wi_ctr[i] + 1) % 3; g.wi_next[i] = g.wi_bcnt + wi_period(g.wm_epsd, i); }
    else if (!(g.wi_state == 0 && i == 7) && g.wm_next == min(i + 1, 8)) {
      g.wi_ctr[i] = min(g.wi_ctr[i] + 1, select(0, 2, i == 7));
      g.wi_next[i] = g.wi_bcnt + 11;
    }
  }
}

fn G_DoCompleted() {
  g.gameaction = GA_NOTHING;
  for (var i = 0; i < 4; i++) {
    if (g.playeringame[i] == 0) { continue; }
    for (var k = 0; k < 6; k++) { pl[i].powers[k] = 0; pl[i].cards[k] = 0; }
    mo[pl[i].mo].flags &= ~MF_SHADOW;
    pl[i].extralight = 0; pl[i].fixedcolormap = 0; pl[i].damagecount = 0; pl[i].bonuscount = 0;
  }
  g.automapactive = 0;
  let m = g.gamemap; let com = g.gamemode == GM_COMMERCIAL;
  if (!com) {
    if (m == 8) { g.gameaction = GA_VICTORY; return; }
    if (m == 9) { for (var i = 0; i < 4; i++) { pl[i].didsecret = 1; } }
  }
  let c = g.consoleplayer;
  g.wm_didsecret = pl[c].didsecret;
  g.wm_epsd = g.gameepisode - 1; g.wm_last = m - 1;
  if (com) {
    if (g.secretexit != 0) { if (m == 15) { g.wm_next = 30; } else if (m == 31) { g.wm_next = 31; } }
    else if (m == 31 || m == 32) { g.wm_next = 15; } else { g.wm_next = m; }
  } else if (g.secretexit != 0) { g.wm_next = 8; }
  else if (m == 9) {
    g.wm_next = select(select(select(2, 6, g.gameepisode == 3), 5, g.gameepisode == 2), 3, g.gameepisode == 1);
  } else { g.wm_next = m; }
  g.wm_partime = T.pars[select(g.gameepisode * 10 + m, 50 + m, com)];
  g.wm_leveltime = g.leveltime;
  g.gamestate = GS_INTERMISSION; g.viewactive = 0;
  // WI_Start
  g.wi_accel = 0; g.wi_bcnt = 0; g.wi_state = 0; g.wi_sp = 1; g.wi_pause = 35; g.wi_pointer = 0;
  if (g.gamemode != GM_RETAIL && g.wm_epsd > 2) { g.wm_epsd -= 3; }
  for (var i = 0; i < 5; i++) { g.wi_c[i] = -1; }
  g.wi_t[0] = pl[c].killcount * 100 / max(g.totalkills, 1);
  g.wi_t[1] = pl[c].itemcount * 100 / max(g.totalitems, 1);
  g.wi_t[2] = pl[c].secretcount * 100 / max(g.totalsecret, 1);
  g.wi_t[3] = g.leveltime / 35;
  g.wi_t[4] = g.wm_partime;
  WI_initAnimatedBack();
  S_Control(0, -3);
}

fn WI_Ticker() {
  g.wi_bcnt++;
  let com = g.gamemode == GM_COMMERCIAL;
  if (g.wi_bcnt == 1) { g.music = select(mus_inter, mus_dm2int, com); }
  for (var i = 0; i < 4; i++) {
    if (g.playeringame[i] == 0) { continue; }
    if ((pl[i].buttons & 1) != 0) { if (pl[i].attackdown == 0) { g.wi_accel = 1; } pl[i].attackdown = 1; } else { pl[i].attackdown = 0; }
    if ((pl[i].buttons & 2) != 0) { if (pl[i].usedown == 0) { g.wi_accel = 1; } pl[i].usedown = 1; } else { pl[i].usedown = 0; }
  }
  WI_updateAnimatedBack();
  var snd = 0; var nostate = false;
  if (g.wi_state == 0) {
    let beat = (g.wi_bcnt & 3) == 0;
    if (g.wi_accel != 0 && g.wi_sp != 10) {
      g.wi_accel = 0;
      for (var i = 0; i < 5; i++) { g.wi_c[i] = g.wi_t[i]; }
      S_StartSound(0, sfx_barexp);
      g.wi_sp = 10;
    }
    let st = g.wi_sp;
    if (st == 2 || st == 4 || st == 6) {
      let k = st / 2 - 1;
      g.wi_c[k] += 2;
      if (beat) { S_StartSound(0, sfx_pistol); }
      if (g.wi_c[k] >= g.wi_t[k]) { g.wi_c[k] = g.wi_t[k]; snd = sfx_barexp; g.wi_sp++; }
    } else if (st == 8) {
      if (beat) { S_StartSound(0, sfx_pistol); }
      g.wi_c[3] = min(g.wi_c[3] + 3, g.wi_t[3]);
      g.wi_c[4] += 3;
      if (g.wi_c[4] >= g.wi_t[4]) {
        g.wi_c[4] = g.wi_t[4];
        if (g.wi_c[3] >= g.wi_t[3]) { snd = sfx_barexp; g.wi_sp++; }
      }
    } else if (st == 10) {
      if (g.wi_accel != 0) {
        snd = sfx_sgcock;
        if (com) { nostate = true; }
        else { g.wi_state = 1; g.wi_accel = 0; g.wi_cnt = 140; WI_initAnimatedBack(); }
      }
    } else {
      g.wi_pause--;
      if (g.wi_pause == 0) { g.wi_sp++; g.wi_pause = 35; }
    }
  } else if (g.wi_state == 1) {
    g.wi_cnt--;
    if (g.wi_cnt == 0 || g.wi_accel != 0) { nostate = true; } else { g.wi_pointer = b2i((g.wi_cnt & 31) < 20); }
  } else {
    g.wi_pointer = 1;
    g.wi_cnt--;
    if (g.wi_cnt == 0) {                 // G_WorldDone
      g.gameaction = GA_WORLDDONE;
      if (g.secretexit != 0) { pl[g.consoleplayer].didsecret = 1; }
      let m = g.gamemap;
      if (com && (((m == 15 || m == 31) && g.secretexit != 0) || m == 6 || m == 11 || m == 20 || m == 30)) { F_StartFinale(); }
    }
  }
  if (snd != 0) { S_StartSound(0, snd); }
  if (nostate) { g.wi_state = 2; g.wi_accel = 0; g.wi_cnt = 10; }
}

// ---- finale (f_finale.c) ---------------------------------------------------------------------
fn F_StartFinale() {
  g.gameaction = GA_NOTHING; g.gamestate = GS_FINALE; g.viewactive = 0; g.automapactive = 0;
  g.fin_stage = 0; g.fin_count = 0; g.fin_laststage = 0;
  if (g.gamemode == GM_COMMERCIAL) {
    g.music = mus_read_m;
    switch g.gamemap {
      case 6: { g.fin_text = STR_C1TEXT; g.fin_flat = 0; }
      case 11: { g.fin_text = STR_C2TEXT; g.fin_flat = 1; }
      case 20: { g.fin_text = STR_C3TEXT; g.fin_flat = 2; }
      case 30: { g.fin_text = STR_C4TEXT; g.fin_flat = 3; }
      case 15: { g.fin_text = STR_C5TEXT; g.fin_flat = 4; }
      default: { g.fin_text = STR_C6TEXT; g.fin_flat = 5; }
    }
  } else {
    g.music = mus_victor;
    let e = clamp(g.gameepisode, 1, 4);
    g.fin_text = STR_E1TEXT + e - 1; g.fin_flat = 5 + e;
  }
}

fn casttype(n: i32) -> i32 {
  switch n {
    case 0: { return MT_POSSESSED; } case 1: { return MT_SHOTGUY; } case 2: { return MT_CHAINGUY; } case 3: { return MT_TROOP; }
    case 4: { return MT_SERGEANT; } case 5: { return MT_SKULL; } case 6: { return MT_HEAD; } case 7: { return MT_KNIGHT; }
    case 8: { return MT_BRUISER; } case 9: { return MT_BABY; } case 10: { return MT_PAIN; } case 11: { return MT_UNDEAD; }
    case 12: { return MT_FATSO; } case 13: { return MT_VILE; } case 14: { return MT_SPIDER; } case 15: { return MT_CYBORG; }
    default: { return MT_PLAYER; }
  }
}

fn castsound(st: i32) -> i32 {
  switch st {
    case S_PLAY_ATK1: { return sfx_dshtgn; }
    case S_POSS_ATK2: { return sfx_pistol; }
    case S_SPOS_ATK2, S_CPOS_ATK2, S_CPOS_ATK3, S_CPOS_ATK4, S_SPID_ATK2, S_SPID_ATK3: { return sfx_shotgn; }
    case S_VILE_ATK2: { return sfx_vilatk; }
    case S_SKEL_FIST2: { return sfx_skeswg; }
    case S_SKEL_FIST4: { return sfx_skepch; }
    case S_SKEL_MISS2: { return sfx_skeatk; }
    case S_FATT_ATK8, S_FATT_ATK5, S_FATT_ATK2, S_BOSS_ATK2, S_BOS2_ATK2, S_HEAD_ATK2: { return sfx_firsht; }
    case S_TROO_ATK3: { return sfx_claw; }
    case S_SARG_ATK2: { return sfx_sgtatk; }
    case S_SKULL_ATK2, S_PAIN_ATK3: { return sfx_sklatk; }
    case S_BSPI_ATK2: { return sfx_plasma; }
    case S_CYBER_ATK2, S_CYBER_ATK4, S_CYBER_ATK6: { return sfx_rlaunc; }
    default: { return 0; }
  }
}

fn F_Ticker() {
  let com = g.gamemode == GM_COMMERCIAL;
  if (com && g.fin_count > 50) {
    var b = 0;
    for (var i = 0; i < 4; i++) { b |= pl[i].buttons; }
    if (b != 0) {
      if (g.gamemap == 30) {             // F_StartCast
        g.wipeforce = 1;
        g.cast_num = 0; g.cast_state = T.info[casttype(0)].seestate; g.cast_tics = T.states[g.cast_state].tics;
        g.cast_death = 0; g.fin_stage = 2; g.cast_frames = 0; g.cast_melee = 0; g.cast_attacking = 0;
        g.music = mus_evil;
      } else { g.gameaction = GA_WORLDDONE; }
    }
  }
  g.fin_count++;
  if (g.fin_stage == 2) {                // F_CastTicker
    g.cast_tics--;
    if (g.cast_tics > 0) { return; }
    var cs = g.cast_state;
    var ty = casttype(g.cast_num);
    var stop = false; var snd = 0;
    if (T.states[cs].tics == -1 || T.states[cs].next == 0) {
      g.cast_num = (g.cast_num + 1) % 17; g.cast_death = 0;
      ty = casttype(g.cast_num);
      snd = T.info[ty].seesound; cs = T.info[ty].seestate; g.cast_frames = 0;
    } else if (cs == S_PLAY_ATK1) { stop = true; }
    else { cs = T.states[cs].next; g.cast_frames++; snd = castsound(cs); }
    if (snd != 0) { S_StartSound(0, snd); }
    if (!stop) {
      if (g.cast_frames == 12) {
        g.cast_attacking = 1;
        let me = T.info[ty].meleestate; let mi = T.info[ty].missilestate;
        cs = select(mi, me, g.cast_melee != 0);
        g.cast_melee ^= 1;
        if (cs == 0) { cs = select(mi, me, g.cast_melee != 0); }
      }
      if (g.cast_attacking != 0 && (g.cast_frames == 24 || cs == T.info[ty].seestate)) { stop = true; }
    }
    if (stop) { g.cast_attacking = 0; g.cast_frames = 0; cs = T.info[ty].seestate; }
    g.cast_state = cs;
    g.cast_tics = T.states[cs].tics;
    if (g.cast_tics == -1) { g.cast_tics = 15; }
    return;
  }
  if (com) { return; }
  if (g.fin_stage == 0 && g.fin_count > T.strs[g.fin_text * 2 + 1] * 3 + 250) {
    g.fin_count = 0; g.fin_stage = 1; g.wipeforce = 1;
    if (g.gameepisode == 3) { g.music = mus_bunny; }
  }
}

// ---- G_Ticker ------------------------------------------------------------------------------------
fn vm_game() {
  switch pc {
    case q_Ticker: { SL(1, -1); g.sndn = 0; g.hashed = 0; g.framevalid = 0; pc = q_TkReborn; }
    case q_TkReborn: {
      var i = L(1) + 1;
      loop { if (i > 3) { break; } if (g.playeringame[i] != 0 && pl[i].playerstate == PST_REBORN) { break; } i++; }
      SL(1, i);
      if (i > 3) { pc = q_TkAction; } else { call1(q_DoReborn, q_TkReborn, i); }
    }
    case q_TkAction: {
      switch g.gameaction {
        case GA_NOTHING: { pc = q_TkCmds; }
        case GA_LOADLEVEL: { call(q_LoadLevel, q_TkAction); }
        case GA_NEWGAME: {
          g.netgame = 0; g.deathmatch = 0; g.consoleplayer = 0;
          for (var i = 0; i < 4; i++) { g.playeringame[i] = b2i(i == 0); }
          g.respawnparm = g.opt_respawn; g.fastparm = g.opt_fast; g.nomonsters = g.opt_nomonsters;
          G_InitNew(g.startskill, g.startepisode, g.startmap);
          call(q_LoadLevel, q_TkAction);
        }
        case GA_PLAYDEMO: {
          g.gameaction = GA_NOTHING;
          let p = g.demo_p;
          if (wad8(p) != 109) { fatal(30, wad8(p)); pc = 0; }
          else {
            g.deathmatch = wad8(p + 4); g.respawnparm = wad8(p + 5); g.fastparm = wad8(p + 6); g.nomonsters = wad8(p + 7);
            g.consoleplayer = wad8(p + 8) & 3;
            for (var i = 0; i < 4; i++) { g.playeringame[i] = wad8(p + 9 + i); }
            if (g.playeringame[1] != 0) { g.netgame = 1; }
            g.demo_p = p + 13;
            G_InitNew(wad8(p + 1), wad8(p + 2), wad8(p + 3));
            g.usergame = 0; g.demoplayback = 1;
            call(q_LoadLevel, q_TkAction);
          }
        }
        case GA_COMPLETED: { G_DoCompleted(); }
        case GA_VICTORY: { F_StartFinale(); }
        case GA_WORLDDONE: {
          g.gamestate = GS_LEVEL; g.gamemap = g.wm_next + 1; g.viewactive = 1;
          call(q_LoadLevel, q_TkAction);
        }
        default: { g.gameaction = GA_NOTHING; }
      }
    }
    case q_TkCmds: {
      var stop = false;
      for (var i = 0; i < 4; i++) {
        if (g.playeringame[i] == 0 || stop) { continue; }
        if (g.demoplayback != 0) { if (!G_ReadDemoTiccmd(i)) { stop = true; } }
        else { pl[i].fwd = g.in_fwd; pl[i].side = g.in_side; pl[i].turn = g.in_turn; pl[i].buttons = g.in_buttons; }
      }
      if (stop) { g.done = 1; pc = 0; }
      else {
        for (var i = 0; i < 4; i++) {
          if (g.playeringame[i] != 0 && (pl[i].buttons & 128) != 0 && (pl[i].buttons & 3) == 1) { g.paused ^= 1; }
        }
        SL(1, -1);
        if (g.gamestate == GS_LEVEL) {
          let pausemenu = g.netgame == 0 && g.menuactive != 0 && g.demoplayback == 0 && pl[g.consoleplayer].viewz != 1;
          if (g.paused != 0 || pausemenu) { pc = q_TkDone; } else { pc = q_TkPlayers; }
        } else {
          if (g.gamestate == GS_INTERMISSION) { WI_Ticker(); } else if (g.gamestate == GS_FINALE) { F_Ticker(); }
          pc = q_TkDone;
        }
      }
    }
    case q_TkPlayers: {
      var i = L(1) + 1;
      loop { if (i > 3) { break; } if (g.playeringame[i] != 0) { break; } i++; }
      SL(1, i);
      if (i > 3) { call(q_RunThinkers, q_TkSpecials); } else { call1(q_PlayerThink, q_TkPlayers, i); }
    }
    case q_TkSpecials: { P_UpdateSpecials(); call(q_RespawnSpecials, q_TkLevelDone); }
    case q_TkLevelDone: { g.leveltime++; pc = q_TkDone; }
    case q_TkDone: {
      g.hashed = b2i(g.gamestate == GS_LEVEL);
      g.framevalid = b2i(g.gamestate != GS_LEVEL || g.leveltime > 1);
      pc = 0;
    }

    // ---------------------------------------------------------------- G_DoLoadLevel + P_SetupLevel; locals 1 index, 2 count, 3 lump offset
    case q_LoadLevel: {
      if (g.gamemode == GM_COMMERCIAL) { }   // sky is chosen in G_InitNew only (chapter 13 #11)
      g.levelstarttic = g.gametic; g.gamestate = GS_LEVEL; g.levelnum++;
      for (var i = 0; i < 4; i++) {
        if (g.playeringame[i] != 0 && pl[i].playerstate == PST_DEAD) { pl[i].playerstate = PST_REBORN; }
        for (var k = 0; k < 4; k++) { pl[i].frags[k] = 0; }
        pl[i].killcount = 0; pl[i].itemcount = 0; pl[i].secretcount = 0;
      }
      g.totalkills = 0; g.totalitems = 0; g.totalsecret = 0;
      pl[g.consoleplayer].viewz = 1;
      S_Control(0, -2);
      let lump = P_LoadMap();
      SL(1, 0); SL(2, T.lumps[lump + 1].len / 10); SL(3, T.lumps[lump + 1].ofs);
      pc = q_LL_Things;
    }
    case q_LL_Things: {
      let i = L(1); let o = L(3) + i * 10;
      var go = i < L(2);
      if (go) {
        let t = wads16(o + 6);
        if (g.gamemode != GM_COMMERCIAL && (t == 68 || t == 64 || t == 88 || t == 89 || t == 69 || t == 67 || t == 71 || t == 65 || t == 66 || t == 84)) { go = false; }
        else {
          SL(1, i + 1);
          call5(q_SpawnMapThing, q_LL_Things, wads16(o), wads16(o + 2), wads16(o + 4), t, wads16(o + 8));
        }
      }
      if (!go) { SL(1, -1); pc = q_LL_DM; }
    }
    case q_LL_DM: {
      var i = L(1) + 1;
      loop { if (i > 3) { break; } if (g.deathmatch != 0 && g.playeringame[i] != 0) { break; } i++; }
      SL(1, i);
      if (i <= 3) { pl[i].mo = 0; call1(q_DMSpawn, q_LL_DM, i); }
      else {
        g.iquehead = 0; g.iquetail = 0;
        P_SpawnSpecials();
        g.gameaction = GA_NOTHING; g.paused = 0;
        ret(0);
      }
    }
    default: {}
  }
}

@compute @workgroup_size(1)
fn sim_main() {
  if (g.done != 0 || g.err != 0) { return; }
  bp = FR; pc = q_Ticker;
  g.stk[FR] = 0;
  var steps = 0;
  loop {
    if (pc == 0) { break; }
    steps++;
    if (steps > 4000000) { fatal(1, pc); break; }
//@DISPATCH
    if (g.err != 0) { break; }
  }
  g.stepcount = steps;
  if (g.done != 0) { g.hashed = 0; g.framevalid = 0; }
}
