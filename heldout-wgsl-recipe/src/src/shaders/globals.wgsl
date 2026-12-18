// globals.wgsl — the single Globals struct of game state shared by all modules.

// game states
const GS_LEVEL: i32 = 0;
const GS_INTERMISSION: i32 = 1;
const GS_FINALE: i32 = 2;
const GS_DEMOSCREEN: i32 = 3;
// pending changes
const ga_nothing: i32 = 0;
const ga_loadlevel: i32 = 1;
const ga_newgame: i32 = 2;
const ga_loadgame: i32 = 3;
const ga_savegame: i32 = 4;
const ga_playdemo: i32 = 5;
const ga_completed: i32 = 6;
const ga_victory: i32 = 7;
const ga_worlddone: i32 = 8;
const ga_screenshot: i32 = 9;
// editions
const GM_SHAREWARE: i32 = 0;
const GM_REGISTERED: i32 = 1;
const GM_RETAIL: i32 = 2;
const GM_COMMERCIAL: i32 = 3;
// versions (chapter 16 numbering)
const EXE_1_2: i32 = 1;
const EXE_1_5: i32 = 2;
const EXE_1_666: i32 = 3;
const EXE_1_7: i32 = 4;
const EXE_1_8: i32 = 5;
const EXE_1_9: i32 = 6;
const EXE_HACX: i32 = 7;
const EXE_ULTIMATE: i32 = 8;
const EXE_FINAL: i32 = 9;
const EXE_FINAL2: i32 = 10;
const EXE_CHEX: i32 = 11;
// player states
const PST_LIVE: i32 = 0;
const PST_DEAD: i32 = 1;
const PST_REBORN: i32 = 2;
// powers
const pw_invulnerability: i32 = 0;
const pw_strength: i32 = 1;
const pw_invisibility: i32 = 2;
const pw_ironfeet: i32 = 3;
const pw_allmap: i32 = 4;
const pw_infrared: i32 = 5;
// weapons
const wp_fist: i32 = 0;
const wp_pistol: i32 = 1;
const wp_shotgun: i32 = 2;
const wp_chaingun: i32 = 3;
const wp_missile: i32 = 4;
const wp_plasma: i32 = 5;
const wp_bfg: i32 = 6;
const wp_chainsaw: i32 = 7;
const wp_supershotgun: i32 = 8;
const wp_nochange: i32 = 10;
const am_noammo: i32 = 5;
// cheats flags
const CF_NOCLIP: i32 = 1;
const CF_GODMODE: i32 = 2;
const CF_NOMOMENTUM: i32 = 4;
// buttons
const BT_ATTACK: i32 = 1;
const BT_USE: i32 = 2;
const BT_CHANGE: i32 = 4;
const BT_WEAPONMASK: i32 = 56;
const BT_WEAPONSHIFT: u32 = 3u;
const BT_SPECIAL: i32 = 128;
const BTS_PAUSE: i32 = 1;
const BTS_SAVEGAME: i32 = 2;
const BTS_SAVEMASK: i32 = 28;
const BTS_SAVESHIFT: u32 = 2u;

