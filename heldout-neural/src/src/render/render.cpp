// Renderer following spec chapter 09 (classic BSP / column / span renderer).
#if defined(__GNUC__) && !defined(__clang__)
#pragma GCC optimize("wrapv")   // spec arithmetic wraps around (chapter 00 §2); also build with -fwrapv
#endif
#include "render.h"
#include "wad.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <climits>
#include <algorithm>
#include <fstream>
#include <sstream>

typedef int32_t fixed_t;
typedef uint32_t angle_t;
static const int FRACBITS = 16, FRACUNIT = 1 << 16;
static const angle_t ANG45 = 0x20000000, ANG90 = 0x40000000, ANG180 = 0x80000000, ANG270 = 0xc0000000;
static const int ANGLETOFINESHIFT = 19;
static const int SW = 320;                 // screen width
static const int VW = 320, VH = 168;        // view size 10
static const int CX = VW / 2, CY = VH / 2;
static const fixed_t CXFRAC = CX << FRACBITS, CYFRAC = CY << FRACBITS, PROJECTION = CXFRAC;
static const int MAXDRAWSEGS = 256, MAXVISSPRITES = 128, MAXVISPLANES = 1024;
static const int LIGHTLEVELS = 16, MAXLIGHTSCALE = 48, MAXLIGHTZ = 128;
static const int SIL_BOTTOM = 1, SIL_TOP = 2;
static const int16_t MAXSHORT = 0x7fff;
static const uint32_t MF_SHADOW = 262144, MF_NOSECTOR = 8, MF_TRANSLATION = 0xc000000;

static inline fixed_t FixedMul(fixed_t a, fixed_t b) { return (fixed_t)(((int64_t)a * b) >> 16); }
static inline fixed_t FixedDiv(fixed_t a, fixed_t b) {
  int32_t aa = a < 0 ? (int32_t)(0u - (uint32_t)a) : a, ab = b < 0 ? (int32_t)(0u - (uint32_t)b) : b;
  if ((aa >> 14) >= ab) return ((a ^ b) < 0) ? INT_MIN : INT_MAX;
  if (b == 0) return INT_MIN;
  return (fixed_t)(uint32_t)(((int64_t)a << 16) / b);
}

// ---------------------------------------------------------------- json helpers
static std::string slurp(const std::string& p) {
  std::ifstream f(p, std::ios::binary);
  std::stringstream ss; ss << f.rdbuf(); return ss.str();
}
static std::vector<long long> json_ints(const std::string& s) {
  std::vector<long long> v;
  size_t i = s.find("\"data\"");
  if (i == std::string::npos) return v;
  for (i += 6; i < s.size(); i++) {
    char c = s[i];
    if (c == '-' || (c >= '0' && c <= '9')) { char* e; v.push_back(strtoll(&s[i], &e, 10)); i = e - s.data() - 1; }
  }
  return v;
}
static std::vector<std::string> json_strings(const std::string& s) {
  std::vector<std::string> v;
  size_t i = s.find("\"data\"");
  if (i == std::string::npos) return v;
  for (i += 6; i < s.size(); i++)
    if (s[i] == '"') { size_t e = s.find('"', i + 1); v.push_back(s.substr(i + 1, e - i - 1)); i = e; }
  return v;
}

// ---------------------------------------------------------------- impl
struct Vertex { fixed_t x, y; };
struct Line { int v1, v2, flags; };
struct Side { fixed_t xoff, yoff; int sector; int top, bot, mid; };
struct Seg { int v1, v2; angle_t angle; int line, side; fixed_t offset; int front, back; };
struct SubSec { int num, first, sector; };
struct Node { fixed_t x, y, dx, dy; fixed_t bbox[2][4]; int child[2]; };
struct Sec { fixed_t floor, ceil; int fpic, cpic, light; };

struct Visplane {
  fixed_t height; int picnum, light, minx, maxx;
  uint8_t pad1, top[VW], pad2, pad3, bottom[VW], pad4;
};
struct Drawseg {
  int seg, x1, x2; fixed_t scale1, scale2, scalestep;
  int silhouette; fixed_t bsilheight, tsilheight;
  const int16_t *sprtopclip, *sprbottomclip; int16_t* maskedtexturecol;
};
struct Vissprite {
  int x1, x2; fixed_t gx, gy, gz, gzt, startfrac, scale, xiscale, texturemid;
  int lump; const uint8_t* colormap; uint32_t mobjflags; int order;
};

struct Renderer::Impl {
  Wad wad; Gfx gfx;
  std::vector<std::string> spritenames;
  // tables
  std::vector<fixed_t> tabs;  // tangent[4096] followed by sine[10240]
  const fixed_t *finetangent, *finesine, *finecosine;
  std::vector<angle_t> tantoangle;
  int viewangletox[4096]; angle_t xtoviewangle[VW + 1];
  fixed_t yslope[VH], distscale[VW];
  uint8_t gammatab[5][256];
  const uint8_t* scalelight[LIGHTLEVELS][MAXLIGHTSCALE];
  const uint8_t* zlight[LIGHTLEVELS][MAXLIGHTZ];
  uint8_t translations[3][256];
  // map
  std::vector<Vertex> verts; std::vector<Line> lines; std::vector<Side> sides; std::vector<Seg> segs;
  std::vector<SubSec> subsecs; std::vector<Node> nodes; std::vector<MapThing> mthings;
  int numsectors = 0; std::vector<Sec> mapsec;  // initial values from the map
  int skyflatnum = -1, skytexture = 0;
  // animations
  struct Anim { bool tex; int first, n; };
  std::vector<Anim> anims;
  std::vector<int> texturetranslation, flattranslation;
  int fuzzpos = 0;
  // per frame
  const RenderState* st = nullptr;
  std::vector<Sec> sec;
  std::vector<int> secvisited;
  std::vector<std::vector<int>> secmobjs;
  int frameno = 0;
  fixed_t viewx, viewy, viewz, viewsin, viewcos; angle_t viewangle;
  int extralight; const uint8_t* fixedcolormap;
  uint8_t* screen;
  // clipping
  struct Cliprange { int first, last; };
  Cliprange solidsegs[VW * 2 + 8]; Cliprange* newend;
  int16_t floorclip[VW], ceilingclip[VW];
  std::vector<int16_t> openings; int lastopening;
  int16_t negonearray[VW], screenheightarray[VW];
  Drawseg drawsegs[MAXDRAWSEGS]; int nds;
  std::vector<Visplane> visplanes; int nvp;
  Vissprite vissprites[MAXVISSPRITES]; int nvs;
  int spanstart[VH];
  fixed_t basexscale, baseyscale;
  // seg state
  int curline, frontsector, backsector;
  angle_t rw_angle1, rw_normalangle, rw_centerangle;
  int rw_x, rw_stopx; fixed_t rw_distance, rw_scale, rw_scalestep, rw_offset;
  fixed_t rw_midtexturemid, rw_toptexturemid, rw_bottomtexturemid;
  int midtexture, toptexture, bottomtexture; bool maskedtexture, segtextured, markfloor, markceiling;
  fixed_t worldtop, worldbottom, worldhigh, worldlow;
  fixed_t pixhigh, pixlow, pixhighstep, pixlowstep, topfrac, topstep, bottomfrac, bottomstep;
  const uint8_t** walllights; const uint8_t* scalelightfixed[MAXLIGHTSCALE];
  int16_t* maskedtexturecol;
  Visplane *floorplane, *ceilingplane;
  // masked drawing
  const int16_t *mfloorclip, *mceilingclip;
  fixed_t spryscale, sprtopscreen;
  const uint8_t* dc_colormap; const uint8_t* dc_translation; int dc_mode; // 0 normal, 1 fuzz, 2 translated
  int dc_x, dc_yl, dc_yh; fixed_t dc_iscale, dc_texturemid; const uint8_t* dc_source;

