#include <omp.h>
// Neural Freedoom: the host program. It loads the game file and the compiled network, converts the
// player's commands (from a recording or the keyboard) into the network's input numbers, runs the
// network's layers a fixed number of times per tic, and draws the picture from the network's state.
// It never looks at game values to decide what to compute.
#include <SDL.h>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <map>
#include <sstream>
#include <string>
#include <vector>
#include "render/render.h"
#include "render/wad.h"
#include "runtime/nnet.h"

struct Layout {
  std::map<std::string, std::pair<int64_t, int64_t>> v;
  int begin = 0, setup = 1, step = 2, napps = 0, setstep = -1;
  bool load(const std::string& path) {
    std::ifstream f(path);
    if (!f) return false;
    std::string line;
    std::getline(f, line);
    if (sscanf(line.c_str(), "blocks %d %d %d napps %d setstep %d", &begin, &setup, &step, &napps, &setstep) < 5)
      setstep = step;
    while (std::getline(f, line)) {
      std::istringstream is(line);
      std::string name; int64_t off, n;
      if (is >> name >> off >> n) v[name] = {off, n};
    }
    return true;
  }
  int64_t off(const std::string& name) const {
    auto it = v.find(name);
    if (it == v.end()) { fprintf(stderr, "state variable %s missing\n", name.c_str()); exit(1); }
    return it->second.first;
  }
  int64_t n(const std::string& name) const { return v.at(name).second; }
};

struct Cmd { int fwd = 0, side = 0, turn = 0, btn = 0; };

struct Game {
  Net net;
  Layout L;
  std::vector<int> st_sprite, st_frame;
  int64_t* S = nullptr;
  int64_t g(const char* name, int i = 0) const { return S[L.off(name) + i]; }
  void set(const char* name, int64_t v, int i = 0) { S[L.off(name) + i] = v; }

