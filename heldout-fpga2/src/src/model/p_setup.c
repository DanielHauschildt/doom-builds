// p_setup.c -- ch 03 §3 steps 4..10: loading a map into the level records of layout.vh,
// placing its things (ch 04 §5), deathmatch bodies, and the start of the specials.
// C reference model (testbench only). GPLv2.
//
// REGISTERS (globals defined here):
//   numvertexes, numsegs, numsectors, numsubsectors, numnodes, numlines, numsides   (game.h)
//   bmaporgx, bmaporgy, bmapwidth, bmapheight, blockmap_ba, blockmap_len            (game.h)
//   reject_ba, reject_len, linelist_total, numdmstarts                              (game.h)
//   pstarts_seen     bit p set if the map being loaded had a start for player p (04 §5.1)
#include "game.h"

int numvertexes, numsegs, numsectors, numsubsectors, numnodes, numlines, numsides;
int32_t bmaporgx, bmaporgy, bmapwidth, bmapheight;
uint32_t blockmap_ba;
int32_t blockmap_len;
uint32_t reject_ba;
int32_t reject_len;
int32_t linelist_total;
int numdmstarts;
static int pstarts_seen;

// places of the ten lumps after the map's name (03 §2)
enum { ML_THINGS = 1, ML_LINEDEFS, ML_SIDEDEFS, ML_VERTEXES, ML_SEGS, ML_SSECTORS, ML_NODES,
       ML_SECTORS, ML_REJECT, ML_BLOCKMAP };

#define SK_NIGHTMARE 4
#define VERTP(i) (VERTS_BASE + 2 * (i))

static inline int32_t fx16(int32_t v) { return (int32_t)((uint32_t)v << FRACBITS); }   // whole units -> fixed
static void clear_words(int32_t a, int32_t n) { memset(&M[a], 0, (size_t)n * 4); }

// ======================= 05 §1.3 subsector of a point =======================
// Side test of §1.2 with the products of §1.1.
static int R_PointOnSide(fixed_t x, fixed_t y, int32_t node) {
    fixed_t nx = G(node, ND_X), ny = G(node, ND_Y), ndx = G(node, ND_DX), ndy = G(node, ND_DY);
    if (!ndx) {
        if (x <= nx) return ndy > 0;
        return ndy < 0;
    }
    if (!ndy) {
        if (y <= ny) return ndx < 0;
        return ndx > 0;
    }
    fixed_t dx = x - nx, dy = y - ny;
    if ((uint32_t)(ndy ^ ndx ^ dx ^ dy) & 0x80000000u) {
        if ((uint32_t)(ndy ^ dx) & 0x80000000u) return 1;
        return 0;
    }
    fixed_t left = FixedMul(ndy >> FRACBITS, dx);
    fixed_t right = FixedMul(dy, ndx >> FRACBITS);
    if (right < left) return 0;
    return 1;
}

int32_t R_PointInSubsector(fixed_t x, fixed_t y) {
    if (!numnodes) return SSECP(0);
    int32_t nodenum = numnodes - 1;                 // the tree starts at the last split
    while (!(nodenum & 0x8000)) {
        int32_t node = NODEP(nodenum);
        int side = R_PointOnSide(x, y, node);
        nodenum = G(node, ND_CHILD0 + side);        // 0 = right (front), 1 = left (back)
    }
    return SSECP(nodenum & 0x7fff);
}

// ======================= 03 §2 loading =======================
// Record indices read from the map are taken as unsigned 16-bit (03: pointers to things that don't
// exist are undefined; this keeps maps with more than 32767 records usable).

