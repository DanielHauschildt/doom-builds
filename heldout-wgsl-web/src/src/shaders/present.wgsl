// present.wgsl — shows the 320x200 picture through palette and gamma (spec 09 §1.3).
@group(0) @binding(0) var<storage, read> pwad: array<u32>;
@group(0) @binding(1) var<storage, read> ptab: array<i32>;
struct PScr { pix: array<u32, 64000>, old: array<u32, 64000>, disp: array<u32, 64000>, bg: array<u32, 10240>, palette: i32, showdisp: i32, gamma: i32, frame: i32 }
@group(0) @binding(2) var<storage, read> pscr: PScr;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> VO {
  var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
  var o: VO; o.pos = vec4(p[i], 0.0, 1.0); o.uv = vec2((p[i].x + 1.0) * 0.5, (1.0 - p[i].y) * 0.5); return o;
}
fn pbyte(addr: i32) -> u32 { return (pwad[u32(addr) >> 2u] >> ((u32(addr) & 3u) * 8u)) & 255u; }
@fragment fn fs(v: VO) -> @location(0) vec4<f32> {
  let x = clamp(i32(v.uv.x * 320.0), 0, 319); let y = clamp(i32(v.uv.y * 200.0), 0, 199);
  var c: u32;
  if (pscr.showdisp != 0) { c = pscr.disp[y * 320 + x]; } else { c = pscr.pix[y * 320 + x]; }
  let pal = ptab[T_HDR + 14] + pscr.palette * 768 + i32(c & 255u) * 3;
  let g = T_GAMMA + clamp(pscr.gamma, 0, 4) * 256;
  let r = u32(ptab[g + i32(pbyte(pal))]) & 0xFCu;
  let gg = u32(ptab[g + i32(pbyte(pal + 1))]) & 0xFCu;
  let b = u32(ptab[g + i32(pbyte(pal + 2))]) & 0xFCu;
  return vec4(f32(r) / 255.0, f32(gg) / 255.0, f32(b) / 255.0, 1.0);
}
