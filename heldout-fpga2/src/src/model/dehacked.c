// dehacked.c -- the patch inside the game file, chapter 15 (Frame, [STRINGS], Cheat blocks). GPLv2.
// Applied at boot (16 §16.2.4) only if the game file has a lump FREEDOOM.
//
// REGISTERS / RAMs:
//   deh_textram[DEH_TEXT_BYTES] (replaced texts), deh_redirect[NUMTEXTS] (per text: offset+1 into deh_textram, 0 = English),
//   deh_bgflat[11][2] (finale background names), cheatseq[17][16] (cheat key sequences)
//   txt_rom[] below is a ROM (patch names of texts.json); states[]/weaponinfo[] are patched in place.
#include "game.h"
#include <ctype.h>

#define NUMTEXTS 298
#define DEH_TEXT_BYTES 32768
// generated from ~/spec/data/texts.json: {TXT byte offset, patch name} in file order (ROM)
static const struct { int32_t txt; const char *patch; } txt_rom[NUMTEXTS] = {
    {0, "GOTARMOR"},  // pickup green armor
    {21, "GOTMEGA"},  // pickup blue armor
    {46, "GOTHTHBONUS"},  // pickup health bonus
    {72, "GOTARMBONUS"},  // pickup armor bonus
    {98, "GOTSTIM"},  // pickup stimpack
    {120, "GOTMEDINEED"},  // pickup medikit when badly hurt
    {162, "GOTMEDIKIT"},  // pickup medikit
    {183, "GOTSUPER"},  // pickup soulsphere
    {196, "GOTMSPHERE"},  // pickup megasphere
    {208, "GOTBLUECARD"},  // pickup blue keycard
    {234, "GOTYELWCARD"},  // pickup yellow keycard
    {262, "GOTREDCARD"},  // pickup red keycard
    {287, "GOTBLUESKUL"},  // pickup blue skull key
    {315, "GOTYELWSKUL"},  // pickup yellow skull key
    {345, "GOTREDSKULL"},  // pickup red skull key
    {372, "GOTINVUL"},  // pickup invulnerability
    {389, "GOTBERSERK"},  // pickup berserk pack
    {398, "GOTINVIS"},  // pickup partial invisibility
    {419, "GOTSUIT"},  // pickup radiation suit
    {444, "GOTMAP"},  // pickup computer map
    {462, "GOTVISOR"},  // pickup light visor
    {488, "GOTCLIP"},  // pickup clip
    {506, "GOTCLIPBOX"},  // pickup box of bullets
    {534, "GOTROCKET"},  // pickup rocket
    {554, "GOTROCKBOX"},  // pickup box of rockets
    {582, "GOTCELL"},  // pickup energy cell
    {608, "GOTCELLBOX"},  // pickup cell pack
    {639, "GOTSHELLS"},  // pickup shells
    {667, "GOTSHELLBOX"},  // pickup box of shells
    {702, "GOTBACKPACK"},  // pickup backpack
    {737, "GOTBFG9000"},  // pickup BFG
    {768, "GOTCHAINGUN"},  // pickup chaingun
    {790, "GOTCHAINSAW"},  // pickup chainsaw
    {819, "GOTLAUNCHER"},  // pickup rocket launcher
    {848, "GOTPLASMA"},  // pickup plasma rifle
    {872, "GOTSHOTGUN"},  // pickup shotgun
    {893, "GOTSHOTGUN2"},  // pickup super shotgun
    {920, "PD_BLUEO"},  // need blue key for switch
    {964, "PD_BLUEK"},  // need blue key for door
    {1002, "PD_REDO"},  // need red key for switch
    {1045, "PD_REDK"},  // need red key for door
    {1082, "PD_YELLOWO"},  // need yellow key for switch
    {1128, "PD_YELLOWK"},  // need yellow key for door
    {1168, "GGSAVED"},  // game saved
    {1180, "MSGOFF"},  // messages off
    {1193, "MSGON"},  // messages on
    {1205, "DETAILHI"},  // high detail
    {1217, "DETAILLO"},  // low detail
    {1228, "AMSTR_FOLLOWON"},  // follow mode on
    {1243, "AMSTR_FOLLOWOFF"},  // follow mode off
    {1259, "AMSTR_GRIDON"},  // grid on
    {1267, "AMSTR_GRIDOFF"},  // grid off
    {1276, "AMSTR_MARKEDSPOT"},  // marked spot
    {1288, "AMSTR_MARKSCLEARED"},  // marks cleared
    {1306, "STSTR_MUS"},  // cheat music
    {1319, "STSTR_NOMUS"},  // cheat no such music
    {1340, "STSTR_DQDON"},  // cheat god mode on
    {1363, "STSTR_DQDOFF"},  // cheat god mode off
    {1387, "STSTR_KFAADDED"},  // cheat weapons and keys
    {1409, "STSTR_FAADDED"},  // cheat weapons
    {1430, "STSTR_NCON"},  // cheat no clipping on
    {1450, "STSTR_NCOFF"},  // cheat no clipping off
    {1471, "STSTR_BEHOLD"},  // cheat power-up list
    {1517, "STSTR_BEHOLDX"},  // cheat power-up toggled
    {1534, "STSTR_CHOPPERS"},  // cheat chainsaw
    {1556, "STSTR_CLEV"},  // cheat changing level
    {1574, "GAMMALVL0"},  // gamma 0
    {1595, "GAMMALVL1"},  // gamma 1
    {1620, "GAMMALVL2"},  // gamma 2
    {1645, "GAMMALVL3"},  // gamma 3
    {1670, "GAMMALVL4"},  // gamma 4
    {1695,  0},  // cheat position
    {1720,  0},  // screenshot
    {1732,  0},  // turbo
    {1745,  0},  // save name in network game
    {1754, "LOADNET"},  // note load in network game
    {1807, "QLOADNET"},  // note quickload in network game
    {1859, "QSAVESPOT"},  // note no quicksave slot
    {1914, "SAVEDEAD"},  // note save without game
    {1966, "QSPROMPT"},  // ask quicksave
    {2019, "QLPROMPT"},  // ask quickload
    {2081, "NEWGAME"},  // note new game in network game
    {2147, "NIGHTMARE"},  // ask nightmare
    {2219, "SWSTRING"},  // note shareware
    {2311, "NETEND"},  // note end network game
    {2350, "ENDGAME"},  // ask end game
    {2404,  0},  // empty slot
    {2415,  0},  // quit ending
    {2441, "QUITMSG"},  // quit Doom I 0
    {2488,  0},  // quit Doom I 1
    {2538,  0},  // quit Doom I 2
    {2589,  0},  // quit Doom I 3
    {2640,  0},  // quit Doom I 4
    {2697,  0},  // quit Doom I 5
    {2752,  0},  // quit Doom I 6
    {2808,  0},  // quit Doom I 7
    {2843, "QUITMSG"},  // quit Doom II 0
    {2890,  0},  // quit Doom II 1
    {2940,  0},  // quit Doom II 2
    {3013,  0},  // quit Doom II 3
    {3065,  0},  // quit Doom II 4
    {3119,  0},  // quit Doom II 5
    {3177,  0},  // quit Doom II 6
    {3237,  0},  // quit Doom II 7
    {3296, "HUSTR_MSGU"},  // chat unsent
    {3313, "HUSTR_PLRGREEN"},  // chat player 0
    {3321, "HUSTR_PLRINDIGO"},  // chat player 1
    {3330, "HUSTR_PLRBROWN"},  // chat player 2
    {3338, "HUSTR_PLRRED"},  // chat player 3
    {3344, "HUSTR_TALKTOSELF1"},  // chat to yourself 1
    {3367, "HUSTR_TALKTOSELF2"},  // chat to yourself 2
    {3380, "HUSTR_TALKTOSELF3"},  // chat to yourself 3
    {3399, "HUSTR_TALKTOSELF4"},  // chat to yourself 4
    {3417, "HUSTR_TALKTOSELF5"},  // chat to yourself 5
    {3435,  0},  // chat macro 0
    {3438,  0},  // chat macro 1
    {3462,  0},  // chat macro 2
    {3470,  0},  // chat macro 3
    {3496,  0},  // chat macro 4
    {3502,  0},  // chat macro 5
    {3512,  0},  // chat macro 6
    {3534,  0},  // chat macro 7
    {3545,  0},  // chat macro 8
    {3567,  0},  // chat macro 9
    {3571, "HUSTR_E1M1"},  // title E1M1
    {3584, "HUSTR_E1M2"},  // title E1M2
    {3604, "HUSTR_E1M3"},  // title E1M3
    {3625, "HUSTR_E1M4"},  // title E1M4
    {3647, "HUSTR_E1M5"},  // title E1M5
    {3664, "HUSTR_E1M6"},  // title E1M6
    {3689, "HUSTR_E1M7"},  // title E1M7
    {3712, "HUSTR_E1M8"},  // title E1M8
    {3733, "HUSTR_E1M9"},  // title E1M9
    {3753, "HUSTR_E2M1"},  // title E2M1
    {3774, "HUSTR_E2M2"},  // title E2M2
    {3797, "HUSTR_E2M3"},  // title E2M3
    {3812, "HUSTR_E2M4"},  // title E2M4
    {3829, "HUSTR_E2M5"},  // title E2M5
    {3850, "HUSTR_E2M6"},  // title E2M6
    {3876, "HUSTR_E2M7"},  // title E2M7
    {3896, "HUSTR_E2M8"},  // title E2M8
    {3917, "HUSTR_E2M9"},  // title E2M9
    {3943, "HUSTR_E3M1"},  // title E3M1
    {3959, "HUSTR_E3M2"},  // title E3M2
    {3983, "HUSTR_E3M3"},  // title E3M3
    {4001, "HUSTR_E3M4"},  // title E3M4
    {4021, "HUSTR_E3M5"},  // title E3M5
    {4044, "HUSTR_E3M6"},  // title E3M6
    {4061, "HUSTR_E3M7"},  // title E3M7
    {4073, "HUSTR_E3M8"},  // title E3M8
    {4083, "HUSTR_E3M9"},  // title E3M9
    {4097, "HUSTR_E4M1"},  // title E4M1
    {4116, "HUSTR_E4M2"},  // title E4M2
    {4137, "HUSTR_E4M3"},  // title E4M3
    {4160, "HUSTR_E4M4"},  // title E4M4
    {4178, "HUSTR_E4M5"},  // title E4M5
    {4201, "HUSTR_E4M6"},  // title E4M6
    {4229, "HUSTR_E4M7"},  // title E4M7
    {4253, "HUSTR_E4M8"},  // title E4M8
    {4274, "HUSTR_E4M9"},  // title E4M9
    {4285,  0},  // title episode 5
    {4294, "HUSTR_1"},  // title MAP01
    {4312, "HUSTR_2"},  // title MAP02
    {4332, "HUSTR_3"},  // title MAP03
    {4353, "HUSTR_4"},  // title MAP04
    {4372, "HUSTR_5"},  // title MAP05
    {4399, "HUSTR_6"},  // title MAP06
    {4420, "HUSTR_7"},  // title MAP07
    {4441, "HUSTR_8"},  // title MAP08
    {4467, "HUSTR_9"},  // title MAP09
    {4484, "HUSTR_10"},  // title MAP10
    {4509, "HUSTR_11"},  // title MAP11
    {4539, "HUSTR_12"},  // title MAP12
    {4561, "HUSTR_13"},  // title MAP13
    {4580, "HUSTR_14"},  // title MAP14
    {4606, "HUSTR_15"},  // title MAP15
    {4632, "HUSTR_16"},  // title MAP16
    {4650, "HUSTR_17"},  // title MAP17
    {4670, "HUSTR_18"},  // title MAP18
    {4694, "HUSTR_19"},  // title MAP19
    {4716, "HUSTR_20"},  // title MAP20
    {4734, "HUSTR_21"},  // title MAP21
    {4752, "HUSTR_22"},  // title MAP22
    {4776, "HUSTR_23"},  // title MAP23
    {4801, "HUSTR_24"},  // title MAP24
    {4821, "HUSTR_25"},  // title MAP25
    {4842, "HUSTR_26"},  // title MAP26
    {4872, "HUSTR_27"},  // title MAP27
    {4896, "HUSTR_28"},  // title MAP28
    {4923, "HUSTR_29"},  // title MAP29
    {4948, "HUSTR_30"},  // title MAP30
    {4970, "HUSTR_31"},  // title MAP31
    {4992, "HUSTR_32"},  // title MAP32
    {5009, "PHUSTR_1"},  // title Plutonia MAP01
    {5024, "PHUSTR_2"},  // title Plutonia MAP02
    {5047, "PHUSTR_3"},  // title Plutonia MAP03
    {5062, "PHUSTR_4"},  // title Plutonia MAP04
    {5077, "PHUSTR_5"},  // title Plutonia MAP05
    {5097, "PHUSTR_6"},  // title Plutonia MAP06
    {5119, "PHUSTR_7"},  // title Plutonia MAP07
    {5139, "PHUSTR_8"},  // title Plutonia MAP08
    {5154, "PHUSTR_9"},  // title Plutonia MAP09
    {5173, "PHUSTR_10"},  // title Plutonia MAP10
    {5193, "PHUSTR_11"},  // title Plutonia MAP11
    {5210, "PHUSTR_12"},  // title Plutonia MAP12
    {5226, "PHUSTR_13"},  // title Plutonia MAP13
    {5246, "PHUSTR_14"},  // title Plutonia MAP14
    {5264, "PHUSTR_15"},  // title Plutonia MAP15
    {5287, "PHUSTR_16"},  // title Plutonia MAP16
    {5306, "PHUSTR_17"},  // title Plutonia MAP17
    {5325, "PHUSTR_18"},  // title Plutonia MAP18
    {5347, "PHUSTR_19"},  // title Plutonia MAP19
    {5361, "PHUSTR_20"},  // title Plutonia MAP20
    {5388, "PHUSTR_21"},  // title Plutonia MAP21
    {5405, "PHUSTR_22"},  // title Plutonia MAP22
    {5434, "PHUSTR_23"},  // title Plutonia MAP23
    {5454, "PHUSTR_24"},  // title Plutonia MAP24
    {5483, "PHUSTR_25"},  // title Plutonia MAP25
    {5516, "PHUSTR_26"},  // title Plutonia MAP26
    {5533, "PHUSTR_27"},  // title Plutonia MAP27
    {5555, "PHUSTR_28"},  // title Plutonia MAP28
    {5576, "PHUSTR_29"},  // title Plutonia MAP29
    {5604, "PHUSTR_30"},  // title Plutonia MAP30
    {5634, "PHUSTR_31"},  // title Plutonia MAP31
    {5653, "PHUSTR_32"},  // title Plutonia MAP32
    {5671, "THUSTR_1"},  // title TNT MAP01
    {5695, "THUSTR_2"},  // title TNT MAP02
    {5714, "THUSTR_3"},  // title TNT MAP03
    {5737, "THUSTR_4"},  // title TNT MAP04
    {5755, "THUSTR_5"},  // title TNT MAP05
    {5771, "THUSTR_6"},  // title TNT MAP06
    {5792, "THUSTR_7"},  // title TNT MAP07
    {5808, "THUSTR_8"},  // title TNT MAP08
    {5823, "THUSTR_9"},  // title TNT MAP09
    {5843, "THUSTR_10"},  // title TNT MAP10
    {5864, "THUSTR_11"},  // title TNT MAP11
    {5891, "THUSTR_12"},  // title TNT MAP12
    {5908, "THUSTR_13"},  // title TNT MAP13
    {5936, "THUSTR_14"},  // title TNT MAP14
    {5958, "THUSTR_15"},  // title TNT MAP15
    {5978, "THUSTR_16"},  // title TNT MAP16
    {6004, "THUSTR_17"},  // title TNT MAP17
    {6030, "THUSTR_18"},  // title TNT MAP18
    {6045, "THUSTR_19"},  // title TNT MAP19
    {6075, "THUSTR_20"},  // title TNT MAP20
    {6104, "THUSTR_21"},  // title TNT MAP21
    {6136, "THUSTR_22"},  // title TNT MAP22
    {6154, "THUSTR_23"},  // title TNT MAP23
    {6185, "THUSTR_24"},  // title TNT MAP24
    {6202, "THUSTR_25"},  // title TNT MAP25
    {6224, "THUSTR_26"},  // title TNT MAP26
    {6244, "THUSTR_27"},  // title TNT MAP27
    {6265, "THUSTR_28"},  // title TNT MAP28
    {6280, "THUSTR_29"},  // title TNT MAP29
    {6301, "THUSTR_30"},  // title TNT MAP30
    {6321, "THUSTR_31"},  // title TNT MAP31
    {6339, "THUSTR_32"},  // title TNT MAP32
    {6359, "E1TEXT"},  // finale E1
    {6800, "E2TEXT"},  // finale E2
    {7267, "E3TEXT"},  // finale E3
    {7760, "E4TEXT"},  // finale E4
    {8264, "C1TEXT"},  // finale MAP06
    {8670, "C2TEXT"},  // finale MAP11
    {9288, "C3TEXT"},  // finale MAP20
    {9601, "C4TEXT"},  // finale MAP30
    {10096, "C5TEXT"},  // finale MAP15
    {10261, "C6TEXT"},  // finale MAP31
    {10354, "P1TEXT"},  // finale Plutonia MAP06
    {10788, "P2TEXT"},  // finale Plutonia MAP11
    {10982, "P3TEXT"},  // finale Plutonia MAP20
    {11311, "P4TEXT"},  // finale Plutonia MAP30
    {11772, "P5TEXT"},  // finale Plutonia MAP15
    {11932, "P6TEXT"},  // finale Plutonia MAP31
    {12039, "T1TEXT"},  // finale TNT MAP06
    {12429, "T2TEXT"},  // finale TNT MAP11
    {12740, "T3TEXT"},  // finale TNT MAP20
    {13050, "T4TEXT"},  // finale TNT MAP30
    {13436, "T5TEXT"},  // finale TNT MAP15
    {13610, "T6TEXT"},  // finale TNT MAP31
    {13964, "CC_ZOMBIE"},  // cast zombieman
    {13974, "CC_SHOTGUN"},  // cast shotgun guy
    {13986, "CC_HEAVY"},  // cast chaingunner
    {14004, "CC_IMP"},  // cast imp
    {14008, "CC_DEMON"},  // cast demon
    {14014, "CC_LOST"},  // cast lost soul
    {14024, "CC_CACO"},  // cast cacodemon
    {14034, "CC_HELL"},  // cast hell knight
    {14046, "CC_BARON"},  // cast baron
    {14060, "CC_ARACH"},  // cast arachnotron
    {14072, "CC_PAIN"},  // cast pain elemental
    {14087, "CC_REVEN"},  // cast revenant
    {14096, "CC_MANCU"},  // cast mancubus
    {14105, "CC_ARCH"},  // cast arch-vile
    {14115, "CC_SPIDER"},  // cast spider mastermind
    {14137, "CC_CYBER"},  // cast cyberdemon
    {14152, "CC_HERO"},  // cast player
    {14161, "D_DEVSTR"},  // startup developer mode
    {14183, "D_CDROM"},  // startup CD-ROM
};
// NUMTEXTS = 298, total 14229 bytes

