// ui_input.wgsl — keys for menus, messages/chat, automap and the cast (spec 10 §2.3–2.4, §3.2–3.3, §4, §6.3).
// Part of the events pipeline. GPLv2.

const MN_MAIN: i32 = 0; const MN_EPI: i32 = 1; const MN_SKILL: i32 = 2; const MN_OPT: i32 = 3; const MN_SND: i32 = 4;
const MN_LOAD: i32 = 5; const MN_SAVE: i32 = 6; const MN_READ1: i32 = 7; const MN_READ2: i32 = 8;
const K_ENTER: i32 = 13; const K_ESC: i32 = 27; const K_BACK: i32 = 127;
const K_LEFT: i32 = 0xac; const K_UP: i32 = 0xad; const K_RIGHT: i32 = 0xae; const K_DOWN: i32 = 0xaf;
const MR_NONE: i32 = 0; const MR_NIGHTMARE: i32 = 1; const MR_ENDGAME: i32 = 2; const MR_QUIT: i32 = 3;
const MR_QSAVE: i32 = 4; const MR_QLOAD: i32 = 5;

// ---------------------------------------------------------------- menu tables (spec 10 §4.1)
fn menu_numitems(m: i32) -> i32 {
  switch (m) {
    case 0: { return select(6, 5, commercial()); }
    case 1: { return select(3, 4, hdr(H_GAMEMODE) == 2); }
    case 2: { return 5; } case 3: { return 8; } case 4: { return 4; } case 5, 6: { return 6; }
    default: { return 1; }
  }
}
fn menu_prev(m: i32) -> i32 {
  switch (m) {
    case 1, 3, 5, 6, 7: { return MN_MAIN; }
    case 2: { return select(MN_EPI, MN_MAIN, commercial()); }
    case 4: { return MN_OPT; }
    case 8: { return select(MN_READ1, MN_MAIN, commercial() || hdr(H_GAMEMODE) == 2); }
    default: { return -1; }
  }
}
// status: -1 empty, 0 can't be chosen, 1 item, 2 slider
fn item_status(m: i32, i: i32) -> i32 {
  if (m == MN_OPT) { if (i == 3 || i == 5) { return 2; } if (i == 4 || i == 6) { return -1; } }
  if (m == MN_SND) { if (i == 0 || i == 2) { return 2; } return -1; }
  if (m == MN_LOAD) { return gs.ui.save_status[clamp(i, 0, 5)]; }
  return 1;
}
fn item_letter(m: i32, i: i32) -> i32 {
  switch (m) {
    case 0: {
      var a = array<i32, 6>(110, 111, 108, 115, 114, 113);
      if (commercial() && i == 4) { return 113; }
      return a[clamp(i, 0, 5)];
    }
    case 1: { var a = array<i32, 4>(107, 116, 105, 116); return a[clamp(i, 0, 3)]; }
    case 2: { var a = array<i32, 5>(105, 104, 104, 117, 110); return a[clamp(i, 0, 4)]; }
    case 3: { var a = array<i32, 8>(101, 109, 103, 115, 0, 109, 0, 115); return a[clamp(i, 0, 7)]; }
    case 4: { var a = array<i32, 4>(115, 0, 109, 0); return a[clamp(i, 0, 3)]; }
    case 5, 6: { return 49 + i; }
    default: { return 0; }
  }
}

// ---------------------------------------------------------------- texts of notes and questions
fn mb_add(c: i32) { if (gs.ui.msglen < 320) { gs.ui.msgbuf[gs.ui.msglen] = c; gs.ui.msglen += 1; } }
fn mb_text(t: i32) { for (var i = 0; i < min(text_len(t), 320); i++) { mb_add(text_char(t, i)); } }
fn mb_format_s(t: i32, s: i32) {
  let n = min(text_len(t), 320);
  for (var i = 0; i < n; i++) {
    let c = text_char(t, i);
    if (c == 37 && i + 1 < n && text_char(t, i + 1) == 115) { for (var k = 0; k < src_len(s); k++) { mb_add(src_char(s, k)); } i++; continue; }
    mb_add(c);
  }
}
fn m_start_message(routine: i32, input: bool) {
  gs.ui.msg_last_active = gs.ui.menuactive; gs.ui.msg_to_print = 1;
  gs.ui.msg_routine = routine; gs.ui.msg_needs_input = select(0, 1, input);
  gs.ui.menuactive = 1;
}
fn m_note(t: i32) { gs.ui.msglen = 0; mb_text(t); m_start_message(MR_NONE, false); }

