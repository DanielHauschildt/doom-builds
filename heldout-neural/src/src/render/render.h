// 3D view renderer (spec chapter 09) + simple status bar.
#pragma once
#include <cstdint>
#include <vector>
#include <string>
#include <memory>

struct RMobj {
  int32_t x, y, z; uint32_t angle;
  int sprite; int frame;   /* frame number 0=A, without the full-bright bit */
  bool fullbright;
  uint32_t flags;          /* flags.json values; shadow = flag value for "shadowed", color bits for player translation;
                              objects with "not in sector list" (8) are never drawn */
  int type;
};
struct RPsprite { bool active; int sprite; int frame; bool fullbright; int32_t sx, sy; /* raw fixed point */ };

struct RenderState {
  // dynamic map state, indexed like the map lumps
  std::vector<int32_t> floorh, ceilh;          // raw fixed-point, per sector
  std::vector<int> light, floorpic, ceilpic;   // per sector; flat numbers as in chapter 03 §4.4
  std::vector<int> toptex, midtex, bottomtex;  // per side; texture numbers as in chapter 03 §4.3 (0 = none)
  std::vector<RMobj> mobjs;                    // all existing objects; renderer decides visibility.
                                               // Within one sector, later entries are treated as linked later (drawn-list order: last first).
  int32_t viewx, viewy, viewz; uint32_t viewangle; int extralight; int fixedcolormap; // 0, 1 (light visor) or 32 (invulnerability)
  RPsprite psp[2];      // weapon, flash
  int leveltime;        // level clock after the last tic; animations use the value of the last tic (leveltime-1)
  int health, armor, ammo; // for the status bar; ammo -1 = none
  // optional extras
  std::vector<int32_t> sidexoff;  // per side x texture offset, raw fixed (scrolling walls); empty = map values
  int invisibility = 0;           // player's remaining invisibility tics (weapon drawn as shadow, chapter 09 §11)
  int arms = 0;                   // status bar arms panel: bit n set = weapon slot n owned (n = 2..7); -1 = don't draw the panel
};

struct MapThing { int x, y, angle, type, options; };

class Renderer {
public:
  Renderer();
  ~Renderer();
  // loads textures, sprites, the map geometry; tables from datadir (default $DOOM_DATA or ~/spec/data)
  bool init(const std::string& wadpath, const std::string& mapname);
  void draw(const RenderState& s, uint8_t* screen /*320*200*/);
  void to_rgba(const uint8_t* screen, uint32_t* rgba, int palette); // 0xAARRGGBB, gamma curve `gamma`
  RenderState initial_state_from_map() const;   // sector/side fields from the map lumps
  void set_sky_map(int mapnum);                 // Doom II sky choice (chapter 01 §2 step 10, chapter 13 decision 11); init() uses the loaded map
  int sector_at(int32_t x, int32_t y) const;    // via the BSP tree (chapter 05 §1.3)
  const std::vector<MapThing>& things() const;
  int sprite_number(const std::string& name) const;
  std::string datadir;
  int gamma = 0;              // 0..4, gamma.json curve used by to_rgba
  bool draw_statusbar = true;
  struct Impl;
private:
  std::unique_ptr<Impl> m;
};
