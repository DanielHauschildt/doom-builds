// keywords of the patch reader: KW_<name> = vec2(first word, length)
const KW_PATCH30 = vec2<i32>(0, 28);
const KW_PATCH23 = vec2<i32>(7, 28);
const KW_FRAME = vec2<i32>(14, 5);
const KW_STRINGS = vec2<i32>(16, 9);
const KW_CHEAT = vec2<i32>(19, 5);
const KW_THING = vec2<i32>(21, 5);
const KW_WEAPON = vec2<i32>(23, 6);
const KW_AMMO = vec2<i32>(25, 4);
const KW_MISC = vec2<i32>(26, 4);
const KW_SOUND = vec2<i32>(27, 5);
const KW_TEXT = vec2<i32>(29, 4);
const KW_POINTER = vec2<i32>(30, 7);
const KW_ALLOWEXT = vec2<i32>(32, 24);
const KW_SPRNUM = vec2<i32>(38, 13);
const KW_SPRSUB = vec2<i32>(42, 16);
const KW_DURATION = vec2<i32>(46, 8);
const KW_NEXTFRAME = vec2<i32>(48, 10);
const KW_UNK1 = vec2<i32>(51, 9);
const KW_UNK2 = vec2<i32>(54, 9);
const KW_CODEP = vec2<i32>(57, 11);
const KW_FRAMEX = vec2<i32>(60, 5);
const KW_C0 = vec2<i32>(62, 12);
const KW_C1 = vec2<i32>(65, 8);
const KW_C2 = vec2<i32>(67, 8);
const KW_C3 = vec2<i32>(69, 11);
const KW_C4 = vec2<i32>(72, 4);
const KW_C5 = vec2<i32>(73, 13);
const KW_C6 = vec2<i32>(77, 13);
const KW_C7 = vec2<i32>(81, 13);
const KW_C8 = vec2<i32>(85, 7);
const KW_C9 = vec2<i32>(87, 12);
const KW_C10 = vec2<i32>(90, 14);
const KW_C11 = vec2<i32>(94, 8);
const KW_C12 = vec2<i32>(96, 16);
const KW_C13 = vec2<i32>(100, 11);
const KW_C14 = vec2<i32>(103, 10);
const KW_C15 = vec2<i32>(106, 15);
const KW_C16 = vec2<i32>(110, 9);
const KW_D0 = vec2<i32>(113, 5);
const KW_D1 = vec2<i32>(115, 10);
const KW_D2 = vec2<i32>(118, 5);
const KW_D3 = vec2<i32>(120, 5);
const KW_D4 = vec2<i32>(122, 4);
const KW_D5 = vec2<i32>(123, 10);
const KW_D6 = vec2<i32>(126, 6);
const KW_D7 = vec2<i32>(128, 9);
const KW_D8 = vec2<i32>(131, 9);
const KW_D9 = vec2<i32>(134, 9);
const KW_D10 = vec2<i32>(137, 9);
const KW_D11 = vec2<i32>(140, 9);
const KW_D12 = vec2<i32>(143, 9);
const KW_D13 = vec2<i32>(146, 8);
const KW_D14 = vec2<i32>(148, 6);
const KW_D15 = vec2<i32>(150, 7);
const KW_D16 = vec2<i32>(152, 4);
const KW_B0 = vec2<i32>(153, 8);
const KW_B1 = vec2<i32>(155, 8);
const KW_B2 = vec2<i32>(157, 8);
const KW_B3 = vec2<i32>(159, 8);
const KW_B4 = vec2<i32>(161, 8);
const KW_B5 = vec2<i32>(163, 8);
const KW_B6 = vec2<i32>(165, 8);
const KW_B7 = vec2<i32>(167, 8);
const KW_B8 = vec2<i32>(169, 8);
const KW_B9 = vec2<i32>(171, 8);
const KW_B10 = vec2<i32>(173, 10);
const KWW = array<u32, 176>(
  0x63746150u, 0x69462068u, 0x6620656cu, 0x4420726fu, 0x63614865u, 0x2064456bu, 0x302e3376u, 0x63746150u,
  0x69462068u, 0x6620656cu, 0x4420726fu, 0x63614865u, 0x2064456bu, 0x332e3276u, 0x6d617266u, 0x00000065u,
  0x7274735bu, 0x73676e69u, 0x0000005du, 0x61656863u, 0x00000074u, 0x6e696874u, 0x00000067u, 0x70616577u,
  0x00006e6fu, 0x6f6d6d61u, 0x6373696du, 0x6e756f73u, 0x00000064u, 0x74786574u, 0x6e696f70u, 0x00726574u,
  0x6c6c612au, 0x652d776fu, 0x6e657478u, 0x2d646564u, 0x69727473u, 0x2a73676eu, 0x69727073u, 0x6e206574u,
  0x65626d75u, 0x00000072u, 0x69727073u, 0x73206574u, 0x756e6275u, 0x7265626du, 0x61727564u, 0x6e6f6974u,
  0x7478656eu, 0x61726620u, 0x0000656du, 0x6e6b6e75u, 0x206e776fu, 0x00000031u, 0x6e6b6e75u, 0x206e776fu,
  0x00000032u, 0x65646f63u, 0x72662070u, 0x00656d61u, 0x6d617246u, 0x00000065u, 0x6e616863u, 0x6d206567u,
  0x63697375u, 0x69616863u, 0x7761736eu, 0x20646f67u, 0x65646f6du, 0x6f6d6d61u, 0x6b202620u, 0x00737965u,
  0x6f6d6d61u, 0x63206f6eu, 0x7070696cu, 0x20676e69u, 0x00000031u, 0x63206f6eu, 0x7070696cu, 0x20676e69u,
  0x00000032u, 0x69766e69u, 0x6269636eu, 0x74696c69u, 0x00000079u, 0x73726562u, 0x006b7265u, 0x69766e69u,
  0x69626973u, 0x7974696cu, 0x69646172u, 0x6f697461u, 0x7573206eu, 0x00007469u, 0x6f747561u, 0x70616d2du,
  0x6574696cu, 0x706d612du, 0x676f6720u, 0x73656c67u, 0x6f686562u, 0x6d20646cu, 0x00756e65u, 0x6576656cu,
  0x6177206cu, 0x00007072u, 0x79616c70u, 0x70207265u, 0x7469736fu, 0x006e6f69u, 0x2070616du, 0x61656863u,
  0x00000074u, 0x756d6469u, 0x00000073u, 0x68636469u, 0x6570706fu, 0x00007372u, 0x71646469u, 0x00000064u,
  0x666b6469u, 0x00000061u, 0x61666469u, 0x70736469u, 0x6f707369u, 0x00006470u, 0x6c636469u, 0x00007069u,
  0x65626469u, 0x646c6f68u, 0x00000076u, 0x65626469u, 0x646c6f68u, 0x00000073u, 0x65626469u, 0x646c6f68u,
  0x00000069u, 0x65626469u, 0x646c6f68u, 0x00000072u, 0x65626469u, 0x646c6f68u, 0x00000061u, 0x65626469u,
  0x646c6f68u, 0x0000006cu, 0x65626469u, 0x646c6f68u, 0x6c636469u, 0x00007665u, 0x796d6469u, 0x00736f70u,
  0x74646469u, 0x4c464742u, 0x31455441u, 0x4c464742u, 0x32455441u, 0x4c464742u, 0x33455441u, 0x4c464742u,
  0x34455441u, 0x4c464742u, 0x36305441u, 0x4c464742u, 0x31315441u, 0x4c464742u, 0x30325441u, 0x4c464742u,
  0x30335441u, 0x4c464742u, 0x35315441u, 0x4c464742u, 0x31335441u, 0x41434742u, 0x41435453u, 0x00004c4cu);

