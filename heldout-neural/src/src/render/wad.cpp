#include "wad.h"
#include <cstdio>
#include <cstring>
#include <cctype>
#include <algorithm>

std::string lumpname8(const uint8_t* p) {
  std::string s;
  for (int i = 0; i < 8 && p[i]; i++) s += (char)toupper(p[i]);
  return s;
}
static std::string upper8(const std::string& n) {
  std::string s;
  for (size_t i = 0; i < n.size() && i < 8 && n[i]; i++) s += (char)toupper((unsigned char)n[i]);
  return s;
}

bool Wad::open(const std::string& path) {
  FILE* f = fopen(path.c_str(), "rb");
  if (!f) return false;
  fseek(f, 0, SEEK_END);
  long len = ftell(f);
  fseek(f, 0, SEEK_SET);
  buf.assign(len + 65536, 0);
  if (fread(buf.data(), 1, len, f) != (size_t)len) { fclose(f); return false; }
  fclose(f);
  if (len < 12 || (memcmp(buf.data(), "IWAD", 4) && memcmp(buf.data(), "PWAD", 4))) return false;
  int n = rd32(&buf[4]), dir = rd32(&buf[8]);
  lumps.clear();
  for (int i = 0; i < n; i++) {
    const uint8_t* e = &buf[dir + 16 * i];
    Lump l{lumpname8(e + 8), rd32(e), rd32(e + 4)};
    if (l.pos < 0 || l.pos > len) l.pos = 0, l.size = 0;
    lumps.push_back(l);
  }
  return true;
}

int Wad::find(const std::string& name) const {
  std::string u = upper8(name);
  for (int i = (int)lumps.size() - 1; i >= 0; i--)
    if (lumps[i].name == u) return i;
  return -1;
}

Patch get_patch(const Wad& w, int lump) {
  Patch p;
  if (lump < 0) return p;
  p.p = w.data(lump);
  p.width = rd16(p.p); p.height = rd16(p.p + 2);
  p.leftoff = rd16(p.p + 4); p.topoff = rd16(p.p + 6);
  return p;
}

int Gfx::texnum(const std::string& name) const {
  if (!name.empty() && name[0] == '-') return 0;
  std::string u = upper8(name);
  for (size_t i = 0; i < textures.size(); i++)
    if (textures[i].name == u) return (int)i;
  return -1;
}

int Gfx::flatnum(const std::string& name) const {
  int l = wad->find(name);
  return l < 0 ? -0x7fffffff : l - firstflat;
}

const uint8_t* Gfx::flat(int n) const {
  if (n < -firstflat || n + firstflat >= (int)wad->lumps.size()) return zeros.data();
  int l = n + firstflat;
  if (wad->size(l) < 4096) return zeros.data();
  return wad->data(l);
}

