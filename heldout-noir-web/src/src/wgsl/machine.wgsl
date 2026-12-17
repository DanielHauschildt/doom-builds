// ---- the state machine: pc = label, explicit stack, registers ----
var<private> pc: i32; var<private> sp: i32; var<private> rv: i32;
var<private> stk: array<i32, 512>;
var<private> a0: i32; var<private> a1: i32; var<private> a2: i32; var<private> a3: i32; var<private> a4: i32; var<private> a5: i32;
var<private> rndx: i32;
fn push(v: i32) { stk[sp] = v; sp += 1; }
fn pop() -> i32 { sp -= 1; return stk[sp]; }
fn top(k: i32) -> i32 { return stk[sp - 1 - k]; }
fn call(f: i32, r: i32) { push(r); pc = f; }
fn ret(v: i32) { rv = v; pc = pop(); }
fn rnd() -> i32 { rndx = (rndx + 1) & 255; return T[T_RND + rndx]; }
fn rsub() -> i32 { let a = rnd(); return a - rnd(); }
fn restore() {
  pc = G.pc; sp = G.sp; rv = G.rv; rndx = G.rnd;
  a0 = G.a[0]; a1 = G.a[1]; a2 = G.a[2]; a3 = G.a[3]; a4 = G.a[4]; a5 = G.a[5];
  for (var i = 0; i < sp; i++) { stk[i] = G.stk[i]; }
}
fn save() {
  G.pc = pc; G.sp = sp; G.rv = rv; G.rnd = rndx;
  G.a[0] = a0; G.a[1] = a1; G.a[2] = a2; G.a[3] = a3; G.a[4] = a4; G.a[5] = a5;
  for (var i = 0; i < sp; i++) { G.stk[i] = stk[i]; }
}
// sounds wait in a queue with the positions of this moment; origin: 0 nowhere, object, sector + 0x100000, switch + 0x200000
// (noted here, and put into the queue once per step, so that the many calls stay small)
var<private> sqo: array<i32, 8>; var<private> sqs: array<i32, 8>; var<private> sqn: i32;
fn snd(org: i32, sfx: i32) { if (sqn < 8) { sqo[sqn] = org; sqs[sqn] = sfx; sqn += 1; } }
fn sndflush() { let n = sqn; sqn = 0; if ((P.v[PV_FLAGS] & 2) == 0) { for (var i = 0; i < n; i++) { sndq(sqo[i], sqs[i]); } } }
fn sndq(org: i32, sfx: i32) {
  if (sfx == 0) { return; }
  let n = G.sqn; if (n >= SQMAX) { return; }
  G.sqn = n + 1;
  var q = Sfxq(sfx, org, 0, 0, 0, 0, 0, 0);
  if (org > 0 && org < 0x100000) { q.x = G.mo[org].x; q.y = G.mo[org].y; }
  else if (org >= 0x200000) { let b = org - 0x200000; if (b < 15) { q.x = G.buttons[b + 1].time; } }
  else if (org >= 0x100000) { q.x = G.sec[org - 0x100000].sx; q.y = G.sec[org - 0x100000].sy; }
  let m = G.pl[G.consolep].mo; q.lm = m;
  q.lx = G.mo[m].x; q.ly = G.mo[m].y; q.la = G.mo[m].angle;
  G.sq[n] = q;
}
fn setmsg(p: i32, t: i32) { G.pl[p].msg = t; }
