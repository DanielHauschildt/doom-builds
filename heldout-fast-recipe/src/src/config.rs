// Settings file (chapter 01 §8).
use crate::game::G;

pub fn load(g: &mut G, path: &str) {
    if let Ok(t) = std::fs::read(path) {
        crate::input::load_config(g, &String::from_utf8_lossy(&t));
    }
}
