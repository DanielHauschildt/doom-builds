// p_sight.c -- ch 05 §13 sight: the table of hidden sectors (REJECT, with the short-table rule of
// 03 §2.9 / 13 #22) and the line of sight through the tree of dividing lines.
// Sight never sets the last opening.  C reference model (testbench only). GPLv2.
//
// REGISTERS (static, this file):
//   sightzstart            eye height of the viewer
//   s_topslope, s_bottomslope   the window
//   strace (x,y,dx,dy), t2x, t2y   the sight line and the seen object's position
#include "game.h"

static fixed_t sightzstart, s_topslope, s_bottomslope;
static divline_t strace;
static fixed_t t2x, t2y;

// 03 §2.9: byte i of the sight table; past the lump's end come 16 fixed bytes, then zeros.
int P_RejectByte(int32_t i) {
    if (i < reject_len) return RB(reject_ba + (uint32_t)i);
    int32_t k = i - reject_len;
    uint32_t w;
    switch (k >> 2) {
    case 0: w = 4u * (uint32_t)linelist_total + 24u; break;
    case 1: w = 0; break;
    case 2: w = 50; break;
    case 3: w = 0x001D4A11u; break;
    default: return 0;
    }
    return (w >> ((k & 3) * 8)) & 0xff;
}

// 05 §13.3 sight side test: 0 front, 1 back, 2 on the line.
static int P_DivlineSide(fixed_t x, fixed_t y, divline_t *node) {
    if (!node->dx) {                                  // vertical (also length 0)
        if (x == node->x) return 2;
        if (x <= node->x) return node->dy > 0;
        return node->dy < 0;
    }
    if (!node->dy) {                                  // horizontal
        if (x == node->y) return 2;                   // point's x against the line's y: kept
        if (y <= node->y) return node->dx < 0;
        return node->dx > 0;
    }
    fixed_t dx = x - node->x, dy = y - node->y;
    // plain whole numbers, wrapping at 32 bits
    int32_t left = (int32_t)((uint32_t)(node->dy >> FRACBITS) * (uint32_t)(dx >> FRACBITS));
    int32_t right = (int32_t)((uint32_t)(dy >> FRACBITS) * (uint32_t)(node->dx >> FRACBITS));
    if (right < left) return 0;
    if (left == right) return 2;
    return 1;
}

// 05 §13.2: test the lines of the wall pieces of one subsector.  Returns 0 if sight is blocked.
static int P_CrossSubsector(int num) {
    int32_t sub = SSECP(num);
    int count = G(sub, SS_NUMLINES);
    int32_t seg = SEGP(G(sub, SS_FIRSTLINE));
    for (; count; seg += (1 << SEG_SHIFT), count--) {
        int32_t line = G(seg, SG_LINE);
        if (G(line, LN_VALID) == validcount) continue;     // each line counts once
        S(line, LN_VALID, validcount);
        fixed_t v1x = G(line, LN_V1X), v1y = G(line, LN_V1Y), v2x = G(line, LN_V2X), v2y = G(line, LN_V2Y);
        // step 1: crossed?
        int s1 = P_DivlineSide(v1x, v1y, &strace);
        int s2 = P_DivlineSide(v2x, v2y, &strace);
        if (s1 == s2) continue;
        divline_t divl;
        divl.x = v1x; divl.y = v1y; divl.dx = v2x - v1x; divl.dy = v2y - v1y;
        s1 = P_DivlineSide(strace.x, strace.y, &divl);
        s2 = P_DivlineSide(t2x, t2y, &divl);
        if (s1 == s2) continue;
        // step 2: no back side, or not flagged two-sided, blocks
        if (G(line, LN_SIDENUM1) == -1 || !(G(line, LN_FLAGS) & 4)) return 0;
        int32_t front = G(seg, SG_FRONTSEC), back = G(seg, SG_BACKSEC);
        fixed_t ff = G(front, SEC_FLOORH), bf = G(back, SEC_FLOORH);
        fixed_t fc = G(front, SEC_CEILH), bc = G(back, SEC_CEILH);
        // step 3
        if (ff == bf && fc == bc) continue;
        // step 4 (local edges: sight doesn't change the last opening)
        fixed_t top = fc < bc ? fc : bc;
        fixed_t bottom = ff > bf ? ff : bf;
        if (bottom >= top) return 0;
        // step 5
        fixed_t frac = P_InterceptVector(&strace, &divl);
        if (ff != bf) {
            fixed_t slope = FixedDiv(bottom - sightzstart, frac);
            if (slope > s_bottomslope) s_bottomslope = slope;
        }
        if (fc != bc) {
            fixed_t slope = FixedDiv(top - sightzstart, frac);
            if (slope < s_topslope) s_topslope = slope;
        }
        if (s_topslope <= s_bottomslope) return 0;
    }
    return 1;
}

// 05 §13.2: walk the tree of dividing lines.  Returns 0 if blocked.
static int P_CrossBSPNode(int32_t bspnum) {
    if (bspnum & 0x8000) {
        if (bspnum == -1) return P_CrossSubsector(0);      // map without dividing lines
        return P_CrossSubsector(bspnum & 0x7fff);
    }
    int32_t node = NODEP(bspnum);
    divline_t dl;
    dl.x = G(node, ND_X); dl.y = G(node, ND_Y); dl.dx = G(node, ND_DX); dl.dy = G(node, ND_DY);
    int side = P_DivlineSide(strace.x, strace.y, &dl);
    if (side == 2) side = 0;                               // on the line counts as front
    if (!P_CrossBSPNode(G(node, ND_CHILD0 + side))) return 0;
    if (side == P_DivlineSide(t2x, t2y, &dl)) return 1;    // seen object on the same side
    return P_CrossBSPNode(G(node, ND_CHILD0 + (side ^ 1)));
}

// 05 §13: can t1 (viewer) see t2?
int P_CheckSight(int32_t t1, int32_t t2) {
    // 13.1 table of hidden sectors (sectors where the objects were last linked)
    int32_t s1 = G(G(G(t1, MO_SUBSEC), SS_SECTOR), SEC_INDEX);
    int32_t s2 = G(G(G(t2, MO_SUBSEC), SS_SECTOR), SEC_INDEX);
    int32_t pnum = s1 * numsectors + s2;
    if (P_RejectByte(pnum >> 3) & (1 << (pnum & 7))) return 0;
    // 13.2
    validcount++;
    fixed_t h1 = G(t1, MO_HEIGHT);
    sightzstart = G(t1, MO_Z) + h1 - (h1 >> 2);
    s_topslope = (G(t2, MO_Z) + G(t2, MO_HEIGHT)) - sightzstart;
    s_bottomslope = G(t2, MO_Z) - sightzstart;
    strace.x = G(t1, MO_X); strace.y = G(t1, MO_Y);
    t2x = G(t2, MO_X); t2y = G(t2, MO_Y);
    strace.dx = t2x - strace.x; strace.dy = t2y - strace.y;
    return P_CrossBSPNode(numnodes - 1);
}
