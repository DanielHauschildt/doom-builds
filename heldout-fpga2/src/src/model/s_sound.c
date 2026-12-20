// s_sound.c -- sound LOGIC of chapter 11 §1-§5 (no audio output). GPLv2.
// The channel table below is what the circuit's mixer reads. Starting a sound makes one display
// draw (11 §3 step 4, 13 #13): the face of the status bar depends on it, so every decision that
// leads to the draw (audible or not, 13 #28) is exact.
//
// REGISTERS:
//   chan_origin[8], chan_sfx[8], chan_vol[8], chan_sep[8], chan_pitch[8], chan_endtic[8]  (channel table)
//   snd_SfxVolume (64), mus_playing, mus_looping, mus_paused
#include "game.h"

int32_t chan_origin[NUMCHANNELS], chan_sfx[NUMCHANNELS], chan_vol[NUMCHANNELS], chan_sep[NUMCHANNELS],
        chan_pitch[NUMCHANNELS], chan_endtic[NUMCHANNELS];
int snd_SfxVolume = 64;         // 11 §1: setting 8 x 8
int mus_playing, mus_looping, mus_paused;

#define SF_PRIORITY 2
#define SF_LINK     3
#define SF_PITCH    4
#define SF_VOLUME   5
#define S_CLIPPING_DIST (1200 * FRACUNIT)
#define S_CLOSE_DIST    (200 * FRACUNIT)
#define S_ATTENUATOR    1000
#define NORM_SEP 128
#define NORM_PITCH 128

static int32_t listener_mo(void) { return G(PLAYERP(consoleplayer), P_MO); }

static int is_mobj(int32_t o) { return o >= POOL_BASE && o < POOL_BASE + (POOL_SLOTS << SLOT_SHIFT); }
static int is_sector(int32_t o) { return o >= SECTORS_BASE && o < LINES_BASE; }

// 11 §1 "where a sound comes from"
static void origin_xy(int32_t o, fixed_t *x, fixed_t *y) {
    if (is_mobj(o)) { *x = G(o, MO_X); *y = G(o, MO_Y); }
    else if (is_sector(o)) { *x = G(o, SEC_SOUNDX); *y = G(o, SEC_SOUNDY); }
    else if (P_IsButtonOrigin(o)) {
        // 08 §10 positions of the sounds (13 #29): y 0, x = raw remaining time of the NEXT place,
        // 0 for the last place (helper of sectors.h)
        *x = P_ButtonSoundX(o); *y = 0;
    } else I_Error("S: bad sound origin %d", o);
}

