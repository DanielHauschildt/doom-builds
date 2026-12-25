// 8192 directions around the viewed player's body: the first line that ends the view (views section 4)
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let a = (f32(id.x) + 0.5) / 1303.7972938; wk_start(g[U_VBX], g[U_VBY], vec2(cos(a), sin(a)), 0.0); var l = 0; var d = 1e9;
  for (var i = 0; i < 600; i++) { if (!wk_next()) { break; } if (blocks_view(hitl)) { l = hitl; d = hitt; break; } }
  pic[VISB + i32(id.x) * 2] = u32(l); pic[VISB + i32(id.x) * 2 + 1] = bitcast<u32>(d);
}