  bool load(const std::string& prefix) {
    if (!net.load(prefix + ".nnet")) { fprintf(stderr, "can't load %s.nnet\n", prefix.c_str()); return false; }
    if (!L.load(prefix + ".layout")) { fprintf(stderr, "can't load %s.layout\n", prefix.c_str()); return false; }
    std::ifstream fr(prefix + ".frames");
    int ns; fr >> ns; st_sprite.resize(ns); st_frame.resize(ns);
    for (int i = 0; i < ns; i++) fr >> st_sprite[i] >> st_frame[i];
    FILE* f = fopen((prefix + ".state").c_str(), "rb");
    if (!f) return false;
    S = net.state();
    size_t got = fread(S, 8, net.state_size, f);
    fclose(f);
    if ((int64_t)got != net.state_size) { fprintf(stderr, "state file size mismatch\n"); return false; }
    return true;
  }
  int trace_apps = 0;
  void show_app(int i) {
    int sp = (int)g("sp");
    printf("app %d: sp %d pc %lld r0 %lld r1 %lld r2 %lld r3 %lld | rnd %lld spawned %lld err %lld cursor %lld rv0 %lld\n", i, sp,
           (long long)g("fr_pc", sp), (long long)g("fr_r0", sp), (long long)g("fr_r1", sp), (long long)g("fr_r2", sp),
           (long long)g("fr_r3", sp), (long long)g("rnd"), (long long)g("spawned"), (long long)g("err"),
           (long long)g("cursor"), (long long)g("rv0"));
    int pm = (int)g("p0_mo");
    if (pm >= 0) printf("      player angle %lld x %lld y %lld momx %lld momy %lld\n", (long long)g("mo_angle", pm),
                        (long long)g("mo_x", pm), (long long)g("mo_y", pm), (long long)g("mo_momx", pm), (long long)g("mo_momy", pm));
  }
  void start_level(int nsetup) {
    net.run_block(L.setup);
    if (trace_apps) show_app(-1);
    for (int i = 0; i < nsetup; i++) {
      net.run_block(L.setstep);
      if (i < trace_apps) show_app(i);
    }
  }
  int trace_tic = -1, tics_done = 0, dump_app = -1;
  int nslots() const { return (int)L.v.at("mo_used").second; }
  void tic(const Cmd& c) {
    set("p0_cmd_fwd", c.fwd); set("p0_cmd_side", c.side); set("p0_cmd_turn", c.turn); set("p0_cmd_btn", c.btn);
    tics_done++;
    if (tics_done != trace_tic) { net.run_tic(); return; }
    net.run_block(L.begin);
    for (int i = 0; i < L.napps; i++) {
      int sp = (int)g("sp");
      if (g("fr_pc", sp) == 0) break;
      if (i == dump_app) { FILE* f = fopen("build/dump.state", "wb"); fwrite(S, 8, net.state_size, f); fclose(f); }
      net.run_block(L.step);
      show_app(i);
    }
  }
  // ---- conversion of the state for the picture
  void render_state(RenderState& rs) const {
    int nsec = L.n("sec_floor"), nsd = L.n("sd_top");
    rs.floorh.resize(nsec); rs.ceilh.resize(nsec); rs.light.resize(nsec); rs.floorpic.resize(nsec); rs.ceilpic.resize(nsec);
    for (int i = 0; i < nsec; i++) {
      rs.floorh[i] = (int32_t)g("sec_floor", i); rs.ceilh[i] = (int32_t)g("sec_ceil", i);
      rs.light[i] = (int)g("sec_light", i); rs.floorpic[i] = (int)g("sec_floorpic", i); rs.ceilpic[i] = (int)g("sec_ceilpic", i);
    }
    rs.toptex.resize(nsd); rs.midtex.resize(nsd); rs.bottomtex.resize(nsd); rs.sidexoff.resize(nsd);
    for (int i = 0; i < nsd; i++) {
      rs.toptex[i] = (int)g("sd_top", i); rs.midtex[i] = (int)g("sd_mid", i); rs.bottomtex[i] = (int)g("sd_bot", i);
      rs.sidexoff[i] = (int32_t)g("sd_xoff", i);
    }
    rs.mobjs.clear();
    int nm = L.n("mo_used");
    for (int i = 0; i < nm; i++) {
      if (!g("mo_used", i)) continue;
      RMobj o;
      o.x = (int32_t)g("mo_x", i); o.y = (int32_t)g("mo_y", i); o.z = (int32_t)g("mo_z", i);
      o.angle = (uint32_t)g("mo_angle", i);
      int st = (int)g("mo_state", i);
      o.sprite = st_sprite[st]; o.frame = st_frame[st] & 0x7fff; o.fullbright = (st_frame[st] & 0x8000) != 0;
      o.flags = (uint32_t)g("mo_flags", i); o.type = (int)g("mo_type", i);
      rs.mobjs.push_back(o);
    }
    int pm = (int)g("p0_mo");
    if (pm >= 0) {
      rs.viewx = (int32_t)g("mo_x", pm); rs.viewy = (int32_t)g("mo_y", pm); rs.viewangle = (uint32_t)g("mo_angle", pm);
    }
    rs.viewz = (int32_t)g("p0_viewz");
    rs.extralight = (int)g("p0_extralight"); rs.fixedcolormap = (int)g("p0_fixedcolormap");
    for (int k = 0; k < 2; k++) {
      char a[32];
      snprintf(a, sizeof a, "p0_ps%d_state", k); int st = (int)g(a);
      rs.psp[k].active = st != 0;
      rs.psp[k].sprite = st_sprite[st]; rs.psp[k].frame = st_frame[st] & 0x7fff; rs.psp[k].fullbright = (st_frame[st] & 0x8000) != 0;
      snprintf(a, sizeof a, "p0_ps%d_sx", k); rs.psp[k].sx = (int32_t)g(a);
      snprintf(a, sizeof a, "p0_ps%d_sy", k); rs.psp[k].sy = (int32_t)g(a);
    }
    rs.leveltime = (int)g("leveltime");
    rs.health = (int)g("p0_health"); rs.armor = (int)g("p0_armor");
    static const int ammo_of[9] = {-1, 0, 1, 0, 3, 2, 2, -1, 1};
    int w = (int)g("p0_ready");
    int at = (w >= 0 && w < 9) ? ammo_of[w] : -1;
    if (at >= 0) { char a[16]; snprintf(a, sizeof a, "p0_ammo%d", at); rs.ammo = (int)g(a); } else rs.ammo = -1;
    rs.invisibility = (int)g("p0_power1");
    int arms = 0;
    for (int i = 2; i <= 7; i++) { char a[16]; snprintf(a, sizeof a, "p0_own%d", i - 1); if (g(a)) arms |= 1 << i; }
    if (g("p0_own8")) arms |= 1 << 3;
    rs.arms = arms;
  }
};