// 11 §2.2 / §2.3: returns audible; sets *vol and *sep
static int S_AdjustSoundParams(int32_t listener, int32_t source, int *vol, int *sep) {
    fixed_t sx, sy; origin_xy(source, &sx, &sy);
    fixed_t lx = G(listener, MO_X), ly = G(listener, MO_Y);
    fixed_t dist = P_AproxDistance((int32_t)((uint32_t)lx - (uint32_t)sx), (int32_t)((uint32_t)ly - (uint32_t)sy));
    if (gamemap != 8 && dist > S_CLIPPING_DIST) return 0;                     // §2.2 row 1
    angle_t ang = R_PointToAngle2(lx, ly, sx, sy), la = F(listener, MO_ANGLE);
    if (ang > la) ang = ang - la; else ang = ang + (0xffffffffu - la);          // §2.3 step 1 (mistake kept)
    *sep = 128 - (FixedMul(96 * FRACUNIT, finesine(ang >> ANGLETOFINESHIFT)) >> FRACBITS);   // §2.3 step 2
    if (dist < S_CLOSE_DIST) *vol = snd_SfxVolume;                              // §2.2
    else if (gamemap == 8) {
        if (dist > S_CLIPPING_DIST) dist = S_CLIPPING_DIST;
        *vol = 15 + ((snd_SfxVolume - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR;
    } else *vol = (snd_SfxVolume * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR;
    return *vol > 0;
}

void S_StopChannel(int c) { chan_sfx[c] = 0; chan_origin[c] = 0; }

// 11 §3 step 5: of the sounds playing from the same source, the one on the lowest channel stops
void S_StopSound(int32_t origin) {
    for (int c = 0; c < NUMCHANNELS; c++)
        if (chan_sfx[c] && chan_origin[c] == origin) { S_StopChannel(c); break; }
}

// length of a sound in tics, for freeing its channel (11 §4). Output only.
// TODO(flow): exact end time belongs to the mixer; invalid lumps (11 §6.1) end at the next update.
static int sound_tics(int sfx) {
    int s = sfxinfo[sfx][SF_LINK] ? sfxinfo[sfx][SF_LINK] : sfx;
    uint32_t n0 = 0x00005344, n1 = 0;    // "DS" + name
    uint32_t a = (uint32_t)sfxinfo[s][0], b = (uint32_t)sfxinfo[s][1];
    char nm[11] = {'D', 'S'}; for (int i = 0; i < 8; i++) nm[2 + i] = (char)((i < 4 ? a >> (8 * i) : b >> (8 * (i - 4))) & 0xff);
    nm[10] = 0; name8(nm, &n0, &n1);
    int l = W_CheckNumForName(n0, n1); if (l < 0) return 0;
    uint32_t p = W_LumpPos(l); int32_t len = W_LumpLen(l);
    if (len < 8 || RU16(p) != 3) return 0;
    int32_t rate = RU16(p + 2), c = R32(p + 4);
    if (c > len - 8 || c <= 48 || rate <= 0) return 0;
    return (int)(((int64_t)(c - 32) * 35 + rate - 1) / rate);
}

// 11 §3
void S_StartSound(int32_t origin, int sfx) {
    if (sfx < 1 || sfx >= NUMSFX) I_Error("Bad sfx #: %d", sfx);
    int volume = snd_SfxVolume, sep, pitch, priority = sfxinfo[sfx][SF_PRIORITY];
    if (sfxinfo[sfx][SF_LINK]) {                       // step 1: plays another one instead
        pitch = sfxinfo[sfx][SF_PITCH];
        volume += sfxinfo[sfx][SF_VOLUME];
        if (volume < 1) return;
        if (volume > snd_SfxVolume) volume = snd_SfxVolume;
    } else pitch = NORM_PITCH;
    int32_t lis = listener_mo();
    if (origin && origin != lis && lis) {              // step 2 (no listener body: heard like nowhere)
        int rc = S_AdjustSoundParams(lis, origin, &volume, &sep);
        fixed_t sx, sy; origin_xy(origin, &sx, &sy);
        if (sx == G(lis, MO_X) && sy == G(lis, MO_Y)) sep = NORM_SEP;
        if (!rc) return;                               // step 3: not audible, nothing happens
    } else sep = NORM_SEP;                             // §2.1
    // step 4: one display draw for the pitch (13 #13: pitch never varied, the draw stays)
    if (sfx >= SFX_SAWUP && sfx <= SFX_SAWHIT) { int r = M_Random(); (void)r; }
    else if (sfx != SFX_ITEMUP && sfx != SFX_TINK) { int r = M_Random(); (void)r; }
    // step 5
    S_StopSound(origin);
    // step 6: lowest free channel, else lowest with priority number >= the new one
    int c;
    for (c = 0; c < NUMCHANNELS; c++) if (!chan_sfx[c]) break;
    if (c == NUMCHANNELS) {
        for (c = 0; c < NUMCHANNELS; c++) if (sfxinfo[chan_sfx[c]][SF_PRIORITY] >= priority) break;
        if (c == NUMCHANNELS) return;
        S_StopChannel(c);
    }
    // step 7
    chan_sfx[c] = sfx; chan_origin[c] = origin; chan_vol[c] = volume; chan_sep[c] = sep; chan_pitch[c] = pitch;
    chan_endtic[c] = gametic + sound_tics(sfx);
    if (trace_level > 1) fprintf(stderr, "snd %d sfx %d org %d ch %d vol %d sep %d\n", gametic, sfx, origin, c, volume, sep);
}

// 11 §4: once per displayed picture, no draws
void S_UpdateSounds(int32_t listener) {
    for (int c = 0; c < NUMCHANNELS; c++) {
        if (!chan_sfx[c]) continue;
        if (gametic >= chan_endtic[c]) { S_StopChannel(c); continue; }
        int32_t o = chan_origin[c];
        if (!o || o == listener || !listener) continue;
        int vol, sep;
        if (!S_AdjustSoundParams(listener, o, &vol, &sep)) S_StopChannel(c);
        else { chan_vol[c] = vol; chan_sep[c] = sep; }
    }
}

// 11 §5.1
void S_StartMusic(int music, int looping) {
    if (music < 1 || music >= NUMMUSIC) I_Error("Bad music number %d", music);
    if (mus_playing == music) return;
    uint32_t n0, n1; char nm[11] = {'D', '_'};
    for (int i = 0; i < 8; i++) nm[2 + i] = (char)(musicnames[music][i >> 2] >> (8 * (i & 3)));
    nm[10] = 0; name8(nm, &n0, &n1);
    if (W_CheckNumForName(n0, n1) < 0) I_Error("music lump %s missing", nm);
    mus_playing = music; mus_looping = looping; mus_paused = 0;
}
void S_PauseSound(void) { if (mus_playing && !mus_paused) mus_paused = 1; }
void S_ResumeSound(void) { if (mus_playing && mus_paused) mus_paused = 0; }

// 03 §3 step 3 / 11 §4 / §5.2: all sounds stop, the level's music
static const uint8_t spmus[9] = { MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9 };
void S_Start(void) {
    for (int c = 0; c < NUMCHANNELS; c++) if (chan_sfx[c]) S_StopChannel(c);
    mus_paused = 0;
    int m;
    if (is_doom2) m = MUS_RUNNIN + gamemap - 1;                        // MAP36 on: fatal in S_StartMusic
    else if (gameepisode < 4) m = MUS_E1M1 + (gameepisode - 1) * 9 + gamemap - 1;
    else m = spmus[(gamemap - 1) % 9];    // TODO(flow): episode >= 5 (Ultimate) undefined here
    S_StartMusic(m, 1);
}