struct Globals {
  // ---- engine / startup
  numlumps: i32, gamemode: i32, gamemission: i32, gameversion: i32,
  iwad_kind: i32, modifiedgame: i32, nodeh: i32, devparm: i32,
  prndindex: i32, rndindex: i32,
  // ---- game flow
  gametic: i32, leveltime: i32, gamestate: i32, gameaction: i32,
  wipegamestate: i32, oldgamestate: i32,
  gameskill: i32, gameepisode: i32, gamemap: i32,
  startskill: i32, startepisode: i32, startmap: i32, autostart: i32,
  d_skill: i32, d_episode: i32, d_map: i32,
  respawnmonsters: i32, respawnparm: i32, fastparm: i32, nomonsters: i32, prevskill: i32,
  netgame: i32, deathmatch: i32, solonet: i32, netdemo: i32,
  consoleplayer: i32, displayplayer: i32,
  playeringame: array<i32, 4>,
  players: array<Player, 4>,
  paused: i32, menuactive: i32, usergame: i32, viewactive: i32, automapactive: i32,
  demoplayback: i32, demorecording: i32, timingdemo: i32, singledemo: i32, nodrawers: i32,
  demo_p: i32, demo_end: i32, demo_lump: i32, starttime: i32,
  rec_p: i32, rec_end: i32, rec_turnrest: i32, shorttics: i32, longtics: i32,
  totalkills: i32, totalitems: i32, totalsecret: i32,
  secretexit: i32, levelstarttic: i32, nextmap_unchanged: i32,
  // intermission info
  wm_epsd: i32, wm_last: i32, wm_next: i32, wm_maxkills: i32, wm_maxitems: i32, wm_maxsecret: i32, wm_maxfrags: i32, wm_partime: i32, wm_pnum: i32,
  wm_didsecret: i32,
  wm_plyr: array<vec4<i32>, 4>,   // kills, items, secret, time
  wm_in: array<i32, 4>,
  wm_frags: array<i32, 16>,
  // title loop
  demosequence: i32, pagetic: i32, pagename: i32, advancedemo: i32,
  // savegame
  savegameslot: i32, loadgameslot: i32, sendpause: i32, sendsave: i32, savedesc: array<i32, 24>, savedesc_set: i32,
  // ---- thinkers
  th_head: i32, th_tail: i32, nummobj: i32, mobj_scan: i32, mover_free: i32, nummover: i32,
  // ---- map
  numvertexes: i32, numsegs: i32, numsectors: i32, numsubsectors: i32, numnodes: i32, numlines: i32, numsides: i32,
  bmaporgx: i32, bmaporgy: i32, bmapwidth: i32, bmapheight: i32, bmaplen: i32, rejectlen: i32, linebuf_total: i32,
  validcount: i32, mapthings_lump: i32, nummapthings: i32,
  // ---- position check results (chapter 05 §0.2)
  tmthing: i32, tmflags: i32, tmx: i32, tmy: i32,
  tmbbox: array<i32, 4>,
  tmfloorz: i32, tmceilingz: i32, tmdropoffz: i32, ceilingline: i32, floatok: i32,
  numspechit: i32,
  spechit: array<i32, 1024>,
  opentop: i32, openbottom: i32, openrange: i32, lowfloor: i32,
  // traces
  trace_x: i32, trace_y: i32, trace_dx: i32, trace_dy: i32,
  intercept_n: i32, earlyout: i32,
  intercepts: array<vec4<i32>, 8192>,   // frac, isaline, index, used
  shootthing: i32, shootz: i32, la_damage: i32, attackrange: i32, aimslope: i32,
  topslope: i32, bottomslope: i32, linetarget: i32, usething: i32,
  // sight
  sightzstart: i32, s_topslope: i32, s_bottomslope: i32,
  st_x: i32, st_y: i32, st_dx: i32, st_dy: i32, t2x: i32, t2y: i32,
  // radius attack
  bombsource: i32, bombspot: i32, bombdamage: i32,
  // sector change
  crushchange: i32, nofit: i32, in_chsec: i32,
  cp_dmg: i32, cp_victim: i32, bulletslope: i32,
  viletryx: i32, viletryy: i32, corpsehit: i32, vileobj: i32, soundtarget: i32,
  // slide
  slidemo: i32, bestslidefrac: i32, secondslidefrac: i32, bestslideline: i32, secondslideline: i32,
  tmxmove: i32, tmymove: i32,
  onground: i32,
  // ---- specials
  activeceilings: array<i32, 30>,
  activeplats: array<i32, 30>,
  buttonlist: array<vec4<i32>, 16>,   // line, where (0 top 1 middle 2 bottom), texture, timer
  button_sorg: array<i32, 16>,         // sector of the sound origin
  numlinespecials: i32,
  linespeciallist: array<i32, 64>,
  levelTimer: i32, levelTimeCount: i32,
  numanims: i32,
  anims: array<vec4<i32>, 32>,   // istexture, picnum (last), basepic, numpics
  anim_speed: array<i32, 32>,
  // ---- bodies, starts, respawn queue, boss brain
  bodyque: array<i32, 32>, bodyqueslot: i32,
  deathmatch_n: i32,
  deathmatchstarts: array<i32, 50>,
  playerstarts: array<i32, 20>,
  playerstart_valid: array<i32, 4>,
  iquehead: i32, iquetail: i32,
  itemrespawnque: array<i32, 640>,
  itemrespawntime: array<i32, 128>,
  numbraintargets: i32, braintargeton: i32, brain_easy: i32,
  braintargets: array<i32, 32>,
  // ---- textures / flats / sky
  skytexture: i32, skyflatnum: i32,
  numtextures: i32, numflats: i32, firstflat: i32, numspritelumps: i32, firstspritelump: i32,
  // ---- input and commands
  maketic: i32, lasttime: i32, ticdup: i32, turbo_scale: i32,
  gamekeydown: array<i32, 256>,
  mousebuttons: i32, joybuttons: i32, joyxmove: i32, joyymove: i32, mousex: i32, mousey: i32,
  turnheld: i32, dclicktime: i32, dclickstate: i32, dclicks: i32, dclicktime2: i32, dclickstate2: i32, dclicks2: i32,
  next_weapon_req: i32,
  // commands waiting: per tic slot per player (forward, side, angleturn, buttons, consistancy, chatchar)
  netcmds: array<array<vec4<i32>, 4>, 16>,
  netcmds2: array<array<vec2<i32>, 4>, 16>,
  consistancy: array<array<i32, 128>, 4>,
  // settings
  cfg_mouse_sens: i32, cfg_sfx_vol: i32, cfg_mus_vol: i32, cfg_show_messages: i32,
  cfg_screenblocks: i32, cfg_detail: i32, cfg_gamma: i32, cfg_channels: i32,
  key_right: i32, key_left: i32, key_up: i32, key_down: i32, key_strafeleft: i32, key_straferight: i32,
  key_fire: i32, key_use: i32, key_strafe: i32, key_speed: i32,
  mouseb_fire: i32, mouseb_strafe: i32, mouseb_forward: i32, joyb_fire: i32, joyb_strafe: i32, joyb_use: i32, joyb_speed: i32,
  use_mouse: i32, use_joystick: i32,
  // ---- sound requests made by the game during a tic (processed by the sound module, in order)
  snd_n: i32,
  snd_q: array<vec4<i32>, 512>,   // kind | (sfx << 8), origin id, x, y
  snd_l: array<vec4<i32>, 512>,   // listener x, y, angle, listener mobj
  // ---- messages with variable text
  dynmsg_len: i32,
  dynmsg: array<i32, 80>,
  // ---- cheats
  cheat_prog: array<i32, 24>,
  cheat_arg: array<i32, 4>,
  // misc
  fatal: i32, quitting: i32, exitcode: i32, demo_ended: i32,
  frame_done: i32, wipe_pending: i32, inhelpscreens: i32, fullscreen: i32,
  music_req: i32, music_looping: i32, mus_playing: i32,
  st_facebg: i32, timedemo_start: i32, tics_this_frame: i32,
  hash: u32, statehash: i32,
  // ---- section A: monsters, weapons, items, players (chapters 06, 07)
  secA_first: i32,
  // ---- end section A

  // ---- section B: sectors and specials (chapter 08)
  secB_first: i32,
  switchlist: array<i32, 100>, numswitches: i32,
  anim_t: array<i32, 32>, anim_valid: i32,
  shootspec: array<i32, 32>, shootspec_n: i32,
  use_line: i32, use_side: i32,
  // ---- end section B

  // ---- section C: setup, game flow, demos (chapters 01, 03, 12, 15, 16)
  secC_first: i32,
  pagelump: i32, defdemo: i32, post_load: i32, starttime_ms: i32, ev_next: i32, wipe_active: i32, c_started: i32, deh_txtpos: i32, dm_pending: i32, aim_angle: u32, turn_rest: i32,
  // ---- end section C

  pad: array<i32, 64>,
}
