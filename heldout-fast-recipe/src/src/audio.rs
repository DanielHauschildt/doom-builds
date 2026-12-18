// Audio output hooks. The engine has no audio output; these keep channel bookkeeping only.
use crate::game::G;
use crate::sound::Origin;

pub fn start(_g: &mut G, _origin: Origin, _sfx: i32, _vol: i32) {}
pub fn stop(_g: &mut G, _origin: Origin) {}
pub fn stop_all(_g: &mut G) {}
