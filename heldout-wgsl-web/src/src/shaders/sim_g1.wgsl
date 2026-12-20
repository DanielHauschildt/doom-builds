// sim_g1.wgsl — machine group 1 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    return false;
  }
  switch (f) {
    case 2: { m_playerthink(); }
    case 3: { m_movepsp(); }
    case 4: { m_setpsp(); }
    case 5: { m_setstate(); }
    case 10: { m_damage(); }
    case 11: { m_kill(); }
    case 16: { m_slide(); }
    case 22: { m_radius(); }
    case 35: { m_fireweapon(); }
    case 36: { m_checkammo(); }
    case 37: { m_bringup(); }
    case 38: { m_gunshot(); }
    case 40: { m_action(); }
    case 41: { m_paction(); }
    case 42: { m_specsector(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
