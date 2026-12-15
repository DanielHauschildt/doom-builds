// Chapter 02: fixed-point math, angles, RNG. WGSL i32 arithmetic wraps; >> on i32 is arithmetic.

fn fixedmul(a: i32, b: i32) -> i32 {
  let ah = a >> 16u; let al = u32(a) & 0xffffu;
  let bh = b >> 16u; let bl = u32(b) & 0xffffu;
  return ((ah * bh) << 16u) + ah * i32(bl) + i32(al) * bh + i32((al * bl) >> 16u);
}

// 64/32 division by 16-bit digits where possible, else bit by bit.
fn fixeddiv(a: i32, b: i32) -> i32 {
  if ((abs(a) >> 14u) >= abs(b)) { return select(MAXINT, MININT, (a ^ b) < 0); }
  let ua = u32(abs(a)); let ub = u32(abs(b));
  var q = ua / ub;
  var r = ua % ub;
  if (ub <= 0x10000u) {
    q = (q << 16u) | ((r << 16u) / ub);
  } else if (ub <= 0x1000000u) {
    let r1 = r << 8u;
    let q1 = r1 / ub;
    let r2 = (r1 - q1 * ub) << 8u;
    q = (q << 16u) | (q1 << 8u) | (r2 / ub);
  } else {
    for (var i = 0; i < 16; i++) {
      r = r << 1u; q = q << 1u;
      if (r >= ub) { r -= ub; q |= 1u; }
    }
  }
  return select(i32(q), -i32(q), (a ^ b) < 0);
}

// C int division (truncation); caller guarantees b != 0.
fn idiv(a: i32, b: i32) -> i32 { return a / b; }

fn slopediv(num: u32, den: u32) -> u32 {
  if (den < 512u) { return 2048u; }
  return min((num << 3u) / (den >> 8u), 2048u);
}

// R_PointToAngle2
fn p2a(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
  var x = x2 - x1; var y = y2 - y1;
  if (x == 0 && y == 0) { return 0u; }
  let xn = x < 0; let yn = y < 0;
  if (xn) { x = -x; }
  if (yn) { y = -y; }
  let gt = x > y;
  let t = T.tantoangle[slopediv(u32(select(x, y, gt)), u32(select(y, x, gt)))];
  if (gt) {
    if (!xn) { return select(t, 0u - t, yn); }
    return select(ANG180 - 1u - t, ANG180 + t, yn);
  }
  if (!xn) { return select(ANG90 - 1u - t, ANG270 + t, yn); }
  return select(ANG90 + t, ANG270 - 1u - t, yn);
}

fn aproxdist(dx0: i32, dy0: i32) -> i32 {
  let dx = abs(dx0); let dy = abs(dy0);
  return dx + dy - (min(dx, dy) >> 1u);
}

fn fsin(a: u32) -> i32 { return T.finesine[a >> 19u]; }
fn fcos(a: u32) -> i32 { return T.finesine[(a >> 19u) + 2048u]; }

fn P_Random() -> i32 {
  g.prndindex = (g.prndindex + 1) & 255;
  return T.rnd[g.prndindex];
}
fn M_Random() -> i32 {
  g.rndindex = (g.rndindex + 1) & 255;
  return T.rnd[g.rndindex];
}
// (P_Random() - P_Random()), left operand first
fn P_SubRandom() -> i32 {
  let a = P_Random(); let b = P_Random();
  return a - b;
}
