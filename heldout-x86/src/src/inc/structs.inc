; ===========================================================================
; structs.inc - shared data structures. Layouts follow the original Doom
; source (32-bit) so that saved games map directly. All modules use these.
; Field access:  mov eax, [esi + mobj_t.x]
; ===========================================================================

struc thinker_t
  .prev       resd 1
  .next       resd 1
  .function   resd 1        ; think routine, cdecl func(thinker*), 0 = none, -1 = removed
endstruc

; ---- map objects (offsets match savegame chapter 12 §5.4) ----
struc mobj_t
  .thinker    resb thinker_t_size   ; 0
  .x          resd 1        ; 12
  .y          resd 1        ; 16
  .z          resd 1        ; 20
  .snext      resd 1        ; 24  sector thing list
  .sprev      resd 1        ; 28
  .angle      resd 1        ; 32
  .sprite     resd 1        ; 36
  .frame      resd 1        ; 40  (| FF_FULLBRIGHT)
  .bnext      resd 1        ; 44  block list
  .bprev      resd 1        ; 48
  .subsector  resd 1        ; 52  subsector_t*
  .floorz     resd 1        ; 56
  .ceilingz   resd 1        ; 60
  .radius     resd 1        ; 64
  .height     resd 1        ; 68
  .momx       resd 1        ; 72
  .momy       resd 1        ; 76
  .momz       resd 1        ; 80
  .validcount resd 1        ; 84
  .type       resd 1        ; 88
  .info       resd 1        ; 92  mobjinfo_t*
  .tics       resd 1        ; 96
  .state      resd 1        ; 100 state_t*
  .flags      resd 1        ; 104
  .health     resd 1        ; 108
  .movedir    resd 1        ; 112
  .movecount  resd 1        ; 116
  .target     resd 1        ; 120 mobj_t*
  .reactiontime resd 1      ; 124
  .threshold  resd 1        ; 128
  .player     resd 1        ; 132 player_t*
  .lastlook   resd 1        ; 136
  .spawnpoint resw 5        ; 140 mapthing_t (x,y,angle,type,options)
  .pad        resw 1        ; 150
  .tracer     resd 1        ; 152 mobj_t*
  .pad2       resd 1        ; 156
endstruc                    ; size 160

struc mapthing_t
  .x       resw 1
  .y       resw 1
  .angle   resw 1
  .type    resw 1
  .options resw 1
endstruc

struc ticcmd_t
  .forwardmove resb 1       ; signed
  .sidemove    resb 1       ; signed
  .angleturn   resw 1       ; signed
  .consistancy resw 1
  .chatchar    resb 1
  .buttons     resb 1
endstruc                    ; 8

struc pspdef_t
  .state  resd 1            ; state_t* or 0
  .tics   resd 1
  .sx     resd 1
  .sy     resd 1
endstruc

; ---- player (offsets match savegame chapter 12 §5.2) ----
struc player_t
  .mo             resd 1    ; 0
  .playerstate    resd 1    ; 4   PST_*
  .cmd            resb 8    ; 8   ticcmd_t
  .viewz          resd 1    ; 16
  .viewheight     resd 1    ; 20
  .deltaviewheight resd 1   ; 24
  .bob            resd 1    ; 28
  .health         resd 1    ; 32
  .armorpoints    resd 1    ; 36
  .armortype      resd 1    ; 40
  .powers         resd NUMPOWERS   ; 44
  .cards          resd NUMCARDS    ; 68
  .backpack       resd 1    ; 92
  .frags          resd MAXPLAYERS  ; 96
  .readyweapon    resd 1    ; 112
  .pendingweapon  resd 1    ; 116
  .weaponowned    resd NUMWEAPONS  ; 120
  .ammo           resd NUMAMMO     ; 156
  .maxammo        resd NUMAMMO     ; 172
  .attackdown     resd 1    ; 188
  .usedown        resd 1    ; 192
  .cheats         resd 1    ; 196
  .refire         resd 1    ; 200
  .killcount      resd 1    ; 204
  .itemcount      resd 1    ; 208
  .secretcount    resd 1    ; 212
  .message        resd 1    ; 216 char* or 0
  .damagecount    resd 1    ; 220
  .bonuscount     resd 1    ; 224
  .attacker       resd 1    ; 228 mobj_t*
  .extralight     resd 1    ; 232
  .fixedcolormap  resd 1    ; 236
  .colormap       resd 1    ; 240
  .psprites       resb 2*pspdef_t_size ; 244 (ps_weapon=0, ps_flash=1)
  .didsecret      resd 1    ; 276
