// sec_c.wgsl — section C: level setup (chapter 03), game flow and tics (chapter 01), recordings (chapter 12),
// version choice (chapter 16). Startup data (patch, textures) is in c_init.wgsl.

// ---------------------------------------------------------------- runtime areas of D (after the generated tables)
const DR_TEX: i32 = T_SIZE;                 // 3 words per texture: name0, name1, height (whole units)
const DR_TXT: i32 = T_SIZE + 12288;         // replacement texts of the patch, one char per word (65536)
const DR_CHEATS: i32 = T_SIZE + 77824;      // 17 cheats x 16 words: length, chars
const DR_BGFLAT: i32 = T_SIZE + 78336;      // 11 x 2 words: finale background names from the patch (0 = default)
const DR_REC: i32 = T_SIZE + 131072;        // recording buffer, 4 bytes per word
const MAXTEXTURES: i32 = 4096;

const ga_startup: i32 = 20;                 // internal: the game that starts before the first tic

// packed message words (see c_init.wgsl for err_msg / out_msg)
const MSG_TIMED: i32 = 0;      // "timed " (6)
const MSG_GAMETICS: i32 = 2;   // " gametics in " (13)
const MSG_REALTICS: i32 = 6;   // " realtics" (9)
const MSG_DEMOVER: i32 = 9;    // "Demo is from a different game version!" (38)
const MSG_READ: i32 = 19;      // "read " (5)
const MSG_EXPECTED: i32 = 21;  // ", expected " (11)
const MSG_UNKIWAD: i32 = 24;   // (29)
const MSG_NOMAP: i32 = 32;     // "map lump not found: " (20)
const MSG_UNKTYPE: i32 = 37;   // (30)
const MSG_NOSTART: i32 = 45;   // (27)
const MSG_FATAL: i32 = 52;     // "Fatal error " (12)
const MSG_TEX: i32 = 55;       // (21)
const MSG_FLAT: i32 = 61;      // (18)
const MSG_NF: i32 = 66;        // " not found" (10)
const MSG_DM: i32 = 69;        // (33)
const MSG_TURBO: i32 = 78;     // " is turbo!" (10)
const MSGW = array<u32, 81>(
  0x656d6974u, 0x00002064u,
  0x6d616720u, 0x63697465u, 0x6e692073u, 0x00000020u,
  0x61657220u, 0x6369746cu, 0x00000073u,
  0x6f6d6544u, 0x20736920u, 0x6d6f7266u, 0x64206120u, 0x65666669u, 0x746e6572u, 0x6d616720u, 0x65762065u, 0x6f697372u, 0x0000216eu,
  0x64616572u, 0x00000020u,
  0x7865202cu, 0x74636570u, 0x00206465u,
  0x6e6b6e55u, 0x206e776fu, 0x6920726fu, 0x6c61766eu, 0x49206469u, 0x20444157u, 0x656c6966u, 0x0000002eu,
  0x2070616du, 0x706d756cu, 0x746f6e20u, 0x756f6620u, 0x203a646eu,
  0x70535f50u, 0x4d6e7761u, 0x68547061u, 0x3a676e69u, 0x6b6e5520u, 0x6e776f6eu, 0x70797420u, 0x00002065u,
  0x70206f4eu, 0x6579616cu, 0x74732072u, 0x20747261u, 0x20726f66u, 0x79616c70u, 0x00207265u,
  0x61746146u, 0x7265206cu, 0x20726f72u,
  0x65545f52u, 0x72757478u, 0x6d754e65u, 0x4e726f46u, 0x3a656d61u, 0x00000020u,
  0x6c465f52u, 0x754e7461u, 0x726f466du, 0x656d614eu, 0x0000203au,
  0x746f6e20u, 0x756f6620u, 0x0000646eu,
  0x796c6e4fu, 0x6f203420u, 0x65662072u, 0x20726577u, 0x74616564u, 0x74616d68u, 0x73206863u, 0x74726174u, 0x00000073u,
  0x20736920u, 0x62727574u, 0x0000216fu);
fn msg_char(w0: i32, i: i32) -> i32 { let w = MSGW[w0 + (i >> 2u)]; return i32((w >> (u32(i & 3) * 8u)) & 255u); }
fn err_msg(w0: i32, n: i32) { for (var i = 0; i < n; i++) { err_char(msg_char(w0, i)); } }
fn out_msg(w0: i32, n: i32) { for (var i = 0; i < n; i++) { out_char(msg_char(w0, i)); } }
fn err_name(n0: u32, n1: u32) {
  for (var i = 0u; i < 8u; i++) {
    var c = (n0 >> (i * 8u)) & 255u; if (i >= 4u) { c = (n1 >> ((i - 4u) * 8u)) & 255u; }
    if (c == 0u) { break; }
    err_char(i32(c));
  }
}
fn fatal_text() { G.fatal = 1; }

fn arg(i: i32) -> i32 { return io.args[i]; }
// debugging: stop at a numbered place (DOOMWGPU_STAGE)
fn stop_at(n: i32) -> bool { if (io.args[40] == n) { fatal_error_code(7000 + n); return true; } return false; }
const A_SKILL: i32 = 0; const A_SKILL_GIVEN: i32 = 1; const A_EPISODE: i32 = 2; const A_EPISODE_GIVEN: i32 = 3;
const A_WARP_E: i32 = 4; const A_WARP_M: i32 = 5; const A_WARP_GIVEN: i32 = 6; const A_NOMONSTERS: i32 = 7;
const A_RESPAWN: i32 = 8; const A_FAST: i32 = 9; const A_DEATHMATCH: i32 = 10; const A_TIMER: i32 = 11;
const A_TURBO: i32 = 12; const A_RECORD: i32 = 13; const A_PLAYDEMO: i32 = 14; const A_DEMOLUMP: i32 = 15;
const A_LOADGAME: i32 = 16; const A_SOLONET: i32 = 17; const A_DUP: i32 = 18; const A_NODEH: i32 = 19;
const A_DEVPARM: i32 = 20; const A_NODRAW: i32 = 21; const A_MAXDEMO: i32 = 22; const A_IWADKIND: i32 = 23;
const A_GAMEVERSION: i32 = 24; const A_PACK: i32 = 25; const A_NOCHEATS: i32 = 26; const A_NETDEMO: i32 = 27;
const A_SHORTTICS: i32 = 28; const A_NUMLUMPS: i32 = 29; const A_IWADLUMPS: i32 = 30; const A_AVG: i32 = 34;
const A_WARP_MAP2: i32 = 35;

// ---------------------------------------------------------------- name lookups for the game rules
fn tex_name_eq(t: i32, n: vec2<u32>) -> bool { return u32(D[DR_TEX + t * 3]) == n.x && u32(D[DR_TEX + t * 3 + 1]) == n.y; }
fn R_CheckTextureNumForName(n0: u32, n1: u32) -> i32 {
  if ((n0 & 255u) == 45u) { return 0; }   // "-"
  let n = norm_name(n0, n1);
  for (var t = 0; t < G.numtextures; t++) { if (tex_name_eq(t, n)) { return t; } }
  return -1;
}
fn R_TextureNumForName(n0: u32, n1: u32) -> i32 {
  let t = R_CheckTextureNumForName(n0, n1);
  if (t == -1) { err_msg(MSG_TEX, 21); err_name(n0, n1); err_msg(MSG_NF, 10); fatal_text(); return 0; }
  return t;
}
fn R_FlatNumForName(n0: u32, n1: u32) -> i32 {
  let l = W_CheckNumForName(n0, n1);
  if (l == -1) { err_msg(MSG_FLAT, 18); err_name(n0, n1); err_msg(MSG_NF, 10); fatal_text(); return 0; }
  return l - G.firstflat;
}
fn texture_height(t: i32) -> i32 { return D[DR_TEX + t * 3 + 2] << 16u; }

// ---------------------------------------------------------------- the display random sequence, after the waiting sounds
fn M_Random() -> i32 { S_FlushQueue(); return M_Random_raw(); }

// ---------------------------------------------------------------- level setup (chapter 03 §2, §3)
fn map_lump_name(ep: i32, map: i32) -> vec2<u32> {
  if (G.gamemode == GM_COMMERCIAL) {
    return vec2<u32>(nm4(77u, 65u, 80u, u32(48 + map / 10)), nm4(u32(48 + map % 10), 0u, 0u, 0u));
  }
  return vec2<u32>(nm4(69u, u32(48 + ep), 77u, u32(48 + map)), 0u);
}
fn lump_name_word(l: i32, i: u32) -> u32 { return wad_u32(lump_pos(l) + i); }

