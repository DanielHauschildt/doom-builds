# 09 — Renderer

This chapter specifies the software renderer of linuxdoom-1.10 (`r_main.c`, `r_bsp.c`,
`r_segs.c`, `r_plane.c`, `r_sky.c`, `r_things.c`, `r_draw.c`, the rendering-relevant parts
of `r_data.c`), the low-level 2D layer (`v_video.c`), the screen melt (`f_wipe.c`) and the
palette/gamma part of `i_video.c`. Notation follows chapter 00. Fixed-point helpers
(`FixedMul`, `FixedDiv`, `SlopeDiv`), the trig tables and `R_PointToAngle` are defined in
chapter 02; WAD, patch, flat, texture (`TEXTURE1/2`, `PNAMES`), `PLAYPAL` and `COLORMAP`
formats are in chapter 03. They are referenced, not repeated.

**Goal.** Given the same game state, the renderer must write the same 8-bit palette
indices into the 320×200 framebuffer as the original. The renderer never changes game
state that affects sync. Two exceptions with visible side effects are noted where they
happen: it sets `ML_MAPPED` on linedefs (automap), and `R_PointToAngle2`, which game code
calls, overwrites the globals `viewx`/`viewy` (harmless because `R_SetupFrame` sets them
again).

**Reference behavior.** linuxdoom-1.10 differs from the DOS executables in a few renderer
details: low detail mode is broken in linuxdoom, and the DOS assembly span drawer
truncates differently. Where they differ, this chapter makes the **DOS v1.9 / Chocolate
Doom** behavior normative, so that output can be compared with Chocolate Doom. Each
such case is marked **[DOS≠linux]**. A rule marked **[QUIRK: preserve]** is an original
artifact that a conforming implementation must reproduce.

All arithmetic is int32 with wrapping unless stated otherwise. `angle_t` is uint32. Where
the original stores an `angle_t` in an `int` and then shifts it, the shift is
**arithmetic** (signed), and this chapter says so at that point.

---

## 1. Constants

| Name | Value | Meaning |
|---|---|---|
| `SCREENWIDTH`, `SCREENHEIGHT` | 320, 200 | framebuffer size |
| `SBARHEIGHT` | 32 | status bar height (bottom rows 168..199) |
| `FIELDOFVIEW` | 2048 | fine angles across the view (= 90°) |
| `FINEANGLES`, `ANGLETOFINESHIFT` | 8192, 19 | see ch. 02 |
| `ANGLETOSKYSHIFT` | 22 | sky: 1024 texture columns per 360° |
| `SKYFLATNAME` | `"F_SKY1"` | flat name that marks sky |
| `skytexturemid` | `100*FRACUNIT` | set by `R_InitSkyMap` |
| `LIGHTLEVELS` | 16 | light rows (sector light >> 4) |
| `LIGHTSEGSHIFT` | 4 | `lightlevel >> 4` |
| `MAXLIGHTSCALE` | 48 | wall/sprite light columns |
| `LIGHTSCALESHIFT` | 12 | `scale >> 12` selects the scale column |
| `MAXLIGHTZ` | 128 | flat light columns |
| `LIGHTZSHIFT` | 20 | `distance >> 20` selects the z column |
| `NUMCOLORMAPS` | 32 | light-diminishing maps in `COLORMAP` |
| `DISTMAP` | 2 | |
| `INVERSECOLORMAP` | 32 | invulnerability map index (`p_user.c`) |
| `MAXVISPLANES` | 128 | |
| `MAXOPENINGS` | `SCREENWIDTH*64` = 20480 | int16 clip pool |
| `MAXDRAWSEGS` | 256 | |
| `MAXVISSPRITES` | 128 | |
| `MAXSEGS` | 32 | `solidsegs[]` size |
| `MINZ` | `4*FRACUNIT` | nearest sprite depth |
| `BASEYCENTER` | 100 | psprite vertical origin |
| `HEIGHTBITS`, `HEIGHTUNIT` | 12, 4096 | wall-edge fixed point |
| `FUZZTABLE` | 50 | |
| `FUZZOFF` | `SCREENWIDTH` (one row) | |
| `SIL_NONE/BOTTOM/TOP/BOTH` | 0/1/2/3 | |
| `MAXSHORT`, `MAXINT`, `MININT` | 0x7fff, 0x7fffffff, (int)0x80000000 | |
| `NF_SUBSECTOR` | 0x8000 | child-is-subsector flag |
| `ML_DONTPEGTOP`, `ML_DONTPEGBOTTOM`, `ML_MAPPED` | 8, 16, 256 | linedef flags (ch. 03) |
| `MF_SHADOW` | 0x40000 | |
| `MF_TRANSLATION`, `MF_TRANSSHIFT` | 0x0c000000, 26 | |
| `FF_FULLBRIGHT`, `FF_FRAMEMASK` | 0x8000, 0x7fff | |
| `RANGECHECK` | defined in linuxdoom | enables the post-hoc overflow checks below |

Bounding-box indices: `BOXTOP=0, BOXBOTTOM=1, BOXLEFT=2, BOXRIGHT=3`.

---

## 2. Framebuffer, screens and the 2D layer (`v_video.c`, `i_video.c`)

### 2.1 Screens

`screens[k]` are linear byte arrays of `SCREENWIDTH*SCREENHEIGHT` palette indices.
Pixel (x, y) is at `y*320 + x`. Row 0 is the top row.

| Screen | Use |
|---|---|
| 0 | the visible frame. The 3D view, HUD, menus and so on are drawn here, and `I_FinishUpdate` shows it. |
| 1 | background: the border pattern drawn by `R_FillBackScreen`. Also used as a scratch buffer: the intermission background (ch. 10), and `G_DoSaveGame` writes the savegame at `screens[1]+0x4000`, which corrupts the border. That is why `R_FillBackScreen` is called again after a save or load. |
| 2 | wipe start screen; also the screenshot buffer |
| 3 | wipe end screen |
| 4 | status-bar background, allocated separately as `ST_WIDTH*ST_HEIGHT` (320×32) by `ST_Init` (ch. 10) |

`V_Init` allocates screens 0..3 as one block of 4×64000 bytes. (linuxdoom's
`I_InitGraphics` then points `screens[0]` at the X image.) The contents are not cleared
between frames. The 3D view overwrites only the pixels it draws, so pixels it leaves
alone keep the previous frame's values. This is the "hall of mirrors" (HOM) behavior and
must be kept **[QUIRK: preserve]**. Initialize every screen to 0 at startup.

### 2.2 `V_MarkRect`
`V_MarkRect(x, y, w, h)` adds `(x,y)` and `(x+w-1, y+h-1)` to a dirty box. This is
bookkeeping only and has no effect on pixels. It may be a no-op.

### 2.3 `V_CopyRect(srcx, srcy, srcscrn, width, height, destx, desty, destscrn)`
Under RANGECHECK, if any rectangle is out of bounds or a screen index is > 4, call
`I_Error("Bad V_CopyRect")`. Otherwise mark the destination rect and copy `height` rows of
`width` bytes.

### 2.4 `V_DrawPatch(x, y, scrn, patch)`
```
y -= patch.topoffset ; x -= patch.leftoffset
if x<0 or x+patch.width>320 or y<0 or y+patch.height>200 or scrn>4 (unsigned):
    print warning; return            // linuxdoom: the whole patch is skipped, no error
if scrn == 0: V_MarkRect(x, y, width, height)
for col in 0 .. width-1:
    p := patch.columnofs[col]                     // byte offset in the lump
    while lump[p] != 0xFF:                        // topdelta
        topdelta := lump[p]; length := lump[p+1]
        for k in 0..length-1:
            screens[scrn][(y+topdelta+k)*320 + x+col] := lump[p+3+k]
        p += length + 4
```
Posts are copied verbatim, with no colormap and no per-pixel clipping. Patch formats are
in ch. 03. `V_DrawPatchDirect` is identical to `V_DrawPatch`.

### 2.5 `V_DrawPatchFlipped(x, y, scrn, patch)`
This is the same as `V_DrawPatch`, except:
- screen column `x+col` takes source column `columnofs[width-1-col]`;
- the out-of-bounds case calls `I_Error("Bad V_DrawPatch in V_DrawPatchFlipped")`.

### 2.6 `V_DrawBlock(x, y, scrn, width, height, src)` / `V_GetBlock(...)`
`V_DrawBlock` copies a linear `width×height` block (rows packed at stride `width`) into
the screen and marks the rect. `V_GetBlock` is the reverse and does not mark anything.
Under RANGECHECK an out-of-range call is `I_Error("Bad V_DrawBlock")`. `V_GetBlock` uses
the same message.

### 2.7 Palette and gamma (`I_SetPalette`, `UploadNewPalette`)
A palette is 768 bytes (256 × R,G,B, each 0..255), taken from `PLAYPAL`. Palette number
`n` is at byte offset `768*n`. Which palette is active (damage, bonus, radiation suit) is
chosen by the status bar code (ch. 10).

Each component `c` is mapped through `gammatable[usegamma][c]`. `usegamma` is in 0..4,
the config default is 0, and F11 cycles it and re-uploads `PLAYPAL` palette 0. linuxdoom
loads the X colormap with 16-bit `(g<<8)+g`. The DOS VGA DAC has 6 bits per component:
DOS writes `g>>2`, so the displayed 8-bit value is effectively `g & ~3`.
**[DOS≠linux]** To match DOS or Chocolate Doom in RGB, display `gammatable[usegamma][c] & 0xFC`.
Comparisons should be done on palette **indices** anyway (§17).

Note that `gammatable[0]` is **not** the identity: it maps `i → i+1` for `i < 128` and
`i → i` for `i ≥ 128`. Use the table exactly as given.

```
gammatable[0] =
  1,  2,  3,  4,  5,  6,  7,  8,  9, 10, 11, 12, 13, 14, 15, 16,
 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48,
 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96,
 97, 98, 99,100,101,102,103,104,105,106,107,108,109,110,111,112,
113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,
128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,
192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255
```
```
gammatable[1] =
    2,  4,  5,  7,  8, 10, 11, 12, 14, 15, 16, 18, 19, 20, 21, 23,
   24, 25, 26, 27, 29, 30, 31, 32, 33, 34, 36, 37, 38, 39, 40, 41,
   42, 44, 45, 46, 47, 48, 49, 50, 51, 52, 54, 55, 56, 57, 58, 59,
   60, 61, 62, 63, 64, 65, 66, 67, 69, 70, 71, 72, 73, 74, 75, 76,
   77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92,
   93, 94, 95, 96, 97, 98, 99,100,101,102,103,104,105,106,107,108,
  109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,
  125,126,127,128,129,129,130,131,132,133,134,135,136,137,138,139,
  140,141,142,143,144,145,146,147,148,148,149,150,151,152,153,154,
  155,156,157,158,159,160,161,162,163,163,164,165,166,167,168,169,
  170,171,172,173,174,175,175,176,177,178,179,180,181,182,183,184,
  185,186,186,187,188,189,190,191,192,193,194,195,196,196,197,198,
  199,200,201,202,203,204,205,205,206,207,208,209,210,211,212,213,
  214,214,215,216,217,218,219,220,221,222,222,223,224,225,226,227,
  228,229,230,230,231,232,233,234,235,236,237,237,238,239,240,241,
  242,243,244,245,245,246,247,248,249,250,251,252,252,253,254,255
gammatable[2] =
    4,  7,  9, 11, 13, 15, 17, 19, 21, 22, 24, 26, 27, 29, 30, 32,
   33, 35, 36, 38, 39, 40, 42, 43, 45, 46, 47, 48, 50, 51, 52, 54,
   55, 56, 57, 59, 60, 61, 62, 63, 65, 66, 67, 68, 69, 70, 72, 73,
   74, 75, 76, 77, 78, 79, 80, 82, 83, 84, 85, 86, 87, 88, 89, 90,
   91, 92, 93, 94, 95, 96, 97, 98,100,101,102,103,104,105,106,107,
  108,109,110,111,112,113,114,114,115,116,117,118,119,120,121,122,
  123,124,125,126,127,128,129,130,131,132,133,133,134,135,136,137,
  138,139,140,141,142,143,144,144,145,146,147,148,149,150,151,152,
  153,153,154,155,156,157,158,159,160,160,161,162,163,164,165,166,
  166,167,168,169,170,171,172,172,173,174,175,176,177,178,178,179,
  180,181,182,183,183,184,185,186,187,188,188,189,190,191,192,193,
  193,194,195,196,197,197,198,199,200,201,201,202,203,204,205,206,
  206,207,208,209,210,210,211,212,213,213,214,215,216,217,217,218,
  219,220,221,221,222,223,224,224,225,226,227,228,228,229,230,231,
  231,232,233,234,235,235,236,237,238,238,239,240,241,241,242,243,
  244,244,245,246,247,247,248,249,250,251,251,252,253,254,254,255
gammatable[3] =
    8, 12, 16, 19, 22, 24, 27, 29, 31, 34, 36, 38, 40, 41, 43, 45,
   47, 49, 50, 52, 53, 55, 57, 58, 60, 61, 63, 64, 65, 67, 68, 70,
   71, 72, 74, 75, 76, 77, 79, 80, 81, 82, 84, 85, 86, 87, 88, 90,
   91, 92, 93, 94, 95, 96, 98, 99,100,101,102,103,104,105,106,107,
  108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,
  124,125,126,127,128,129,130,131,132,133,134,135,135,136,137,138,
  139,140,141,142,143,143,144,145,146,147,148,149,150,150,151,152,
  153,154,155,155,156,157,158,159,160,160,161,162,163,164,165,165,
  166,167,168,169,169,170,171,172,173,173,174,175,176,176,177,178,
  179,180,180,181,182,183,183,184,185,186,186,187,188,189,189,190,
  191,192,192,193,194,195,195,196,197,197,198,199,200,200,201,202,
  202,203,204,205,205,206,207,207,208,209,210,210,211,212,212,213,
  214,214,215,216,216,217,218,219,219,220,221,221,222,223,223,224,
  225,225,226,227,227,228,229,229,230,231,231,232,233,233,234,235,
  235,236,237,237,238,238,239,240,240,241,242,242,243,244,244,245,
  246,246,247,247,248,249,249,250,251,251,252,253,253,254,254,255
gammatable[4] =
   16, 23, 28, 32, 36, 39, 42, 45, 48, 50, 53, 55, 57, 60, 62, 64,
   66, 68, 69, 71, 73, 75, 76, 78, 80, 81, 83, 84, 86, 87, 89, 90,
   92, 93, 94, 96, 97, 98,100,101,102,103,105,106,107,108,109,110,
  112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,128,
  128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
  143,144,145,146,147,148,149,150,150,151,152,153,154,155,155,156,
  157,158,159,159,160,161,162,163,163,164,165,166,166,167,168,169,
  169,170,171,172,172,173,174,175,175,176,177,177,178,179,180,180,
  181,182,182,183,184,184,185,186,187,187,188,189,189,190,191,191,
  192,193,193,194,195,195,196,196,197,198,198,199,200,200,201,202,
  202,203,203,204,205,205,206,207,207,208,208,209,210,210,211,211,
  212,213,213,214,214,215,216,216,217,217,218,219,219,220,220,221,
  221,222,223,223,224,224,225,225,226,227,227,228,228,229,229,230,
  230,231,232,232,233,233,234,234,235,235,236,236,237,237,238,239,
  239,240,240,241,241,242,242,243,243,244,244,245,245,246,246,247,
  247,248,248,249,249,250,250,251,251,252,252,253,254,254,255,255
```

