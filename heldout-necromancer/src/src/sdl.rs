//! The SDL2 window, keyboard/mouse and audio queue. The library is loaded at run time.
use crate::input::*;
use std::ffi::{c_char, c_int, c_void, CString};

extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}

type P = *mut c_void;

macro_rules! api {
    ($($name:ident: fn($($a:ty),*) $(-> $r:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Api { $($name: unsafe extern "C" fn($($a),*) $(-> $r)?,)* }
        impl Api {
            fn load() -> Result<Api, String> {
                let lib = ["libSDL2-2.0.so.0", "libSDL2.so"].iter().find_map(|n| {
                    let n = CString::new(*n).ok()?;
                    // SAFETY: plain dlopen of a NUL-terminated name
                    let l = unsafe { dlopen(n.as_ptr(), 2) };
                    (!l.is_null()).then_some(l)
                }).ok_or("SDL2 not found (libSDL2-2.0.so.0); the headless options work without it")?;
                Ok(Api { $($name: {
                    let n = CString::new(stringify!($name)).map_err(|e| e.to_string())?;
                    // SAFETY: the signatures above match SDL 2's headers
                    unsafe {
                        let f = dlsym(lib, n.as_ptr());
                        if f.is_null() { return Err(format!("SDL2 has no {}", stringify!($name))); }
                        std::mem::transmute::<P, unsafe extern "C" fn($($a),*) $(-> $r)?>(f)
                    }
                },)* })
            }
        }
    };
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

api! {
    SDL_Init: fn(u32) -> c_int;
    SDL_Quit: fn();
    SDL_GetError: fn() -> *const c_char;
    SDL_CreateWindow: fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> P;
    SDL_CreateRenderer: fn(P, c_int, u32) -> P;
    SDL_RenderSetLogicalSize: fn(P, c_int, c_int) -> c_int;
    SDL_CreateTexture: fn(P, u32, c_int, c_int, c_int) -> P;
    SDL_UpdateTexture: fn(P, P, *const c_void, c_int) -> c_int;
    SDL_RenderClear: fn(P) -> c_int;
    SDL_RenderCopy: fn(P, P, P, P) -> c_int;
    SDL_RenderPresent: fn(P);
    SDL_PollEvent: fn(*mut c_void) -> c_int;
    SDL_SetRelativeMouseMode: fn(c_int) -> c_int;
    SDL_OpenAudioDevice: fn(*const c_char, c_int, *const AudioSpec, P, c_int) -> u32;
    SDL_PauseAudioDevice: fn(u32, c_int);
    SDL_QueueAudio: fn(u32, *const c_void, u32) -> c_int;
    SDL_GetQueuedAudioSize: fn(u32) -> u32;
}

pub struct Window {
    api: Api,
    renderer: P,
    texture: P,
    audio: u32,
    buttons: i32,
    grabbed: bool,
}

fn keycode(sym: i32, scancode: i32) -> Option<u8> {
    Some(match scancode {
        79 => KEY_RIGHTARROW,
        80 => KEY_LEFTARROW,
        81 => KEY_DOWNARROW,
        82 => KEY_UPARROW,
        58..=67 => KEY_F1 + (scancode - 58) as u8,
        68 => KEY_F11,
        69 => KEY_F12,
        72 => KEY_PAUSE,
        224 | 228 => KEY_RCTRL,
        225 | 229 => KEY_RSHIFT,
        226 | 230 => KEY_RALT,
        42 => KEY_BACKSPACE,
        88 => KEY_ENTER,
        _ if (1..127).contains(&sym) => (sym as u8).to_ascii_lowercase(),
        _ => return None,
    })
}

impl Window {
    pub fn open() -> Result<Window, String> {
        let api = Api::load()?;
        let title = CString::new("DOOM - NECROMANCER").map_err(|e| e.to_string())?;
        // SAFETY: straightforward SDL calls; every returned handle is checked
        unsafe {
            let err = |what: &str| {
                let e = std::ffi::CStr::from_ptr((api.SDL_GetError)()).to_string_lossy().into_owned();
                format!("{what}: {e}")
            };
            if (api.SDL_Init)(0x20) != 0 {
                return Err(err("SDL_Init"));
            }
            let w = (api.SDL_CreateWindow)(title.as_ptr(), 0x2FFF_0000, 0x2FFF_0000, 960, 720, 0x20 | 0x4);
            if w.is_null() {
                return Err(err("SDL_CreateWindow"));
            }
            let renderer = (api.SDL_CreateRenderer)(w, -1, 0);
            if renderer.is_null() {
                return Err(err("SDL_CreateRenderer"));
            }
            (api.SDL_RenderSetLogicalSize)(renderer, 640, 480);
            // RGB24, streaming
            let texture = (api.SDL_CreateTexture)(renderer, 0x1710_1803, 1, 320, 200);
            if texture.is_null() {
                return Err(err("SDL_CreateTexture"));
            }
            let mut audio = 0;
            if (api.SDL_Init)(0x10) == 0 {
                let spec = AudioSpec {
                    freq: crate::sound::RATE as c_int,
                    format: 0x8010,
                    channels: 2,
                    silence: 0,
                    samples: 512,
                    padding: 0,
                    size: 0,
                    callback: std::ptr::null_mut(),
                    userdata: std::ptr::null_mut(),
                };
                audio = (api.SDL_OpenAudioDevice)(std::ptr::null(), 0, &spec, std::ptr::null_mut(), 0);
            }
            if audio == 0 {
                eprintln!("{}; playing without sound", err("audio"));
            } else {
                (api.SDL_PauseAudioDevice)(audio, 0);
            }
            Ok(Window { api, renderer, texture, audio, buttons: 0, grabbed: false })
        }
    }

    /// Captures the mouse while playing.
    pub fn grab(&mut self, on: bool) {
        if on != self.grabbed {
            self.grabbed = on;
            // SAFETY: plain SDL call
            unsafe { (self.api.SDL_SetRelativeMouseMode)(on as c_int) };
        }
    }

    /// Returns the pending events; None when the window was closed.
    pub fn events(&mut self) -> Option<Vec<Event>> {
        let mut out = Vec::new();
        let (mut dx, mut dy, mut mouse) = (0, 0, false);
        #[repr(C, align(8))]
        struct Raw([u8; 128]);
        let mut raw = Raw([0; 128]);
        // SAFETY: SDL_Event is 56 bytes; `raw` is larger and aligned
        while unsafe { (self.api.SDL_PollEvent)(raw.0.as_mut_ptr().cast()) } != 0 {
            let b = &raw.0;
            let i = |o: usize| i32::from_ne_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
            match i(0) {
                0x100 => return None,
                t @ (0x300 | 0x301) => {
                    if b[13] == 0 {
                        if let Some(key) = keycode(i(20), i(16)) {
                            out.push(Event::Key { down: t == 0x300, key });
                        }
                    }
                }
                0x400 if self.grabbed => {
                    dx += i(28);
                    dy -= i(32);
                    mouse = true;
                }
                t @ (0x401 | 0x402) => {
                    let bit = match b[16] {
                        1 => 1,
                        3 => 2,
                        2 => 4,
                        _ => 0,
                    };
                    self.buttons = if t == 0x401 { self.buttons | bit } else { self.buttons & !bit };
                    mouse = true;
                }
                _ => {}
            }
        }
        if mouse {
            out.push(Event::Mouse { buttons: self.buttons, dx: dx * 2, dy });
        }
        Some(out)
    }

    pub fn present(&mut self, scr: &[u8], pal: &[u8; 768]) {
        let rgb: Vec<u8> = scr.iter().flat_map(|&p| pal[p as usize * 3..][..3].to_vec()).collect();
        let null = std::ptr::null_mut();
        // SAFETY: the texture is 320x200 RGB24 and `rgb` holds exactly that
        unsafe {
            (self.api.SDL_UpdateTexture)(self.texture, null, rgb.as_ptr().cast(), 960);
            (self.api.SDL_RenderClear)(self.renderer);
            (self.api.SDL_RenderCopy)(self.renderer, self.texture, null, null);
            (self.api.SDL_RenderPresent)(self.renderer);
        }
    }

    /// Queues one tic of sound, unless more than `limit` bytes are already waiting.
    pub fn queue(&mut self, pcm: &[i16]) {
        if self.audio == 0 {
            return;
        }
        // SAFETY: the pointer and byte length describe `pcm`
        unsafe {
            if (self.api.SDL_GetQueuedAudioSize)(self.audio) < 315 * 4 * 5 {
                (self.api.SDL_QueueAudio)(self.audio, pcm.as_ptr().cast(), std::mem::size_of_val(pcm) as u32);
            }
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: shuts SDL down once, at the end
        unsafe { (self.api.SDL_Quit)() };
    }
}