// c_init.wgsl — startup: game, edition and version (chapter 16), the patch inside the game file (chapter 15),
// texture and flat names, settings, and the choice of what to begin with (chapter 01 §1.1).

fn kw_char(k: vec2<i32>, i: i32) -> i32 { let w = KWW[k.x + (i >> 2u)]; return i32((w >> (u32(i & 3) * 8u)) & 255u); }
fn lower(c: i32) -> i32 { if (c >= 65 && c <= 90) { return c + 32; } return c; }

// ---------------------------------------------------------------- game file identification
fn iwad_find(n0: u32, n1: u32) -> i32 {
  let n = norm_name(n0, n1);
  for (var i = 1; i < arg(A_IWADLUMPS); i++) {
    let m = norm_name(dir[i].name0, dir[i].name1);
    if (m.x == n.x && m.y == n.y) { return i; }
  }
  return -1;
}
fn identify() -> bool {
  var kind = arg(A_IWADKIND);
  if (kind == 0) {
    let n = arg(A_IWADLUMPS);
    for (var i = 0; i < n; i++) {
      let m = norm_name(dir[i].name0, dir[i].name1);
      if (m.x == nm4(77u, 65u, 80u, 48u) && m.y == nm4(49u, 0u, 0u, 0u)) { kind = 1; break; }
      if (m.x == nm4(69u, 49u, 77u, 49u) && m.y == 0u) { kind = 4; break; }
    }
    if (kind == 0) { err_msg(MSG_UNKIWAD, 29); err_char(10); fatal_text(); return false; }
  }
  G.iwad_kind = kind;
  // game: 0 doom, 1 doom2, 2 plutonia, 3 tnt, 4 chex (counts as doom), 5 hacx (counts as doom2)
  var mission = 0;
  switch (kind) { case 1: { mission = 1; } case 2: { mission = 2; } case 3: { mission = 3; } case 5: { mission = 4; } case 6: { mission = 5; } default: { mission = 0; } }
  if (mission == 0 || mission == 4) {
    if (iwad_find(nm4(69u, 52u, 77u, 49u), 0u) >= 0) { G.gamemode = GM_RETAIL; }
    else if (iwad_find(nm4(69u, 51u, 77u, 49u), 0u) >= 0) { G.gamemode = GM_REGISTERED; }
    else { G.gamemode = GM_SHAREWARE; }
  } else {
    G.gamemode = GM_COMMERCIAL;
    let pk = arg(A_PACK);
    if (pk == 1) { mission = 1; } else if (pk == 2) { mission = 2; } else if (pk == 3) { mission = 3; }
  }
  var v = arg(A_GAMEVERSION);
  if (v == 0) {
    if (mission == 4) { v = EXE_CHEX; }
    else if (mission == 5) { v = EXE_HACX; }
    else if (G.gamemode == GM_SHAREWARE || G.gamemode == GM_REGISTERED || mission == 1) {
      v = EXE_1_9;
      for (var d = 1; d <= 3; d++) {
        let l = iwad_find(nm4(68u, 69u, 77u, 79u), nm4(u32(48 + d), 0u, 0u, 0u));
        if (l < 0) { continue; }
        let b = i32(wad_byte(lump_pos(l)));
        if (b <= 4) { v = EXE_1_2; break; }
        if (b == 106) { v = EXE_1_666; break; }
        if (b == 107) { v = EXE_1_7; break; }
        if (b == 108) { v = EXE_1_8; break; }
        if (b == 109) { v = EXE_1_9; break; }
      }
    }
    else if (G.gamemode == GM_RETAIL) { v = EXE_ULTIMATE; }
    else { v = EXE_FINAL; }
  }
  G.gameversion = v;
  if (v == EXE_1_2 && G.deathmatch == 2) { G.deathmatch = 1; }
  if (v < EXE_ULTIMATE && G.gamemode == GM_RETAIL) { G.gamemode = GM_REGISTERED; }
  if (v < EXE_FINAL && (mission == 2 || mission == 3)) { mission = 1; }
  G.gamemission = mission;
  return true;
}