static uint8_t deh_textram[DEH_TEXT_BYTES];
static int32_t deh_textptr;
static int32_t deh_redirect[NUMTEXTS];
uint32_t deh_bgflat[11][2];
uint8_t cheatseq[17][16];

// 15 §5 original codes, in the order of CHEAT_*
static const char *const cheat_names[17] = {
    "Change music", "Chainsaw", "God mode", "Ammo & Keys", "Ammo", "No Clipping 1", "No Clipping 2",
    "Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles",
    "BEHOLD menu", "Level Warp", "Player Position", "Map cheat" };
static const char *const cheat_orig[17] = {
    "idmus", "idchoppers", "iddqd", "idkfa", "idfa", "idspispopd", "idclip",
    "idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl",
    "idbehold", "idclev", "idmypos", "iddt" };
static const char *const bgflat_names[11] = {
    "BGFLATE1", "BGFLATE2", "BGFLATE3", "BGFLATE4", "BGFLAT06", "BGFLAT11", "BGFLAT20", "BGFLAT30",
    "BGFLAT15", "BGFLAT31", "BGCASTCALL" };

static int txt_index(int txt) {          // binary search in the ROM (sorted by offset)
    int lo = 0, hi = NUMTEXTS - 1;
    while (lo < hi) { int m = (lo + hi + 1) >> 1; if (txt_rom[m].txt <= txt) lo = m; else hi = m - 1; }
    if (txt_rom[lo].txt != txt) I_Error("D_Text: %d is not a text", txt);
    return lo;
}
const uint8_t *D_Text(int txt) {
    int i = txt_index(txt);
    return deh_redirect[i] ? &deh_textram[deh_redirect[i] - 1] : &textrom[txt];
}
int D_TextLen(int txt) { return (int)strlen((const char *)D_Text(txt)); }