fn P_SetupLevel() {
  G.totalkills = 0; G.totalitems = 0; G.totalsecret = 0;
  G.wm_maxfrags = 0; G.wm_partime = 180;
  for (var i = 0; i < 4; i++) { G.players[i].killcount = 0; G.players[i].itemcount = 0; G.players[i].secretcount = 0; }
  G.players[G.consoleplayer].viewz = 1;
  S_Start();
  P_InitThinkers();
  G.nummobj = 0;
  let nm = map_lump_name(G.gameepisode, G.gamemap);
  let ml = W_CheckNumForName(nm.x, nm.y);
  if (ml == -1) { err_msg(MSG_NOMAP, 20); err_name(nm.x, nm.y); fatal_text(); return; }
  G.leveltime = 0;
  // points
  let vl = ml + 4; let vp = lump_pos(vl);
  G.numvertexes = lump_len(vl) / 4;
  for (var i = 0; i < G.numvertexes; i++) {
    vertexes[i].x = wad_s16(vp + u32(i * 4)) << 16u; vertexes[i].y = wad_s16(vp + u32(i * 4 + 2)) << 16u;
  }
  // sectors
  let sl = ml + 8; let sp0 = lump_pos(sl);
  G.numsectors = lump_len(sl) / 26;
  for (var i = 0; i < G.numsectors; i++) {
    let o = sp0 + u32(i * 26);
    var s: Sector;
    s.floorheight = wad_s16(o) << 16u; s.ceilingheight = wad_s16(o + 2u) << 16u;
    s.floorpic = R_FlatNumForName(wad_u32(o + 4u), wad_u32(o + 8u));
    s.ceilingpic = R_FlatNumForName(wad_u32(o + 12u), wad_u32(o + 16u));
    s.lightlevel = wad_s16(o + 20u); s.special = wad_s16(o + 22u); s.tag = wad_s16(o + 24u);
    s.thinglist = -1; s.soundtarget = -1; s.specialdata = 0;
    sectors[i] = s;
  }
  // the made-up sector behind two-sided lines without a back side
  var ms: Sector;
  ms.floorheight = 1675863; ms.ceilingheight = 7341812; ms.thinglist = -1; ms.soundtarget = -1;
  sectors[G.numsectors] = ms;
  if (stop_at(7)) { return; }
  // sides
  let dl = ml + 3; let dp = lump_pos(dl);
  G.numsides = lump_len(dl) / 30;
  for (var i = 0; i < G.numsides; i++) {
    let o = dp + u32(i * 30);
    var d: Side;
    d.textureoffset = wad_s16(o) << 16u; d.rowoffset = wad_s16(o + 2u) << 16u;
    d.toptexture = R_TextureNumForName(wad_u32(o + 4u), wad_u32(o + 8u));
    d.bottomtexture = R_TextureNumForName(wad_u32(o + 12u), wad_u32(o + 16u));
    d.midtexture = R_TextureNumForName(wad_u32(o + 20u), wad_u32(o + 24u));
    d.sector = wad_s16(o + 28u);
    sides[i] = d;
  }
  if (stop_at(8)) { return; }
  // lines
  let ll = ml + 2; let lp = lump_pos(ll);
  G.numlines = lump_len(ll) / 14;
  for (var i = 0; i < G.numlines; i++) {
    let o = lp + u32(i * 14);
    var l: Line;
    l.v1 = wad_s16(o); l.v2 = wad_s16(o + 2u);
    l.flags = wad_s16(o + 4u); l.special = wad_s16(o + 6u); l.tag = wad_s16(o + 8u);
    l.side0 = wad_s16(o + 10u); l.side1 = wad_s16(o + 12u);
    let x1 = vertexes[l.v1].x; let y1 = vertexes[l.v1].y; let x2 = vertexes[l.v2].x; let y2 = vertexes[l.v2].y;
    l.dx = x2 - x1; l.dy = y2 - y1;
    if (l.dx == 0) { l.slopetype = ST_VERTICAL; }
    else if (l.dy == 0) { l.slopetype = ST_HORIZONTAL; }
    else if (FixedDiv(l.dy, l.dx) > 0) { l.slopetype = ST_POSITIVE; }
    else { l.slopetype = ST_NEGATIVE; }
    if (x1 < x2) { l.bbox[BOXLEFT] = x1; l.bbox[BOXRIGHT] = x2; } else { l.bbox[BOXLEFT] = x2; l.bbox[BOXRIGHT] = x1; }
    if (y1 < y2) { l.bbox[BOXBOTTOM] = y1; l.bbox[BOXTOP] = y2; } else { l.bbox[BOXBOTTOM] = y2; l.bbox[BOXTOP] = y1; }
    if (l.side0 != -1) { l.frontsector = sides[l.side0].sector; } else { l.frontsector = -1; fatal_error_code(3001); }
    if (l.side1 != -1) { l.backsector = sides[l.side1].sector; } else { l.backsector = -1; }
    lines[i] = l;
  }
  if (stop_at(9)) { return; }
  // subsectors
  let ssl = ml + 6; let ssp = lump_pos(ssl);
  G.numsubsectors = lump_len(ssl) / 4;
  for (var i = 0; i < G.numsubsectors; i++) {
    subsectors[i].numlines = i32(wad_u16(ssp + u32(i * 4))); subsectors[i].firstline = i32(wad_u16(ssp + u32(i * 4 + 2)));
  }
  // splits
  let nl = ml + 7; let np = lump_pos(nl);
  G.numnodes = lump_len(nl) / 28;
  for (var i = 0; i < G.numnodes; i++) {
    let o = np + u32(i * 28);
    nodes[i].x = wad_s16(o) << 16u; nodes[i].y = wad_s16(o + 2u) << 16u;
    nodes[i].dx = wad_s16(o + 4u) << 16u; nodes[i].dy = wad_s16(o + 6u) << 16u;
    for (var j = 0; j < 8; j++) { nodes[i].bbox[j] = wad_s16(o + 8u + u32(j * 2)) << 16u; }
    nodes[i].children[0] = i32(wad_u16(o + 24u)); nodes[i].children[1] = i32(wad_u16(o + 26u));
  }
  if (stop_at(10)) { return; }
  // wall pieces
  let gl = ml + 5; let gp = lump_pos(gl);
  G.numsegs = lump_len(gl) / 12;
  for (var i = 0; i < G.numsegs; i++) {
    let o = gp + u32(i * 12);
    var g: Seg;
    g.v1 = wad_s16(o); g.v2 = wad_s16(o + 2u);
    g.angle = wad_u16(o + 4u) << 16u;
    g.linedef = wad_s16(o + 6u);
    let side = wad_s16(o + 8u);
    g.offset = wad_s16(o + 10u) << 16u;
    let ld = g.linedef;
    var sd = lines[ld].side0; var other = lines[ld].side1;
    if (side != 0) { sd = lines[ld].side1; other = lines[ld].side0; }
    g.sidedef = sd;
    if (sd == -1) { fatal_error_code(3002); g.frontsector = 0; } else { g.frontsector = sides[sd].sector; }
    if ((lines[ld].flags & ML_TWOSIDED) != 0) {
      if (other == -1) { g.backsector = G.numsectors; } else { g.backsector = sides[other].sector; }
    } else { g.backsector = -1; }
    segs[i] = g;
  }
  if (stop_at(11)) { return; }
  // blockmap
  let bl = ml + 10; let bp = lump_pos(bl);
  G.bmaplen = lump_len(bl) / 2;
  for (var i = 0; i < G.bmaplen && i < 262144; i++) { MA[MA_BMAP + i] = wad_s16(bp + u32(i * 2)); }
  G.bmaporgx = MA[MA_BMAP] << 16u; G.bmaporgy = MA[MA_BMAP + 1] << 16u;
  G.bmapwidth = MA[MA_BMAP + 2]; G.bmapheight = MA[MA_BMAP + 3];
  let ncell = G.bmapwidth * G.bmapheight;
  if (ncell > 131072) { fatal_error_code(3003); return; }
  for (var i = 0; i < ncell; i++) { MA[MA_BLOCKLINKS + i] = -1; }
  if (stop_at(12)) { return; }
  // reject, packed 4 bytes per word
  let rl = ml + 9; let rp = lump_pos(rl);
  G.rejectlen = min(lump_len(rl), 1000000);
  let rw = (G.rejectlen + 3) / 4;
  for (var i = 0; i < rw; i++) {
    var w = 0u;
    for (var k = 0; k < 4; k++) { let b = i * 4 + k; if (b < G.rejectlen) { w = w | (wad_byte(rp + u32(b)) << (u32(k) * 8u)); } }
    MA[MA_REJECT + i] = bitcast<i32>(w);
  }
  if (stop_at(13)) { return; }
  // group lines: subsector sectors, sector line lists, centers, block ranges
  for (var i = 0; i < G.numsubsectors; i++) { subsectors[i].sector = sides[segs[subsectors[i].firstline].sidedef].sector; }
  for (var s = 0; s < G.numsectors; s++) { sectors[s].linecount = 0; }
  for (var i = 0; i < G.numlines; i++) {
    let f = lines[i].frontsector; let b = lines[i].backsector;
    sectors[f].linecount = sectors[f].linecount + 1;
    if (b != -1 && b != f) { sectors[b].linecount = sectors[b].linecount + 1; }
  }
  var total = 0;
  for (var s = 0; s < G.numsectors; s++) { sectors[s].lines = total; sectors[s].sndtraversed_tmp = 0; total = total + sectors[s].linecount; }
  if (total > 65536) { fatal_error_code(3004); return; }
  G.linebuf_total = total;
  for (var i = 0; i < G.numlines; i++) {
    let f = lines[i].frontsector; let b = lines[i].backsector;
    MA[MA_LINEBUF + sectors[f].lines + sectors[f].sndtraversed_tmp] = i; sectors[f].sndtraversed_tmp = sectors[f].sndtraversed_tmp + 1;
    if (b != -1 && b != f) { MA[MA_LINEBUF + sectors[b].lines + sectors[b].sndtraversed_tmp] = i; sectors[b].sndtraversed_tmp = sectors[b].sndtraversed_tmp + 1; }
  }
  for (var s = 0; s < G.numsectors; s++) {
    var top = MININT; var right = MININT; var bottom = MAXINT; var left = MAXINT;
    for (var k = 0; k < sectors[s].linecount; k++) {
      let l = MA[MA_LINEBUF + sectors[s].lines + k];
      for (var e = 0; e < 2; e++) {
        var v = lines[l].v1; if (e == 1) { v = lines[l].v2; }
        let x = vertexes[v].x; let y = vertexes[v].y;
        if (x < left) { left = x; } else if (x > right) { right = x; }
        if (y < bottom) { bottom = y; } else if (y > top) { top = y; }
      }
    }
    sectors[s].sndtraversed_tmp = 0;
    sectors[s].soundorg_x = (right + left) / 2;
    sectors[s].soundorg_y = (top + bottom) / 2;
    var b = (top - G.bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
    if (b >= G.bmapheight) { b = G.bmapheight - 1; }
    sectors[s].blockbox[BOXTOP] = b;
    b = (bottom - G.bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
    if (b < 0) { b = 0; }
    sectors[s].blockbox[BOXBOTTOM] = b;
    b = (right - G.bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
    if (b >= G.bmapwidth) { b = G.bmapwidth - 1; }
    sectors[s].blockbox[BOXRIGHT] = b;
    b = (left - G.bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
    if (b < 0) { b = 0; }
    sectors[s].blockbox[BOXLEFT] = b;
  }
  // the 16 bytes after a short sight table (rule 22)
  let pad = array<i32, 4>(4 * total + 24, 0, 50, 0x1D4A11);
  for (var k = 0; k < 16; k++) {
    let byte = G.rejectlen + k;
    let v = (pad[k >> 2u] >> (u32(k & 3) * 8u)) & 255;
    let wi = MA_REJECT + (byte >> 2u); let sh = u32(byte & 3) * 8u;
    MA[wi] = (MA[wi] & ~(255 << sh)) | (v << sh);
  }
  if (stop_at(14)) { return; }
  G.bodyqueslot = 0;
  G.deathmatch_n = 0;
  P_LoadThings(ml + 1);
  if (G.deathmatch != 0) {
    for (var i = 0; i < 4; i++) {
      if (G.playeringame[i] != 0) { G.players[i].mo = -1; G.dm_pending = G.dm_pending | (1 << u32(i)); }
    }
  }
}

fn P_LoadThings(tl: i32) {
  let tp = lump_pos(tl);
  let n = lump_len(tl) / 10;
  for (var i = 0; i < n; i++) {
    let o = tp + u32(i * 10);
    let ty = wad_s16(o + 6u);
    if (G.gamemode != GM_COMMERCIAL) {
      if (ty == 68 || ty == 64 || ty == 88 || ty == 89 || ty == 69 || ty == 67 || ty == 71 || ty == 65 || ty == 66 || ty == 84) { break; }
    }
    P_SpawnMapThing(wad_s16(o), wad_s16(o + 2u), wad_s16(o + 4u), ty, wad_s16(o + 8u));
    if (G.fatal != 0) { return; }
  }
  if (G.deathmatch == 0) {
    for (var p = 0; p < 4; p++) {
      if (G.playeringame[p] != 0 && G.players[p].mo == -1) { err_msg(MSG_NOSTART, 27); err_num(p + 1); fatal_text(); return; }
    }
  }
}

fn P_SpawnMapThing(x: i32, y: i32, angle: i32, ty: i32, options: i32) {
  if (ty == 11) {
    if (G.deathmatch_n < 10) {
      let k = G.deathmatch_n * 5;
      G.deathmatchstarts[k] = x; G.deathmatchstarts[k + 1] = y; G.deathmatchstarts[k + 2] = angle;
      G.deathmatchstarts[k + 3] = ty; G.deathmatchstarts[k + 4] = options;
      G.deathmatch_n = G.deathmatch_n + 1;
    }
    return;
  }
  if (ty <= 0) { return; }
  if (ty <= 4) {
    let p = ty - 1;
    G.playerstarts[p * 5] = x; G.playerstarts[p * 5 + 1] = y; G.playerstarts[p * 5 + 2] = angle;
    G.playerstarts[p * 5 + 3] = ty; G.playerstarts[p * 5 + 4] = options;
    G.playerstart_valid[p] = 1;
    if (G.deathmatch == 0) { P_SpawnPlayer(p, x, y, angle); }
    return;
  }
  if (G.netgame == 0 && (options & 16) != 0) { return; }
  var bit = 0;
  if (G.gameskill == -1) { bit = 1 << 30u; }
  else if (G.gameskill == 0) { bit = 1; }
  else if (G.gameskill == 4) { bit = 4; }
  else { bit = 1 << u32(G.gameskill - 1); }
  if ((options & bit) == 0) { return; }
  var t = -1;
  for (var k = 0; k < NUMMOBJTYPES; k++) { if (info(k, MI_DOOMEDNUM) == ty) { t = k; break; } }
  if (t == -1) { err_msg(MSG_UNKTYPE, 30); err_num(ty); fatal_text(); return; }
  let fl = info(t, MI_FLAGS);
  if (G.deathmatch != 0 && (fl & MF_NOT_IN_DEATHMATCH) != 0) { return; }
  if (G.nomonsters != 0 && (t == MT_LOST_SOUL || (fl & MF_COUNTS_AS_KILL) != 0)) { return; }
  var z = ONFLOORZ;
  if ((fl & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  let m = P_SpawnMobj(x << 16u, y << 16u, z, t);
  mo[m].sp_x = x; mo[m].sp_y = y; mo[m].sp_angle = angle; mo[m].sp_type = ty; mo[m].sp_options = options;
  if (mo[m].tics > 0) { mo[m].tics = 1 + (P_Random() % mo[m].tics); }
  if ((fl & MF_COUNTS_AS_KILL) != 0) { G.totalkills = G.totalkills + 1; }
  if ((fl & MF_COUNTS_AS_ITEM) != 0) { G.totalitems = G.totalitems + 1; }
  mo[m].angle = ang_of_deg(angle);
  if ((options & 8) != 0) { mo[m].flags = mo[m].flags | MF_AMBUSH; }
}

// chapter 04 §7.4
fn G_PlayerReborn(p: i32) {
  var pl: Player;
  pl.frags = G.players[p].frags;
  pl.killcount = G.players[p].killcount; pl.itemcount = G.players[p].itemcount; pl.secretcount = G.players[p].secretcount;
  pl.usedown = 1; pl.attackdown = 1;
  pl.playerstate = PST_LIVE;
  pl.health = 100;
  pl.readyweapon = wp_pistol; pl.pendingweapon = wp_pistol;
  pl.weaponowned[wp_fist] = 1; pl.weaponowned[wp_pistol] = 1;
  pl.ammo[0] = 50;
  pl.maxammo[0] = 200; pl.maxammo[1] = 50; pl.maxammo[2] = 300; pl.maxammo[3] = 50;
  pl.mo = -1; pl.attacker = -1; pl.message = -1;
  G.players[p] = pl;
}

// chapter 04 §7.1
fn P_SpawnPlayer(p: i32, x: i32, y: i32, angle: i32) {
  if (G.playeringame[p] == 0) { return; }
  if (G.players[p].playerstate == PST_REBORN) { G_PlayerReborn(p); }
  let m = P_SpawnMobj(x << 16u, y << 16u, ONFLOORZ, MT_PLAYER);
  if (p > 0) { mo[m].flags = mo[m].flags | (p << 26u); }
  mo[m].angle = ang_of_deg(angle);
  mo[m].player = p;
  mo[m].health = G.players[p].health;
  G.players[p].mo = m;
  G.players[p].playerstate = PST_LIVE;
  G.players[p].refire = 0;
  G.players[p].message = -1;
  G.players[p].damagecount = 0;
  G.players[p].bonuscount = 0;
  G.players[p].extralight = 0;
  G.players[p].fixedcolormap = 0;
  G.players[p].viewheight = VIEWHEIGHT;
  P_SetupPsprites(p);
  if (G.deathmatch != 0) { for (var i = 0; i < 6; i++) { G.players[p].cards[i] = 1; } }
  if (p == G.consoleplayer) { UI_LevelStart(); }
}

// is a start free for player p (chapter 04 §7.2, §7.3)
fn G_CheckSpot(p: i32, x: i32, y: i32, angle: i32) -> bool {
  if (G.players[p].mo == -1) {
    // while loading: free unless a lower player's body stands exactly there
    for (var i = 0; i < p; i++) {
      let m = G.players[i].mo;
      if (G.playeringame[i] != 0 && m != -1 && mo[m].x == (x << 16u) && mo[m].y == (y << 16u)) { return false; }
    }
    return true;
  }
  let old = G.players[p].mo;
  var ok = cp_setup(old, x << 16u, y << 16u);
  if (!ok) { ok = cp_things() == 1; if (ok) { ok = cp_lines(); } }
  if (!ok) { return false; }
  // body queue
  if (G.bodyqueslot >= 32) { P_RemoveMobj(G.bodyque[G.bodyqueslot % 32]); }
  G.bodyque[G.bodyqueslot % 32] = old;
  G.bodyqueslot = G.bodyqueslot + 1;
  let ss = R_PointInSubsector(x << 16u, y << 16u);
  let fz = sectors[subsectors[ss].sector].floorheight;
  // fog shift by the start's direction (chapter 04 §7.2 table, including the original's mistakes from 180 degrees on)
  let shx = array<i32, 8>(1310700, 926460, -500, -927160, 500, 1311720, 500, 927160);
  let shy = array<i32, 8>(500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720);
  let ai = ((angle / 45) % 8 + 8) % 8;
  let fx = (x << 16u) + shx[ai];
  let fy = (y << 16u) + shy[ai];
  let f = P_SpawnMobj(fx, fy, fz, MT_TELEPORT_FOG);
  if (G.players[G.consoleplayer].viewz != 1) { S_StartSound(f, SFX_TELEPT); }
  return true;
}
fn start_coord(s: i32, f: i32) -> i32 {
  if (s >= 100) { return G.playerstarts[(s - 100) * 5 + f]; }
  return G.deathmatchstarts[s * 5 + f];
}
// a body at a start: deathmatch (chapter 04 §7.3) or, in a network game, the own start or another one (§7.2)
fn G_SpawnAtStart(p: i32) {
  let dm = G.deathmatch != 0;
  let n = G.deathmatch_n;
  if (dm && n < 4) { err_msg(MSG_DM, 33); fatal_text(); return; }
  var chosen = -1;
  for (var j = 0; j < 20; j++) {
    var s = 0;
    if (dm) { s = P_Random() % n; }
    else { if (j >= 5) { break; } s = 100 + select(j - 1, p, j == 0); }
    if (G_CheckSpot(p, start_coord(s, 0), start_coord(s, 1), start_coord(s, 2))) { chosen = s; break; }
  }
  if (chosen == -1) {
    if (dm && G.playerstart_valid[p] == 0) {
      if (G.players[p].mo == -1) { err_msg(MSG_NOSTART, 27); err_num(p + 1); fatal_text(); }
      return;
    }
    chosen = 100 + p;
  }
  P_SpawnPlayer(p, start_coord(chosen, 0), start_coord(chosen, 1), start_coord(chosen, 2));
}

// rebirth at the start of a tic (chapter 01 §5.1)
fn G_DoReborn(p: i32) {
  if (G.netgame == 0) { G.gameaction = ga_loadlevel; return; }
  let old = G.players[p].mo;
  if (old != -1) { mo[old].player = -1; }
  G_SpawnAtStart(p);
}

// items coming back in deathmatch mode 2 (chapter 04 §8.2)
fn P_RespawnSpecials() {
  if (G.deathmatch != 2) { return; }
  if (G.iquehead == G.iquetail) { return; }
  let t = G.iquetail;
  if (G.leveltime - G.itemrespawntime[t] < 30 * 35) { return; }
  let x = G.itemrespawnque[t * 5] << 16u; let y = G.itemrespawnque[t * 5 + 1] << 16u;
  let ss = R_PointInSubsector(x, y);
  let f = P_SpawnMobj(x, y, sectors[subsectors[ss].sector].floorheight, MT_ITEM_FOG);
  S_StartSound(f, SFX_ITMBK);
  var ty = -1;
  for (var k = 0; k < NUMMOBJTYPES; k++) { if (info(k, MI_DOOMEDNUM) == G.itemrespawnque[t * 5 + 3]) { ty = k; break; } }
  if (ty == -1) { fatal_error_code(3005); return; }
  var z = ONFLOORZ;
  if ((info(ty, MI_FLAGS) & MF_HANGS_FROM_CEILING) != 0) { z = ONCEILINGZ; }
  let m = P_SpawnMobj(x, y, z, ty);
  mo[m].sp_x = G.itemrespawnque[t * 5]; mo[m].sp_y = G.itemrespawnque[t * 5 + 1]; mo[m].sp_angle = G.itemrespawnque[t * 5 + 2];
  mo[m].sp_type = G.itemrespawnque[t * 5 + 3]; mo[m].sp_options = G.itemrespawnque[t * 5 + 4];
  mo[m].angle = ang_of_deg(mo[m].sp_angle);
  G.iquetail = (G.iquetail + 1) & 127;
}

// ---------------------------------------------------------------- starting games and levels (chapter 01 §4)
fn G_InitNew(skill_in: i32, ep_in: i32, map_in: i32) {
  if (G.paused != 0) { G.paused = 0; S_ResumeSound(); }
  var skill = skill_in; var ep = ep_in; var map = map_in;
  if (skill > 4) { skill = 4; }
  if (G.gameversion >= EXE_ULTIMATE) { if (ep == 0) { ep = 4; } }
  else { if (ep < 1) { ep = 1; } if (ep > 3) { ep = 3; } }
  if (G.gamemode == GM_SHAREWARE && ep > 1) { ep = 1; }
  if (map < 1) { map = 1; }
  if (G.gamemode != GM_COMMERCIAL && map > 9) { map = 9; }
  G.rndindex = 0; G.prndindex = 0;
  G.respawnmonsters = select(0, 1, skill == 4 || G.respawnparm != 0);
  if (G.fastparm != 0 || (skill == 4 && G.gameskill != 4)) {
    for (var s = 477; s <= 489; s++) { D[T_STATES + s * 8 + 2] = D[T_STATES + s * 8 + 2] >> 1u; }
    D[T_INFO + MT_BARON_SHOT * 24 + MI_SPEED] = 20 * FRACUNIT;
    D[T_INFO + MT_CACODEMON_SHOT * 24 + MI_SPEED] = 20 * FRACUNIT;
    D[T_INFO + MT_IMP_SHOT * 24 + MI_SPEED] = 20 * FRACUNIT;
  } else if (skill != 4 && G.gameskill == 4) {
    for (var s = 477; s <= 489; s++) { D[T_STATES + s * 8 + 2] = D[T_STATES + s * 8 + 2] << 1u; }
    D[T_INFO + MT_BARON_SHOT * 24 + MI_SPEED] = 15 * FRACUNIT;
    D[T_INFO + MT_CACODEMON_SHOT * 24 + MI_SPEED] = 10 * FRACUNIT;
    D[T_INFO + MT_IMP_SHOT * 24 + MI_SPEED] = 10 * FRACUNIT;
  }
  for (var i = 0; i < 4; i++) { G.players[i].playerstate = PST_REBORN; }
  G.usergame = 1; G.paused = 0; G.demoplayback = 0; G.viewactive = 1;
  if (G.automapactive != 0) { AM_Stop(); }
  G.automapactive = 0;
  G.gameepisode = ep; G.gamemap = map; G.gameskill = skill;
  // sky (rule 11)
  var sky = 1;
  if (G.gamemode == GM_COMMERCIAL) { if (map < 12) { sky = 1; } else if (map < 21) { sky = 2; } else { sky = 3; } }
  else if (ep >= 1 && ep <= 4) { sky = ep; }
  G.skytexture = R_TextureNumForName(nm4(83u, 75u, 89u, u32(48 + sky)), 0u);
}

fn G_DoLoadLevel() {
  G.levelstarttic = G.gametic;
  G.gamestate = GS_LEVEL;
  G.wipegamestate = -1;
  for (var i = 0; i < 4; i++) {
    if (G.playeringame[i] != 0 && G.players[i].playerstate == PST_DEAD) { G.players[i].playerstate = PST_REBORN; }
    for (var j = 0; j < 4; j++) { G.players[i].frags[j] = 0; }
    G.players[i].turbo_mark = 0;
  }
  if (stop_at(5)) { return; }
  P_SetupLevel();
  if (stop_at(16)) { return; }
  G.displayplayer = G.consoleplayer;
  G.gameaction = ga_nothing;
  for (var k = 0; k < 256; k++) { G.gamekeydown[k] = 0; }
  G.joyxmove = 0; G.joyymove = 0; G.mousex = 0; G.mousey = 0;
  G.sendpause = 0; G.sendsave = 0; G.paused = 0;
  G.mousebuttons = 0; G.joybuttons = 0;
}

fn G_DoNewGame() {
  G.demoplayback = 0; G.netdemo = 0; G.netgame = 0; G.deathmatch = 0;
  G.playeringame[1] = 0; G.playeringame[2] = 0; G.playeringame[3] = 0;
  G.respawnparm = 0; G.fastparm = 0; G.nomonsters = 0;
  G.consoleplayer = 0;
  G_InitNew(G.d_skill, G.d_episode, G.d_map);
}
fn G_DeferedInitNew(skill: i32, ep: i32, map: i32) {
  G.d_skill = skill; G.d_episode = ep; G.d_map = map; G.gameaction = ga_newgame;
}

// ---------------------------------------------------------------- finishing levels (chapter 01 §6)
fn G_ExitLevel() { G.secretexit = 0; G.gameaction = ga_completed; }
fn G_SecretExitLevel() {
  if (G.gamemode == GM_COMMERCIAL && W_CheckNumForName(nm4(77u, 65u, 80u, 51u), nm4(49u, 0u, 0u, 0u)) < 0) { G.secretexit = 0; }
  else { G.secretexit = 1; }
  G.gameaction = ga_completed;
}
fn par_time(ep: i32, map: i32) -> i32 {
  let cpars = array<i32, 32>(30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
                             240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30);
  let pars = array<i32, 30>(30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170,
                            90, 45, 90, 150, 90, 90, 165, 30, 135, 0, 0, 0);
  if (G.gamemode == GM_COMMERCIAL) {
    if (map >= 1 && map <= 32) { return 35 * cpars[map - 1]; }
    if (map == 33) { return -168538955; }
    return 0;
  }
  if (ep >= 1 && ep <= 3 && map >= 1 && map <= 9) { return 35 * pars[(ep - 1) * 9 + map - 1]; }
  if (ep == 4 && map >= 1 && map <= 9) { return 35 * cpars[map]; }
  return 0;
}
fn G_DoCompleted() {
  G.gameaction = ga_nothing;
  for (var i = 0; i < 4; i++) {
    if (G.playeringame[i] != 0) {
      for (var k = 0; k < 6; k++) { G.players[i].powers[k] = 0; G.players[i].cards[k] = 0; }
      let m = G.players[i].mo;
      if (m != -1) { mo[m].flags = mo[m].flags & ~MF_SHADOWED; }
      G.players[i].extralight = 0; G.players[i].fixedcolormap = 0; G.players[i].damagecount = 0; G.players[i].bonuscount = 0;
    }
  }
  if (G.automapactive != 0) { AM_Stop(); }
  if (G.gamemode != GM_COMMERCIAL) {
    if (G.gamemap == 8 || (G.gameversion == EXE_CHEX && G.gamemap == 5)) { G.gameaction = ga_victory; return; }
    if (G.gamemap == 9) { for (var i = 0; i < 4; i++) { G.players[i].didsecret = 1; } }
  }
  G.wm_didsecret = G.players[G.consoleplayer].didsecret;
  G.wm_epsd = G.gameepisode - 1;
  G.wm_last = G.gamemap - 1;
  if (G.gamemode == GM_COMMERCIAL) {
    if (G.secretexit != 0) {
      if (G.gamemap == 15) { G.wm_next = 30; } else if (G.gamemap == 31) { G.wm_next = 31; }
    } else {
      if (G.gamemap == 31 || G.gamemap == 32) { G.wm_next = 15; } else { G.wm_next = G.gamemap; }
    }
  } else {
    if (G.secretexit != 0) { G.wm_next = 8; }
    else if (G.gamemap == 9) {
      if (G.gameepisode == 1) { G.wm_next = 3; } else if (G.gameepisode == 2) { G.wm_next = 5; }
      else if (G.gameepisode == 3) { G.wm_next = 6; } else if (G.gameepisode == 4) { G.wm_next = 2; }
    } else { G.wm_next = G.gamemap; }
  }
  G.wm_maxkills = G.totalkills; G.wm_maxitems = G.totalitems; G.wm_maxsecret = G.totalsecret;
  G.wm_partime = par_time(G.gameepisode, G.gamemap);
  G.wm_pnum = G.consoleplayer;
  for (var i = 0; i < 4; i++) {
    G.wm_in[i] = G.playeringame[i];
    G.wm_plyr[i] = vec4<i32>(G.players[i].killcount, G.players[i].itemcount, G.players[i].secretcount, G.leveltime);
    for (var j = 0; j < 4; j++) { G.wm_frags[i * 4 + j] = G.players[i].frags[j]; }
  }
  G.gamestate = GS_INTERMISSION;
  G.viewactive = 0;
  G.automapactive = 0;
  WI_Start();
}
// called by the intermission and the finale
fn G_WorldDone() {
  G.gameaction = ga_worlddone;
  if (G.secretexit != 0) { G.players[G.consoleplayer].didsecret = 1; }
  if (G.gamemode == GM_COMMERCIAL) {
    let m = G.gamemap;
    if (((m == 15 || m == 31) && G.secretexit != 0) || m == 6 || m == 11 || m == 20 || m == 30) {
      F_StartFinale();
      G.gameaction = ga_nothing;
    }
  }
}

// ---------------------------------------------------------------- title loop (chapter 01 §7)
fn D_StartTitle() { G.gameaction = ga_nothing; G.demosequence = -1; G.advancedemo = 1; }
fn D_AdvanceDemo() { G.advancedemo = 1; }
fn D_DoAdvanceDemo() {
  G.players[G.consoleplayer].playerstate = PST_LIVE;
  G.advancedemo = 0; G.usergame = 0; G.paused = 0; G.gameaction = ga_nothing;
  if (G.gameversion == EXE_ULTIMATE || G.gameversion == EXE_FINAL) { G.demosequence = (G.demosequence + 1) % 7; }
  else { G.demosequence = (G.demosequence + 1) % 6; }
  let titlepic = vec2<u32>(nm4(84u, 73u, 84u, 76u), nm4(69u, 80u, 73u, 67u));
  let credit = vec2<u32>(nm4(67u, 82u, 69u, 68u), nm4(73u, 84u, 0u, 0u));
  let help2 = vec2<u32>(nm4(72u, 69u, 76u, 80u), nm4(50u, 0u, 0u, 0u));
  switch (G.demosequence) {
    case 0: {
      G.gamestate = GS_DEMOSCREEN;
      G.pagelump = W_CheckNumForName(titlepic.x, titlepic.y);
      if (G.gamemode == GM_COMMERCIAL) { G.pagetic = 35 * 11; S_StartMusic(MUS_DM2TTL); }
      else { G.pagetic = 170; S_StartMusic(MUS_INTRO); }
    }
    case 2: { G.pagetic = 200; G.gamestate = GS_DEMOSCREEN; G.pagelump = W_CheckNumForName(credit.x, credit.y); }
    case 4: {
      G.gamestate = GS_DEMOSCREEN;
      if (G.gamemode == GM_COMMERCIAL) { G.pagetic = 35 * 11; G.pagelump = W_CheckNumForName(titlepic.x, titlepic.y); S_StartMusic(MUS_DM2TTL); }
      else {
        G.pagetic = 200;
        if (G.gameversion >= EXE_ULTIMATE) { G.pagelump = W_CheckNumForName(credit.x, credit.y); }
        else { G.pagelump = W_CheckNumForName(help2.x, help2.y); }
      }
    }
    default: {
      // 1, 3, 5, 6: DEMO1..DEMO4
      var n = 1;
      if (G.demosequence == 3) { n = 2; } else if (G.demosequence == 5) { n = 3; } else if (G.demosequence == 6) { n = 4; }
      let nm = vec2<u32>(nm4(68u, 69u, 77u, 79u), nm4(u32(48 + n), 0u, 0u, 0u));
      let l = W_CheckNumForName(nm.x, nm.y);
      if (l == -1) { err_msg(MSG_NOMAP + 2, 0); err_name(nm.x, nm.y); err_msg(MSG_NF, 10); fatal_text(); return; }
      G.defdemo = l;
      G.gameaction = ga_playdemo;
    }
  }
}
fn D_PageTicker() { G.pagetic = G.pagetic - 1; if (G.pagetic < 0) { D_AdvanceDemo(); } }

// ---------------------------------------------------------------- recordings (chapter 12)
fn demo_version_number() -> i32 {
  switch (G.gameversion) {
    case EXE_1_666: { return 106; }
    case EXE_1_7: { return 107; }
    case EXE_1_8: { return 108; }
    default: { return 109; }
  }
}
// returns true if a new game must be loaded
fn G_DoPlayDemo() -> bool {
  G.gameaction = ga_nothing;
  let l = G.defdemo;
  var p = lump_pos(l);
  G.demo_end = i32(p) + lump_len(l);
  let first = i32(wad_byte(p));
  var skill = 0; var ep = 0; var map = 0;
  if (G.gameversion == EXE_1_2 && first <= 4) {
    skill = first; ep = i32(wad_byte(p + 1u)); map = i32(wad_byte(p + 2u));
    G.deathmatch = 0; G.respawnparm = 0; G.fastparm = 0; G.nomonsters = 0; G.consoleplayer = 0;
    p = p + 3u;
  } else {
    let want = demo_version_number();
    if (first != want || G.gameversion == EXE_1_2 && first <= 4) {
      err_msg(MSG_DEMOVER, 38); err_char(32); err_char(40); err_msg(MSG_READ, 5); err_num(first); err_msg(MSG_EXPECTED, 11); err_num(want); err_char(41);
      fatal_text(); return false;
    }
    skill = i32(wad_byte(p + 1u)); ep = i32(wad_byte(p + 2u)); map = i32(wad_byte(p + 3u));
    G.deathmatch = i32(wad_byte(p + 4u)); G.respawnparm = i32(wad_byte(p + 5u)); G.fastparm = i32(wad_byte(p + 6u));
    G.nomonsters = i32(wad_byte(p + 7u)); G.consoleplayer = i32(wad_byte(p + 8u));
    p = p + 9u;
  }
  for (var i = 0; i < 4; i++) { G.playeringame[i] = i32(wad_byte(p + u32(i))); }
  p = p + 4u;
  if (G.playeringame[1] != 0 || arg(A_SOLONET) != 0 || arg(A_NETDEMO) != 0) { G.netgame = 1; G.netdemo = 1; }
  G.demo_p = i32(p);
  G_InitNew(skill, ep, map);
  G.post_load = 1;
  return true;
}
fn G_CheckDemoStatus() {
  if (G.demoplayback != 0) { print_state_hash(); }
  if (G.timingdemo != 0) {
    let realtics = (io.realtime_ms - G.starttime_ms) * 35 / 1000;
    out_msg(MSG_TIMED, 6); out_num(G.gametic); out_msg(MSG_GAMETICS, 13); out_num(realtics); out_msg(MSG_REALTICS, 9); out_char(10);
    G.quitting = 1; G.demoplayback = 0;
    return;
  }
  if (G.demoplayback != 0) {
    if (G.singledemo != 0) { G.quitting = 1; G.demoplayback = 0; return; }
    G.demoplayback = 0; G.netdemo = 0; G.netgame = 0; G.deathmatch = 0;
    G.playeringame[1] = 0; G.playeringame[2] = 0; G.playeringame[3] = 0;
    G.respawnparm = 0; G.fastparm = 0; G.nomonsters = 0; G.consoleplayer = 0;
    D_AdvanceDemo();
    return;
  }
  if (G.demorecording != 0) { G_EndRecording(); }
}
fn rec_byte(v: i32) {
  let b = G.rec_p;
  let wi = DR_REC + (b >> 2u); let sh = u32(b & 3) * 8u;
  D[wi] = (D[wi] & ~(255 << sh)) | ((v & 255) << sh);
  G.rec_p = b + 1;
}
fn G_EndRecording() {
  rec_byte(0x80);
  G.demorecording = 0;
  io.freq = 1; io.freq_arg = DR_REC; io.flen = G.rec_p;
  G.quitting = 1;
}
fn G_BeginRecording() {
  G.rec_p = 0; G.turn_rest = 0;
  G.rec_end = min(arg(A_MAXDEMO), (1048576 - 131072 - 12288 - 65536) * 4);
  if (G.gameversion == EXE_1_2) {
    rec_byte(G.gameskill); rec_byte(G.gameepisode); rec_byte(G.gamemap);
  } else {
    rec_byte(demo_version_number()); rec_byte(G.gameskill); rec_byte(G.gameepisode); rec_byte(G.gamemap);
    rec_byte(G.deathmatch); rec_byte(G.respawnparm); rec_byte(G.fastparm); rec_byte(G.nomonsters); rec_byte(G.consoleplayer);
  }
  for (var i = 0; i < 4; i++) { rec_byte(G.playeringame[i]); }
}
// returns false if the recording ended here
fn G_ReadDemoTiccmd(p: i32) -> bool {
  let dp = u32(G.demo_p);
  if (G.demo_p >= G.demo_end || wad_byte(dp) == 0x80u) { G_CheckDemoStatus(); return false; }
  G.players[p].cmd_forward = (i32(wad_byte(dp)) << 24u) >> 24u;
  G.players[p].cmd_side = (i32(wad_byte(dp + 1u)) << 24u) >> 24u;
  G.players[p].cmd_angleturn = (i32(wad_byte(dp + 2u)) << 24u) >> 16u;
  G.players[p].cmd_buttons = i32(wad_byte(dp + 3u));
  G.demo_p = G.demo_p + 4;
  return true;
}
fn G_WriteDemoTiccmd(p: i32) -> bool {
  if (G.gamekeydown[113] != 0) { G_CheckDemoStatus(); return false; }   // 'q'
  if (G.rec_p > G.rec_end - 16 || G.players[p].cmd_forward == -128) { G_CheckDemoStatus(); return false; }
  rec_byte(G.players[p].cmd_forward);
  rec_byte(G.players[p].cmd_side);
  // turn: add the rest of the previous command (16 bits), round to a multiple of 256 (middle upward), keep the new rest
  let t = ((G.players[p].cmd_angleturn + G.turn_rest) << 16u) >> 16u;
  let r = (t + 128) & ~255;
  G.turn_rest = t - r;
  rec_byte((r >> 8u) & 255);
  rec_byte(G.players[p].cmd_buttons);
  // act on what a playback reads
  G.players[p].cmd_angleturn = (r << 16u) >> 16u;
  return true;
}

// ---------------------------------------------------------------- pending changes (chapter 01 §3.2)
fn G_DoPendingActions() {
  for (var guard = 0; guard < 16; guard++) {
    let ga = G.gameaction;
    if (ga == ga_nothing) { break; }
    if (G.fatal != 0) { break; }
    G.gameaction = ga_nothing;
    var load = false;
    G.post_load = 0;
    switch (ga) {
      case ga_loadlevel: { load = true; }
      case ga_newgame: { G_DoNewGame(); load = true; }
      case ga_playdemo: { load = G_DoPlayDemo(); }
      case ga_completed: { G_DoCompleted(); }
      case ga_victory: { F_StartFinale(); }
      case ga_worlddone: { G.gamemap = G.wm_next + 1; load = true; G.post_load = 3; }
      case ga_startup: { G_InitNew(G.startskill, G.startepisode, G.startmap); load = true; G.post_load = 2; }
      case ga_screenshot: { G.players[G.consoleplayer].message = TXT_SCREENSHOT; }
      default: { }
    }
    if (load && G.fatal == 0) {
      G_DoLoadLevel();
      for (var i = 0; i < 4; i++) { if ((G.dm_pending & (1 << u32(i))) != 0) { G_SpawnAtStart(i); } }
      G.dm_pending = 0;
      G.iquehead = 0; G.iquetail = 0;
      P_SpawnSpecials();
      if (G.post_load == 1) { G.usergame = 0; G.demoplayback = 1; G.starttime_ms = io.realtime_ms; }
      if (G.post_load == 2 && G.demorecording != 0) { G_BeginRecording(); }
      if (G.post_load == 3) { G.viewactive = 1; }
    }
  }
}

// ---------------------------------------------------------------- one tic (chapter 01 §3.1)
const L_TIC: i32 = 500;
const L_TIC_2: i32 = 501;
const L_PTICKER: i32 = 510;
const L_PT_PLAYERS: i32 = 511;
const L_PT_THINK: i32 = 512;
const L_PT_THINK_2: i32 = 513;

fn p_tic() {
  if (G.advancedemo != 0) { D_DoAdvanceDemo(); }
  for (var i = 0; i < 4; i++) { if (G.playeringame[i] != 0 && G.players[i].playerstate == PST_REBORN) { G_DoReborn(i); } }
  if (stop_at(3)) { mret(0); return; }
  G_DoPendingActions();
  if (G.fatal != 0) { mret(0); return; }
  if (stop_at(17)) { mret(0); return; }
  // commands
  let buf = G.gametic % 16;
  for (var i = 0; i < 4; i++) {
    if (G.playeringame[i] == 0) { continue; }
    let c = G.netcmds[buf][i];
    G.players[i].cmd_forward = c.x; G.players[i].cmd_side = c.y; G.players[i].cmd_angleturn = c.z; G.players[i].cmd_buttons = c.w;
    G.players[i].cmd_consistancy = G.netcmds2[buf][i].x; G.players[i].cmd_chatchar = G.netcmds2[buf][i].y;
    if (G.demoplayback != 0) { if (!G_ReadDemoTiccmd(i)) { if (G.quitting != 0) { mret(0); return; } continue; } }
    if (G.demorecording != 0) { if (!G_WriteDemoTiccmd(i)) { mret(0); return; } }
    if (G.players[i].cmd_forward > 50) { G.players[i].turbo_mark = 1; }
    if ((G.gametic & 31) == 0 && ((G.gametic >> 5u) & 3) == i && G.players[i].turbo_mark != 0) {
      G.players[i].turbo_mark = 0;
      // "<color>:  is turbo!" as a message with variable text
      let names = array<u32, 4>(nm4(71u, 114u, 101u, 101u), nm4(73u, 110u, 100u, 105u), nm4(66u, 114u, 111u, 119u), nm4(82u, 101u, 100u, 0u));
      let ext = array<u32, 4>(110u, 0x6f67u, 110u, 0u);   // "Green", "Indigo", "Brown", "Red"
      var n = 0;
      for (var k = 0u; k < 4u; k++) { let ch = (names[i] >> (k * 8u)) & 255u; if (ch != 0u) { G.dynmsg[n] = i32(ch); n = n + 1; } }
      for (var k = 0u; k < 2u; k++) { let ch = (ext[i] >> (k * 8u)) & 255u; if (ch != 0u) { G.dynmsg[n] = i32(ch); n = n + 1; } }
      G.dynmsg[n] = 58; n = n + 1; G.dynmsg[n] = 32; n = n + 1;
      for (var k = 0; k < 10; k++) { G.dynmsg[n] = msg_char(MSG_TURBO, k); n = n + 1; }
      G.dynmsg_len = n;
      G.players[G.consoleplayer].message = -2;
    }
  }
  // pause and save buttons
  for (var i = 0; i < 4; i++) {
    if (G.playeringame[i] == 0) { continue; }
    let b = G.players[i].cmd_buttons;
    if ((b & BT_SPECIAL) != 0) {
      let k = b & 3;
      if (k == BTS_PAUSE) { G.paused = G.paused ^ 1; if (G.paused != 0) { S_PauseSound(); } else { S_ResumeSound(); } }
      else if (k == BTS_SAVEGAME) {
        G.savegameslot = (b & BTS_SAVEMASK) >> BTS_SAVESHIFT;
        G.gameaction = ga_savegame;
      }
    }
  }
  if (G.gamestate == GS_LEVEL) {
    let stand = G.paused != 0 ||
      (G.menuactive != 0 && G.netgame == 0 && G.demoplayback == 0 && G.players[G.consoleplayer].viewz != 1);
    if (stop_at(18)) { mret(0); return; }
    if (!stand) { mcall(L_PTICKER, L_TIC_2); return; }
  }
  pc = L_TIC_2;
}
fn p_tic_2() {
  switch (G.gamestate) {
    case GS_LEVEL: { UI_LevelTickers(); }
    case GS_INTERMISSION: { WI_Ticker(); }
    case GS_FINALE: { F_Ticker(); }
    case GS_DEMOSCREEN: { D_PageTicker(); }
    default: { }
  }
  G.gametic = G.gametic + 1;
  if (arg(A_STATEHASH) != 0 && G.gamestate == GS_LEVEL) { state_hash_tic(); }
  mret(0);
}
// -statehash: FNV-style hash over the random indexes and every object's position, angle, health and state, once per level tic
const A_STATEHASH: i32 = 32;
fn hmix(h: u32, v: i32) -> u32 { return (h ^ bitcast<u32>(v)) * 16777619u; }
fn state_hash_tic() {
  var h = G.hash;
  h = hmix(h, G.gametic); h = hmix(h, G.prndindex); h = hmix(h, G.rndindex);
  for (var i = 0; i < G.nummobj; i++) {
    if (mo[i].removed != 0) { continue; }
    h = hmix(h, mo[i].x); h = hmix(h, mo[i].y); h = hmix(h, mo[i].z); h = hmix(h, bitcast<i32>(mo[i].angle));
    h = hmix(h, mo[i].health); h = hmix(h, mo[i].state);
  }
  G.hash = h;
}
fn print_state_hash() {
  if (arg(A_STATEHASH) == 0) { return; }
  out_char(104); out_char(97); out_char(115); out_char(104); out_char(32);   // "hash "
  for (var k = 7; k >= 0; k--) { let d = i32((G.hash >> u32(k * 4)) & 15u); out_char(select(87 + d, 48 + d, d < 10)); }
  out_char(32); out_num(G.gametic); out_char(32); out_num(G.gamestate); out_char(32); out_num(G.gamemap);
  out_char(32); out_num(G.players[0].health); out_char(32); out_num(G.players[0].killcount); out_char(10);
}
fn p_pticker() { enter(3); SL(0, 0); pc = L_PT_PLAYERS; }
fn p_pt_players() {
  for (var i = L(0); i < 4; i++) {
    if (G.playeringame[i] != 0) { SL(0, i + 1); a1(i); mcall(L_PLAYERTHINK, L_PT_PLAYERS); return; }
  }
  SL(1, G.th_head);
  pc = L_PT_THINK;
}
fn p_pt_think() {
  loop { if (wd(70874)) { break; }
    let id = L(1);
    if (id == -1) { break; }
    if (id < MAXMOBJ) {
      if (mo[id].removed != 0) { SL(1, th_next(id)); th_unlink(id); continue; }
      SL(2, id); a1(id); mcall(L_MOBJTHINK, L_PT_THINK_2); return;
    }
    let k = id - MAXMOBJ;
    if (mv[k].removed != 0) { SL(1, th_next(id)); th_unlink(id); continue; }
    SL(2, id); a1(k); mcall(L_MOVERTHINK, L_PT_THINK_2); return;
  }
  P_UpdateSpecials();
  P_RespawnSpecials();
  G.leveltime = G.leveltime + 1;
  mret(0);
}
fn p_pt_think_2() { SL(1, th_next(L(2))); pc = L_PT_THINK; }

fn dispatch_c(p: i32) {
  switch (p) {
    case L_TIC: { p_tic(); }
    case L_TIC_2: { p_tic_2(); }
    case L_PTICKER: { p_pticker(); }
    case L_PT_PLAYERS: { p_pt_players(); }
    case L_PT_THINK: { p_pt_think(); }
    case L_PT_THINK_2: { p_pt_think_2(); }
    default: { fatal_error_code(9000); }
  }
}

// ---------------------------------------------------------------- input (chapter 01 §2)
const KEY_PAUSE: i32 = 0xff;
const KEY_F12: i32 = 0xd8;
const EV_KEYDOWN: i32 = 0;
const EV_KEYUP: i32 = 1;
const EV_QUIT: i32 = 4;
fn G_Responder(ev: vec4<i32>) -> bool {
  if (G.gamestate == GS_LEVEL && ev.x == EV_KEYDOWN && ev.y == KEY_F12 && (G.singledemo != 0 || G.deathmatch == 0)) {
    for (var k = 0; k < 4; k++) {
      G.displayplayer = (G.displayplayer + 1) % 4;
      if (G.playeringame[G.displayplayer] != 0 || G.displayplayer == G.consoleplayer) { break; }
    }
    return true;
  }
  if (G.gameaction == ga_nothing && (G.singledemo == 0 || G.timingdemo != 0) && (G.demoplayback != 0 || G.gamestate == GS_DEMOSCREEN)) {
    if (ev.x == EV_KEYDOWN) { M_StartControlPanel(); return true; }
    return false;
  }
  if (G.gamestate == GS_LEVEL) { if (UI_Responders(ev)) { return true; } }
  if (G.gamestate == GS_FINALE) { if (F_Responder(ev)) { return true; } }
  if (ev.x == EV_KEYDOWN) {
    if (ev.y == KEY_PAUSE) { G.sendpause = 1; return true; }
    if (ev.y >= 0 && ev.y < 256) { G.gamekeydown[ev.y] = 1; }
    return true;
  }
  if (ev.x == EV_KEYUP) { if (ev.y >= 0 && ev.y < 256) { G.gamekeydown[ev.y] = 0; } return false; }
  return false;
}
fn D_ProcessEvents() {
  for (var i = G.ev_next; i < io.nevents; i++) {
    let ev = io.events[i];
    if (ev.x == EV_QUIT) { G.quitting = 1; continue; }
    if (M_Responder(ev)) { continue; }
    G_Responder(ev);
  }
  G.ev_next = io.nevents;
}

// chapter 01 §2.5
fn G_BuildTiccmd(slot: i32) {
  let turbo = arg(A_TURBO);
  let fwd0 = 25 * turbo / 100; let fwd1 = 50 * turbo / 100;
  let side0 = 24 * turbo / 100; let side1 = 40 * turbo / 100;
  let kd = G.gamekeydown[G.key_strafe] != 0;
  let strafe = kd;
  let speed = select(0, 1, G.gamekeydown[G.key_speed] != 0 || G.joyb_speed >= 20);
  var forward = 0; var side = 0; var turn = 0; var buttons = 0;
  let right = G.gamekeydown[G.key_right] != 0; let left = G.gamekeydown[G.key_left] != 0;
  if (right || left) { G.turnheld = G.turnheld + G.ticdup; } else { G.turnheld = 0; }
  var tval = 320;
  if (G.turnheld >= 6) { tval = select(640, 1280, speed == 1); }
  var sm = side0; if (speed == 1) { sm = side1; }
  var fm = fwd0; if (speed == 1) { fm = fwd1; }
  if (strafe) {
    if (right) { side = side + sm; }
    if (left) { side = side - sm; }
  } else {
    if (right) { turn = turn - tval; }
    if (left) { turn = turn + tval; }
  }
  if (G.gamekeydown[G.key_up] != 0) { forward = forward + fm; }
  if (G.gamekeydown[G.key_down] != 0) { forward = forward - fm; }
  if (G.gamekeydown[G.key_strafeleft] != 0) { side = side - sm; }
  if (G.gamekeydown[G.key_straferight] != 0) { side = side + sm; }
  if (G.gamekeydown[G.key_fire] != 0) { buttons = buttons | BT_ATTACK; }
  if (G.gamekeydown[G.key_use] != 0) { buttons = buttons | BT_USE; G.dclicks = 0; }
  for (var i = 0; i < 8; i++) {
    if (G.gamekeydown[49 + i] != 0) { buttons = buttons | BT_CHANGE | (i << BT_WEAPONSHIFT); break; }
  }
  let maxm = fwd1;
  forward = clamp(forward, -maxm, maxm); side = clamp(side, -maxm, maxm);
  forward = (forward << 24u) >> 24u; side = (side << 24u) >> 24u;
  if (G.sendpause != 0) { G.sendpause = 0; buttons = BT_SPECIAL | BTS_PAUSE; }
  if (G.sendsave != 0) { G.sendsave = 0; buttons = BT_SPECIAL | BTS_SAVEGAME | (G.savegameslot << BTS_SAVESHIFT); }
  turn = (turn << 16u) >> 16u;
  if (G.demorecording != 0 || arg(A_SHORTTICS) != 0) {
    let s = ((turn + G.rec_turnrest) << 16u) >> 16u;
    let r = (((s + 128) >> 8u) << 8u);
    let rr = (r << 16u) >> 16u;
    G.rec_turnrest = ((s - rr) << 16u) >> 16u;
    turn = rr;
  }
  G.netcmds[slot][G.consoleplayer] = vec4<i32>(forward, side, turn, buttons);
  G.netcmds2[slot][G.consoleplayer] = vec2<i32>(G.consistancy[G.consoleplayer][slot % 128], 0);
}

// ---------------------------------------------------------------- frames
fn report_fatal() {
  if (G.fatal > 1) { err_msg(MSG_FATAL, 12); err_num(G.fatal); }
  err_char(10);
  if (G.demorecording != 0) { G_EndRecording(); }
  io.quit = 2;
}
fn run_one_tic() {
  run_machine(L_TIC);
}
@compute @workgroup_size(1) fn frame_main() {
  io.ntext = 0; io.nerr = 0; io.freq = 0; io.quit = 0; io.tics_run = 0;
  if (G.fatal != 0) { report_fatal(); return; }
  G.ev_next = 0;
  if (stop_at(1)) { report_fatal(); return; }
  let timed = G.timingdemo != 0;
  var budget = 1;
  if (timed && G.nodrawers != 0 && io.args[41] == 0) { budget = 200; }
  // time steps: each makes one command (chapter 01 §3.5); without a clock exactly one per round
  var newtics = budget;
  if (!timed) {
    let now = io.now_step;
    newtics = now - G.lasttime;
    G.lasttime = now;
    if (G.wipe_active != 0) { newtics = 0; }
  }
  var ran = 0;
  var k = 0;
  loop {
    // make commands
    var make = 0;
    if (timed) { make = select(0, 1, k < budget); } else { make = newtics; newtics = 0; }
    for (var j = 0; j < make; j++) {
      D_ProcessEvents();
      if (!timed && G.maketic - G.gametic > 2) { break; }
      M_Ticker();
      G_BuildTiccmd(G.maketic % 16);
      G.maketic = G.maketic + 1;
    }
    if (stop_at(2)) { break; }
    if (G.wipe_active != 0 || G.gametic >= G.maketic) { break; }
    // run the waiting tics
    run_one_tic();
    ran = ran + 1;
    k = k + 1;
    if (G.fatal != 0 || G.quitting != 0) { break; }
    if (timed && k >= budget) { break; }
  }
  D_ProcessEvents();
  if (ran > 0) { S_UpdateSounds(G.players[G.consoleplayer].mo); }
  S_FlushQueue();
  S_MixFrame();
  io.tics_run = ran;
  io.draw = select(0, 1, ran > 0 || G.wipe_active != 0 || G.menuactive != 0);
  if (G.fatal != 0) { report_fatal(); return; }
  if (G.quitting != 0) {
    if (G.demorecording != 0) { G_EndRecording(); }
    io.quit = 1;
  }
}
