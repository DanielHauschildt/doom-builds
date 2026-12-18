// Renderer test: freedoom2.wad MAP03 from player 1 start, writes /tmp/rtest_*.ppm and .png
#include "render.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <map>
#include <cmath>
#include <climits>
#include <ctime>
#include <algorithm>

static std::string slurp(const std::string& p) { std::ifstream f(p); std::stringstream s; s << f.rdbuf(); return s.str(); }
static long long num_after(const std::string& s, size_t& pos, const char* key) {
  size_t k = s.find(key, pos);
  if (k == std::string::npos) return LLONG_MIN;
  k = s.find(':', k) + 1;
  while (s[k] == ' ') k++;
  pos = k;
  if (s.compare(k, 4, "null") == 0) return -1;
  if (s.compare(k, 4, "true") == 0) return 1;
  if (s.compare(k, 5, "false") == 0) return 0;
  return strtoll(&s[k], nullptr, 10);
}

static uint32_t crc_table[256];
static uint32_t crc(const uint8_t* b, size_t n, uint32_t c = 0xffffffff) {
  for (size_t i = 0; i < n; i++) c = crc_table[(c ^ b[i]) & 255] ^ (c >> 8);
  return c;
}
static void write_png(const char* fn, const uint32_t* rgba, int w, int h) {
  for (uint32_t n = 0; n < 256; n++) { uint32_t c = n; for (int k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >> 1) : c >> 1; crc_table[n] = c; }
  std::vector<uint8_t> raw;
  for (int y = 0; y < h; y++) {
    raw.push_back(0);
    for (int x = 0; x < w; x++) { uint32_t p = rgba[y * w + x]; raw.push_back(p >> 16); raw.push_back(p >> 8); raw.push_back(p); }
  }
  std::vector<uint8_t> z = {0x78, 0x01};
  uint32_t a = 1, b = 0;
  for (uint8_t c : raw) { a = (a + c) % 65521; b = (b + a) % 65521; }
  for (size_t i = 0; i < raw.size(); i += 65535) {
    size_t n = std::min<size_t>(65535, raw.size() - i);
    z.push_back(i + n == raw.size());
    z.push_back(n & 255); z.push_back(n >> 8); z.push_back(~n & 255); z.push_back((~n >> 8) & 255);
    z.insert(z.end(), raw.begin() + i, raw.begin() + i + n);
  }
  uint32_t ad = (b << 16) | a;
  for (int s = 24; s >= 0; s -= 8) z.push_back(ad >> s);
  FILE* f = fopen(fn, "wb");
  fwrite("\x89PNG\r\n\x1a\n", 1, 8, f);
  auto chunk = [&](const char* type, const std::vector<uint8_t>& d) {
    uint8_t l[4] = {(uint8_t)(d.size() >> 24), (uint8_t)(d.size() >> 16), (uint8_t)(d.size() >> 8), (uint8_t)d.size()};
    fwrite(l, 1, 4, f);
    std::vector<uint8_t> td(type, type + 4); td.insert(td.end(), d.begin(), d.end());
    fwrite(td.data(), 1, td.size(), f);
    uint32_t c = crc(td.data(), td.size()) ^ 0xffffffff;
    uint8_t cb[4] = {(uint8_t)(c >> 24), (uint8_t)(c >> 16), (uint8_t)(c >> 8), (uint8_t)c};
    fwrite(cb, 1, 4, f);
  };
  std::vector<uint8_t> ihdr = {0, 0, (uint8_t)(w >> 8), (uint8_t)w, 0, 0, (uint8_t)(h >> 8), (uint8_t)h, 8, 2, 0, 0, 0};
  chunk("IHDR", ihdr); chunk("IDAT", z); chunk("IEND", {});
  fclose(f);
}