  // ------------------------------------------------------------ math
  static int SlopeDiv(uint32_t num, uint32_t den) {
    if (den < 512) return 2048;
    uint32_t ans = (num << 3) / (den >> 8);
    return ans <= 2048 ? ans : 2048;
  }
  angle_t PointToAngle2(fixed_t x1, fixed_t y1, fixed_t x2, fixed_t y2) const {
    int32_t x = (int32_t)((uint32_t)x2 - (uint32_t)x1), y = (int32_t)((uint32_t)y2 - (uint32_t)y1);
    if (!x && !y) return 0;
    if (x >= 0) {
      if (y >= 0) return x > y ? tantoangle[SlopeDiv(y, x)] : ANG90 - 1 - tantoangle[SlopeDiv(x, y)];
      y = (int32_t)(0u - (uint32_t)y);
      return x > y ? 0u - tantoangle[SlopeDiv(y, x)] : ANG270 + tantoangle[SlopeDiv(x, y)];
    }
    x = (int32_t)(0u - (uint32_t)x);
    if (y >= 0) return x > y ? ANG180 - 1 - tantoangle[SlopeDiv(y, x)] : ANG90 + tantoangle[SlopeDiv(x, y)];
    y = (int32_t)(0u - (uint32_t)y);
    return x > y ? ANG180 + tantoangle[SlopeDiv(y, x)] : ANG270 - 1 - tantoangle[SlopeDiv(x, y)];
  }
  angle_t PointToAngle(fixed_t x, fixed_t y) const { return PointToAngle2(viewx, viewy, x, y); }
  fixed_t PointToDist(fixed_t x, fixed_t y) const {
    int32_t dx = (int32_t)((uint32_t)x - (uint32_t)viewx), dy = (int32_t)((uint32_t)y - (uint32_t)viewy);
    if (dx < 0) dx = (int32_t)(0u - (uint32_t)dx);
    if (dy < 0) dy = (int32_t)(0u - (uint32_t)dy);
    if (dy > dx) std::swap(dx, dy);
    if (dx == 0) return 0;
    angle_t a = (tantoangle[(uint32_t)FixedDiv(dy, dx) >> 5 & 4095] + ANG90) >> ANGLETOFINESHIFT;
    return FixedDiv(dx, finesine[a]);
  }
  static int PointOnSideGen(fixed_t x, fixed_t y, fixed_t lx, fixed_t ly, fixed_t ldx, fixed_t ldy) {
    if (!ldx) { if (x <= lx) return ldy > 0; return ldy < 0; }
    if (!ldy) { if (y <= ly) return ldx < 0; return ldx > 0; }
    fixed_t dx = (fixed_t)((uint32_t)x - (uint32_t)lx), dy = (fixed_t)((uint32_t)y - (uint32_t)ly);
    if ((ldy ^ ldx ^ dx ^ dy) & 0x80000000) return ((ldy ^ dx) & 0x80000000) ? 1 : 0;
    fixed_t left = FixedMul(ldy >> FRACBITS, dx), right = FixedMul(dy, ldx >> FRACBITS);
    return right < left ? 0 : 1;
  }
  int PointOnSegSide(fixed_t x, fixed_t y, int s) const {
    const Seg& g = segs[s];
    const Vertex &a = verts[g.v1], &b = verts[g.v2];
    return PointOnSideGen(x, y, a.x, a.y, (fixed_t)((uint32_t)b.x - (uint32_t)a.x), (fixed_t)((uint32_t)b.y - (uint32_t)a.y));
  }
  int SubsectorAt(fixed_t x, fixed_t y) const {
    if (nodes.empty()) return 0;
    int n = (int)nodes.size() - 1;
    while (!(n & 0x8000)) {
      const Node& nd = nodes[n];
      n = nd.child[PointOnSideGen(x, y, nd.x, nd.y, nd.dx, nd.dy)];
    }
    return n & 0x7fff;
  }

  // ------------------------------------------------------------ init
  bool load_tables(const std::string& dir) {
    auto tan = json_ints(slurp(dir + "/tangent.json"));
    auto sine = json_ints(slurp(dir + "/sine.json"));
    auto at = json_ints(slurp(dir + "/arctangent.json"));
    auto gm = json_ints(slurp(dir + "/gamma.json"));
    spritenames = json_strings(slurp(dir + "/sprites.json"));
    if (tan.size() != 4096 || sine.size() != 10240 || at.size() != 2049 || gm.size() != 5 * 256 || spritenames.empty()) {
      fprintf(stderr, "render: bad tables in %s\n", dir.c_str());
      return false;
    }
    tabs.resize(4096 + 10240 + 16, 0);
    for (int i = 0; i < 4096; i++) tabs[i] = (fixed_t)tan[i];
    for (int i = 0; i < 10240; i++) tabs[4096 + i] = (fixed_t)sine[i];
    finetangent = tabs.data(); finesine = tabs.data() + 4096; finecosine = finesine + 2048;
    tantoangle.resize(2049);
    for (int i = 0; i < 2049; i++) tantoangle[i] = (angle_t)at[i];
    for (int g = 0; g < 5; g++) for (int i = 0; i < 256; i++) gammatab[g][i] = (uint8_t)gm[g * 256 + i];
    return true;
  }

  void init_view() {
    fixed_t focallength = FixedDiv(CXFRAC, finetangent[3072]);
    for (int i = 0; i < 4096; i++) {
      int t;
      if (finetangent[i] > FRACUNIT * 2) t = -1;
      else if (finetangent[i] < -FRACUNIT * 2) t = VW + 1;
      else {
        t = FixedMul(finetangent[i], focallength);
        t = (CXFRAC - t + FRACUNIT - 1) >> FRACBITS;
        if (t < -1) t = -1; else if (t > VW + 1) t = VW + 1;
      }
      viewangletox[i] = t;
    }
    for (int x = 0; x <= VW; x++) {
      int i = 0;
      while (viewangletox[i] > x) i++;
      xtoviewangle[x] = ((angle_t)i << ANGLETOFINESHIFT) - ANG90;
    }
    for (int i = 0; i < 4096; i++) {
      if (viewangletox[i] == -1) viewangletox[i] = 0;
      else if (viewangletox[i] == VW + 1) viewangletox[i] = VW;
    }
    for (int i = 0; i < VH; i++) {
      fixed_t dy = ((i - VH / 2) << FRACBITS) + FRACUNIT / 2;
      dy = dy < 0 ? -dy : dy;
      yslope[i] = FixedDiv((VW / 2) * FRACUNIT, dy);
    }
    for (int i = 0; i < VW; i++) {
      fixed_t c = finecosine[xtoviewangle[i] >> ANGLETOFINESHIFT];
      distscale[i] = FixedDiv(FRACUNIT, c < 0 ? -c : c);
    }
    for (int i = 0; i < LIGHTLEVELS; i++) {
      int startmap = ((LIGHTLEVELS - 1 - i) * 2) * 32 / LIGHTLEVELS;
      for (int j = 0; j < MAXLIGHTZ; j++) {
        int scale = FixedDiv((SW / 2 * FRACUNIT), (j + 1) << 20) >> 12;
        int level = startmap - scale / 2;
        level = std::max(0, std::min(31, level));
        zlight[i][j] = gfx.colormap[level];
      }
      for (int j = 0; j < MAXLIGHTSCALE; j++) {
        int level = startmap - j * SW / VW / 2;
        level = std::max(0, std::min(31, level));
        scalelight[i][j] = gfx.colormap[level];
      }
    }
    for (int i = 0; i < 256; i++) {
      bool g = i >= 0x70 && i <= 0x7f;
      translations[0][i] = g ? 0x60 + (i & 0xf) : i;
      translations[1][i] = g ? 0x40 + (i & 0xf) : i;
      translations[2][i] = g ? 0x20 + (i & 0xf) : i;
    }
    for (int i = 0; i < VW; i++) { negonearray[i] = -1; screenheightarray[i] = VH; }
    openings.assign(VW + MAXDRAWSEGS * VW * 3 + VW, 0);
    visplanes.resize(MAXVISPLANES);
  }

  void init_anims(const std::string& dir) {
    anims.clear();
    std::string s = slurp(dir + "/animations.json");
    size_t p = 0;
    while ((p = s.find("\"kind\"", p)) != std::string::npos) {
      auto val = [&](const char* key) {
        size_t k = s.find(key, p); k = s.find(':', k); k = s.find('"', k);
        size_t e = s.find('"', k + 1); return s.substr(k + 1, e - k - 1);
      };
      std::string kind = val("\"kind\""), first = val("\"first\""), last = val("\"last\"");
      p += 6;
      Anim a;
      a.tex = kind != "flat";
      int f, l;
      if (a.tex) { f = gfx.texnum(first); if (f < 0) continue; l = gfx.texnum(last); }
      else { if (wad.find(first) < 0) continue; f = gfx.flatnum(first); l = gfx.flatnum(last); }
      a.first = f; a.n = l - f + 1;
      if (a.n < 2) continue;
      anims.push_back(a);
    }
  }

