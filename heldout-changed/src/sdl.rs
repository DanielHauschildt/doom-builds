//! Window and sound through SDL2, loaded when the program runs. So the program
//! builds and runs its checks on computers without SDL2.
use std::ffi::{c_char, c_int, c_void, CString};

extern "C" {
    fn dlopen(f: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
}
type P = *mut c_void;
struct Api {
    create_texture: unsafe extern "C" fn(P, u32, c_int, c_int, c_int) -> P,
    update_texture: unsafe extern "C" fn(P, P, *const c_void, c_int) -> c_int,
    copy: unsafe extern "C" fn(P, P, P, P) -> c_int,
    clear: unsafe extern "C" fn(P) -> c_int,
    present: unsafe extern "C" fn(P),
    poll: unsafe extern "C" fn(*mut u8) -> c_int,
    queue: unsafe extern "C" fn(u32, *const c_void, u32) -> c_int,
    queued: unsafe extern "C" fn(u32) -> u32,
    quit: unsafe extern "C" fn(),
}
pub struct Sdl {
    api: Api,
    ren: P,
    tex: P,
    audio: u32,
}
pub enum Event {
    Key(u8, bool),
    Quit,
}
#[repr(C)]
struct AudioSpec {
    freq: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: P,
    userdata: P,
}
macro_rules! sym {
    ($h:expr, $n:literal) => {{
        let n = CString::new($n).unwrap();
        let p = dlsym($h, n.as_ptr());
        if p.is_null() {
            return Err(format!("SDL2 lacks {}", $n));
        }
        std::mem::transmute(p)
    }};
}
impl Sdl {
    pub fn open(title: &str) -> Result<Sdl, String> {
        unsafe {
            let mut h = std::ptr::null_mut();
            for n in ["libSDL2-2.0.so.0", "libSDL2.so", "libSDL2-2.0.so"] {
                let n = CString::new(n).unwrap();
                h = dlopen(n.as_ptr(), 2);
                if !h.is_null() {
                    break;
                }
            }
            if h.is_null() {
                return Err("the library SDL2 isn't installed".into());
            }
            // a kill signal ends the program at once; it isn't a click on the window's close button
            std::env::set_var("SDL_NO_SIGNAL_HANDLERS", "1");
            let init: unsafe extern "C" fn(u32) -> c_int = sym!(h, "SDL_Init");
            let window: unsafe extern "C" fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> P = sym!(h, "SDL_CreateWindow");
            let renderer: unsafe extern "C" fn(P, c_int, u32) -> P = sym!(h, "SDL_CreateRenderer");
            let logical: unsafe extern "C" fn(P, c_int, c_int) -> c_int = sym!(h, "SDL_RenderSetLogicalSize");
            let open_audio: unsafe extern "C" fn(*const c_char, c_int, *const AudioSpec, *mut AudioSpec, c_int) -> u32 =
                sym!(h, "SDL_OpenAudioDevice");
            let pause: unsafe extern "C" fn(u32, c_int) = sym!(h, "SDL_PauseAudioDevice");
            let api = Api {
                create_texture: sym!(h, "SDL_CreateTexture"),
                update_texture: sym!(h, "SDL_UpdateTexture"),
                copy: sym!(h, "SDL_RenderCopy"),
                clear: sym!(h, "SDL_RenderClear"),
                present: sym!(h, "SDL_RenderPresent"),
                poll: sym!(h, "SDL_PollEvent"),
                queue: sym!(h, "SDL_QueueAudio"),
                queued: sym!(h, "SDL_GetQueuedAudioSize"),
                quit: sym!(h, "SDL_Quit"),
            };
            if init(0x20) != 0 {
                return Err("SDL2 can't open a display".into());
            }
            let t = CString::new(title).unwrap();
            // centered, resizable; 4:3 as on the original's screen
            let win = window(t.as_ptr(), 0x2FFF0000, 0x2FFF0000, 960, 720, 0x20);
            if win.is_null() {
                return Err("SDL2 can't open a window".into());
            }
            let ren = renderer(win, -1, 0);
            if ren.is_null() {
                return Err("SDL2 can't make a renderer".into());
            }
            logical(ren, 320, 240);
            // XRGB8888, streaming
            let tex = (api.create_texture)(ren, 0x16161804, 1, 320, 200);
            let mut audio = 0;
            if init(0x10) == 0 {
                let want = AudioSpec {
                    freq: 11025,
                    format: 0x8010,
                    channels: 2,
                    silence: 0,
                    samples: 512,
                    padding: 0,
                    size: 0,
                    callback: std::ptr::null_mut(),
                    userdata: std::ptr::null_mut(),
                };
                audio = open_audio(std::ptr::null(), 0, &want, std::ptr::null_mut(), 0);
                if audio != 0 {
                    pause(audio, 0);
                }
            }
            Ok(Sdl { api, ren, tex, audio })
        }
    }
    pub fn show(&self, scr: &[u8], pal: &[u8]) {
        let px: Vec<u32> = scr
            .iter()
            .map(|&c| {
                let p = &pal[c as usize * 3..];
                (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32
            })
            .collect();
        unsafe {
            (self.api.update_texture)(self.tex, std::ptr::null_mut(), px.as_ptr().cast(), 1280);
            (self.api.clear)(self.ren);
            (self.api.copy)(self.ren, self.tex, std::ptr::null_mut(), std::ptr::null_mut());
            (self.api.present)(self.ren);
        }
    }
    /// sample frames that still wait, None without sound
    pub fn waiting(&self) -> Option<usize> {
        (self.audio != 0).then(|| unsafe { (self.api.queued)(self.audio) as usize / 4 })
    }
    pub fn play(&self, s: &[i16]) {
        if self.audio != 0 {
            unsafe {
                (self.api.queue)(self.audio, s.as_ptr().cast(), s.len() as u32 * 2);
            }
        }
    }
    pub fn poll(&self) -> Option<Event> {
        let mut e = [0u64; 16];
        loop {
            let b = unsafe {
                if (self.api.poll)(e.as_mut_ptr().cast()) == 0 {
                    return None;
                }
                std::slice::from_raw_parts(e.as_ptr().cast::<u8>(), 64)
            };
            let i = |o: usize| i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
            match i(0) {
                0x100 => return Some(Event::Quit),
                t @ (0x300 | 0x301) => {
                    if b[13] != 0 {
                        continue; // repeated by the system
                    }
                    if let Some(k) = key(i(16), i(20)) {
                        return Some(Event::Key(k, t == 0x300));
                    }
                }
                _ => {}
            }
        }
    }
}
impl Drop for Sdl {
    fn drop(&mut self) {
        unsafe { (self.api.quit)() }
    }
}
fn key(scan: i32, sym: i32) -> Option<u8> {
    use crate::input::*;
    Some(match scan {
        40 | 88 => K_ENTER,
        41 => K_ESC,
        42 => K_BACKSPACE,
        43 => K_TAB,
        58..=67 => K_F1 + (scan - 58) as u8,
        68 => K_F11,
        69 => K_F12,
        72 => K_PAUSE,
        79 => K_RIGHT,
        80 => K_LEFT,
        81 => K_DOWN,
        82 => K_UP,
        224 | 228 => K_CTRL,
        225 | 229 => K_SHIFT,
        226 | 230 => K_ALT,
        _ if (32..127).contains(&sym) => sym as u8,
        _ => return None,
    })
}
