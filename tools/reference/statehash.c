// Per-tic state hash for Chocolate Doom (GPLv2), as defined in spec/14-state-hash.md.
// Built into the reference port by tools/reference/build.sh. Read-only: never touches
// game state or the RNG.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "i_video.h"
#include "doomdef.h"
#include "doomstat.h"
#include "d_player.h"
#include "p_local.h"
#include "p_spec.h"
#include "m_argv.h"
#include "m_random.h"
extern int prndindex;
#include "r_state.h"

extern int numspechit;
extern plat_t *activeplats[MAXPLATS];
extern ceiling_t *activeceilings[MAXCEILINGS];

void T_VerticalDoor(vldoor_t *);
void T_MoveFloor(floormove_t *);
void T_MoveCeiling(ceiling_t *);
void T_PlatRaise(plat_t *);
void T_LightFlash(lightflash_t *);
void T_StrobeFlash(strobe_t *);
void T_Glow(glow_t *);
void T_FireFlicker(fireflicker_t *);

static FILE *hashfile;
static int dumptic = -1;
static char dumpbase[512];
static FILE *dump;          // non-NULL only while writing a dump

typedef unsigned int u32;

static u32 h_new(void) { return 0x811C9DC5u; }
static u32 h_i32(u32 h, int v)
{
    u32 u = (u32) v;
    for (int i = 0; i < 4; i++) { h ^= (u >> (8 * i)) & 0xff; h *= 0x01000193u; }
    return h;
}

// Each value goes through F(): hashes it and, when dumping, also writes it.
static int first_in_record;
#define F(v) do { int _v = (int)(v); h = h_i32(h, _v); \
    if (dump) { fprintf(dump, first_in_record ? "%d" : ",%d", _v); first_in_record = 0; } } while (0)
static void rec_begin(void) { if (dump) { fputs("[", dump); first_in_record = 1; } }
static void rec_end(int last) { if (dump) fputs(last ? "]" : "],", dump); }

static mobj_t **mobjs; static int nmobjs, capmobjs;

static int is_removed(thinker_t *t) { return t->function.acv == (actionf_v)(-1); }

static void enumerate_mobjs(void)
{
    nmobjs = 0;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next)
    {
        if (t->function.acp1 != (actionf_p1) P_MobjThinker) continue;
        if (nmobjs == capmobjs) { capmobjs = capmobjs ? capmobjs * 2 : 1024;
            mobjs = realloc(mobjs, capmobjs * sizeof *mobjs); }
        mobjs[nmobjs++] = (mobj_t *) t;
    }
}

static int idx(mobj_t *m)
{
    if (!m) return -1;
    if (m->thinker.function.acv == (actionf_v)(-1)) return -1;
    for (int i = 0; i < nmobjs; i++) if (mobjs[i] == m) return i;
    return -1;
}

static int stateidx(state_t *s) { return s ? (int)(s - states) : -1; }
static int secidx(sector_t *s) { return s ? (int)(s - sectors) : -1; }

static u32 sec_R(void) { u32 h = h_new(); F(prndindex); return h; }

static u32 sec_P(void)
{
    u32 h = h_new();
    for (int i = 0; i < MAXPLAYERS; i++)
    {
        player_t *p = &players[i];
        rec_begin();
        F(playeringame[i]);
        if (playeringame[i])
        {
            mobj_t *mo = p->mo;
            F(p->playerstate); F(idx(mo));
            F(mo ? mo->x : 0); F(mo ? mo->y : 0); F(mo ? mo->z : 0); F(mo ? mo->angle : 0);
            F(mo ? mo->momx : 0); F(mo ? mo->momy : 0); F(mo ? mo->momz : 0);
            F(p->viewz); F(p->viewheight); F(p->deltaviewheight); F(p->bob);
            F(p->health); F(p->armorpoints); F(p->armortype);
            F(p->readyweapon); F(p->pendingweapon);
            for (int k = 0; k < NUMAMMO; k++) F(p->ammo[k]);
            for (int k = 0; k < NUMAMMO; k++) F(p->maxammo[k]);
            for (int k = 0; k < NUMWEAPONS; k++) F(p->weaponowned[k]);
            for (int k = 0; k < NUMCARDS; k++) F(p->cards[k]);
            for (int k = 0; k < NUMPOWERS; k++) F(p->powers[k]);
            F(p->backpack); F(p->killcount); F(p->itemcount); F(p->secretcount);
            F(p->damagecount); F(p->bonuscount); F(p->extralight); F(p->fixedcolormap);
            F(p->refire); F(p->attackdown); F(p->usedown); F(p->cheats); F(idx(p->attacker));
            for (int k = 0; k < NUMPSPRITES; k++)
            { F(stateidx(p->psprites[k].state)); F(p->psprites[k].tics);
              F(p->psprites[k].sx); F(p->psprites[k].sy); }
        }
        rec_end(i == MAXPLAYERS - 1);
    }
    return h;
}