  bool load_map(const std::string& mapname) {
    int m = wad.find(mapname);
    if (m < 0) return false;
    auto L = [&](int k) { return wad.data(m + k); };
    auto N = [&](int k, int rec) { return wad.size(m + k) / rec; };
    mthings.clear();
    for (int i = 0, n = N(1, 10); i < n; i++) {
      const uint8_t* p = L(1) + 10 * i;
      mthings.push_back({rd16(p), rd16(p + 2), rd16(p + 4), rd16(p + 6), rd16(p + 8)});
    }
    verts.clear();
    for (int i = 0, n = N(4, 4); i < n; i++) verts.push_back({rd16(L(4) + 4 * i) << 16, rd16(L(4) + 4 * i + 2) << 16});
    numsectors = N(8, 26);
    mapsec.clear();
    for (int i = 0; i < numsectors; i++) {
      const uint8_t* p = L(8) + 26 * i;
      mapsec.push_back({rd16(p) << 16, rd16(p + 2) << 16, gfx.flatnum(lumpname8(p + 4)), gfx.flatnum(lumpname8(p + 12)), rd16(p + 20)});
    }
    sides.clear();
    for (int i = 0, n = N(3, 30); i < n; i++) {
      const uint8_t* p = L(3) + 30 * i;
      Side s{rd16(p) << 16, rd16(p + 2) << 16, rd16(p + 28), gfx.texnum(lumpname8(p + 4)), gfx.texnum(lumpname8(p + 12)), gfx.texnum(lumpname8(p + 20))};
      if (s.top < 0) s.top = 0;
      if (s.bot < 0) s.bot = 0;
      if (s.mid < 0) s.mid = 0;
      sides.push_back(s);
    }
    lines.clear();
    std::vector<int> lsides;
    for (int i = 0, n = N(2, 14); i < n; i++) {
      const uint8_t* p = L(2) + 14 * i;
      lines.push_back({(uint16_t)rd16(p), (uint16_t)rd16(p + 2), rd16(p + 4)});
      lsides.push_back(rd16(p + 10)); lsides.push_back(rd16(p + 12));
    }
    segs.clear();
    for (int i = 0, n = N(5, 12); i < n; i++) {
      const uint8_t* p = L(5) + 12 * i;
      Seg s;
      s.v1 = (uint16_t)rd16(p); s.v2 = (uint16_t)rd16(p + 2);
      s.angle = (angle_t)(uint16_t)rd16(p + 4) << 16;
      s.line = (uint16_t)rd16(p + 6);
      int side = rd16(p + 8);
      s.offset = rd16(p + 10) << 16;
      s.side = lsides[2 * s.line + (side ? 1 : 0)];
      s.front = sides[s.side].sector;
      s.back = -1;
      if (lines[s.line].flags & 4) {
        int other = lsides[2 * s.line + (side ? 0 : 1)];
        s.back = other >= 0 ? sides[other].sector : numsectors;   // numsectors = made-up sector
      }
      segs.push_back(s);
    }
    subsecs.clear();
    for (int i = 0, n = N(6, 4); i < n; i++) {
      const uint8_t* p = L(6) + 4 * i;
      SubSec s{(uint16_t)rd16(p), (uint16_t)rd16(p + 2), 0};
      s.sector = segs[s.first].front;
      subsecs.push_back(s);
    }
    nodes.clear();
    for (int i = 0, n = N(7, 28); i < n; i++) {
      const uint8_t* p = L(7) + 28 * i;
      Node nd;
      nd.x = rd16(p) << 16; nd.y = rd16(p + 2) << 16; nd.dx = rd16(p + 4) << 16; nd.dy = rd16(p + 6) << 16;
      for (int j = 0; j < 2; j++) for (int k = 0; k < 4; k++) nd.bbox[j][k] = rd16(p + 8 + 8 * j + 2 * k) << 16;
      nd.child[0] = (uint16_t)rd16(p + 24); nd.child[1] = (uint16_t)rd16(p + 26);
      nodes.push_back(nd);
    }
    return true;
  }

  // ------------------------------------------------------------ column drawers
  void DrawColumn() {
    int count = dc_yh - dc_yl;
    if (count < 0) return;
    if (dc_yl < 0 || dc_yh >= VH) return;   // fatal in the original
    uint8_t* dest = screen + dc_yl * SW + dc_x;
    fixed_t frac = dc_texturemid + (dc_yl - CY) * dc_iscale;
    do { *dest = dc_colormap[dc_source[(frac >> FRACBITS) & 127]]; dest += SW; frac += dc_iscale; } while (count--);
  }
  void DrawTranslatedColumn() {
    int count = dc_yh - dc_yl;
    if (count < 0) return;
    if (dc_yl < 0 || dc_yh >= VH) return;
    uint8_t* dest = screen + dc_yl * SW + dc_x;
    fixed_t frac = dc_texturemid + (dc_yl - CY) * dc_iscale;
    do { *dest = dc_colormap[dc_translation[dc_source[frac >> FRACBITS]]]; dest += SW; frac += dc_iscale; } while (count--);
  }
  void DrawFuzzColumn() {
    static const int fuzzoffset[50] = {1,-1,1,-1,1,1,-1,1,1,-1, 1,1,1,-1,1,1,1,-1,-1,-1, -1,1,-1,-1,1,1,1,1,-1,1,
                                       -1,1,1,-1,-1,1,1,-1,-1,-1, -1,1,1,1,1,-1,1,1,-1,1};
    if (!dc_yl) dc_yl = 1;
    if (dc_yh == VH - 1) dc_yh = VH - 2;
    int count = dc_yh - dc_yl;
    if (count < 0) return;
    if (dc_yl < 0 || dc_yh >= VH) return;
    uint8_t* dest = screen + dc_yl * SW + dc_x;
    const uint8_t* cm = gfx.colormap[6];
    do {
      *dest = cm[dest[fuzzoffset[fuzzpos] * SW]];
      if (++fuzzpos == 50) fuzzpos = 0;
      dest += SW;
    } while (count--);
  }
  void colfunc() { if (dc_mode == 1) DrawFuzzColumn(); else if (dc_mode == 2) DrawTranslatedColumn(); else DrawColumn(); }

  // strips of a column (chapter 09 §8.3); col points at a strip header; end = stop parsing at/after this pointer (null = none)
  void DrawMaskedColumn(const uint8_t* col, const uint8_t* end) {
    fixed_t basetexturemid = dc_texturemid;
    while (col[0] != 0xff) {
      if (end && col >= end) break;
      int topdelta = col[0], length = col[1];
      fixed_t topscreen = sprtopscreen + spryscale * topdelta;
      fixed_t bottomscreen = topscreen + spryscale * length;
      dc_yl = (topscreen + FRACUNIT - 1) >> FRACBITS;
      dc_yh = (bottomscreen - 1) >> FRACBITS;
      if (dc_yh >= mfloorclip[dc_x]) dc_yh = mfloorclip[dc_x] - 1;
      if (dc_yl <= mceilingclip[dc_x]) dc_yl = mceilingclip[dc_x] + 1;
      if (dc_yl <= dc_yh) {
        dc_source = col + 3;
        dc_texturemid = basetexturemid - (topdelta << FRACBITS);
        colfunc();
      }
      col += length + 4;
    }
    dc_texturemid = basetexturemid;
  }

  const uint8_t* GetColumn(int tex, int col) const {
    const Texture& t = gfx.textures[tex];
    return t.col[col & t.widthmask];
  }

