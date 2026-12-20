// sim_g0.wgsl — machine group 0 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    let a = f - F_A_BASE;
    if (is_chase_action(a)) { m_act_chase(a); return true; }
    return false;
  }
  switch (f) {
    case 1: { m_ticker(); }
    case 5: { m_setstate(); }
    case 6: { m_mobjthink(); }
    case 7: { m_xymove(); }
    case 8: { m_zmove(); }
    case 9: { m_explode(); }
    case 10: { m_damage(); }
    case 11: { m_kill(); }
    case 12: { m_trymove(); }
    case 13: { m_checkpos(); }
    case 15: { m_telemove(); }
    case 21: { m_checkmspawn(); }
    case 22: { m_radius(); }
    case 23: { m_changesector(); }
    case 24: { m_moveplane(); }
    case 25: { m_t_door(); }
    case 26: { m_t_floor(); }
    case 27: { m_t_ceil(); }
    case 28: { m_t_plat(); }
    case 30: { m_monmove(); }
    case 31: { m_trywalk(); }
    case 32: { m_newchasedir(); }
    case 40: { m_action(); }
    case 45: { ret(select(0, 1, check_sight(L(0), L(1)))); }
    case 48: { m_look(); }
    case 49: { m_meleerange(); }
    case 50: { m_missilerange(); }
    case 52: { m_ticbody(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
