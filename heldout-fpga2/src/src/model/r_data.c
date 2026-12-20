// r_data.c -- boot-time picture tables (ch03 §4): textures, composites, flats, sprites, colors.
// C reference model (testbench only).  The circuit builds the same XM tables with a boot FSM,
// in the same order, so the data written here is part of the comparison.  GPLv2.
//
// REGISTERS:
//   numtextures, firstflat, numflats, firstspritelump, numspritelumps  (game.h)
//   lastflat, lastspritelump                 last lump of each marker range
//   playpal_ba, colormaps_ba                 byte addresses of PLAYPAL / COLORMAP lump data
//   comp_next_ba                             allocator of COMPOSITE_BASE (byte address)
//   texcol_next                              allocator of TEXCOL_BASE (word address)
//
// XM tables written here (layout.vh):
//   TEXINFO_BASE + 16*t : TX_* record of texture t
//   TEXCOL_BASE         : per texture column 2 words (TX_COLS points at column 0, column c at +2c):
//        word 0: bit31=1: composite column, low 31 bits = byte address of its first pixel
//                bit31=0: patch column, byte address of its first post in the WAD (pixels at +3)
//        word 1: byte address where the readable data ends (end of the patch lump: bytes at and
//                after it read as 0, ch09 §7 "after the end of the file ... use 0"); for composite
//                columns 0xFFFFFFFF (the memory after the block is modelled explicitly, ch09 §7).
//   COMPOSITE_BASE      : per texture one block of TX_COMPSIZE bytes (columns of TX_HEIGHT bytes),
//                         followed by the modelled zone header of ch09 §7 and zero padding
//   TEXTRANS_BASE / FLATTRANS_BASE : identity (animations overwrite them each tic, 08 §11.1)
//   FLATLUMP_BASE + n   : lump number of flat n (firstflat + n)
//   SPRDEF_BASE + (s*29+f)*16 : SF_* record of sprite s frame f; SF_LUMP holds ABSOLUTE lump numbers
#include "game.h"

int numtextures, firstflat, numflats, firstspritelump, numspritelumps;
int lastflat, lastspritelump;
uint32_t playpal_ba, colormaps_ba;
static uint32_t comp_next_ba;
static int32_t texcol_next;

#define MAXTEXTURES 2048
#define MAXPATCHES  8192
#define COMP_PAD    1024        // zero bytes reserved after each composite block (>= 24 + 255 + 128)

// boot scratch (BRAM in the boot FSM)
static int32_t patchlookup[MAXPATCHES];      // PNAMES entry -> lump (-1 missing)
static uint8_t patchcount[32768];            // per texture column, 8 bits (ch03 §4.2)
static int32_t collump[32768];               // per column: patch lump, -1 composite, -2 unset
static uint32_t colofs[32768];               // per column: 16-bit offset (ch03 §4.2 "lowest 16 bits")

uint32_t TX(int t) { return TEXINFO_BASE + 16 * t; }

static void name_of(uint32_t n0, uint32_t n1, char *s) {
    memcpy(s, &n0, 4); memcpy(s + 4, &n1, 4); s[8] = 0;
}

// ---------------------------------------------------------------- textures (ch03 §4.2)
// Composite column fill: ch03 §4.2 "Several patches", R_DrawColumnInCache.
static void draw_column_in_cache(uint32_t post, uint32_t cache_ba, int originy, int cacheheight) {
    while (RB(post) != 0xff) {
        int count = RB(post + 1);
        int position = originy + RB(post);
        uint32_t src = post + 3;
        // ch03 §4.2 kept mistake: cut off above the texture in NUMBER, the first pixels remain
        if (position < 0) { count += position; position = 0; }
        if (position + count > cacheheight) count = cacheheight - position;   // cut off below
        for (int i = 0; i < count; i++) WB(cache_ba + position + i, RB(src + i));
        post += RB(post + 1) + 4;
    }
}

