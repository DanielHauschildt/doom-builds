// st_stuff.c -- status bar ticker (10 §1.4 face incl. its display draw, keys, frags) and the
// message line ticker (10 §2.1-2.2). No pixels here. GPLv2.
//
// REGISTERS:
//   st_faceindex, st_facecount ("time left"), st_priority ("rank"), st_lastattackdown ("fire count", -1 none),
//   st_oldhealth, st_randomnumber, st_oldweaponsowned[9], st_keyboxes[3], st_fragscount
//   showMessages (1), message_on, message_counter, message_nottobeheard, message_dontfuckwithme,
//   hu_msg_txt, hu_msg_arg
#include "game.h"

int st_faceindex, st_facecount, st_priority, st_lastattackdown = -1, st_oldhealth = -1, st_randomnumber;
int st_oldweaponsowned[9], st_keyboxes[3], st_fragscount;
int showMessages = 1, message_on, message_counter, message_nottobeheard, message_dontfuckwithme;
int hu_msg_txt = -1, hu_msg_arg;

#define ST_FACESTRIDE 8
#define ST_TURNOFFSET 3
#define ST_OUCHOFFSET 5
#define ST_EVILGRINOFFSET 6
#define ST_RAMPAGEOFFSET 7
#define ST_GODFACE 40
#define ST_DEADFACE 41
#define ST_MUCHPAIN 20
#define ST_TURNCOUNT 35
#define ST_EVILGRINCOUNT 70
#define ST_STRAIGHTFACECOUNT 17
#define ST_RAMPAGEDELAY 70
#define HU_MSGTIMEOUT 140

// 10 §1.4 pain level, health above 100 counts as 100
static int pain_offset(int32_t pl) {
    int h = G(pl, P_HEALTH); if (h > 100) h = 100;
    return ST_FACESTRIDE * (((100 - h) * 5) / 101);
}

// 10 §1.4 / 04 §7.1 step 9: the local player's body is created
void ST_Start(void) {
    int32_t pl = PLAYERP(consoleplayer);
    st_faceindex = 0;                     // straight 0 of pain level 0
    st_oldhealth = -1;
    for (int i = 0; i < 9; i++) st_oldweaponsowned[i] = G(pl, P_WEAPONOWNED + i);
    for (int i = 0; i < 3; i++) st_keyboxes[i] = -1;
    // time left, rank and fire count stay as they were (10 §1.4)
    HU_Start();                           // 10 §2.1: messages start anew too
}