  // ------------------------------------------------------------ planes
  void ClearPlanes() {
    for (int i = 0; i < VW; i++) { floorclip[i] = VH; ceilingclip[i] = -1; }
    nvp = 0;
    lastopening = VW;
    angle_t a = (viewangle - ANG90) >> ANGLETOFINESHIFT;
    basexscale = FixedDiv(finecosine[a], CXFRAC);
    baseyscale = -FixedDiv(finesine[a], CXFRAC);
  }
  Visplane* FindPlane(fixed_t height, int picnum, int light) {
    if (picnum == skyflatnum) { height = 0; light = 0; }
    for (int i = 0; i < nvp; i++) {
      Visplane& c = visplanes[i];
      if (c.height == height && c.picnum == picnum && c.light == light) return &c;
    }
    if (nvp == MAXVISPLANES) return &visplanes[nvp - 1];
    Visplane& c = visplanes[nvp++];
    c.height = height; c.picnum = picnum; c.light = light; c.minx = SW; c.maxx = -1;
    memset(c.top, 0xff, sizeof(c.top)); memset(c.bottom, 0, sizeof(c.bottom));
    return &c;
  }
  Visplane* CheckPlane(Visplane* pl, int start, int stop) {
    int intrl, intrh, unionl, unionh, x;
    if (start < pl->minx) { intrl = pl->minx; unionl = start; } else { unionl = pl->minx; intrl = start; }
    if (stop > pl->maxx) { intrh = pl->maxx; unionh = stop; } else { unionh = pl->maxx; intrh = stop; }
    for (x = intrl; x <= intrh; x++) if (pl->top[x] != 0xff) break;
    if (x > intrh) { pl->minx = unionl; pl->maxx = unionh; return pl; }
    if (nvp == MAXVISPLANES) return pl;
    Visplane& c = visplanes[nvp++];
    c.height = pl->height; c.picnum = pl->picnum; c.light = pl->light;
    c.minx = start; c.maxx = stop;
    memset(c.top, 0xff, sizeof(c.top)); memset(c.bottom, 0, sizeof(c.bottom));
    return &c;
  }
  // span state
  fixed_t planeheight; const uint8_t** planezlight; const uint8_t* ds_source;
  void MapPlane(int y, int x1, int x2) {
    if (x2 < x1 || x1 < 0 || x2 >= VW || y < 0 || y >= VH) return;
    fixed_t distance = FixedMul(planeheight, yslope[y]);
    fixed_t xstep = FixedMul(distance, basexscale), ystep = FixedMul(distance, baseyscale);
    fixed_t length = FixedMul(distance, distscale[x1]);
    angle_t angle = (viewangle + xtoviewangle[x1]) >> ANGLETOFINESHIFT;
    fixed_t xfrac = viewx + FixedMul(finecosine[angle], length);
    fixed_t yfrac = -viewy - FixedMul(finesine[angle], length);
    const uint8_t* cm;
    if (fixedcolormap) cm = fixedcolormap;
    else { uint32_t index = (uint32_t)distance >> 20; if (index >= MAXLIGHTZ) index = MAXLIGHTZ - 1; cm = planezlight[index]; }
    uint32_t position = (((uint32_t)xfrac << 10) & 0xffff0000) | (((uint32_t)(yfrac >> 6)) & 0xffff);
    uint32_t step = (((uint32_t)xstep << 10) & 0xffff0000) | (((uint32_t)(ystep >> 6)) & 0xffff);
    uint8_t* dest = screen + y * SW + x1;
    int count = x2 - x1;
    do {
      uint32_t spot = ((position >> 4) & 0x0fc0) | (position >> 26);
      *dest++ = cm[ds_source[spot]];
      position += step;
    } while (count--);
  }
  void MakeSpans(int x, int t1, int b1, int t2, int b2) {
    while (t1 < t2 && t1 <= b1) { MapPlane(t1, spanstart[t1], x - 1); t1++; }
    while (b1 > b2 && b1 >= t1) { MapPlane(b1, spanstart[b1], x - 1); b1--; }
    while (t2 < t1 && t2 <= b2) { spanstart[t2] = x; t2++; }
    while (b2 > b1 && b2 >= t2) { spanstart[b2] = x; b2--; }
  }
  void DrawPlanes() {
    for (int i = 0; i < nvp; i++) {
      Visplane* pl = &visplanes[i];
      if (pl->minx > pl->maxx) continue;
      if (pl->picnum == skyflatnum) {
        dc_iscale = (FRACUNIT * 320 / VW);
        dc_colormap = gfx.colormap[0];
        dc_texturemid = 100 * FRACUNIT;
        dc_mode = 0;
        for (int x = pl->minx; x <= pl->maxx; x++) {
          dc_yl = pl->top[x]; dc_yh = pl->bottom[x];
          if (dc_yl <= dc_yh) {
            int angle = (viewangle + xtoviewangle[x]) >> 22;
            dc_x = x;
            dc_source = GetColumn(skytexture, angle);
            DrawColumn();
          }
        }
        continue;
      }
      int pic = pl->picnum;
      if (pic >= 0 && pic < (int)flattranslation.size()) pic = flattranslation[pic];
      ds_source = gfx.flat(pic);
      planeheight = pl->height - viewz;
      if (planeheight < 0) planeheight = (fixed_t)(0u - (uint32_t)planeheight);
      int light = (pl->light >> 4) + extralight;
      light = std::max(0, std::min(LIGHTLEVELS - 1, light));
      planezlight = zlight[light];
      if (pl->maxx + 1 < VW) pl->top[pl->maxx + 1] = 0xff; else pl->pad3 = 0xff;
      if (pl->minx > 0) pl->top[pl->minx - 1] = 0xff; else pl->pad1 = 0xff;
      int stop = pl->maxx + 1;
      for (int x = pl->minx; x <= stop; x++) {
        int t1 = x - 1 >= 0 ? pl->top[x - 1] : 0xff, b1 = x - 1 >= 0 ? pl->bottom[x - 1] : 0;
        int t2 = x < VW ? pl->top[x] : 0xff, b2 = x < VW ? pl->bottom[x] : 0;
        MakeSpans(x, t1, b1, t2, b2);
      }
    }
  }

  // ------------------------------------------------------------ walls
  fixed_t ScaleFromGlobalAngle(angle_t visangle) {
    angle_t anglea = ANG90 + (visangle - viewangle);
    angle_t angleb = ANG90 + (visangle - rw_normalangle);
    fixed_t sinea = finesine[anglea >> ANGLETOFINESHIFT], sineb = finesine[angleb >> ANGLETOFINESHIFT];
    fixed_t num = FixedMul(PROJECTION, sineb);
    fixed_t den = FixedMul(rw_distance, sinea);
    if (den > num >> 16) {
      fixed_t scale = FixedDiv(num, den);
      if (scale > 64 * FRACUNIT) scale = 64 * FRACUNIT; else if (scale < 256) scale = 256;
      return scale;
    }
    return 64 * FRACUNIT;
  }

  void RenderSegLoop() {
    int texturecolumn = 0;
    for (; rw_x < rw_stopx; rw_x++) {
      int yl = (topfrac + (1 << 12) - 1) >> 12;
      if (yl < ceilingclip[rw_x] + 1) yl = ceilingclip[rw_x] + 1;
      if (markceiling) {
        int top = ceilingclip[rw_x] + 1, bottom = yl - 1;
        if (bottom >= floorclip[rw_x]) bottom = floorclip[rw_x] - 1;
        if (top <= bottom) { ceilingplane->top[rw_x] = top; ceilingplane->bottom[rw_x] = bottom; }
      }
      int yh = bottomfrac >> 12;
      if (yh >= floorclip[rw_x]) yh = floorclip[rw_x] - 1;
      if (markfloor) {
        int top = yh + 1, bottom = floorclip[rw_x] - 1;
        if (top <= ceilingclip[rw_x]) top = ceilingclip[rw_x] + 1;
        if (top <= bottom) { floorplane->top[rw_x] = top; floorplane->bottom[rw_x] = bottom; }
      }
      if (segtextured) {
        angle_t angle = (rw_centerangle + xtoviewangle[rw_x]) >> ANGLETOFINESHIFT;
        texturecolumn = rw_offset - FixedMul(finetangent[angle], rw_distance);
        texturecolumn >>= FRACBITS;
        uint32_t index = (uint32_t)rw_scale >> 12;
        if (index >= MAXLIGHTSCALE) index = MAXLIGHTSCALE - 1;
        dc_colormap = walllights[index];
        dc_x = rw_x;
        dc_iscale = (fixed_t)(0xffffffffu / (uint32_t)rw_scale);
      }
      if (midtexture) {
        dc_yl = yl; dc_yh = yh; dc_texturemid = rw_midtexturemid;
        dc_source = GetColumn(midtexture, texturecolumn);
        DrawColumn();
        ceilingclip[rw_x] = VH; floorclip[rw_x] = -1;
      } else {
        if (toptexture) {
          int mid = pixhigh >> 12; pixhigh += pixhighstep;
          if (mid >= floorclip[rw_x]) mid = floorclip[rw_x] - 1;
          if (mid >= yl) {
            dc_yl = yl; dc_yh = mid; dc_texturemid = rw_toptexturemid;
            dc_source = GetColumn(toptexture, texturecolumn);
            DrawColumn();
            ceilingclip[rw_x] = mid;
          } else ceilingclip[rw_x] = yl - 1;
        } else if (markceiling) ceilingclip[rw_x] = yl - 1;
        if (bottomtexture) {
          int mid = (pixlow + (1 << 12) - 1) >> 12; pixlow += pixlowstep;
          if (mid <= ceilingclip[rw_x]) mid = ceilingclip[rw_x] + 1;
          if (mid <= yh) {
            dc_yl = mid; dc_yh = yh; dc_texturemid = rw_bottomtexturemid;
            dc_source = GetColumn(bottomtexture, texturecolumn);
            DrawColumn();
            floorclip[rw_x] = mid;
          } else floorclip[rw_x] = yh + 1;
        } else if (markfloor) floorclip[rw_x] = yh + 1;
        if (maskedtexture) maskedtexturecol[rw_x] = (int16_t)texturecolumn;
      }
      rw_scale += rw_scalestep; topfrac += topstep; bottomfrac += bottomstep;
    }
  }

  int texheight(int t) const { return (t > 0 && t < (int)gfx.textures.size()) ? gfx.textures[t].height << FRACBITS : 0; }
  int tr(int t) const { return (t > 0 && t < (int)texturetranslation.size()) ? texturetranslation[t] : t; }

