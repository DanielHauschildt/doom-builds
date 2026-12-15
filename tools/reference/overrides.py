#!/usr/bin/env python3
"""Add the spec/overrides rules to an instrumented Chocolate Doom tree (after build.sh).
Usage: overrides.py <chocolate-doom dir>. Choose at run time: DOOM_OVERRIDE=superhot|necromancer|noir."""
import sys, os
root = sys.argv[1] + "/src/"
def patch(path, *subs):
    s = open(root + path).read()
    for old, new in subs:
        assert s.count(old) == 1, (path, s.count(old), old)
        s = s.replace(old, new)
    open(root + path, "w").write(s)
def within(path, start, end, old, new, count=1):
    s = open(root + path).read()
    i = s.index(start); j = s.index(end, i)
    body = s[i:j]; assert body.count(old) == count, (path, start, body.count(old), old)
    open(root + path, "w").write(s[:i] + body.replace(old, new) + s[j:])

open(root + "override.h", "w").write('''#ifndef OVERRIDE_H
#define OVERRIDE_H
extern int ov_superhot, ov_necro, ov_noir;
#define MF_THRALL 0x10000000
#define THRALL(m) (ov_necro && ((m)->flags & MF_THRALL))
#endif
''')
open(root + "override.c", "w").write('''#include <stdlib.h>
#include <string.h>
#include "override.h"
int ov_superhot, ov_necro, ov_noir;
__attribute__((constructor)) static void ov_init(void)
{
    const char *s = getenv("DOOM_OVERRIDE");
    if (!s || !*s) return;
    ov_superhot = !strcmp(s, "superhot"); ov_necro = !strcmp(s, "necromancer"); ov_noir = !strcmp(s, "noir");
    if (!ov_superhot && !ov_necro && !ov_noir) abort();
}
''')
patch("CMakeLists.txt", ("z_zone.c            z_zone.h", "z_zone.c            z_zone.h\n    override.c          override.h"))
INC = '#include "override.h"\n'
for f in ("doom/p_tick.c", "doom/p_mobj.c", "doom/p_inter.c", "doom/p_enemy.c", "doom/p_map.c",
          "doom/r_plane.c", "doom/r_segs.c", "doom/r_things.c", "i_video.c"):
    s = open(root + f).read(); i = s.index("#include"); open(root + f, "w").write(s[:i] + INC + s[i:])

# superhot
patch("doom/p_tick.c", ('#include "doomstat.h"\n', '#include "doomstat.h"\n#include "d_event.h"\n'))
patch("doom/p_tick.c",
 ("void P_Ticker (void)\n{\n    int\t\ti;\n", '''static void P_RunFrozen (void)
{
    thinker_t *t = thinkercap.next, *n;
    while (t != &thinkercap)
    {
        if (t->function.acv == (actionf_v)(-1))
        {
            n = t->next; t->next->prev = t->prev; t->prev->next = t->next; Z_Free(t);
        }
        else
        {
            if (t->function.acp1 == (actionf_p1) P_MobjThinker && ((mobj_t *) t)->player)
                t->function.acp1 (t);
            n = t->next;
        }
        t = n;
    }
}

void P_Ticker (void)
{
    int		i;
    int		world = 1;
'''),
 ("    for (i=0 ; i<MAXPLAYERS ; i++)\n\tif (playeringame[i])\n\t    P_PlayerThink", '''    if (ov_superhot)
    {
        world = (leveltime & 7) == 0;
        for (i=0 ; i<MAXPLAYERS ; i++)
            if (playeringame[i])
            {
                ticcmd_t *c = &players[i].cmd;
                if (players[i].playerstate != PST_LIVE || c->forwardmove || c->sidemove) world = 1;
                if (!(c->buttons & BT_SPECIAL) && (c->buttons & (BT_ATTACK|BT_USE|BT_CHANGE))) world = 1;
            }
    }
    for (i=0 ; i<MAXPLAYERS ; i++)
	if (playeringame[i])
	    P_PlayerThink'''),
 ("    P_RunThinkers ();\n    P_UpdateSpecials ();\n    P_RespawnSpecials ();\n",
  "    if (world)\n    {\n    P_RunThinkers ();\n    P_UpdateSpecials ();\n    P_RespawnSpecials ();\n    }\n    else P_RunFrozen ();\n"))

