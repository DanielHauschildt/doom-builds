// Turns the lumps of a map into the records of the state buffer (chapter 03 §2) and works out the squares (variant §2.1).
// Works in portions: G_LSTAGE and G_LI say where it is.
fn lp(k: i32) -> i32 { return lpos(g[G_MAPLUMP] + k); }
fn cnt(k: i32, size: i32) -> i32 { return lsize(g[G_MAPLUMP] + k) / size; }
fn grab(n: i32) -> i32 { let p = g[G_HEAPTOP]; g[G_HEAPTOP] = p + n; for (var i = 0; i < n; i++) { g[p + i] = 0; } return p; }
fn vx(i: i32) -> i32 { return ws(lp(4) + i * 4) << 16u; }
fn vy(i: i32) -> i32 { return ws(lp(4) + i * 4 + 2) << 16u; }
fn u16at(p: i32) -> i32 { return ws(p) & 0xffff; }
fn n8(p: i32) -> vec2<i32> { let a = p & 3; if (a == 0) { return name8(wi(p), wi(p + 4)); }
  let lo = ws(p) & 0xffff; let hi = ws(p + 6) & 0xffff; let m = wi(p + 2); return name8(lo | (m << 16u), ((m >> 16u) & 0xffff) | (hi << 16u)); }