### 2.8 Display, aspect ratio, `I_FinishUpdate`
The framebuffer is 320×200 with **non-square pixels**. The original was shown in a 4:3
frame, so each pixel is 1.2 times as tall as it is wide. A presentation layer should scale
to 4:3 (for example 320×240, 640×480 or 1600×1200), but that scaling is not part of the
pixel-exact output. linuxdoom's `-2/-3/-4` options are plain integer pixel replication
without aspect correction.

In linuxdoom, `I_FinishUpdate` with `-devparm` first draws "tic dots": let `tics` be the
I_GetTime difference since the last call, capped at 20. It sets bottom-row pixels
`x = 0, 2, …, 2*tics-2` to 0xFF and the remaining even `x` below 40 to 0x00. Do this only
in devparm mode. `I_ReadScreen(dst)` copies `screens[0]`.

---

## 3. Data used by the renderer (from `r_data.c`; formats in ch. 03)

These are the per-texture tables built at startup by `R_InitTextures`:

- `texturewidthmask[t] = j-1`, where `j` is the largest power of two with `j <= width`
  (start `j=1`, `while j*2 <= width: j <<= 1`). A texture whose width is not a power of
  two therefore repeats after `j` columns, and columns `j..width-1` are never shown
  **[QUIRK: preserve]**.
- `textureheight[t] = height << FRACBITS`.
- `texturetranslation[t]` (animation, ch. 08) and `flattranslation[f]`.
- `spritewidth[l]`, `spriteoffset[l]` and `spritetopoffset[l]` are the sprite patch
  `width`, `leftoffset` and `topoffset`, each `<< FRACBITS`, indexed by `lump - firstspritelump`.
- `colormaps`: the `COLORMAP` lump. Map `k` is 256 bytes at offset `256*k`: maps 0..31
  are light levels, 32 is invulnerability, 33 is all black (unused here).
- `firstflat` is the lump after `F_START`. A flat is a 4096-byte lump of 64×64 bytes,
  row-major.

### 3.1 Texture columns: `R_GenerateLookup` and `R_GetColumn` (memory model)

Several visible quirks depend on the renderer reading raw bytes, so implement texture
columns as **byte positions inside byte buffers**: the raw patch lump, or the per-texture
composite block. Do not decode them into clean pixel arrays.

`R_GenerateLookup(t)`: for each texture patch `i`, in definition order, let
`x1 = originx`, `x2 = x1 + patch.width`, and clip `x` to `[max(x1,0), min(x2,width))`.
For each such `x`:
```
patchcount[x]++
collump[x] = patch lump number
colofs[x]  = patch.columnofs[x - x1] + 3     // first post's pixel data
```
Then, for `x` in `0..width-1`:
- If `patchcount[x] == 0`, print "column without a patch" and **return immediately**.
  The later columns keep undefined lookups. Define them as lump 0 / offset 0. This does
  not occur in the IWADs.
- If `patchcount[x] > 1`, set `collump[x] = -1` and `colofs[x] = compositesize`. If
  `compositesize > 0x10000 - height`, call `I_Error`. Then `compositesize += height`.

`R_GenerateComposite(t)`, run lazily on first use, allocates a `compositesize`-byte block
and fills it as follows. For each patch, in order, and each covered `x` with
`collump[x] < 0`, `R_DrawColumnInCache` walks the patch column's posts. For each post it
computes `position = originy + topdelta` and `count = length`. If `position < 0`, it sets
`count += position` and `position = 0`. If `position + count > height`, it sets
`count = height - position`. If `count > 0`, it copies `count` bytes to
`block[colofs[x] + position]`. Later patches overwrite earlier ones. Bytes that no patch
covers are uninitialized in the original; define them as 0. When a post is clipped at the
top (`position < 0`), the bytes are copied from the **start** of the post data (the source
pointer is not advanced by the clipped amount); no Freedoom texture is affected.

`R_GetColumn(tex, col)`:
```
col &= texturewidthmask[tex]            // also maps negative columns into range
if collump[tex][col] > 0: return (buffer = lump collump, pos = colofs)
else: ensure composite; return (buffer = composite[tex], pos = colofs)
```
The column drawers then read `source[pos + k]` for `k` in `0..127` (§12). Index `k` can
run past the end of the post: through later post headers, into the next column's data,
or past the end of the lump. Reads past the end of the buffer are undefined in the
original (they return whatever heap memory follows). For a **patch lump** define them as 0.

**Reads past the end of a composite block** (best deterministic approximation; the
reference reads the next zone-heap block, which depends on allocation history and cannot
be reproduced exactly; ch13 §13.2 accepts the resulting pixel differences). Wall columns
of short composite textures hit this: e.g. a 16-high composite read at texel 16..127 of
its last column. The block is allocated by the zone allocator (size rounded up to a
multiple of 8), and in the reference (64-bit) every block is followed directly by the
next block's 40-byte header `{int32 size; 4 pad; ptr user; int32 tag; int32 id; ptr next;
ptr prev}`, `size` including the header. Model the bytes after the composite as:
```
pad   := align8(compositesize) - compositesize      // bytes of padding, read as 0
hdr   := byte offset after align8(compositesize)
hdr+0 .. +3   : int32 LE  align8(compositesize) + 40   // "next block has the same size"
hdr+16.. +19  : int32 LE  1                            // tag PU_STATIC
hdr+20.. +23  : int32 LE  0x1D4A11                     // ZONEID
everything else (padding, pointers, bytes beyond hdr+40): 0
```
This reproduces the observed case (the byte right after STEP4's 512-byte composite reads
`0x28` = low byte of 0x228); deeper reads stay approximate.

Consequences that must be preserved:
- **Single-patch columns ignore `originy` and `topdelta`** **[QUIRK: preserve]**. Texel 0
  is the first pixel of the patch column's first post. Wall textures built from patches
  with a vertical offset, or with transparent gaps, are drawn shifted, with post-header
  bytes and following data appearing as texels.
- **Tutti-frutti** **[QUIRK: preserve]**. Wall columns wrap at 128 texels (`& 127`). A wall
  texture shorter than 128 shows whatever bytes follow its column data in the rows
  between `height` and 127. A wall texture taller than 128 shows only rows 0..127.
- **Medusa** **[QUIRK: preserve where defined]**. Masked mid textures read
  `R_GetColumn(...) - 3` as a post list (§9.1). For a composite column this interprets
  raw pixels as post headers. If the first post header lies before the start of the
  composite block (that is, the first composite column), the original read heap memory.
  Define those 3 bytes as `0xFF, 0x00, 0x00`, so that the column ends immediately and
  nothing is drawn. Elsewhere, parse the bytes literally and stop at a `0xFF` topdelta.
  If the walk leaves the block before finding one, stop. This case does not occur on the
  IWAD maps; it matters only for PWADs.

---

## 4. Initialization

### 4.1 `R_Init`, in order
1. `R_InitData`: `R_InitTextures`, `R_InitFlats`, `R_InitSpriteLumps`, `R_InitColormaps` (ch. 03 / §3).
2. `R_InitPointToAngle` and `R_InitTables` do nothing. The tables come from data files
   (ch. 00); never generate them.
3. `R_SetViewSize(screenblocks, detailLevel)` only records the request (§5).
4. `R_InitPlanes` does nothing.
5. `R_InitLightTables` (§4.3).
6. `R_InitSkyMap`: `skytexturemid = 100*FRACUNIT`.
7. `R_InitTranslationTables` (§4.4).
8. `framecount = 0`.

Separately, `P_Init` calls `R_InitSprites(sprnames)` (§4.5). The view-dependent tables
(§5) are built later, at the first `D_Display`, because `setsizeneeded` is true.

### 4.2 `R_InitTextureMapping` (called from `R_ExecuteSetViewSize`)
The result depends on `viewwidth`, `centerx` and `centerxfrac` (§5).
```
focallength := FixedDiv(centerxfrac, finetangent[FINEANGLES/4 + FIELDOFVIEW/2])   // finetangent[3072]

for i in 0 .. 4095:                                  // viewangletox[FINEANGLES/2]
    if finetangent[i] >  2*FRACUNIT: t := -1
    elif finetangent[i] < -2*FRACUNIT: t := viewwidth + 1
    else:
        t := FixedMul(finetangent[i], focallength)
        t := (centerxfrac - t + FRACUNIT - 1) >> FRACBITS     // arithmetic shift
        t := clamp(t, -1, viewwidth + 1)
    viewangletox[i] := t

for x in 0 .. viewwidth:                             // xtoviewangle[SCREENWIDTH+1]
    i := 0
    while viewangletox[i] > x: i++
    xtoviewangle[x] := (uint32)(i << 19) - ANG90      // wraps

for i in 0 .. 4095:                                  // remove fenceposts
    if viewangletox[i] == -1: viewangletox[i] := 0
    elif viewangletox[i] == viewwidth+1: viewangletox[i] := viewwidth

clipangle := xtoviewangle[0]
```
`viewangletox` is indexed by `(angle + ANG90) >> 19` for angles relative to the view
direction. Index 2048 is straight ahead, and lower indices are to the right.
`xtoviewangle[x]` is the view-relative angle of the left edge of column `x`. It is
positive (counter-clockwise) on the left half of the screen.

Reference values, computed with ch. 02 `FixedDiv`/`FixedMul` from the data tables:
`finetangent[3072] = 65586`. For `viewwidth = 320`, `focallength = 10477766`; for 160 it is
5238883, and for 288 it is 9429989. For all three widths, `clipangle = xtoviewangle[0] = 0x20080000`,
`xtoviewangle[viewwidth] = 0xDFF80000` and `xtoviewangle[centerx] = 0`.

### 4.3 `R_InitLightTables` (zlight, for flats)
```
for i in 0..15:
    startmap := ((LIGHTLEVELS-1-i)*2)*NUMCOLORMAPS/LIGHTLEVELS     // = (15-i)*4
    for j in 0..127:
        scale := FixedDiv(SCREENWIDTH/2*FRACUNIT, (j+1) << LIGHTZSHIFT)   // 160*FRACUNIT
        scale >>= LIGHTSCALESHIFT
        level := startmap - scale/DISTMAP           // integer division
        level := clamp(level, 0, NUMCOLORMAPS-1)
        zlight[i][j] := colormap level