// ---------------------------------------------------------------- the patch (chapter 15)
var<private> lb: array<i32, 4096>;
var<private> lbn: i32;
var<private> dpos: u32;
var<private> dend: u32;
fn is_ws(c: i32) -> bool { return c == 32 || c == 9 || c == 11 || c == 12 || c == 13; }
// reads the next line; joins lines ending in a backslash when 'join' is set
fn deh_read_line(join: bool) -> bool {
  lbn = 0;
  if (dpos >= dend) { return false; }
  loop { if (wd(10169)) { break; }
    var ended = false;
    loop { if (wd(10171)) { break; }
      if (dpos >= dend) { ended = true; break; }
      let c = i32(wad_byte(dpos)); dpos = dpos + 1u;
      if (c == 10) { break; }
      if (c == 0) { continue; }
      if (lbn < 4095) { lb[lbn] = c; lbn = lbn + 1; }
    }
    if (lbn > 0 && lb[lbn - 1] == 13) { lbn = lbn - 1; }
    if (join && lbn > 0 && lb[lbn - 1] == 92 && !ended) {
      lbn = lbn - 1;
      while (dpos < dend) { if (wd(10181)) { break; } let c = i32(wad_byte(dpos)); if (c == 32 || c == 9) { dpos = dpos + 1u; } else { break; } }
      continue;
    }
    break;
  }
  return true;
}
fn lb_eq(s: i32, n: i32, k: vec2<i32>, ci: bool) -> bool {
  if (n != k.y) { return false; }
  for (var i = 0; i < n; i++) {
    var a = lb[s + i]; var b = kw_char(k, i);
    if (ci) { a = lower(a); b = lower(b); }
    if (a != b) { return false; }
  }
  return true;
}
fn lb_contains(k: vec2<i32>) -> bool {
  for (var s = 0; s + k.y <= lbn; s++) { if (lb_eq(s, k.y, k, false)) { return true; } }
  return false;
}
fn parse_int(s: i32, e: i32) -> i32 {
  var i = s; var neg = false; var v = 0;
  if (i < e && (lb[i] == 45 || lb[i] == 43)) { neg = lb[i] == 45; i = i + 1; }
  while (i < e && lb[i] >= 48 && lb[i] <= 57) { if (wd(10204)) { break; } v = v * 10 + lb[i] - 48; i = i + 1; }
  if (neg) { return -v; }
  return v;
}
fn txt_eq_lb(off: i32, len: i32, s: i32, n: i32) -> bool {
  if (len != n) { return false; }
  for (var i = 0; i < n; i++) { if (D[T_CHARS + off + i] != lb[s + i]) { return false; } }
  return true;
}
const DR_TXTORIG: i32 = T_SIZE + 78400;
fn deh_text(ns: i32, nn: i32, vs: i32, vn: i32) {
  // finale backgrounds
  for (var b = 0; b < 11; b++) {
    if (lb_eq(ns, nn, bg_kw(b), false)) {
      var w0 = 0u; var w1 = 0u;
      for (var i = 0; i < min(vn, 8); i++) { let c = u32(lb[vs + i]) & 255u; if (i < 4) { w0 = w0 | (c << (u32(i) * 8u)); } else { w1 = w1 | (c << (u32(i - 4) * 8u)); } }
      D[DR_BGFLAT + b * 2] = bitcast<i32>(w0); D[DR_BGFLAT + b * 2 + 1] = bitcast<i32>(w1);
      return;
    }
  }
  // decode the value: \n and other escapes
  let start = G.deh_txtpos;
  var n = 0;
  var i = vs;
  while (i < vs + vn) { if (wd(10228)) { break; }
    var c = lb[i];
    if (c == 92 && i + 1 < vs + vn) { i = i + 1; c = lb[i]; if (c == 110) { c = 10; } }
    if (start + n < 65536) { D[DR_TXT + start + n] = c; n = n + 1; }
    i = i + 1;
  }
  for (var t = 0; t < NUMTEXTS; t++) {
    let po = D[T_TXT + t * 4 + 2]; let pl = D[T_TXT + t * 4 + 3];
    if (!txt_eq_lb(po, pl, ns, nn)) { continue; }
    if (t == TXT_EMPTY_SLOT || t == TXT_STARTUP_CD_ROM || (t >= TXT_CHAT_MACRO_0 && t <= TXT_CHAT_MACRO_9)) { return; }
    if (t == TXT_ASK_QUICKSAVE || t == TXT_ASK_QUICKLOAD) {
      var ns_ = 0; var other = 0;
      for (var k = 0; k + 1 < n; k++) {
        if (D[DR_TXT + start + k] == 37) { if (D[DR_TXT + start + k + 1] == 115) { ns_ = ns_ + 1; } else { other = other + 1; } k = k + 1; }
      }
      if (ns_ > 1 || other > 0) { return; }
    }
    // this text and every other one with the same English wording
    let oo = D[DR_TXTORIG + t * 2]; let ol = D[DR_TXTORIG + t * 2 + 1];
    for (var j = 0; j < NUMTEXTS; j++) {
      let jo = D[DR_TXTORIG + j * 2]; let jl = D[DR_TXTORIG + j * 2 + 1];
      if (jl != ol) { continue; }
      var same = true;
      for (var k = 0; k < ol; k++) { if (D[T_CHARS + jo + k] != D[T_CHARS + oo + k]) { same = false; break; } }
      if (same) { D[T_TXT + j * 4] = DR_TXT + start - T_CHARS; D[T_TXT + j * 4 + 1] = n; }
    }
    G.deh_txtpos = start + n;
    return;
  }
}
fn bg_kw(b: i32) -> vec2<i32> {
  switch (b) {
    case 0: { return KW_B0; } case 1: { return KW_B1; }
    case 2: { return KW_B2; } case 3: { return KW_B3; }
    case 4: { return KW_B4; } case 5: { return KW_B5; }
    case 6: { return KW_B6; } case 7: { return KW_B7; }
    case 8: { return KW_B8; } case 9: { return KW_B9; }
    default: { return KW_B10; }
  }
}
fn cheat_kw(i: i32) -> vec2<i32> {
  switch (i) {
    case 0: { return KW_C0; } case 1: { return KW_C1; } case 2: { return KW_C2; } case 3: { return KW_C3; }
    case 4: { return KW_C4; } case 5: { return KW_C5; } case 6: { return KW_C6; } case 7: { return KW_C7; }
    case 8: { return KW_C8; } case 9: { return KW_C9; } case 10: { return KW_C10; } case 11: { return KW_C11; }
    case 12: { return KW_C12; } case 13: { return KW_C13; } case 14: { return KW_C14; } case 15: { return KW_C15; }
    default: { return KW_C16; }
  }
}
fn cheat_default(i: i32) -> vec2<i32> {
  switch (i) {
    case 0: { return KW_D0; } case 1: { return KW_D1; } case 2: { return KW_D2; } case 3: { return KW_D3; }
    case 4: { return KW_D4; } case 5: { return KW_D5; } case 6: { return KW_D6; } case 7: { return KW_D7; }
    case 8: { return KW_D8; } case 9: { return KW_D9; } case 10: { return KW_D10; } case 11: { return KW_D11; }
    case 12: { return KW_D12; } case 13: { return KW_D13; } case 14: { return KW_D14; } case 15: { return KW_D15; }
    default: { return KW_D16; }
  }
}
fn init_cheats() {
  for (var i = 0; i < 17; i++) {
    let k = cheat_default(i);
    D[DR_CHEATS + i * 16] = k.y;
    for (var j = 0; j < k.y; j++) { D[DR_CHEATS + i * 16 + 1 + j] = kw_char(k, j); }
  }
}
// returns false on an error that ends the patch
fn deh_line_in_block(block: i32, st: i32, ns: i32, nn: i32, vs: i32, vn: i32) -> bool {
  if (block == 1) {
    if (st < 0) { return true; }
    let v = parse_int(vs, vs + vn);
    if (st == 966) {
      if (lb_eq(ns, nn, KW_DURATION, true)) { D[T_WEAP + WI_AMMO] = v; }
      else if (lb_eq(ns, nn, KW_CODEP, true)) { D[T_WEAP + WI_UP] = v; }
      else if (lb_eq(ns, nn, KW_NEXTFRAME, true)) { D[T_WEAP + WI_DOWN] = v; }
      else if (lb_eq(ns, nn, KW_UNK1, true)) { D[T_WEAP + WI_READY] = v; }
      else if (lb_eq(ns, nn, KW_UNK2, true)) { D[T_WEAP + WI_ATK] = v; }
      else { return false; }
      return true;
    }
    let b = T_STATES + st * 8;
    if (lb_eq(ns, nn, KW_SPRNUM, true)) { D[b] = v; }
    else if (lb_eq(ns, nn, KW_SPRSUB, true)) { D[b + 1] = v; }
    else if (lb_eq(ns, nn, KW_DURATION, true)) { D[b + 2] = v; }
    else if (lb_eq(ns, nn, KW_NEXTFRAME, true)) { D[b + 4] = v; }
    else if (lb_eq(ns, nn, KW_UNK1, true)) { D[b + 5] = v; }
    else if (lb_eq(ns, nn, KW_UNK2, true)) { D[b + 6] = v; }
    return true;
  }
  if (block == 2) { deh_text(ns, nn, vs, vn); return true; }
  if (block == 3) {
    if (arg(A_NOCHEATS) != 0) { return true; }
    for (var i = 0; i < 17; i++) {
      if (lb_eq(ns, nn, cheat_kw(i), true)) {
        let orig = cheat_default(i).y;
        var n = 0;
        for (var j = 0; j < vn && j < orig; j++) {
          let c = lb[vs + j];
          if (c == 255) { break; }
          D[DR_CHEATS + i * 16 + 1 + n] = c; n = n + 1;
        }
        D[DR_CHEATS + i * 16] = n;
        return true;
      }
    }
  }
  return true;
}
fn apply_patch() {
  if (arg(A_NODEH) != 0) { return; }
  if (W_CheckNumForName(nm4(70u, 82u, 69u, 69u), nm4(68u, 79u, 79u, 77u)) < 0) { return; }
  let l = W_CheckNumForName(nm4(68u, 69u, 72u, 65u), nm4(67u, 75u, 69u, 68u));
  if (l < 0) { return; }
  for (var t = 0; t < NUMTEXTS; t++) { D[DR_TXTORIG + t * 2] = D[T_TXT + t * 4]; D[DR_TXTORIG + t * 2 + 1] = D[T_TXT + t * 4 + 1]; }
  dpos = lump_pos(l); dend = dpos + u32(lump_len(l));
  if (!deh_read_line(false)) { return; }
  if (!(lb_eq(0, lbn, KW_PATCH30, false) || lb_eq(0, lbn, KW_PATCH23, false))) { return; }
  var block = 0; var st = -1; var allow = false;
  for (var guard = 0; guard < 100000; guard++) {
    if (!deh_read_line(block == 2)) { break; }
    var s = 0;
    while (s < lbn && is_ws(lb[s])) { if (wd(10348)) { break; } s = s + 1; }
    if (s >= lbn) { block = 0; continue; }
    if (lb[s] == 35) { if (lb_contains(KW_ALLOWEXT)) { allow = true; } continue; }
    if (block != 0) {
      if (block == 9) { continue; }
      var eq = -1;
      for (var i = s; i < lbn; i++) { if (lb[i] == 61) { eq = i; break; } }
      if (eq < 0) { continue; }
      var ne = eq; while (ne > s && is_ws(lb[ne - 1])) { if (wd(10356)) { break; } ne = ne - 1; }
      var vs = eq + 1; while (vs < lbn && is_ws(lb[vs])) { if (wd(10357)) { break; } vs = vs + 1; }
      var ve = lbn; while (ve > vs && is_ws(lb[ve - 1])) { if (wd(10358)) { break; } ve = ve - 1; }
      if (!deh_line_in_block(block, st, s, ne - s, vs, ve - vs)) { return; }
      continue;
    }
    var we = s; while (we < lbn && !is_ws(lb[we])) { if (wd(10362)) { break; } we = we + 1; }
    let wn = we - s;
    if (lb_eq(s, wn, KW_FRAME, true)) {
      block = 1; st = -1;
      var ns = we; while (ns < lbn && is_ws(lb[ns])) { if (wd(10366)) { break; } ns = ns + 1; }
      if (lb_eq(s, wn, KW_FRAMEX, false) && ns < lbn && lb[ns] >= 48 && lb[ns] <= 57) {
        let v = parse_int(ns, lbn);
        if (v >= 0 && v <= 966) { st = v; }
      }
    } else if (lb_eq(s, wn, KW_STRINGS, true)) {
      if (allow) { block = 2; }
    } else if (lb_eq(s, wn, KW_CHEAT, true)) { block = 3; }
    else if (lb_eq(s, wn, KW_THING, true) || lb_eq(s, wn, KW_WEAPON, true) || lb_eq(s, wn, KW_AMMO, true) || lb_eq(s, wn, KW_MISC, true) ||
             lb_eq(s, wn, KW_SOUND, true) || lb_eq(s, wn, KW_TEXT, true) || lb_eq(s, wn, KW_POINTER, true)) { block = 9; }
  }
}