static u32 sec_M(void)
{
    u32 h = h_new();
    F(nmobjs);
    if (dump) fputs(",", dump);
    for (int i = 0; i < nmobjs; i++)
    {
        mobj_t *m = mobjs[i];
        rec_begin();
        F(m->type); F(m->x); F(m->y); F(m->z); F(m->angle);
        F(m->momx); F(m->momy); F(m->momz); F(m->floorz); F(m->ceilingz);
        F(m->radius); F(m->height); F(m->health); F(stateidx(m->state)); F(m->tics);
        F(m->sprite); F(m->frame); F(m->flags); F(m->movedir); F(m->movecount);
        F(m->reactiontime); F(m->threshold); F(m->lastlook);
        F(idx(m->target)); F(idx(m->tracer));
        F(m->player ? (int)(m->player - players) : -1);
        rec_end(i == nmobjs - 1);
    }
    return h;
}

static u32 sec_S(void)
{
    u32 h = h_new();
    for (int i = 0; i < numsectors; i++)
    {
        sector_t *s = &sectors[i];
        rec_begin();
        F(s->floorheight); F(s->ceilingheight); F(s->lightlevel); F(s->special); F(s->tag);
        F(s->floorpic); F(s->ceilingpic); F(s->specialdata != NULL);
        F(s->soundtraversed); F(idx(s->soundtarget));
        rec_end(i == numsectors - 1);
    }
    return h;
}

static u32 sec_L(void)
{
    u32 h = h_new();
    for (int i = 0; i < numlines; i++) { rec_begin(); F(lines[i].special); F(lines[i].flags & ~0x100); rec_end(0); }
    for (int i = 0; i < numsides; i++)
    {
        side_t *s = &sides[i];
        rec_begin();
        F(s->textureoffset); F(s->rowoffset); F(s->toptexture); F(s->bottomtexture); F(s->midtexture);
        rec_end(i == numsides - 1);
    }
    return h;
}

static int in_list(void *p, void **list, int n)
{
    for (int i = 0; i < n; i++) if (list[i] == p) return 1;
    return 0;
}

static u32 sec_T(void)
{
    u32 h = h_new();
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next)
    {
        if (is_removed(t) || t->function.acp1 == (actionf_p1) P_MobjThinker) continue;
        actionf_p1 f = t->function.acp1;
        rec_begin();
        if (f == (actionf_p1) T_VerticalDoor)
        { vldoor_t *d = (vldoor_t *) t; F(1); F(d->type); F(secidx(d->sector)); F(d->topheight);
          F(d->speed); F(d->direction); F(d->topwait); F(d->topcountdown); }
        else if (f == (actionf_p1) T_MoveFloor)
        { floormove_t *d = (floormove_t *) t; F(2); F(d->type); F(d->crush); F(secidx(d->sector));
          F(d->direction); F(d->newspecial); F(d->texture); F(d->floordestheight); F(d->speed); }
        else if (f == (actionf_p1) T_MoveCeiling
                 || (f == NULL && in_list(t, (void **) activeceilings, MAXCEILINGS)))
        { ceiling_t *d = (ceiling_t *) t; F(3); F(d->type); F(secidx(d->sector)); F(d->bottomheight);
          F(d->topheight); F(d->speed); F(d->crush); F(d->direction); F(d->tag); F(d->olddirection); }
        else if (f == (actionf_p1) T_PlatRaise
                 || (f == NULL && in_list(t, (void **) activeplats, MAXPLATS)))
        { plat_t *d = (plat_t *) t; F(4); F(secidx(d->sector)); F(d->speed); F(d->low); F(d->high);
          F(d->wait); F(d->count); F(d->status); F(d->oldstatus); F(d->crush); F(d->tag); F(d->type); }
        else if (f == (actionf_p1) T_LightFlash)
        { lightflash_t *d = (lightflash_t *) t; F(5); F(secidx(d->sector)); F(d->count);
          F(d->maxlight); F(d->minlight); F(d->maxtime); F(d->mintime); }
        else if (f == (actionf_p1) T_StrobeFlash)
        { strobe_t *d = (strobe_t *) t; F(6); F(secidx(d->sector)); F(d->count); F(d->minlight);
          F(d->maxlight); F(d->darktime); F(d->brighttime); }
        else if (f == (actionf_p1) T_Glow)
        { glow_t *d = (glow_t *) t; F(7); F(secidx(d->sector)); F(d->minlight); F(d->maxlight);
          F(d->direction); }
        else if (f == (actionf_p1) T_FireFlicker)
        { fireflicker_t *d = (fireflicker_t *) t; F(8); F(secidx(d->sector)); F(d->count);
          F(d->maxlight); F(d->minlight); }
        else
        { F(0); }  // unknown thinker kind: should not happen
        rec_end(0);
    }
    rec_begin(); F(numspechit); rec_end(1);
    return h;
}