```
`zlight` uses the constant 320 and does not depend on view size or detail.

### 4.4 `R_InitTranslationTables`
There are three 256-byte tables, `translationtables[0..2][256]`. Every index maps to
itself except `0x70..0x7F` (the green ramp):
- table 0: `0x60 + (i & 15)` (gray)
- table 1: `0x40 + (i & 15)` (brown)
- table 2: `0x20 + (i & 15)` (red)

### 4.5 `R_InitSprites` / `R_InitSpriteDefs` / `R_InstallSpriteLump`
`negonearray[0..319] = -1`. (`screenheightarray` is filled in `R_ExecuteSetViewSize`.)
For each sprite name `s` in `sprnames` (138 entries, ch. 00), in order:
```
sprtemp[0..28] := {rotate = -1, lump[0..7] = -1, flip[0..7] = 0xFF}; maxframe := -1
for l in firstspritelump .. lastspritelump:          // lumps between S_START and S_END
    if first 4 chars of lumpname(l) == s:
        frame := name[4]-'A'; rotation := name[5]-'0'
        patched := modifiedgame ? W_GetNumForName(name(l)) : l
        R_InstallSpriteLump(patched, frame, rotation, flipped=false)
        if name[6] != 0:
            R_InstallSpriteLump(l, name[6]-'A', name[7]-'0', flipped=true)
if maxframe == -1: sprites[s].numframes := 0; continue
maxframe++
for each frame f < maxframe:
    rotate == -1 → I_Error "No patches found for %s frame %c"
    rotate == 1  → each lump[r] must be != -1, else I_Error "is missing rotations"
sprites[s].numframes := maxframe; copy sprtemp[0..maxframe-1]
```
`R_InstallSpriteLump(lump, frame, rotation, flipped)`:
```
if frame >= 29 or rotation > 8: I_Error
if frame > maxframe: maxframe := frame
if rotation == 0:
    if rotate == 0 (false): I_Error "has multip rot=0 lump"
    if rotate == 1 (true):  I_Error "has rotations and a rot=0 lump"
    rotate := 0; for r in 0..7: lump[r] := lump - firstspritelump; flip[r] := flipped
    return
if rotate == 0: I_Error "has rotations and a rot=0 lump"
rotate := 1; rotation--
if lump[rotation] != -1: I_Error "has two lumps mapped to it"
lump[rotation] := lump - firstspritelump; flip[rotation] := flipped
```
Stored lump numbers are relative to `firstspritelump`. Sprite rotation 1 faces the
viewer. Later rotations go clockwise around the thing, as seen from above.

---

## 5. View size

### 5.1 `R_SetViewSize(blocks, detail)`
Sets `setsizeneeded = true`, `setblocks = blocks` and `setdetail = detail`. The change
takes effect in `R_ExecuteSetViewSize`, which `D_Display` calls at the start of the next
frame and which `G_DoLoadGame` also calls. `screenblocks` ranges over 3..11 (default 9).
`detailLevel` is 0 for high and 1 for low (default 0). linuxdoom's menu cannot toggle
detail (`M_ChangeDetail` only prints a message), but the config value `detaillevel` is
honored. DOS v1.9 toggles it from the menu. **[DOS≠linux]**: support both detail levels.

### 5.2 `R_ExecuteSetViewSize`
```
setsizeneeded := false
if setblocks == 11: scaledviewwidth := 320; viewheight := 200
else:               scaledviewwidth := setblocks*32; viewheight := (setblocks*168/10) & ~7
detailshift := setdetail
viewwidth   := scaledviewwidth >> detailshift
centery := viewheight/2 ; centerx := viewwidth/2
centerxfrac := centerx << 16 ; centeryfrac := centery << 16
projection := centerxfrac
select drawers (§12): high → R_DrawColumn, R_DrawFuzzColumn, R_DrawTranslatedColumn, R_DrawSpan
                      low  → R_DrawColumnLow, R_DrawFuzzColumnLow, R_DrawTranslatedColumnLow, R_DrawSpanLow
     colfunc := basecolfunc := (column drawer); fuzzcolfunc; transcolfunc; spanfunc
R_InitBuffer(scaledviewwidth, viewheight)
R_InitTextureMapping()
pspritescale  := FRACUNIT*viewwidth/SCREENWIDTH     // int32: 65536*viewwidth fits
pspriteiscale := FRACUNIT*SCREENWIDTH/viewwidth
for i in 0..viewwidth-1: screenheightarray[i] := viewheight
for i in 0..viewheight-1:
    dy := ((i - viewheight/2) << 16) + FRACUNIT/2 ; dy := abs(dy)
    yslope[i] := FixedDiv((viewwidth << detailshift)/2*FRACUNIT, dy)
for i in 0..viewwidth-1:
    cosadj := abs(finecosine[xtoviewangle[i] >> 19])
    distscale[i] := FixedDiv(FRACUNIT, cosadj)
for i in 0..15:                                       // scalelight
    startmap := (15-i)*4
    for j in 0..47:
        level := startmap - j*SCREENWIDTH/(viewwidth << detailshift)/DISTMAP   // left to right, integer
        scalelight[i][j] := colormap clamp(level, 0, 31)
```
**[DOS≠linux]** linuxdoom installs the high-detail fuzz and translated drawers even in
low detail. That produces sprites squeezed into the left half of the view. Use the low
variants given above, as DOS and Chocolate Doom effectively do.

View geometry for each `setblocks` (`viewwindowx`/`viewwindowy` from `R_InitBuffer`):

| blocks | scaledviewwidth | viewheight | viewwindowx | viewwindowy |
|---|---|---|---|---|
| 3 | 96 | 48 | 112 | 60 |
| 4 | 128 | 64 | 96 | 52 |
| 5 | 160 | 80 | 80 | 44 |
| 6 | 192 | 96 | 64 | 36 |
| 7 | 224 | 112 | 48 | 28 |
| 8 | 256 | 128 | 32 | 20 |
| 9 | 288 | 144 | 16 | 12 |
| 10 | 320 | 168 | 0 | 0 |
| 11 | 320 | 200 | 0 | 0 |

In low detail `viewwidth = scaledviewwidth/2`, and every renderer x coordinate covers two
screen pixels.

### 5.3 `R_InitBuffer(width, height)`
```
viewwindowx := (SCREENWIDTH - width) >> 1
columnofs[i] := viewwindowx + i          for i < width   (screen-pixel columns)
viewwindowy := (width == SCREENWIDTH) ? 0 : (SCREENHEIGHT - SBARHEIGHT - height) >> 1
ylookup[i]  := row (i + viewwindowy) of screens[0]   for i < height
```
All 3D drawing writes `screens[0][ylookup[y] + columnofs[x]]`, where `x` is a
screen-pixel column inside the window.

---

## 6. Per-frame setup and geometry helpers (`r_main.c`)

### 6.1 `R_PointOnSide(x, y, node)` → 0 (front) or 1 (back)
This function is also used by game code through `R_PointInSubsector`.
```
if node.dx == 0: return (x <= node.x) ? (node.dy > 0) : (node.dy < 0)
if node.dy == 0: return (y <= node.y) ? (node.dx < 0) : (node.dx > 0)
dx := x - node.x ; dy := y - node.y
if (node.dy ^ node.dx ^ dx ^ dy) & 0x80000000:
    return ((node.dy ^ dx) & 0x80000000) ? 1 : 0
left  := FixedMul(node.dy >> 16, dx)
right := FixedMul(dy, node.dx >> 16)
return (right < left) ? 0 : 1
```
`R_PointOnSegSide(x, y, seg)` is identical, using `lx,ly = seg.v1` and
`ldx = v2.x - v1.x`, `ldy = v2.y - v1.y`.

### 6.2 `R_PointInSubsector(x, y)`
If `numnodes == 0`, return `subsectors[0]`. Otherwise start at `nodenum = numnodes-1` and,
while `!(nodenum & NF_SUBSECTOR)`, set `nodenum = nodes[nodenum].children[R_PointOnSide(x,y,node)]`.
Return `subsectors[nodenum & ~NF_SUBSECTOR]`.

### 6.3 `R_PointToDist(x, y)`
```
dx := abs(x - viewx) ; dy := abs(y - viewy)
if dy > dx: swap(dx, dy)
angle := (tantoangle[FixedDiv(dy, dx) >> DBITS] + ANG90) >> 19     // DBITS = 5
return FixedDiv(dx, finesine[angle])
```
If `dx == dy == 0`, `FixedDiv` overflows to `MAXINT`, and the original reads
`tantoangle` far out of bounds. In that case return 0, which is what the following
`FixedDiv(0, s)` gives for any non-zero `s`.

### 6.4 `R_ScaleFromGlobalAngle(visangle)`
This uses the globals `rw_normalangle`, `rw_distance`, `viewangle`, `projection` and
`detailshift`.
```
anglea := (uint32)(ANG90 + (visangle - viewangle))      // angle_t: UNSIGNED
angleb := (uint32)(ANG90 + (visangle - rw_normalangle))
sinea := finesine[anglea >> 19]        // LOGICAL shift: index 0..8191, never negative
sineb := finesine[angleb >> 19]
num := FixedMul(projection, sineb) << detailshift
den := FixedMul(rw_distance, sinea)
if den > (num >> 16):
    scale := FixedDiv(num, den)
    if scale > 64*FRACUNIT: scale := 64*FRACUNIT
    elif scale < 256: scale := 256
else:
    scale := 64*FRACUNIT
return scale
```
**[QUIRK: preserve]** The clamp to `[256, 64*FRACUNIT]` makes walls very close to the
player, or nearly edge-on, render with the wrong (capped) size.

`anglea`/`angleb` are `angle_t` (unsigned), so an angle `≥ ANG180` gives an index in
4096..8191 (a negative sine), e.g. `angleb = 0x80000000` reads `finesine[4096]`; with an
arithmetic shift a one-column seg whose normal points exactly away from the view would
get the wrong scale. Where the original does index with a negative `int` (out-of-range
reads elsewhere), note that the original tables are laid out
contiguously as `finetangent[4096]` followed by `finesine[10240]`, so
`finesine[-k] == finetangent[4096-k]`. Conversely, `finetangent[4096+k] == finesine[k]`,
and `R_RenderSegLoop` can read that range at extreme angles (§8.3). Implement both tables as one array
`FT[0..14335]`, with `finetangent[i] = FT[i]` and `finesine[i] = FT[4096+i]`, so that
these out-of-range reads give the original values.

### 6.5 `R_SetupFrame(player)`
```
viewplayer := player
viewx := player.mo.x ; viewy := player.mo.y
viewangle := player.mo.angle + viewangleoffset        // viewangleoffset is always 0
extralight := player.extralight                       // 0,1,2 from weapon flashes (ch. 07)
viewz := player.viewz                                 // ch. 04
viewsin := finesine[viewangle>>19] ; viewcos := finecosine[viewangle>>19]
sscount := 0
if player.fixedcolormap != 0:                         // 1 = light amp, 32 = invulnerability (ch. 04)
    fixedcolormap := colormap player.fixedcolormap
    walllights := scalelightfixed ; scalelightfixed[0..47] := fixedcolormap
else:
    fixedcolormap := NULL
framecount++ ; validcount++
```
`validcount` is shared with game code (ch. 05). The renderer increments it once per
frame. This changes no game outcome, because game code increments it before each use.

### 6.6 `R_RenderPlayerView(player)`
```
R_SetupFrame(player)
R_ClearClipSegs(); R_ClearDrawSegs(); R_ClearPlanes(); R_ClearSprites()
NetUpdate()                    // network/input polling; no rendering effect
R_RenderBSPNode(numnodes - 1)
NetUpdate()
R_DrawPlanes()
NetUpdate()
R_DrawMasked()
NetUpdate()
```
`D_Display` (ch. 01) calls this for `displayplayer` when `gamestate == GS_LEVEL`, the
automap is off and `gametic > 0`. It is called after the status bar is drawn and before
the HUD, border, pause patch and menu (§14).

---

## 7. BSP traversal and occlusion (`r_bsp.c`)

### 7.1 State
- `solidsegs[MAXSEGS]`: a sorted list of `{first, last}` column ranges that are fully
  occluded. `newend` is one past the last entry.
- `drawsegs[MAXDRAWSEGS]` with `ds_p` (next free entry).
- `curline`, `frontsector`, `backsector`, `rw_angle1`.

`R_ClearDrawSegs`: `ds_p := 0`.

`R_ClearClipSegs`: `solidsegs[0] = {-0x7fffffff, -1}`, `solidsegs[1] = {viewwidth, 0x7fffffff}`, `newend = 2`.

### 7.2 `R_ClipSolidWallSegment(first, last)`
Arrays are indexed by integer and `S = solidsegs`. Reproduce this exactly, including the
copy at `crunch`:
```
start := 0
while S[start].last < first - 1: start++
if first < S[start].first:
    if last < S[start].first - 1:
        R_StoreWallRange(first, last)            // entirely visible: insert a new post
        next := newend ; newend++
        while next != start: S[next] := S[next-1]; next--
        S[next] := {first, last}
        return
    R_StoreWallRange(first, S[start].first - 1)  // fragment above start
    S[start].first := first