fn flatnum(p: i32) -> i32 { return lump(n8(p)) - g[G_FLAT0]; }
fn next() { g[G_LSTAGE] += 1; g[G_LI] = 0; }
@compute @workgroup_size(1) fn main() {
  if (g[G_LOADREQ] == 0 || g[G_INIT] != 4) { return; }
  var fuel = g[G_FUEL];
  for (var guard = 0; guard < 64; guard++) {
    if (fuel <= 0) { return; }
    let st = g[G_LSTAGE]; var i = g[G_LI];
    switch (st) {
      case 0: {
        var n = vec2(0, 0); let e = g[G_EPISODE]; let m = g[G_MAP];
        if (g[G_EDITION] == 3) { n = vec2(0x3050414d + ((m / 10) << 24u), 48 + m % 10); } else { n = vec2(0x304d3045 + (e << 8u) + (m << 24u), 0); }
        let l = lump(n); if (l < 0) { g[G_FATAL] = 2; return; }
        g[G_MAPLUMP] = l; g[G_HEAPTOP] = HEAP; g[G_VALID] = 1;
        g[G_NUMSEC] = cnt(8, 26); g[G_NUMLINES] = cnt(2, 14); g[G_NUMSIDES] = cnt(3, 30); g[G_NUMSEGS] = cnt(5, 12); g[G_NUMSS] = cnt(6, 4); g[G_NUMNODES] = cnt(7, 28);
        g[G_NUMTHINGS] = cnt(1, 10); g[G_THINGPOS] = lp(1); g[G_REJPOS] = lp(9); g[G_REJLEN] = lsize(l + 9);
        let b = lp(10); g[G_BMX] = ws(b) << 16u; g[G_BMY] = ws(b + 2) << 16u; g[G_BMW] = ws(b + 4); g[G_BMH] = ws(b + 6); g[G_BML] = lsize(l + 10) / 2;
        g[G_SECS] = g[G_HEAPTOP]; g[G_HEAPTOP] += (g[G_NUMSEC] + 1) * CS; g[G_LINES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMLINES] * LS;
        g[G_SIDES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSIDES] * DS; g[G_SSECS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSS] * 3;
        g[G_SEGS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMSEGS] * ES; g[G_NODES] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMNODES] * NS;
        g[G_BMAP] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_BML]; g[G_BLINKS] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_BMW] * g[G_BMH]; g[G_BMMAX] = g[G_BMW] * g[G_BMH];
        g[G_LLIST] = g[G_HEAPTOP]; g[G_HEAPTOP] += g[G_NUMLINES] * 2;
        g[G_MINX] = IMAX; g[G_MAXX] = IMIN; g[G_MINY] = IMAX; g[G_MAXY] = IMIN;
        next();
      }
      case 1: { // sectors, and the made-up one
        while (i <= g[G_NUMSEC] && fuel > 0) {
          let s = g[G_SECS] + i * CS; let p = lp(8) + i * 26; for (var k = 0; k < CS; k++) { g[s + k] = 0; }
          if (i < g[G_NUMSEC]) { g[s + C_FLOOR] = ws(p) << 16u; g[s + C_CEIL] = ws(p + 2) << 16u; g[s + C_FPIC] = flatnum(p + 4); g[s + C_CPIC] = flatnum(p + 12);
            g[s + C_LIGHT] = ws(p + 20); g[s + C_SPECIAL] = ws(p + 22); g[s + C_TAG] = ws(p + 24); }
          else { g[s + C_FLOOR] = 1675863; g[s + C_CEIL] = 7341812; }
          g[s + C_NUM] = i; g[s + C_BX0] = IMAX; g[s + C_BX1] = IMIN; g[s + C_BY0] = IMAX; g[s + C_BY1] = IMIN; i++; fuel -= 12;
        }
        g[G_LI] = i; if (i > g[G_NUMSEC]) { next(); }
      }
      case 2: {
        while (i < g[G_NUMSIDES] && fuel > 0) {
          let s = g[G_SIDES] + i * DS; let p = lp(3) + i * 30;
          g[s + D_XO] = ws(p) << 16u; g[s + D_YO] = ws(p + 2) << 16u; g[s + D_TOP] = texnum(n8(p + 4)); g[s + D_BOT] = texnum(n8(p + 12)); g[s + D_MID] = texnum(n8(p + 20));
          g[s + D_SEC] = g[G_SECS] + u16at(p + 28) * CS; i++; fuel -= 14;
        }
        g[G_LI] = i; if (i >= g[G_NUMSIDES]) { next(); }
      }
      case 3: {
        while (i < g[G_NUMLINES] && fuel > 0) {
          let l = g[G_LINES] + i * LS; let p = lp(2) + i * 14; for (var k = 0; k < LS; k++) { g[l + k] = 0; }
          let a = u16at(p); let b = u16at(p + 2); let x1 = vx(a); let y1 = vy(a); let x2 = vx(b); let y2 = vy(b);
          g[l] = x1; g[l + 1] = y1; g[l + 2] = x2; g[l + 3] = y2; let dx = x2 - x1; let dy = y2 - y1; g[l + L_DX] = dx; g[l + L_DY] = dy;
          g[l + L_FLAGS] = u16at(p + 4); g[l + L_SPECIAL] = ws(p + 6); g[l + L_TAG] = ws(p + 8); g[l + L_NUM] = i;
          g[l + L_LEFT] = min(x1, x2); g[l + L_RIGHT] = max(x1, x2); g[l + L_BOT] = min(y1, y2); g[l + L_TOP] = max(y1, y2);
          // 0 horizontal 1 vertical 2 rising 3 falling
          g[l + L_SLOPE] = select(select(select(3, 2, (dx ^ dy) >= 0 && div(dy, dx) > 0), 0, dy == 0), 1, dx == 0);
          let s0 = ws(p + 10); let s1 = ws(p + 12); g[l + L_SD0] = s0; g[l + L_SD1] = s1;
          if (s0 == -1) { g[G_FATAL] = 3; return; }
          let fs = g[g[G_SIDES] + s0 * DS + D_SEC]; g[l + L_FS] = fs; g[fs + C_LN] += 1;
          if (s1 != -1) { let bs = g[g[G_SIDES] + s1 * DS + D_SEC]; g[l + L_BS] = bs; if (bs != fs) { g[bs + C_LN] += 1; } }
          g[G_MINX] = min(g[G_MINX], min(x1, x2)); g[G_MAXX] = max(g[G_MAXX], max(x1, x2)); g[G_MINY] = min(g[G_MINY], min(y1, y2)); g[G_MAXY] = max(g[G_MAXY], max(y1, y2));
          i++; fuel -= 12;
        }
        g[G_LI] = i; if (i >= g[G_NUMLINES]) { next(); }
      }
      case 4: { // subsectors, splits, blockmap
        for (; i < g[G_NUMSS]; i++) { let s = g[G_SSECS] + i * 3; let p = lp(6) + i * 4; g[s + 1] = u16at(p); g[s + 2] = u16at(p + 2); }
        for (i = 0; i < g[G_NUMNODES]; i++) { let n = g[G_NODES] + i * NS; let p = lp(7) + i * 28;
          for (var k = 0; k < 12; k++) { g[n + k] = ws(p + k * 2) << 16u; } g[n + N_C0] = u16at(p + 24); g[n + N_C1] = u16at(p + 26); }
        for (i = 0; i < g[G_BML]; i++) { g[g[G_BMAP] + i] = ws(lp(10) + i * 2); }
        for (i = 0; i < g[G_BMMAX]; i++) { g[g[G_BLINKS] + i] = 0; }
        fuel -= 20000; next();
      }
      case 5: {
        while (i < g[G_NUMSEGS] && fuel > 0) {
          let s = g[G_SEGS] + i * ES; let p = lp(5) + i * 12; let a = u16at(p); let b = u16at(p + 2);
          g[s] = vx(a); g[s + 1] = vy(a); g[s + 2] = vx(b); g[s + 3] = vy(b); g[s + E_ANG] = ws(p + 4) << 16u; g[s + E_OFF] = ws(p + 10) << 16u;
          let l = g[G_LINES] + u16at(p + 6) * LS; let sd = u16at(p + 8); let d = g[G_SIDES] + g[l + L_SD0 + sd] * DS; g[s + E_SIDE] = d; g[s + E_LINE] = l; g[s + E_FS] = g[d + D_SEC];
          g[s + E_BS] = 0;
          if ((g[l + L_FLAGS] & 4) != 0) { let o = g[l + L_SD0 + (sd ^ 1)]; if (o == -1) { g[s + E_BS] = g[G_SECS] + g[G_NUMSEC] * CS; } else { g[s + E_BS] = g[g[G_SIDES] + o * DS + D_SEC]; } }
          i++; fuel -= 8;
        }
        g[G_LI] = i; if (i >= g[G_NUMSEGS]) { for (var k = 0; k < g[G_NUMSS]; k++) { let s = g[G_SSECS] + k * 3; g[s] = g[g[G_SEGS] + g[s + 2] * ES + E_FS]; } next(); }
      }
      case 6: { // the lists of lines of each sector, with their boxes
        var p = g[G_LLIST];
        for (var k = 0; k < g[G_NUMSEC]; k++) { let s = g[G_SECS] + k * CS; g[s + C_LB] = p; p += g[s + C_LN]; g[s + C_LN] = 0; }
        g[G_TOTLL] = p - g[G_LLIST]; g[p] = 0;
        for (var k = 0; k < g[G_NUMLINES]; k++) {
          let l = g[G_LINES] + k * LS;
          for (var j = 0; j < 2; j++) {
            let s = g[l + L_FS + j]; if (s == 0 || (j == 1 && s == g[l + L_FS])) { continue; }
            g[g[s + C_LB] + g[s + C_LN]] = l; g[s + C_LN] += 1;
            for (var v = 0; v < 2; v++) { let x = g[l + v * 2]; let y = g[l + v * 2 + 1];
              if (x < g[s + C_BX0]) { g[s + C_BX0] = x; } else if (x > g[s + C_BX1]) { g[s + C_BX1] = x; }
              if (y < g[s + C_BY0]) { g[s + C_BY0] = y; } else if (y > g[s + C_BY1]) { g[s + C_BY1] = y; } }
          }
        }
        for (var k = 0; k < g[G_NUMSEC]; k++) { let s = g[G_SECS] + k * CS; let ox = g[G_BMX]; let oy = g[G_BMY];
          if (g[s + C_LN] > 0) { g[s + C_SOX] = (g[s + C_BX0] + g[s + C_BX1]) / 2; g[s + C_SOY] = (g[s + C_BY0] + g[s + C_BY1]) / 2; }
          g[s + C_BX0] = max(0, (g[s + C_BX0] - ox - 32 * U) >> 23u); g[s + C_BX1] = min(g[G_BMW] - 1, (g[s + C_BX1] - ox + 32 * U) >> 23u);
          g[s + C_BY0] = max(0, (g[s + C_BY0] - oy - 32 * U) >> 23u); g[s + C_BY1] = min(g[G_BMH] - 1, (g[s + C_BY1] - oy + 32 * U) >> 23u); }
        // squares
        g[G_SQX] = g[G_MINX] >> 20u; g[G_SQY] = g[G_MINY] >> 20u; g[G_SQW] = (g[G_MAXX] >> 20u) - g[G_SQX] + 1; g[G_SQH] = (g[G_MAXY] >> 20u) - g[G_SQY] + 1;
        let n = g[G_SQW] * g[G_SQH]; g[G_SQ] = g[G_HEAPTOP]; g[G_SQIN] = g[G_SQ] + (n + 15) / 16; g[G_SQWORDS] = (n + 15) / 16;
        g[G_HEAPTOP] = g[G_SQIN] + (n + 31) / 32; for (var k = g[G_SQ]; k < g[G_HEAPTOP]; k++) { g[k] = 0; }
        g[G_NIN] = 0; g[G_NY] = 0; g[G_NT] = 0;
        g[G_ROWS] = g[G_HEAPTOP]; g[G_RTOP] = g[G_ROWS] + g[G_SQH]; for (var k = 0; k < g[G_SQH]; k++) { g[g[G_ROWS] + k] = 0; }
        fuel -= 30000; next();
      }
      case 7: { // where lines cross the rows: records x (rounded down), rest, divisor, line, next; sorted by x
        while (i < g[G_NUMLINES] && fuel > 0) {
          let l = g[G_LINES] + i * LS; let x1 = g[l] >> 16u; let y1 = g[l + 1] >> 16u; let dx = g[l + L_DX] >> 16u; let dy = g[l + L_DY] >> 16u;
          let lo = min(y1, y1 + dy); let hi = max(y1, y1 + dy); i++; fuel -= 2;
          if (dy == 0) { continue; }
          for (var j = (lo - 8 + 15) >> 4u; 16 * j + 8 < hi; j++) {
            let n1 = u32(abs(32 * j + 17 - 2 * y1)); let d = u32(2 * abs(dy)); let pr = n1 * u32(abs(dx));
            var q = i32(pr / d); var r = i32(pr % d); if (dx < 0) { q = -q; if (r != 0) { q -= 1; r = i32(d) - r; } }
            let x = x1 + q; let rec = g[G_RTOP]; g[G_RTOP] = rec + 5; g[rec] = x; g[rec + 1] = r; g[rec + 2] = i32(d); g[rec + 3] = l;
            var at = g[G_ROWS] + j - g[G_SQY];
            loop { let o = g[at]; fuel -= 1; if (o == 0) { break; } if (g[o] > x) { break; } if (g[o] == x && cmpprod(g[o + 1], i32(d), r, g[o + 2]) > 0) { break; } at = o + 4; }
            g[rec + 4] = g[at]; g[at] = rec;
          }
        }
        g[G_LI] = i; if (i >= g[G_NUMLINES]) { next(); }
      }
      case 8: {
        while (i < g[G_SQH] && fuel > 0) {
          var o = g[g[G_ROWS] + i];
          for (var c = 0; c < g[G_SQW]; c++) {
            let px = 16 * (c + g[G_SQX]) + 8;
            while (o != 0 && g[o] < px) { o = g[o + 4]; }
            if (o == 0) { break; }
            let l = g[o + 3];
            if (g[l + L_DY] < 0 || g[l + L_SD1] != -1) { let k = i * g[G_SQW] + c; g[g[G_SQIN] + (k >> 5u)] |= 1 << (u32(k) & 31u); g[G_NIN] += 1; }
          }
          i++; fuel -= g[G_SQW];
        }
        g[G_LI] = i; if (i >= g[G_SQH]) { next(); }
      }
      default: { g[G_LOADREQ] = 0; g[G_LSTAGE] = 0; g[G_LI] = 0; g[G_LEVELNO] += 1; return; }
    }
  }
}