// one texture: lookup (ch03 §4.2 "How columns are made") + composite block (ch09 §7)
static void generate_texture(int t) {
    uint32_t def = F(TX(t), TX_DEFADDR);
    int width = G(TX(t), TX_WIDTH), height = G(TX(t), TX_HEIGHT);
    int npatches = RS16(def + 20);
    int ncols = width > 0 ? width : 1;
    if (width > 32768) I_Error("R_GenerateLookup: texture %d too wide", t);
    for (int x = 0; x < ncols; x++) { patchcount[x] = 0; collump[x] = -2; colofs[x] = 0; }
    // pass 1: count patches per column, remember the last patch's column (one-patch rule)
    for (int p = 0; p < npatches; p++) {
        uint32_t mp = def + 22 + 10 * p;
        int originx = RS16(mp), pidx = RS16(mp + 4);
        int lump = patchlookup[pidx];
        uint32_t pb = W_LumpPos(lump);
        int x1 = originx, x2 = x1 + RS16(pb);
        int x = x1 < 0 ? 0 : x1;
        if (x2 > width) x2 = width;
        for (; x < x2; x++) {
            patchcount[x]++;                                     // 8 bits: 256 patches count as none
            collump[x] = lump;
            colofs[x] = (uint32_t)(R32(pb + 8 + 4 * (x - x1)) + 3) & 0xffff;   // lowest 16 bits kept
        }
    }
    // pass 2: composite offsets; a column without patch stops this pass (ch03 §4.2 "No patch")
    int compsize = 0;
    for (int x = 0; x < width; x++) {
        if (!patchcount[x]) {
            char s[9]; name_of(F(TX(t), TX_NAME0), F(TX(t), TX_NAME1), s);
            fprintf(stderr, "R_GenerateLookup: column without a patch (%s)\n", s);
            break;
        }
        if (patchcount[x] > 1) {
            collump[x] = -1;
            colofs[x] = compsize & 0xffff;
            if (compsize > 0x10000 - height) I_Error("R_GenerateLookup: texture %d is >64k", t);
            compsize += height;
        }
    }
    // composite block: zeroed (ch09 §7 "pixels that no patch covers ... are 0")
    uint32_t block = comp_next_ba;
    int n = (compsize + 7) & ~7;
    uint32_t blockend = block + n + COMP_PAD;
    if (blockend > (uint32_t)(COMPOSITE_BASE + 4194304) * 4u)
        I_Error("R_InitTextures: composite area full");
    for (uint32_t a = block; a < blockend; a += 4) M[a >> 2] = 0;
    // ch09 §7: modelled memory after the last put-together column
    WB(block + n + 0, (n + 40) & 0xff); WB(block + n + 1, ((n + 40) >> 8) & 0xff);
    WB(block + n + 2, ((n + 40) >> 16) & 0xff); WB(block + n + 3, ((uint32_t)(n + 40) >> 24) & 0xff);
    WB(block + n + 16, 1);
    WB(block + n + 20, 0x11); WB(block + n + 21, 0x4A); WB(block + n + 22, 0x1D);
    comp_next_ba = blockend;
    S(TX(t), TX_COMPOSITE, block);
    S(TX(t), TX_COMPSIZE, compsize);
    // fill the composite columns, patches in texture order, later ones cover earlier ones
    for (int p = 0; p < npatches; p++) {
        uint32_t mp = def + 22 + 10 * p;
        int originx = RS16(mp), originy = RS16(mp + 2), pidx = RS16(mp + 4);
        uint32_t pb = W_LumpPos(patchlookup[pidx]);
        int x1 = originx, x2 = x1 + RS16(pb);
        int x = x1 < 0 ? 0 : x1;
        if (x2 > width) x2 = width;
        for (; x < x2; x++) {
            if (collump[x] != -1) continue;
            draw_column_in_cache(pb + (uint32_t)R32(pb + 8 + 4 * (x - x1)), block + colofs[x], originy, height);
        }
    }
    // TEXCOL entries
    int32_t cols = texcol_next;
    if (cols + 2 * ncols > TEXCOL_BASE + TEXCOL_WORDS) I_Error("R_InitTextures: TEXCOL full");
    texcol_next += 2 * ncols;
    S(TX(t), TX_COLS, cols);
    for (int x = 0; x < ncols; x++) {
        uint32_t w0, w1;
        if (collump[x] >= 0) {               // patch column as it is in the file (one-patch rule)
            w0 = W_LumpPos(collump[x]) + colofs[x] - 3;
            w1 = W_LumpPos(collump[x]) + (uint32_t)W_LumpLen(collump[x]);
        } else if (collump[x] == -1) {       // put-together column
            w0 = 0x80000000u | (block + colofs[x]);
            w1 = 0xFFFFFFFFu;
        } else {                             // no patch: undefined, ch09 §7: first put-together column
            w0 = 0x80000000u | block;
            w1 = 0xFFFFFFFFu;
        }
        M[cols + 2 * x] = w0; M[cols + 2 * x + 1] = w1;
    }
}