// 03 §2.10
static void P_LoadBlockMap(int lump) {
    blockmap_ba = W_LumpPos(lump);
    blockmap_len = W_LumpLen(lump);
    bmaporgx = fx16(P_BlockmapEntry(0));
    bmaporgy = fx16(P_BlockmapEntry(1));
    bmapwidth = P_BlockmapEntry(2);
    bmapheight = P_BlockmapEntry(3);
    int64_t cells = (int64_t)bmapwidth * bmapheight;
    if (cells < 0 || cells > BLOCKLINKS_CELLS) I_Error("TODO(world): blockmap of %lld cells too large", (long long)cells);
    clear_words(BLOCKLINKS_BASE, (int32_t)cells);   // no objects in any cell
}

// 03 §2.4
static void P_LoadVertexes(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numvertexes = W_LumpLen(lump) / 4;
    if (numvertexes > 65536) I_Error("too many vertexes");
    for (int i = 0; i < numvertexes; i++) {
        WR(VERTP(i), fx16(RS16(ba + 4 * i)));
        WR(VERTP(i) + 1, fx16(RS16(ba + 4 * i + 2)));
    }
}

// 03 §2.8 (lines, center and block range are added by P_GroupLines)
static void P_LoadSectors(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numsectors = W_LumpLen(lump) / 26;
    if (numsectors > 8192) I_Error("too many sectors");
    for (int i = 0; i < numsectors; i++) {
        uint32_t r = ba + 26 * i;
        int32_t s = SECP(i);
        clear_words(s, 1 << SEC_SHIFT);             // no mover, no heard object, no noise value
        S(s, SEC_FLOORH, fx16(RS16(r)));
        S(s, SEC_CEILH, fx16(RS16(r + 2)));
        S(s, SEC_FLOORPIC, R_FlatNumForName(r + 4));
        S(s, SEC_CEILPIC, R_FlatNumForName(r + 12));
        S(s, SEC_LIGHT, RS16(r + 20));
        S(s, SEC_SPECIAL, RS16(r + 22));
        S(s, SEC_TAG, RS16(r + 24));
        S(s, SEC_INDEX, i);
    }
}

// 03 §2.3
static void P_LoadSideDefs(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numsides = W_LumpLen(lump) / 30;
    if (numsides > 65536) I_Error("too many sides");
    for (int i = 0; i < numsides; i++) {
        uint32_t r = ba + 30 * i;
        int32_t sd = SIDEP(i);
        clear_words(sd, 1 << SIDE_SHIFT);
        S(sd, SD_TEXOFS, fx16(RS16(r)));
        S(sd, SD_ROWOFS, fx16(RS16(r + 2)));
        S(sd, SD_TOPTEX, R_TextureNumForName(r + 4));
        S(sd, SD_BOTTEX, R_TextureNumForName(r + 12));
        S(sd, SD_MIDTEX, R_TextureNumForName(r + 20));
        S(sd, SD_SECTOR, SECP(RU16(r + 28)));
    }
}

