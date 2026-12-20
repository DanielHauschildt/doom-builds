//! The window, input devices and sound output. Only this part uses SDL.
pub mod mix;
pub mod sdl;

use crate::game::event::Event;
use crate::game::sound::SoundCmd;

/// What the frame loop needs from a window.
pub trait Platform {
    /// waiting input reports, in order
    fn poll_events(&mut self) -> Vec<Event>;
    /// shows a picture: 320x200 color numbers and 256 RGB colors (gamma and
    /// the lowest-two-bits rule already applied)
    fn present(&mut self, pixels: &[u8], palette: &[u8; 768]);
    /// sound and music commands since the last call
    fn sound(&mut self, cmds: Vec<SoundCmd>);
    /// whether the mouse should be captured (in a level, no menu)
    fn grab_mouse(&mut self, grab: bool);
}

/// A platform without window or sound (-nodraw, -timedemo tests).
pub struct Headless;

impl Platform for Headless {
    fn poll_events(&mut self) -> Vec<Event> {
        Vec::new()
    }
    fn present(&mut self, _pixels: &[u8], _palette: &[u8; 768]) {}
    fn sound(&mut self, _cmds: Vec<SoundCmd>) {}
    fn grab_mouse(&mut self, _grab: bool) {}
}
