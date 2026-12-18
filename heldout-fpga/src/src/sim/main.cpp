// Simulation harness. It only: gives the clock, loads the game file and the table image into the
// memory model, passes keys and a 35 Hz tick in, and shows the picture / plays the sound output.
#include "Vfreedoom_top.h"
#include "verilated.h"
#include <SDL2/SDL.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <vector>
#include <string>
#include <chrono>
#include <algorithm>


// minimal PNG writer (stored deflate blocks) for test pictures
static uint32_t crc_table[256];
static uint32_t crc32b(const uint8_t *b, size_t n, uint32_t c = 0xffffffffu) {
  if (!crc_table[1]) for (uint32_t i = 0; i < 256; i++) { uint32_t v = i; for (int k = 0; k < 8; k++) v = (v & 1) ? 0xedb88320u ^ (v >> 1) : v >> 1; crc_table[i] = v; }
  for (size_t i = 0; i < n; i++) c = crc_table[(c ^ b[i]) & 0xff] ^ (c >> 8);
  return c;
}
static void put32(std::vector<uint8_t> &v, uint32_t x) { v.push_back(x >> 24); v.push_back(x >> 16); v.push_back(x >> 8); v.push_back(x); }
static void chunk(FILE *f, const char *t, const std::vector<uint8_t> &d) {
  std::vector<uint8_t> c; put32(c, d.size()); c.insert(c.end(), t, t + 4); c.insert(c.end(), d.begin(), d.end());
  put32(c, crc32b(c.data() + 4, c.size() - 4) ^ 0xffffffffu); fwrite(c.data(), 1, c.size(), f);
}
static void write_png(const char *fn, const std::vector<uint32_t> &px, int w, int h) {
  FILE *f = fopen(fn, "wb"); if (!f) return;
  static const uint8_t sig[8] = {137, 80, 78, 71, 13, 10, 26, 10}; fwrite(sig, 1, 8, f);
  std::vector<uint8_t> ih; put32(ih, w); put32(ih, h); ih.push_back(8); ih.push_back(2); ih.push_back(0); ih.push_back(0); ih.push_back(0);
  chunk(f, "IHDR", ih);
  std::vector<uint8_t> raw;
  for (int y = 0; y < h; y++) { raw.push_back(0); for (int x = 0; x < w; x++) { uint32_t c = px[y * w + x]; raw.push_back(c >> 16); raw.push_back(c >> 8); raw.push_back(c); } }
  std::vector<uint8_t> z; z.push_back(0x78); z.push_back(0x01);
  uint32_t a = 1, b = 0; for (uint8_t c : raw) { a = (a + c) % 65521; b = (b + a) % 65521; }
  for (size_t p = 0; p < raw.size(); p += 65535) { size_t n = std::min<size_t>(65535, raw.size() - p);
    z.push_back(p + n == raw.size()); z.push_back(n & 0xff); z.push_back(n >> 8); z.push_back(~n & 0xff); z.push_back((~n >> 8) & 0xff);
    z.insert(z.end(), raw.begin() + p, raw.begin() + p + n); }
  put32(z, (b << 16) | a);
  chunk(f, "IDAT", z); chunk(f, "IEND", {}); fclose(f);
}

static const size_t MEMSIZE = 128u << 20;
static uint8_t *mem;

static bool load(const char *path, size_t at) {
  FILE *f = fopen(path, "rb");
  if (!f) { fprintf(stderr, "cannot open %s\n", path); return false; }
  size_t n = fread(mem + at, 1, MEMSIZE - at, f);
  fclose(f);
  fprintf(stderr, "loaded %s: %zu bytes at 0x%zx\n", path, n, at);
  return true;
}