// 03 §2.2
static void P_LoadLineDefs(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numlines = W_LumpLen(lump) / 14;
    if (numlines > 32768) I_Error("too many lines");
    for (int i = 0; i < numlines; i++) {
        uint32_t r = ba + 14 * i;
        int32_t ld = LINEP(i);
        clear_words(ld, 1 << LINE_SHIFT);
        S(ld, LN_FLAGS, RS16(r + 4));
        S(ld, LN_SPECIAL, RS16(r + 6));
        S(ld, LN_TAG, RS16(r + 8));
        int32_t v1 = VERTP(RU16(r)), v2 = VERTP(RU16(r + 2));
        fixed_t x1 = RD(v1), y1 = RD(v1 + 1), x2 = RD(v2), y2 = RD(v2 + 1);
        S(ld, LN_V1X, x1); S(ld, LN_V1Y, y1); S(ld, LN_V2X, x2); S(ld, LN_V2Y, y2);
        fixed_t dx = (int32_t)((uint32_t)x2 - (uint32_t)x1), dy = (int32_t)((uint32_t)y2 - (uint32_t)y1);
        S(ld, LN_DX, dx); S(ld, LN_DY, dy);
        // slope: vertical, horizontal, else rising if dy (/) dx > 0, falling if not
        int slope;
        if (!dx) slope = 1;
        else if (!dy) slope = 0;
        else slope = FixedDiv(dy, dx) > 0 ? 2 : 3;
        S(ld, LN_SLOPE, slope);
        // bounding box
        S(ld, LN_BBOX_L, x1 < x2 ? x1 : x2); S(ld, LN_BBOX_R, x1 < x2 ? x2 : x1);
        S(ld, LN_BBOX_B, y1 < y2 ? y1 : y2); S(ld, LN_BBOX_T, y1 < y2 ? y2 : y1);
        int32_t sn0 = RS16(r + 10), sn1 = RS16(r + 12);
        S(ld, LN_SIDENUM0, sn0); S(ld, LN_SIDENUM1, sn1);
        S(ld, LN_SIDE0, sn0 != -1 ? SIDEP(sn0 & 0xffff) : 0);
        S(ld, LN_SIDE1, sn1 != -1 ? SIDEP(sn1 & 0xffff) : 0);
        if (sn0 == -1) I_Error("P_LoadLineDefs: line %d has no front sector", i);
        S(ld, LN_FRONTSEC, G(SIDEP(sn0 & 0xffff), SD_SECTOR));
        // the back sector depends only on the back side, not on the flag two-sided
        S(ld, LN_BACKSEC, sn1 != -1 ? G(SIDEP(sn1 & 0xffff), SD_SECTOR) : 0);
        S(ld, LN_INDEX, i);
    }
}

// 03 §2.6 (the sector is set in P_GroupLines)
static void P_LoadSubsectors(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numsubsectors = W_LumpLen(lump) / 4;
    if (numsubsectors > 32768) I_Error("too many subsectors");
    for (int i = 0; i < numsubsectors; i++) {
        int32_t ss = SSECP(i);
        clear_words(ss, 1 << SSEC_SHIFT);
        S(ss, SS_NUMLINES, RU16(ba + 4 * i));
        S(ss, SS_FIRSTLINE, RU16(ba + 4 * i + 2));
    }
}

// 03 §2.7
static void P_LoadNodes(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numnodes = W_LumpLen(lump) / 28;
    if (numnodes > 32768) I_Error("too many nodes");
    for (int i = 0; i < numnodes; i++) {
        uint32_t r = ba + 28 * i;
        int32_t nd = NODEP(i);
        clear_words(nd, 1 << NODE_SHIFT);
        S(nd, ND_X, fx16(RS16(r)));
        S(nd, ND_Y, fx16(RS16(r + 2)));
        S(nd, ND_DX, fx16(RS16(r + 4)));
        S(nd, ND_DY, fx16(RS16(r + 6)));
        for (int k = 0; k < 4; k++) {
            S(nd, ND_BBOX0 + k, fx16(RS16(r + 8 + 2 * k)));
            S(nd, ND_BBOX1 + k, fx16(RS16(r + 16 + 2 * k)));
        }
        S(nd, ND_CHILD0, RU16(r + 24));             // unsigned
        S(nd, ND_CHILD1, RU16(r + 26));
    }
}

