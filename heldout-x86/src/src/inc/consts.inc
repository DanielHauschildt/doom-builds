; ===========================================================================
; consts.inc - shared constants (names as in the original Doom source)
; ===========================================================================

%define FRACBITS   16
%define FRACUNIT   65536
%define MAXINT     0x7fffffff
%define MININT     0x80000000

%define ANG45      0x20000000
%define ANG90      0x40000000
%define ANG180     0x80000000
%define ANG270     0xc0000000
%define ANG1       (ANG45/45)
%define ANGLETOFINESHIFT 19
%define FINEANGLES 8192
%define FINEMASK   (FINEANGLES-1)
%define SLOPERANGE 2048
%define SLOPEBITS  11
%define DBITS      (FRACBITS-SLOPEBITS)

%define SCREENWIDTH  320
%define SCREENHEIGHT 200
%define SBARHEIGHT   32

%define MAXPLAYERS 4
%define TICRATE    35
%define BACKUPTICS 12

; bounding box indices
%define BOXTOP    0
%define BOXBOTTOM 1
%define BOXLEFT   2
%define BOXRIGHT  3

; slope types
%define ST_HORIZONTAL 0
%define ST_VERTICAL   1
%define ST_POSITIVE   2
%define ST_NEGATIVE   3

%define NF_SUBSECTOR 0x8000

; line flags
%define ML_BLOCKING      1
%define ML_BLOCKMONSTERS 2
%define ML_TWOSIDED      4
%define ML_DONTPEGTOP    8
%define ML_DONTPEGBOTTOM 16
%define ML_SECRET        32
%define ML_SOUNDBLOCK    64
%define ML_DONTDRAW      128
%define ML_MAPPED        256

; mobj flags
%define MF_SPECIAL      0x1
%define MF_SOLID        0x2
%define MF_SHOOTABLE    0x4
%define MF_NOSECTOR     0x8
%define MF_NOBLOCKMAP   0x10
%define MF_AMBUSH       0x20
%define MF_JUSTHIT      0x40
%define MF_JUSTATTACKED 0x80
%define MF_SPAWNCEILING 0x100
%define MF_NOGRAVITY    0x200
%define MF_DROPOFF      0x400
%define MF_PICKUP       0x800
%define MF_NOCLIP       0x1000
%define MF_SLIDE        0x2000
%define MF_FLOAT        0x4000
%define MF_TELEPORT     0x8000
%define MF_MISSILE      0x10000
%define MF_DROPPED      0x20000
%define MF_SHADOW       0x40000
%define MF_NOBLOOD      0x80000
%define MF_CORPSE       0x100000
%define MF_INFLOAT      0x200000
%define MF_COUNTKILL    0x400000
%define MF_COUNTITEM    0x800000
%define MF_SKULLFLY     0x1000000
%define MF_NOTDMATCH    0x2000000
%define MF_TRANSLATION  0xc000000
%define MF_TRANSSHIFT   26

%define FF_FULLBRIGHT 0x8000
%define FF_FRAMEMASK  0x7fff

; memory tags
%define PU_STATIC     1
%define PU_SOUND      2
%define PU_MUSIC      3
%define PU_LEVEL      50
%define PU_LEVSPEC    51
%define PU_PURGELEVEL 100
%define PU_CACHE      101

; player states
%define PST_LIVE   0
%define PST_DEAD   1
%define PST_REBORN 2

; cheats bits
%define CF_NOCLIP      1
%define CF_GODMODE     2
%define CF_NOMOMENTUM  4

; psprites
%define ps_weapon 0
%define ps_flash  1
%define NUMPSPRITES 2

; weapons
%define wp_fist         0
%define wp_pistol       1
%define wp_shotgun      2
%define wp_chaingun     3
%define wp_missile      4
%define wp_plasma       5
%define wp_bfg          6
%define wp_chainsaw     7
%define wp_supershotgun 8
%define NUMWEAPONS      9
%define wp_nochange     10

; ammo
%define am_clip   0
%define am_shell  1
%define am_cell   2
%define am_misl   3
%define NUMAMMO   4
%define am_noammo 5

; powers
%define pw_invulnerability 0
%define pw_strength        1
%define pw_invisibility    2
%define pw_ironfeet        3
%define pw_allmap          4
%define pw_infrared        5
%define NUMPOWERS          6
%define INVULNTICS (30*TICRATE)
%define INVISTICS  (60*TICRATE)
%define INFRATICS  (120*TICRATE)
%define IRONTICS   (60*TICRATE)