// ---------------------------------------------------------------- menu actions (spec 10 §4.3)
fn m_setup_next_menu(m: i32) { gs.ui.menu_cur = m; gs.ui.item_on = gs.ui.last_on[m]; }
fn m_clear_menus() { gs.ui.menuactive = 0; }
fn own_game() -> bool { return gs.g.usergame != 0; }
fn m_read_save_strings() {
  // no saved games can be read in this build: every slot is empty (spec 10 §4.3 "Descriptions")
  for (var k = 0; k < 6; k++) {
    for (var i = 0; i < 24; i++) { gs.ui.save_strings[k * 24 + i] = 0; }
    for (var i = 0; i < min(text_len(TXT_EMPTY_SLOT), 23); i++) { gs.ui.save_strings[k * 24 + i] = text_char(TXT_EMPTY_SLOT, i); }
    gs.ui.save_status[k] = 0;
  }
}
fn m_new_game() {
  if (gs.g.netgame != 0 && gs.g.demoplayback == 0) { m_note(TXT_NOTE_NEW_GAME_IN_NETWORK_GAME); return; }
  if (commercial()) { m_setup_next_menu(MN_SKILL); } else { m_setup_next_menu(MN_EPI); }
}
fn m_end_game() {
  if (!own_game()) { ui_snd(SFX_OOF); return; }
  if (gs.g.netgame != 0) { m_note(TXT_NOTE_END_NETWORK_GAME); return; }
  gs.ui.msglen = 0; mb_text(TXT_ASK_END_GAME); m_start_message(MR_ENDGAME, true);
}
fn m_change_messages() {
  gs.ui.showmessages = 1 - gs.ui.showmessages;
  gs.players[local_player()].message = select(TXT_MESSAGES_OFF, TXT_MESSAGES_ON, gs.ui.showmessages != 0);
  gs.ui.msg_priority = 1;
}
fn m_change_detail() {
  gs.ui.setdetail = 1 - gs.ui.setdetail; gs.ui.setsizeneeded = 1;
  gs.players[local_player()].message = select(TXT_LOW_DETAIL, TXT_HIGH_DETAIL, gs.ui.setdetail == 0);
}
fn m_size_display(up: bool) {
  if (!up) { if (gs.ui.setblocks > 3) { gs.ui.setblocks -= 1; } }
  else { if (gs.ui.setblocks < 11) { gs.ui.setblocks += 1; } }
  gs.ui.setsizeneeded = 1;
}
fn m_load_game() {
  if (gs.g.netgame != 0) { m_note(TXT_NOTE_LOAD_IN_NETWORK_GAME); return; }
  m_setup_next_menu(MN_LOAD); m_read_save_strings();
}
fn m_save_game() {
  if (!own_game()) { m_note(TXT_NOTE_SAVE_WITHOUT_GAME); return; }
  if (gs.g.gamestate != GS_LEVEL) { return; }
  m_setup_next_menu(MN_SAVE); m_read_save_strings();
}
fn m_do_save(slot: i32) {
  // G_SaveGame: the save button goes into the next command (the file itself can't be written here)
  gs.g.savegameslot = slot; gs.g.sendsave = 1; gs.g.savedescription_set = 1;
  m_clear_menus();
  if (gs.ui.quicksave_slot == -2) { gs.ui.quicksave_slot = slot; }
}
fn m_quit() {
  gs.ui.msglen = 0;
  let n = gs.g.gametic % 8;
  mb_text(select(TXT_QUIT_DOOM_I_0, TXT_QUIT_DOOM_II_0, commercial()) + n);
  mb_add(10); mb_add(10); mb_text(TXT_QUIT_ENDING);
  m_start_message(MR_QUIT, true);
}
fn m_quick_save() {
  if (!own_game()) { ui_snd(SFX_OOF); return; }
  if (gs.g.gamestate != GS_LEVEL) { return; }
  if (gs.ui.quicksave_slot < 0) {
    m_start_control_panel(); m_read_save_strings(); m_setup_next_menu(MN_SAVE); gs.ui.quicksave_slot = -2; return;
  }
  gs.ui.msglen = 0; mb_format_s(TXT_ASK_QUICKSAVE, SRC_SAVE - gs.ui.quicksave_slot); m_start_message(MR_QSAVE, true);
}
fn m_quick_load() {
  if (gs.g.netgame != 0) { m_note(TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME); return; }
  if (gs.ui.quicksave_slot < 0) { m_note(TXT_NOTE_NO_QUICKSAVE_SLOT); return; }
  gs.ui.msglen = 0; mb_format_s(TXT_ASK_QUICKLOAD, SRC_SAVE - gs.ui.quicksave_slot); m_start_message(MR_QLOAD, true);
}
fn m_slider(m: i32, i: i32, up: bool) {
  if (m == MN_OPT && i == 3) { m_size_display(up); }
  else if (m == MN_OPT && i == 5) { if (up) { if (gs.ui.mouse_sens < 9) { gs.ui.mouse_sens += 1; } } else if (gs.ui.mouse_sens > 0) { gs.ui.mouse_sens -= 1; } }
  else if (m == MN_SND && i == 0) { if (up) { if (gs.snd.sfxvolume < 15) { gs.snd.sfxvolume += 1; } } else if (gs.snd.sfxvolume > 0) { gs.snd.sfxvolume -= 1; } }
  else if (m == MN_SND && i == 2) { if (up) { if (gs.snd.musicvolume < 15) { gs.snd.musicvolume += 1; } } else if (gs.snd.musicvolume > 0) { gs.snd.musicvolume -= 1; } }
}
fn m_choose(m: i32, i: i32) {
  switch (m) {
    case 0: {
      var k = i; if (commercial() && i == 4) { k = 5; }
      switch (k) {
        case 0: { m_new_game(); } case 1: { m_setup_next_menu(MN_OPT); } case 2: { m_load_game(); } case 3: { m_save_game(); }
        case 4: { m_setup_next_menu(select(MN_READ1, MN_READ2, hdr(H_GAMEMODE) == 2)); }
        default: { m_quit(); }
      }
    }
    case 1: {
      if (hdr(H_GAMEMODE) == 0 && i != 0) { m_note(TXT_NOTE_SHAREWARE); m_setup_next_menu(MN_READ1); return; }
      gs.ui.epi = i; m_setup_next_menu(MN_SKILL);
    }
    case 2: {
      if (i == 4) { gs.ui.msglen = 0; mb_text(TXT_ASK_NIGHTMARE); m_start_message(MR_NIGHTMARE, true); return; }
      g_defered_init_new(i, gs.ui.epi + 1, 1); m_clear_menus();
    }
    case 3: {
      switch (i) {
        case 0: { m_end_game(); } case 1: { m_change_messages(); } case 2: { m_change_detail(); }
        default: { m_setup_next_menu(MN_SND); }
      }
    }
    case 5: { m_clear_menus(); }   // loading is not available; such slots can't be chosen anyway
    case 6: {
      gs.ui.save_enter = 1; gs.ui.save_slot = i;
      for (var k = 0; k < 24; k++) { gs.ui.save_old[k] = gs.ui.save_strings[i * 24 + k]; }
      var empty = src_len(SRC_SAVE - i) == text_len(TXT_EMPTY_SLOT);
      for (var k = 0; k < min(text_len(TXT_EMPTY_SLOT), 24); k++) { if (gs.ui.save_strings[i * 24 + k] != text_char(TXT_EMPTY_SLOT, k)) { empty = false; } }
      if (empty) { gs.ui.save_strings[i * 24] = 0; }
      gs.ui.save_char_idx = src_len(SRC_SAVE - i);
    }
    case 7: { m_setup_next_menu(MN_READ2); }
    case 8: { m_setup_next_menu(MN_MAIN); }
    default: {}
  }
}
fn m_message_answer(ch: i32) {
  let yes = ch == 121;
  switch (gs.ui.msg_routine) {
    case 1: { if (yes) { g_defered_init_new(4, gs.ui.epi + 1, 1); m_clear_menus(); } }
    case 2: { if (yes) { gs.ui.last_on[gs.ui.menu_cur] = gs.ui.item_on; m_clear_menus(); d_start_title(); } }
    case 3: {
      if (yes) {
        if (gs.g.netgame == 0) {
          let k = (gs.g.gametic >> 2u) & 7;
          var d1 = array<i32, 8>(SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK);
          var d2 = array<i32, 8>(SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK);
          ui_snd(select(d1[k], d2[k], commercial()));
          gs.ui.quit_at = io.realtics + 52;
        } else { io.quit = 1; }
      }
    }
    case 4: { if (yes) { m_do_save(gs.ui.quicksave_slot); ui_snd(SFX_SWTCHX); } }
    case 5: { if (yes) { ui_snd(SFX_SWTCHX); } }   // loading is not available
    default: {}
  }
}