// ---------------- line reader (15 §2, §4 backslashes) ----------------
static uint32_t lp, lend;                // byte addresses in the lump
static int extended;                     // *allow-extended-strings* seen
static char line[4096];

static int read_line(void) {             // returns 0 at the end of the lump
    int n = 0;
    if (lp >= lend) return 0;
    while (lp < lend) {
        int c = RB(lp++);
        if (c == 0) continue;                                        // bytes of value 0 are ignored
        if (c == '\r' && lp < lend && RB(lp) == '\n') continue;      // CR just before LF
        if (c == '\n') break;
        if (extended && c == '\\') {
            int d = -1;
            while (lp < lend && (d = RB(lp)) == 0) lp++;             // (zero bytes ignored)
            if (lp >= lend) break;
            if (d == '\r' && lp + 1 < lend && RB(lp + 1) == '\n') { lp++; d = '\n'; }
            lp++;
            if (d == 'n') c = '\n';
            else if (d == '\n') {                                    // join the next line, drop its leading white space
                while (lp < lend && (RB(lp) == ' ' || RB(lp) == '\t')) lp++;
                continue;
            } else c = d;                                            // the backslash itself is dropped
        }
        if (n < (int)sizeof line - 1) line[n++] = (char)c;
    }
    line[n] = 0;
    return 1;
}

