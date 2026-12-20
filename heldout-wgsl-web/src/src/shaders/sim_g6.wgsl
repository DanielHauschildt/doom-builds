// sim_g6.wgsl — machine group 6 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    let a = f - F_A_BASE;
    if (is_act2(a)) { m_act2(a); return true; }
    return false;
  }
  switch (f) {
    case 5: { m_setstate(); }
    case 22: { m_radius(); }
    case 40: { m_action(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
