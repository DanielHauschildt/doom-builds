// sim_g2.wgsl — machine group 2 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    return false;
  }
  switch (f) {
    case 10: { m_damage(); }
    case 11: { m_kill(); }
    case 18: { m_lineattack(); }
    case 19: { m_spawnmissile(); }
    case 20: { m_playermissile(); }
    case 39: { m_painshoot(); }
    case 45: { ret(select(0, 1, check_sight(L(0), L(1)))); }
    case 46: { ret(aim_line_attack(L(0), u32(L(1)), L(2))); }
    case 47: { m_aim3(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