if last <= S[start].last: return
next := start
while last >= S[next+1].first - 1:
    R_StoreWallRange(S[next].last + 1, S[next+1].first - 1)
    next++
    if last <= S[next].last:
        S[start].last := S[next].last
        goto crunch
R_StoreWallRange(S[next].last + 1, last)
S[start].last := last
crunch:
if next == start: return
loop:                                  // C: while (next++ != newend) *++start = *next;
    old := next ; next++
    if old == newend: break
    start++ ; S[start] := S[next]
newend := start + 1
```
The crunch loop copies one more element than needed: the stale entry at the old
`newend`. That entry ends up just beyond the right sentinel `{viewwidth, MAXINT}`. No
search goes past the sentinel, so it never affects output, but `newend` can creep upward.
The original has no bounds check on `MAXSEGS`. Use an array of at least
`SCREENWIDTH + 8` entries.

### 7.3 `R_ClipPassWallSegment(first, last)`
This is the same search, but it stores wall ranges without changing the list:
```
start := 0
while S[start].last < first - 1: start++
if first < S[start].first:
    if last < S[start].first - 1: R_StoreWallRange(first, last); return
    R_StoreWallRange(first, S[start].first - 1)
if last <= S[start].last: return
while last >= S[start+1].first - 1:
    R_StoreWallRange(S[start].last + 1, S[start+1].first - 1)
    start++
    if last <= S[start].last: return
R_StoreWallRange(S[start].last + 1, last)
```

### 7.4 `R_AddLine(seg)`
```
curline := seg
angle1 := R_PointToAngle(v1.x, v1.y) ; angle2 := R_PointToAngle(v2.x, v2.y)   // ch. 02
span := angle1 - angle2                          // uint32
if span >= ANG180: return                        // back side (backface cull)
rw_angle1 := angle1                              // unclipped global angle of v1
angle1 -= viewangle ; angle2 -= viewangle
tspan := angle1 + clipangle
if tspan > 2*clipangle:
    tspan -= 2*clipangle
    if tspan >= span: return                     // entirely off the left edge
    angle1 := clipangle
tspan := clipangle - angle2
if tspan > 2*clipangle:
    tspan -= 2*clipangle
    if tspan >= span: return                     // entirely off the right edge
    angle2 := -clipangle                         // uint32 negate
x1 := viewangletox[(angle1 + ANG90) >> 19]
x2 := viewangletox[(angle2 + ANG90) >> 19]
if x1 == x2: return                              // covers no pixel column
backsector := seg.backsector
if backsector == NULL: goto clipsolid
if backsector.ceilingheight <= frontsector.floorheight
   or backsector.floorheight >= frontsector.ceilingheight: goto clipsolid   // closed door
if backsector.ceilingheight != frontsector.ceilingheight
   or backsector.floorheight != frontsector.floorheight: goto clippass      // window
if backsector.ceilingpic == frontsector.ceilingpic
   and backsector.floorpic == frontsector.floorpic
   and backsector.lightlevel == frontsector.lightlevel
   and seg.sidedef.midtexture == 0:
    return                                       // invisible line: not drawn, not mapped
clippass:  R_ClipPassWallSegment(x1, x2 - 1); return
clipsolid: R_ClipSolidWallSegment(x1, x2 - 1)
```
All comparisons in this function are unsigned (`angle_t`).

### 7.5 `R_CheckBBox(bspcoord)` → may the box be visible?
```
boxx := (viewx <= box[LEFT]) ? 0 : (viewx < box[RIGHT]) ? 1 : 2
boxy := (viewy >= box[TOP]) ? 0 : (viewy > box[BOTTOM]) ? 1 : 2
boxpos := (boxy << 2) + boxx
if boxpos == 5: return true                      // viewpoint inside the box
checkcoord[12][4] = { {3,0,2,1}, {3,0,2,0}, {3,1,2,0}, {0,0,0,0},
                      {2,0,2,1}, {0,0,0,0}, {3,1,3,0}, {0,0,0,0},
                      {2,0,3,1}, {2,1,3,1}, {2,1,3,0}, {0,0,0,0} }
x1 := box[cc[boxpos][0]] ; y1 := box[cc[boxpos][1]]
x2 := box[cc[boxpos][2]] ; y2 := box[cc[boxpos][3]]
angle1 := R_PointToAngle(x1, y1) - viewangle
angle2 := R_PointToAngle(x2, y2) - viewangle
span := angle1 - angle2
if span >= ANG180: return true
(same two edge clips as R_AddLine, but returning false instead of plain return)
sx1 := viewangletox[(angle1 + ANG90) >> 19]
sx2 := viewangletox[(angle2 + ANG90) >> 19]
if sx1 == sx2: return false
sx2--
start := 0
while S[start].last < sx2: start++
if sx1 >= S[start].first and sx2 <= S[start].last: return false
return true
```

### 7.6 `R_Subsector(num)`
```
sscount++
sub := subsectors[num] ; frontsector := sub.sector
floorplane   := (frontsector.floorheight < viewz)
                ? R_FindPlane(floorheight, floorpic, lightlevel) : NULL
ceilingplane := (frontsector.ceilingheight > viewz or frontsector.ceilingpic == skyflatnum)
                ? R_FindPlane(ceilingheight, ceilingpic, lightlevel) : NULL
R_AddSprites(frontsector)
for each seg in segs[firstline .. firstline+numlines-1], in order: R_AddLine(seg)
```

### 7.7 `R_RenderBSPNode(bspnum)`
```
if bspnum & NF_SUBSECTOR:
    R_Subsector(bspnum == -1 ? 0 : bspnum & ~NF_SUBSECTOR)   // -1 only when numnodes == 0
    return
node := nodes[bspnum]
side := R_PointOnSide(viewx, viewy, node)
R_RenderBSPNode(node.children[side])
if R_CheckBBox(node.bbox[side ^ 1]): R_RenderBSPNode(node.children[side ^ 1])
```
Children are uint16 values. `bspnum` is an int, so the root call with `numnodes-1 = -1`
is the only way to reach the −1 case. The front-to-back order of this traversal
determines the drawseg order, the visplane order and the sprite projection order.

---

## 8. Walls (`r_segs.c`)

### 8.1 Globals
- `rw_x`, `rw_stopx`, `rw_scale`, `rw_scalestep`, `rw_distance`, `rw_normalangle`,
  `rw_centerangle` and `rw_offset`;
- `rw_midtexturemid`, `rw_toptexturemid` and `rw_bottomtexturemid`;
- `worldtop`, `worldbottom`, `worldhigh` and `worldlow`;
- `topfrac`/`topstep`, `bottomfrac`/`bottomstep`, `pixhigh`/`pixhighstep` and
  `pixlow`/`pixlowstep`;
- the flags `segtextured`, `markfloor`, `markceiling` and `maskedtexture`;
- the texture numbers `toptexture`, `bottomtexture` and `midtexture`;
- `walllights` and `maskedtexturecol`.

`ceilingclip[x]` and `floorclip[x]` (int16, per column) hold the nearest occluding row
above and below. `R_ClearPlanes` resets them to −1 and `viewheight`.

**Openings** are an int16 pool, `openings[MAXOPENINGS]`, with a cursor `lastopening`.
Drawseg clip arrays are references of the form "pool or constant array, plus a base", such
that element `[x]` for `x` in `x1..x2` is `array[base + x]`. The constant arrays are
`screenheightarray` (all `viewheight`) and `negonearray` (all −1).

### 8.2 `R_StoreWallRange(start, stop)`
```
if ds_p == MAXDRAWSEGS: return                   // silent: further walls are not drawn [QUIRK: preserve]
sidedef := curline.sidedef ; linedef := curline.linedef
linedef.flags |= ML_MAPPED

rw_normalangle := curline.angle + ANG90
offsetangle := (uint32) abs((int32)(rw_normalangle - rw_angle1))   // abs(MININT) = MININT
if offsetangle > ANG90: offsetangle := ANG90
distangle := ANG90 - offsetangle
hyp := R_PointToDist(curline.v1.x, curline.v1.y)
rw_distance := FixedMul(hyp, finesine[distangle >> 19])

ds.x1 := rw_x := start ; ds.x2 := stop ; ds.curline := curline
rw_stopx := stop + 1
ds.scale1 := rw_scale := R_ScaleFromGlobalAngle(viewangle + xtoviewangle[start])
if stop > start:
    ds.scale2 := R_ScaleFromGlobalAngle(viewangle + xtoviewangle[stop])
    ds.scalestep := rw_scalestep := (ds.scale2 - rw_scale) / (stop - start)   // C division, truncates
else:
    ds.scale2 := ds.scale1                       // rw_scalestep keeps its previous value (unused)

worldtop := frontsector.ceilingheight - viewz
worldbottom := frontsector.floorheight - viewz
midtexture := toptexture := bottomtexture := maskedtexture := 0
ds.maskedtexturecol := NULL

if backsector == NULL:                           // one-sided
    midtexture := texturetranslation[sidedef.midtexture]
    markfloor := markceiling := true
    if linedef.flags & ML_DONTPEGBOTTOM:
        rw_midtexturemid := frontsector.floorheight + textureheight[sidedef.midtexture] - viewz
    else:
        rw_midtexturemid := worldtop
    rw_midtexturemid += sidedef.rowoffset
    ds.silhouette := SIL_BOTH
    ds.sprtopclip := screenheightarray ; ds.sprbottomclip := negonearray
    ds.bsilheight := MAXINT ; ds.tsilheight := MININT
else:                                            // two-sided
    ds.sprtopclip := ds.sprbottomclip := NULL
    ds.silhouette := 0
    if frontsector.floorheight > backsector.floorheight:
        ds.silhouette := SIL_BOTTOM ; ds.bsilheight := frontsector.floorheight
    elif backsector.floorheight > viewz:
        ds.silhouette := SIL_BOTTOM ; ds.bsilheight := MAXINT
    if frontsector.ceilingheight < backsector.ceilingheight:
        ds.silhouette |= SIL_TOP ; ds.tsilheight := frontsector.ceilingheight
    elif backsector.ceilingheight < viewz:
        ds.silhouette |= SIL_TOP ; ds.tsilheight := MININT
    if backsector.ceilingheight <= frontsector.floorheight:
        ds.sprbottomclip := negonearray ; ds.bsilheight := MAXINT ; ds.silhouette |= SIL_BOTTOM
    if backsector.floorheight >= frontsector.ceilingheight:
        ds.sprtopclip := screenheightarray ; ds.tsilheight := MININT ; ds.silhouette |= SIL_TOP

    worldhigh := backsector.ceilingheight - viewz
    worldlow  := backsector.floorheight - viewz
    if frontsector.ceilingpic == skyflatnum and backsector.ceilingpic == skyflatnum:
        worldtop := worldhigh                    // sky hack: no upper texture between two skies

    markfloor := (worldlow != worldbottom or backsector.floorpic != frontsector.floorpic
                  or backsector.lightlevel != frontsector.lightlevel)
    markceiling := (worldhigh != worldtop or backsector.ceilingpic != frontsector.ceilingpic
                  or backsector.lightlevel != frontsector.lightlevel)
    if backsector.ceilingheight <= frontsector.floorheight
       or backsector.floorheight >= frontsector.ceilingheight:
        markceiling := markfloor := true         // closed door

    if worldhigh < worldtop:
        toptexture := texturetranslation[sidedef.toptexture]
        if linedef.flags & ML_DONTPEGTOP: rw_toptexturemid := worldtop
        else: rw_toptexturemid := backsector.ceilingheight + textureheight[sidedef.toptexture] - viewz
    if worldlow > worldbottom:
        bottomtexture := texturetranslation[sidedef.bottomtexture]
        if linedef.flags & ML_DONTPEGBOTTOM: rw_bottomtexturemid := worldtop   // NB: after sky hack
        else: rw_bottomtexturemid := worldlow
    rw_toptexturemid += sidedef.rowoffset
    rw_bottomtexturemid += sidedef.rowoffset

    if sidedef.midtexture != 0:                  // masked mid texture
        maskedtexture := true
        maskedtexturecol := ds.maskedtexturecol := pool ref with base = lastopening - rw_x
        lastopening += rw_stopx - rw_x

