// r_sort.wgsl — order of the objects (spec 09 §9.2: smallest scale first, ties in the order looked at)
// and the step of the shadow pattern at the start of each shadowed column (§12.1). 128 threads. GPLv2.

var<workgroup> wact: i32;

@compute @workgroup_size(128) fn main(@builtin(local_invocation_index) lidu: u32) {
  let lid = i32(lidu);
  if (lid == 0) { wact = rs.fr.on_; }
  if (workgroupUniformLoad(&wact) == 0) { return; }
  let n = rs.fr.nvis;
  if (lid < n) {
    let sc = rs.vis[lid].scale;
    var rank = 0;
    for (var j = 0; j < n; j++) {
      let o = rs.vis[j].scale;
      if (o < sc || (o == sc && j < lid)) { rank += 1; }
    }
    rs.order[rank] = lid;
  }
  storageBarrier();
  if (lid != 0) { return; }
  var pos = gs.rp.fuzzpos;
  if (pos < 0 || pos >= 50) { pos = 0; }
  for (var r = 0; r < 130; r++) {
    var s = r;
    if (r < 128) { if (r >= n) { continue; } s = rs.order[r]; }
    else if (rs.vis[s].on == 0) { continue; }
    let v = rs.vis[s];
    if (v.cm >= 0) { continue; }
    for (var x = v.x1; x <= v.x2 && x < 320; x++) {
      rs.fstart[s * 320 + x] = pos;
      pos = (pos + rs.fcnt[s * 320 + x]) % 50;
    }
  }
  gs.rp.fuzzpos = pos;
}