# necromancer
patch("doom/p_mobj.c", ("\t// check for nightmare respawn\n", '''	if (ov_necro && (mobj->flags & MF_CORPSE) && !(mobj->flags & MF_THRALL)
	    && mobj->info->raisestate != S_NULL && mobj->height != 0)
	{
	    boolean ok;
	    if (++mobj->movecount < 175) return;
	    if (leveltime & 15) return;
	    mobj->height <<= 2;
	    ok = P_CheckPosition (mobj, mobj->x, mobj->y);
	    mobj->height >>= 2;
	    if (!ok) return;
	    S_StartSound (mobj, sfx_slop);
	    P_SetMobjState (mobj, mobj->info->raisestate);
	    mobj->height <<= 2;
	    mobj->flags = (mobj->info->flags & ~MF_COUNTKILL) | MF_THRALL;
	    mobj->health = mobj->info->spawnhealth;
	    mobj->target = NULL;
	    mobj->threshold = 0;
	    mobj->movecount = 0;
	    return;
	}
	// check for nightmare respawn
'''))
patch("doom/p_inter.c",
 ("    target->flags &= ~(MF_SHOOTABLE|MF_FLOAT|MF_SKULLFLY);", "    if (ov_necro) target->movecount = 0;\n    target->flags &= ~(MF_SHOOTABLE|MF_FLOAT|MF_SKULLFLY);"),
 ("    // Drop stuff.\n", "    if (THRALL(target)) return;\n    // Drop stuff.\n"),
 ("    if (target->health <= 0)\n\treturn;\n", "    if (target->health <= 0)\n\treturn;\n    if (source && THRALL(source) && (target->player || THRALL(target)))\n\treturn;\n"),
 ("\t && source->type != MT_VILE)", "\t && source->type != MT_VILE\n\t && !(THRALL(target) && (source->player || THRALL(source))))"))
within("doom/p_enemy.c", "\nP_LookForPlayers\n", "\n}", "    c = 0;\n", '''    if (THRALL(actor))
    {
        thinker_t *th; mobj_t *best = NULL; fixed_t bestdist = 1024*FRACUNIT;
        for (th = thinkercap.next; th != &thinkercap; th = th->next)
        {
            mobj_t *m = (mobj_t *) th;
            if (th->function.acp1 != (actionf_p1) P_MobjThinker) continue;
            if (m == actor || m->health <= 0) continue;
            if (!(m->flags & MF_SHOOTABLE) || !(m->flags & MF_COUNTKILL) || THRALL(m)) continue;
            dist = P_AproxDistance (m->x - actor->x, m->y - actor->y);
            if (dist >= bestdist || !P_CheckSight (actor, m)) continue;
            best = m; bestdist = dist;
        }
        if (!best) return false;
        actor->target = best;
        return true;
    }

    c = 0;
''')
within("doom/p_enemy.c", "\nvoid A_Look (", "\n}", "    if (targ\n", "    if (THRALL(actor)) targ = NULL;\n    if (targ\n")
within("doom/p_enemy.c", "\nA_PainShootSkull\n", "\n}", "    newmobj->target = actor->target;", "    if (THRALL(actor)) newmobj->flags |= MF_THRALL;\n    newmobj->target = actor->target;")
within("doom/p_enemy.c", "\nvoid A_BossDeath (", "\n}", "    if ( gamemode == commercial)\n    {\n\tif (gamemap != 7)", "    if (THRALL(mo)) return;\n    if ( gamemode == commercial)\n    {\n\tif (gamemap != 7)")
within("doom/p_enemy.c", "\nvoid A_BossDeath (", "\n}", "\tif (mo2 != mo\n", "\tif (mo2 != mo && !THRALL(mo2)\n")
within("doom/p_map.c", "\nboolean PIT_CheckThing (" if "\nboolean PIT_CheckThing (" in open(root+"doom/p_map.c").read() else "PIT_CheckThing (mobj_t* thing)\n", "\n}", "\tif (tmthing->target \n", "\tif (tmthing->target && !THRALL(tmthing->target) == !THRALL(thing)\n")
within("doom/r_things.c", "R_ProjectSprite (", "\n}", "thing->frame & FF_FULLBRIGHT)", "(thing->frame & FF_FULLBRIGHT) || THRALL(thing))")

# noir
patch("i_video.c", ("void I_SetPalette (byte *doompalette)\n{\n    int i;\n", '''void I_SetPalette (byte *doompalette)
{
    int i;
    static byte noir[768];

    if (ov_noir)
    {
        for (i=0; i<256; ++i)
        {
            int r = doompalette[i*3], g = doompalette[i*3+1], b = doompalette[i*3+2], y;
            if (r >= 80 && r >= 2*g && r >= 2*b) { g >>= 2; b >>= 2; }
            else
            {
                y = (77*r + 150*g + 29*b) >> 8;
                y = y < 128 ? (y*y) >> 7 : 255 - (((255-y)*(255-y)) >> 7);
                r = g = b = y;
            }
            noir[i*3] = r; noir[i*3+1] = g; noir[i*3+2] = b;
        }
        doompalette = noir;
    }
'''))
LIGHT = ">> LIGHTSEGSHIFT)+extralight"
for f, n in (("doom/r_plane.c", 1), ("doom/r_segs.c", 2), ("doom/r_things.c", 1)):
    s = open(root + f).read(); assert s.count(LIGHT) == n, (f, s.count(LIGHT))
    open(root + f, "w").write(s.replace(LIGHT, LIGHT + " - 2*ov_noir"))
patch("doom/r_things.c", ("\t+extralight;", "\t+extralight - 2*ov_noir;"))
print("overrides added")