fn m_start_control_panel() {
  if (gs.ui.menuactive != 0) { return; }
  gs.ui.menuactive = 1; gs.ui.menu_cur = MN_MAIN; gs.ui.item_on = gs.ui.last_on[MN_MAIN];
}
fn m_ticker() {
  hu_feed_cheats();
  gs.ui.skull_counter -= 1;
  if (gs.ui.skull_counter <= 0) { gs.ui.which_skull ^= 1; gs.ui.skull_counter = 8; }
}
// automap closings feed the cheats with key 0 (spec 10 §3.2)
fn hu_feed_cheats() {
  for (var i = 0; i < 4; i++) { if (gs.ui.am_feed <= 0) { break; } gs.ui.am_feed -= 1; st_responder_cheats(0); }
}

// ---------------------------------------------------------------- M_Responder (spec 10 §4.2, §4.4)
fn m_responder(ev: vec4<i32>) -> bool {
  hu_feed_cheats();
  gs.ui.nsnd = 0;
  let r = m_responder_keys(ev);
  for (var i = 0; i < min(gs.ui.nsnd, 8); i++) { s_start(-1, gs.ui.sndq[i]); }
  gs.ui.nsnd = 0;
  return r;
}
fn ui_snd(sfx: i32) { if (gs.ui.nsnd < 8) { gs.ui.sndq[gs.ui.nsnd] = sfx; gs.ui.nsnd += 1; } }
fn m_responder_keys(ev: vec4<i32>) -> bool {
  if (gs.ui.quit_at >= 0) { return true; }
  var ch = -1;
  if (ev.x == 3 && gs.ui.menuactive != 0) {
    if (ev.w == -1) { ch = K_UP; } else if (ev.w == 1) { ch = K_DOWN; }
    if (ev.z == -1) { ch = K_LEFT; } else if (ev.z == 1) { ch = K_RIGHT; }
    if ((ev.y & 1) != 0) { ch = K_ENTER; }
    if ((ev.y & 2) != 0) { ch = K_BACK; }
    if (gs.ui.msg_to_print != 0 && gs.ui.msg_needs_input != 0) { if (ch == K_ENTER) { ch = 121; } else if (ch == K_BACK) { ch = 110; } }
    if (gs.ui.save_enter != 0 && ch == K_BACK) { ch = K_ESC; }
  } else if (ev.x == 2 && gs.ui.menuactive != 0) {
    let now = io.realtics;
    if (gs.ui.mouse_wait < now) {
      gs.ui.mousey += ev.w;
      if (gs.ui.mousey < gs.ui.lasty - 30) { ch = K_DOWN; gs.ui.mouse_wait = now + 5; gs.ui.lasty -= 30; gs.ui.mousey = gs.ui.lasty; }
      else if (gs.ui.mousey > gs.ui.lasty + 30) { ch = K_UP; gs.ui.mouse_wait = now + 5; gs.ui.lasty += 30; gs.ui.mousey = gs.ui.lasty; }
      gs.ui.mousex += ev.z;
      if (gs.ui.mousex < gs.ui.lastx - 30) { ch = K_LEFT; gs.ui.mouse_wait = now + 5; gs.ui.lastx -= 30; gs.ui.mousex = gs.ui.lastx; }
      else if (gs.ui.mousex > gs.ui.lastx + 30) { ch = K_RIGHT; gs.ui.mouse_wait = now + 5; gs.ui.lastx += 30; gs.ui.mousex = gs.ui.lastx; }
      if ((ev.y & 1) != 0) { ch = K_ENTER; gs.ui.mouse_wait = now + 15; }
      if ((ev.y & 2) != 0) { ch = K_BACK; gs.ui.mouse_wait = now + 15; }
    }
  } else if (ev.x == 0) { ch = ev.y; }
  if (ch == -1) { return false; }

  // typing a description
  if (gs.ui.save_enter != 0) {
    let s = gs.ui.save_slot * 24;
    if (ch == K_BACK) {
      if (gs.ui.save_char_idx > 0) { gs.ui.save_char_idx -= 1; gs.ui.save_strings[s + gs.ui.save_char_idx] = 0; }
    } else if (ch == K_ESC) {
      gs.ui.save_enter = 0;
      for (var k = 0; k < 24; k++) { gs.ui.save_strings[s + k] = gs.ui.save_old[k]; }
    } else if (ch == K_ENTER) {
      gs.ui.save_enter = 0;
      if (gs.ui.save_strings[s] != 0) { m_do_save(gs.ui.save_slot); }
    } else {
      let c = toupper(ch);
      if ((c == 32 || (c >= 33 && c <= 95)) && gs.ui.save_char_idx < 23 &&
          string_width(SRC_SAVE - gs.ui.save_slot, 0, src_len(SRC_SAVE - gs.ui.save_slot)) < 176) {
        gs.ui.save_strings[s + gs.ui.save_char_idx] = c; gs.ui.save_char_idx += 1; gs.ui.save_strings[s + gs.ui.save_char_idx] = 0;
      }
    }
    return true;
  }
  // notes and questions
  if (gs.ui.msg_to_print != 0) {
    if (gs.ui.msg_needs_input != 0 && !(ch == 32 || ch == 110 || ch == 121 || ch == K_ESC)) { return false; }
    gs.ui.menuactive = gs.ui.msg_last_active;
    gs.ui.msg_to_print = 0;
    m_message_answer(ch);
    gs.ui.menuactive = 0;
    if (gs.ui.quit_at < 0) { ui_snd(SFX_SWTCHX); }
    return true;
  }
  // function keys
  if (gs.ui.menuactive == 0) {
    switch (ch) {
      case 0x2d, 0x3d: {
        if (gs.ui.automapactive != 0 || gs.ui.chat_on != 0) { return false; }
        m_size_display(ch == 0x3d); ui_snd(SFX_STNMOV); return true;
      }
      case 0xbb: {
        m_start_control_panel();
        gs.ui.menu_cur = select(MN_READ1, MN_READ2, hdr(H_GAMEMODE) >= 2); gs.ui.item_on = 0;
        ui_snd(SFX_SWTCHN); return true;
      }
      case 0xbc: { m_start_control_panel(); ui_snd(SFX_SWTCHN); m_save_game(); return true; }
      case 0xbd: { m_start_control_panel(); ui_snd(SFX_SWTCHN); m_load_game(); return true; }
      case 0xbe: { m_start_control_panel(); gs.ui.menu_cur = MN_SND; gs.ui.item_on = 0; ui_snd(SFX_SWTCHN); return true; }
      case 0xbf: { m_change_detail(); ui_snd(SFX_SWTCHN); return true; }
      case 0xc0: { ui_snd(SFX_SWTCHN); m_quick_save(); return true; }
      case 0xc1: { ui_snd(SFX_SWTCHN); m_end_game(); return true; }
      case 0xc2: { m_change_messages(); ui_snd(SFX_SWTCHN); return true; }
      case 0xc3: { ui_snd(SFX_SWTCHN); m_quick_load(); return true; }
      case 0xc4: { ui_snd(SFX_SWTCHN); m_quit(); return true; }
      case 0xd7: {
        gs.ui.usegamma += 1; if (gs.ui.usegamma > 4) { gs.ui.usegamma = 0; }
        scr.gamma = gs.ui.usegamma;
        gs.players[local_player()].message = TXT_GAMMA_0 + gs.ui.usegamma;
        scr.palette = 0;
        return true;
      }
      case 27: { m_start_control_panel(); ui_snd(SFX_SWTCHN); return true; }
      default: { return false; }
    }
  }
  // keys in a menu
  let m = gs.ui.menu_cur; let n = menu_numitems(m);
  switch (ch) {
    case 0xaf: {
      for (var g = 0; g < 16; g++) {
        if (gs.ui.item_on + 1 > n - 1) { gs.ui.item_on = 0; } else { gs.ui.item_on += 1; }
        ui_snd(SFX_PSTOP);
        if (item_status(m, gs.ui.item_on) != -1) { break; }
      }
      return true;
    }
    case 0xad: {
      for (var g = 0; g < 16; g++) {
        if (gs.ui.item_on == 0) { gs.ui.item_on = n - 1; } else { gs.ui.item_on -= 1; }
        ui_snd(SFX_PSTOP);
        if (item_status(m, gs.ui.item_on) != -1) { break; }
      }
      return true;
    }
    case 0xac, 0xae: {
      if (item_status(m, gs.ui.item_on) == 2) { ui_snd(SFX_STNMOV); m_slider(m, gs.ui.item_on, ch == 0xae); }
      return true;
    }
    case 13: {
      let st = item_status(m, gs.ui.item_on);
      if (st > 0) {
        gs.ui.last_on[m] = gs.ui.item_on;
        if (st == 2) { m_slider(m, gs.ui.item_on, true); ui_snd(SFX_STNMOV); }
        else { m_choose(m, gs.ui.item_on); ui_snd(SFX_PISTOL); }
      }
      return true;
    }
    case 27: { gs.ui.last_on[m] = gs.ui.item_on; m_clear_menus(); ui_snd(SFX_SWTCHX); return true; }
    case 127: {
      gs.ui.last_on[m] = gs.ui.item_on;
      let p = menu_prev(m);
      if (p >= 0) { gs.ui.menu_cur = p; gs.ui.item_on = gs.ui.last_on[p]; ui_snd(SFX_SWTCHN); }
      return true;
    }
    default: {
      for (var i = gs.ui.item_on + 1; i < n; i++) { if (item_letter(m, i) == ch) { gs.ui.item_on = i; ui_snd(SFX_PSTOP); return true; } }
      for (var i = 0; i <= gs.ui.item_on; i++) { if (item_letter(m, i) == ch) { gs.ui.item_on = i; ui_snd(SFX_PSTOP); return true; } }
    }
  }
  return false;
}