static char *trim(char *s) {
    while (*s && isspace((unsigned char)*s)) s++;
    char *e = s + strlen(s);
    while (e > s && isspace((unsigned char)e[-1])) *--e = 0;
    return s;
}
// 15 §3: optional sign and digits; stops at the first other character; without digits 0
static int parse_int(const char *s, int *ok) {
    int neg = 0, v = 0, d = 0;
    if (*s == '+' || *s == '-') neg = *s++ == '-';
    while (*s >= '0' && *s <= '9') { v = (int)((uint32_t)v * 10 + (*s++ - '0')); d = 1; }
    if (ok) *ok = d;
    return neg ? -v : v;
}
static int ieq(const char *a, const char *b) {
    for (; *a && *b; a++, b++) if (tolower((unsigned char)*a) != tolower((unsigned char)*b)) return 0;
    return *a == *b;
}

enum { B_NONE, B_FRAME, B_STRINGS, B_CHEAT, B_SKIP };

// 15 §3, returns 0 on the error of state 966
static int frame_line(int st, const char *name, const char *val) {
    int v = parse_int(val, 0);
    if (st == NUMSTATES - 1) {           // 15 §3 state 966: changes the fist of weapons.json (mistake kept)
        if (ieq(name, "Duration")) weaponinfo[0][WI_AMMO] = v;
        else if (ieq(name, "Codep frame")) weaponinfo[0][WI_UP] = v;
        else if (ieq(name, "Next frame")) weaponinfo[0][WI_DOWN] = v;
        else if (ieq(name, "Unknown 1")) weaponinfo[0][WI_READY] = v;
        else if (ieq(name, "Unknown 2")) weaponinfo[0][WI_ATK] = v;
        else return 0;
        return 1;
    }
    if (st < 0) return 1;                // block without effect
    if (ieq(name, "Sprite number")) states[st][ST_SPRITE] = v;
    else if (ieq(name, "Sprite subnumber")) states[st][ST_FRAME] = v;
    else if (ieq(name, "Duration")) states[st][ST_TICS] = v;
    else if (ieq(name, "Next frame")) states[st][ST_NEXT] = v;
    else if (ieq(name, "Unknown 1")) states[st][ST_MISC1] = v;
    else if (ieq(name, "Unknown 2")) states[st][ST_MISC2] = v;
    return 1;                            // other names ignored; actions can't be changed
}