int main(int argc, char** argv) {
  std::string wadpath = std::string(getenv("HOME")) + "/spec/iwads/freedoom2.wad";
  std::string map = argc > 1 ? argv[1] : "MAP03";
  Renderer r;
  if (!r.init(wadpath, map)) { fprintf(stderr, "init failed\n"); return 1; }
  // things.json / states.json
  std::string ts = slurp(r.datadir + "/things.json"), ss = slurp(r.datadir + "/states.json");
  struct St { int sprite, frame; bool bright; };
  std::vector<St> states;
  for (size_t p = 0;;) {
    long long sp = num_after(ss, p, "\"sprite number\"");
    if (sp == LLONG_MIN) break;
    long long fr = num_after(ss, p, "\"frame\""), br = num_after(ss, p, "\"full bright\"");
    states.push_back({(int)sp, (int)fr, br == 1});
  }
  struct Ty { int type, state; uint32_t flags; int height; };
  std::map<int, Ty> types;
  for (size_t p = 0;;) {
    long long ty = num_after(ts, p, "\"type\"");
    if (ty == LLONG_MIN) break;
    long long dn = num_after(ts, p, "\"thing number\"");
    long long h = num_after(ts, p, "\"height\"");
    long long fl = num_after(ts, p, "\"flags\"");
    long long fs = num_after(ts, p, "\"first state\"");
    size_t q = ts.find("\"state\"", p); p = q; fs = num_after(ts, p, "\"state\"");
    if (dn >= 0) types[(int)dn] = {(int)ty, (int)fs, (uint32_t)fl, (int)h};
  }
  RenderState s = r.initial_state_from_map();
  int px = 0, py = 0, pa = 0;
  for (const MapThing& t : r.things()) {
    if (t.type == 1) { px = t.x; py = t.y; pa = t.angle; }
    if ((t.type >= 1 && t.type <= 4) || t.type == 11) continue;
    if (!(t.options & 4) || (t.options & 16)) continue;
    auto it = types.find(t.type);
    if (it == types.end()) continue;
    const Ty& ty = it->second;
    const St& st = states[ty.state];
    int sec = r.sector_at(t.x << 16, t.y << 16);
    RMobj m;
    m.x = t.x << 16; m.y = t.y << 16;
    m.z = (ty.flags & 256) ? s.ceilh[sec] - ty.height : s.floorh[sec];
    m.angle = (uint32_t)(0x20000000u * (uint32_t)(t.angle / 45));
    m.sprite = st.sprite; m.frame = st.frame; m.fullbright = st.bright; m.flags = ty.flags; m.type = ty.type;
    s.mobjs.push_back(m);
  }
  if (argc > 4) { px = atoi(argv[2]); py = atoi(argv[3]); pa = atoi(argv[4]); }
  { int sc = r.sector_at(px << 16, py << 16); printf("view %d %d angle %d, %zu mobjs, sector %d floor %d ceil %d light %d\n", px, py, pa, s.mobjs.size(), sc, s.floorh[sc] >> 16, s.ceilh[sc] >> 16, s.light[sc]); }
  s.viewx = px << 16; s.viewy = py << 16;
  s.viewz = s.floorh[r.sector_at(s.viewx, s.viewy)] + 41 * 65536;
  s.extralight = 0; s.fixedcolormap = 0;
  s.psp[0] = {true, r.sprite_number("PISG"), 0, false, 1 << 16, 32 << 16};
  s.psp[1] = {false, 0, 0, false, 0, 0};
  s.arms = 4 | 8; s.leveltime = 1; s.health = 100; s.armor = 0; s.ammo = 50;
  std::vector<uint8_t> screen(320 * 200, 0);
  std::vector<uint32_t> rgba(320 * 200);
  for (int i = 0; i < 8; i++) {
    s.viewangle = (uint32_t)(0x20000000u * (uint32_t)(pa / 45)) + (uint32_t)i * 0x20000000u;
    if (i == 7) s.fixedcolormap = 32;
    r.draw(s, screen.data());
    r.to_rgba(screen.data(), rgba.data(), i == 6 ? 2 : 0);
    char fn[64];
    snprintf(fn, sizeof fn, "/tmp/rtest_%s_%d.ppm", map.c_str(), i);
    FILE* f = fopen(fn, "wb");
    fprintf(f, "P6\n320 200\n255\n");
    for (uint32_t p : rgba) { uint8_t c[3] = {(uint8_t)(p >> 16), (uint8_t)(p >> 8), (uint8_t)p}; fwrite(c, 1, 3, f); }
    fclose(f);
    snprintf(fn, sizeof fn, "/tmp/rtest_%s_%d.png", map.c_str(), i);
    write_png(fn, rgba.data(), 320, 200);
  }
  { // extra: shadowed demon and gray/brown/red players in front of the start view
    RenderState s2 = s;
    s2.fixedcolormap = getenv("RT_FIXED") ? atoi(getenv("RT_FIXED")) : 0;
    s2.viewangle = (uint32_t)(0x20000000u * (uint32_t)(pa / 45));
    double a = s2.viewangle * (3.14159265358979 / 2147483648.0);
    int sx = (int)(cos(a) * 65536), sy = (int)(sin(a) * 65536), rx = (int)(sin(a) * 65536), ry = (int)(-cos(a) * 65536);
    auto add = [&](int fwd, int side, const char* spr, uint32_t flags) {
      RMobj m{};
      m.x = s2.viewx + fwd * sx + side * rx; m.y = s2.viewy + fwd * sy + side * ry;
      m.z = s2.floorh[r.sector_at(m.x, m.y)];
      m.angle = s2.viewangle + 0x80000000u; m.sprite = r.sprite_number(spr); m.frame = 0; m.fullbright = false; m.flags = flags;
      s2.mobjs.push_back(m);
    };
    add(96, 0, "SARG", 262144);
    add(160, -60, "PLAY", 1u << 26); add(160, 0, "PLAY", 2u << 26); add(160, 60, "PLAY", 3u << 26);
    s2.psp[1] = {true, r.sprite_number("PISF"), 0, true, 1 << 16, 32 << 16};
    s2.invisibility = 0;
    for (int k = 0; k < 2; k++) {
      if (k == 1) s2.invisibility = 1000;
      r.draw(s2, screen.data());
      r.to_rgba(screen.data(), rgba.data(), 0);
      char fn[64];
      snprintf(fn, sizeof fn, "/tmp/rtest_%s_x%d.ppm", map.c_str(), k);
      FILE* f = fopen(fn, "wb");
      fprintf(f, "P6\n320 200\n255\n");
      for (uint32_t p : rgba) { uint8_t c[3] = {(uint8_t)(p >> 16), (uint8_t)(p >> 8), (uint8_t)p}; fwrite(c, 1, 3, f); }
      fclose(f);
    }
  }
  // timing
  s.fixedcolormap = 0;
  const int N = 200;
  clock_t c0 = clock();
  for (int i = 0; i < N; i++) { s.viewangle += 0x01000000; s.leveltime++; r.draw(s, screen.data()); }
  printf("%.3f ms per frame\n", 1000.0 * (clock() - c0) / CLOCKS_PER_SEC / N);
  return 0;
}