  void StoreWallRange(int start, int stop) {
    if (nds == MAXDRAWSEGS) return;
    const Seg& sg = segs[curline];
    const Side& sd = sides[sg.side];
    const Line& ld = lines[sg.line];
    const Sec& fs = sec[frontsector];
    int sidetop = st->toptex.size() > (size_t)sg.side ? st->toptex[sg.side] : sd.top;
    int sidemid = st->midtex.size() > (size_t)sg.side ? st->midtex[sg.side] : sd.mid;
    int sidebot = st->bottomtex.size() > (size_t)sg.side ? st->bottomtex[sg.side] : sd.bot;
    fixed_t sidexoff = st->sidexoff.size() > (size_t)sg.side ? st->sidexoff[sg.side] : sd.xoff;
    Drawseg* ds = &drawsegs[nds];
    rw_normalangle = sg.angle + ANG90;
    angle_t offsetangle = (angle_t)std::abs((int32_t)(rw_normalangle - rw_angle1));
    if (offsetangle > ANG90) offsetangle = ANG90;
    angle_t distangle = ANG90 - offsetangle;
    fixed_t hyp = PointToDist(verts[sg.v1].x, verts[sg.v1].y);
    fixed_t sineval = finesine[distangle >> ANGLETOFINESHIFT];
    rw_distance = FixedMul(hyp, sineval);
    ds->x1 = rw_x = start; ds->x2 = stop; ds->seg = curline; rw_stopx = stop + 1;
    ds->scale1 = rw_scale = ScaleFromGlobalAngle(viewangle + xtoviewangle[start]);
    if (stop > start) {
      ds->scale2 = ScaleFromGlobalAngle(viewangle + xtoviewangle[stop]);
      ds->scalestep = rw_scalestep = (ds->scale2 - rw_scale) / (stop - start);
    } else { ds->scale2 = ds->scale1; ds->scalestep = rw_scalestep = 0; }
    worldtop = fs.ceil - viewz;
    worldbottom = fs.floor - viewz;
    midtexture = toptexture = bottomtexture = 0; maskedtexture = false;
    ds->maskedtexturecol = nullptr;
    if (backsector < 0) {
      midtexture = tr(sidemid);
      markfloor = markceiling = true;
      if (ld.flags & 16) rw_midtexturemid = fs.floor + texheight(sidemid) - viewz;
      else rw_midtexturemid = worldtop;
      rw_midtexturemid += sd.yoff;
      ds->silhouette = SIL_BOTH(); ds->sprtopclip = screenheightarray; ds->sprbottomclip = negonearray;
      ds->bsilheight = INT_MAX; ds->tsilheight = INT_MIN;
    } else {
      const Sec& bs = sec[backsector];
      ds->sprtopclip = ds->sprbottomclip = nullptr; ds->silhouette = 0;
      if (fs.floor > bs.floor) { ds->silhouette = SIL_BOTTOM; ds->bsilheight = fs.floor; }
      else if (bs.floor > viewz) { ds->silhouette = SIL_BOTTOM; ds->bsilheight = INT_MAX; }
      if (fs.ceil < bs.ceil) { ds->silhouette |= SIL_TOP; ds->tsilheight = fs.ceil; }
      else if (bs.ceil < viewz) { ds->silhouette |= SIL_TOP; ds->tsilheight = INT_MIN; }
      if (bs.ceil <= fs.floor) { ds->sprbottomclip = negonearray; ds->bsilheight = INT_MAX; ds->silhouette |= SIL_BOTTOM; }
      if (bs.floor >= fs.ceil) { ds->sprtopclip = screenheightarray; ds->tsilheight = INT_MIN; ds->silhouette |= SIL_TOP; }
      worldhigh = bs.ceil - viewz;
      worldlow = bs.floor - viewz;
      if (fs.cpic == skyflatnum && bs.cpic == skyflatnum) worldtop = worldhigh;
      markfloor = (worldlow != worldbottom || bs.fpic != fs.fpic || bs.light != fs.light);
      markceiling = (worldhigh != worldtop || bs.cpic != fs.cpic || bs.light != fs.light);
      if (bs.ceil <= fs.floor || bs.floor >= fs.ceil) markceiling = markfloor = true;
      if (worldhigh < worldtop) {
        toptexture = tr(sidetop);
        if (ld.flags & 8) rw_toptexturemid = worldtop;
        else rw_toptexturemid = bs.ceil + texheight(sidetop) - viewz;
      }
      if (worldlow > worldbottom) {
        bottomtexture = tr(sidebot);
        if (ld.flags & 16) rw_bottomtexturemid = worldtop;
        else rw_bottomtexturemid = worldlow;
      }
      rw_toptexturemid += sd.yoff; rw_bottomtexturemid += sd.yoff;
      if (sidemid) {
        maskedtexture = true;
        ds->maskedtexturecol = maskedtexturecol = &openings[lastopening] - rw_x;
        lastopening += rw_stopx - rw_x;
      }
    }
    segtextured = midtexture || toptexture || bottomtexture || maskedtexture;
    if (segtextured) {
      offsetangle = rw_normalangle - rw_angle1;
      if (offsetangle > ANG180) offsetangle = 0u - offsetangle;
      if (offsetangle > ANG90) offsetangle = ANG90;
      sineval = finesine[offsetangle >> ANGLETOFINESHIFT];
      rw_offset = FixedMul(hyp, sineval);
      if (rw_normalangle - rw_angle1 < ANG180) rw_offset = -rw_offset;
      rw_offset += sidexoff + sg.offset;
      rw_centerangle = ANG90 + viewangle - rw_normalangle;
      if (!fixedcolormap) {
        int lightnum = (fs.light >> 4) + extralight;
        if (verts[sg.v1].y == verts[sg.v2].y) lightnum--;
        else if (verts[sg.v1].x == verts[sg.v2].x) lightnum++;
        lightnum = std::max(0, std::min(LIGHTLEVELS - 1, lightnum));
        walllights = scalelight[lightnum];
      } else walllights = scalelightfixed;
    }
    if (fs.floor >= viewz) markfloor = false;
    if (fs.ceil <= viewz && fs.cpic != skyflatnum) markceiling = false;
    worldtop >>= 4; worldbottom >>= 4;
    topstep = -FixedMul(rw_scalestep, worldtop);
    topfrac = (CYFRAC >> 4) - FixedMul(worldtop, rw_scale);
    bottomstep = -FixedMul(rw_scalestep, worldbottom);
    bottomfrac = (CYFRAC >> 4) - FixedMul(worldbottom, rw_scale);
    if (backsector >= 0) {
      worldhigh >>= 4; worldlow >>= 4;
      if (worldhigh < worldtop) { pixhigh = (CYFRAC >> 4) - FixedMul(worldhigh, rw_scale); pixhighstep = -FixedMul(rw_scalestep, worldhigh); }
      if (worldlow > worldbottom) { pixlow = (CYFRAC >> 4) - FixedMul(worldlow, rw_scale); pixlowstep = -FixedMul(rw_scalestep, worldlow); }
    }
    if (markceiling && ceilingplane) ceilingplane = CheckPlane(ceilingplane, rw_x, rw_stopx - 1);
    else if (!ceilingplane) markceiling = false;
    if (markfloor && floorplane) floorplane = CheckPlane(floorplane, rw_x, rw_stopx - 1);
    else if (!floorplane) markfloor = false;
    RenderSegLoop();
    if (((ds->silhouette & SIL_TOP) || maskedtexture) && !ds->sprtopclip) {
      memcpy(&openings[lastopening], ceilingclip + start, 2 * (rw_stopx - start));
      ds->sprtopclip = &openings[lastopening] - start;
      lastopening += rw_stopx - start;
    }
    if (((ds->silhouette & SIL_BOTTOM) || maskedtexture) && !ds->sprbottomclip) {
      memcpy(&openings[lastopening], floorclip + start, 2 * (rw_stopx - start));
      ds->sprbottomclip = &openings[lastopening] - start;
      lastopening += rw_stopx - start;
    }
    if (maskedtexture && !(ds->silhouette & SIL_TOP)) { ds->silhouette |= SIL_TOP; ds->tsilheight = INT_MIN; }
    if (maskedtexture && !(ds->silhouette & SIL_BOTTOM)) { ds->silhouette |= SIL_BOTTOM; ds->bsilheight = INT_MAX; }
    nds++;
  }
  static int SIL_BOTH() { return 3; }

  void ClipSolidWallSegment(int first, int last) {
    Cliprange *start = solidsegs, *next;
    while (start->last < first - 1) start++;
    if (first < start->first) {
      if (last < start->first - 1) {
        StoreWallRange(first, last);
        next = newend; newend++;
        while (next != start) { *next = *(next - 1); next--; }
        next->first = first; next->last = last;
        return;
      }
      StoreWallRange(first, start->first - 1);
      start->first = first;
    }
    if (last <= start->last) return;
    next = start;
    while (last >= (next + 1)->first - 1) {
      StoreWallRange(next->last + 1, (next + 1)->first - 1);
      next++;
      if (last <= next->last) { start->last = next->last; goto crunch; }
    }
    StoreWallRange(next->last + 1, last);
    start->last = last;
  crunch:
    if (next == start) return;
    while (next++ != newend) *++start = *next;
    newend = start + 1;
  }
  void ClipPassWallSegment(int first, int last) {
    Cliprange* start = solidsegs;
    while (start->last < first - 1) start++;
    if (first < start->first) {
      if (last < start->first - 1) { StoreWallRange(first, last); return; }
      StoreWallRange(first, start->first - 1);
    }
    if (last <= start->last) return;
    while (last >= (start + 1)->first - 1) {
      StoreWallRange(start->last + 1, (start + 1)->first - 1);
      start++;
      if (last <= start->last) return;
    }
    StoreWallRange(start->last + 1, last);
  }