// 03 §2.5
static void P_LoadSegs(int lump) {
    uint32_t ba = W_LumpPos(lump);
    numsegs = W_LumpLen(lump) / 12;
    if (numsegs > 65536) I_Error("too many segs");
    for (int i = 0; i < numsegs; i++) {
        uint32_t r = ba + 12 * i;
        int32_t sg = SEGP(i);
        clear_words(sg, 1 << SEG_SHIFT);
        int32_t v1 = VERTP(RU16(r)), v2 = VERTP(RU16(r + 2));
        S(sg, SG_V1X, RD(v1)); S(sg, SG_V1Y, RD(v1 + 1));
        S(sg, SG_V2X, RD(v2)); S(sg, SG_V2Y, RD(v2 + 1));
        S(sg, SG_ANGLE, (int32_t)((uint32_t)RU16(r + 4) << 16));   // upper 16 bits of an angle
        int32_t ld = LINEP(RU16(r + 6));
        int side = RS16(r + 8);
        S(sg, SG_OFFSET, fx16(RS16(r + 10)));
        S(sg, SG_LINE, ld);
        S(sg, SG_SIDENUM, side);
        int32_t sn = G(ld, side ? LN_SIDENUM1 : LN_SIDENUM0);
        if (sn == -1) I_Error("P_LoadSegs: seg %d on a missing side", i);
        int32_t sd = SIDEP(sn & 0xffff);
        S(sg, SG_SIDE, sd);
        S(sg, SG_FRONTSEC, G(sd, SD_SECTOR));
        // back sector: by the flag two-sided; flagged without the other side => made-up sector
        if (G(ld, LN_FLAGS) & 4) {
            int32_t on = G(ld, side ? LN_SIDENUM0 : LN_SIDENUM1);
            S(sg, SG_BACKSEC, on == -1 ? DUMMYSEC_BASE : G(SIDEP(on & 0xffff), SD_SECTOR));
        } else {
            S(sg, SG_BACKSEC, 0);
        }
    }
}

// 03 §2.5: the made-up sector
static void P_SetupDummySector(void) {
    clear_words(DUMMYSEC_BASE, 1 << SEC_SHIFT);
    S(DUMMYSEC_BASE, SEC_FLOORH, 1675863);
    S(DUMMYSEC_BASE, SEC_CEILH, 7341812);
    S(DUMMYSEC_BASE, SEC_INDEX, -1);             // not a map sector
}

// 03 §2.6 sector of a subsector, §2.8 line lists, centers, block ranges
static void P_GroupLines(void) {
    // subsector -> front sector of its first wall piece
    for (int i = 0; i < numsubsectors; i++) {
        int32_t ss = SSECP(i);
        S(ss, SS_SECTOR, G(SEGP(G(ss, SS_FIRSTLINE)), SG_FRONTSEC));
    }
    // count
    int32_t total = 0;
    for (int j = 0; j < numlines; j++) {
        int32_t li = LINEP(j);
        int32_t fs = G(li, LN_FRONTSEC), bs = G(li, LN_BACKSEC);
        total++; S(fs, SEC_LINECOUNT, G(fs, SEC_LINECOUNT) + 1);
        if (bs && bs != fs) { total++; S(bs, SEC_LINECOUNT, G(bs, SEC_LINECOUNT) + 1); }
    }
    if (total > 131072) I_Error("TODO(world): sector line lists of %d entries exceed LINELIST", total);
    linelist_total = total;
    // build, in sector order, each list in line order
    int32_t buf = LINELIST_BASE;
    for (int i = 0; i < numsectors; i++) {
        int32_t sec = SECP(i);
        fixed_t top = MININT, bottom = MAXINT, left = MAXINT, right = MININT;   // 03 §2.8 step 1
        S(sec, SEC_LINES, buf);
        int32_t start = buf;
        for (int j = 0; j < numlines; j++) {
            int32_t li = LINEP(j);
            if (G(li, LN_FRONTSEC) == sec || G(li, LN_BACKSEC) == sec) {
                WR(buf++, li);
                // step 2: first then second point; "only otherwise" kept
                for (int k = 0; k < 2; k++) {
                    fixed_t x = G(li, k ? LN_V2X : LN_V1X), y = G(li, k ? LN_V2Y : LN_V1Y);
                    if (x < left) left = x; else if (x > right) right = x;
                    if (y < bottom) bottom = y; else if (y > top) top = y;
                }
            }
        }
        if (buf - start != G(sec, SEC_LINECOUNT)) I_Error("P_GroupLines: miscounted");
        // step 3: center = sum with wraparound / 2 toward zero
        S(sec, SEC_SOUNDX, (int32_t)((uint32_t)right + (uint32_t)left) / 2);
        S(sec, SEC_SOUNDY, (int32_t)((uint32_t)top + (uint32_t)bottom) / 2);
        // block range
        int32_t block;
        block = (top - bmaporgy + MAXRADIUS) >> MAPBLOCKSHIFT;
        block = block >= bmapheight ? bmapheight - 1 : block;
        S(sec, SEC_BBOX_T, block);
        block = (bottom - bmaporgy - MAXRADIUS) >> MAPBLOCKSHIFT;
        block = block < 0 ? 0 : block;
        S(sec, SEC_BBOX_B, block);
        block = (right - bmaporgx + MAXRADIUS) >> MAPBLOCKSHIFT;
        block = block >= bmapwidth ? bmapwidth - 1 : block;
        S(sec, SEC_BBOX_R, block);
        block = (left - bmaporgx - MAXRADIUS) >> MAPBLOCKSHIFT;
        block = block < 0 ? 0 : block;
        S(sec, SEC_BBOX_L, block);
    }
}