; cards
%define it_bluecard    0
%define it_yellowcard  1
%define it_redcard     2
%define it_blueskull   3
%define it_yellowskull 4
%define it_redskull    5
%define NUMCARDS       6

; ticcmd buttons
%define BT_ATTACK     1
%define BT_USE        2
%define BT_SPECIAL    128
%define BT_SPECIALMASK 3
%define BT_CHANGE     4
%define BT_WEAPONMASK (8+16+32)
%define BT_WEAPONSHIFT 3
%define BTS_PAUSE     1
%define BTS_SAVEGAME  2
%define BTS_SAVEMASK  (4+8+16)
%define BTS_SAVESHIFT 2

; game states
%define GS_LEVEL        0
%define GS_INTERMISSION 1
%define GS_FINALE       2
%define GS_DEMOSCREEN   3

; game actions
%define ga_nothing     0
%define ga_loadlevel   1
%define ga_newgame     2
%define ga_loadgame    3
%define ga_savegame    4
%define ga_playdemo    5
%define ga_completed   6
%define ga_victory     7
%define ga_worlddone   8
%define ga_screenshot  9

; skills
%define sk_baby      0
%define sk_easy      1
%define sk_medium    2
%define sk_hard      3
%define sk_nightmare 4

; game modes (edition)
%define shareware    0
%define registered   1
%define commercial   2
%define retail       3
%define indetermined 4

; event types
%define ev_keydown  0
%define ev_keyup    1
%define ev_mouse    2
%define ev_joystick 3

; key codes (as in the original source)
%define KEY_RIGHTARROW 0xae
%define KEY_LEFTARROW  0xac
%define KEY_UPARROW    0xad
%define KEY_DOWNARROW  0xaf
%define KEY_ESCAPE     27
%define KEY_ENTER      13
%define KEY_TAB        9
%define KEY_F1         (0x80+0x3b)
%define KEY_F2         (0x80+0x3c)
%define KEY_F3         (0x80+0x3d)
%define KEY_F4         (0x80+0x3e)
%define KEY_F5         (0x80+0x3f)
%define KEY_F6         (0x80+0x40)
%define KEY_F7         (0x80+0x41)
%define KEY_F8         (0x80+0x42)
%define KEY_F9         (0x80+0x43)
%define KEY_F10        (0x80+0x44)
%define KEY_F11        (0x80+0x57)
%define KEY_F12        (0x80+0x58)
%define KEY_BACKSPACE  127
%define KEY_PAUSE      0xff
%define KEY_EQUALS     0x3d
%define KEY_MINUS      0x2d
%define KEY_RSHIFT     (0x80+0x36)
%define KEY_RCTRL      (0x80+0x1d)
%define KEY_RALT       (0x80+0x38)
%define KEY_LALT       KEY_RALT
%define KEY_HOME       (0x80+0x47)
%define KEY_END        (0x80+0x4f)
%define KEY_PGUP       (0x80+0x49)
%define KEY_PGDN       (0x80+0x51)
%define KEY_INS        (0x80+0x52)
%define KEY_DEL        (0x80+0x53)

; movement
%define MAXRADIUS   (32*FRACUNIT)
%define GRAVITY     FRACUNIT
%define MAXMOVE     (30*FRACUNIT)
%define USERANGE    (64*FRACUNIT)
%define MELEERANGE  (64*FRACUNIT)
%define MISSILERANGE (32*64*FRACUNIT)
%define FLOATSPEED  (4*FRACUNIT)
%define VIEWHEIGHT  (41*FRACUNIT)
%define ONFLOORZ    MININT
%define ONCEILINGZ  MAXINT
%define MAPBLOCKSHIFT (FRACBITS+7)
%define MAPBLOCKUNITS 128
%define MAPBLOCKSIZE  (MAPBLOCKUNITS*FRACUNIT)
%define MAXSPECIALCROSS 8
%define MAXSPECIALCROSS_ORIGINAL 8

; memory map (physical, flat)
%define KERNEL_BASE   0x00100000
%define WAD_BASE      0x02000000   ; IWAD loaded here by the boot loader
%define HEAP_BASE     0x04000000   ; zone memory 64 MB .. HEAP_END
%define HEAP_END      0x07F00000
