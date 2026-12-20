// ui_defs.wgsl — state of status bar, messages, automap, menus, intermission, finale, melt (chapter 10).
// Owned by the UI code. The fields before `setblocks` are shared with other parts and must keep their names and meaning.
// GPLv2.
struct UiState {
  // ---- shared (read by events / sim / renderer)
  menuactive: i32,        // menu open (P_Ticker stands still in single player)
  automapactive: i32,     // automap shown instead of the 3D view
  screenblocks: i32,      // settings value 3..11 (default 9) as applied to the view
  detail: i32,            // 0 high, 1 low, as applied to the view
  view_on: i32,           // set by the UI before the 3D view each frame: 1 = renderer draws the player view now
  view_x: i32, view_y: i32, view_w: i32, view_h: i32,   // view window on the 320x200 screen (spec 09 §2), set by the UI
  mouse_sens: i32, usegamma: i32, showmessages: i32,
  wipe: i32,              // nonzero while a screen melt runs (no tics run, no commands are made)
  // ---- picture (D_Display, spec 10 §0.4, 09 §2, §14)
  setblocks: i32, setdetail: i32, setsizeneeded: i32,  // the settings (menu) and "a change waits"
  wipegamestate: i32, oldgamestate: i32, borderdrawcount: i32, menuactivestate: i32, viewactivestate: i32,
  inhelpscreens: i32, inhelpscreensstate: i32, fullscreen: i32, redrawsbar: i32,
  wipe_now: i32,          // this picture begins with a melt
  wipe_done_shown: i32,   // the melt ended in the last picture
  j_copyold: i32, j_backfill: i32, j_bg: i32, j_bg_lump: i32, j_bg_x: i32, j_bg_y: i32, j_border: i32, j_help: i32,
  melt_last: i32, melt_y: array<i32, 160>,
  back: array<u32, 13440>, // border pattern (rows 0..167), 4 pixels per word
  // ---- status bar (spec 10 §1)
  st_firsttime: i32, st_statusbaron: i32, st_palette: i32, st_oldhealth: i32, st_faceindex: i32, st_facecount: i32,
  st_priority: i32, st_lastattackdown: i32, st_randomnumber: i32, st_fragscount: i32, st_lastcalc: i32, st_painhealth: i32,
  st_oldweaponsowned: array<i32, 9>, st_keyboxes: array<i32, 3>,
  st_old_arms: array<i32, 6>, st_old_face: i32, st_old_keys: array<i32, 3>, st_old_armsbg: i32,
  // ---- messages (spec 10 §2)
  hu_msg: array<i32, 80>, hu_msglen: i32, hu_title: array<i32, 80>, hu_titlelen: i32,
  message_on: i32, message_counter: i32, msg_nottobe: i32, msg_priority: i32,
  chat_on: i32, chat_line: array<i32, 80>, chat_len: i32,
  chatq: array<i32, 128>, chatq_head: i32, chatq_tail: i32,
  shiftdown: i32, altdown: i32, num_nobrainers: i32,
  chat_dest: array<i32, 4>, chat_in: array<i32, 320>, chat_inlen: array<i32, 4>,
  hu_extra: array<i32, 96>, hu_extralen: i32,   // text of a composed message (MSGU_*)
  // ---- automap (spec 10 §3)
  am_cheating: i32, am_grid: i32, am_follow: i32, am_bigstate: i32, am_stopped: i32, am_lastlevel: i32, am_lastepisode: i32,
  am_feed: i32, am_cheatpos: i32, am_plr: i32,
  m_x: i32, m_y: i32, m_w: i32, m_h: i32, m_x2: i32, m_y2: i32,
  am_min_x: i32, am_min_y: i32, am_max_x: i32, am_max_y: i32,
  scale_mtof: i32, scale_ftom: i32, min_scale_mtof: i32, max_scale_mtof: i32, mtof_zoommul: i32, ftom_zoommul: i32,
  paninc_x: i32, paninc_y: i32, oldloc_x: i32, oldloc_y: i32,
  old_m_x: i32, old_m_y: i32, old_m_w: i32, old_m_h: i32,
  marks_x: array<i32, 10>, marks_y: array<i32, 10>, markpointnum: i32,
  // ---- menus (spec 10 §4)
  menu_cur: i32, item_on: i32, last_on: array<i32, 12>, which_skull: i32, skull_counter: i32,
  msg_to_print: i32, msg_routine: i32, msg_needs_input: i32, msg_last_active: i32,
  msgbuf: array<i32, 320>, msglen: i32,
  save_enter: i32, save_slot: i32, save_char_idx: i32, save_old: array<i32, 24>,
  save_strings: array<i32, 144>, save_status: array<i32, 6>, quicksave_slot: i32, epi: i32,
  mouse_wait: i32, mousex: i32, mousey: i32, lastx: i32, lasty: i32, quit_at: i32, help_page: i32,
  // ---- intermission (spec 10 §5)
  wi_state: i32, wi_accel: i32, wi_me: i32, wi_bcnt: i32, wi_cnt: i32,
  cnt_kills: array<i32, 4>, cnt_items: array<i32, 4>, cnt_secret: array<i32, 4>, cnt_frags: array<i32, 4>,
  cnt_time: i32, cnt_par: i32, cnt_pause: i32, sp_state: i32, ng_state: i32, dm_state: i32, wi_dofrags: i32,
  dm_frags: array<i32, 16>, dm_totals: array<i32, 4>,
  anim_ctr: array<i32, 10>, anim_next: array<i32, 10>, snl_pointeron: i32, wi_epsd: i32,
  wi_maxkills: i32, wi_maxitems: i32, wi_maxsecret: i32,
  // ---- finale (spec 10 §6)
  f_stage: i32, f_count: i32, f_text: i32, f_flat: i32, f_laststage: i32,
  cast_num: i32, cast_state: i32, cast_tics: i32, cast_death: i32, cast_frames: i32, cast_onmelee: i32, cast_attacking: i32,
  started: i32,
  nops: i32, ops: array<i32, 4096>,
  nsnd: i32, sndq: array<i32, 8>,
}
// default settings, called once at startup by the simulation (spec 01 §8.2)
fn ui_defaults() {
  gs.ui.screenblocks = 9; gs.ui.detail = 0; gs.ui.mouse_sens = 5; gs.ui.usegamma = 0; gs.ui.showmessages = 1;
  gs.ui.setblocks = 9; gs.ui.setdetail = 0; gs.ui.setsizeneeded = 1;
  gs.ui.wipegamestate = GS_DEMOSCREEN; gs.ui.oldgamestate = -1;
  gs.ui.st_palette = -1; gs.ui.st_oldhealth = -1; gs.ui.st_lastattackdown = -1; gs.ui.st_painhealth = -1;
  gs.ui.am_follow = 1; gs.ui.am_stopped = 1; gs.ui.am_lastlevel = -1; gs.ui.am_lastepisode = -1;
  gs.ui.mtof_zoommul = 65536; gs.ui.ftom_zoommul = 65536;
  gs.ui.skull_counter = 10; gs.ui.quicksave_slot = -1; gs.ui.last_on[2] = 2; gs.ui.quit_at = -1;
  gs.ui.mouse_wait = -1000;
  gs.ui.started = 1;
}