// ---------------------------------------------------------------- texture names (chapter 03 §4.3) and flats
fn load_texture_names() {
  G.numtextures = 0;
  for (var k = 0; k < 2; k++) {
    let l = W_CheckNumForName(nm4(84u, 69u, 88u, 84u), nm4(85u, 82u, 69u, u32(49 + k)));
    if (l < 0) { continue; }
    let p = lump_pos(l);
    let n = wad_s32(p);
    for (var i = 0; i < n; i++) {
      let o = p + wad_u32(p + 4u + u32(i * 4));
      let t = G.numtextures;
      if (t >= MAXTEXTURES) { break; }
      let nm = norm_name(wad_u32(o), wad_u32(o + 4u));
      D[DR_TEX + t * 3] = bitcast<i32>(nm.x); D[DR_TEX + t * 3 + 1] = bitcast<i32>(nm.y);
      D[DR_TEX + t * 3 + 2] = wad_s16(o + 14u);
      G.numtextures = t + 1;
    }
  }
  G.firstflat = W_CheckNumForName(nm4(70u, 95u, 83u, 84u), nm4(65u, 82u, 84u, 0u)) + 1;
}

fn init_settings() {
  G.key_right = 0xae; G.key_left = 0xac; G.key_up = 0xad; G.key_down = 0xaf;
  G.key_strafeleft = 44; G.key_straferight = 46;
  G.key_fire = 0x9d; G.key_use = 32; G.key_strafe = 0xb8; G.key_speed = 0xb6;
  G.cfg_mouse_sens = 5; G.cfg_sfx_vol = 8; G.cfg_mus_vol = 8; G.cfg_show_messages = 1;
  G.cfg_screenblocks = 9; G.cfg_detail = 0; G.cfg_channels = 8; G.cfg_gamma = 0;
  G.mouseb_fire = 0; G.mouseb_strafe = 1; G.mouseb_forward = 2;
  G.joyb_fire = 0; G.joyb_strafe = 1; G.joyb_use = 3; G.joyb_speed = 2;
  G.use_mouse = 1; G.use_joystick = 0;
}