static int sdl_to_key(SDL_Keycode k) {
  switch (k) {
    case SDLK_RIGHT: return 0xae; case SDLK_LEFT: return 0xac; case SDLK_UP: return 0xad; case SDLK_DOWN: return 0xaf;
    case SDLK_ESCAPE: return 27; case SDLK_RETURN: return 13; case SDLK_TAB: return 9;
    case SDLK_BACKSPACE: return 127; case SDLK_PAUSE: return 0xff;
    case SDLK_F1: return 0x80+0x3b; case SDLK_F2: return 0x80+0x3c; case SDLK_F3: return 0x80+0x3d; case SDLK_F4: return 0x80+0x3e;
    case SDLK_F5: return 0x80+0x3f; case SDLK_F6: return 0x80+0x40; case SDLK_F7: return 0x80+0x41; case SDLK_F8: return 0x80+0x42;
    case SDLK_F9: return 0x80+0x43; case SDLK_F10: return 0x80+0x44; case SDLK_F11: return 0x80+0x57; case SDLK_F12: return 0x80+0x58;
    case SDLK_LSHIFT: case SDLK_RSHIFT: return 0x80+0x36;
    case SDLK_LCTRL: case SDLK_RCTRL: return 0x80+0x1d;
    case SDLK_LALT: case SDLK_RALT: return 0x80+0x38;
    default: if (k >= 32 && k < 127) return (int)k; return -1;
  }
}

