// render.h -- extra shared declarations of this area (see README.md). GPLv2.
// Area "render": r_data.c (ch03 §4 boot tables), r_main.c (ch09 renderer, view border, V_* helpers).
#pragma once
// included from game.h; do not include game.h here except for types
#include <stdint.h>

// ---------------- r_data.c (ch03 §4) ----------------
extern int lastflat, lastspritelump;
extern uint32_t playpal_ba, colormaps_ba;   // byte addresses of PLAYPAL / COLORMAP data (ch03 §4.6)
uint32_t TX(int t);                         // word address of the TX_* record of texture t
// TEXCOL entries are 2 words per column (see the comment at the top of r_data.c).

// ---------------- r_main.c (ch09) ----------------
extern uint8_t screen[64000];               // ch09 §1.1: persistent, never cleared, starts at 0
extern int viewwidth, scaledviewwidth, viewheight, viewwindowx, viewwindowy, detailshift;
extern int setblocks, setdetail, setsizeneeded;
extern int fuzzpos;                         // ch09 §12.1 shadow pattern step (0..49), never reset

void R_Init(void);                          // after R_InitData; applies view size 9, high detail
void R_SetViewSize(int blocks, int detail); // ch09 §2: request; takes effect at the next picture
void R_ExecuteSetViewSize(void);            // apply the pending size (10 §0.4 step 1)
                                            //   (the border pattern is rebuilt lazily when size or edition changed)
void R_RenderPlayerView(int32_t player);    // ch09 §13 steps 2..6 for this player's view
void R_FillBackScreen(void);                // ch09 §14.1: border pattern + frame into the back buffer
void R_DrawViewBorder(void);                // ch09 §14.1: copy the whole border (rows 0..167 outside the view)
void R_VideoErase(int ofs, int count);      // copy count bytes of the border pattern at screen offset ofs
                                            //   (10 §0.5 "behind texts" restore)

void V_DrawPatch(int x, int y, uint32_t patch_ba, int flip);   // ch09 §1.2 (fatal if off screen)
uint32_t V_PatchByName(const char *name);   // byte address of the named lump (fatal if missing)
void V_WritePPM(const char *path, int palette);                // ch09 §1.3, gamma curve 0, 320x200
void V_WritePPMScaled(const char *path, int palette, int scale);   // scale 1 or 2