// ---------------------------------------------------------------- messages and chat (spec 10 §2.3, §2.4)
fn hu_queue_chat_char(c: i32) {
  if (((gs.ui.chatq_head + 1) & 127) == gs.ui.chatq_tail) { gs.players[local_player()].message = TXT_CHAT_UNSENT; }
  else { gs.ui.chatq[gs.ui.chatq_head] = c; gs.ui.chatq_head = (gs.ui.chatq_head + 1) & 127; }
}
fn hu_dequeue_chat_char() -> i32 {
  if (gs.ui.chatq_head != gs.ui.chatq_tail) {
    let c = gs.ui.chatq[gs.ui.chatq_tail]; gs.ui.chatq_tail = (gs.ui.chatq_tail + 1) & 127; return c;
  }
  return 0;
}
fn shift_xform(c: i32) -> i32 {
  switch (c) {
    case 39: { return 34; } case 44: { return 60; } case 45: { return 95; } case 46: { return 62; } case 47: { return 63; }
    case 92: { return 33; } case 49: { return 33; } case 50: { return 64; } case 51: { return 35; } case 52: { return 36; }
    case 53: { return 37; } case 54: { return 94; } case 55: { return 38; } case 56: { return 42; } case 57: { return 40; }
    case 48: { return 41; } case 59: { return 58; } case 61: { return 43; } case 96: { return 39; }
    default: {}
  }
  return c;
}
fn hu_extra_msg(t: i32) {
  gs.ui.hu_extralen = 0;
  for (var i = 0; i < min(text_len(t), 96); i++) { gs.ui.hu_extra[i] = text_char(t, i); gs.ui.hu_extralen = i + 1; }
  gs.players[local_player()].message = MSGU_EXTRA;
}
fn hu_open_chat(dest: i32) { gs.ui.chat_on = 1; gs.ui.chat_len = 0; hu_queue_chat_char(dest); }
fn hu_responder(ev: vec4<i32>) -> bool {
  if (ev.y == 0xb6) { gs.ui.shiftdown = select(0, 1, ev.x == 0); return false; }
  if (ev.y == 0xb8) { gs.ui.altdown = select(0, 1, ev.x == 0); return false; }
  if (ev.x != 0) { return false; }
  let me = local_player();
  if (gs.ui.chat_on == 0) {
    if (ev.y == K_ENTER) { gs.ui.message_on = 1; gs.ui.message_counter = 140; return true; }
    if (gs.g.netgame != 0 && ev.y == 116) { hu_open_chat(5); return true; }
    if (gs.g.netgame != 0) {
      var np = 0; for (var i = 0; i < 4; i++) { np += gs.g.playeringame[i]; }
      if (np > 2) {
        var keys = array<i32, 4>(103, 105, 98, 114);
        for (var i = 0; i < 4; i++) {
          if (ev.y == keys[i]) {
            if (gs.g.playeringame[i] != 0 && i != me) { hu_open_chat(i + 1); return true; }
            if (i == me) {
              gs.ui.num_nobrainers += 1;
              let k = gs.ui.num_nobrainers;
              var t = TXT_CHAT_TO_YOURSELF_5;
              if (k < 3) { t = TXT_CHAT_TO_YOURSELF_1; } else if (k < 6) { t = TXT_CHAT_TO_YOURSELF_2; }
              else if (k < 9) { t = TXT_CHAT_TO_YOURSELF_3; } else if (k < 32) { t = TXT_CHAT_TO_YOURSELF_4; }
              hu_extra_msg(t);
            }
            return false;
          }
        }
      }
    }
    return false;
  }
  var c = ev.y;
  if (gs.ui.altdown != 0) {
    let d = c - 48;
    if (d < 0 || d > 9) { return false; }
    let t = TXT_CHAT_MACRO_0 + d;
    hu_queue_chat_char(K_ENTER);
    for (var i = 0; i < min(text_len(t), 96); i++) { hu_queue_chat_char(text_char(t, i)); }
    hu_queue_chat_char(K_ENTER);
    gs.ui.chat_on = 0;
    hu_extra_msg(t);
    return true;
  }
  if (gs.ui.shiftdown != 0 || (c >= 97 && c <= 122)) { c = shift_xform(c); if (c >= 97 && c <= 122) { c -= 32; } }
  var eat = false;
  if (c >= 32 && c <= 95) { if (gs.ui.chat_len < 80) { gs.ui.chat_line[gs.ui.chat_len] = c; gs.ui.chat_len += 1; } eat = true; }
  else if (c == K_BACK) { if (gs.ui.chat_len > 0) { gs.ui.chat_len -= 1; } eat = true; }
  else if (c == K_ENTER) { eat = true; }
  if (eat) { hu_queue_chat_char(c); }
  if (c == K_ENTER) {
    gs.ui.chat_on = 0;
    if (gs.ui.chat_len != 0) {
      gs.ui.hu_extralen = 0;
      for (var i = 0; i < gs.ui.chat_len; i++) { gs.ui.hu_extra[i] = gs.ui.chat_line[i]; gs.ui.hu_extralen = i + 1; }
      gs.players[me].message = MSGU_EXTRA;
    }
  } else if (c == K_ESC) { gs.ui.chat_on = 0; }
  return eat;
}