static int count_markers(const char *s, int *other) {   // number of %s, and whether another % marker exists
    int n = 0; *other = 0;
    for (; *s; s++) if (*s == '%' && s[1]) { if (s[1] == 's') n++; else *other = 1; s++; }
    return n;
}

static void store_text(int i, const char *val) {
    int len = (int)strlen(val);
    if (deh_textptr + len + 1 > DEH_TEXT_BYTES) I_Error("dehacked: text RAM full");
    memcpy(&deh_textram[deh_textptr], val, len + 1);
    deh_redirect[i] = deh_textptr + 1; deh_textptr += len + 1;
}

// 15 §4
static void strings_line(const char *name, const char *val) {
    for (int b = 0; b < 11; b++)
        if (!strcmp(name, bgflat_names[b])) { name8(val, &deh_bgflat[b][0], &deh_bgflat[b][1]); return; }
    for (int i = 0; i < NUMTEXTS; i++) {
        if (!txt_rom[i].patch || strcmp(txt_rom[i].patch, name)) continue;
        int t = txt_rom[i].txt;
        if (t == TXT_STARTUP_CD_ROM || t == TXT_EMPTY_SLOT) continue;           // no effect
        if (t >= TXT_CHAT_MACRO_0 && t <= TXT_CHAT_MACRO_9) continue;            // no effect
        if (t == TXT_ASK_QUICKSAVE || t == TXT_ASK_QUICKLOAD) {                   // place markers
            int other, n = count_markers(val, &other);
            if (n > 1 || other) continue;    // English text stays
            // TODO(flow): without %s the value is shown without the name (menu, not modelled)
        }
        // replace this text and every other text with the same English wording
        const char *eng = (const char *)&textrom[t];
        for (int j = 0; j < NUMTEXTS; j++) {
            int u = txt_rom[j].txt;
            if (u == TXT_STARTUP_CD_ROM || u == TXT_EMPTY_SLOT || (u >= TXT_CHAT_MACRO_0 && u <= TXT_CHAT_MACRO_9)) continue;
            if (j == i || !strcmp((const char *)&textrom[u], eng)) store_text(j, val);
        }
    }
}