endstruc                    ; 280

; ---- map geometry (in-memory layout is ours; all dwords) ----
struc vertex_t
  .x resd 1
  .y resd 1
endstruc

struc degenmobj_t           ; sound origin; x,y,z at same offsets as mobj_t
  .thinker resb thinker_t_size
  .x resd 1
  .y resd 1
  .z resd 1
endstruc

struc sector_t
  .floorheight    resd 1
  .ceilingheight  resd 1
  .floorpic       resd 1
  .ceilingpic     resd 1
  .lightlevel     resd 1
  .special        resd 1
  .tag            resd 1
  .soundtraversed resd 1
  .soundtarget    resd 1    ; mobj_t*
  .blockbox       resd 4    ; BOXTOP,BOXBOTTOM,BOXLEFT,BOXRIGHT (block units)
  .soundorg       resb degenmobj_t_size
  .validcount     resd 1
  .thinglist      resd 1    ; mobj_t*
  .specialdata    resd 1    ; thinker*
  .linecount      resd 1
  .lines          resd 1    ; line_t** (pointer into one big array)
  .floor_xoffs    resd 1    ; spare
  .renderhelp     resd 3    ; spare for the renderer
endstruc

struc side_t
  .textureoffset resd 1
  .rowoffset     resd 1
  .toptexture    resd 1
  .bottomtexture resd 1
  .midtexture    resd 1
  .sector        resd 1     ; sector_t*
endstruc

struc line_t
  .v1          resd 1       ; vertex_t*
  .v2          resd 1
  .dx          resd 1
  .dy          resd 1
  .flags       resd 1
  .special     resd 1
  .tag         resd 1
  .sidenum     resd 2       ; -1 = none
  .bbox        resd 4       ; BOXTOP,BOXBOTTOM,BOXLEFT,BOXRIGHT (fixed)
  .slopetype   resd 1       ; ST_*
  .frontsector resd 1
  .backsector  resd 1       ; 0 = none
  .validcount  resd 1
  .specialdata resd 1
endstruc

struc seg_t
  .v1          resd 1
  .v2          resd 1
  .offset      resd 1
  .angle       resd 1
  .sidedef     resd 1       ; side_t*
  .linedef     resd 1       ; line_t*
  .frontsector resd 1
  .backsector  resd 1       ; 0 = none
endstruc

struc subsector_t
  .sector    resd 1
  .numlines  resd 1
  .firstline resd 1
endstruc

struc node_t
  .x        resd 1
  .y        resd 1
  .dx       resd 1
  .dy       resd 1
  .bbox     resd 8          ; [2][4]
  .children resd 2          ; NF_SUBSECTOR (0x8000) | num
endstruc

; ---- static info tables (generated by tools/mkdata.py into gen/info.inc) ----
struc state_t
  .sprite    resd 1
  .frame     resd 1
  .tics      resd 1
  .action    resd 1         ; code ptr or 0
  .nextstate resd 1         ; state number
  .misc1     resd 1
  .misc2     resd 1
endstruc                    ; 28

struc mobjinfo_t
  .doomednum    resd 1
  .spawnstate   resd 1
  .spawnhealth  resd 1
  .seestate     resd 1
  .seesound     resd 1
  .reactiontime resd 1
  .attacksound  resd 1
  .painstate    resd 1
  .painchance   resd 1
  .deathstate   resd 1
  .meleestate   resd 1
  .missilestate resd 1
  .xdeathstate  resd 1
  .deathsound   resd 1
  .speed        resd 1
  .radius       resd 1
  .height       resd 1
  .mass         resd 1
  .damage       resd 1
  .activesound  resd 1
  .flags        resd 1
  .raisestate   resd 1
endstruc                    ; 88