segtextured := midtexture | toptexture | bottomtexture | maskedtexture
if segtextured:
    offsetangle := rw_normalangle - rw_angle1
    if offsetangle > ANG180: offsetangle := -offsetangle      // uint32
    if offsetangle > ANG90: offsetangle := ANG90
    rw_offset := FixedMul(hyp, finesine[offsetangle >> 19])
    if rw_normalangle - rw_angle1 < ANG180: rw_offset := -rw_offset
    rw_offset += sidedef.textureoffset + curline.offset
    rw_centerangle := ANG90 + viewangle - rw_normalangle
    if fixedcolormap == NULL:
        lightnum := (frontsector.lightlevel >> 4) + extralight
        if curline.v1.y == curline.v2.y: lightnum--          // horizontal wall: darker
        elif curline.v1.x == curline.v2.x: lightnum++        // vertical wall: brighter
        walllights := scalelight[clamp(lightnum, 0, 15)]

if frontsector.floorheight >= viewz: markfloor := false
if frontsector.ceilingheight <= viewz and frontsector.ceilingpic != skyflatnum: markceiling := false

worldtop >>= 4 ; worldbottom >>= 4                           // arithmetic
topstep    := -FixedMul(rw_scalestep, worldtop)
topfrac    := (centeryfrac >> 4) - FixedMul(worldtop, rw_scale)
bottomstep := -FixedMul(rw_scalestep, worldbottom)
bottomfrac := (centeryfrac >> 4) - FixedMul(worldbottom, rw_scale)
if backsector != NULL:
    worldhigh >>= 4 ; worldlow >>= 4
    if worldhigh < worldtop:
        pixhigh := (centeryfrac >> 4) - FixedMul(worldhigh, rw_scale)
        pixhighstep := -FixedMul(rw_scalestep, worldhigh)
    if worldlow > worldbottom:
        pixlow := (centeryfrac >> 4) - FixedMul(worldlow, rw_scale)
        pixlowstep := -FixedMul(rw_scalestep, worldlow)

if markceiling: ceilingplane := R_CheckPlane(ceilingplane, rw_x, rw_stopx - 1)
if markfloor:   floorplane   := R_CheckPlane(floorplane,   rw_x, rw_stopx - 1)
R_RenderSegLoop()

if ((ds.silhouette & SIL_TOP) or maskedtexture) and ds.sprtopclip == NULL:
    copy ceilingclip[start .. rw_stopx-1] to pool[lastopening ..]
    ds.sprtopclip := pool ref, base = lastopening - start ; lastopening += rw_stopx - start
if ((ds.silhouette & SIL_BOTTOM) or maskedtexture) and ds.sprbottomclip == NULL:
    copy floorclip[start .. rw_stopx-1] likewise ; ds.sprbottomclip := ... ; lastopening += rw_stopx - start
if maskedtexture and !(ds.silhouette & SIL_TOP):    ds.silhouette |= SIL_TOP ;    ds.tsilheight := MININT
if maskedtexture and !(ds.silhouette & SIL_BOTTOM): ds.silhouette |= SIL_BOTTOM ; ds.bsilheight := MAXINT
ds_p++
```
Notes:
- The texture **height** used for pegging is that of the *untranslated* texture number
  (`sidedef.midtexture`, `sidedef.toptexture`). The texture **drawn** is the translated one.
- A texture index of 0 means "no texture". Texture 0 in the IWAD is a real texture
  (`AASHITTY`/`AASTINKY`), but it can never be drawn. If a map needs an upper or lower
  texture and has `-`, nothing is drawn there, the floor and ceiling marking leaves a
  gap, and the previous frame shows through (HOM) **[QUIRK: preserve]**.
- `drawseg.bsilheight` and `tsilheight` stay stale when they are not set here. They are
  read only after the silhouette test, so stale values are harmless.
- Openings overflow: there is no check here. Under RANGECHECK, `R_DrawPlanes` errors
  afterwards (§10.4). Make the pool large enough to survive one overflowing frame (for
  example 4×), then raise the same `I_Error`.

### 8.3 `R_RenderSegLoop()`
```
while rw_x < rw_stopx:
    yl := (topfrac + HEIGHTUNIT - 1) >> 12
    if yl < ceilingclip[rw_x] + 1: yl := ceilingclip[rw_x] + 1
    if markceiling:
        top := ceilingclip[rw_x] + 1 ; bottom := yl - 1
        if bottom >= floorclip[rw_x]: bottom := floorclip[rw_x] - 1
        if top <= bottom: ceilingplane.top[rw_x] := top ; ceilingplane.bottom[rw_x] := bottom
    yh := bottomfrac >> 12
    if yh >= floorclip[rw_x]: yh := floorclip[rw_x] - 1
    if markfloor:
        top := yh + 1 ; bottom := floorclip[rw_x] - 1
        if top <= ceilingclip[rw_x]: top := ceilingclip[rw_x] + 1
        if top <= bottom: floorplane.top[rw_x] := top ; floorplane.bottom[rw_x] := bottom
    if segtextured:
        angle := (rw_centerangle + xtoviewangle[rw_x]) >> 19          // unsigned, 0..8191
        texturecolumn := (rw_offset - FixedMul(finetangent[angle], rw_distance)) >> 16
             // finetangent[angle] for angle >= 4096 reads finesine[angle-4096] (contiguous table, §6.4)
        index := rw_scale >> 12 (unsigned) ; if index >= 48: index := 47
        dc_colormap := walllights[index]
        dc_x := rw_x
        dc_iscale := (int32)(0xFFFFFFFF / (uint32)rw_scale)
    if midtexture:
        dc_yl := yl ; dc_yh := yh ; dc_texturemid := rw_midtexturemid
        dc_source := R_GetColumn(midtexture, texturecolumn) ; colfunc()
        ceilingclip[rw_x] := viewheight ; floorclip[rw_x] := -1
    else:
        if toptexture:
            mid := pixhigh >> 12 ; pixhigh += pixhighstep
            if mid >= floorclip[rw_x]: mid := floorclip[rw_x] - 1
            if mid >= yl:
                dc_yl := yl ; dc_yh := mid ; dc_texturemid := rw_toptexturemid
                dc_source := R_GetColumn(toptexture, texturecolumn) ; colfunc()
                ceilingclip[rw_x] := mid
            else: ceilingclip[rw_x] := yl - 1
        elif markceiling: ceilingclip[rw_x] := yl - 1
        if bottomtexture:
            mid := (pixlow + HEIGHTUNIT - 1) >> 12 ; pixlow += pixlowstep
            if mid <= ceilingclip[rw_x]: mid := ceilingclip[rw_x] + 1
            if mid <= yh:
                dc_yl := mid ; dc_yh := yh ; dc_texturemid := rw_bottomtexturemid
                dc_source := R_GetColumn(bottomtexture, texturecolumn) ; colfunc()
                floorclip[rw_x] := mid
            else: floorclip[rw_x] := yh + 1
        elif markfloor: floorclip[rw_x] := yh + 1
        if maskedtexture: maskedtexturecol[rw_x] := (int16) texturecolumn
    rw_scale += rw_scalestep ; topfrac += topstep ; bottomfrac += bottomstep
    rw_x++
```
`ceilingplane.top[]`/`bottom[]` are bytes (§10.1). `colfunc` must not modify `dc_x`
(§12.2). The column drawer returns without drawing when `dc_yh < dc_yl`. Wall columns
are drawn immediately, front to back. Because every wall column is clipped against
`ceilingclip`/`floorclip`, there is no overdraw.

### 8.4 `R_RenderMaskedSegRange(ds, x1, x2)`
This is called from `R_DrawSprite` and `R_DrawMasked` (§11).
```
curline := ds.curline ; frontsector := curline.frontsector ; backsector := curline.backsector
texnum := texturetranslation[curline.sidedef.midtexture]
lightnum := (frontsector.lightlevel >> 4) + extralight ; fake contrast ±1 as in 8.2
walllights := scalelight[clamp(lightnum, 0, 15)]          // set even if fixedcolormap
maskedtexturecol := ds.maskedtexturecol
rw_scalestep := ds.scalestep
spryscale := ds.scale1 + (x1 - ds.x1) * rw_scalestep
mfloorclip := ds.sprbottomclip ; mceilingclip := ds.sprtopclip
if curline.linedef.flags & ML_DONTPEGBOTTOM:
    dc_texturemid := max(frontsector.floorheight, backsector.floorheight) + textureheight[texnum] - viewz
else:
    dc_texturemid := min(frontsector.ceilingheight, backsector.ceilingheight) - viewz
dc_texturemid += curline.sidedef.rowoffset
if fixedcolormap: dc_colormap := fixedcolormap
for dc_x in x1 .. x2:
    if maskedtexturecol[dc_x] != MAXSHORT:
        if !fixedcolormap:
            index := min(spryscale >> 12 (unsigned), 47) ; dc_colormap := walllights[index]
        sprtopscreen := centeryfrac - FixedMul(dc_texturemid, spryscale)
        dc_iscale := (int32)(0xFFFFFFFF / (uint32)spryscale)
        col := R_GetColumn(texnum, maskedtexturecol[dc_x]) - 3      // a post list (§3.1, Medusa)
        R_DrawMaskedColumn(col)
        maskedtexturecol[dc_x] := MAXSHORT                         // drawn; never draw again
    spryscale += rw_scalestep
```
A masked mid texture is drawn **once vertically**, with no tiling: the column's posts
are positioned relative to `dc_texturemid` **[QUIRK: preserve]**. Here `textureheight` is
that of the *translated* texture. Unlike in §8.2, `spryscale` accumulates `scalestep`
from `scale1` rather than being recomputed, so it can differ slightly from the wall's
`rw_scale` (keep it as specified). `maskedtexturecol` values are stored as int16, so
`MAXSHORT` is a sentinel that a real column (after `& widthmask`) can never collide with,
except with columns ≥ 32767, which is impossible.

---

## 9. Masked column primitive (`r_things.c`)

### 9.1 `R_DrawMaskedColumn(column)`
This uses the globals `sprtopscreen`, `spryscale`, `mfloorclip`, `mceilingclip`, `dc_x`
and `dc_texturemid`.
```
basetexturemid := dc_texturemid
p := column
while byte[p] != 0xFF:
    topdelta := byte[p] ; length := byte[p+1]
    topscreen    := sprtopscreen + spryscale * topdelta      // int32 multiply, wraps
    bottomscreen := topscreen + spryscale * length
    dc_yl := (topscreen + FRACUNIT - 1) >> 16
    dc_yh := (bottomscreen - 1) >> 16
    if dc_yh >= mfloorclip[dc_x]:  dc_yh := mfloorclip[dc_x] - 1
    if dc_yl <= mceilingclip[dc_x]: dc_yl := mceilingclip[dc_x] + 1
    if dc_yl <= dc_yh:
        dc_source := p + 3
        dc_texturemid := basetexturemid - (topdelta << 16)
        colfunc()
    p += length + 4
dc_texturemid := basetexturemid
```

---

## 10. Floors, ceilings and sky (`r_plane.c`, `r_sky.c`)

### 10.1 Visplanes
```
visplane { height: fixed; picnum: int; lightlevel: int; minx, maxx: int;
           top[-1..320]: byte; bottom[-1..320]: byte }     // the pads at -1 and 320 are real storage
```
`visplanes[MAXVISPLANES]`, cursor `lastvisplane`. `top[x] == 0xFF` means "column `x` not
in this plane". Initialize all `bottom[]` bytes to 0 at program start. They are never
reset, and the original relies on them never being 0xFF (§10.5).

### 10.2 `R_ClearPlanes`
```
for i < viewwidth: floorclip[i] := viewheight ; ceilingclip[i] := -1
lastvisplane := 0 ; lastopening := 0
cachedheight[0..199] := 0
angle := (viewangle - ANG90) >> 19
basexscale :=  FixedDiv(finecosine[angle], centerxfrac)
baseyscale := -FixedDiv(finesine[angle],   centerxfrac)
```

### 10.3 `R_FindPlane(height, picnum, lightlevel)`
```
if picnum == skyflatnum: height := 0 ; lightlevel := 0      // all sky planes merge
for check in visplanes[0 .. lastvisplane-1]:
    if height == check.height and picnum == check.picnum and lightlevel == check.lightlevel:
        return check
