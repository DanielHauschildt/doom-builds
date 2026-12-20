// sim_g5.wgsl — machine group 5 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    let a = f - F_A_BASE;
    if (!is_weapon_action(a) && !is_act2(a)) { m_act1(a); return true; }
    return false;
  }
  switch (f) {
    case 5: { m_setstate(); }
    case 40: { m_action(); }
    case 45: { ret(select(0, 1, check_sight(L(0), L(1)))); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
