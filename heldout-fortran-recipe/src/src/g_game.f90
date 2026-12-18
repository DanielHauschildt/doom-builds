! Game flow (chapter 01), recordings (chapter 12), intermission and finale logic (chapter 10 sections 5, 6),
! status bar face and messages (chapter 10 sections 1.4, 2.2).
module g_game
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use m_sound
  use p_sim
  use am_map
  implicit none

  integer, parameter :: GS_LEVEL = 0, GS_INTERMISSION = 1, GS_FINALE = 2, GS_DEMOSCREEN = 3
  integer, parameter :: GA_NOTHING = 0, GA_LOADLEVEL = 1, GA_NEWGAME = 2, GA_LOADGAME = 3, GA_SAVEGAME = 4, &
       GA_PLAYDEMO = 5, GA_COMPLETED = 6, GA_VICTORY = 7, GA_WORLDDONE = 8, GA_SCREENSHOT = 9

  integer :: gamestate = GS_DEMOSCREEN, gameaction = GA_NOTHING
  integer :: d_skill = 2, d_episode = 1, d_map = 1
  logical :: usergame = .false., singledemo = .false., timingdemo = .false., nodrawers = .false.
  logical :: netdemo = .false., solonet = .false.
  logical :: is_ultimate_titles = .false.
  ! recording
  integer(int8), allocatable :: demobuf(:)
  integer :: demo_p = 0, demoend = 0
  character(len=:), allocatable :: demoname, defdemoname
  integer :: maxdemo_kb = 128
  integer :: recorded_rest = 0
  integer(int64) :: timedemo_start = 0
  ! title loop
  logical :: advancedemo = .false.
  integer :: demosequence = -1, pagetic = 0
  character(len=8) :: pagename = 'TITLEPIC'
  ! level completion info for the intermission
  integer :: wm_epsd = 0, wm_last = 0, wm_next = 0, wm_pnum = 0
  logical :: wm_didsecret = .false.
  integer :: wm_maxkills = 0, wm_maxitems = 0, wm_maxsecret = 0, wm_partime = 0
  logical :: wm_in(0:3) = .false.
  integer :: wm_skills(0:3) = 0, wm_sitems(0:3) = 0, wm_ssecret(0:3) = 0, wm_stime(0:3) = 0, wm_frags(0:3, 0:3) = 0
  ! turbo warning
  logical :: turbo_mark(0:3) = .false.
  ! save and load
  integer :: savegameslot = 0, loadslot = 0
  character(len=24) :: savedescription = ' '
  character(len=:), allocatable :: savedir
  ! input
  logical :: gamekeydown(0:255) = .false.
  integer :: turnheld = 0
  logical :: sendpause = .false., sendsave = .false.
  integer :: mousex = 0, mousey = 0
  logical :: mousebuttons(0:2) = .false.
  integer :: turbo_scale = 100
  integer :: forwardmove(0:1) = [25, 50], sidemove(0:1) = [24, 40]
  integer, parameter :: angleturn(0:2) = [640, 1280, 320]
  integer :: next_weapon_req = 0
  integer :: gametic_dup = 1
  integer :: chat_queue(0:127) = 0
  integer :: chatq_head = 0, chatq_tail = 0
  ! keys (codes of the platform layer: ASCII for printable keys, others above 127)
  integer, parameter :: KEY_RIGHTARROW = 174, KEY_LEFTARROW = 172, KEY_UPARROW = 173, KEY_DOWNARROW = 175, &
       KEY_ESCAPE = 27, KEY_ENTER = 13, KEY_TAB = 9, KEY_F1 = 187, KEY_F2 = 188, KEY_F3 = 189, KEY_F4 = 190, &
       KEY_F5 = 191, KEY_F6 = 192, KEY_F7 = 193, KEY_F8 = 194, KEY_F9 = 195, KEY_F10 = 196, KEY_F11 = 215, &
       KEY_F12 = 216, KEY_BACKSPACE = 127, KEY_PAUSE = 255, KEY_EQUALS = 61, KEY_MINUS = 45, KEY_RSHIFT = 182, &
       KEY_RCTRL = 157, KEY_RALT = 184, KEY_HOME = 199, KEY_END = 207, KEY_PGUP = 201, KEY_PGDN = 209, &
       KEY_INS = 210, KEY_DEL = 211
  integer :: kb_right = KEY_RIGHTARROW, kb_left = KEY_LEFTARROW, kb_up = KEY_UPARROW, kb_down = KEY_DOWNARROW
  integer :: kb_strafeleft = 44, kb_straferight = 46, kb_fire = KEY_RCTRL, kb_use = 32, kb_strafe = KEY_RALT
  integer :: kb_speed = KEY_RSHIFT, kb_pause = KEY_PAUSE, kb_spy = KEY_F12, kb_demo_quit = 113
  integer :: kb_weapon(8) = [49, 50, 51, 52, 53, 54, 55, 56]
  integer :: kb_prevweapon = 0, kb_nextweapon = 0
  integer :: joyb_speed = 2
  ! intermission (chapter 10 section 5)
  integer, parameter :: WI_STATCOUNT = 0, WI_SHOWNEXTLOC = 1, WI_NOSTATE = 2
  integer :: wi_state = WI_STATCOUNT, wi_bcnt = 0
  logical :: wi_accel = .false.
  integer :: sp_state = 0, ng_state = 0, dm_state = 0, cnt_pause = 0, wi_cnt = 0
  integer :: cnt_kills(0:3) = 0, cnt_items(0:3) = 0, cnt_secret(0:3) = 0, cnt_frags(0:3) = 0
  integer :: cnt_time = 0, cnt_par = 0
  logical :: snl_pointeron = .false.
  integer :: dofrags = 0
  integer :: dm_frags(0:3, 0:3) = 0, dm_totals(0:3) = 0
  integer :: wa_ctr(0:9) = -1, wa_nexttic(0:9) = 0
  integer, parameter :: WA_COUNT(3) = [10, 9, 6]
  ! finale (chapter 10 section 6)
  integer :: finalestage = 0, finalecount = 0
  character(len=:), allocatable :: finaletext
  character(len=8) :: finaleflat = ' '
  integer :: castnum = 0, caststate = 0, casttics = 0, castframes = 0
  logical :: castdeath = .false., castonmelee = .false., castattacking = .false.
  integer, parameter :: NUMCAST = 17
  integer :: cast_type(NUMCAST)
  character(len=24), parameter :: cast_key(NUMCAST) = [character(len=24) :: 'cast zombieman', 'cast shotgun guy', &
       'cast chaingunner', 'cast imp', 'cast demon', 'cast lost soul', 'cast cacodemon', 'cast hell knight', &
       'cast baron', 'cast arachnotron', 'cast pain elemental', 'cast revenant', 'cast mancubus', 'cast arch-vile', &
       'cast spider mastermind', 'cast cyberdemon', 'cast player']
  ! status bar face (chapter 10 section 1.4)
  integer, parameter :: FACE_STRAIGHT = 0, FACE_TURNA = 1, FACE_TURNB = 2, FACE_OUCH = 3, FACE_GRIN = 4, &
       FACE_RAGE = 5, FACE_GOD = 6, FACE_DEAD = 7
  integer :: face_kind = FACE_STRAIGHT, face_pain = 0, face_num = 0
  integer :: st_facecount = 0, st_rank = 0, st_firecount = -1, st_oldhealth = -1
  logical :: st_oldweapons(0:8) = .false.
  logical :: st_fullredraw = .true.
  ! messages (chapter 10 section 2.2)
  character(len=:), allocatable :: hu_text, hu_lastmessage
  logical :: hu_on = .false., hu_protected = .false., hu_priority = .false.
  integer :: hu_counter = 0
  logical :: show_messages = .true.
  logical :: hu_have_waiting = .false.
  character(len=:), allocatable :: hu_waiting
  ! screen
  logical :: wipe_request = .false.
  logical :: quit_requested = .false.
  logical :: demo_quit_key = .false.
  ! for the face background: player number at program start
  integer :: startup_consoleplayer = 0
  type(ticcmd_t) :: netcmds(0:3)
  logical :: trace = .false.
  integer :: tr_stuck(0:3) = 0, tr_moving(0:3) = 0, tr_lasthealth(0:3) = 0
  integer(int32) :: tr_lx(0:3) = 0, tr_ly(0:3) = 0
