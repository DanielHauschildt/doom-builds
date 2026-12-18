// WAD reading and graphics resources (spec chapter 03).
#pragma once
#include <cstdint>
#include <string>
#include <vector>

struct Lump { std::string name; int32_t pos, size; };

class Wad {
public:
  bool open(const std::string& path);
  int find(const std::string& name) const;            // last lump with that name, -1 if none
  const uint8_t* data(int lump) const { return buf.data() + lumps[lump].pos; }
  int size(int lump) const { return lumps[lump].size; }
  std::vector<Lump> lumps;
  std::vector<uint8_t> buf;   // whole file + zero padding (reads past a lump see the following file bytes, past the file 0)
};

static inline int16_t rd16(const uint8_t* p) { return (int16_t)(p[0] | (p[1] << 8)); }
static inline int32_t rd32(const uint8_t* p) { return (int32_t)((uint32_t)p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24)); }
std::string lumpname8(const uint8_t* p);   // up to 8 chars, upper case

// A picture (patch format, §4.1); points into WAD memory.
struct Patch {
  const uint8_t* p = nullptr;
  int width = 0, height = 0, leftoff = 0, topoff = 0;
  const uint8_t* column(int c) const { return p + rd32(p + 8 + 4 * c); }   // first strip header
};
Patch get_patch(const Wad& w, int lump);

struct Texture {
  std::string name;
  int width, height, widthmask;
  std::vector<const uint8_t*> col;   // first pixel of each column (§4.2 / chapter 09 §7)
  std::vector<char> composite;       // column is put together
  std::vector<uint8_t> cbuf;         // put-together columns + trailer + padding
  int csize = 0;                     // bytes of put-together columns
};

struct SpriteFrame { bool rotate = false; int lump[8]; bool flip[8]; };
struct SpriteDef { std::vector<SpriteFrame> frames; };

class Gfx {
public:
  bool load(const Wad& w, const std::vector<std::string>& spritenames);
  uint8_t playpal[14][256][3];
  uint8_t colormap[34][256];
  std::vector<Texture> textures;           // numbering of §4.3
  int texnum(const std::string& name) const; // "-" -> 0, unknown -> -1
  int firstflat = 0, numflats = 0;
  int flatnum(const std::string& name) const; // §4.4 (may be out of range)
  const uint8_t* flat(int n) const;         // 4096 bytes (zeros if not a flat)
  int firstsprite = 0, numspritelumps = 0;
  std::vector<Patch> spritepatch;           // by sprite lump number (lump - firstsprite)
  std::vector<SpriteDef> sprites;           // by sprite number (sprites.json order)
private:
  const Wad* wad = nullptr;
  std::vector<uint8_t> zeros;
};