  void AddLine(int li) {
    curline = li;
    const Seg& sg = segs[li];
    angle_t angle1 = PointToAngle(verts[sg.v1].x, verts[sg.v1].y);
    angle_t angle2 = PointToAngle(verts[sg.v2].x, verts[sg.v2].y);
    angle_t span = angle1 - angle2;
    if (span >= ANG180) return;
    rw_angle1 = angle1;
    angle1 -= viewangle; angle2 -= viewangle;
    angle_t clipangle = xtoviewangle[0];
    angle_t tspan = angle1 + clipangle;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return; angle1 = clipangle; }
    tspan = clipangle - angle2;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return; angle2 = 0u - clipangle; }
    angle1 = (angle1 + ANG90) >> ANGLETOFINESHIFT;
    angle2 = (angle2 + ANG90) >> ANGLETOFINESHIFT;
    int x1 = viewangletox[angle1], x2 = viewangletox[angle2];
    if (x1 == x2) return;
    backsector = sg.back;
    const Sec& fs = sec[frontsector];
    if (backsector < 0) goto clipsolid;
    {
      const Sec& bs = sec[backsector];
      if (bs.ceil <= fs.floor || bs.floor >= fs.ceil) goto clipsolid;
      if (bs.ceil != fs.ceil || bs.floor != fs.floor) goto clippass;
      int mid = st->midtex.size() > (size_t)sg.side ? st->midtex[sg.side] : sides[sg.side].mid;
      if (bs.cpic == fs.cpic && bs.fpic == fs.fpic && bs.light == fs.light && mid == 0) return;
    }
  clippass:
    ClipPassWallSegment(x1, x2 - 1);
    return;
  clipsolid:
    ClipSolidWallSegment(x1, x2 - 1);
  }

  bool CheckBBox(const fixed_t* bspcoord) {
    static const int checkcoord[12][4] = {{3, 0, 2, 1}, {3, 0, 2, 0}, {3, 1, 2, 0}, {0}, {2, 0, 2, 1}, {0, 0, 0, 0},
                                          {3, 1, 3, 0}, {0}, {2, 0, 3, 1}, {2, 1, 3, 1}, {2, 1, 3, 0}};
    int boxx, boxy;
    if (viewx <= bspcoord[2]) boxx = 0; else if (viewx < bspcoord[3]) boxx = 1; else boxx = 2;
    if (viewy >= bspcoord[0]) boxy = 0; else if (viewy > bspcoord[1]) boxy = 1; else boxy = 2;
    int boxpos = (boxy << 2) + boxx;
    if (boxpos == 5) return true;
    fixed_t x1 = bspcoord[checkcoord[boxpos][0]], y1 = bspcoord[checkcoord[boxpos][1]];
    fixed_t x2 = bspcoord[checkcoord[boxpos][2]], y2 = bspcoord[checkcoord[boxpos][3]];
    angle_t angle1 = PointToAngle(x1, y1) - viewangle, angle2 = PointToAngle(x2, y2) - viewangle;
    angle_t span = angle1 - angle2;
    if (span >= ANG180) return true;
    angle_t clipangle = xtoviewangle[0];
    angle_t tspan = angle1 + clipangle;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return false; angle1 = clipangle; }
    tspan = clipangle - angle2;
    if (tspan > 2 * clipangle) { tspan -= 2 * clipangle; if (tspan >= span) return false; angle2 = 0u - clipangle; }
    angle1 = (angle1 + ANG90) >> ANGLETOFINESHIFT;
    angle2 = (angle2 + ANG90) >> ANGLETOFINESHIFT;
    int sx1 = viewangletox[angle1], sx2 = viewangletox[angle2];
    if (sx1 == sx2) return false;
    sx2--;
    Cliprange* start = solidsegs;
    while (start->last < sx2) start++;
    if (sx1 >= start->first && sx2 <= start->last) return false;
    return true;
  }

  // ------------------------------------------------------------ sprites
  void ProjectSprite(const RMobj& t, int order) {
    fixed_t tr_x = t.x - viewx, tr_y = t.y - viewy;
    fixed_t gxt = FixedMul(tr_x, viewcos), gyt = -FixedMul(tr_y, viewsin);
    fixed_t tz = gxt - gyt;
    if (tz < 4 * FRACUNIT) return;
    fixed_t xscale = FixedDiv(PROJECTION, tz);
    gxt = -FixedMul(tr_x, viewsin); gyt = FixedMul(tr_y, viewcos);
    fixed_t tx = -(gyt + gxt);
    if (std::abs(tx) > (fixed_t)((uint32_t)tz << 2)) return;
    if (t.sprite < 0 || t.sprite >= (int)gfx.sprites.size()) return;
    const SpriteDef& sd = gfx.sprites[t.sprite];
    if (t.frame < 0 || t.frame >= (int)sd.frames.size()) return;
    const SpriteFrame& fr = sd.frames[t.frame];
    int lump; bool flip;
    if (fr.rotate) {
      angle_t ang = PointToAngle(t.x, t.y);
      unsigned rot = (ang - t.angle + (unsigned)(ANG45 / 2) * 9) >> 29;
      lump = fr.lump[rot]; flip = fr.flip[rot];
    } else { lump = fr.lump[0]; flip = fr.flip[0]; }
    if (lump < 0) return;
    const Patch& pt = gfx.spritepatch[lump];
    tx -= pt.leftoff << FRACBITS;
    int x1 = (CXFRAC + FixedMul(tx, xscale)) >> FRACBITS;
    if (x1 > VW) return;
    tx += pt.width << FRACBITS;
    int x2 = ((CXFRAC + FixedMul(tx, xscale)) >> FRACBITS) - 1;
    if (x2 < 0) return;
    if (nvs == MAXVISSPRITES) return;
    Vissprite* vis = &vissprites[nvs++];
    vis->order = order;
    vis->mobjflags = t.flags;
    vis->scale = xscale;
    vis->gx = t.x; vis->gy = t.y; vis->gz = t.z; vis->gzt = t.z + (pt.topoff << FRACBITS);
    vis->texturemid = vis->gzt - viewz;
    vis->x1 = x1 < 0 ? 0 : x1; vis->x2 = x2 >= VW ? VW - 1 : x2;
    fixed_t iscale = FixedDiv(FRACUNIT, xscale);
    if (flip) { vis->startfrac = (pt.width << FRACBITS) - 1; vis->xiscale = -iscale; }
    else { vis->startfrac = 0; vis->xiscale = iscale; }
    if (vis->x1 > x1) vis->startfrac += vis->xiscale * (vis->x1 - x1);
    vis->lump = lump;
    if (t.flags & MF_SHADOW) vis->colormap = nullptr;
    else if (fixedcolormap) vis->colormap = fixedcolormap;
    else if (t.fullbright) vis->colormap = gfx.colormap[0];
    else {
      uint32_t index = (uint32_t)xscale >> 12;
      if (index >= MAXLIGHTSCALE) index = MAXLIGHTSCALE - 1;
      vis->colormap = spritelights[index];
    }
  }
  const uint8_t* const* spritelights;
  void AddSprites(int secnum) {
    if (secvisited[secnum] == frameno) return;
    secvisited[secnum] = frameno;
    int lightnum = (sec[secnum].light >> 4) + extralight;
    lightnum = std::max(0, std::min(LIGHTLEVELS - 1, lightnum));
    spritelights = scalelight[lightnum];
    const std::vector<int>& l = secmobjs[secnum];
    for (int i = (int)l.size() - 1; i >= 0; i--) ProjectSprite(st->mobjs[l[i]], l[i]);
  }

  void DrawVisSprite(const Vissprite* vis) {
    const Patch& pt = gfx.spritepatch[vis->lump];
    dc_colormap = vis->colormap;
    if (!dc_colormap) dc_mode = 1;
    else if (vis->mobjflags & MF_TRANSLATION) { dc_mode = 2; dc_translation = translations[((vis->mobjflags & MF_TRANSLATION) >> 26) - 1]; }
    else dc_mode = 0;
    dc_iscale = std::abs(vis->xiscale);
    dc_texturemid = vis->texturemid;
    fixed_t frac = vis->startfrac;
    spryscale = vis->scale;
    sprtopscreen = CYFRAC - FixedMul(dc_texturemid, spryscale);
    for (dc_x = vis->x1; dc_x <= vis->x2; dc_x++, frac += vis->xiscale) {
      int texturecolumn = frac >> FRACBITS;
      if (texturecolumn < 0 || texturecolumn >= pt.width) continue;  // fatal error in the original
      DrawMaskedColumn(pt.column(texturecolumn), nullptr);
    }
    dc_mode = 0;
  }

  void RenderMaskedSegRange(Drawseg* ds, int x1, int x2) {
    const Seg& sg = segs[ds->seg];
    const Sec& fs = sec[sg.front];
    const Sec& bs = sec[sg.back];
    int sidemid = st->midtex.size() > (size_t)sg.side ? st->midtex[sg.side] : sides[sg.side].mid;
    int texnum = tr(sidemid);
    if (texnum <= 0 || texnum >= (int)gfx.textures.size()) return;
    const Texture& tex = gfx.textures[texnum];
    int lightnum = (fs.light >> 4) + extralight;
    if (verts[sg.v1].y == verts[sg.v2].y) lightnum--;
    else if (verts[sg.v1].x == verts[sg.v2].x) lightnum++;
    lightnum = std::max(0, std::min(LIGHTLEVELS - 1, lightnum));
    const uint8_t** wl = fixedcolormap ? scalelightfixed : scalelight[lightnum];
    int16_t* mtc = ds->maskedtexturecol;
    fixed_t step = ds->scalestep;
    spryscale = ds->scale1 + (x1 - ds->x1) * step;
    mfloorclip = ds->sprbottomclip; mceilingclip = ds->sprtopclip;
    if (lines[sg.line].flags & 16) dc_texturemid = std::max(fs.floor, bs.floor) + (tex.height << FRACBITS) - viewz;
    else dc_texturemid = std::min(fs.ceil, bs.ceil) - viewz;
    dc_texturemid += sides[sg.side].yoff;
    dc_mode = 0;
    const uint8_t* cend = tex.cbuf.data() + tex.csize;
    for (dc_x = x1; dc_x <= x2; dc_x++) {
      if (mtc[dc_x] != MAXSHORT) {
        uint32_t index = (uint32_t)spryscale >> 12;
        if (index >= MAXLIGHTSCALE) index = MAXLIGHTSCALE - 1;
        dc_colormap = wl[index];
        sprtopscreen = CYFRAC - FixedMul(dc_texturemid, spryscale);
        dc_iscale = (fixed_t)(0xffffffffu / (uint32_t)spryscale);
        int c = mtc[dc_x] & tex.widthmask;
        if (!tex.composite[c]) DrawMaskedColumn(tex.col[c] - 3, nullptr);
        else if (tex.col[c] != tex.cbuf.data()) DrawMaskedColumn(tex.col[c] - 3, cend);
        mtc[dc_x] = MAXSHORT;
      }
      spryscale += step;
    }
  }

  void DrawSprite(Vissprite* spr) {
    int16_t clipbot[VW], cliptop[VW];
    for (int x = spr->x1; x <= spr->x2; x++) clipbot[x] = cliptop[x] = -2;
    for (int i = nds - 1; i >= 0; i--) {
      Drawseg* ds = &drawsegs[i];
      if (ds->x1 > spr->x2 || ds->x2 < spr->x1 || (!ds->silhouette && !ds->maskedtexturecol)) continue;
      int r1 = ds->x1 < spr->x1 ? spr->x1 : ds->x1;
      int r2 = ds->x2 > spr->x2 ? spr->x2 : ds->x2;
      fixed_t lowscale, scale;
      if (ds->scale1 > ds->scale2) { lowscale = ds->scale2; scale = ds->scale1; } else { lowscale = ds->scale1; scale = ds->scale2; }
      if (scale < spr->scale || (lowscale < spr->scale && !PointOnSegSide(spr->gx, spr->gy, ds->seg))) {
        if (ds->maskedtexturecol) RenderMaskedSegRange(ds, r1, r2);
        continue;
      }
      int sil = ds->silhouette;
      if (spr->gz >= ds->bsilheight) sil &= ~SIL_BOTTOM;
      if (spr->gzt <= ds->tsilheight) sil &= ~SIL_TOP;
      if (sil & SIL_BOTTOM) for (int x = r1; x <= r2; x++) if (clipbot[x] == -2) clipbot[x] = ds->sprbottomclip[x];
      if (sil & SIL_TOP) for (int x = r1; x <= r2; x++) if (cliptop[x] == -2) cliptop[x] = ds->sprtopclip[x];
    }
    for (int x = spr->x1; x <= spr->x2; x++) {
      if (clipbot[x] == -2) clipbot[x] = VH;
      if (cliptop[x] == -2) cliptop[x] = -1;
    }
    mfloorclip = clipbot; mceilingclip = cliptop;
    DrawVisSprite(spr);
  }

  void DrawPSprite(const RPsprite& psp) {
    if (psp.sprite < 0 || psp.sprite >= (int)gfx.sprites.size()) return;
    const SpriteDef& sd = gfx.sprites[psp.sprite];
    if (psp.frame < 0 || psp.frame >= (int)sd.frames.size()) return;
    int lump = sd.frames[psp.frame].lump[0]; bool flip = sd.frames[psp.frame].flip[0];
    if (lump < 0) return;
    const Patch& pt = gfx.spritepatch[lump];
    const fixed_t pspritescale = FRACUNIT * VW / 320, pspriteiscale = FRACUNIT * 320 / VW;
    fixed_t tx = psp.sx - 160 * FRACUNIT;
    tx -= pt.leftoff << FRACBITS;
    int x1 = (CXFRAC + FixedMul(tx, pspritescale)) >> FRACBITS;
    if (x1 > VW) return;
    tx += pt.width << FRACBITS;
    int x2 = ((CXFRAC + FixedMul(tx, pspritescale)) >> FRACBITS) - 1;
    if (x2 < 0) return;
    Vissprite v, *vis = &v;
    vis->mobjflags = 0;
    vis->texturemid = (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy - (pt.topoff << FRACBITS));
    vis->x1 = x1 < 0 ? 0 : x1; vis->x2 = x2 >= VW ? VW - 1 : x2;
    vis->scale = pspritescale;
    if (flip) { vis->xiscale = -pspriteiscale; vis->startfrac = (pt.width << FRACBITS) - 1; }
    else { vis->xiscale = pspriteiscale; vis->startfrac = 0; }
    if (vis->x1 > x1) vis->startfrac += vis->xiscale * (vis->x1 - x1);
    vis->lump = lump;
    if (st->invisibility > 4 * 32 || (st->invisibility & 8)) vis->colormap = nullptr;
    else if (fixedcolormap) vis->colormap = fixedcolormap;
    else if (psp.fullbright) vis->colormap = gfx.colormap[0];
    else vis->colormap = spritelights[MAXLIGHTSCALE - 1];
    DrawVisSprite(vis);
  }

  void DrawMasked() {
    std::stable_sort(vissprites, vissprites + nvs, [](const Vissprite& a, const Vissprite& b) { return a.scale < b.scale; });
    for (int i = 0; i < nvs; i++) DrawSprite(&vissprites[i]);
    for (int i = nds - 1; i >= 0; i--)
      if (drawsegs[i].maskedtexturecol) RenderMaskedSegRange(&drawsegs[i], drawsegs[i].x1, drawsegs[i].x2);
    // weapon
    int ss = SubsectorAt(viewx, viewy);
    int lightnum = (sec[subsecs[ss].sector].light >> 4) + extralight;
    lightnum = std::max(0, std::min(LIGHTLEVELS - 1, lightnum));
    spritelights = scalelight[lightnum];
    mfloorclip = screenheightarray; mceilingclip = negonearray;
    for (int i = 0; i < 2; i++) if (st->psp[i].active) DrawPSprite(st->psp[i]);
  }

  // ------------------------------------------------------------ BSP
  void Subsector(int num) {
    if (num >= (int)subsecs.size()) return;
    const SubSec& sub = subsecs[num];
    frontsector = sub.sector;
    const Sec& fs = sec[frontsector];
    floorplane = fs.floor < viewz ? FindPlane(fs.floor, fs.fpic, fs.light) : nullptr;
    ceilingplane = (fs.ceil > viewz || fs.cpic == skyflatnum) ? FindPlane(fs.ceil, fs.cpic, fs.light) : nullptr;
    AddSprites(frontsector);
    for (int i = 0; i < sub.num; i++) AddLine(sub.first + i);
  }
  void RenderBSPNode(int bspnum) {
    while (!(bspnum & 0x8000)) {
      const Node& bsp = nodes[bspnum];
      int side = PointOnSideGen(viewx, viewy, bsp.x, bsp.y, bsp.dx, bsp.dy);
      RenderBSPNode(bsp.child[side]);
      if (!CheckBBox(bsp.bbox[side ^ 1])) return;
      bspnum = bsp.child[side ^ 1];
    }
    Subsector(bspnum == 0xffff ? 0 : (bspnum & 0x7fff));
  }

  // ------------------------------------------------------------ status bar
  void DrawPatchScr(int lump, int x, int y) {
    if (lump < 0) return;
    Patch p = get_patch(wad, lump);
    x -= p.leftoff; y -= p.topoff;
    for (int c = 0; c < p.width; c++) {
      int sx = x + c;
      if (sx < 0 || sx >= SW) continue;
      const uint8_t* col = p.column(c);
      while (col[0] != 0xff) {
        for (int i = 0; i < col[1]; i++) {
          int sy = y + col[0] + i;
          if (sy >= 0 && sy < 200) screen[sy * SW + sx] = col[3 + i];
        }
        col += col[1] + 4;
      }
    }
  }
  int gnum[6] = {}, ysnum[6] = {}, starms = -1;
  int num[10] = {}, prcnt = -1, stbar = -1, faces[5] = {}, dead = -1;
  void DrawNum(int x, int y, int v) {
    if (num[0] < 0) return;
    int w = get_patch(wad, num[0]).width;
    if (v < 0) v = 0;
    if (v > 999) v = 999;
    if (v == 0) { DrawPatchScr(num[0], x - w, y); return; }
    while (v) { x -= w; DrawPatchScr(num[v % 10], x, y); v /= 10; }
  }
  void DrawStatusBar() {
    DrawPatchScr(stbar, 0, 168);
    if (st->arms >= 0) {
      DrawPatchScr(starms, 104, 168);
      for (int i = 0; i < 6; i++)
        DrawPatchScr((st->arms >> (i + 2) & 1) ? ysnum[i] : gnum[i], 111 + (i % 3) * 12, 172 + (i / 3) * 10);
    }
    if (st->ammo >= 0) DrawNum(44, 171, st->ammo);
    DrawNum(90, 171, st->health); DrawPatchScr(prcnt, 90, 171);
    DrawNum(221, 171, st->armor); DrawPatchScr(prcnt, 221, 171);
    int h = std::max(0, std::min(100, st->health));
    if (st->health <= 0) DrawPatchScr(dead, 143, 168);
    else DrawPatchScr(faces[std::min(4, (100 - h) * 5 / 101)], 143, 168);
  }

  // ------------------------------------------------------------ frame
  void RenderPlayerView(const RenderState& s, uint8_t* scr) {
    st = &s; screen = scr; frameno++;
    // sectors
    sec.resize(numsectors + 1);
    for (int i = 0; i < numsectors; i++) {
      Sec& c = sec[i];
      c = mapsec[i];
      if ((size_t)i < s.floorh.size()) c.floor = s.floorh[i];
      if ((size_t)i < s.ceilh.size()) c.ceil = s.ceilh[i];
      if ((size_t)i < s.floorpic.size()) c.fpic = s.floorpic[i];
      if ((size_t)i < s.ceilpic.size()) c.cpic = s.ceilpic[i];
      if ((size_t)i < s.light.size()) c.light = s.light[i];
    }
    sec[numsectors] = {1675863, 7341812, 0, 0, 0};
    // animations (chapter 08 §11.1), with the level clock of the last tic
    int clock = s.leveltime > 0 ? s.leveltime - 1 : 0;
    for (size_t i = 0; i < texturetranslation.size(); i++) texturetranslation[i] = (int)i;
    for (size_t i = 0; i < flattranslation.size(); i++) flattranslation[i] = (int)i;
    for (const Anim& a : anims) {
      std::vector<int>& t = a.tex ? texturetranslation : flattranslation;
      for (int p = a.first; p < a.first + a.n; p++)
        if (p >= 0 && p < (int)t.size()) t[p] = a.first + (int)((clock / 8 + p) % a.n);
    }
    // objects into sector lists
    secvisited.resize(numsectors + 1, 0);
    secmobjs.resize(numsectors + 1);
    for (auto& v : secmobjs) v.clear();
    for (size_t i = 0; i < s.mobjs.size(); i++) {
      if (s.mobjs[i].flags & MF_NOSECTOR) continue;
      secmobjs[subsecs[SubsectorAt(s.mobjs[i].x, s.mobjs[i].y)].sector].push_back((int)i);
    }
    // setup frame
    viewx = s.viewx; viewy = s.viewy; viewz = s.viewz; viewangle = s.viewangle;
    extralight = s.extralight;
    viewsin = finesine[viewangle >> ANGLETOFINESHIFT];
    viewcos = finecosine[viewangle >> ANGLETOFINESHIFT];
    fixedcolormap = (s.fixedcolormap > 0 && s.fixedcolormap < 34) ? gfx.colormap[s.fixedcolormap] : nullptr;
    for (int i = 0; i < MAXLIGHTSCALE; i++) scalelightfixed[i] = fixedcolormap;
    // clear
    solidsegs[0].first = -0x7fffffff; solidsegs[0].last = -1;
    solidsegs[1].first = VW; solidsegs[1].last = 0x7fffffff;
    newend = solidsegs + 2;
    nds = 0; nvs = 0;
    ClearPlanes();
    RenderBSPNode(nodes.empty() ? 0x8000 : (int)nodes.size() - 1);
    DrawPlanes();
    DrawMasked();
  }
};