if lastvisplane == MAXVISPLANES: I_Error("R_FindPlane: no more visplanes")   [QUIRK: preserve]
new := visplanes[lastvisplane++]
new.height, picnum, lightlevel := args ; new.minx := SCREENWIDTH ; new.maxx := -1
new.top[0..319] := 0xFF                                     // memset of top[] only (not pads)
return new
```
The memset covers `sizeof(top)` = 320 bytes, so `top[0..319]` are cleared and the pads
are not.

### 10.4 `R_CheckPlane(pl, start, stop)`
```
if start < pl.minx: intrl := pl.minx ; unionl := start
else:               unionl := pl.minx ; intrl := start
if stop > pl.maxx:  intrh := pl.maxx ; unionh := stop
else:               unionh := pl.maxx ; intrh := stop
x := intrl
while x <= intrh and pl.top[x] == 0xFF: x++
if x > intrh:                       // no overlap with already-used columns
    pl.minx := unionl ; pl.maxx := unionh ; return pl
new := visplanes[lastvisplane++]    // NO overflow check in the original
new.height, picnum, lightlevel := pl's ; new.minx := start ; new.maxx := stop
new.top[0..319] := 0xFF
return new
```
**Visplane overflow [QUIRK: preserve].** `R_FindPlane` errors when it is about to create
plane 129. `R_CheckPlane` can create planes beyond 128 without a check, which in the
original corrupts the memory that follows. linuxdoom (RANGECHECK) then calls
`I_Error("R_DrawPlanes: visplane overflow (%i)")` at the start of `R_DrawPlanes` if
`lastvisplane > MAXVISPLANES`. Implement it like this: allocate spare planes, let
`R_CheckPlane` use them, and in `R_DrawPlanes` raise that error. Also at the start of
`R_DrawPlanes`, raise `"R_DrawPlanes: drawsegs overflow"` if `ds_p > MAXDRAWSEGS`, which
cannot happen, and `"R_DrawPlanes: opening overflow (%i)"` if
`lastopening > MAXOPENINGS`. DOS v1.9 has no RANGECHECK and crashes or corrupts in these
cases. An `I_Error` is the accepted conforming behavior, and Chocolate Doom does the same.

### 10.5 `R_MakeSpans(x, t1, b1, t2, b2)`
Columns `x-1` (`t1,b1`) and `x` (`t2,b2`) are compared. Spans that end at `x-1` are
emitted, and spans that start at `x` are opened.
```
while t1 < t2 and t1 <= b1: R_MapPlane(t1, spanstart[t1], x-1); t1++
while b1 > b2 and b1 >= t1: R_MapPlane(b1, spanstart[b1], x-1); b1--
while t2 < t1 and t2 <= b2: spanstart[t2] := x; t2++
while b2 > b1 and b2 >= t2: spanstart[b2] := x; b2--
```
All values are ints (bytes widened). An empty column has `t = 255`. Its `b` is a stale
value < 255, so the loops behave as "nothing there".

### 10.6 `R_DrawPlanes`
```
(RANGECHECK errors, §10.4)
for pl in visplanes[0 .. lastvisplane-1], in creation order:
    if pl.minx > pl.maxx: continue
    if pl.picnum == skyflatnum:                         // sky
        dc_iscale := pspriteiscale >> detailshift
        dc_colormap := colormaps (map 0)                 // ALWAYS full bright, even with fixedcolormap
        dc_texturemid := skytexturemid                  // 100*FRACUNIT
        for x in pl.minx .. pl.maxx:
            dc_yl := pl.top[x] ; dc_yh := pl.bottom[x]
            if dc_yl <= dc_yh:
                angle := (viewangle + xtoviewangle[x]) >> ANGLETOSKYSHIFT    // 0..1023
                dc_x := x ; dc_source := R_GetColumn(skytexture, angle)
                colfunc()
        continue
    ds_source := flat lump (firstflat + flattranslation[pl.picnum])
    planeheight := abs(pl.height - viewz)
    light := clamp((pl.lightlevel >> 4) + extralight, 0, 15)
    planezlight := zlight[light]
    pl.top[pl.maxx + 1] := 0xFF ; pl.top[pl.minx - 1] := 0xFF
    for x in pl.minx .. pl.maxx + 1:
        R_MakeSpans(x, pl.top[x-1], pl.bottom[x-1], pl.top[x], pl.bottom[x])
```
The sky uses `colormaps` map 0 directly, so invulnerability does not invert the sky
**[QUIRK: preserve]**. A sky column has 128 texels with `& 127` wrap. On screen row `y`, the
texel row is `((100<<16) + (y - centery)*iscale) >> 16 & 127`. In full screen (centery
100, iscale 1.0), row `y` shows texel row `y`, so rows ≥128 repeat the top of the sky. With
the status bar (centery 84), row 0 shows texel 16. In reduced views `iscale = 320/viewwidth`
(for example 72817 for blocks 9), so the sky is shrunk vertically, while horizontally it
always spans 256 texture columns over the 90° FOV. These are the "sky stretch/repeat"
artifacts **[QUIRK: preserve]**. Floors that use `F_SKY1` are also drawn as sky.

### 10.7 `R_MapPlane(y, x1, x2)`
```
if planeheight != cachedheight[y]:
    cachedheight[y] := planeheight
    distance := cacheddistance[y] := FixedMul(planeheight, yslope[y])
    ds_xstep := cachedxstep[y] := FixedMul(distance, basexscale)
    ds_ystep := cachedystep[y] := FixedMul(distance, baseyscale)
else:
    distance := cacheddistance[y] ; ds_xstep := cachedxstep[y] ; ds_ystep := cachedystep[y]
length := FixedMul(distance, distscale[x1])
angle := (viewangle + xtoviewangle[x1]) >> 19
ds_xfrac :=  viewx + FixedMul(finecosine[angle], length)
ds_yfrac := -viewy - FixedMul(finesine[angle], length)
if fixedcolormap: ds_colormap := fixedcolormap
else: index := min(distance >> 20 (unsigned), 127) ; ds_colormap := planezlight[index]
ds_y := y ; ds_x1 := x1 ; ds_x2 := x2
spanfunc()
```
`planeheight` is always > 0 for drawn planes. A floor plane exists only if its height is
below `viewz`, and a non-sky ceiling plane only if its height is above `viewz`. So the
cache, which is cleared to 0 every frame, is never falsely hit.

### 10.8 Sky texture selection (`r_sky.c`, `g_game.c`)
- `skyflatnum = R_FlatNumForName("F_SKY1")` is set in `G_DoLoadLevel`.
- In `G_InitNew`, for `commercial` (Doom II/Final Doom): `SKY3`, or `SKY1` if `gamemap < 12`,
  or else `SKY2` if `gamemap < 21`. Otherwise by episode: 1→`SKY1`, 2→`SKY2`, 3→`SKY3`,
  4→`SKY4`.
- linuxdoom also repeats the commercial rule in `G_DoLoadLevel` on every level load.
  **[DOS≠linux]** In DOS `DOOM2.EXE` v1.9 the sky is set **only** in `G_InitNew` (new game,
  warp, or loading a savegame). When you play from MAP11 into MAP12, the sky stays `SKY1`
  ("sky never changes" bug). Chocolate Doom emulates this for v1.9. Make this behavior
  selectable, with the v1.9 behavior as the default for Doom II.

---

## 11. Things (`r_things.c`)

### 11.1 Vissprites
```
vissprite { x1, x2: int; gx, gy, gz, gzt: fixed; startfrac, scale, xiscale, texturemid: fixed;
            patch: int (relative to firstspritelump); colormap: ref or NULL (= shadow);
            mobjflags: int }
```
`R_ClearSprites`: `vissprite_p := 0`. `R_NewVisSprite`: if `vissprite_p == MAXVISSPRITES`,
return a scratch `overflowsprite` (written, never drawn: sprites beyond 128 per frame
vanish **[QUIRK: preserve]**). Otherwise return `vissprites[vissprite_p++]`.

### 11.2 `R_AddSprites(sec)`
```
if sec.validcount == validcount: return          // already done via another subsector
sec.validcount := validcount
lightnum := (sec.lightlevel >> 4) + extralight
spritelights := scalelight[clamp(lightnum, 0, 15)]
for thing in sec.thinglist (via snext, list order, ch. 04): R_ProjectSprite(thing)
```
All things linked into a sector are projected when the **first** subsector of that
sector is visited in BSP order, whether or not their own subsector is visible.

### 11.3 `R_ProjectSprite(thing)`
```
tr_x := thing.x - viewx ; tr_y := thing.y - viewy
gxt := FixedMul(tr_x, viewcos) ; gyt := -FixedMul(tr_y, viewsin)
tz := gxt - gyt
if tz < MINZ: return
xscale := FixedDiv(projection, tz)
gxt := -FixedMul(tr_x, viewsin) ; gyt := FixedMul(tr_y, viewcos)
tx := -(gyt + gxt)
if abs(tx) > (tz << 2): return                    // tz<<2 wraps for tz >= 8192 units [QUIRK: preserve]
sprframe := sprites[thing.sprite].spriteframes[thing.frame & FF_FRAMEMASK]
if sprframe.rotate:
    ang := R_PointToAngle(thing.x, thing.y)
    rot := (ang - thing.angle + (uint32)(ANG45/2)*9) >> 29       // uint32 arithmetic
    lump := sprframe.lump[rot] ; flip := sprframe.flip[rot]
else:
    lump := sprframe.lump[0] ; flip := sprframe.flip[0]
tx -= spriteoffset[lump]
x1 := (centerxfrac + FixedMul(tx, xscale)) >> 16
if x1 > viewwidth: return                         // note '>' not '>='
tx += spritewidth[lump]
x2 := ((centerxfrac + FixedMul(tx, xscale)) >> 16) - 1
if x2 < 0: return
vis := R_NewVisSprite()
vis.mobjflags := thing.flags
vis.scale := xscale << detailshift
vis.gx := thing.x ; vis.gy := thing.y ; vis.gz := thing.z
vis.gzt := thing.z + spritetopoffset[lump]
vis.texturemid := vis.gzt - viewz
vis.x1 := max(x1, 0) ; vis.x2 := min(x2, viewwidth - 1)
iscale := FixedDiv(FRACUNIT, xscale)
if flip: vis.startfrac := spritewidth[lump] - 1 ; vis.xiscale := -iscale
else:    vis.startfrac := 0 ;                     vis.xiscale := iscale
if vis.x1 > x1: vis.startfrac += vis.xiscale * (vis.x1 - x1)
vis.patch := lump
if thing.flags & MF_SHADOW:           vis.colormap := NULL         // fuzz
elif fixedcolormap:                   vis.colormap := fixedcolormap
elif thing.frame & FF_FULLBRIGHT:     vis.colormap := colormaps (map 0)
else: index := min(xscale >> (12 - detailshift), 47) ; vis.colormap := spritelights[index]
```
In the RANGECHECK build, an invalid sprite number or a frame ≥ `numframes` is an
`I_Error`. A thing with `x1 == viewwidth` still uses up a vissprite and draws nothing
(`x1 > x2`). Invulnerability and light amp therefore also recolor full-bright sprites,
but not shadow sprites.

### 11.4 `R_DrawVisSprite(vis, x1, x2)`
```
patch := sprite lump (vis.patch + firstspritelump)
dc_colormap := vis.colormap
if dc_colormap == NULL: colfunc := fuzzcolfunc
elif vis.mobjflags & MF_TRANSLATION:
    colfunc := transcolfunc                                   // [DOS≠linux]: linuxdoom uses the high-detail
                                                              //  R_DrawTranslatedColumn directly
    dc_translation := translationtables[((vis.mobjflags & MF_TRANSLATION) >> 26) - 1]
dc_iscale := abs(vis.xiscale) >> detailshift
dc_texturemid := vis.texturemid
frac := vis.startfrac
spryscale := vis.scale
sprtopscreen := centeryfrac - FixedMul(dc_texturemid, spryscale)
for dc_x in vis.x1 .. vis.x2:
    texturecolumn := frac >> 16
    (RANGECHECK: texturecolumn outside 0..width-1 → I_Error "R_DrawSpriteRange: bad texturecolumn")
    R_DrawMaskedColumn(patch column texturecolumn)
    frac += vis.xiscale
