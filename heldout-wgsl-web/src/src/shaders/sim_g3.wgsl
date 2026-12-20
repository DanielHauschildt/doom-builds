// sim_g3.wgsl — machine group 3 of the simulation (see sim_machine.wgsl). GPLv2.
fn dispatch(f: i32) -> bool {
  if (f >= F_A_BASE) {
    return false;
  }
  switch (f) {
    case 14: { m_teleport(); }
    case 15: { m_telemove(); }
    case 33: { m_respawn(); }
    case 43: { m_reborn(); }
    case 44: { m_special(); }
    default: { return false; }
  }
  return true;
}
@compute @workgroup_size(1) fn main() { machine_run(); }