static std::vector<uint8_t> read_lump(const std::string& wadpath, const std::string& name) {
  std::vector<uint8_t> out;
  FILE* f = fopen(wadpath.c_str(), "rb");
  if (!f) return out;
  char id[4]; int32_t n, dir;
  if (fread(id, 1, 4, f) != 4 || fread(&n, 4, 1, f) != 1 || fread(&dir, 4, 1, f) != 1) { fclose(f); return out; }
  std::vector<uint8_t> d(16 * (size_t)n);
  fseek(f, dir, SEEK_SET);
  if (fread(d.data(), 1, d.size(), f) != d.size()) { fclose(f); return out; }
  for (int i = n - 1; i >= 0; i--) {  // the last lump of that name counts
    int32_t pos, size; memcpy(&pos, &d[16 * i], 4); memcpy(&size, &d[16 * i + 4], 4);
    char nm[9] = {0}; memcpy(nm, &d[16 * i + 8], 8);
    if (strcasecmp(nm, name.c_str()) == 0) {
      out.resize(size); fseek(f, pos, SEEK_SET);
      if (fread(out.data(), 1, size, f) != (size_t)size) out.clear();
      break;
    }
  }
  fclose(f);
  return out;
}

struct Demo {
  std::vector<uint8_t> d;
  size_t pos = 13;
  int skill = 2, episode = 1, map = 1, deathmatch = 0, respawn = 0, fast = 0, nomonsters = 0, player = 0;
  int ingame[4] = {0, 0, 0, 0};
  bool parse(std::vector<uint8_t> data) {
    d = std::move(data);
    if (d.size() < 13) return false;
    if (d[0] != 109) { fprintf(stderr, "demo is from version %d, expected 109\n", d[0]); exit(1); }
    skill = d[1]; episode = d[2]; map = d[3]; deathmatch = d[4]; respawn = d[5]; fast = d[6]; nomonsters = d[7];
    player = d[8];
    for (int i = 0; i < 4; i++) ingame[i] = d[9 + i];
    return true;
  }
  bool next(Cmd& c) {  // player 0 only (single player recordings)
    int np = ingame[0] + ingame[1] + ingame[2] + ingame[3];
    if (pos >= d.size() || d[pos] == 0x80 || pos + 4 * np > d.size()) return false;
    c.fwd = (int8_t)d[pos]; c.side = (int8_t)d[pos + 1]; c.turn = (int16_t)(d[pos + 2] << 8); c.btn = d[pos + 3];
    pos += 4 * np;
    return true;
  }
};

