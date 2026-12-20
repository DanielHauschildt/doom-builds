// main.cpp -- Verilator harness for the Hellcore circuit.  It only: gives the clock, loads the game
// file named on the command line into the external memory model, passes keys in, and shows the
// picture (and plays the sound) in an SDL2 window.  No game logic here.  GPLv2.
#include "Vhellcore.h"
#include "verilated.h"
#include <SDL.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#include <deque>
#include <string>
#include <chrono>


// test-only: the same state hash as the C reference model (src/model/main.c), read from the memory
// model after each tic, to compare the circuit with the model tic by tic.

#define SECP(i)  (SECTORS_BASE + ((i) << SEC_SHIFT))
#define PLAYERP(i) (PLAYERS_BASE + (i) * PLAYER_SIZE)
#include "layout_c.h"
static int hdump;
static uint32_t hmix(uint32_t h, uint32_t w) { if (hdump) fprintf(stderr, "%08x\n", w); return (h ^ w) * 16777619u; }
static uint32_t state_hash(const std::vector<uint32_t> &M, int gamestate, int numsectors) {
    uint32_t h = 2166136261u;
    static const int mf[] = { MO_X, MO_Y, MO_Z, MO_MOMX, MO_MOMY, MO_MOMZ, MO_ANGLE, MO_STATE, MO_HEALTH, MO_FLAGS, MO_TICS };
    if (gamestate <= 2) {
        for (uint32_t th = M[THCAP + TH_NEXT]; th != (uint32_t)THCAP && th; th = M[th + TH_NEXT]) {
            if (M[th + TH_KIND] != TK_MOBJ) continue;
            if (hdump) fprintf(stderr, "mobj @%d type %d\n", th, M[th + MO_TYPE]);
            for (unsigned i = 0; i < sizeof mf / sizeof mf[0]; i++) h = hmix(h, M[th + mf[i]]);
        }
        for (int s = 0; s < numsectors; s++) {
            uint32_t sec = SECP(s);
            h = hmix(h, M[sec + SEC_FLOORH]); h = hmix(h, M[sec + SEC_CEILH]);
            h = hmix(h, M[sec + SEC_LIGHT]); h = hmix(h, M[sec + SEC_SPECIAL]);
        }
    }
    for (int p = 0; p < 4; p++) for (int i = 0; i < PLAYER_SIZE; i++) h = hmix(h, M[PLAYERP(p) + i]);
    return h;
}

