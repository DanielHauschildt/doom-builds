// ---- where the pattern of the shadows starts in each column ----
@compute @workgroup_size(1)
fn main() {
  if (R.on != 1) { return; } R.fzpass = 1; if (R.view == 0) { return; }
  var n = G.fuzzpos;
  for (var f = 0; f < R.nfuzz; f++) { for (var x = 0; x < R.vw; x++) { let c = R.fuzz[f * 320 + x]; R.fuzz[f * 320 + x] = n; n = (n + c) % 50; } }
  G.fuzzpos = n;
}
