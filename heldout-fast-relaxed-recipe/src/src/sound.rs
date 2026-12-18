// Sound (chapter 11). Sounds never influence the game; without an audio device
// nothing is played and no draws are made.
use crate::defs::*;
use crate::game::Game;

#[derive(Clone)]
pub struct SoundState {
    pub enabled: bool,
    pub music: i32,
    pub pending: Vec<(SoundOrigin, i32)>,
}

impl SoundState {
    pub fn new() -> SoundState {
        SoundState { enabled: false, music: -1, pending: Vec::new() }
    }
}

impl Game {
    #[inline]
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if self.sound.enabled {
            self.sound.pending.push((origin, sfx));
        }
    }
    pub fn stop_all_sounds(&mut self) {
        self.sound.pending.clear();
    }
    pub fn stop_sound_origin(&mut self, _id: MobjId) {}
    pub fn resume_music(&mut self) {}
}