static void init_textures(void) {
    uint32_t n0, n1;
    // PNAMES (ch03 §4.2)
    name8("PNAMES", &n0, &n1);
    uint32_t pn = W_LumpPos(W_GetNumForName(n0, n1));
    int nummappatches = R32(pn);
    if (nummappatches > MAXPATCHES) I_Error("R_InitTextures: too many patches");
    for (int i = 0; i < nummappatches; i++) {
        name8_at(pn + 4 + 8 * i, &n0, &n1);
        patchlookup[i] = W_CheckNumForName(n0, n1);
    }
    // TEXTURE1, TEXTURE2 (optional)
    name8("TEXTURE1", &n0, &n1);
    int l1 = W_GetNumForName(n0, n1);
    name8("TEXTURE2", &n0, &n1);
    int l2 = W_CheckNumForName(n0, n1);
    int num1 = R32(W_LumpPos(l1)), num2 = l2 >= 0 ? R32(W_LumpPos(l2)) : 0;
    numtextures = num1 + num2;
    if (numtextures > MAXTEXTURES) I_Error("R_InitTextures: too many textures");
    for (int i = 0; i < numtextures; i++) {
        int lump = i < num1 ? l1 : l2;
        int k = i < num1 ? i : i - num1;
        uint32_t base = W_LumpPos(lump);
        int32_t maxoff = W_LumpLen(lump);
        int32_t offset = R32(base + 4 + 4 * k);
        if (offset > maxoff) I_Error("R_InitTextures: bad texture directory");
        uint32_t def = base + offset;
        uint32_t t = TX(i);
        for (int w = 0; w < 16; w++) M[t + w] = 0;
        name8_at(def, &n0, &n1);
        S(t, TX_NAME0, n0); S(t, TX_NAME1, n1);
        int width = RS16(def + 12), height = RS16(def + 14);
        S(t, TX_WIDTH, width); S(t, TX_HEIGHT, height);
        S(t, TX_DEFADDR, def);
        int np = RS16(def + 20);
        for (int p = 0; p < np; p++) {
            int pidx = RS16(def + 22 + 10 * p + 4);
            if (pidx < 0 || pidx >= nummappatches || patchlookup[pidx] == -1) {
                char s[9]; name_of(n0, n1, s);
                I_Error("R_InitTextures: Missing patch in texture %s", s);   // ch03 §4.2
            }
        }
        int j = 1;                                    // ch03 §4.2 "Width": largest power of two <= width
        while (j * 2 <= width) j <<= 1;
        S(t, TX_WIDTHMASK, j - 1);
    }
    comp_next_ba = (uint32_t)COMPOSITE_BASE * 4u;
    texcol_next = TEXCOL_BASE;
    for (int i = 0; i < numtextures; i++) generate_texture(i);
    for (int i = 0; i < MAXTEXTURES; i++) WR(TEXTRANS_BASE + i, i);     // identity (08 §11.1)
}

// ---------------------------------------------------------------- flats (ch03 §4.4)
static void init_flats(void) {
    uint32_t n0, n1;
    name8("F_START", &n0, &n1); firstflat = W_GetNumForName(n0, n1) + 1;
    name8("F_END", &n0, &n1);   lastflat = W_GetNumForName(n0, n1) - 1;
    numflats = lastflat - firstflat + 1;
    if (numflats > 1024) I_Error("R_InitFlats: more than 1024 flats");   // XM table size
    for (int i = 0; i < 1024; i++) {
        WR(FLATLUMP_BASE + i, firstflat + i);
        WR(FLATTRANS_BASE + i, i);                    // identity (08 §11.1)
    }
}

// ---------------------------------------------------------------- sprites (ch03 §4.5)
static int sprtemp_rot[29], sprtemp_lump[29][8], sprtemp_flip[29][8];
static int maxframe;
static uint32_t cur_sprname;

static void sprite_error(const char *what, int frame) {
    char s[5]; memcpy(s, &cur_sprname, 4); s[4] = 0;
    I_Error("R_InitSprites: Sprite %s frame %c %s", s, frame + 'A', what);
}

// R_InstallSpriteLump; frame/rotation unsigned, so characters below 'A'/'0' are fatal too
static void install_sprite_lump(int lump, uint32_t frame, uint32_t rotation, int flipped) {
    if (frame >= 29 || rotation > 8) I_Error("R_InstallSpriteLump: Bad frame characters in lump %d", lump);
    if ((int)frame > maxframe) maxframe = frame;
    if (rotation == 0) {
        if (sprtemp_rot[frame] == 0) sprite_error("has multip rot=0 lump", frame);
        if (sprtemp_rot[frame] == 1) sprite_error("has rotations and a rot=0 lump", frame);
        sprtemp_rot[frame] = 0;
        for (int r = 0; r < 8; r++) { sprtemp_lump[frame][r] = lump; sprtemp_flip[frame][r] = flipped; }
        return;
    }
    if (sprtemp_rot[frame] == 0) sprite_error("has rotations and a rot=0 lump", frame);
    sprtemp_rot[frame] = 1;
    rotation--;
    if (sprtemp_lump[frame][rotation] != -1) sprite_error("has two lumps mapped to it", frame);
    sprtemp_lump[frame][rotation] = lump;
    sprtemp_flip[frame][rotation] = flipped;
}

