// Crude inclusive timers for finding hot spots (build with --features prof).
#[cfg(feature = "prof")]
pub static mut T: [(u64, u64); 32] = [(0, 0); 32];
#[cfg(feature = "prof")]
pub const NAMES: [&str; 31] = ["run_thinkers", "mobj_thinker", "xy_movement", "z_movement", "check_sight", "try_move", "check_position", "path_traverse", "mobj_action", "player_think", "update_specials", "p_ticker", "compact_thinkers", "set_mobj_state", "snap_all", "snap_things", "snap_sectors", "snap_sides", "snap_tr", "r_bsp", "r_planes", "r_masked", "r_ui_rest", "r_sprites_proj", "check_missile_range", "p_move", "try_walk", "new_chase_dir", "look_for_players", "a_look", "a_chase"];

pub struct Scope {
    #[cfg(feature = "prof")]
    i: usize,
    #[cfg(feature = "prof")]
    t: u64,
}

impl Scope {
    #[inline(always)]
    pub fn new(_i: usize) -> Scope {
        Scope {
            #[cfg(feature = "prof")]
            i: _i,
            #[cfg(feature = "prof")]
            t: unsafe { core::arch::x86_64::_rdtsc() },
        }
    }
}

#[cfg(feature = "prof")]
impl Drop for Scope {
    fn drop(&mut self) {
        unsafe {
            T[self.i].0 += 1;
            T[self.i].1 += core::arch::x86_64::_rdtsc() - self.t;
        }
    }
}

pub fn report() {
    #[cfg(feature = "prof")]
    unsafe {
        for (i, n) in NAMES.iter().enumerate() {
            eprintln!("{:18} calls {:9} Mcycles {:8.2}  per call {:6.0}", n, T[i].0, T[i].1 as f64 / 1e6, T[i].1 as f64 / T[i].0.max(1) as f64);
        }
    }
}