// ---------------------------------------------------------------- public
Renderer::Renderer() : m(new Impl) {
  const char* d = getenv("DOOM_DATA");
  if (d) datadir = d;
  else { const char* h = getenv("HOME"); datadir = std::string(h ? h : "") + "/spec/data"; }
}
Renderer::~Renderer() {}

bool Renderer::init(const std::string& wadpath, const std::string& mapname) {
  Impl& I = *m;
  if (!I.load_tables(datadir)) return false;
  if (!I.wad.open(wadpath)) { fprintf(stderr, "render: can't open %s\n", wadpath.c_str()); return false; }
  if (!I.gfx.load(I.wad, I.spritenames)) return false;
  I.init_view();
  I.init_anims(datadir);
  I.texturetranslation.resize(I.gfx.textures.size() + 1);
  I.flattranslation.resize(std::max(I.gfx.numflats + 1, 1));
  I.skyflatnum = I.gfx.flatnum("F_SKY1");
  int mapnum = 1;
  if (mapname.size() >= 5 && (mapname[0] == 'M' || mapname[0] == 'm')) mapnum = atoi(mapname.c_str() + 3);
  set_sky_map(mapnum);
  for (int i = 0; i < 10; i++) I.num[i] = I.wad.find("STTNUM" + std::to_string(i));
  I.prcnt = I.wad.find("STTPRCNT"); I.stbar = I.wad.find("STBAR"); I.dead = I.wad.find("STFDEAD0");
  I.starms = I.wad.find("STARMS");
  for (int i = 0; i < 6; i++) { I.gnum[i] = I.wad.find("STGNUM" + std::to_string(i + 2)); I.ysnum[i] = I.wad.find("STYSNUM" + std::to_string(i + 2)); }
  for (int i = 0; i < 5; i++) I.faces[i] = I.wad.find("STFST" + std::to_string(i) + "1");
  if (!I.load_map(mapname)) { fprintf(stderr, "render: no map %s\n", mapname.c_str()); return false; }
  return true;
}