int main(int argc, char** argv) {
  // 16 threads unless OMP_NUM_THREADS says otherwise (more threads only add synchronization cost)
  if (!getenv("OMP_NUM_THREADS")) omp_set_num_threads(std::min(16, omp_get_num_procs()));
  std::string prefix = "build/map03", wad, demo, logpath;
  bool headless = false;
  std::string ckdir = "build/ckpt", mlogname;
  int maxtics = -1, nsetup = 1500, scale = 3, trace_apps = 0, trace_tic = -1, dump_app = -1, shots = 0, ckpt = 0, resume_tic = 0;
  std::string resume, dumpsetup;
  int rnd0 = -1;
  for (int i = 1; i < argc; i++) {
    std::string a = argv[i];
    auto next = [&]() { return i + 1 < argc ? std::string(argv[++i]) : std::string(); };
    if (a == "--net") prefix = next();
    else if (a == "--wad") wad = next();
    else if (a == "--demo") demo = next();
    else if (a == "--headless") headless = true;
    else if (a == "--tics") maxtics = atoi(next().c_str());
    else if (a == "--log") logpath = next();
    else if (a == "--setup") nsetup = atoi(next().c_str());
    else if (a == "--rnd0") rnd0 = atoi(next().c_str());
    else if (a == "--dump-setup") dumpsetup = next();
    else if (a == "--scale") scale = atoi(next().c_str());
    else if (a == "--trace-apps") trace_apps = atoi(next().c_str());
    else if (a == "--trace-tic") trace_tic = atoi(next().c_str());
    else if (a == "--dump-app") dump_app = atoi(next().c_str());
    else if (a == "--shots") shots = atoi(next().c_str());
    else if (a == "--checkpoint") ckpt = atoi(next().c_str());
    else if (a == "--ckpt-dir") ckdir = next();
    else if (a == "--mlog") mlogname = next();
    else if (a == "--resume") { resume = next(); resume_tic = atoi(next().c_str()); }
    else { fprintf(stderr, "unknown option %s\n", a.c_str()); return 1; }
  }
  if (wad.empty()) {
    const char* h = getenv("HOME");
    wad = std::string(h ? h : ".") + "/spec/iwads/freedoom2.wad";
  }
  Game G;
  if (!G.load(prefix)) return 1;
  G.trace_apps = trace_apps;
  G.trace_tic = trace_tic;
  G.dump_app = dump_app;
  Demo D;
  bool playing = false;
  if (!demo.empty()) {
    std::vector<uint8_t> data = read_lump(wad, demo);
    if (data.empty()) {  // a file name
      FILE* f = fopen(demo.c_str(), "rb");
      if (f) { fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET); data.resize(n);
               if (fread(data.data(), 1, n, f) != (size_t)n) data.clear(); fclose(f); }
    }
    if (!D.parse(data)) { fprintf(stderr, "can't read recording %s\n", demo.c_str()); return 1; }
    playing = true;
    // the recording's start values are input numbers of the network
    G.set("skill", D.skill); G.set("respawnmon", D.skill == 4 || D.respawn); G.set("fastmon", D.skill == 4 || D.fast);
    G.set("nomonsters", D.nomonsters);
    printf("recording %s: skill %d, map %d, players %d%d%d%d\n", demo.c_str(), D.skill + 1, D.map, D.ingame[0],
           D.ingame[1], D.ingame[2], D.ingame[3]);
  }
  FILE* logf = logpath.empty() ? nullptr : fopen(logpath.c_str(), "w");
  FILE* mlog = mlogname.empty() ? nullptr : fopen(mlogname.c_str(), "w");
  auto t0 = std::chrono::steady_clock::now();
  if (rnd0 >= 0) G.set("rnd", rnd0);
  if (resume.empty()) {
    G.start_level(nsetup);
    if (!dumpsetup.empty()) {   // the state right after the level start (used by the compiler for level restarts)
      FILE* f = fopen(dumpsetup.c_str(), "wb");
      fwrite(G.S, 8, G.net.state_size, f); fclose(f);
      return 0;
    }
  } else {
    FILE* f = fopen(resume.c_str(), "rb");
    if (!f || fread(G.S, 8, G.net.state_size, f) != (size_t)G.net.state_size) { fprintf(stderr, "can't read %s\n", resume.c_str()); return 1; }
    fclose(f);
    Cmd skip;
    for (int i = 0; i < resume_tic; i++) D.next(skip);
  }
  double tsetup = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
  long long nobj = 0;
  for (int i = 0; i < G.nslots(); i++) nobj += G.g("mo_used", i);
  printf("level started (%d applications, %.2fs): %lld objects, err %lld\n", nsetup, tsetup, nobj, (long long)G.g("err"));

  Renderer R;
  SDL_Window* win = nullptr; SDL_Renderer* ren = nullptr; SDL_Texture* tex = nullptr;
  std::vector<uint8_t> screen(320 * 200);
  std::vector<uint32_t> rgba(320 * 200);
  if (!headless || shots) {
    std::string mapname = "MAP03";
    for (auto& kv : G.L.v) (void)kv;
    {
      std::ifstream jf(prefix + ".nnet.json"); std::stringstream ss; ss << jf.rdbuf(); std::string js = ss.str();
      size_t p = js.find("\"map\"");
      if (p != std::string::npos) { size_t q = js.find('"', js.find(':', p) + 1); mapname = js.substr(q + 1, js.find('"', q + 1) - q - 1); }
    }
    if (!R.init(wad, mapname)) { fprintf(stderr, "renderer init failed\n"); return 1; }
  }
  if (!headless) {
    if (SDL_Init(SDL_INIT_VIDEO) != 0) { fprintf(stderr, "SDL: %s\n", SDL_GetError()); return 1; }
    win = SDL_CreateWindow("Neural Freedoom", SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, 320 * scale, 240 * scale,
                           SDL_WINDOW_RESIZABLE);
    ren = SDL_CreateRenderer(win, -1, 0);
    SDL_RenderSetLogicalSize(ren, 320, 240);
    tex = SDL_CreateTexture(ren, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, 320, 200);
  }
  int tic = resume_tic;
  bool quit = false;
  const Uint8* keys = headless ? nullptr : SDL_GetKeyboardState(nullptr);
  int turnheld = 0;
  double tnet = 0;
  auto tstart = std::chrono::steady_clock::now();
  auto last_report = tstart;
  int last_tic = 0;
  while (!quit && (maxtics < 0 || tic < maxtics)) {
    Cmd c;
    if (!headless) {
      SDL_Event e;
      while (SDL_PollEvent(&e)) {
        if (e.type == SDL_QUIT) quit = true;
        if (e.type == SDL_KEYDOWN && e.key.keysym.sym == SDLK_ESCAPE) quit = true;
      }
    }
    if (playing) {
      if (!D.next(c)) { printf("recording ended at tic %d\n", tic); break; }
    } else if (keys) {
      // chapter 01 §2.5: speeds for walking/running, slow turning at first
      bool run = keys[SDL_SCANCODE_LSHIFT] || keys[SDL_SCANCODE_RSHIFT];
      bool strafe = keys[SDL_SCANCODE_LALT] || keys[SDL_SCANCODE_RALT];
      int fwdspd = run ? 50 : 25, sidespd = run ? 40 : 24;
      bool left = keys[SDL_SCANCODE_LEFT], right = keys[SDL_SCANCODE_RIGHT];
      turnheld = (left || right) ? turnheld + 1 : 0;
      int turnspd = turnheld < 6 ? 320 : (run ? 1280 : 640);
      if (strafe) { if (right) c.side += sidespd; if (left) c.side -= sidespd; }
      else { if (right) c.turn -= turnspd; if (left) c.turn += turnspd; }
      if (keys[SDL_SCANCODE_UP] || keys[SDL_SCANCODE_W]) c.fwd += fwdspd;
      if (keys[SDL_SCANCODE_DOWN] || keys[SDL_SCANCODE_S]) c.fwd -= fwdspd;
      if (keys[SDL_SCANCODE_A]) c.side -= sidespd;
      if (keys[SDL_SCANCODE_D]) c.side += sidespd;
      if (keys[SDL_SCANCODE_LCTRL] || keys[SDL_SCANCODE_RCTRL]) c.btn |= 1;
      if (keys[SDL_SCANCODE_SPACE] || keys[SDL_SCANCODE_E]) c.btn |= 2;
      for (int k = 1; k <= 7; k++)
        if (keys[SDL_SCANCODE_1 + k - 1]) { c.btn |= 4 | ((k - 1) << 3); break; }
    }
    auto ta = std::chrono::steady_clock::now();
    G.tic(c);
    tnet += std::chrono::duration<double>(std::chrono::steady_clock::now() - ta).count();
    tic++;
    if (logf) {
      int pm = (int)G.g("p0_mo");
      fprintf(logf, "%d psp %lld %lld %lld | ", tic, (long long)G.g("p0_ps0_state"), (long long)G.g("p0_ps0_sx"), (long long)G.g("p0_ps0_sy"));
      fprintf(logf, "%d apps %lld err %lld rnd %lld x %lld y %lld z %lld ang %lld hp %lld ready %lld kills %lld nt %lld exit %lld\n",
              tic, (long long)G.g("apps"), (long long)G.g("err"), (long long)G.g("rnd"),
              pm >= 0 ? (long long)G.g("mo_x", pm) : 0LL, pm >= 0 ? (long long)G.g("mo_y", pm) : 0LL,
              pm >= 0 ? (long long)G.g("mo_z", pm) : 0LL, pm >= 0 ? (long long)G.g("mo_angle", pm) : 0LL,
              (long long)G.g("p0_health"), (long long)G.g("p0_ready"), (long long)G.g("p0_kills"),
              (long long)G.g("stat_nontrivial"), (long long)G.g("exitlevel"));
      fflush(logf);
    }
    if (mlog) {   // monsters (flag "counts as a kill") that are alive: slot x y health
      fprintf(mlog, "%d", tic);
      int nm = G.L.n("mo_used");
      for (int i = 0; i < nm; i++)
        if (G.g("mo_used", i) && (G.g("mo_flags", i) & 0x400000) && G.g("mo_health", i) > 0)
          fprintf(mlog, " %d %lld %lld %lld", i, (long long)G.g("mo_x", i) >> 16, (long long)G.g("mo_y", i) >> 16, (long long)G.g("mo_health", i));
      fprintf(mlog, "\n"); fflush(mlog);
    }
    if (G.g("exitlevel")) { printf("level exit at tic %d\n", tic); }
    if (shots && tic % shots == 0) {
      RenderState rs;
      G.render_state(rs);
      R.draw(rs, screen.data());
      R.to_rgba(screen.data(), rgba.data(), 0);
      char fn[64]; snprintf(fn, sizeof fn, "build/shots/t%05d.ppm", tic);
      FILE* f = fopen(fn, "wb");
      if (f) {
        fprintf(f, "P6 320 200 255\n");
        for (uint32_t px : rgba) { uint8_t c3[3] = {(uint8_t)(px >> 16), (uint8_t)(px >> 8), (uint8_t)px}; fwrite(c3, 1, 3, f); }
        fclose(f);
      }
    }
    if (ckpt && tic % ckpt == 0) {
      char fn[512]; snprintf(fn, sizeof fn, "%s/t%05d.state", ckdir.c_str(), tic);
      FILE* f = fopen(fn, "wb");
      if (f) { fwrite(G.S, 8, G.net.state_size, f); fclose(f); }
    }
    if (!headless) {
      RenderState rs;
      G.render_state(rs);
      R.draw(rs, screen.data());
      R.to_rgba(screen.data(), rgba.data(), 0);
      SDL_UpdateTexture(tex, nullptr, rgba.data(), 320 * 4);
      SDL_RenderClear(ren);
      SDL_Rect dst = {0, 20, 320, 200};
      SDL_RenderCopy(ren, tex, nullptr, &dst);
      SDL_RenderPresent(ren);
    }
    auto now = std::chrono::steady_clock::now();
    double dt = std::chrono::duration<double>(now - last_report).count();
    if (dt >= 2.0) {
      double tps = (tic - last_tic) / dt;
      printf("tic %d: %.2f tics/s (network %.1f ms/tic), applications used %lld, err %lld\n", tic, tps,
             1000 * tnet / (tic - resume_tic), (long long)G.g("apps"), (long long)G.g("err"));
      fflush(stdout);
      if (win) { char title[128]; snprintf(title, sizeof title, "Neural Freedoom - %.1f tics/s", tps); SDL_SetWindowTitle(win, title); }
      last_report = now; last_tic = tic;
    }
  }
  double total = std::chrono::duration<double>(std::chrono::steady_clock::now() - tstart).count();
  G.net.run_block(G.L.begin);  // updates the statistics of the last tic (the next tic would do the same)
  printf("most applications used in one tic: %lld of %d; err %lld\n", (long long)G.g("stat_maxapps"), G.L.napps,
         (long long)G.g("err"));
  printf("%d tics in %.1fs: %.2f tics/s (network alone %.2f tics/s)\n", tic - resume_tic, total, (tic - resume_tic) / total, (tic - resume_tic) / tnet);
  if (logf) fclose(logf);
  if (win) { SDL_DestroyTexture(tex); SDL_DestroyRenderer(ren); SDL_DestroyWindow(win); SDL_Quit(); }
  return 0;
}