// SDL scancode -> keyboard numbers of the spec (ch 01 §8.1)
static int map_key(SDL_Scancode s) {
    switch (s) {
    case SDL_SCANCODE_ESCAPE: return 1;
    case SDL_SCANCODE_1: return 2; case SDL_SCANCODE_2: return 3; case SDL_SCANCODE_3: return 4;
    case SDL_SCANCODE_4: return 5; case SDL_SCANCODE_5: return 6; case SDL_SCANCODE_6: return 7;
    case SDL_SCANCODE_7: return 8; case SDL_SCANCODE_8: return 9; case SDL_SCANCODE_9: return 10;
    case SDL_SCANCODE_0: return 11; case SDL_SCANCODE_MINUS: return 12; case SDL_SCANCODE_EQUALS: return 13;
    case SDL_SCANCODE_BACKSPACE: return 14; case SDL_SCANCODE_TAB: return 15;
    case SDL_SCANCODE_Q: return 16; case SDL_SCANCODE_W: return 17; case SDL_SCANCODE_E: return 18;
    case SDL_SCANCODE_R: return 19; case SDL_SCANCODE_T: return 20; case SDL_SCANCODE_Y: return 21;
    case SDL_SCANCODE_U: return 22; case SDL_SCANCODE_I: return 23; case SDL_SCANCODE_O: return 24;
    case SDL_SCANCODE_P: return 25; case SDL_SCANCODE_LEFTBRACKET: return 26; case SDL_SCANCODE_RIGHTBRACKET: return 27;
    case SDL_SCANCODE_RETURN: return 28; case SDL_SCANCODE_LCTRL: case SDL_SCANCODE_RCTRL: return 29;
    case SDL_SCANCODE_A: return 30; case SDL_SCANCODE_S: return 31; case SDL_SCANCODE_D: return 32;
    case SDL_SCANCODE_F: return 33; case SDL_SCANCODE_G: return 34; case SDL_SCANCODE_H: return 35;
    case SDL_SCANCODE_J: return 36; case SDL_SCANCODE_K: return 37; case SDL_SCANCODE_L: return 38;
    case SDL_SCANCODE_SEMICOLON: return 39; case SDL_SCANCODE_APOSTROPHE: return 40; case SDL_SCANCODE_GRAVE: return 41;
    case SDL_SCANCODE_LSHIFT: case SDL_SCANCODE_RSHIFT: return 54; case SDL_SCANCODE_BACKSLASH: return 43;
    case SDL_SCANCODE_Z: return 44; case SDL_SCANCODE_X: return 45; case SDL_SCANCODE_C: return 46;
    case SDL_SCANCODE_V: return 47; case SDL_SCANCODE_B: return 48; case SDL_SCANCODE_N: return 49;
    case SDL_SCANCODE_M: return 50; case SDL_SCANCODE_COMMA: return 51; case SDL_SCANCODE_PERIOD: return 52;
    case SDL_SCANCODE_SLASH: return 53; case SDL_SCANCODE_KP_MULTIPLY: return 55;
    case SDL_SCANCODE_LALT: case SDL_SCANCODE_RALT: return 56; case SDL_SCANCODE_SPACE: return 57;
    case SDL_SCANCODE_CAPSLOCK: return 58;
    case SDL_SCANCODE_F1: return 59; case SDL_SCANCODE_F2: return 60; case SDL_SCANCODE_F3: return 61;
    case SDL_SCANCODE_F4: return 62; case SDL_SCANCODE_F5: return 63; case SDL_SCANCODE_F6: return 64;
    case SDL_SCANCODE_F7: return 65; case SDL_SCANCODE_F8: return 66; case SDL_SCANCODE_F9: return 67;
    case SDL_SCANCODE_F10: return 68; case SDL_SCANCODE_PAUSE: return 69; case SDL_SCANCODE_SCROLLLOCK: return 70;
    case SDL_SCANCODE_HOME: return 71; case SDL_SCANCODE_UP: return 72; case SDL_SCANCODE_PAGEUP: return 73;
    case SDL_SCANCODE_KP_MINUS: return 74; case SDL_SCANCODE_LEFT: return 75; case SDL_SCANCODE_KP_5: return 76;
    case SDL_SCANCODE_RIGHT: return 77; case SDL_SCANCODE_KP_PLUS: return 78; case SDL_SCANCODE_END: return 79;
    case SDL_SCANCODE_DOWN: return 80; case SDL_SCANCODE_PAGEDOWN: return 81; case SDL_SCANCODE_INSERT: return 82;
    case SDL_SCANCODE_DELETE: return 83; case SDL_SCANCODE_F11: return 87; case SDL_SCANCODE_F12: return 88;
    case SDL_SCANCODE_PRINTSCREEN: return 126;
    default: return -1;
    }
}