@compute @workgroup_size(1) fn init_main() {
  io.ntext = 0; io.nerr = 0; io.quit = 0; io.freq = 0;
  G.numlumps = arg(A_NUMLUMPS);
  G.nodrawers = arg(A_NODRAW);
  G.respawnparm = arg(A_RESPAWN); G.fastparm = arg(A_FAST); G.nomonsters = arg(A_NOMONSTERS);
  G.deathmatch = arg(A_DEATHMATCH);
  G.ticdup = arg(A_DUP);
  G.devparm = arg(A_DEVPARM);
  G.consoleplayer = 0; G.displayplayer = 0;
  G.playeringame[0] = 1;
  for (var i = 0; i < 4; i++) { G.players[i].mo = -1; G.players[i].message = -1; G.players[i].attacker = -1; }
  if (!identify()) { report_fatal(); return; }
  init_cheats();
  apply_patch();
  load_texture_names();
  init_settings();
  P_InitSwitchList();
  P_InitPicAnims();
  UI_Init();
  S_Init();
  // what to begin with (chapter 01 §1.1)
  G.startskill = 2; G.startepisode = 1; G.startmap = 1; G.autostart = 0;
  if (arg(A_SKILL_GIVEN) != 0) { G.startskill = arg(A_SKILL); G.autostart = 1; }
  if (arg(A_EPISODE_GIVEN) != 0) { G.startepisode = arg(A_EPISODE); G.startmap = 1; G.autostart = 1; }
  if (arg(A_WARP_GIVEN) != 0) {
    if (G.gamemode == GM_COMMERCIAL) { G.startmap = arg(A_WARP_MAP2); }
    else { G.startepisode = arg(A_WARP_E); G.startmap = arg(A_WARP_M); }
    G.autostart = 1;
  }
  if (arg(A_RECORD) != 0) { G.demorecording = 1; G.usergame = 0; G.autostart = 1; }
  if (arg(A_SOLONET) != 0) { G.netgame = 1; }
  let pd = arg(A_PLAYDEMO);
  if (pd != 0) {
    G.singledemo = 1;
    if (pd == 2) { G.timingdemo = 1; }
    G.defdemo = arg(A_DEMOLUMP);
    G.gameaction = ga_playdemo;
  } else if (G.autostart != 0 || G.netgame != 0) {
    G.gameaction = ga_startup;
  } else {
    D_StartTitle();
  }
  if (G.fatal != 0) { report_fatal(); }
}