void Renderer::set_sky_map(int mapnum) {
  const char* n = mapnum < 12 ? "SKY1" : mapnum < 21 ? "SKY2" : "SKY3";
  int t = m->gfx.texnum(n);
  m->skytexture = t > 0 ? t : 0;
}

void Renderer::draw(const RenderState& s, uint8_t* screen) {
  m->RenderPlayerView(s, screen);
  if (draw_statusbar) { m->screen = screen; m->DrawStatusBar(); }
}

void Renderer::to_rgba(const uint8_t* screen, uint32_t* rgba, int palette) {
  if (palette < 0 || palette > 13) palette = 0;
  int g = std::max(0, std::min(4, gamma));
  uint32_t lut[256];
  for (int i = 0; i < 256; i++) {
    const uint8_t* c = m->gfx.playpal[palette][i];
    uint32_t r = m->gammatab[g][c[0]] & ~3u, gg = m->gammatab[g][c[1]] & ~3u, b = m->gammatab[g][c[2]] & ~3u;
    lut[i] = 0xff000000u | (r << 16) | (gg << 8) | b;
  }
  for (int i = 0; i < 320 * 200; i++) rgba[i] = lut[screen[i]];
}

RenderState Renderer::initial_state_from_map() const {
  RenderState s{};
  for (const Sec& c : m->mapsec) {
    s.floorh.push_back(c.floor); s.ceilh.push_back(c.ceil);
    s.light.push_back(c.light); s.floorpic.push_back(c.fpic); s.ceilpic.push_back(c.cpic);
  }
  for (const Side& d : m->sides) { s.toptex.push_back(d.top); s.midtex.push_back(d.mid); s.bottomtex.push_back(d.bot); }
  s.health = 100; s.armor = 0; s.ammo = 50;
  return s;
}

int Renderer::sector_at(int32_t x, int32_t y) const { return m->subsecs[m->SubsectorAt(x, y)].sector; }
const std::vector<MapThing>& Renderer::things() const { return m->mthings; }
int Renderer::sprite_number(const std::string& name) const {
  for (size_t i = 0; i < m->spritenames.size(); i++) if (m->spritenames[i] == name) return (int)i;
  return -1;
}
