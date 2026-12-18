pub mod defs;
pub mod tables;
pub use defs::*;
pub use tables::*;

pub fn sound_num(name: &str) -> i32 {
    SOUNDS.iter().position(|s| s.name == name).map(|i| i as i32).unwrap_or_else(|| panic!("unknown sound {name}"))
}