// 10 §1.4 the face, once per tic of a level
static void ST_updateFaceWidget(int32_t pl) {
    int32_t mo = G(pl, P_MO), att = G(pl, P_ATTACKER);
    // step 1: dead
    if (st_priority < 10 && !G(pl, P_HEALTH)) { st_priority = 9; st_faceindex = ST_DEADFACE; st_facecount = 1; }
    // step 2: new weapon
    if (st_priority < 9 && G(pl, P_BONUSCOUNT)) {
        int grin = 0;
        for (int i = 0; i < 9; i++)
            if (st_oldweaponsowned[i] != G(pl, P_WEAPONOWNED + i)) { grin = 1; st_oldweaponsowned[i] = G(pl, P_WEAPONOWNED + i); }
        if (grin) { st_priority = 8; st_facecount = ST_EVILGRINCOUNT; st_faceindex = pain_offset(pl) + ST_EVILGRINOFFSET; }
    }
    // step 3: attacked
    if (st_priority < 8 && G(pl, P_DAMAGECOUNT) && att && att != mo && mo) {
        st_priority = 7;
        if (G(pl, P_HEALTH) - st_oldhealth > ST_MUCHPAIN) {
            st_facecount = ST_TURNCOUNT; st_faceindex = pain_offset(pl) + ST_OUCHOFFSET;
        } else {
            angle_t bad = R_PointToAngle2(G(mo, MO_X), G(mo, MO_Y), G(att, MO_X), G(att, MO_Y));
            angle_t ma = F(mo, MO_ANGLE), diff; int i;
            if (bad > ma) { diff = bad - ma; i = diff > ANG180; }
            else { diff = ma - bad; i = diff <= ANG180; }
            st_facecount = ST_TURNCOUNT; st_faceindex = pain_offset(pl);
            if (diff < ANG45) st_faceindex += ST_RAMPAGEOFFSET;
            else if (i) st_faceindex += ST_TURNOFFSET;          // turned A (stftr)
            else st_faceindex += ST_TURNOFFSET + 1;             // turned B (stftl)
        }
    }
    // step 4: other damage
    if (st_priority < 7 && G(pl, P_DAMAGECOUNT)) {
        if (G(pl, P_HEALTH) - st_oldhealth > ST_MUCHPAIN) {
            st_priority = 7; st_facecount = ST_TURNCOUNT; st_faceindex = pain_offset(pl) + ST_OUCHOFFSET;
        } else {
            st_priority = 6; st_facecount = ST_TURNCOUNT; st_faceindex = pain_offset(pl) + ST_RAMPAGEOFFSET;
        }
    }
    // step 5: firing
    if (st_priority < 6) {
        if (G(pl, P_ATTACKDOWN)) {
            if (st_lastattackdown == -1) st_lastattackdown = ST_RAMPAGEDELAY;
            else if (!--st_lastattackdown) {
                st_priority = 5; st_faceindex = pain_offset(pl) + ST_RAMPAGEOFFSET; st_facecount = 1; st_lastattackdown = 1;
            }
        } else st_lastattackdown = -1;
    }
    // step 6: god
    if (st_priority < 5 && ((G(pl, P_CHEATS) & 2) || G(pl, P_POWERS + 0))) {
        st_priority = 4; st_faceindex = ST_GODFACE; st_facecount = 1;
    }
    // step 7: straight
    if (!st_facecount) {
        st_faceindex = pain_offset(pl) + (st_randomnumber % 3); st_facecount = ST_STRAIGHTFACECOUNT; st_priority = 0;
    }
    // step 8
    st_facecount--;
}

// 10 §1.1 keys and frags get their values once per tic
static void ST_updateWidgets(int32_t pl) {
    for (int i = 0; i < 3; i++) {
        st_keyboxes[i] = G(pl, P_CARDS + i) ? i : -1;
        if (G(pl, P_CARDS + i + 3)) st_keyboxes[i] = i + 3;     // skull key wins
    }
    ST_updateFaceWidget(pl);
    st_fragscount = 0;
    for (int i = 0; i < 4; i++) {
        if (i != consoleplayer) st_fragscount += G(pl, P_FRAGS + i);
        else st_fragscount -= G(pl, P_FRAGS + i);
    }
}

// 10 §1.4: once per tic of a level, also while paused; first one display draw, always
void ST_Ticker(void) {
    int32_t pl = PLAYERP(consoleplayer);
    st_randomnumber = M_Random();
    ST_updateWidgets(pl);
    st_oldhealth = G(pl, P_HEALTH);
}

// ---------------- messages (10 §2) ----------------
void P_SetMessage(int32_t player, int txt) { S(player, P_MESSAGE, txt + 1); }

// 10 §2.1: body of the local player created: message off, line emptied, nothing protected; countdown goes on
void HU_Start(void) {
    message_on = 0; message_dontfuckwithme = 0; message_nottobeheard = 0;
    hu_msg_txt = -1;
    // TODO(flow): chat lines (not modelled); map title is derived from gameepisode/gamemap by the renderer
}

// 10 §2.2: once per tic of a level, after the status bar and the automap, also while paused
void HU_Ticker(void) {
    int32_t pl = PLAYERP(consoleplayer);
    // step 1
    if (message_counter && !--message_counter) { message_on = 0; message_nottobeheard = 0; }
    // step 2
    if (showMessages || message_dontfuckwithme) {
        if ((G(pl, P_MESSAGE) && !message_nottobeheard) || message_dontfuckwithme) {
            hu_msg_txt = G(pl, P_MESSAGE) - 1; hu_msg_arg = G(pl, P_MSGARG);
            message_on = 1;
            S(pl, P_MESSAGE, 0);
            message_counter = HU_MSGTIMEOUT;
            message_nottobeheard = message_dontfuckwithme;
            message_dontfuckwithme = 0;
        }
    }
    // step 3: TODO(flow): chat letters in a network game (10 §2.5) not modelled
}