static void init_sprites(void) {
    uint32_t n0, n1;
    name8("S_START", &n0, &n1); firstspritelump = W_GetNumForName(n0, n1) + 1;
    name8("S_END", &n0, &n1);   lastspritelump = W_GetNumForName(n0, n1) - 1;
    numspritelumps = lastspritelump - firstspritelump + 1;
    for (int i = 0; i < NUMSPRITES; i++) {
        cur_sprname = upcase_word(sprnames[i]);
        maxframe = -1;
        for (int f = 0; f < 29; f++) {
            sprtemp_rot[f] = -1;
            for (int r = 0; r < 8; r++) { sprtemp_lump[f][r] = -1; sprtemp_flip[f][r] = 0; }
        }
        for (int l = firstspritelump; l <= lastspritelump; l++) {
            W_LumpName(l, &n0, &n1);
            if (n0 != cur_sprname) continue;          // places 1-4, capitals or not
            uint32_t nb = wad_dir + 16 * l + 8;        // raw name bytes (a small letter is fatal)
            // TODO(render): with -file, the first picture uses W_CheckNumForName(full name) (ch03 §4.5);
            //               core.c loads only one file, so the lump as found is the same.
            install_sprite_lump(l, (uint32_t)(RB(nb + 4) - 'A'), (uint32_t)(RB(nb + 5) - '0'), 0);
            if (RB(nb + 6))
                install_sprite_lump(l, (uint32_t)(RB(nb + 6) - 'A'), (uint32_t)(RB(nb + 7) - '0'), 1);
        }
        int numframes = maxframe + 1;
        for (int f = 0; f < numframes; f++) {
            if (sprtemp_rot[f] == -1) sprite_error("is missing (gap)", f);       // "No patches found"
            if (sprtemp_rot[f] == 1)
                for (int r = 0; r < 8; r++)
                    if (sprtemp_lump[f][r] == -1) sprite_error("is missing rotations", f);
        }
        for (int f = 0; f < 29; f++) {
            uint32_t a = SPRDEF_BASE + (i * 29 + f) * 16;
            int present = f < numframes;
            S(a, SF_ROTATE, present ? sprtemp_rot[f] : -1);
            int flip = 0;
            for (int r = 0; r < 8; r++) {
                S(a, SF_LUMP + r, present ? sprtemp_lump[f][r] : -1);
                if (present && sprtemp_flip[f][r]) flip |= 1 << r;
            }
            S(a, SF_FLIP, flip);
            S(a, SF_NUMFRAMES, f == 0 ? numframes : 0);
        }
    }
}

// ---------------------------------------------------------------- R_InitData
void R_InitData(void) {
    uint32_t n0, n1;
    init_textures();
    init_flats();
    init_sprites();
    name8("PLAYPAL", &n0, &n1);  playpal_ba = W_LumpPos(W_GetNumForName(n0, n1));    // ch03 §4.6
    name8("COLORMAP", &n0, &n1); colormaps_ba = W_LumpPos(W_GetNumForName(n0, n1));
    name8("F_SKY1", &n0, &n1);   skyflatnum = W_GetNumForName(n0, n1) - firstflat;  // ch09 §6.3
}

// ---------------------------------------------------------------- lookups (ch03 §4.3, §4.4)
int R_CheckTextureNumForName(uint32_t n0, uint32_t n1) {
    n0 = upcase_word(n0); n1 = upcase_word(n1);
    if ((n0 & 0xff) == '-') return 0;                // "-" = no texture
    for (int i = 0; i < numtextures; i++)            // the FIRST texture with the name counts
        if (F(TX(i), TX_NAME0) == n0 && F(TX(i), TX_NAME1) == n1) return i;
    return -1;
}
int R_TextureNumForName(uint32_t ba) {
    uint32_t n0, n1;
    name8_at(ba, &n0, &n1);
    int i = R_CheckTextureNumForName(n0, n1);
    if (i == -1) { char s[9]; name_of(n0, n1, s); I_Error("R_TextureNumForName: %s not found", s); }
    return i;
}
int R_CheckFlatNumForName(uint32_t n0, uint32_t n1) {
    int l = W_CheckNumForName(n0, n1);
    return l < 0 ? -1 : l - firstflat;
}
int R_FlatNumForName(uint32_t ba) {
    uint32_t n0, n1;
    name8_at(ba, &n0, &n1);
    int l = W_CheckNumForName(n0, n1);               // among ALL lumps; last one wins (ch03 §4.4)
    if (l < 0) { char s[9]; name_of(n0, n1, s); I_Error("R_FlatNumForName: %s not found", s); }
    return l - firstflat;
}
int32_t R_TextureHeight(int tex) { return (int32_t)((uint32_t)G(TX(tex), TX_HEIGHT) << FRACBITS); }