bool Gfx::load(const Wad& w, const std::vector<std::string>& spritenames) {
  wad = &w;
  zeros.assign(8192, 0);
  int l = w.find("PLAYPAL");
  if (l < 0) return false;
  memcpy(playpal, w.data(l), sizeof(playpal));
  l = w.find("COLORMAP");
  if (l < 0) return false;
  memcpy(colormap, w.data(l), sizeof(colormap));

  // patches
  l = w.find("PNAMES");
  if (l < 0) return false;
  const uint8_t* pn = w.data(l);
  int npn = rd32(pn);
  std::vector<int> patchlump(npn);
  for (int i = 0; i < npn; i++) patchlump[i] = w.find(lumpname8(pn + 4 + 8 * i));

  textures.clear();
  for (const char* tl : {"TEXTURE1", "TEXTURE2"}) {
    int tlump = w.find(tl);
    if (tlump < 0) continue;
    const uint8_t* d = w.data(tlump);
    int n = rd32(d);
    for (int t = 0; t < n; t++) {
      const uint8_t* td = d + rd32(d + 4 + 4 * t);
      Texture tx;
      tx.name = lumpname8(td);
      tx.width = rd16(td + 12); tx.height = rd16(td + 14);
      int np = rd16(td + 20);
      int j = 1;
      while (j * 2 <= tx.width) j <<= 1;
      tx.widthmask = j - 1;
      int W = std::max(tx.width, 1);
      std::vector<uint8_t> count(W, 0);
      std::vector<int> clump(W, -1), cofs(W, 0);
      struct P { int ox, oy, lump; };
      std::vector<P> ps;
      for (int p = 0; p < np; p++) {
        const uint8_t* pd = td + 22 + 10 * p;
        int idx = rd16(pd + 4);
        P pp{rd16(pd), rd16(pd + 2), (idx >= 0 && idx < npn) ? patchlump[idx] : -1};
        ps.push_back(pp);
        if (pp.lump < 0) continue;
        Patch pt = get_patch(w, pp.lump);
        int x1 = pp.ox, x2 = x1 + pt.width;
        for (int x = std::max(x1, 0); x < std::min(x2, tx.width); x++) {
          count[x]++;
          clump[x] = pp.lump;
          cofs[x] = (uint16_t)(rd32(pt.p + 8 + 4 * (x - x1)) + 3);
        }
      }
      tx.composite.assign(W, 0);
      std::vector<int> compofs(W, -1);
      int size = 0;
      for (int x = 0; x < tx.width; x++) {
        if (!count[x]) break;   // message in the original; later columns are not put together
        if (count[x] > 1) { tx.composite[x] = 1; compofs[x] = (uint16_t)size; size += tx.height; }
      }
      tx.csize = size;
      int n8 = (size + 7) & ~7;
      tx.cbuf.assign(n8 + 24 + 256, 0);
      uint8_t* cb = tx.cbuf.data();
      auto w32 = [&](int at, uint32_t v) { cb[at] = v; cb[at + 1] = v >> 8; cb[at + 2] = v >> 16; cb[at + 3] = v >> 24; };
      w32(n8, n8 + 40); w32(n8 + 16, 1); w32(n8 + 20, 0x1D4A11);
      // compose
      for (auto& pp : ps) {
        if (pp.lump < 0) continue;
        Patch pt = get_patch(w, pp.lump);
        int x1 = pp.ox, x2 = x1 + pt.width;
        for (int x = std::max(x1, 0); x < std::min(x2, tx.width); x++) {
          if (!tx.composite[x]) continue;
          const uint8_t* c = pt.column(x - x1);
          uint8_t* dst = cb + compofs[x];
          while (c[0] != 0xff) {
            int cnt = c[1], pos = pp.oy + c[0];
            const uint8_t* src = c + 3;
            if (pos < 0) { cnt += pos; pos = 0; }
            if (pos + cnt > tx.height) cnt = tx.height - pos;
            if (cnt > 0) memcpy(dst + pos, src, cnt);
            c += c[1] + 4;
          }
        }
      }
      int firstcomp = -1;
      for (int x = 0; x < tx.width; x++) if (tx.composite[x]) { firstcomp = x; break; }
      tx.col.resize(W);
      for (int x = 0; x < W; x++) {
        if (tx.composite[x]) tx.col[x] = cb + compofs[x];
        else if (clump[x] >= 0) tx.col[x] = w.data(clump[x]) + cofs[x];
        else tx.col[x] = firstcomp >= 0 ? cb + compofs[firstcomp] : zeros.data() + 4096;
      }
      textures.push_back(std::move(tx));
    }
  }

  // flats
  int fs = w.find("F_START"), fe = w.find("F_END");
  firstflat = fs + 1; numflats = fe - firstflat;

  // sprites
  int ss = w.find("S_START"), se = w.find("S_END");
  firstsprite = ss + 1; numspritelumps = se - firstsprite;
  spritepatch.clear();
  for (int i = 0; i < numspritelumps; i++) spritepatch.push_back(get_patch(w, firstsprite + i));
  sprites.assign(spritenames.size(), SpriteDef());
  for (size_t s = 0; s < spritenames.size(); s++) {
    std::string nm = upper8(spritenames[s]);
    std::vector<SpriteFrame>& fr = sprites[s].frames;
    std::vector<int> have;   // rotation mask per frame; -1 none
    auto install = [&](int lump, int frame, int rot, bool flip) {
      if (frame < 0 || frame >= 29 || rot < 0 || rot > 8) return;
      if ((int)fr.size() <= frame) { fr.resize(frame + 1); have.resize(frame + 1, 0); }
      SpriteFrame& f = fr[frame];
      if (rot == 0) {
        f.rotate = false;
        for (int r = 0; r < 8; r++) { f.lump[r] = lump; f.flip[r] = flip; }
        have[frame] = 0x1ff;
      } else {
        f.rotate = true;
        f.lump[rot - 1] = lump; f.flip[rot - 1] = flip;
        have[frame] |= 1 << (rot - 1);
      }
    };
    for (int i = 0; i < numspritelumps; i++) {
      const std::string& ln = w.lumps[firstsprite + i].name;
      if (ln.size() < 6 || ln.compare(0, 4, nm)) continue;
      install(i, ln[4] - 'A', ln[5] - '0', false);
      if (ln.size() >= 8) install(i, ln[6] - 'A', ln[7] - '0', true);
    }
    for (size_t f = 0; f < fr.size(); f++)
      if (!have[f]) { for (int r = 0; r < 8; r++) { fr[f].lump[r] = -1; fr[f].flip[r] = false; } }
      else if (fr[f].rotate) for (int r = 0; r < 8; r++) if (!(have[f] >> r & 1)) { fr[f].lump[r] = -1; fr[f].flip[r] = false; }
  }
  return true;
}
