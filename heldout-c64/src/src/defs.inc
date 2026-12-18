; ---------------------------------------------------------------------------
; defs.inc -- record layouts and REU memory map
; ---------------------------------------------------------------------------

; REU map (24-bit)
REU_OVL    = $000000     ; overlay code images
REU_WORK   = $A00000     ; working copy of the current level
REU_OBJ    = $E00000     ; thinker records, 128 bytes each, id 1..16383
MAXOBJID   = 16383

; ---- thinker record (128 bytes) ---------------------------------------------
TH_KIND    = 0           ; 0 free, 1 object, 2 removed (function -1), 3.. movers
TH_NEXT    = 1
TH_PREV    = 3
K_FREE     = 0
K_MOBJ     = 1
K_REMOVED  = 2
K_DOOR     = 3
K_FLOOR    = 4
K_PLAT     = 5
K_CEIL     = 6
K_FLICKER  = 7           ; fire flicker
K_BROKEN   = 8           ; broken light
K_STROBE   = 9
K_GLOW     = 10
K_DELETED  = 11          ; removed mover (pending unlink)

MO_X       = 5
MO_Y       = 9
MO_Z       = 13
MO_MOMX    = 17
MO_MOMY    = 21
MO_MOMZ    = 25
MO_ANGLE   = 29
MO_FLOORZ  = 33
MO_CEILZ   = 37
MO_RADIUS  = 41
MO_HEIGHT  = 45
MO_FLAGS   = 49
MO_HEALTH  = 53
MO_TYPE    = 57          ; 1 byte
MO_STATE   = 58          ; 2
MO_TICS    = 60          ; 2 signed
MO_SPRITE  = 62          ; 1
MO_FRAME   = 63          ; 1
MO_MOVEDIR = 64          ; 1
MO_MOVECNT = 65          ; 4
MO_REACT   = 69          ; 4
MO_THRESH  = 73          ; 4
MO_TARGET  = 77          ; 2
MO_TRACER  = 79          ; 2
MO_PLAYER  = 81          ; 1  (0 none, 1 player 0)
MO_LASTLOOK= 82          ; 1
MO_SECTOR  = 83          ; 2
MO_SUBSEC  = 85          ; 2
MO_SNEXT   = 87          ; 2
MO_SPREV   = 89          ; 2
MO_BNEXT   = 91          ; 2
MO_BPREV   = 93          ; 2
MO_SPAWN   = 95          ; 10: x,y,angle,type,options (int16)
MO_INSECT  = 105         ; 1: linked into sector list
MO_INBLOCK = 106         ; 1: linked into a block list
MO_BLOCK   = 107         ; 2: cell number it is linked in

; ---- movers (share TH_ header) ------------------------------------------------
MV_SECTOR  = 5           ; 2
MV_TYPE    = 7           ; 1
MV_DIR     = 8           ; 1 signed
MV_SPEED   = 9           ; 4
MV_DEST    = 13          ; 4  floor: floordestheight ; door: topheight ; plat: high
MV_LOW     = 17          ; 4  plat low / ceiling bottom
MV_HIGH    = 21          ; 4  ceiling top
MV_CRUSH   = 25          ; 1
MV_TAG     = 26          ; 2
MV_WAIT    = 28          ; 4  door topwait / plat wait
MV_COUNT   = 32          ; 4  door topcountdown / plat count
MV_NEWSPEC = 36          ; 2
MV_TEX     = 38          ; 2
MV_OLDDIR  = 40          ; 1  ceiling olddirection / plat oldstatus
MV_STATUS  = 41          ; 1  plat status
MV_INSTASIS= 42          ; 1
; lights
LT_SECTOR  = 5
LT_COUNT   = 7           ; 4
LT_MAX     = 11          ; 2
LT_MIN     = 13          ; 2
LT_MAXT    = 15          ; 4
LT_MINT    = 19          ; 4
LT_DIR     = 23          ; 1