int main(int argc, char **argv) {
  Verilated::commandArgs(argc, argv);
  const char *wad = "freedoom2.wad", *tables = "tables.bin", *shotdir = nullptr;
  int playdemo = 0, timedemo = 0, nodraw = 0, warp = 0, skill = 2, episode = 1, map = 1, headless = 0, scale = 3;
  long long maxcycles = -1, ticcycles = 0; int maxframes = -1;
  for (int i = 1; i < argc; i++) {
    std::string a = argv[i];
    if (a == "-iwad" && i + 1 < argc) wad = argv[++i];
    else if (a == "-tables" && i + 1 < argc) tables = argv[++i];
    else if (a == "-playdemo" && i + 1 < argc) playdemo = atoi(argv[++i]);
    else if (a == "-timedemo" && i + 1 < argc) { playdemo = atoi(argv[++i]); timedemo = 1; }
    else if (a == "-nodraw") nodraw = 1;
    else if (a == "-warp" && i + 1 < argc) { warp = 1; map = atoi(argv[++i]); }
    else if (a == "-episode" && i + 1 < argc) episode = atoi(argv[++i]);
    else if (a == "-skill" && i + 1 < argc) skill = atoi(argv[++i]) - 1;
    else if (a == "-headless") headless = 1;
    else if (a == "-maxcycles" && i + 1 < argc) maxcycles = atoll(argv[++i]);
    else if (a == "-maxframes" && i + 1 < argc) maxframes = atoi(argv[++i]);
    else if (a == "-ticcycles" && i + 1 < argc) ticcycles = atoll(argv[++i]); // tick from simulated time
    else if (a == "-shots" && i + 1 < argc) shotdir = argv[++i];               // write every picture as PPM
    else if (a == "-scale" && i + 1 < argc) scale = atoi(argv[++i]);
  }
  mem = (uint8_t *)calloc(MEMSIZE + 16, 1);
  if (!load(wad, 0) || !load(tables, 0x2000000)) return 1;

  SDL_Window *win = nullptr; SDL_Renderer *ren = nullptr; SDL_Texture *tex = nullptr;
  SDL_AudioDeviceID adev = 0;
  if (!headless) {
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO) != 0) { fprintf(stderr, "SDL: %s\n", SDL_GetError()); headless = 1; }
  }
  if (!headless) {
    win = SDL_CreateWindow("Freedoom in gates", SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, 320 * scale, 240 * scale, 0);
    ren = SDL_CreateRenderer(win, -1, 0);
    SDL_RenderSetLogicalSize(ren, 320 * scale, 240 * scale);   // 320x200 stretched to 4:3
    tex = SDL_CreateTexture(ren, SDL_PIXELFORMAT_RGB888, SDL_TEXTUREACCESS_STREAMING, 320, 200);
    SDL_AudioSpec want{}, have{};
    want.freq = 11025; want.format = AUDIO_S16SYS; want.channels = 2; want.samples = 512;
    adev = SDL_OpenAudioDevice(nullptr, 0, &want, &have, 0);
    if (adev) SDL_PauseAudioDevice(adev, 0);
  }

  Vfreedoom_top *top = new Vfreedoom_top;
  top->cfg_playdemo = playdemo; top->cfg_timedemo = timedemo; top->cfg_nodraw = nodraw;
  top->cfg_warp = warp; top->cfg_skill = skill; top->cfg_episode = episode; top->cfg_map = map;
  top->ext_wait = 0; top->key_strobe = 0; top->tic_pulse = 0;
  top->rst = 1; top->clk = 0; top->eval();
  for (int i = 0; i < 4; i++) { top->clk = 1; top->eval(); top->clk = 0; top->eval(); }
  top->rst = 0;

  std::vector<uint32_t> frame(320 * 200);
  std::vector<int> pendingkeys;
  std::vector<int16_t> audio;
  int px = 0, frames = 0;
  long long cycles = 0;
  auto t0 = std::chrono::steady_clock::now();
  long long ticks_sent = 0;
  bool quit = false;
  uint32_t lastfps_t = SDL_GetTicks(); int lastfps_frames = 0; long long lastfps_cycles = 0;
  while (!quit && !Verilated::gotFinish()) {
    // one clock
    top->clk = 1; top->eval();
    if (top->ext_we) {
      uint64_t base = (uint64_t)top->ext_addr * 4;
      for (int b = 0; b < 8; b++) if (top->ext_be & (1 << b)) {
        if (base + b < MEMSIZE) mem[base + b] = (uint8_t)(top->ext_wdata >> (8 * b));
      }
    }
    {
      uint64_t base = (uint64_t)top->ext_addr * 4; uint64_t v = 0;
      if (base + 8 <= MEMSIZE) memcpy(&v, mem + base, 8);
      top->ext_rdata = v;
    }
    top->key_strobe = 0; top->tic_pulse = 0;
    top->clk = 0; top->eval();
    cycles++;
    if (top->vid_valid) {
      if (px < 64000) frame[px++] = top->vid_rgb;
      if (top->vid_last) {
        frames++; px = 0;
        if (shotdir) { char fn[512]; snprintf(fn, sizeof fn, "%s/f%05d.png", shotdir, frames); write_png(fn, frame, 320, 200); }
        if (tex) { SDL_UpdateTexture(tex, nullptr, frame.data(), 320 * 4); SDL_RenderClear(ren); SDL_RenderCopy(ren, tex, nullptr, nullptr); SDL_RenderPresent(ren); }
        if (maxframes >= 0 && frames >= maxframes) quit = true;
      }
    }
    if (top->snd_strobe && adev) { audio.push_back((int16_t)top->snd_l); audio.push_back((int16_t)top->snd_r);
      if (audio.size() >= 1024) { if (SDL_GetQueuedAudioSize(adev) < 44100) SDL_QueueAudio(adev, audio.data(), audio.size() * 2); audio.clear(); } }
    if (top->halted) {
      fprintf(stderr, "engine halted: code 0x%02x at gametic %u after %lld cycles\n", top->fatal_code, top->dbg_gametic, cycles);
      break;
    }
    if (maxcycles >= 0 && cycles >= maxcycles) break;
    // time base: 35 Hz either from simulated cycles or from the wall clock
    if ((cycles & 1023) == 0) {
      long long want;
      if (ticcycles > 0) want = cycles / ticcycles;
      else want = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - t0).count() * 35 / 1000;
      if (want > ticks_sent) { top->tic_pulse = 1; ticks_sent++; }
      if (!pendingkeys.empty()) { top->key_event = pendingkeys.front(); top->key_strobe = 1; pendingkeys.erase(pendingkeys.begin()); }
      if (!headless && (cycles & 0xFFFF) == 0) {
        SDL_Event e;
        while (SDL_PollEvent(&e)) {
          if (e.type == SDL_QUIT) quit = true;
          else if ((e.type == SDL_KEYDOWN && !e.key.repeat) || e.type == SDL_KEYUP) {
            int k = sdl_to_key(e.key.keysym.sym);
            if (k >= 0) pendingkeys.push_back(k | (e.type == SDL_KEYDOWN ? 0x100 : 0));
          }
        }
        uint32_t now = SDL_GetTicks();
        if (now - lastfps_t >= 5000) {
          fprintf(stderr, "%.2f frames/s, %.2f Mcycles/s, gametic %u\n", (frames - lastfps_frames) * 1000.0 / (now - lastfps_t),
                  (cycles - lastfps_cycles) / 1000.0 / (now - lastfps_t), top->dbg_gametic);
          lastfps_t = now; lastfps_frames = frames; lastfps_cycles = cycles;
        }
      }
    }
  }
  double secs = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
  fprintf(stderr, "end: %lld cycles, %d frames, gametic %u, %.1f s, %.2f Mcycles/s\n", cycles, frames, top->dbg_gametic, secs, cycles / secs / 1e6);
  top->final();
  delete top;
  return top ? 0 : 1;
}
