; =====================================================================
; defs.inc -- shared constants and structure layouts for all modules.
; Layouts follow the classic DOOM structures (linuxdoom names), but
; every field is a 32-bit dword (dd), and every pointer is a 32-bit
; address (all memory used by the game lies below 4 GB).
; See ARCH.md for the conventions.
; =====================================================================

%define FRACBITS 16
%define FRACUNIT 65536
%define MAXINT 0x7fffffff
%define MININT 0x80000000

%define ANG45  0x20000000
%define ANG90  0x40000000
%define ANG180 0x80000000
%define ANG270 0xc0000000
%define ANGLETOFINESHIFT 19
%define FINEANGLES 8192
%define FINEMASK 8191
%define SLOPERANGE 2048
%define DBITS 5

%define SCREENWIDTH 320
%define SCREENHEIGHT 200
%define TICRATE 35

%define MAXPLAYERS 4
%define NUMSTATES 967
%define NUMMOBJTYPES 137
%define NUMSPRITES 138
%define NUMWEAPONS 9
%define NUMAMMO 4
%define NUMPOWERS 6
%define NUMCARDS 6
%define NUMSFX 109
%define MAPBLOCKSHIFT 23          ; FRACBITS+7
%define MAPBLOCKUNITS 128
%define MAXRADIUS (32*FRACUNIT)
%define MAXMOVE (30*FRACUNIT)
%define GRAVITY FRACUNIT
%define VIEWHEIGHT (41*FRACUNIT)
%define USERANGE (64*FRACUNIT)
%define MELEERANGE (64*FRACUNIT)
%define MISSILERANGE (32*64*FRACUNIT)
%define ONFLOORZ MININT
%define ONCEILINGZ MAXINT

; ---------------- mobj flags (flags.json) ----------------
%define MF_SPECIAL      1
%define MF_SOLID        2
%define MF_SHOOTABLE    4
%define MF_NOSECTOR     8
%define MF_NOBLOCKMAP   16
%define MF_AMBUSH       32
%define MF_JUSTHIT      64
%define MF_JUSTATTACKED 128
%define MF_SPAWNCEILING 256
%define MF_NOGRAVITY    512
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

; ---------------- line flags ----------------
%define ML_BLOCKING      1
%define ML_BLOCKMONSTERS 2
%define ML_TWOSIDED      4
%define ML_DONTPEGTOP    8
%define ML_DONTPEGBOTTOM 16
%define ML_SECRET        32
%define ML_SOUNDBLOCK    64
%define ML_DONTDRAW      128
%define ML_MAPPED        256

; slope types
%define ST_HORIZONTAL 0
%define ST_VERTICAL   1
%define ST_POSITIVE   2
%define ST_NEGATIVE   3

; bounding box indices (dword index)
%define BOXTOP    0
%define BOXBOTTOM 1
%define BOXLEFT   2
%define BOXRIGHT  3