// ======================= 04 §5.2 one thing =======================
static void copy_start(int32_t dst, int32_t mt) {
    S(dst, ST_X, G(mt, ST_X)); S(dst, ST_Y, G(mt, ST_Y)); S(dst, ST_ANGLE, G(mt, ST_ANGLE));
    S(dst, ST_TYPE, G(mt, ST_TYPE)); S(dst, ST_OPTIONS, G(mt, ST_OPTIONS)); S(dst, ST_VALID, 1);
}

void P_SpawnMapThing(int32_t mt) {
    int32_t type = G(mt, ST_TYPE), options = G(mt, ST_OPTIONS);
    // 1. deathmatch start
    if (type == 11) {
        if (numdmstarts < 10) { copy_start(DMSTARTS_BASE + 8 * numdmstarts, mt); numdmstarts++; }
        return;
    }
    // 2.
    if (type <= 0) return;
    // 3. player starts
    if (type <= 4) {
        copy_start(PSTARTS_BASE + 8 * (type - 1), mt);
        pstarts_seen |= 1 << (type - 1);
        if (!deathmatch) P_SpawnPlayer(PSTARTS_BASE + 8 * (type - 1));
        return;
    }
    // 4. network-only things
    if (!netgame && (options & 16)) return;
    // 5. skill (with -skill 0, gameskill -1 asks for bit 30)
    int32_t bit;
    if (gameskill == 0) bit = 1;
    else if (gameskill == SK_NIGHTMARE) bit = 4;
    else bit = (int32_t)(1u << ((gameskill - 1) & 31));
    if (!(options & bit)) return;
    // 6. type
    int i;
    for (i = 0; i < NUMMOBJTYPES; i++) if (mobjinfo[i][MI_THING_NUMBER] == type) break;
    if (i == NUMMOBJTYPES) I_Error("P_SpawnMapThing: unknown thing number %d at (%d, %d)", type, G(mt, ST_X), G(mt, ST_Y));
    // 7.
    if (deathmatch && (mobjinfo[i][MI_FLAGS] & MF_NOT_IN_DEATHMATCH)) return;
    // 8.
    if (nomonsters && (i == MT_LOST_SOUL || (mobjinfo[i][MI_FLAGS] & MF_COUNTS_AS_KILL))) return;
    // 9.
    fixed_t z = (mobjinfo[i][MI_FLAGS] & MF_HANGS_FROM_CEILING) ? ONCEILINGZ : ONFLOORZ;
    int32_t mobj = P_SpawnMobj(fx16(G(mt, ST_X)), fx16(G(mt, ST_Y)), z, i);
    // 10. map entry
    S(mobj, MO_SP_X, G(mt, ST_X)); S(mobj, MO_SP_Y, G(mt, ST_Y)); S(mobj, MO_SP_ANGLE, G(mt, ST_ANGLE));
    S(mobj, MO_SP_TYPE, type); S(mobj, MO_SP_OPTIONS, options);
    // 11.
    if (G(mobj, MO_TICS) > 0) S(mobj, MO_TICS, 1 + (P_Random() % G(mobj, MO_TICS)));
    // 12.
    if (G(mobj, MO_FLAGS) & MF_COUNTS_AS_KILL) totalkills++;
    if (G(mobj, MO_FLAGS) & MF_COUNTS_AS_ITEM) totalitems++;
    // 13.
    S(mobj, MO_ANGLE, ANG45 * (uint32_t)(G(mt, ST_ANGLE) / 45));
    // 14.
    if (options & 8) S(mobj, MO_FLAGS, G(mobj, MO_FLAGS) | MF_AMBUSH);
}