colfunc := basecolfunc
```
The `x1`, `x2` parameters are ignored, and `vis.x1..x2` are used instead.

### 11.5 `R_SortVisSprites`
This is a selection sort into a doubly linked list `vsprsortedhead`. It repeats `count`
times: scan the remaining unsorted list (in projection order) for the entry with the
**strictly** smallest `scale`, starting from `bestscale = MAXINT`, remove it, and append
it at the tail. The result is in ascending scale (far to near). Among equal scales, the
earlier-projected sprite comes first. Any stable sort by ascending `scale` gives the
same order.

### 11.6 `R_DrawSprite(spr)`
```
clipbot[x] := cliptop[x] := -2   for x in spr.x1..spr.x2
for ds from drawsegs[ds_p-1] down to drawsegs[0]:   // last-created (farthest) first; its clip
                                                    //  snapshot already includes all nearer occluders
    if ds.x1 > spr.x2 or ds.x2 < spr.x1 or (ds.silhouette == 0 and ds.maskedtexturecol == NULL):
        continue
    r1 := max(ds.x1, spr.x1) ; r2 := min(ds.x2, spr.x2)
    lowscale := min(ds.scale1, ds.scale2) ; scale := max(ds.scale1, ds.scale2)
    if scale < spr.scale
       or (lowscale < spr.scale and R_PointOnSegSide(spr.gx, spr.gy, ds.curline) == 0):
        if ds.maskedtexturecol: R_RenderMaskedSegRange(ds, r1, r2)   // seg is behind: draw its masked part now
        continue
    silhouette := ds.silhouette
    if spr.gz  >= ds.bsilheight: silhouette &= ~SIL_BOTTOM
    if spr.gzt <= ds.tsilheight: silhouette &= ~SIL_TOP
    if silhouette == 1: for x in r1..r2: if clipbot[x] == -2: clipbot[x] := ds.sprbottomclip[x]
    elif silhouette == 2: for x in r1..r2: if cliptop[x] == -2: cliptop[x] := ds.sprtopclip[x]
    elif silhouette == 3: for x in r1..r2:
        if clipbot[x] == -2: clipbot[x] := ds.sprbottomclip[x]
        if cliptop[x] == -2: cliptop[x] := ds.sprtopclip[x]
for x in spr.x1..spr.x2:
    if clipbot[x] == -2: clipbot[x] := viewheight
    if cliptop[x] == -2: cliptop[x] := -1
mfloorclip := clipbot ; mceilingclip := cliptop
R_DrawVisSprite(spr, spr.x1, spr.x2)
```
**[QUIRK: preserve]** There is no per-pixel depth. A sprite is clipped as a whole
against wall silhouettes, using only the drawseg scale range and, when ambiguous, the
side of the seg that the sprite's origin is on. Sorting is by the scale of the origin
only. The known artifacts follow from this and need no special handling: sprites
poking through or cut by nearby walls and steps, wrong ordering of overlapping sprites,
and masked textures drawn over or under sprites in the wrong order.

### 11.7 `R_DrawMasked`
```
R_SortVisSprites()
for spr in sorted list (ascending scale): R_DrawSprite(spr)
for ds from drawsegs[ds_p-1] down to drawsegs[0]:
    if ds.maskedtexturecol: R_RenderMaskedSegRange(ds, ds.x1, ds.x2)  // columns already drawn are MAXSHORT
if viewangleoffset == 0: R_DrawPlayerSprites()
```

### 11.8 `R_DrawPlayerSprites` / `R_DrawPSprite(psp)` (weapon sprites)
```
R_DrawPlayerSprites:
    lightnum := (viewplayer.mo.subsector.sector.lightlevel >> 4) + extralight
    spritelights := scalelight[clamp(lightnum, 0, 15)]
    mfloorclip := screenheightarray ; mceilingclip := negonearray
    for i in 0 .. NUMPSPRITES-1 (ps_weapon = 0, then ps_flash = 1):
        if psp[i].state != NULL: R_DrawPSprite(psp[i])

R_DrawPSprite(psp):
    sprframe := sprites[psp.state.sprite].spriteframes[psp.state.frame & FF_FRAMEMASK]
    lump := sprframe.lump[0] ; flip := sprframe.flip[0]
    tx := psp.sx - 160*FRACUNIT - spriteoffset[lump]
    x1 := (centerxfrac + FixedMul(tx, pspritescale)) >> 16
    if x1 > viewwidth: return
    tx += spritewidth[lump]
    x2 := ((centerxfrac + FixedMul(tx, pspritescale)) >> 16) - 1
    if x2 < 0: return
    vis.mobjflags := 0
    vis.texturemid := (BASEYCENTER << 16) + FRACUNIT/2 - (psp.sy - spritetopoffset[lump])
    vis.x1 := max(x1, 0) ; vis.x2 := min(x2, viewwidth - 1)
    vis.scale := pspritescale << detailshift
    if flip: vis.xiscale := -pspriteiscale ; vis.startfrac := spritewidth[lump] - 1
    else:    vis.xiscale :=  pspriteiscale ; vis.startfrac := 0
    if vis.x1 > x1: vis.startfrac += vis.xiscale * (vis.x1 - x1)
    vis.patch := lump
    inv := viewplayer.powers[pw_invisibility]
    if inv > 4*32 or (inv & 8): vis.colormap := NULL            // fuzzy weapon
    elif fixedcolormap:          vis.colormap := fixedcolormap
    elif psp.state.frame & FF_FULLBRIGHT: vis.colormap := colormaps (map 0)
    else:                        vis.colormap := spritelights[MAXLIGHTSCALE - 1]   // brightest column
    R_DrawVisSprite(vis, vis.x1, vis.x2)
```
Weapon sprites are not clipped against walls. Their vertical origin is fixed to
`BASEYCENTER = 100`, regardless of `centery`. With full-width views, the top of the
weapon lands on view row `(psp.sy - topoffset)/FRACUNIT - 0.5 + (centery - 100)`. So
with the status bar (blocks 10, `centery = 84`) it is 16 rows higher in the view than
in full screen (blocks 11, `centery = 100`). Measured from the bottom of the view, the
full-screen weapon therefore sits 16 pixels lower and more of it is cut off. Smaller
views scale it by `pspritescale` around the same origin **[QUIRK: preserve]**.

---

## 12. Column and span drawers (`r_draw.c`)

All drawers write into `screens[0]` through `ylookup`/`columnofs` (§5.3). Register
inputs: `dc_colormap`, `dc_x`, `dc_yl`, `dc_yh`, `dc_iscale`, `dc_texturemid`,
`dc_source` (buffer + position), `dc_translation`; `ds_y`, `ds_x1`, `ds_x2`,
`ds_colormap`, `ds_xfrac`, `ds_yfrac`, `ds_xstep`, `ds_ystep`, `ds_source` (4096-byte flat).

### 12.1 `R_DrawColumn`
```
count := dc_yh - dc_yl
if count < 0: return
dest := ylookup[dc_yl] + columnofs[dc_x]
fracstep := dc_iscale
frac := dc_texturemid + (dc_yl - centery) * fracstep        // int32 wrap
repeat count+1 times:
    *dest := dc_colormap[ dc_source[(frac >> 16) & 127] ]  // arithmetic >>; &127 also folds negatives
    dest += SCREENWIDTH ; frac += fracstep
```
Under RANGECHECK, `dc_x ≥ 320`, `dc_yl < 0` or `dc_yh ≥ 200` is an `I_Error`. This cannot
happen with correct clipping.

### 12.2 `R_DrawColumnLow` **[DOS≠linux]**
```
count := dc_yh - dc_yl ; if count < 0: return
x := dc_x << 1                         // LOCAL. linuxdoom does `dc_x <<= 1`, which corrupts
                                       // the callers' loops; DOS/Chocolate do not.
dest := ylookup[dc_yl] + columnofs[x] ; dest2 := ylookup[dc_yl] + columnofs[x+1]
frac := dc_texturemid + (dc_yl - centery) * dc_iscale
repeat count+1 times:
    *dest2 := *dest := dc_colormap[dc_source[(frac >> 16) & 127]]
    dest += 320 ; dest2 += 320 ; frac += dc_iscale
```

### 12.3 `R_DrawFuzzColumn` (shadow: spectres, invisibility)
```
FUZZOFF := SCREENWIDTH
fuzzoffset[50] = { +F,-F,+F,-F,+F,+F,-F, +F,+F,-F,+F,+F,+F,-F, +F,+F,+F,-F,-F,-F,-F,
                   +F,-F,-F,+F,+F,+F,+F,-F, +F,-F,+F,+F,-F,-F,+F, +F,-F,-F,-F,-F,+F,+F,
                   +F,+F,-F,+F,+F,-F,+F }          // F = FUZZOFF
fuzzpos: global int, starts at 0 at program start, NEVER reset

if dc_yl == 0: dc_yl := 1
if dc_yh == viewheight - 1: dc_yh := viewheight - 2
count := dc_yh - dc_yl ; if count < 0: return
dest := ylookup[dc_yl] + columnofs[dc_x]
repeat count+1 times:
    *dest := colormaps[6*256 + dest[fuzzoffset[fuzzpos]]]    // read pixel 1 row above/below, darken with map 6
    fuzzpos := (fuzzpos + 1) ; if fuzzpos == 50: fuzzpos := 0
    dest += 320
```
The texture is not used, and only the post shapes matter. The result depends on what is
already in the framebuffer and on `fuzzpos`, which carries over across columns, sprites
and frames. To reproduce fuzz pixel-exactly, the draw call sequence since program start
must be identical **[QUIRK: preserve]**. The fuzz ignores `fixedcolormap`.

`R_DrawFuzzColumnLow` **[DOS≠linux]**, matching Chocolate Doom: apply the same clamps.
Then, with `x := dc_x << 1`, process both `dest` (column `x`) and `dest2` (column `x+1`):
`*dest := colormaps[6*256 + dest[fuzzoffset[fuzzpos]]]` and
`*dest2 := colormaps[6*256 + dest2[fuzzoffset[fuzzpos]]]`, then advance `fuzzpos` **once**
per row. (DOS read only the left pixel of the pair and wrote it to both. That differs
only where the two source pixels differ. Chocolate Doom is the comparison reference.)

### 12.4 `R_DrawTranslatedColumn`
This is the same as `R_DrawColumn`, but the pixel is
`dc_colormap[dc_translation[dc_source[frac >> 16]]]`, with **no `& 127`** mask. Sprite
posts are short, so the index stays in range in practice. A negative `frac >> 16` reads
before the post, out of bounds; define such bytes as 0.
`R_DrawTranslatedColumnLow` **[DOS≠linux]** works like `R_DrawColumnLow` with this pixel
formula.

### 12.5 `R_DrawSpan` **[DOS≠linux: normative = DOS/Chocolate packed form]**
The DOS executable's assembly span drawer keeps only 6.10 bits of each coordinate and
packs them into one 32-bit register. Carries from the y half spill into the x half.
Chocolate Doom reproduces it like this:
```
position := ((ds_xfrac << 10) & 0xFFFF0000) | ((ds_yfrac >> 6) & 0x0000FFFF)    // uint32
step     := ((ds_xstep << 10) & 0xFFFF0000) | ((ds_ystep >> 6) & 0x0000FFFF)
dest := ylookup[ds_y] + columnofs[ds_x1]
count := ds_x2 - ds_x1
repeat count+1 times:
    ytemp := (position >> 4) & 0x0FC0         // v * 64
    xtemp := position >> 26                   // u, 0..63 (logical shift)
    spot := xtemp | ytemp
    *dest++ := ds_colormap[ds_source[spot]]
    position += step                          // uint32 wrap; y carry may enter x