; ---------------- game enums ----------------
; gamestate
%define GS_LEVEL        0
%define GS_INTERMISSION 1
%define GS_FINALE       2
%define GS_DEMOSCREEN   3
; gameaction
%define ga_nothing    0
%define ga_loadlevel  1
%define ga_newgame    2
%define ga_loadgame   3
%define ga_savegame   4
%define ga_playdemo   5
%define ga_completed  6
%define ga_victory    7
%define ga_worlddone  8
%define ga_screenshot 9
; gamemode (edition)
%define shareware  0
%define registered 1
%define commercial 2
%define retail     3
%define indetermined 4
; gamemission (game)
%define doom      0
%define doom2     1
%define pack_tnt  2
%define pack_plut 3
%define pack_chex 4
%define pack_hacx 5
; gameversion (order of chapter 16 §16.1)
%define exe_doom_1_2    1
%define exe_doom_1_5    2
%define exe_doom_1_666  3
%define exe_doom_1_7    4
%define exe_doom_1_8    5
%define exe_doom_1_9    6
%define exe_hacx        7
%define exe_ultimate    8
%define exe_final       9
%define exe_final2      10
%define exe_chex        11
; skill
%define sk_baby      0
%define sk_easy      1
%define sk_medium    2
%define sk_hard      3
%define sk_nightmare 4
; playerstate
%define PST_LIVE   0
%define PST_DEAD   1
%define PST_REBORN 2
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
%define wp_nochange     10
; ammo
%define am_clip  0
%define am_shell 1
%define am_cell  2
%define am_misl  3
%define am_noammo 5
; powers
%define pw_invulnerability 0
%define pw_strength        1
%define pw_invisibility    2
%define pw_ironfeet        3
%define pw_allmap          4
%define pw_infrared        5
%define INVULNTICS (30*TICRATE)
%define INVISTICS  (60*TICRATE)
%define INFRATICS  (120*TICRATE)
%define IRONTICS   (60*TICRATE)
; cards
%define it_bluecard   0
%define it_yellowcard 1
%define it_redcard    2
%define it_blueskull  3
%define it_yellowskull 4
%define it_redskull   5
; cheats (player cheats field)
%define CF_NOCLIP    1
%define CF_GODMODE   2
%define CF_NOMOMENTUM 4
; ticcmd buttons
%define BT_ATTACK      1
%define BT_USE         2
%define BT_SPECIAL     128
%define BT_SPECIALMASK 3
%define BT_CHANGE      4
%define BT_WEAPONMASK  (8+16+32)
%define BT_WEAPONSHIFT 3
%define BTS_PAUSE      1
%define BTS_SAVEGAME   2
%define BTS_SAVEMASK   (4+8+16)
%define BTS_SAVESHIFT  2
; psprites
%define ps_weapon 0
%define ps_flash  1
%define NUMPSPRITES 2
%define WEAPONBOTTOM (128*FRACUNIT)
%define WEAPONTOP    (32*FRACUNIT)

; keys (vanilla doomdef.h values); printable keys are their lowercase ASCII
%define KEY_RIGHTARROW 0xae
%define KEY_LEFTARROW  0xac
%define KEY_UPARROW    0xad
%define KEY_DOWNARROW  0xaf
%define KEY_ESCAPE     27
%define KEY_ENTER      13
%define KEY_TAB        9
%define KEY_F1  (0x80+0x3b)
%define KEY_F2  (0x80+0x3c)
%define KEY_F3  (0x80+0x3d)
%define KEY_F4  (0x80+0x3e)
%define KEY_F5  (0x80+0x3f)
%define KEY_F6  (0x80+0x40)
%define KEY_F7  (0x80+0x41)
%define KEY_F8  (0x80+0x42)
%define KEY_F9  (0x80+0x43)
%define KEY_F10 (0x80+0x44)
%define KEY_F11 (0x80+0x57)
%define KEY_F12 (0x80+0x58)
%define KEY_BACKSPACE 127
%define KEY_PAUSE  0xff
%define KEY_EQUALS 0x3d
%define KEY_MINUS  0x2d
%define KEY_RSHIFT (0x80+0x36)
%define KEY_RCTRL  (0x80+0x1d)
%define KEY_RALT   (0x80+0x38)
%define KEY_LALT   KEY_RALT

; event types
%define ev_keydown  0
%define ev_keyup    1
%define ev_mouse    2
%define ev_joystick 3

; ---------------- structures ----------------
; event_t
struc event
  .type:  resd 1
  .data1: resd 1
  .data2: resd 1
  .data3: resd 1
endstruc

; ticcmd_t -- kept in the classic 8-byte packed layout
struc ticcmd
  .forwardmove: resb 1   ; signed
  .sidemove:    resb 1   ; signed
  .angleturn:   resw 1   ; signed
  .consistancy: resw 1
  .chatchar:    resb 1
  .buttons:     resb 1
endstruc