void SH_Init(void)
{
    int p = M_CheckParmWithArgs("-statehash", 1);
    if (p > 0)
    {
        hashfile = fopen(myargv[p + 1], "w");
        if (!hashfile) { fprintf(stderr, "cannot open %s\n", myargv[p + 1]); exit(1); }
        snprintf(dumpbase, sizeof dumpbase, "%s", myargv[p + 1]);
    }
    p = M_CheckParmWithArgs("-statedump", 1);
    if (p > 0) dumptic = atoi(myargv[p + 1]);
}

// Called at the very end of G_Ticker.
void SH_Tic(void)
{
    if (!hashfile || gamestate != GS_LEVEL) return;
    enumerate_mobjs();

    if (gametic == dumptic)
    {
        char name[600];
        snprintf(name, sizeof name, "%s.%d.json", dumpbase, gametic);
        dump = fopen(name, "w");
    }
    u32 r, p, m, s, l, t;
    if (dump) fputs("{\"R\":[", dump);  first_in_record = 1;  r = sec_R();
    if (dump) fputs("],\"P\":[", dump); p = sec_P();
    if (dump) fputs("],\"M\":[", dump); first_in_record = 1; m = sec_M();
    if (dump) fputs("],\"S\":[", dump); s = sec_S();
    if (dump) fputs("],\"L\":[", dump); l = sec_L();
    if (dump) fputs("],\"T\":[", dump); t = sec_T();
    if (dump) { fputs("]}\n", dump); fclose(dump); dump = NULL; }

    u32 h = h_new();
    h = h_i32(h, leveltime); h = h_i32(h, gametic); h = h_i32(h, gameepisode); h = h_i32(h, gamemap);
    h = h_i32(h, r); h = h_i32(h, p); h = h_i32(h, m); h = h_i32(h, s); h = h_i32(h, l); h = h_i32(h, t);
    fprintf(hashfile, "%d E%dM%d %d R=%02x P=%08x M=%08x S=%08x L=%08x T=%08x ALL=%08x\n",
            gametic, gameepisode, gamemap, leveltime, prndindex, p, m, s, l, t, h);
}

// ---- frames: -framedump <tic> <file>, -videoout <file> (spec/14 "Frame output") ----
extern pixel_t *I_VideoBuffer;
static unsigned char sh_pal[768];
static FILE *videofile;
static unsigned char *pending;      // last frame shown for pending_tic
static int pending_tic = -1;
static int framedump_tic = -1;
static char framedump_name[512];

void SH_Palette(int i, int r, int g, int b) { sh_pal[3*i] = r; sh_pal[3*i+1] = g; sh_pal[3*i+2] = b; }

static void flush_pending(void)
{
    if (pending_tic < 0) return;
    if (videofile)
    {
        static unsigned char rgb[320 * 200 * 3];
        for (int i = 0; i < 320 * 200; i++)
        memcpy(rgb + 3*i, pending + 64000 + 3*pending[i], 3);
        fwrite(rgb, 1, sizeof rgb, videofile);
    }
    if (pending_tic == framedump_tic)
    {
        FILE *f = fopen(framedump_name, "wb");
        if (f) { fwrite(pending, 1, 64000 + 768, f); fclose(f); }
    }
    pending_tic = -1;
}

void SH_FrameInit(void)
{
    int p = M_CheckParmWithArgs("-videoout", 1);
    if (p > 0) videofile = fopen(myargv[p + 1], "wb");
    p = M_CheckParmWithArgs("-framedump", 2);
    if (p > 0) { framedump_tic = atoi(myargv[p + 1]);
                 snprintf(framedump_name, sizeof framedump_name, "%s", myargv[p + 2]); }
    if (videofile || framedump_tic >= 0) pending = malloc(64000 + 768);
    atexit(flush_pending);
}

// Called from I_FinishUpdate. The frame belongs to the last completed tic (gametic - 1);
// only the last frame shown for each tic is kept, so output has one frame per tic.
void SH_Frame(void)
{
    if (!pending || gamestate != GS_LEVEL) return;
    int tic = gametic - 1;
    if (tic != pending_tic) flush_pending();
    memcpy(pending, I_VideoBuffer, 64000);
    memcpy(pending + 64000, sh_pal, 768);
    pending_tic = tic;
}
