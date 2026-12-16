\ tables.fs - generated tables plus record accessors
s" ../gen/enums.fs" required
s" ../gen/tables.fs" required
0 fld st.sprite fld st.frame fld st.tics fld st.action fld st.next fld st.misc1 fld st.misc2 fld st.idx constant st-size
: state>  ( i -- st ) ]] 6 lshift states + [[ ; immediate     \ st-size = 64 bytes
: setaction ( xt i -- ) state> st.action ! ;
0 fld mi.doomednum fld mi.spawnstate fld mi.spawnhealth fld mi.seestate fld mi.seesound
  fld mi.reactiontime fld mi.attacksound fld mi.painstate fld mi.painchance fld mi.painsound
  fld mi.meleestate fld mi.missilestate fld mi.deathstate fld mi.xdeathstate fld mi.deathsound
  fld mi.speed fld mi.radius fld mi.height fld mi.mass fld mi.damage fld mi.activesound
  fld mi.flags fld mi.raisestate fld mi.pad constant mi-size
: info> ( type -- mi ) mi-size * mobjinfo + ;
0 fld wi.ammo fld wi.up fld wi.down fld wi.ready fld wi.atk fld wi.flash constant wi-size
: weapon> ( w -- wi ) wi-size * weaponinfo + ;
: sprname ( i -- a ) 8 * sprnames + ;
0 constant ok 1 constant crushed 2 constant pastdest
0 constant wp_fist 1 constant wp_pistol 2 constant wp_shotgun 3 constant wp_chaingun 4 constant wp_missile
5 constant wp_plasma 6 constant wp_bfg 7 constant wp_chainsaw 8 constant wp_supershotgun 10 constant wp_nochange
0 constant am_clip 1 constant am_shell 2 constant am_cell 3 constant am_misl 5 constant am_noammo
0 constant pw_invulnerability 1 constant pw_strength 2 constant pw_invisibility
3 constant pw_ironfeet 4 constant pw_allmap 5 constant pw_infrared
0 constant it_bluecard 1 constant it_yellowcard 2 constant it_redcard
3 constant it_blueskull 4 constant it_yellowskull 5 constant it_redskull
0 constant sk_baby 1 constant sk_easy 2 constant sk_medium 3 constant sk_hard 4 constant sk_nightmare
0 constant shareware 1 constant registered 2 constant commercial 3 constant retail
0 constant PST_LIVE 1 constant PST_DEAD 2 constant PST_REBORN
1 constant CF_NOCLIP 2 constant CF_GODMODE 4 constant CF_NOMOMENTUM
0 constant exe_doom_1_2 1 constant exe_doom_1_5 2 constant exe_doom_1_666 3 constant exe_doom_1_7
4 constant exe_doom_1_8 5 constant exe_doom_1_9 6 constant exe_hacx 7 constant exe_ultimate
8 constant exe_final 9 constant exe_final2 10 constant exe_chex
0 constant GS_LEVEL 1 constant GS_INTERMISSION 2 constant GS_FINALE 3 constant GS_DEMOSCREEN
0 constant ga_nothing 1 constant ga_loadlevel 2 constant ga_newgame 3 constant ga_loadgame
4 constant ga_savegame 5 constant ga_playdemo 6 constant ga_completed 7 constant ga_victory
8 constant ga_worlddone 9 constant ga_screenshot