struc thinker
  .prev:     resd 1
  .next:     resd 1
  .function: resd 1   ; address of the turn routine (rdi = thinker); 0 = none; -1 = removed
endstruc

; mapthing_t as stored in a mobj (spawnpoint), each field a dword
struc mapthing
  .x:       resd 1
  .y:       resd 1
  .angle:   resd 1
  .type:    resd 1
  .options: resd 1
endstruc

struc mobj
  .thinker:   resb thinker_size
  .x:         resd 1
  .y:         resd 1
  .z:         resd 1
  .snext:     resd 1
  .sprev:     resd 1
  .angle:     resd 1
  .sprite:    resd 1
  .frame:     resd 1
  .bnext:     resd 1
  .bprev:     resd 1
  .subsector: resd 1
  .floorz:    resd 1
  .ceilingz:  resd 1
  .radius:    resd 1
  .height:    resd 1
  .momx:      resd 1
  .momy:      resd 1
  .momz:      resd 1
  .validcount: resd 1
  .type:      resd 1
  .info:      resd 1     ; -> mobjinfo entry
  .tics:      resd 1
  .state:     resd 1     ; -> states entry
  .flags:     resd 1
  .health:    resd 1
  .movedir:   resd 1
  .movecount: resd 1
  .target:    resd 1
  .reactiontime: resd 1
  .threshold: resd 1
  .player:    resd 1     ; -> player struct or 0
  .lastlook:  resd 1
  .spawnpoint: resb mapthing_size
  .tracer:    resd 1
  .removed:   resd 1     ; nonzero once removed (bookkeeping only)
  .soundchan: resd 1     ; free for the sound module
  .pad:       resd 2
endstruc

; mobjinfo_t (generated table, 24 dwords)
struc mobjinfo_t
  .doomednum:    resd 1
  .spawnstate:   resd 1
  .spawnhealth:  resd 1
  .seestate:     resd 1
  .seesound:     resd 1
  .reactiontime: resd 1
  .attacksound:  resd 1
  .painstate:    resd 1
  .painchance:   resd 1
  .painsound:    resd 1
  .meleestate:   resd 1
  .missilestate: resd 1
  .deathstate:   resd 1
  .xdeathstate:  resd 1
  .deathsound:   resd 1
  .speed:        resd 1
  .radius:       resd 1
  .height:       resd 1
  .mass:         resd 1
  .damage:       resd 1
  .activesound:  resd 1
  .flags:        resd 1
  .raisestate:   resd 1
  .pad:          resd 1
endstruc

; state_t (generated table, 8 dwords = 32 bytes)
struc state_t
  .sprite:    resd 1
  .frame:     resd 1     ; picture number | 0x8000 full bright
  .tics:      resd 1
  .action:    resd 1     ; address of A_xxx or 0
  .nextstate: resd 1     ; state number
  .misc1:     resd 1     ; x offset
  .misc2:     resd 1     ; y offset
  .pad:       resd 1
endstruc
%define FF_FULLBRIGHT 0x8000
%define FF_FRAMEMASK  0x7fff

struc weaponinfo_t
  .ammo:       resd 1
  .upstate:    resd 1
  .downstate:  resd 1
  .readystate: resd 1
  .atkstate:   resd 1
  .flashstate: resd 1
endstruc

; sfxinfo (generated table S_sfx, 32 bytes)
struc sfxinfo
  .name:     resb 8
  .priority: resd 1
  .link:     resd 1    ; sound number or -1
  .pitch:    resd 1
  .volume:   resd 1
  .lumpnum:  resd 1
  .usefulness: resd 1
endstruc

struc pspdef
  .state: resd 1     ; -> states entry or 0
  .tics:  resd 1
  .sx:    resd 1
  .sy:    resd 1
endstruc