struc weaponinfo_t
  .ammo       resd 1
  .upstate    resd 1
  .downstate  resd 1
  .readystate resd 1
  .atkstate   resd 1
  .flashstate resd 1
endstruc

struc sfxinfo_t
  .name        resd 1       ; char* (without DS)
  .singularity resd 1
  .priority    resd 1
  .link        resd 1       ; sfxinfo_t* or 0
  .pitch       resd 1
  .volume      resd 1
  .data        resd 1
  .usefulness  resd 1
  .lumpnum     resd 1
endstruc

struc musicinfo_t
  .name    resd 1           ; char* (without D_)
  .lumpnum resd 1
  .data    resd 1
  .handle  resd 1
endstruc

struc event_t
  .type  resd 1             ; ev_keydown, ev_keyup, ev_mouse, ev_joystick
  .data1 resd 1
  .data2 resd 1
  .data3 resd 1
endstruc

struc lumpinfo_t
  .name     resb 8
  .position resd 1          ; absolute address of data in memory
  .size     resd 1
endstruc                    ; 16

struc patch_t
  .width      resw 1
  .height     resw 1
  .leftoffset resw 1
  .topoffset  resw 1
  .columnofs  resd 1        ; [width]
endstruc

; ---- movers (layouts follow the original; savegame converts floormove_t) ----
struc ceiling_t
  .thinker     resb thinker_t_size
  .type        resd 1
  .sector      resd 1
  .bottomheight resd 1
  .topheight   resd 1
  .speed       resd 1
  .crush       resd 1
  .direction   resd 1
  .tag         resd 1
  .olddirection resd 1
endstruc                    ; 48

struc vldoor_t
  .thinker     resb thinker_t_size
  .type        resd 1
  .sector      resd 1
  .topheight   resd 1
  .speed       resd 1
  .direction   resd 1
  .topwait     resd 1
  .topcountdown resd 1
endstruc                    ; 40

struc floormove_t
  .thinker     resb thinker_t_size
  .type        resd 1
  .crush       resd 1
  .sector      resd 1
  .direction   resd 1
  .newspecial  resd 1
  .texture     resd 1       ; (2 bytes at offset 32 in savegame)
  .floordestheight resd 1   ; (offset 34 in savegame)
  .speed       resd 1       ; (offset 38 in savegame)
endstruc

struc plat_t
  .thinker   resb thinker_t_size
  .sector    resd 1
  .speed     resd 1
  .low       resd 1
  .high      resd 1
  .wait      resd 1
  .count     resd 1
  .status    resd 1
  .oldstatus resd 1
  .crush     resd 1
  .tag       resd 1
  .type      resd 1
endstruc                    ; 56

struc lightflash_t
  .thinker  resb thinker_t_size
  .sector   resd 1
  .count    resd 1
  .maxlight resd 1
  .minlight resd 1
  .maxtime  resd 1
  .mintime  resd 1
endstruc

struc strobe_t
  .thinker  resb thinker_t_size
  .sector   resd 1
  .count    resd 1
  .minlight resd 1
  .maxlight resd 1
  .darktime resd 1
  .brighttime resd 1
endstruc

struc glow_t
  .thinker  resb thinker_t_size
  .sector   resd 1
  .minlight resd 1
  .maxlight resd 1
  .direction resd 1
endstruc

struc fireflicker_t
  .thinker  resb thinker_t_size
  .sector   resd 1
  .count    resd 1
  .maxlight resd 1
  .minlight resd 1
endstruc

; ---- intermission parameters (g_game fills, wi_stuff reads) ----
struc wbplayerstruct_t
  .in      resd 1
  .skills  resd 1
  .sitems  resd 1
  .ssecret resd 1
  .stime   resd 1
  .frags   resd 4
  .score   resd 1
endstruc                    ; 40

struc wbstartstruct_t
  .epsd      resd 1         ; episode - 1 (0-based, as in C)
  .didsecret resd 1
  .last      resd 1         ; map - 1 (0-based)
  .next      resd 1         ; 0-based
  .maxkills  resd 1
  .maxitems  resd 1
  .maxsecret resd 1
  .maxfrags  resd 1
  .partime   resd 1
  .pnum      resd 1
  .plyr      resb 4*wbplayerstruct_t_size
endstruc
