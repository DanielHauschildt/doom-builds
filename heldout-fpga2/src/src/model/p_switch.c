// p_switch.c -- chapter 08 §10: switch textures, returning switches (BUTTONS_BASE).
// C reference model (testbench only).  GPLv2.
//
// REGISTERS:
//   numswitches   number of texture pairs stored at SWITCHTEX_BASE (boot)
#include "game.h"

int numswitches;

// ======================= boot: switch list (§10, decision #10) =======================
// SWITCHTEX_BASE: off, on, off, on, ... texture numbers, terminated by -1.
void P_InitSwitchList(void) {
    // Doom II: games 1..3; registered/Ultimate: 1..2.
    // TODO(sectors): shareware (game 1 only) is not distinguished; game.h has no shareware flag.
    int episode = is_doom2 ? 3 : 2;
    int index = 0;
    for (int i = 0; i < NUMSWITCHES; i++) {
        int game = switchnames[i][4];
        if (!game) break;
        if (game <= episode) {
            int t1 = R_CheckTextureNumForName(switchnames[i][0], switchnames[i][1]);
            int t2 = R_CheckTextureNumForName(switchnames[i][2], switchnames[i][3]);
            if (t1 == -1 || t2 == -1) I_Error("P_InitSwitchList: missing switch texture");
            WR(SWITCHTEX_BASE + index++, t1);
            WR(SWITCHTEX_BASE + index++, t2);
        }
    }
    numswitches = index / 2;
    WR(SWITCHTEX_BASE + index, -1);
}

void P_ClearButtons(void) {
    for (int i = 0; i < MAXBUTTONS * BUTTON_SIZE; i++) WR(BUTTONS_BASE + i, 0);
}

// §10 returning: same line already present -> nothing; else first free place; none free -> fatal.
static void P_StartButton(int32_t line, int where, int texture, int time) {
    for (int i = 0; i < MAXBUTTONS; i++) {
        int32_t b = BUTTONS_BASE + i * BUTTON_SIZE;
        if (G(b, BT_TIMER) && G(b, BT_LINE) == line) return;
    }
    for (int i = 0; i < MAXBUTTONS; i++) {
        int32_t b = BUTTONS_BASE + i * BUTTON_SIZE;
        if (!G(b, BT_TIMER)) {
            S(b, BT_LINE, line);
            S(b, BT_WHERE, where);
            S(b, BT_TEXTURE, texture);
            S(b, BT_TIMER, time);
            S(b, BT_SOUNDORG, G(line, LN_FRONTSEC));
            return;
        }
    }
    I_Error("P_StartButton: no button slots left!");
}

// §10 changing the texture (front side only).
void P_ChangeSwitchTexture(int32_t line, int useAgain) {
    if (!useAgain) S(line, LN_SPECIAL, 0);       // once: set to 0 first
    int32_t side = G(line, LN_SIDE0);
    int texTop = G(side, SD_TOPTEX), texMid = G(side, SD_MIDTEX), texBot = G(side, SD_BOTTEX);
    int sound = SFX_SWTCHN;
    if (G(line, LN_SPECIAL) == 11) sound = SFX_SWTCHX;   // never true: special already 0 (kept)
    // sound position: sector of the FIRST place, or nowhere (#29 / §10)
    int32_t org = G(BUTTONS_BASE, BT_SOUNDORG);
    for (int i = 0; i < numswitches * 2; i++) {
        int sw = RD(SWITCHTEX_BASE + i), other = RD(SWITCHTEX_BASE + (i ^ 1));
        if (sw == texTop) {
            S_StartSound(org, sound);
            S(side, SD_TOPTEX, other);
            if (useAgain) P_StartButton(line, BW_TOP, sw, BUTTONTIME);
            return;
        } else if (sw == texMid) {
            S_StartSound(org, sound);
            S(side, SD_MIDTEX, other);
            if (useAgain) P_StartButton(line, BW_MIDDLE, sw, BUTTONTIME);
            return;
        } else if (sw == texBot) {
            S_StartSound(org, sound);
            S(side, SD_BOTTEX, other);
            if (useAgain) P_StartButton(line, BW_BOTTOM, sw, BUTTONTIME);
            return;
        }
    }
}

// §10 at the end of each tic: places in order; at 0 restore, swtchn from the place itself, free it.
void P_UpdateButtons(void) {
    for (int i = 0; i < MAXBUTTONS; i++) {
        int32_t b = BUTTONS_BASE + i * BUTTON_SIZE;
        if (!G(b, BT_TIMER)) continue;
        S(b, BT_TIMER, G(b, BT_TIMER) - 1);
        if (G(b, BT_TIMER)) continue;
        int32_t side = G(G(b, BT_LINE), LN_SIDE0);
        switch (G(b, BT_WHERE)) {
        case BW_TOP:    S(side, SD_TOPTEX, G(b, BT_TEXTURE)); break;
        case BW_MIDDLE: S(side, SD_MIDTEX, G(b, BT_TEXTURE)); break;
        case BW_BOTTOM: S(side, SD_BOTTEX, G(b, BT_TEXTURE)); break;
        }
        S_StartSound(b, SFX_SWTCHN);             // origin = switch timer i (see sectors.h)
        for (int k = 0; k < BUTTON_SIZE; k++) WR(b + k, 0);
    }
}