struc player
  .mo:              resd 1
  .playerstate:     resd 1
  .cmd:             resb ticcmd_size
  .viewz:           resd 1
  .viewheight:      resd 1
  .deltaviewheight: resd 1
  .bob:             resd 1
  .health:          resd 1
  .armorpoints:     resd 1
  .armortype:       resd 1
  .powers:          resd NUMPOWERS
  .cards:           resd NUMCARDS
  .backpack:        resd 1
  .frags:           resd MAXPLAYERS
  .readyweapon:     resd 1
  .pendingweapon:   resd 1
  .weaponowned:     resd NUMWEAPONS
  .ammo:            resd NUMAMMO
  .maxammo:         resd NUMAMMO
  .attackdown:      resd 1
  .usedown:         resd 1
  .cheats:          resd 1
  .refire:          resd 1
  .killcount:       resd 1
  .itemcount:       resd 1
  .secretcount:     resd 1
  .message:         resd 1    ; -> zero-terminated text or 0
  .damagecount:     resd 1
  .bonuscount:      resd 1
  .attacker:        resd 1
  .extralight:      resd 1
  .fixedcolormap:   resd 1
  .colormap:        resd 1
  .psprites:        resb pspdef_size*NUMPSPRITES
  .didsecret:       resd 1
  .pad:             resd 3
endstruc

; wbplayerstruct_t / wbstartstruct_t (intermission)
struc wbplayer
  .in:      resd 1
  .skills:  resd 1
  .sitems:  resd 1
  .ssecret: resd 1
  .stime:   resd 1
  .frags:   resd 4
  .score:   resd 1
endstruc
struc wbstart
  .epsd:      resd 1
  .didsecret: resd 1
  .last:      resd 1
  .next:      resd 1
  .maxkills:  resd 1
  .maxitems:  resd 1
  .maxsecret: resd 1
  .maxfrags:  resd 1
  .partime:   resd 1
  .pnum:      resd 1
  .plyr:      resb wbplayer_size*MAXPLAYERS
endstruc

; ---------------- map structures ----------------
struc vertex
  .x: resd 1
  .y: resd 1
endstruc

; degenmobj: a sound origin (same x/y/z offsets as mobj)
struc degenmobj
  .thinker: resb thinker_size
  .x: resd 1
  .y: resd 1
  .z: resd 1
endstruc

struc sector
  .floorheight:   resd 1
  .ceilingheight: resd 1
  .floorpic:      resd 1
  .ceilingpic:    resd 1
  .lightlevel:    resd 1
  .special:       resd 1
  .tag:           resd 1
  .soundtraversed: resd 1
  .soundtarget:   resd 1
  .blockbox:      resd 4
  .soundorg:      resb degenmobj_size
  .validcount:    resd 1
  .thinglist:     resd 1
  .specialdata:   resd 1
  .linecount:     resd 1
  .lines:         resd 1     ; -> array of line pointers (part of one long list)
  .index:         resd 1     ; own number
  .pad:           resd 2
endstruc

struc side
  .textureoffset: resd 1
  .rowoffset:     resd 1
  .toptexture:    resd 1
  .bottomtexture: resd 1
  .midtexture:    resd 1
  .sector:        resd 1
  .pad:           resd 2
endstruc

struc line
  .v1:        resd 1
  .v2:        resd 1
  .dx:        resd 1
  .dy:        resd 1
  .flags:     resd 1
  .special:   resd 1
  .tag:       resd 1
  .sidenum:   resd 2     ; -1 = none
  .bbox:      resd 4
  .slopetype: resd 1
  .frontsector: resd 1
  .backsector:  resd 1
  .validcount:  resd 1
  .specialdata: resd 1
  .index:     resd 1     ; own number
  .pad:       resd 1
endstruc

struc subsector
  .sector:    resd 1
  .numlines:  resd 1
  .firstline: resd 1
  .pad:       resd 1
endstruc

struc seg_t
  .v1:          resd 1
  .v2:          resd 1
  .offset:      resd 1
  .angle:       resd 1
  .sidedef:     resd 1
  .linedef:     resd 1
  .frontsector: resd 1
  .backsector:  resd 1
