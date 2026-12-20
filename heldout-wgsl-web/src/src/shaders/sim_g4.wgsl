// sim_g4.wgsl — machine group 4 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    let a = f - F_A_BASE;
    if (is_weapon_action(a)) { weapon_action(a); return true; }
    return false;
  }
  switch (f) {
    case 5: { m_setstate(); }
    case 12: { m_trymove(); }
    case 13: { m_checkpos(); }
    case 30: { m_monmove(); }
    case 31: { m_trywalk(); }
    case 32: { m_newchasedir(); }
    case 40: { m_action(); }
    case 45: { ret(select(0, 1, check_sight(L(0), L(1)))); }
    case 48: { m_look(); }
    case 49: { m_meleerange(); }
    case 50: { m_missilerange(); }
    case 51: { m_firefollow(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