```
The literal linuxdoom C version is
`spot = ((yfrac >> 10) & (63*64)) + ((xfrac >> 16) & 63)`, with `xfrac`/`yfrac` stepped
separately in 16.16. It samples the same texel except at fractional rounding boundaries.
Use the packed form for pixel identity with DOS and Chocolate Doom. Flats always wrap at
64×64: `u` is world x and `v` is −world y.

### 12.6 `R_DrawSpanLow` **[DOS≠linux]**
This uses the same packed stepping as §12.5, with `count := ds_x2 - ds_x1` computed from
the **unscaled** x values. Start at `dest := ylookup[ds_y] + columnofs[ds_x1 << 1]` and
repeat `count+1` times: compute the pixel, write it to `dest[0]` and `dest[1]`, then
`dest += 2` and `position += step`. linuxdoom doubles `ds_x1`/`ds_x2` first and loops
`2*(x2-x1)+1` times, overdrawing the row to the right. That is a linuxdoom-only bug: do
not reproduce it.

### 12.7 Drawer selection summary

| Use | high detail | low detail |
|---|---|---|
| walls, sky, normal and masked sprite posts | `R_DrawColumn` | `R_DrawColumnLow` |
| `MF_SHADOW` things, invisible weapon | `R_DrawFuzzColumn` | `R_DrawFuzzColumnLow` |
| `MF_TRANSLATION` things (players' colors) | `R_DrawTranslatedColumn` | `R_DrawTranslatedColumnLow` |
| flats | `R_DrawSpan` | `R_DrawSpanLow` |

In low detail the view still covers `scaledviewwidth` screen pixels, and each renderer
column or span pixel is written as two identical horizontal pixels (fuzz excepted, see
§12.3). The vertical resolution is full.

---

## 13. View border (`r_draw.c`)

### 13.1 `R_FillBackScreen`
```
if scaledviewwidth == 320: return
flat := (gamemode == commercial) ? "GRNROCK" : "FLOOR7_2"     // raw 64x64 flat lump
for y in 0..167: for x in 0..319: screens[1][y*320 + x] := flat[(y & 63)*64 + (x & 63)]
for x in 0, 8, … < scaledviewwidth: V_DrawPatch(viewwindowx + x, viewwindowy - 8, 1, "BRDR_T")
for x in 0, 8, … < scaledviewwidth: V_DrawPatch(viewwindowx + x, viewwindowy + viewheight, 1, "BRDR_B")
for y in 0, 8, … < viewheight: V_DrawPatch(viewwindowx - 8, viewwindowy + y, 1, "BRDR_L")
for y in 0, 8, … < viewheight: V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy + y, 1, "BRDR_R")
V_DrawPatch(viewwindowx - 8,               viewwindowy - 8,          1, "BRDR_TL")
V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy - 8,          1, "BRDR_TR")
V_DrawPatch(viewwindowx - 8,               viewwindowy + viewheight, 1, "BRDR_BL")
V_DrawPatch(viewwindowx + scaledviewwidth, viewwindowy + viewheight, 1, "BRDR_BR")
```
Rows 168..199 of screen 1 are not touched. This is called when entering `GS_LEVEL`
(`D_Display`) and after loading or saving a game.

### 13.2 `R_DrawViewBorder`
This copies the border area from `screens[1]` to `screens[0]`
(`R_VideoErase(ofs, n)` = copy `n` bytes at linear offset `ofs`):
```
if scaledviewwidth == 320: return
top := (168 - viewheight)/2 ; side := (320 - scaledviewwidth)/2
R_VideoErase(0, top*320 + side)                         // top rows + left side of first view row
ofs := (viewheight + top)*320 - side
R_VideoErase(ofs, top*320 + side)                       // right side of last view row + bottom rows
ofs := top*320 + 320 - side
for i in 1 .. viewheight-1: R_VideoErase(ofs, 2*side); ofs += 320    // right edge of row i-1 + left edge of row i
```
`D_Display` calls this, outside the automap and only when the view is not full width,
during 3 consecutive frames after a size change, after any frame with the menu active,
or after the view was inactive (`borderdrawcount = 3`). That is ch. 01/10 logic. It is
listed here because it decides when stale menu pixels in the border are erased.

---

## 14. Screen wipe (`f_wipe.c`, wipe loop of `D_Display`)

Only the **melt** wipe (`wipe_Melt = 1`) is used. The color cross-fade (`wipe_ColorXForm`)
exists but is never selected. It moves every byte toward the end screen's byte by
`ticks` per step.

**Trigger.** At the start of `D_Display`, if `gamestate != wipegamestate` (wipegamestate
starts as `GS_DEMOSCREEN`, and `G_DoLoadLevel` sets it to −1 when reloading a level,
which forces a wipe), `wipe_StartScreen` copies `screens[0]` to `screens[2]`. The new
frame is then drawn normally, including the menu. After that, `wipe_EndScreen` copies
`screens[0]` to `screens[3]` and copies `screens[2]` back into `screens[0]`
(`V_DrawBlock`).

**Wipe loop (D_Display).**
```
wipestart := I_GetTime() - 1
do:
    do: nowtime := I_GetTime(); tics := nowtime - wipestart   while tics == 0
    wipestart := nowtime
    done := wipe_ScreenWipe(wipe_Melt, 0, 0, 320, 200, tics)
    I_UpdateNoBlit(); M_Drawer(); I_FinishUpdate()          // menu drawn on top every frame
while !done
```
While this loop runs, game tics are not run. Time keeps accumulating, and the backlog is
processed after the wipe (ch. 01).

**`wipe_ScreenWipe`.** On the first call (`go == 0`): set `go = 1`, `wipe_scr = screens[0]`,
and run `wipe_initMelt`. Every call runs `wipe_doMelt(width, height, ticks)`. If that
returns true, set `go = 0`, run `wipe_exitMelt`, and return true.

**`wipe_initMelt(width=320, height=200)`.**
```
copy screens[2] (start) to screens[0]
transpose start and end screens into column-major order of 16-bit units:
    each "column" i in 0..159 is the pixel pair (2i, 2i+1); unit (i, y) = bytes at y*320 + 2i, +1
y[0] := -(M_Random() % 16)
for i in 1 .. 319:                               // 320 entries are generated, only 0..159 are used
    r := (M_Random() % 3) - 1
    y[i] := y[i-1] + r
    if y[i] > 0: y[i] := 0
    elif y[i] == -16: y[i] := -15
```
This makes exactly **320** `M_Random` calls (ch. 02). The values are in −15..0.

**`wipe_doMelt(width, height=200, ticks)`.**
```
done := true
repeat ticks times:
    for i in 0 .. 159:
        if y[i] < 0: y[i]++ ; done := false
        elif y[i] < 200:
            dy := (y[i] < 16) ? y[i] + 1 : 8
            if y[i] + dy >= 200: dy := 200 - y[i]
            copy END column i rows y[i] .. y[i]+dy-1  → screen column-pair i rows y[i] .. y[i]+dy-1
            y[i] += dy
            copy START column i rows 0 .. 199-y[i]   → screen column-pair i rows y[i] .. 199
            done := false
return done
```
In each step a column first waits (if `y < 0`), then accelerates (moving `y+1` rows while
`y < 16`), then moves 8 rows per step. The new screen is revealed above, and the old screen
slides down. The function returns true only on the first step in which **no** column was
still active. That is one step after the last column reaches 200, and that step may be
inside the same `ticks` batch. Each step corresponds to one 35 Hz tic of real time.
`wipe_exitMelt` frees `y`.

For frame dumps/video (ch14), the frame "after that tic" during a melt is the fully revealed
end screen (no tic runs while the melt is in progress, so every melt step belongs to the
same tic and only the last is kept); intermediate melt steps need not be drawn, but the
320 `M_Random` calls of `wipe_initMelt` must still be consumed.

---

## 15. Order of drawing within a frame (summary)

1. `D_Display` (ch. 01) draws the status bar, automap and other 2D elements.
2. `R_RenderPlayerView`:
   1. BSP front to back. Wall columns are drawn immediately (one-sided walls and
      upper/lower textures). Plane columns are recorded, masked columns recorded, and
      sprites projected.
   2. Visplanes are drawn in creation order (sky and flats).
   3. Sprites are drawn far to near, interleaved with the parts of masked mid textures
      that lie behind each sprite.
   4. The remaining masked mid textures are drawn, from the last drawseg back to the first.
   5. Weapon sprites.
3. HUD, view border, pause patch, menu (ch. 10). Then a wipe if one is due.

---

## 16. Quirk catalogue

| Quirk | Cause | Decision |
|---|---|---|
| Slime trails | Seg vertices from the node builder are integers on slightly wrong positions, and `R_PointToAngle`/`viewangletox` rounding leaves 1-column gaps between segs, where flats bleed downward | **Preserve**: use loaded vertices unchanged; no fractional vertex fix |
| Wobbly/jumping long walls | `SlopeDiv`/`tantoangle` precision in `R_PointToAngle`, `R_PointToDist` | **Preserve** (exact algorithms) |
| Close-wall/edge-on scale cap | `R_ScaleFromGlobalAngle` clamps 256..64.0 | **Preserve** |
| Single-column seg stretch | `stop == start` uses `scale1` for both ends (fix is `#if 0`) | **Preserve** |
| HOM | Missing textures, drawseg overflow and unrendered areas leave the old framebuffer | **Preserve**: never clear `screens[0]` |
| Tutti-frutti | `& 127` wall wrap; short textures read beyond their column data | **Preserve** via byte-buffer model (§3.1) |
| Ignored `originy` in single-patch columns | Lookup points straight into the patch | **Preserve** |
| Non-power-of-2 texture widths | `texturewidthmask` | **Preserve** |
| Medusa | Composite column read as post list | **Preserve** (defined fallback for out-of-block bytes) |
| Masked mid textures don't tile vertically | Posts drawn once | **Preserve** |
| Visplane overflow (>128) | Fixed array | **Preserve** as `I_Error` (§10.4) |
| Drawseg overflow (>256) | `R_StoreWallRange` returns early | **Preserve** silently: later walls are not drawn and their columns are not occluded |
| Vissprite overflow (>128) | Overflow sprite discarded | **Preserve** |
| Openings overflow | No check until `R_DrawPlanes` | **Preserve** as `I_Error` |
| `solidsegs` stale extra entry | Crunch loop copies one extra | **Preserve** semantics; larger array |
| Sprite clipping errors | Whole-sprite silhouette clipping, origin-scale sort | **Preserve** |
| Sprites in unseen subsectors | Projected per sector on first visit | **Preserve** |
| `tz<<2` overflow far away | int32 wrap | **Preserve** |
| Sky ignores invulnerability, sky repeats/compresses | §10.6 | **Preserve** |
| Weapon lower in full screen | `BASEYCENTER` fixed | **Preserve** |
| Fake contrast | ±1 light on axis-aligned walls | **Preserve** |
| Fuzz pattern | `fuzzpos` persistent, reads neighbor rows | **Preserve** |
| `gammatable[0]` not identity | Table data | **Preserve** |
| linuxdoom low-detail bugs (`dc_x` mutation, span overdraw, wrong fuzz/translated drawers) | linuxdoom only | **Do not preserve**; use DOS/Chocolate behavior |
| linuxdoom span precision (16.16 C) | DOS asm uses packed 6.10 | Use DOS packed form |
| Doom II sky never changes | DOS v1.9 sets the sky only in `G_InitNew` | **Preserve** for v1.9 (selectable) |
| `V_DrawPatch` out-of-bounds skip | linuxdoom RANGECHECK prints and skips | Skip (no draw); see open questions |

---

## 17. Verification

**What to compare.** Compare the 320×200 **palette-index** buffer `screens[0]` at the
moment of `I_FinishUpdate`, plus the active `PLAYPAL` palette number and `usegamma`. Do
not compare scaled or RGB output: this removes aspect-ratio scaling, the 6-bit DAC and
filtering as sources of difference.

**Reference.** Use Chocolate Doom (v3.x), which reproduces DOS v1.9 rendering. Patch or
script it to dump `I_VideoBuffer` (its 320×200 index buffer) together with `gametic`
right before each blit. Run both engines with `-timedemo`-style stepping, or with
`-singletics` and one rendered frame per tic, so that both render exactly the same
sequence of frames. That keeps `fuzzpos` and the `M_Random` state for wipes in step.
Start both from program start with identical config (`screenblocks`, `detaillevel`,
`usegamma`).

**Unit checks (no IWAD needed).**
- §4.2 reference values: `focallength`, `clipangle = 0x20080000`,
  `xtoviewangle[0/centerx/viewwidth]` for viewwidth 320, 288 and 160. Compare full
  checksums of `viewangletox[4096]` and `xtoviewangle[]` against values dumped from the
  reference.
- `zlight`, and `scalelight` for every `setblocks` × `detail`, as colormap indices
  (computed with the ch. 02 `FixedDiv`). Expected values include `zlight[15][0] = 0`,
  `zlight[0][127] = 31`, `zlight[8][9] = 20`, `zlight[10][j]` for j = 0, 4, 9, 19, 39, 127
  = 0, 4, 12, 16, 18, 20, `scalelight[10][0] = 20` and `scalelight[10][47] = 0` (full
  screen, high detail). Also dump `yslope[]` and `distscale[]` and compare them.
- Drawers on synthetic inputs: a column with negative `frac`, a span whose packed y
  carry crosses into x, fuzz across 50+ rows.

**Frame checks with IWAD demos.** Dump every rendered frame of DEMO1..DEMO3 (DOOM.WAD /
DOOM2.WAD / Freedoom) and require 100% identical index buffers. Useful spot checks:
- Tic 1 of each demo: the first frame after the title wipe. Check the melt frames
  (`M_Random` sequence) and border/status-bar composition.
- Frames with spectres or partial invisibility: fuzz and `fuzzpos` continuity.
- Frames during invulnerability (inverse map; the sky must stay normal) and light amp
  (map 1).
- Frames with player sprites in multiplayer demos: translation tables.
- Weapon fire frames: `extralight` 1 and 2.

**View sizes.** For one fixed demo, render frames such as tics 100, 500 and 1000 at every
`screenblocks` from 3 to 11, in both detail levels (18 configurations). Compare the
whole screen, including the border (`R_FillBackScreen`/`R_DrawViewBorder`) and the sky
scale.

**Stress maps.** Use PWAD maps known to overflow visplanes, drawsegs or vissprites, and
check that the same frames show the same missing walls or sprites, or that the run ends
with the same `I_Error` at the same tic.

**Wipe timing.** In a scripted run that feeds exactly 1 tic per wipe step, the melt must
take the same number of steps and produce identical intermediate frames.