endstruc

struc node
  .x:  resd 1
  .y:  resd 1
  .dx: resd 1
  .dy: resd 1
  .bbox: resd 8        ; [2][4]: right box then left box (top,bottom,left,right)
  .children: resd 2    ; right, left (unsigned 16-bit values, NF_SUBSECTOR bit)
endstruc
%define NF_SUBSECTOR 0x8000

; ---------------- movers (chapter 08) ----------------
; All movers begin with a thinker.  Layouts follow the classic structs.
struc ceiling_t
  .thinker:   resb thinker_size
  .type:      resd 1
  .sector:    resd 1
  .bottomheight: resd 1
  .topheight: resd 1
  .speed:     resd 1
  .crush:     resd 1
  .direction: resd 1
  .tag:       resd 1
  .olddirection: resd 1
endstruc
struc vldoor_t
  .thinker:   resb thinker_size
  .type:      resd 1
  .sector:    resd 1
  .topheight: resd 1
  .speed:     resd 1
  .direction: resd 1
  .topwait:   resd 1
  .topcountdown: resd 1
endstruc
struc floormove_t
  .thinker:   resb thinker_size
  .type:      resd 1
  .crush:     resd 1
  .sector:    resd 1
  .direction: resd 1
  .newspecial: resd 1
  .texture:   resd 1
  .floordestheight: resd 1
  .speed:     resd 1
endstruc
struc plat_t
  .thinker:   resb thinker_size
  .sector:    resd 1
  .speed:     resd 1
  .low:       resd 1
  .high:      resd 1
  .wait:      resd 1
  .count:     resd 1
  .status:    resd 1
  .oldstatus: resd 1
  .crush:     resd 1
  .tag:       resd 1
  .type:      resd 1
endstruc
struc lightflash_t
  .thinker:  resb thinker_size
  .sector:   resd 1
  .count:    resd 1
  .maxlight: resd 1
  .minlight: resd 1
  .maxtime:  resd 1
  .mintime:  resd 1
endstruc
struc strobe_t
  .thinker:    resb thinker_size
  .sector:     resd 1
  .count:      resd 1
  .minlight:   resd 1
  .maxlight:   resd 1
  .darktime:   resd 1
  .brighttime: resd 1
endstruc
struc glow_t
  .thinker:   resb thinker_size
  .sector:    resd 1
  .minlight:  resd 1
  .maxlight:  resd 1
  .direction: resd 1
endstruc
struc fireflicker_t
  .thinker:  resb thinker_size
  .sector:   resd 1
  .count:    resd 1
  .maxlight: resd 1
  .minlight: resd 1
endstruc
%define MAXTHINKERSIZE 128     ; every thinker allocation is at most this

; ---------------- renderer-facing picture header ----------------
struc patch_t
  .width:      resw 1
  .height:     resw 1
  .leftoffset: resw 1
  .topoffset:  resw 1
  .columnofs:  resd 1   ; first of width entries
endstruc

; ---------------- memory map (physical = linear, identity paging) ------
%define PAYLOAD_BASE  0x00100000
%define WAD_BASE      0x02000000      ; game file(s) loaded here (max 64 MB)
%define WAD_LIMIT     0x06000000
%define STATIC_HEAP   0x06000000      ; Z_Malloc static (never freed)
%define STATIC_LIMIT  0x0a000000
%define LEVEL_HEAP    0x0a000000      ; Z_MallocLevel, emptied at each level start
%define LEVEL_LIMIT   0x1e000000
%define LFB_BASE      0xe0000000      ; VGA linear frame buffer (PCI BAR0 set by us)

; ---------------- helper macros ----------------
; FixedMul inline: eax = eax*src >> 16 (clobbers edx)
%macro FMUL 1
  imul dword %1
  shrd eax, edx, 16
%endmacro
