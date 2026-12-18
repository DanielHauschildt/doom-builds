// machine.wgsl — explicit-stack runtime for the recursive part of the game rules.
// The rules of Doom call each other recursively (damage -> death -> action -> move -> damage ...).
// WGSL forbids recursion and the GPU compiler inlines every call, so procedures that can (indirectly)
// call themselves are written as numbered segments run by one dispatch loop. A segment either calls
// another procedure (mcall: push return label), returns (mret), or jumps (pc = label).
// Locals live in a frame on the private stack: L(i) / SL(i, v). Arguments are passed in ar[].

var<private> stk: array<i32, 12288>;
var<private> sp: i32;
var<private> fp: i32;
var<private> pc: i32;
var<private> rv: i32;
var<private> ar: array<i32, 8>;
var<private> wdog: i32;
var<private> curd: i32;
// watchdog for loops: after too many rounds in one tic the game stops with the loop's code
fn wd(code: i32) -> bool {
  wdog = wdog + 1;
  if ((wdog % 6000000) == 0) { io.dbg[8 + (wdog / 6000000) % 8] = code; }
  if (wdog > 50000000) { if (G.fatal == 0) { G.fatal = code; } return true; }
  return false;
}

const L_HALT: i32 = 0;

fn mcall(tgt: i32, retl: i32) {
  stk[sp] = retl; stk[sp + 1] = fp; sp = sp + 2; fp = sp; pc = tgt;
}
fn enter(n: i32) { sp = fp + n; }
fn L(i: i32) -> i32 { if (fp + i >= sp) { fatal_error_code(9006); io.dbg[9] = pc; io.dbg[10] = i; } return stk[fp + i]; }
fn SL(i: i32, v: i32) { if (fp + i >= sp && G.fatal == 0) { fatal_error_code(9005); io.dbg[9] = pc; io.dbg[10] = i; io.dbg[11] = fp; io.dbg[12] = sp; io.dbg[13] = curd; io.dbg[14] = 77; } stk[fp + i] = v; }
fn mret(v: i32) { rv = v; let f = fp; sp = f - 2; pc = stk[f - 2]; fp = stk[f - 1]; }
fn a1(x: i32) { ar[0] = x; }
fn a2(x: i32, y: i32) { ar[0] = x; ar[1] = y; }
fn a3(x: i32, y: i32, z: i32) { ar[0] = x; ar[1] = y; ar[2] = z; }
fn a4(x: i32, y: i32, z: i32, w: i32) { ar[0] = x; ar[1] = y; ar[2] = z; ar[3] = w; }
fn a5(x: i32, y: i32, z: i32, w: i32, v: i32) { ar[0] = x; ar[1] = y; ar[2] = z; ar[3] = w; ar[4] = v; }
fn a6(x: i32, y: i32, z: i32, w: i32, v: i32, u: i32) { ar[0] = x; ar[1] = y; ar[2] = z; ar[3] = w; ar[4] = v; ar[5] = u; }

fn run_machine(entry: i32) {
  sp = 0; fp = 0; wdog = 0;
  mcall(entry, L_HALT);
  var guard = 0;
  loop { if (wd(20035)) { break; }
    if (pc == L_HALT) { break; }
    if (G.fatal != 0) { break; }
    if (guard < 48) { io.dbg[16 + guard] = pc * 1000 + (sp - fp); }
    curd = pc;
    dispatch(pc);
    guard = guard + 1;
    if (sp > 12000) { fatal_error_code(9001); break; }
  }
  if (G.fatal != 0) {
    io.dbg[0] = guard; io.dbg[1] = pc; io.dbg[2] = sp;
    var q = fp;
    for (var k = 3; k < 8; k++) { if (q < 2) { break; } io.dbg[k] = stk[q - 2]; q = stk[q - 1]; }
  }
}

// ---------------------------------------------------------------- errors and text output
fn out_char(c: i32) { let n = io.ntext; if (n < 8192) { io.text[n] = u32(c); io.ntext = n + 1; } }
fn err_char(c: i32) { let n = io.nerr; if (n < 2048) { io.err[n] = u32(c); io.nerr = n + 1; } }
fn out_num(v_in: i32) {
  var v = v_in;
  if (v < 0) { out_char(45); v = -v; }
  var buf: array<i32, 12>; var n = 0;
  if (v == 0) { buf[0] = 48; n = 1; }
  while (v > 0 && n < 12) { if (wd(20052)) { break; } buf[n] = 48 + v % 10; v = v / 10; n = n + 1; }
  for (var i = n - 1; i >= 0; i--) { out_char(buf[i]); }
}
fn err_num(v_in: i32) {
  var v = v_in;
  if (v < 0) { err_char(45); v = -v; }
  var buf: array<i32, 12>; var n = 0;
  if (v == 0) { buf[0] = 48; n = 1; }
  while (v > 0 && n < 12) { if (wd(20060)) { break; } buf[n] = 48 + v % 10; v = v / 10; n = n + 1; }
  for (var i = n - 1; i >= 0; i--) { err_char(buf[i]); }
}
fn err_txt(t: i32) { for (var i = 0; i < txt_len(t); i++) { err_char(txt_char(t, i)); } }
// error with a numeric code; codes are listed in game.wgsl (fatal_message)
fn fatal_error_code(code: i32) {
  if (G.fatal != 0) { return; }
  G.fatal = code;
}

// ---------------------------------------------------------------- label ranges
// 1..199    procs_map.wgsl (position checks, moves, damage, death, states)
// 200..399  section A: monsters, weapons, players (enemy.wgsl, pspr.wgsl, user.wgsl)
// 400..499  section B: sectors and specials (spec*.wgsl)
// 500..999  section C: game flow (game.wgsl)
// 1000..1999 object actions: L_ACT + action number (section A)
// 2000..2999 weapon actions: L_PACT + action number (section A)
const L_ACT: i32 = 1000;
const L_PACT: i32 = 2000;
fn dispatch(p: i32) {
  if (p < 200) { dispatch_map(p); }
  else if (p < 400) { dispatch_a(p); }
  else if (p >= L_PACT) { dispatch_pact(p); }
  else if (p >= L_ACT) { dispatch_act(p); }
  else if (p < 500) { dispatch_b(p); }
  else { dispatch_c(p); }
}