// 04 §5.1: things in lump order; outside Doom II some numbers end the placing
static void P_LoadThings(int lump) {
    uint32_t ba = W_LumpPos(lump);
    int n = W_LumpLen(lump) / 10;
    int32_t mt = MAPTHING_SCRATCH;
    for (int i = 0; i < n; i++) {
        uint32_t r = ba + 10 * i;
        clear_words(mt, 8);
        S(mt, ST_X, RS16(r)); S(mt, ST_Y, RS16(r + 2)); S(mt, ST_ANGLE, RS16(r + 4));
        S(mt, ST_TYPE, RS16(r + 6)); S(mt, ST_OPTIONS, RS16(r + 8));
        if (!is_doom2) {
            switch (G(mt, ST_TYPE)) {
            case 64: case 65: case 66: case 67: case 68: case 69: case 71: case 84: case 88: case 89:
                return;                              // this thing and all that follow are ignored
            }
        }
        P_SpawnMapThing(mt);
    }
}

// ======================= 03 §3 level start, steps 4..10 =======================
void P_SetupLevel(int episode, int map) {
    char name[16];
    uint32_t n0, n1;
    // step 4: all objects and movers of the previous level are gone
    P_InitThinkers();
    // step 5: find the map by its name; level clock 0
    if (is_doom2) snprintf(name, sizeof name, "MAP%02d", map);
    else snprintf(name, sizeof name, "E%dM%d", episode, map);
    name8(name, &n0, &n1);
    int lumpnum = W_GetNumForName(n0, n1);           // missing: fatal
    leveltime = 0;
    // step 6: load the map (order of the original)
    P_LoadBlockMap(lumpnum + ML_BLOCKMAP);
    P_LoadVertexes(lumpnum + ML_VERTEXES);
    P_LoadSectors(lumpnum + ML_SECTORS);
    P_LoadSideDefs(lumpnum + ML_SIDEDEFS);
    P_LoadLineDefs(lumpnum + ML_LINEDEFS);
    P_LoadSubsectors(lumpnum + ML_SSECTORS);
    P_LoadNodes(lumpnum + ML_NODES);
    P_SetupDummySector();
    P_LoadSegs(lumpnum + ML_SEGS);
    reject_ba = W_LumpPos(lumpnum + ML_REJECT);
    reject_len = W_LumpLen(lumpnum + ML_REJECT);
    P_GroupLines();
    numdmstarts = 0;                                 // (the body queue is reset by G_DoLoadLevel)
    // step 7: things
    pstarts_seen = 0;
    P_LoadThings(lumpnum + ML_THINGS);
    if (!deathmatch) {                               // 04 §5.1: a player in the game without a start
        for (int p = 0; p < 4; p++)
            if (G(PLAYERP(p), P_INGAME) && !(pstarts_seen & (1 << p)))
                I_Error("P_SetupLevel: no start for player %d in %s", p + 1, name);
    }
    // step 8: deathmatch bodies, in player order (04 §7.3, load-time test in G_CheckSpot)
    if (deathmatch) {
        for (int p = 0; p < 4; p++) {
            if (!G(PLAYERP(p), P_INGAME)) continue;
            S(PLAYERP(p), P_MO, 0);
            G_DeathMatchSpawnPlayer(p);
        }
    }
    // step 9: list of items to come back
    iquehead = iquetail = 0;
    // step 10: sector and line specials
    P_SpawnSpecials();
}