contains

  ! ------------------------------------------------------------------ helpers
  subroutine trace_tic()
    integer :: i, m
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      m = players(i)%mo
      if (m == 0) cycle
      if (players(i)%cmd%forwardmove /= 0 .and. players(i)%health > 0) then
        tr_moving(i) = tr_moving(i) + 1
        if (mo(m)%x == tr_lx(i) .and. mo(m)%y == tr_ly(i)) tr_stuck(i) = tr_stuck(i) + 1
      end if
      if (players(i)%health <= 0 .and. tr_lasthealth(i) > 0) then
        write(*, '(a,i0,a,i0,a,i0)') '  player ', i, ' died at gametic ', gametic, ' leveltime ', leveltime
      end if
      tr_lasthealth(i) = players(i)%health
      tr_lx(i) = mo(m)%x; tr_ly(i) = mo(m)%y
    end do
  end subroutine

  subroutine trace_state(what)
    character(len=*), intent(in) :: what
    integer :: i, m
    write(*, '(a,a,i0,a,i0,a,i0,a,i0,a,i0)') what, ': gametic ', gametic, ' state ', gamestate, ' E', gameepisode, &
      'M', gamemap, ' leveltime ', leveltime
    write(*, '(a,z8.8)') '  state hash ', state_hash()
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      m = players(i)%mo
      if (m /= 0) then
        write(*, '(a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0)') '  player ', i, ' health ', players(i)%health, &
          ' armor ', players(i)%armorpoints, ' kills ', players(i)%killcount, '/', totalkills, ' items ', &
          players(i)%itemcount, ' secrets ', players(i)%secretcount, ' x ', shifta(mo(m)%x, 16), ' y ', shifta(mo(m)%y, 16)
        write(*, '(a,i0,a,i0)') '    moving tics ', tr_moving(i), ' stuck ', tr_stuck(i)
      end if
    end do
  end subroutine

  ! own state hash (the spec defines none): FNV-1a over the game random index, level clock and every
  ! object in thinker order (position, momentum, angle, state, tics, health, flags) and each player's values
  integer(int64) function state_hash() result(h)
    integer :: t, m, i
    h = int(z'811C9DC5', int64)
    call mix(prndindex); call mix(leveltime); call mix(gamemap); call mix(gameepisode)
    t = th_head
    do while (t /= 0)
      if (.not. th_removed(t) .and. th_kind(t) == TK_MOBJ) then
        m = th_ref(t)
        call mix(mo(m)%x); call mix(mo(m)%y); call mix(mo(m)%z)
        call mix(mo(m)%momx); call mix(mo(m)%momy); call mix(mo(m)%momz); call mix(mo(m)%angle)
        call mix(mo(m)%state); call mix(mo(m)%tics); call mix(mo(m)%health); call mix(mo(m)%flags); call mix(mo(m)%type)
      end if
      t = th_next(t)
    end do
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      call mix(players(i)%health); call mix(players(i)%armorpoints); call mix(players(i)%readyweapon)
      call mix(players(i)%killcount); call mix(players(i)%itemcount); call mix(players(i)%secretcount)
      call mix(players(i)%ammo(0)); call mix(players(i)%ammo(1)); call mix(players(i)%ammo(2)); call mix(players(i)%ammo(3))
    end do
  contains
    subroutine mix(v)
      integer, intent(in) :: v
      integer :: b
      do b = 0, 3
        h = ieor(h, int(iand(shifta(v, 8 * b), 255), int64))
        h = iand(h * 16777619_int64, int(z'FFFFFFFF', int64))
      end do
    end subroutine
  end function

  function i2s(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write(b, '(i0)') i
    s = trim(b)
  end function

  logical function is_doom1()
    is_doom1 = gamemode /= ED_COMMERCIAL
  end function

  subroutine choose_level_music()
    integer :: n
    if (gamemode == ED_COMMERCIAL) then
      n = mus_index('runnin') + gamemap - 1
    else if (gameepisode < 4) then
      n = mus_index('e1m1') + (gameepisode - 1) * 9 + gamemap - 1
    else
      select case (gamemap)
      case (1); n = mus_index('e3m4')
      case (2); n = mus_index('e3m2')
      case (3); n = mus_index('e3m3')
      case (4); n = mus_index('e1m5')
      case (5); n = mus_index('e2m7')
      case (6); n = mus_index('e2m4')
      case (7); n = mus_index('e2m6')
      case (8); n = mus_index('e2m5')
      case default; n = mus_index('e1m9')
      end select
    end if
    call s_change_music(n, .true.)
  end subroutine

  ! ------------------------------------------------------------------ starting games (section 4)
  subroutine set_fast(skill)
    integer, intent(in) :: skill
    integer :: i
    if (fastparm .or. (skill == 4 .and. gameskill /= 4)) then
      do i = 477, 489
        st_tics(i) = shifta(st_tics(i), 1)
      end do
      mi_speed(MT_BARON_SHOT) = 20 * FRACUNIT
      mi_speed(MT_CACODEMON_SHOT) = 20 * FRACUNIT
      mi_speed(MT_IMP_SHOT) = 20 * FRACUNIT
    else if (skill /= 4 .and. gameskill == 4) then
      do i = 477, 489
        st_tics(i) = shiftl(st_tics(i), 1)
      end do
      mi_speed(MT_BARON_SHOT) = 15 * FRACUNIT
      mi_speed(MT_CACODEMON_SHOT) = 10 * FRACUNIT
      mi_speed(MT_IMP_SHOT) = 10 * FRACUNIT
    end if
  end subroutine

  subroutine g_init_new(skill0, episode0, map0)
    integer, intent(in) :: skill0, episode0, map0
    integer :: skill, episode, map, i
    skill = skill0; episode = episode0; map = map0
    if (paused) then
      paused = .false.
      mus_paused = .false.
    end if
    if (skill > 4) skill = 4
    if (gameversion >= GV_ULTIMATE) then
      if (episode == 0) episode = 4
    else
      if (episode < 1) episode = 1
      if (episode > 3) episode = 3
    end if
    if (episode > 1 .and. gamemode == ED_SHAREWARE) episode = 1
    if (map < 1) map = 1
    if (map > 9 .and. gamemode /= ED_COMMERCIAL) map = 9
    call clear_random()
    respawnmonsters = (skill == 4) .or. respawnparm
    call set_fast(skill)
    do i = 0, 3
      players(i)%playerstate = PST_REBORN
    end do
    usergame = .true.
    paused = .false.
    demoplayback = .false.
    automapactive = .false.
    if (am_isopen) am_closed_by_game = .true.
    viewactive = .true.
    gameepisode = episode
    gamemap = map
    gameskill = skill
    if (gamemode == ED_COMMERCIAL) then
      if (gamemap < 12) then
        skytexture = texture_num('SKY1')
      else if (gamemap < 21) then
        skytexture = texture_num('SKY2')
      else
        skytexture = texture_num('SKY3')
      end if
    else
      select case (gameepisode)
      case (2); skytexture = texture_num('SKY2')
      case (3); skytexture = texture_num('SKY3')
      case (4); skytexture = texture_num('SKY4')
      case default; skytexture = texture_num('SKY1')
      end select
    end if
    call g_do_load_level()
  end subroutine

  subroutine g_do_load_level()
    integer :: i
    if (gameversion == GV_FINAL2 .or. gameversion == GV_CHEX) then
      if (gamemode == ED_COMMERCIAL) then
        if (gamemap < 12) then
          skytexture = texture_num('SKY1')
        else if (gamemap < 21) then
          skytexture = texture_num('SKY2')
        else
          skytexture = texture_num('SKY3')
        end if
      end if
    end if
    gamestate = GS_LEVEL
    wipe_request = .true.
    do i = 0, 3
      if (playeringame(i) .and. players(i)%playerstate == PST_DEAD) players(i)%playerstate = PST_REBORN
      players(i)%frags = 0
    end do
    turbo_mark = .false.
    call setup_level(gameepisode, gamemap)
    displayplayer = consoleplayer
    gameaction = GA_NOTHING
    gamekeydown = .false.
    mousex = 0; mousey = 0
    mousebuttons = .false.
    sendpause = .false.; sendsave = .false.
    paused = .false.
  end subroutine

  subroutine g_defered_init_new(skill, episode, map)
    integer, intent(in) :: skill, episode, map
    d_skill = skill; d_episode = episode; d_map = map
    gameaction = GA_NEWGAME
  end subroutine

  subroutine g_do_new_game()
    demoplayback = .false.
    netdemo = .false.
    netgame = .false.
    deathmatch = 0
    playeringame(1:3) = .false.
    respawnparm = .false.
    fastparm = .false.
    nomonsters = .false.
    consoleplayer = 0
    call g_init_new(d_skill, d_episode, d_map)
    gameaction = GA_NOTHING
  end subroutine

  ! ------------------------------------------------------------------ exits (section 6)
  subroutine g_exit_level()
    secretexit = .false.
    gameaction = GA_COMPLETED
  end subroutine

  subroutine g_secret_exit_level()
    if (gamemode == ED_COMMERCIAL .and. check_num_for_name('MAP31') < 0) then
      secretexit = .false.
    else
      secretexit = .true.
    end if
    gameaction = GA_COMPLETED
  end subroutine

  integer function par_time(ep, map)
    integer, intent(in) :: ep, map
    integer, parameter :: PARS(9, 3) = reshape([30, 75, 120, 90, 165, 180, 180, 30, 165, &
         90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135], [9, 3])
    integer, parameter :: CPARS(32) = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, &
         150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30]
    integer :: idx
    if (gamemode == ED_COMMERCIAL) then
      idx = map
    else if (ep >= 1 .and. ep <= 3) then
      par_time = 35 * PARS(max(1, min(9, map)), ep)
      return
    else
      idx = map + 1
    end if
    if (idx >= 1 .and. idx <= 32) then
      par_time = 35 * CPARS(idx)
    else if (idx == 33) then
      par_time = -168538955
    else
      par_time = 0
    end if
  end function

  subroutine g_do_completed()
    integer :: i
    gameaction = GA_NOTHING
    if (trace) call trace_state('completed')
    do i = 0, 3
      if (playeringame(i)) then
        players(i)%powers = 0
        players(i)%cards = .false.
        if (players(i)%mo /= 0) mo(players(i)%mo)%flags = iand(mo(players(i)%mo)%flags, not(MF_SHADOWED))
        players(i)%extralight = 0
        players(i)%fixedcolormap = 0
        players(i)%damagecount = 0
        players(i)%bonuscount = 0
      end if
    end do
    automapactive = .false.
    if (gamemode /= ED_COMMERCIAL) then
      if (gamemap == 8 .or. (gameversion == GV_CHEX .and. gamemap == 5)) then
        gameaction = GA_VICTORY
        return
      end if
      if (gamemap == 9) then
        do i = 0, 3
          players(i)%didsecret = .true.
        end do
      end if
    end if
    wm_didsecret = players(consoleplayer)%didsecret
    wm_epsd = gameepisode - 1
    wm_last = gamemap - 1
    if (gamemode == ED_COMMERCIAL) then
      if (secretexit) then
        select case (gamemap)
        case (15); wm_next = 30
        case (31); wm_next = 31
        end select
      else
        select case (gamemap)
        case (31, 32); wm_next = 15
        case default; wm_next = gamemap
        end select
      end if
    else
      if (secretexit) then
        wm_next = 8
      else if (gamemap == 9) then
        select case (gameepisode)
        case (1); wm_next = 3
        case (2); wm_next = 5
        case (3); wm_next = 6
        case (4); wm_next = 2
        end select
      else
        wm_next = gamemap
      end if
    end if
    wm_maxkills = totalkills
    wm_maxitems = totalitems
    wm_maxsecret = totalsecret
    wm_partime = par_time(gameepisode, gamemap)
    wm_pnum = consoleplayer
    do i = 0, 3
      wm_in(i) = playeringame(i)
      wm_skills(i) = players(i)%killcount
      wm_sitems(i) = players(i)%itemcount
      wm_ssecret(i) = players(i)%secretcount
      wm_stime(i) = leveltime
      wm_frags(:, i) = players(i)%frags
    end do
    gamestate = GS_INTERMISSION
    viewactive = .false.
    automapactive = .false.
    call wi_start()
  end subroutine

  subroutine g_world_done()
    gameaction = GA_WORLDDONE
    if (secretexit) players(consoleplayer)%didsecret = .true.
    if (gamemode == ED_COMMERCIAL) then
      select case (gamemap)
      case (15, 31)
        if (secretexit) call f_start_finale()
      case (6, 11, 20, 30)
        call f_start_finale()
      end select
    end if
  end subroutine

  subroutine g_do_world_done()
    gamestate = GS_LEVEL
    gamemap = wm_next + 1
    call g_do_load_level()
    gameaction = GA_NOTHING
    viewactive = .true.
  end subroutine

  ! ------------------------------------------------------------------ the tic (section 3)
  subroutine g_ticker()
    external :: take_screenshot
    integer :: i, buf
    ! rebirths
    do i = 0, 3
      if (playeringame(i) .and. players(i)%playerstate == PST_REBORN) call g_do_reborn(i)
    end do
    ! pending changes
    do while (gameaction /= GA_NOTHING)
      select case (gameaction)
      case (GA_LOADLEVEL); call g_do_load_level()
      case (GA_NEWGAME); call g_do_new_game()
      case (GA_LOADGAME); call g_do_load_game()
      case (GA_SAVEGAME); call g_do_save_game()
      case (GA_PLAYDEMO); call g_do_play_demo()
      case (GA_COMPLETED); call g_do_completed()
      case (GA_VICTORY); call f_start_finale()
      case (GA_WORLDDONE); call g_do_world_done()
      case (GA_SCREENSHOT)
        call take_screenshot()
        call set_message(consoleplayer, 'screenshot')
        gameaction = GA_NOTHING
      case default
        gameaction = GA_NOTHING
      end select
    end do
    ! commands
    buf = 0
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      players(i)%cmd = netcmds(i)
      if (demoplayback) call g_read_demo_ticcmd(i)
      if (demorecording) call g_write_demo_ticcmd(i)
      if (.not. playeringame(i)) cycle
      if (players(i)%cmd%forwardmove > 50) turbo_mark(i) = .true.
      if (iand(gametic, 31) == 0 .and. iand(shifta(gametic, 5), 3) == i .and. turbo_mark(i)) then
        call set_turbo_message(i)
        turbo_mark(i) = .false.
      end if
    end do
    ! pause and save buttons
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_SPECIAL) /= 0) then
        select case (iand(players(i)%cmd%buttons, BT_SPECIALMASK))
        case (BTS_PAUSE)
          paused = .not. paused
          mus_paused = paused
        case (BTS_SAVEGAME)
          if (len_trim(savedescription) == 0) savedescription = 'NET GAME'
          savegameslot = shifta(iand(players(i)%cmd%buttons, BTS_SAVEMASK), BTS_SAVESHIFT)
          gameaction = GA_SAVEGAME
        end select
      end if
    end do
    ! the phase
    select case (gamestate)
    case (GS_LEVEL)
      call p_ticker()
      if (trace) call trace_tic()
      call st_ticker()
      call am_ticker()
      call hu_ticker()
    case (GS_INTERMISSION)
      call wi_ticker()
    case (GS_FINALE)
      call f_ticker()
    case (GS_DEMOSCREEN)
      call d_page_ticker()
    end select
  end subroutine

  subroutine set_turbo_message(i)
    integer, intent(in) :: i
    character(len=:), allocatable :: t, nm
    integer :: k
    select case (i)
    case (0); nm = txt('chat player 0')
    case (1); nm = txt('chat player 1')
    case (2); nm = txt('chat player 2')
    case default; nm = txt('chat player 3')
    end select
    t = txt('turbo')
    k = index(t, '%s')
    if (k > 0) t = t(1:k-1) // nm // t(k+2:)
    players(consoleplayer)%message = t
    players(consoleplayer)%hasmessage = .true.
  end subroutine

  subroutine p_ticker()
    integer :: i
    if (paused) return
    if (.not. netgame .and. menuactive .and. .not. demoplayback .and. players(consoleplayer)%viewz /= 1) return
    do i = 0, 3
      if (playeringame(i)) call player_think(i)
    end do
    call run_thinkers()
    call update_specials()
    call respawn_specials()
    leveltime = leveltime + 1
  end subroutine

  subroutine g_do_reborn(pn)
    integer, intent(in) :: pn
    if (.not. netgame) then
      gameaction = GA_LOADLEVEL
    else
      call do_reborn_net(pn)
    end if
  end subroutine

  ! ------------------------------------------------------------------ commands (section 2.5)
  subroutine g_build_ticcmd(cmd)
    type(ticcmd_t), intent(out) :: cmd
    logical :: strafe, run
    integer :: speed, tspeed, forward, side, i, w
    integer, parameter :: MAXPLMOVE_BASE = 50
    integer :: maxplmove
    cmd = ticcmd_t()
    strafe = gamekeydown(kb_strafe) .or. mousebuttons(1)
    run = gamekeydown(kb_speed) .or. joyb_speed >= 20
    speed = merge(1, 0, run)
    forward = 0; side = 0
    if (gamekeydown(kb_right) .or. gamekeydown(kb_left)) then
      turnheld = turnheld + gametic_dup
    else
      turnheld = 0
    end if
    if (turnheld < 6) then
      tspeed = 2
    else
      tspeed = speed
    end if
    if (strafe) then
      if (gamekeydown(kb_right)) side = side + sidemove(speed)
      if (gamekeydown(kb_left)) side = side - sidemove(speed)
    else
      if (gamekeydown(kb_right)) cmd%angleturn = cmd%angleturn - angleturn(tspeed)
      if (gamekeydown(kb_left)) cmd%angleturn = cmd%angleturn + angleturn(tspeed)
    end if
    if (gamekeydown(kb_up)) forward = forward + forwardmove(speed)
    if (gamekeydown(kb_down)) forward = forward - forwardmove(speed)
    if (gamekeydown(kb_straferight)) side = side + sidemove(speed)
    if (gamekeydown(kb_strafeleft)) side = side - sidemove(speed)
    if (chatq_head /= chatq_tail) then
      cmd%chatchar = chat_queue(chatq_tail)
      chatq_tail = iand(chatq_tail + 1, 127)
    end if
    if (gamekeydown(kb_fire) .or. mousebuttons(0)) cmd%buttons = ior(cmd%buttons, BT_ATTACK)
    if (gamekeydown(kb_use)) cmd%buttons = ior(cmd%buttons, BT_USE)
    if (next_weapon_req /= 0 .and. gamestate == GS_LEVEL) then
      w = next_weapon(next_weapon_req)
      cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, shiftl(w, BT_WEAPONSHIFT)))
    else
      do i = 1, 8
        if (gamekeydown(kb_weapon(i))) then
          cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, shiftl(i - 1, BT_WEAPONSHIFT)))
          exit
        end if
      end do
    end if
    next_weapon_req = 0
    if (mousebuttons(2)) forward = forward + forwardmove(speed)
    forward = forward + mousey
    if (strafe) then
      side = side + mousex * 2
    else
      cmd%angleturn = cmd%angleturn - mousex * 8
    end if
    mousex = 0; mousey = 0
    maxplmove = forwardmove(1)
    forward = max(-maxplmove, min(maxplmove, forward))
    side = max(-maxplmove, min(maxplmove, side))
    cmd%forwardmove = s8(forward)
    cmd%sidemove = s8(side)
    cmd%angleturn = s16(cmd%angleturn)
    if (sendpause) then
      sendpause = .false.
      cmd%buttons = ior(BT_SPECIAL, BTS_PAUSE)
    end if
    if (sendsave) then
      sendsave = .false.
      cmd%buttons = ior(BT_SPECIAL, ior(BTS_SAVEGAME, shiftl(savegameslot, BTS_SAVESHIFT)))
    end if
    if (demorecording) then
      cmd%angleturn = s16(cmd%angleturn + recorded_rest)
      i = s16(iand(cmd%angleturn + 128, not(255)))
      recorded_rest = s16(cmd%angleturn - i)
      cmd%angleturn = i
    end if
  end subroutine

  integer function s8(v)
    integer, intent(in) :: v
    s8 = iand(v, 255)
    if (s8 >= 128) s8 = s8 - 256
  end function

  integer function next_weapon(dir)
    integer, intent(in) :: dir
    integer, parameter :: ORDER(0:8) = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, &
         WP_MISSILE, WP_PLASMA, WP_BFG]
    integer :: start, i, w, p
    p = consoleplayer
    if (players(p)%pendingweapon /= WP_NOCHANGE) then
      w = players(p)%pendingweapon
    else
      w = players(p)%readyweapon
    end if
    start = 0
    do i = 0, 8
      if (ORDER(i) == w) start = i
    end do
    i = start
    do
      i = modulo(i + dir, 9)
      if (i == start) exit
      if (weapon_selectable(ORDER(i))) exit
    end do
    w = ORDER(i)
    if (w == WP_CHAINSAW) w = WP_FIST
    if (w == WP_SUPERSHOTGUN) w = WP_SHOTGUN
    next_weapon = w
  contains
    logical function weapon_selectable(wp)
      integer, intent(in) :: wp
      weapon_selectable = players(p)%weaponowned(wp)
      if (wp == WP_SUPERSHOTGUN .and. gamemode /= ED_COMMERCIAL) weapon_selectable = .false.
      if ((wp == WP_PLASMA .or. wp == WP_BFG) .and. gamemode == ED_SHAREWARE) weapon_selectable = .false.
      if (wp == WP_FIST .and. players(p)%weaponowned(WP_CHAINSAW) .and. players(p)%powers(PW_STRENGTH) == 0) &
        weapon_selectable = .false.
    end function
  end function

  ! ------------------------------------------------------------------ recordings (chapter 12)
  subroutine g_read_demo_ticcmd(pn)
    integer, intent(in) :: pn
    integer :: b
    if (demo_p >= demoend) then
      call g_check_demo_status()
      return
    end if
    b = iand(int(demobuf(demo_p + 1)), 255)
    if (b == 128) then
      call g_check_demo_status()
      return
    end if
    if (demo_p + 4 > demoend) then
      call g_check_demo_status()
      return
    end if
    players(pn)%cmd%forwardmove = s8(b)
    players(pn)%cmd%sidemove = s8(int(demobuf(demo_p + 2)))
    players(pn)%cmd%angleturn = s16(shiftl(iand(int(demobuf(demo_p + 3)), 255), 8))
    players(pn)%cmd%buttons = iand(int(demobuf(demo_p + 4)), 255)
    demo_p = demo_p + 4
  end subroutine

  subroutine g_write_demo_ticcmd(pn)
    integer, intent(in) :: pn
    integer :: save_p
    if (demo_quit_key .or. gamekeydown(kb_demo_quit)) then
      call g_check_demo_status()
      return
    end if
    if (players(pn)%cmd%forwardmove == -128) then
      call g_check_demo_status()
      return
    end if
    if (demo_p > demoend - 16) then
      call g_check_demo_status()
      return
    end if
    save_p = demo_p
    demobuf(demo_p + 1) = int(s8(players(pn)%cmd%forwardmove), int8)
    demobuf(demo_p + 2) = int(s8(players(pn)%cmd%sidemove), int8)
    demobuf(demo_p + 3) = int(s8(shifta(players(pn)%cmd%angleturn + 128, 8)), int8)
    demobuf(demo_p + 4) = int(s8(players(pn)%cmd%buttons), int8)
    demo_p = demo_p + 4
    ! the player acts on what a later playback reads
    demo_p = save_p
    call g_read_demo_ticcmd(pn)
  end subroutine

  subroutine g_record_demo(name)
    character(len=*), intent(in) :: name
    usergame = .false.
    demoname = name // '.lmp'
    demoend = maxdemo_kb * 1024
    allocate(demobuf(demoend))
    demo_p = 0
    demorecording = .true.
  end subroutine

  subroutine g_begin_recording()
    integer :: i
    demo_p = 0
    if (gameversion == GV_12) then
      call put(gameskill); call put(gameepisode); call put(gamemap)
      do i = 0, 3
        call put(merge(1, 0, playeringame(i)))
      end do
    else
      call put(version_byte())
      call put(gameskill); call put(gameepisode); call put(gamemap); call put(deathmatch)
      call put(merge(1, 0, respawnparm)); call put(merge(1, 0, fastparm)); call put(merge(1, 0, nomonsters))
      call put(consoleplayer)
      do i = 0, 3
        call put(merge(1, 0, playeringame(i)))
      end do
    end if
  contains
    subroutine put(v)
      integer, intent(in) :: v
      demobuf(demo_p + 1) = int(s8(v), int8)
      demo_p = demo_p + 1
    end subroutine
  end subroutine

  integer function version_byte()
    select case (gameversion)
    case (GV_1666); version_byte = 106
    case (GV_17); version_byte = 107
    case (GV_18); version_byte = 108
    case default; version_byte = 109
    end select
  end function

  subroutine g_defered_play_demo(name)
    character(len=*), intent(in) :: name
    defdemoname = name
    gameaction = GA_PLAYDEMO
  end subroutine

  subroutine g_do_play_demo()
    integer :: lump, v, skill, episode, map, i, n
    gameaction = GA_NOTHING
    lump = get_num_for_name(defdemoname)
    if (allocated(demobuf)) deallocate(demobuf)
    call lump_data(lump, demobuf)
    demoend = size(demobuf)
    demo_p = 0
    v = byte_at(0)
    if (v >= 0 .and. v <= 4 .and. gameversion == GV_12) then
      skill = v; episode = byte_at(1); map = byte_at(2)
      deathmatch = 0; respawnparm = .false.; fastparm = .false.; nomonsters = .false.; consoleplayer = 0
      n = 3
    else
      if (v /= version_byte() .or. gameversion == GV_12 .and. v /= 109) then
        call fatal('Demo is from a different game version! (read ' // i2s(v) // ', should be ' // &
          i2s(version_byte()) // ')')
      end if
      skill = byte_at(1); episode = byte_at(2); map = byte_at(3)
      deathmatch = byte_at(4)
      respawnparm = byte_at(5) /= 0
      fastparm = byte_at(6) /= 0
      nomonsters = byte_at(7) /= 0
      consoleplayer = byte_at(8)
      n = 9
    end if
    do i = 0, 3
      playeringame(i) = byte_at(n + i) /= 0
    end do
    demo_p = n + 4
    if (playeringame(1) .or. solonet) then
      netgame = .true.
      netdemo = .true.
    end if
    call g_init_new(skill, episode, map)
    usergame = .false.
    demoplayback = .true.
    timedemo_start = now_tics()
  contains
    integer function byte_at(k)
      integer, intent(in) :: k
      if (k < demoend) then
        byte_at = iand(int(demobuf(k + 1)), 255)
      else
        byte_at = 0
      end if
    end function
  end subroutine

  integer(int64) function now_tics()
    integer(int64) :: c, r
    call system_clock(c, r)
    now_tics = (c * 35_int64) / r
  end function

  ! end of playback or recording; returns only for the title loop
  subroutine g_check_demo_status()
    integer(int64) :: realtics
    integer :: u
    if (trace) call trace_state('demo end')
    if (timingdemo .and. demoplayback) then
      realtics = now_tics() - timedemo_start
      write(*, '(a,i0,a,i0,a)') 'timed ', gametic, ' gametics in ', realtics, ' realtics'
      call game_exit(0)
    end if
    if (demoplayback) then
      if (singledemo) call game_exit(0)
      demoplayback = .false.
      netdemo = .false.
      netgame = .false.
      deathmatch = 0
      playeringame(1:3) = .false.
      respawnparm = .false.
      fastparm = .false.
      nomonsters = .false.
      consoleplayer = 0
      call d_advance_demo()
      return
    end if
    if (demorecording) then
      call g_finish_recording()
      call game_exit(0)
    end if
  end subroutine

  ! write a recording that is being made (end of recording, quitting, fatal error)
  subroutine g_finish_recording()
    integer :: u
    if (.not. demorecording .or. .not. allocated(demobuf)) return
    demobuf(demo_p + 1) = int(-128, int8)
    demo_p = demo_p + 1
    open(newunit=u, file=demoname, access='stream', form='unformatted', status='replace')
    write(u) demobuf(1:demo_p)
    close(u)
    demorecording = .false.
    write(*, '(a)') 'Demo ' // demoname // ' recorded'
  end subroutine

  subroutine game_exit(code)
    integer, intent(in) :: code
    external :: platform_shutdown, config_shutdown
    call g_finish_recording()
    if (code == 0 .and. .not. singledemo .and. .not. nodrawers) call config_shutdown()
    call platform_shutdown()
    if (code == 0) then
      stop
    else
      error stop 1
    end if
  end subroutine

  ! ------------------------------------------------------------------ title loop (section 7)
  subroutine d_advance_demo()
    advancedemo = .true.
  end subroutine

  subroutine d_start_title()
    gameaction = GA_NOTHING
    demosequence = -1
    call d_advance_demo()
  end subroutine

  subroutine d_do_advance_demo()
    integer :: nsteps
    players(consoleplayer)%playerstate = PST_LIVE
    advancedemo = .false.
    usergame = .false.
    paused = .false.
    gameaction = GA_NOTHING
    if (gameversion == GV_ULTIMATE .or. gameversion == GV_FINAL) then
      nsteps = 7
    else
      nsteps = 6
    end if
    demosequence = mod(demosequence + 1, nsteps)
    select case (demosequence)
    case (0)
      if (gamemode == ED_COMMERCIAL) then
        pagetic = 35 * 11
      else
        pagetic = 170
      end if
      gamestate = GS_DEMOSCREEN
      pagename = 'TITLEPIC'
      if (gamemode == ED_COMMERCIAL) then
        call s_change_music(mus_index('dm2ttl'), .false.)
      else
        call s_change_music(mus_index('intro'), .false.)
      end if
    case (1)
      call g_defered_play_demo('DEMO1')
    case (2)
      pagetic = 200
      gamestate = GS_DEMOSCREEN
      pagename = 'CREDIT'
    case (3)
      call g_defered_play_demo('DEMO2')
    case (4)
      gamestate = GS_DEMOSCREEN
      if (gamemode == ED_COMMERCIAL) then
        pagetic = 35 * 11
        pagename = 'TITLEPIC'
        call s_change_music(mus_index('dm2ttl'), .false.)
      else
        pagetic = 200
        if (gameversion >= GV_ULTIMATE) then
          pagename = 'CREDIT'
        else
          pagename = 'HELP2'
        end if
      end if
    case (5)
      call g_defered_play_demo('DEMO3')
    case (6)
      call g_defered_play_demo('DEMO4')
    end select
  end subroutine

  subroutine d_page_ticker()
    pagetic = pagetic - 1
    if (pagetic < 0) call d_advance_demo()
  end subroutine

  ! ------------------------------------------------------------------ intermission (chapter 10 section 5)
  subroutine wi_start()
    integer :: i
    wi_accel = .false.
    wi_cnt = 0
    wi_bcnt = 0
    if (wm_maxkills == 0) wm_maxkills = 1
    if (wm_maxitems == 0) wm_maxitems = 1
    if (wm_maxsecret == 0) wm_maxsecret = 1
    if (gameversion < GV_ULTIMATE .and. wm_epsd > 2) wm_epsd = wm_epsd - 3
    if (deathmatch /= 0) then
      wi_state = WI_STATCOUNT
      dm_state = 1
      cnt_pause = 35
      dm_frags = 0
      dm_totals = 0
    else if (netgame) then
      wi_state = WI_STATCOUNT
      ng_state = 1
      cnt_pause = 35
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_kills(i) = 0; cnt_items(i) = 0; cnt_secret(i) = 0; cnt_frags(i) = 0
        dofrags = dofrags + frag_sum(i)
      end do
      dofrags = merge(1, 0, dofrags /= 0)
    else
      wi_state = WI_STATCOUNT
      sp_state = 1
      cnt_kills = -1; cnt_items = -1; cnt_secret = -1
      cnt_time = -1; cnt_par = -1
      cnt_pause = 35
    end if
    call wi_init_animated_back()
  end subroutine

  integer function frag_sum(p)
    integer, intent(in) :: p
    integer :: i
    frag_sum = 0
    do i = 0, 3
      if (wm_in(i) .and. i /= p) frag_sum = frag_sum + wm_frags(i, p)
    end do
    frag_sum = frag_sum - wm_frags(p, p)
  end function

  subroutine wi_init_animated_back()
    integer :: i, ep
    integer, parameter :: PERIOD1 = 11
    if (gamemode == ED_COMMERCIAL) return
    ep = wm_epsd
    if (ep > 2) return
    do i = 0, WA_COUNT(ep + 1) - 1
      wa_ctr(i) = -1
      if (ep == 1) then
        wa_nexttic(i) = wi_bcnt + 1
      else
        wa_nexttic(i) = wi_bcnt + 1 + mod(m_random(), wa_period(ep, i))
      end if
    end do
  end subroutine

  integer function wa_period(ep, i)
    integer, intent(in) :: ep, i
    if (ep == 2 .and. i == 5) then
      wa_period = 8
    else
      wa_period = 11
    end if
  end function

  integer function wa_nanims(ep, i)
    integer, intent(in) :: ep, i
    if (ep == 1 .and. i /= 7) then
      wa_nanims = 1
    else
      wa_nanims = 3
    end if
  end function

  subroutine wi_update_animated_back()
    integer :: i, ep
    if (gamemode == ED_COMMERCIAL) return
    ep = wm_epsd
    if (ep > 2) return
    do i = 0, WA_COUNT(ep + 1) - 1
      if (wi_bcnt == wa_nexttic(i)) then
        if (ep /= 1) then
          wa_ctr(i) = wa_ctr(i) + 1
          if (wa_ctr(i) >= wa_nanims(ep, i)) wa_ctr(i) = 0
          wa_nexttic(i) = wi_bcnt + wa_period(ep, i)
        else
          if (.not. (wi_state == WI_STATCOUNT .and. i == 7) .and. wm_next == wa_level(i)) then
            wa_ctr(i) = wa_ctr(i) + 1
            if (wa_ctr(i) == wa_nanims(ep, i)) wa_ctr(i) = wa_ctr(i) - 1
            wa_nexttic(i) = wi_bcnt + wa_period(ep, i)
          end if
        end if
      end if
    end do
  end subroutine

  integer function wa_level(i)
    integer, intent(in) :: i
    if (i <= 6) then
      wa_level = i + 1
    else
      wa_level = 8
    end if
  end function

  subroutine wi_check_for_accelerate()
    integer :: i
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_ATTACK) /= 0) then
        if (.not. players(i)%attackdown) wi_accel = .true.
        players(i)%attackdown = .true.
      else
        players(i)%attackdown = .false.
      end if
      if (iand(players(i)%cmd%buttons, BT_USE) /= 0) then
        if (.not. players(i)%usedown) wi_accel = .true.
        players(i)%usedown = .true.
      else
        players(i)%usedown = .false.
      end if
    end do
  end subroutine

  subroutine wi_ticker()
    wi_bcnt = wi_bcnt + 1
    if (wi_bcnt == 1) then
      if (gamemode == ED_COMMERCIAL) then
        call s_change_music(mus_index('dm2int'), .true.)
      else
        call s_change_music(mus_index('inter'), .true.)
      end if
    end if
    call wi_check_for_accelerate()
    select case (wi_state)
    case (WI_STATCOUNT)
      if (deathmatch /= 0) then
        call wi_update_dm_stats()
      else if (netgame) then
        call wi_update_net_stats()
      else
        call wi_update_stats()
      end if
    case (WI_SHOWNEXTLOC)
      call wi_update_animated_back()
      wi_cnt = wi_cnt - 1
      if (wi_cnt == 0 .or. wi_accel) then
        call wi_init_no_state()
      else
        snl_pointeron = iand(wi_cnt, 31) < 20
      end if
    case (WI_NOSTATE)
      call wi_update_animated_back()
      wi_cnt = wi_cnt - 1
      if (wi_cnt == 0) call g_world_done()
    end select
  end subroutine

  subroutine wi_init_no_state()
    wi_state = WI_NOSTATE
    wi_accel = .false.
    wi_cnt = 10
  end subroutine

  subroutine wi_init_show_next_loc()
    wi_state = WI_SHOWNEXTLOC
    wi_accel = .false.
    wi_cnt = 140
    call wi_init_animated_back()
  end subroutine

  subroutine wi_next_phase()
    if (gamemode == ED_COMMERCIAL) then
      call wi_init_no_state()
    else
      call wi_init_show_next_loc()
    end if
  end subroutine

  subroutine wi_update_stats()
    integer :: p
    call wi_update_animated_back()
    p = wm_pnum
    if (wi_accel .and. sp_state /= 10) then
      wi_accel = .false.
      cnt_kills(0) = (wm_skills(p) * 100) / wm_maxkills
      cnt_items(0) = (wm_sitems(p) * 100) / wm_maxitems
      cnt_secret(0) = (wm_ssecret(p) * 100) / wm_maxsecret
      cnt_time = wm_stime(p) / 35
      cnt_par = wm_partime / 35
      call s_start_sound(0, SFX_BAREXP)
      sp_state = 10
    end if
    if (sp_state == 2) then
      cnt_kills(0) = cnt_kills(0) + 2
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      if (cnt_kills(0) >= (wm_skills(p) * 100) / wm_maxkills) then
        cnt_kills(0) = (wm_skills(p) * 100) / wm_maxkills
        call s_start_sound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 4) then
      cnt_items(0) = cnt_items(0) + 2
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      if (cnt_items(0) >= (wm_sitems(p) * 100) / wm_maxitems) then
        cnt_items(0) = (wm_sitems(p) * 100) / wm_maxitems
        call s_start_sound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 6) then
      cnt_secret(0) = cnt_secret(0) + 2
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      if (cnt_secret(0) >= (wm_ssecret(p) * 100) / wm_maxsecret) then
        cnt_secret(0) = (wm_ssecret(p) * 100) / wm_maxsecret
        call s_start_sound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 8) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      cnt_time = cnt_time + 3
      if (cnt_time >= wm_stime(p) / 35) cnt_time = wm_stime(p) / 35
      cnt_par = cnt_par + 3
      if (cnt_par >= wm_partime / 35) then
        cnt_par = wm_partime / 35
        if (cnt_time >= wm_stime(p) / 35) then
          call s_start_sound(0, SFX_BAREXP)
          sp_state = sp_state + 1
        end if
      end if
    else if (sp_state == 10) then
      if (wi_accel) then
        call s_start_sound(0, SFX_SGCOCK)
        call wi_next_phase()
      end if
    else if (iand(sp_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        sp_state = sp_state + 1
        cnt_pause = 35
      end if
    end if
  end subroutine

  subroutine wi_update_net_stats()
    integer :: i, fsum
    logical :: still
    call wi_update_animated_back()
    if (wi_accel .and. ng_state /= 10) then
      wi_accel = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_kills(i) = (wm_skills(i) * 100) / wm_maxkills
        cnt_items(i) = (wm_sitems(i) * 100) / wm_maxitems
        cnt_secret(i) = (wm_ssecret(i) * 100) / wm_maxsecret
        if (dofrags /= 0) cnt_frags(i) = frag_sum(i)
      end do
      call s_start_sound(0, SFX_BAREXP)
      ng_state = 10
    end if
    if (ng_state == 2) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      still = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_kills(i) = cnt_kills(i) + 2
        if (cnt_kills(i) >= (wm_skills(i) * 100) / wm_maxkills) then
          cnt_kills(i) = (wm_skills(i) * 100) / wm_maxkills
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call s_start_sound(0, SFX_BAREXP)
        ng_state = ng_state + 1
      end if
    else if (ng_state == 4) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      still = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_items(i) = cnt_items(i) + 2
        if (cnt_items(i) >= (wm_sitems(i) * 100) / wm_maxitems) then
          cnt_items(i) = (wm_sitems(i) * 100) / wm_maxitems
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call s_start_sound(0, SFX_BAREXP)
        ng_state = ng_state + 1
      end if
    else if (ng_state == 6) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      still = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_secret(i) = cnt_secret(i) + 2
        if (cnt_secret(i) >= (wm_ssecret(i) * 100) / wm_maxsecret) then
          cnt_secret(i) = (wm_ssecret(i) * 100) / wm_maxsecret
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call s_start_sound(0, SFX_BAREXP)
        ng_state = ng_state + 1 + 2 * merge(1, 0, dofrags == 0)
      end if
    else if (ng_state == 8) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      still = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        cnt_frags(i) = cnt_frags(i) + 1
        fsum = frag_sum(i)
        if (cnt_frags(i) >= fsum) then
          cnt_frags(i) = fsum
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call s_start_sound(0, SFX_PLDETH)
        ng_state = ng_state + 1
      end if
    else if (ng_state == 10) then
      if (wi_accel) then
        call s_start_sound(0, SFX_SGCOCK)
        call wi_next_phase()
      end if
    else if (iand(ng_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        ng_state = ng_state + 1
        cnt_pause = 35
      end if
    end if
  end subroutine

  subroutine wi_update_dm_stats()
    integer :: i, j
    logical :: still
    call wi_update_animated_back()
    if (wi_accel .and. dm_state /= 4) then
      wi_accel = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        do j = 0, 3
          if (wm_in(j)) dm_frags(j, i) = wm_frags(j, i)
        end do
        dm_totals(i) = frag_sum(i)
      end do
      call s_start_sound(0, SFX_BAREXP)
      dm_state = 4
    end if
    if (dm_state == 2) then
      if (iand(wi_bcnt, 3) == 0) call s_start_sound(0, SFX_PISTOL)
      still = .false.
      do i = 0, 3
        if (.not. wm_in(i)) cycle
        do j = 0, 3
          if (.not. wm_in(j)) cycle
          if (dm_frags(j, i) /= wm_frags(j, i)) then
            if (wm_frags(j, i) < 0) then
              dm_frags(j, i) = dm_frags(j, i) - 1
            else
              dm_frags(j, i) = dm_frags(j, i) + 1
            end if
            if (dm_frags(j, i) > 99) dm_frags(j, i) = 99
            if (dm_frags(j, i) < -99) dm_frags(j, i) = -99
            still = .true.
          end if
        end do
        dm_totals(i) = frag_sum(i)
        if (dm_totals(i) > 99) dm_totals(i) = 99
        if (dm_totals(i) < -99) dm_totals(i) = -99
      end do
      if (.not. still) then
        call s_start_sound(0, SFX_BAREXP)
        dm_state = dm_state + 1
      end if
    else if (dm_state == 4) then
      if (wi_accel) then
        call s_start_sound(0, SFX_SLOP)
        call wi_next_phase()
      end if
    else if (iand(dm_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        dm_state = dm_state + 1
        cnt_pause = 35
      end if
    end if
  end subroutine

  ! ------------------------------------------------------------------ finale (chapter 10 section 6)
  subroutine f_start_finale()
    character(len=:), allocatable :: key
    integer :: k
    gameaction = GA_NOTHING
    gamestate = GS_FINALE
    viewactive = .false.
    automapactive = .false.
    if (gamemode == ED_COMMERCIAL) then
      call s_change_music(mus_index('read_m'), .true.)
      select case (gamemap)
      case (6); key = 'finale MAP06'; k = 5
      case (11); key = 'finale MAP11'; k = 6
      case (20); key = 'finale MAP20'; k = 7
      case (30); key = 'finale MAP30'; k = 8
      case (15); key = 'finale MAP15'; k = 9
      case (31); key = 'finale MAP31'; k = 10
      case default; key = 'finale MAP06'; k = 5
      end select
    else
      call s_change_music(mus_index('victor'), .true.)
      select case (gameepisode)
      case (1); key = 'finale E1'; k = 1
      case (2); key = 'finale E2'; k = 2
      case (3); key = 'finale E3'; k = 3
      case (4); key = 'finale E4'; k = 4
      case default; key = 'finale E1'; k = 1
      end select
    end if
    finaletext = txt(key)
    finaleflat = bg_value(k)
    finalestage = 0
    finalecount = 0
  end subroutine

  subroutine f_ticker()
    integer :: i
    if (gamemode == ED_COMMERCIAL .and. finalecount > 50) then
      do i = 0, 3
        if (players(i)%cmd%buttons /= 0) exit
      end do
      if (i <= 3) then
        if (gamemap == 30) then
          call f_start_cast()
        else
          gameaction = GA_WORLDDONE
        end if
      end if
    end if
    finalecount = finalecount + 1
    if (finalestage == 2) then
      call f_cast_ticker()
      return
    end if
    if (gamemode == ED_COMMERCIAL) return
    if (finalestage == 0 .and. finalecount > len(finaletext) * 3 + 250) then
      finalecount = 0
      finalestage = 1
      wipe_request = .true.
      if (gameepisode == 3) call s_change_music(mus_index('bunny'), .false.)
    end if
  end subroutine

  subroutine f_init_cast_types()
    cast_type = [MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_CHAINGUNNER, MT_IMP, MT_DEMON, MT_LOST_SOUL, MT_CACODEMON, &
         MT_HELL_KNIGHT, MT_BARON, MT_ARACHNOTRON, MT_PAIN_ELEMENTAL, MT_REVENANT, MT_MANCUBUS, MT_ARCH_VILE, &
         MT_SPIDER_MASTERMIND, MT_CYBERDEMON, MT_PLAYER]
  end subroutine

  subroutine f_start_cast()
    call f_init_cast_types()
    wipe_request = .true.
    castnum = 1
    caststate = mi_seestate(cast_type(castnum))
    casttics = st_tics(caststate)
    castdeath = .false.
    finalestage = 2
    castframes = 0
    castonmelee = .false.
    castattacking = .false.
    call s_change_music(mus_index('evil'), .true.)
  end subroutine

  subroutine f_cast_ticker()
    integer :: st, sfx
    logical :: stop_attack
    casttics = casttics - 1
    if (casttics > 0) return
    stop_attack = .false.
    if (st_tics(caststate) == -1 .or. st_next(caststate) == 0) then
      castnum = castnum + 1
      castdeath = .false.
      if (castnum > NUMCAST) castnum = 1
      if (mi_seesound(cast_type(castnum)) /= 0) call s_start_sound(0, mi_seesound(cast_type(castnum)))
      caststate = mi_seestate(cast_type(castnum))
      castframes = 0
    else
      if (caststate == S_PLAYER_ATTACK_1) then
        stop_attack = .true.
      else
        st = st_next(caststate)
        caststate = st
        castframes = castframes + 1
        sfx = 0
        select case (st)
        case (154); sfx = SFX_DSHTGN
        case (185); sfx = SFX_PISTOL
        case (218); sfx = SFX_SHOTGN
        case (256); sfx = SFX_VILATK
        case (336); sfx = SFX_SKESWG
        case (338); sfx = SFX_SKEPCH
        case (340); sfx = SFX_SKEATK
        case (377, 380, 383); sfx = SFX_FIRSHT
        case (417, 418, 419); sfx = SFX_SHOTGN
        case (454); sfx = SFX_CLAW
        case (486); sfx = SFX_SGTATK
        case (505, 538, 567); sfx = SFX_FIRSHT
        case (590); sfx = SFX_SKLATK
        case (616, 617); sfx = SFX_SHOTGN
        case (648); sfx = SFX_PLASMA
        case (685, 687, 689); sfx = SFX_RLAUNC
        case (710); sfx = SFX_SKLATK
        end select
        if (sfx /= 0) call s_start_sound(0, sfx)
      end if
    end if
    if (.not. stop_attack) then
      if (castframes == 12) then
        castattacking = .true.
        if (castonmelee) then
          caststate = mi_meleestate(cast_type(castnum))
        else
          caststate = mi_missilestate(cast_type(castnum))
        end if
        castonmelee = .not. castonmelee
        if (caststate == 0) then
          if (castonmelee) then
            caststate = mi_meleestate(cast_type(castnum))
          else
            caststate = mi_missilestate(cast_type(castnum))
          end if
        end if
      end if
      if (castattacking) then
        if (castframes == 24 .or. caststate == mi_seestate(cast_type(castnum))) stop_attack = .true.
      end if
    end if
    if (stop_attack) then
      castattacking = .false.
      castframes = 0
      caststate = mi_seestate(cast_type(castnum))
    end if
    casttics = st_tics(caststate)
    if (casttics == -1) casttics = 15
  end subroutine

  ! a key goes down during the cast
  logical function f_cast_responder()
    f_cast_responder = .false.
    if (finalestage /= 2) return
    f_cast_responder = .true.
    if (castdeath) return
    castdeath = .true.
    caststate = mi_deathstate(cast_type(castnum))
    casttics = st_tics(caststate)
    castframes = 0
    castattacking = .false.
    if (mi_deathsound(cast_type(castnum)) /= 0) call s_start_sound(0, mi_deathsound(cast_type(castnum)))
  end function

  ! ------------------------------------------------------------------ status bar face (chapter 10 section 1.4)
  subroutine st_start()
    integer :: p
    p = consoleplayer
    face_kind = FACE_STRAIGHT; face_pain = 0; face_num = 0
    st_oldhealth = -1
    st_oldweapons = players(p)%weaponowned
    st_fullredraw = .true.
  end subroutine

  integer function pain_level(h0)
    integer, intent(in) :: h0
    integer :: h
    h = h0
    if (h > 100) h = 100
    pain_level = ((100 - h) * 5) / 101
  end function

  subroutine st_ticker()
    integer :: p, r, i, h, m
    integer(int32) :: badguyangle, diffang
    logical :: changed, right
    p = consoleplayer
    r = m_random()
    h = players(p)%health
    if (st_rank < 10) then
      if (h == 0) then
        st_rank = 9
        call set_face(FACE_DEAD, 0)
        st_facecount = 1
      end if
    end if
    if (st_rank < 9) then
      if (players(p)%bonuscount /= 0) then
        changed = .false.
        do i = 0, 8
          if (st_oldweapons(i) .neqv. players(p)%weaponowned(i)) then
            changed = .true.
            st_oldweapons(i) = players(p)%weaponowned(i)
          end if
        end do
        if (changed) then
          st_rank = 8
          st_facecount = 70
          call set_face(FACE_GRIN, 0)
        end if
      end if
    end if
    if (st_rank < 8) then
      m = players(p)%mo
      if (players(p)%damagecount /= 0 .and. players(p)%attacker /= 0 .and. players(p)%attacker /= m) then
        st_rank = 7
        if (players(p)%health - st_oldhealth > 20) then
          call set_face(FACE_OUCH, 0)
        else
          badguyangle = point_to_angle2(mo(m)%x, mo(m)%y, mo(players(p)%attacker)%x, mo(players(p)%attacker)%y)
          if (ugt(badguyangle, mo(m)%angle)) then
            diffang = badguyangle - mo(m)%angle
            right = ugt(diffang, ANG180)
          else
            diffang = mo(m)%angle - badguyangle
            right = .not. ugt(diffang, ANG180)
          end if
          if (ult(diffang, ANG45)) then
            call set_face(FACE_RAGE, 0)
          else if (right) then
            call set_face(FACE_TURNA, 0)
          else
            call set_face(FACE_TURNB, 0)
          end if
        end if
        st_facecount = 35
      end if
    end if
    if (st_rank < 7) then
      if (players(p)%damagecount /= 0) then
        if (players(p)%health - st_oldhealth > 20) then
          st_rank = 7
          call set_face(FACE_OUCH, 0)
        else
          st_rank = 6
          call set_face(FACE_RAGE, 0)
        end if
        st_facecount = 35
      end if
    end if
    if (st_rank < 6) then
      if (players(p)%attackdown) then
        if (st_firecount == -1) then
          st_firecount = 70
        else
          st_firecount = st_firecount - 1
          if (st_firecount == 0) then
            st_rank = 5
            call set_face(FACE_RAGE, 0)
            st_facecount = 1
            st_firecount = 1
          end if
        end if
      else
        st_firecount = -1
      end if
    end if
    if (st_rank < 5) then
      if (iand(players(p)%cheats, CF_GODMODE) /= 0 .or. players(p)%powers(PW_INVULN) /= 0) then
        st_rank = 4
        call set_face(FACE_GOD, 0)
        st_facecount = 1
      end if
    end if
    if (st_facecount == 0) then
      call set_face(FACE_STRAIGHT, mod(r, 3))
      st_facecount = 17
      st_rank = 0
    end if
    st_facecount = st_facecount - 1
    st_oldhealth = players(p)%health
  contains
    subroutine set_face(kind, num)
      integer, intent(in) :: kind, num
      face_kind = kind
      face_num = num
      face_pain = pain_level(players(p)%health)
    end subroutine
  end subroutine

  ! ------------------------------------------------------------------ messages (chapter 10 section 2.2)
  subroutine hu_start()
    hu_on = .false.
    hu_text = ''
    hu_lastmessage = ''
    hu_have_waiting = .false.
    hu_priority = .false.
    hu_protected = .false.
    players(consoleplayer)%hasmessage = .false.
  end subroutine

  subroutine hu_ticker()
    integer :: p
    p = consoleplayer
    if (hu_counter /= 0) then
      hu_counter = hu_counter - 1
      if (hu_counter == 0) then
        hu_on = .false.
        hu_protected = .false.
      end if
    end if
    if (show_messages .or. hu_priority) then
      if (players(p)%hasmessage .and. (.not. hu_protected .or. hu_priority)) then
        hu_text = players(p)%message
        hu_lastmessage = hu_text
        players(p)%hasmessage = .false.
        hu_on = .true.
        hu_counter = 140
        hu_protected = hu_priority
        hu_priority = .false.
      end if
    end if
  end subroutine

  ! ------------------------------------------------------------------ saved games (chapter 12 sections 4 to 6)
  include 'g_saveg.inc'
end module g_game

! hooks called from the simulation
subroutine exit_level()
  use g_game
  call g_exit_level()
end subroutine

subroutine secret_exit_level()
  use g_game
  call g_secret_exit_level()
end subroutine

subroutine level_music(episode, map)
  use g_game
  integer, intent(in) :: episode, map
  call choose_level_music()
end subroutine

subroutine local_body_created()
  use g_game
  call st_start()
  call hu_start()
end subroutine