// ---------------------------------------------------------------- automap keys (spec 10 §3.2, §3.3)
fn am_start() {
  if (gs.ui.am_stopped == 0) { gs.ui.am_feed += 1; }   // AM_Stop of a map closed by a new game
  gs.ui.am_stopped = 0;
  if (gs.ui.am_lastlevel != gs.g.gamemap || gs.ui.am_lastepisode != gs.g.gameepisode) {
    // level init: marks, limits, scale
    for (var i = 0; i < 10; i++) { gs.ui.marks_x[i] = -1; }
    gs.ui.markpointnum = 0;
    var minx = MAXINT; var miny = MAXINT; var maxx = -MAXINT; var maxy = -MAXINT;
    for (var i = 0; i < min(lvl.numverts, MAXVERTS); i++) {
      let v = lvl.verts[i];
      if (v.x < minx) { minx = v.x; } else if (v.x > maxx) { maxx = v.x; }
      if (v.y < miny) { miny = v.y; } else if (v.y > maxy) { maxy = v.y; }
    }
    gs.ui.am_min_x = minx; gs.ui.am_min_y = miny; gs.ui.am_max_x = maxx; gs.ui.am_max_y = maxy;
    let a = fixdiv(320 << 16u, maxx - minx); let b = fixdiv(168 << 16u, maxy - miny);
    gs.ui.min_scale_mtof = select(b, a, a < b);
    gs.ui.max_scale_mtof = fixdiv(168 << 16u, 32 * FRACUNIT);
    gs.ui.scale_mtof = fixdiv(gs.ui.min_scale_mtof, 45875);
    if (gs.ui.scale_mtof > gs.ui.max_scale_mtof) { gs.ui.scale_mtof = gs.ui.min_scale_mtof; }
    gs.ui.scale_ftom = fixdiv(FRACUNIT, gs.ui.scale_mtof);
    gs.ui.am_lastlevel = gs.g.gamemap; gs.ui.am_lastepisode = gs.g.gameepisode;
  }
  // variables
  gs.ui.automapactive = 1;
  gs.ui.oldloc_x = MAXINT;
  gs.ui.paninc_x = 0; gs.ui.paninc_y = 0; gs.ui.ftom_zoommul = FRACUNIT; gs.ui.mtof_zoommul = FRACUNIT;
  gs.ui.m_w = ftom(320); gs.ui.m_h = ftom(168);
  var pn = local_player();
  if (gs.g.playeringame[pn] == 0) { for (var i = 0; i < 4; i++) { if (gs.g.playeringame[i] != 0) { pn = i; break; } } }
  gs.ui.am_plr = pn;
  let mo = gs.players[pn].mo;
  if (mo >= 0) { gs.ui.m_x = gs.mobjs[mo].x - gs.ui.m_w / 2; gs.ui.m_y = gs.mobjs[mo].y - gs.ui.m_h / 2; }
  if (gs.ui.m_x + gs.ui.m_w / 2 > gs.ui.am_max_x) { gs.ui.m_x = gs.ui.am_max_x - gs.ui.m_w / 2; }
  else if (gs.ui.m_x + gs.ui.m_w / 2 < gs.ui.am_min_x) { gs.ui.m_x = gs.ui.am_min_x - gs.ui.m_w / 2; }
  if (gs.ui.m_y + gs.ui.m_h / 2 > gs.ui.am_max_y) { gs.ui.m_y = gs.ui.am_max_y - gs.ui.m_h / 2; }
  else if (gs.ui.m_y + gs.ui.m_h / 2 < gs.ui.am_min_y) { gs.ui.m_y = gs.ui.am_min_y - gs.ui.m_h / 2; }
  gs.ui.m_x2 = gs.ui.m_x + gs.ui.m_w; gs.ui.m_y2 = gs.ui.m_y + gs.ui.m_h;
  gs.ui.old_m_x = gs.ui.m_x; gs.ui.old_m_y = gs.ui.m_y; gs.ui.old_m_w = gs.ui.m_w; gs.ui.old_m_h = gs.ui.m_h;
  gs.ui.st_firsttime = 1;
}
fn am_cheat(key: i32) -> bool {
  let n = cheat_len(16);
  if (n <= 0) { return false; }
  var k = key; if (k >= 65 && k <= 90) { k += 32; }
  if (k == cheat_char(16, gs.ui.am_cheatpos)) { gs.ui.am_cheatpos += 1; } else { gs.ui.am_cheatpos = 0; }
  if (gs.ui.am_cheatpos >= n) { gs.ui.am_cheatpos = 0; return true; }
  return false;
}
fn am_responder(ev: vec4<i32>) -> bool {
  var rc = false;
  let me = gs.ui.am_plr;
  if (gs.ui.automapactive == 0) {
    if (ev.x == 0 && ev.y == 9) { am_start(); gs.g.viewactive = 0; rc = true; }
    return rc;
  }
  if (ev.x == 0) {
    rc = true;
    let inc = ftom(4);
    switch (ev.y) {
      case 0xae: { if (gs.ui.am_follow == 0) { gs.ui.paninc_x = inc; } else { rc = false; } }
      case 0xac: { if (gs.ui.am_follow == 0) { gs.ui.paninc_x = -inc; } else { rc = false; } }
      case 0xad: { if (gs.ui.am_follow == 0) { gs.ui.paninc_y = inc; } else { rc = false; } }
      case 0xaf: { if (gs.ui.am_follow == 0) { gs.ui.paninc_y = -inc; } else { rc = false; } }
      case 0x2d: { gs.ui.mtof_zoommul = 64250; gs.ui.ftom_zoommul = 66846; }
      case 0x3d: { gs.ui.mtof_zoommul = 66846; gs.ui.ftom_zoommul = 64250; }
      case 9: { gs.ui.am_bigstate = 0; gs.g.viewactive = 1; am_close(true); }
      case 48: {
        gs.ui.am_bigstate = 1 - gs.ui.am_bigstate;
        if (gs.ui.am_bigstate != 0) {
          gs.ui.old_m_x = gs.ui.m_x; gs.ui.old_m_y = gs.ui.m_y; gs.ui.old_m_w = gs.ui.m_w; gs.ui.old_m_h = gs.ui.m_h;
          gs.ui.scale_mtof = gs.ui.min_scale_mtof; gs.ui.scale_ftom = fixdiv(FRACUNIT, gs.ui.scale_mtof);
          am_activate_new_scale();
        } else {
          gs.ui.m_w = gs.ui.old_m_w; gs.ui.m_h = gs.ui.old_m_h;
          let mo = gs.players[me].mo;
          if (gs.ui.am_follow == 0 || mo < 0) { gs.ui.m_x = gs.ui.old_m_x; gs.ui.m_y = gs.ui.old_m_y; }
          else { gs.ui.m_x = gs.mobjs[mo].x - gs.ui.m_w / 2; gs.ui.m_y = gs.mobjs[mo].y - gs.ui.m_h / 2; }
          gs.ui.m_x2 = gs.ui.m_x + gs.ui.m_w; gs.ui.m_y2 = gs.ui.m_y + gs.ui.m_h;
          gs.ui.scale_mtof = fixdiv(320 << 16u, gs.ui.m_w); gs.ui.scale_ftom = fixdiv(FRACUNIT, gs.ui.scale_mtof);
        }
      }
      case 102: {
        gs.ui.am_follow = 1 - gs.ui.am_follow; gs.ui.oldloc_x = MAXINT;
        gs.players[local_player()].message = select(TXT_FOLLOW_MODE_OFF, TXT_FOLLOW_MODE_ON, gs.ui.am_follow != 0);
      }
      case 103: {
        gs.ui.am_grid = 1 - gs.ui.am_grid;
        gs.players[local_player()].message = select(TXT_GRID_OFF, TXT_GRID_ON, gs.ui.am_grid != 0);
      }
      case 109: {
        gs.players[local_player()].message = MSGU_MARK; gs.players[local_player()].msgarg[0] = gs.ui.markpointnum;
        gs.ui.marks_x[gs.ui.markpointnum] = gs.ui.m_x + gs.ui.m_w / 2; gs.ui.marks_y[gs.ui.markpointnum] = gs.ui.m_y + gs.ui.m_h / 2;
        gs.ui.markpointnum = (gs.ui.markpointnum + 1) % 10;
      }
      case 99: {
        for (var i = 0; i < 10; i++) { gs.ui.marks_x[i] = -1; }
        gs.ui.markpointnum = 0;
        gs.players[local_player()].message = TXT_MARKS_CLEARED;
      }
      default: { rc = false; }
    }
    if (gs.g.deathmatch == 0 && am_cheat(ev.y)) { rc = false; gs.ui.am_cheating = (gs.ui.am_cheating + 1) % 3; }
  } else if (ev.x == 1) {
    rc = false;
    switch (ev.y) {
      case 0xae, 0xac: { if (gs.ui.am_follow == 0) { gs.ui.paninc_x = 0; } }
      case 0xad, 0xaf: { if (gs.ui.am_follow == 0) { gs.ui.paninc_y = 0; } }
      case 0x2d, 0x3d: { gs.ui.mtof_zoommul = FRACUNIT; gs.ui.ftom_zoommul = FRACUNIT; }
      default: {}
    }
  }
  return rc;
}

// ---------------------------------------------------------------- the cast (spec 10 §6.3 Keys)
fn f_responder(ev: vec4<i32>) -> bool {
  if (gs.ui.f_stage != 2) { return false; }
  if (ev.x != 0) { return false; }
  if (gs.ui.cast_death != 0) { return true; }
  let t = cast_type_in(gs.ui.cast_num);
  gs.ui.cast_death = 1;
  gs.ui.cast_state = mi(t, MI_DEATHSTATE);
  gs.ui.cast_tics = st_tics(gs.ui.cast_state);
  gs.ui.cast_frames = 0; gs.ui.cast_attacking = 0;
  if (mi(t, MI_DEATHSOUND) != 0) { s_start(-1, mi(t, MI_DEATHSOUND)); }
  return true;
}
fn cast_type_in(n: i32) -> i32 {
  var t = array<i32, 17>(MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, MT_HELL_KNIGHT,
    MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER);
  return t[clamp(n, 0, 16)];
}