; ---- level records in the working area --------------------------------------
LN_V1X     = 0
LN_V1Y     = 4
LN_V2X     = 8
LN_V2Y     = 12
LN_DX      = 16
LN_DY      = 20
LN_TOP     = 24          ; bbox
LN_BOTTOM  = 28
LN_LEFT    = 32
LN_RIGHT   = 36
LN_FLAGS   = 40
LN_SPECIAL = 42
LN_TAG     = 44
LN_SIDE0   = 46
LN_SIDE1   = 48
LN_FRONT   = 50          ; front sector (-1 none)
LN_BACK    = 52
LN_SLOPE   = 54          ; 0 horizontal 1 vertical 2 positive 3 negative
LN_VALID   = 56          ; 2
LN_V1      = 58
LN_V2      = 60
ST_HORIZONTAL = 0
ST_VERTICAL   = 1
ST_POSITIVE   = 2
ST_NEGATIVE   = 3

SD_XOFF    = 0
SD_YOFF    = 4
SD_TOP     = 8
SD_BOTTOM  = 10
SD_MID     = 12
SD_SECTOR  = 14

VX_X       = 0
VX_Y       = 4

SG_V1      = 0
SG_V2      = 2
SG_ANGLE   = 4
SG_LINE    = 6
SG_SIDE    = 8
SG_OFFSET  = 10
SG_FRONT   = 12
SG_BACK    = 14          ; -1 none, -2 made up sector

SS_NUM     = 0
SS_FIRST   = 2
SS_SECTOR  = 4

ND_X       = 0           ; int16 whole units
ND_Y       = 2
ND_DX      = 4
ND_DY      = 6
ND_BBOX    = 8           ; [2][4] int16 top,bottom,left,right
ND_CHILD   = 24          ; [2] uint16

SC_FLOOR   = 0
SC_CEIL    = 4
SC_FLOORPIC= 8
SC_CEILPIC = 10
SC_LIGHT   = 12
SC_SPECIAL = 14
SC_TAG     = 16
SC_SOUNDTRAV = 18        ; 1
SC_SOUNDTGT= 20          ; 2
SC_BBOX    = 22          ; blockbox top,bottom,left,right int16
SC_ORGX    = 32
SC_ORGY    = 36
SC_VALID   = 40
SC_THINGS  = 42          ; 2 first object
SC_SPECDATA= 44          ; 2 attached mover
SC_LINECNT = 46
SC_LINES   = 48          ; index into line list buffer

BOXTOP = 0
BOXBOTTOM = 4
BOXLEFT = 8
BOXRIGHT = 12

; line flags
ML_BLOCKING = 1
ML_BLOCKMONSTERS = 2
ML_TWOSIDED = 4
ML_SECRET = 32
ML_SOUNDBLOCK = 64

; buttons
BT_ATTACK = 1
BT_USE = 2
BT_CHANGE = 4
BT_WEAPONMASK = 8+16+32
BT_SPECIAL = 128
BT_WAIT = 64

; angles
ANG45  = $20000000
ANG90  = $40000000
ANG180 = $80000000
ANG270 = $C0000000

; weapons
wp_fist = 0
wp_pistol = 1
wp_shotgun = 2
wp_chaingun = 3
wp_missile = 4
wp_plasma = 5
wp_bfg = 6
wp_chainsaw = 7
wp_supershotgun = 8
wp_nochange = 10
am_clip = 0
am_shell = 1
am_cell = 2
am_misl = 3
am_noammo = 5

pw_invulnerability = 0
pw_strength = 1
pw_invisibility = 2
pw_ironfeet = 3
pw_allmap = 4
pw_infrared = 5

PST_LIVE = 0
PST_DEAD = 1
PST_REBORN = 2

MAXRADIUS = 32*FRACUNIT
MAXMOVE = 30*FRACUNIT
USERANGE = 64*FRACUNIT
MELEERANGE = 64*FRACUNIT
MISSILERANGE = 32*64*FRACUNIT
VIEWHEIGHT = 41*FRACUNIT
GRAVITY = FRACUNIT
FRICTION = $E800
STOPSPEED = $1000
MAXBOB = $100000
FLOATSPEED = 4*FRACUNIT
ONFLOORZ = $80000000
ONCEILINGZ = $7FFFFFFF