int main(int argc, char **argv) {
    Verilated::commandArgs(argc, argv);
    const char *keyscript = nullptr;
    const char *wavpath = nullptr;
    const char *wad = nullptr, *shotdir = nullptr; long maxcycles = -1; bool headless = false, hash = false; int scale = 3; int shotevery = 64; long shotfrom = 0;
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "-iwad") && i + 1 < argc) wad = argv[++i];
        else if (!strcmp(argv[i], "-cycles") && i + 1 < argc) maxcycles = atol(argv[++i]);
        else if (!strcmp(argv[i], "-headless")) headless = true;
        else if (!strcmp(argv[i], "-hash")) hash = true;
        else if (!strcmp(argv[i], "-shots") && i + 1 < argc) shotdir = argv[++i];
        else if (!strcmp(argv[i], "-shotevery") && i + 1 < argc) shotevery = atoi(argv[++i]);   // video frames between shots (default 64)
        else if (!strcmp(argv[i], "-shotfrom") && i + 1 < argc) shotfrom = atol(argv[++i]);    // no shots before this cycle
        else if (!strcmp(argv[i], "-scale") && i + 1 < argc) scale = atoi(argv[++i]);
        else if (!strcmp(argv[i], "-wav") && i + 1 < argc) wavpath = argv[++i];         // write the sound output to a WAV file
        else if (!strcmp(argv[i], "-keys") && i + 1 < argc) keyscript = argv[++i];   // "cycle:key:down,..." key events at given cycles
    }
    if (!wad) { fprintf(stderr, "usage: %s -iwad <file.wad> [-headless] [-cycles N] [-shots dir]\n", argv[0]); return 2; }
    std::vector<uint32_t> mem(XM_WORDS, 0);
    FILE *f = fopen(wad, "rb"); if (!f) { perror(wad); return 1; }
    size_t n = fread(mem.data(), 1, (size_t)XM_WORDS * 2, f); fclose(f);
    fprintf(stderr, "loaded %zu bytes of %s\n", n, wad);

    SDL_AudioDeviceID adev = 0; std::vector<int16_t> aud, wavbuf;
    SDL_Window *win = nullptr; SDL_Renderer *ren = nullptr; SDL_Texture *tex = nullptr;
    if (!headless) {
        if (SDL_Init(SDL_INIT_VIDEO) != 0) { fprintf(stderr, "SDL: %s\n", SDL_GetError()); return 1; }
        if (SDL_InitSubSystem(SDL_INIT_AUDIO) == 0) {   // sound: the circuit's samples are queued as they come
            SDL_AudioSpec want = {}, have; want.freq = 11025; want.format = AUDIO_S16SYS; want.channels = 2; want.samples = 512;
            adev = SDL_OpenAudioDevice(nullptr, 0, &want, &have, 0);
            if (adev) SDL_PauseAudioDevice(adev, 0);
        }
        win = SDL_CreateWindow("Hellcore (Verilator)", SDL_WINDOWPOS_UNDEFINED, SDL_WINDOWPOS_UNDEFINED, 320 * scale, 240 * scale, 0);
        ren = SDL_CreateRenderer(win, -1, 0);
        tex = SDL_CreateTexture(ren, SDL_PIXELFORMAT_RGB24, SDL_TEXTUREACCESS_STREAMING, 320, 200);
    }
    std::vector<uint8_t> frame(320 * 200 * 3, 0);
    std::deque<std::pair<int, int>> keyq;

    Vhellcore *top = new Vhellcore;
    top->clk = 0; top->rst = 1; top->xm_ack = 0; top->kb_valid = 0;
    long cyc = 0; int px = 0, vframes = 0, shots = 0; bool prev_vs = false; bool quit = false;
    auto t0 = std::chrono::steady_clock::now();
    uint8_t last_err = 0, last_rerr = 0; uint32_t last_tic = 0;
    while (!quit && (maxcycles < 0 || cyc < maxcycles)) {
        if (cyc == 10) top->rst = 0;
        // keyboard: one event per cycle
        top->kb_valid = 0;
        while (keyscript && *keyscript && atol(keyscript) <= cyc) {     // scripted key events (input only)
            long c; int k, d; if (sscanf(keyscript, "%ld:%d:%d", &c, &k, &d) != 3) { keyscript = nullptr; break; }
            keyq.push_back({k, d}); keyscript = strchr(keyscript, ','); if (keyscript) keyscript++;
        }
        if (!keyq.empty()) { top->kb_valid = 1; top->kb_code = keyq.front().first; top->kb_down = keyq.front().second; keyq.pop_front(); }
        top->clk = 1; top->eval();
        // memory model: a request presented now completes at the next clock edge
        top->xm_ack = 0;
        if (top->xm_req) {
            uint32_t a = top->xm_addr;
            if (top->xm_we) {
                uint32_t m = 0; for (int b = 0; b < 4; b++) if (top->xm_be & (1 << b)) m |= 0xffu << (8 * b);
                mem[a] = (mem[a] & ~m) | (top->xm_wdata & m);
            } else top->xm_rdata = mem[a];
            top->xm_ack = 1;
        }
        // video capture
        if (top->vid_de) { if (px < 64000) { frame[px * 3] = top->vid_r; frame[px * 3 + 1] = top->vid_g; frame[px * 3 + 2] = top->vid_b; } px++; }
        if (top->vid_vs && !prev_vs) {
            vframes++; px = 0;
            if (!headless && (vframes % 8) == 0) {
                SDL_UpdateTexture(tex, nullptr, frame.data(), 320 * 3);
                SDL_RenderClear(ren); SDL_RenderCopy(ren, tex, nullptr, nullptr); SDL_RenderPresent(ren);
                SDL_Event ev;
                while (SDL_PollEvent(&ev)) {
                    if (ev.type == SDL_QUIT) quit = true;
                    else if ((ev.type == SDL_KEYDOWN && !ev.key.repeat) || ev.type == SDL_KEYUP) {
                        int k = map_key(ev.key.keysym.scancode);
                        if (k >= 0) keyq.push_back({k, ev.type == SDL_KEYDOWN});
                    }
                }
            }
            if (shotdir && (vframes % shotevery) == 0 && cyc >= shotfrom) {
                char p[512]; snprintf(p, sizeof p, "%s/shot%05d.ppm", shotdir, shots++);
                FILE *o = fopen(p, "wb"); if (o) { fprintf(o, "P6 320 200 255\n"); fwrite(frame.data(), 1, frame.size(), o); fclose(o); }
            }
        }
        prev_vs = top->vid_vs;
        if (top->aud_valid) {   // sound samples (mixed by the circuit)
            int16_t l = (int16_t)top->aud_l, r = (int16_t)top->aud_r;
            if (wavpath) { wavbuf.push_back(l); wavbuf.push_back(r); }
            if (adev) { aud.push_back(l); aud.push_back(r); if (aud.size() >= 1024) { SDL_QueueAudio(adev, aud.data(), aud.size() * 2); aud.clear(); } }
        }
        top->clk = 0; top->eval();
        cyc++;
        if (hash && top->dbg_gametic != last_tic) {
            last_tic = top->dbg_gametic;
            printf("%u %u %u %08x\n", top->dbg_gametic, top->dbg_leveltime, top->dbg_prnd, state_hash(mem, top->dbg_gamestate, top->dbg_numsectors));
            if (getenv("HDUMP") && (int)top->dbg_gametic == atoi(getenv("HDUMP"))) { hdump = 1; state_hash(mem, top->dbg_gamestate, top->dbg_numsectors); hdump = 0; }
            fflush(stdout);
        }
        if (top->r_err != last_rerr) { last_rerr = top->r_err; fprintf(stderr, "cycle %ld: renderer err %02x\n", cyc, last_rerr); }
        if (top->err_code != last_err) { last_err = top->err_code; fprintf(stderr, "cycle %ld: err_code %02x\n", cyc, last_err); }
        if ((cyc & 0xFFFFF) == 0) {
            double s = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
            fprintf(stderr, "cycle %ld (%.2f Mcyc/s) gametic %u\n", cyc, cyc / s / 1e6, top->dbg_gametic);
        }
    }
    double s = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
    fprintf(stderr, "done: %ld cycles in %.1f s (%.2f Mcycles/s)\n", cyc, s, cyc / s / 1e6);
    if (shotdir) {
        char p[512]; snprintf(p, sizeof p, "%s/last.ppm", shotdir);
        FILE *o = fopen(p, "wb"); if (o) { fprintf(o, "P6 320 200 255\n"); fwrite(frame.data(), 1, frame.size(), o); fclose(o); }
    }
    if (wavpath) {   // 16-bit stereo PCM, 11025 samples per second
        FILE *o = fopen(wavpath, "wb");
        if (o) {
            uint32_t db = wavbuf.size() * 2, rate = 11025, br = rate * 4, v32; uint16_t v16;
            fwrite("RIFF", 1, 4, o); v32 = 36 + db; fwrite(&v32, 4, 1, o); fwrite("WAVEfmt ", 1, 8, o);
            v32 = 16; fwrite(&v32, 4, 1, o); v16 = 1; fwrite(&v16, 2, 1, o); v16 = 2; fwrite(&v16, 2, 1, o);
            fwrite(&rate, 4, 1, o); fwrite(&br, 4, 1, o); v16 = 4; fwrite(&v16, 2, 1, o); v16 = 16; fwrite(&v16, 2, 1, o);
            fwrite("data", 1, 4, o); fwrite(&db, 4, 1, o); fwrite(wavbuf.data(), 2, wavbuf.size(), o); fclose(o);
            fprintf(stderr, "wrote %zu sound samples to %s\n", wavbuf.size() / 2, wavpath);
        }
    }
    top->final();
    delete top;
    return 0;
}