// 15 §5
static void cheat_line(const char *name, const char *val) {
    for (int c = 0; c < 17; c++) {
        if (!ieq(name, cheat_names[c])) continue;
        int max = (int)strlen(cheat_orig[c]), n = 0;
        while (n < max && val[n] && (uint8_t)val[n] != 255) { cheatseq[c][n] = (uint8_t)val[n]; n++; }
        cheatseq[c][n] = 0;
        // TODO(flow): cheats themselves are not modelled; a shorter idmus/idclev code never works (15 §5)
    }
}

static void deh_parse(int lump) {
    lp = W_LumpPos(lump); lend = lp + W_LumpLen(lump); extended = 0;
    if (!read_line()) return;
    // 15 §2: the first line must be exactly one of these
    if (strcmp(line, "Patch File for DeHackEd v3.0") && strcmp(line, "Patch File for DeHackEd v2.3")) {
        fprintf(stderr, "dehacked: wrong first line, patch not applied\n"); return;
    }
    int block = B_NONE, frame = -1;
    while (read_line()) {
        char *s = line; while (*s && isspace((unsigned char)*s)) s++;
        if (*s == '#') { if (strstr(s, "*allow-extended-strings*")) extended = 1; continue; }   // comment
        if (!*s) { block = B_NONE; continue; }                                                  // empty line ends a block
        if (block == B_NONE) {
            char w[64]; int n = 0;
            while (s[n] && !isspace((unsigned char)s[n]) && n < 63) { w[n] = s[n]; n++; }
            w[n] = 0;
            if (ieq(w, "Frame")) {
                block = B_FRAME; frame = -1;
                int ok; int v = parse_int(trim(s + n), &ok);
                // 15 §3: number missing or outside 0..966, or "Frame" not written exactly: no effect
                if (ok && v >= 0 && v <= NUMSTATES - 1 && !strcmp(w, "Frame")) frame = v;
            } else if (extended && ieq(w, "[STRINGS]")) block = B_STRINGS;
            else if (ieq(w, "Cheat")) block = B_CHEAT;
            else if (ieq(w, "Thing") || ieq(w, "Weapon") || ieq(w, "Ammo") || ieq(w, "Misc") || ieq(w, "Sound") ||
                     ieq(w, "Text") || ieq(w, "Pointer")) block = B_SKIP;   // TODO(flow): not used by Freedoom
            continue;                                                     // unknown words are ignored
        }
        char *eq = strchr(s, '=');
        if (!eq) continue;                                                // lines without '=' ignored
        *eq = 0;
        char *name = trim(s), *val = trim(eq + 1);
        if (block == B_FRAME) {
            if (!frame_line(frame, name, val)) {
                fprintf(stderr, "dehacked: state 966: unknown name '%s', patch reading ends\n", name); return;
            }
        } else if (block == B_STRINGS) strings_line(name, val);
        else if (block == B_CHEAT) cheat_line(name, val);
    }
}

// 15 §1 / 16 §16.2.4
void D_ApplyDehacked(void) {
    for (int c = 0; c < 17; c++) { strcpy((char *)cheatseq[c], cheat_orig[c]); }
    uint32_t n0, n1;
    name8("FREEDOOM", &n0, &n1);
    if (W_CheckNumForName(n0, n1) < 0) return;
    name8("DEHACKED", &n0, &n1);
    int l = W_CheckNumForName(n0, n1);
    if (l < 0) return;
    deh_parse(l);
}
