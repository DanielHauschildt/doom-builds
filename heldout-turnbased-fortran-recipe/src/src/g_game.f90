! Chapter 01 sec. 3 (one tic), 4 (starting games and levels), 5 (lives), 6 (finishing levels), 7 (title loop);
! VARIANT sec. 2-6 (running and waiting tics, actions, repeated command, free turn and anchor).
submodule (m_game) g_game
  use m_ui
  use m_play
  use m_sound
  use m_render
  use m_wad
  use m_fixed
  use m_video
  implicit none

  integer(int32), parameter :: pars(9, 3) = reshape([ &
    30, 75, 120, 90, 165, 180, 180, 30, 165, &
    90, 90, 90, 120, 90, 360, 240, 30, 170, &
    90, 45, 90, 150, 90, 90, 165, 30, 135], [9, 3])
  integer(int32), parameter :: cpars(32) = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, &
    210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30]
  type(ticcmd_t) :: tb_eff          ! command player 0 used in the last level tic (debug trace)

contains

  ! ====================================================================== one tic (01 sec. 3.1)
  module procedure g_ticker
    integer(int32) :: i, ga, buf
    character(len=:), allocatable :: s
    ! 2. title loop
    if (advancedemo) call d_doadvancedemo()
    ! 3. rebirth
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i) .and. players(i)%playerstate == PST_REBORN) call g_doreborn(i)
    end do
    ! 4. pending changes
    do while (gameaction /= GA_NOTHING)
      ga = gameaction
      gameaction = GA_NOTHING
      select case (ga)
      case (GA_LOADLEVEL)
        call g_doloadlevel()
      case (GA_NEWGAME)
        call g_donewgame()
      case (GA_LOADGAME)
        call g_doloadgame()
      case (GA_SAVEGAME)
        call g_dosavegame()
      case (GA_PLAYDEMO)
        call g_doplaydemo()
      case (GA_COMPLETED)
        call g_docompleted()
      case (GA_VICTORY)
        call f_start()
      case (GA_WORLDDONE)
        call g_doworlddone()
      case (GA_SCREENSHOT)
        call g_doscreenshot()
      end select
      if (g_quitting) return
    end do
    ! 5. commands
    buf = mod(gametic / ticdup, BACKUPTICS)
    netcmds(consoleplayer) = localcmds(buf)
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      players(i)%cmd = netcmds(i)
      if (mod(gametic, ticdup) /= 0) then
        players(i)%cmd%chatchar = 0
        if (iand(players(i)%cmd%buttons, BT_SPECIAL) /= 0) players(i)%cmd%buttons = 0
      end if
      if (demoplayback) then
        if (.not. g_readdemoticcmd(players(i)%cmd)) then
          if (g_quitting) return
        end if
      end if
      if (demorecording) call g_writedemoticcmd(players(i)%cmd)
      if (g_quitting) return
      ! 3. turbo warning
      if (players(i)%cmd%forwardmove > 50) players(i)%turbo_marked = .true.
      if (iand(gametic, 31) == 0 .and. mod(ishft(gametic, -5), 4) == i .and. players(i)%turbo_marked) then
        s = get_text(TURBO_TXT())
        s = s(1:index(s, '%s') - 1) // get_text_by_key('chat player ' // achar(48 + i)) // s(index(s, '%s') + 2:)
        players(consoleplayer)%message = s
        players(i)%turbo_marked = .false.
      end if
      ! 10.4 check value (stored only; nothing to compare on one computer)
      if (mod(gametic, ticdup) == 0) then
        if (players(i)%mo /= 0) then
          consistancy(i, mod(buf, 128)) = iand(mobjs(players(i)%mo)%x, 255)
        else
          consistancy(i, mod(buf, 128)) = rndindex
        end if
      end if
    end do
    ! 6. pause and save buttons
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_SPECIAL) == 0) cycle
      select case (iand(players(i)%cmd%buttons, BT_SPECIALMASK))
      case (BTS_PAUSE)
        paused = .not. paused
        if (paused) then
          call s_pausesound()
        else
          call s_resumesound()
        end if
      case (BTS_SAVEGAME)
        if (len_trim(savedescription) == 0) savedescription = 'NET GAME'
        savegameslot = ishft(iand(players(i)%cmd%buttons, BTS_SAVEMASK), -BTS_SAVESHIFT)
        gameaction = GA_SAVEGAME
      end select
    end do
    ! 7. the phase
    select case (gamestate)
    case (GS_LEVEL)
      if (p_levelruns()) then
        if (tb_enabled .and. .not. netgame) then
          call tb_level()
        else
          call p_ticker()
          tb_lastrun = .true.
          tb_eff = players(0)%cmd
          if (tb_debug > 1 .or. (tb_debug > 0 .and. mod(leveltime, 35) == 1)) call tb_print(.true., players(0)%cmd)
        end if
      end if
      call st_ticker()
      call am_ticker()
      call hu_ticker()
    case (GS_INTERMISSION)
      call wi_ticker()
    case (GS_FINALE)
      call f_ticker()
    case (GS_DEMOSCREEN)
      pagetic = pagetic - 1
      if (pagetic < 0) advancedemo = .true.
    end select
    ! 8. game clock
    gametic = gametic + 1
  end procedure g_ticker

  integer(int32) function turbo_txt()
    turbo_txt = TXT_TURBO
  end function turbo_txt

  ! ====================================================================== the variant (VARIANT sec. 2-5)
  !> kind of action that a delivered command starts: 0 none, 1 step, 2 weapon action (sec. 3.1)
  integer(int32) function tb_startkind(cmd) result(k)
    type(ticcmd_t), intent(in) :: cmd
    integer(int32) :: d
    k = 0
    if (iand(cmd%buttons, BT_SPECIAL) /= 0) return
    if (iand(cmd%buttons, BT_ATTACK) /= 0 .or. iand(cmd%buttons, BT_CHANGE) /= 0) then
      k = 2
    else if (cmd%forwardmove /= 0 .or. cmd%sidemove /= 0) then
      k = 1
    else if (iand(cmd%buttons, ior(BT_USE, BT_WAIT)) /= 0) then
      k = 1
    else if (players(0)%mo /= 0) then
      d = mobjs(players(0)%mo)%angle + ishft(cmd%angleturn, 16) - tb_anchor
      if (ugt(d, ANG45) .and. ult(d, ANG270 + ANG45)) k = 1
    end if
  end function tb_startkind

  !> one tic of the level with the variant: running or waiting (sec. 2), actions (sec. 3), commands (sec. 4)
  subroutine tb_level()
    logical :: run
    integer(int32) :: st, act
    type(ticcmd_t) :: delivered
    delivered = players(0)%cmd
    run = .false.
    if (.not. playeringame(0)) then
      run = .true.
    else if (players(0)%playerstate /= PST_LIVE) then
      run = .true.                      ! sec. 5: death plays out, the delivered command
      tb_action = 0
    else if (tb_action /= 0) then
      run = .true.                      ! sec. 4: the repeated command
      tb_action_tic = tb_action_tic + 1
      players(0)%cmd%forwardmove = tb_repeat_cmd%forwardmove
      players(0)%cmd%sidemove = tb_repeat_cmd%sidemove
      players(0)%cmd%angleturn = 0
      players(0)%cmd%buttons = tb_repeat_cmd%buttons
      if (tb_action == 2 .and. iand(tb_repeat_cmd%buttons, BT_ATTACK) /= 0) then
        if (tb_action_tic > 8 .and. tb_fire_blocked) &
          players(0)%cmd%buttons = iand(players(0)%cmd%buttons, not(BT_ATTACK))
      end if
    else
      tb_action = tb_startkind(delivered)
      if (tb_action /= 0) then
        run = .true.
        tb_action_tic = 1
        tb_repeat_cmd = delivered
        tb_repeat_cmd%angleturn = 0
        tb_fire_blocked = .false.
      else if (players(0)%mo /= 0) then
        ! waiting tic: only the free turn (sec. 3.3)
        mobjs(players(0)%mo)%angle = mobjs(players(0)%mo)%angle + ishft(delivered%angleturn, 16)
      end if
    end if
    tb_eff = players(0)%cmd
    if (run) then
      call p_ticker()
      if (tb_action /= 0) then
        if (players(0)%playerstate /= PST_LIVE) then
          tb_action = 0
        else
          st = players(0)%psprites(PS_WEAPON)%state
          act = 0
          if (st > 0) act = states(st)%action
          if (tb_action == 2 .and. act /= ACT_WEAPON_READY .and. act /= ACT_RAISE_WEAPON) tb_fire_blocked = .true.
          if (tb_action == 1 .and. tb_action_tic >= 8) then
            tb_action = 0
          else if (tb_action == 2 .and. ((tb_action_tic >= 8 .and. act == ACT_WEAPON_READY) .or. &
                   tb_action_tic >= 105)) then
            tb_action = 0
          end if
        end if
      end if
      call tb_setanchor()
    end if
    tb_lastrun = run
    if (tb_debug > 0) call tb_print(run, delivered)
  end subroutine tb_level

  subroutine tb_print(run, delivered)
    logical, intent(in) :: run
    type(ticcmd_t), intent(in) :: delivered
    integer(int32) :: mo, st, own, i
    character(len=240) :: line
    mo = players(0)%mo
    st = players(0)%psprites(PS_WEAPON)%state
    if (mo /= 0) then
      write (line, '(a,i0,a,i0,a,a,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0)') 'TB gt=', gametic, &
        ' lt=', leveltime, ' ', merge('RUN ', 'WAIT', run), ' act=', tb_action, ' n=', tb_action_tic, &
        ' cmd=', delivered%forwardmove, ',', delivered%sidemove, ',', delivered%angleturn, ',', delivered%buttons, &
        ' ang=', shiftr(mobjs(mo)%angle, 16), ' anc=', shiftr(tb_anchor, 16), ' x=', shifta(mobjs(mo)%x, 16), &
        ' y=', shifta(mobjs(mo)%y, 16), ' hp=', players(0)%health, ' wst=', st
      own = 0
      do i = 0, 8
        if (players(0)%weaponowned(i)) own = ior(own, ishft(1, i))
      end do
      write (line, '(a,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0)') trim(line), ' own=', own, ' rw=', players(0)%readyweapon, &
        ' st=', players(0)%playerstate, ' eff=', tb_eff%forwardmove, ',', tb_eff%sidemove, ',', tb_eff%angleturn, ',', &
        tb_eff%buttons
    else
      write (line, '(a,i0,a,a)') 'TB gt=', gametic, ' ', merge('RUN ', 'WAIT', run)
    end if
    write (0, '(a)') trim(line)
  end subroutine tb_print

  module procedure tb_setanchor
    if (playeringame(0) .and. players(0)%mo /= 0) tb_anchor = mobjs(players(0)%mo)%angle
  end procedure tb_setanchor

  ! ====================================================================== lives (01 sec. 5.1)
  subroutine g_doreborn(pn)
    integer(int32), intent(in) :: pn
    if (.not. netgame) then
      gameaction = GA_LOADLEVEL
    else
      call p_rebornnet(pn)
    end if
  end subroutine g_doreborn

  ! ====================================================================== starting games and levels (01 sec. 4)
  module procedure g_initnew
    integer(int32) :: sk, ep, mp
    sk = skill; ep = episode; mp = map
    if (paused) then
      paused = .false.
      call s_resumesound()
    end if
    if (sk > SK_NIGHTMARE) sk = SK_NIGHTMARE
    if (gameversion >= GV_ULTIMATE) then
      if (ep == 0) ep = 4
    else
      if (ep < 1) ep = 1
      if (ep > 3) ep = 3
    end if
    if (gamemode == GM_SHAREWARE .and. ep > 1) ep = 1
    if (mp < 1) mp = 1
    if (gamemode /= GM_COMMERCIAL .and. mp > 9) mp = 9
    call m_clearrandom()
    respawnmonsters = (sk == SK_NIGHTMARE .or. respawnparm)
    call p_applyfastmonsters(sk)
    players(:)%playerstate = PST_REBORN
    usergame = .true.
    paused = .false.
    demoplayback = .false.
    automapactive = .false.
    viewactive = .true.
    gameepisode = ep
    gamemap = mp
    gameskill = sk
    call r_choosesky()
    am_hidesview = .false.
    call g_doloadlevel()
  end procedure g_initnew

  subroutine g_donewgame()
    demoplayback = .false.
    netdemo = .false.
    netgame = .false.
    deathmatch = 0
    playeringame(1:MAXPLAYERS-1) = .false.
    respawnparm = .false.
    fastparm = .false.
    nomonsters = .false.
    consoleplayer = 0
    call g_initnew(d_skill, d_episode, d_map)
    gameaction = GA_NOTHING
  end subroutine g_donewgame

  module procedure g_doloadlevel
    integer(int32) :: i
    if (wipegamestate == GS_LEVEL) wipegamestate = -1     ! the next picture melts, also from level to level
    levelstarttic = gametic
    gamestate = GS_LEVEL
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i) .and. players(i)%playerstate == PST_DEAD) players(i)%playerstate = PST_REBORN
      players(i)%frags = 0
    end do
    call s_start_level()
    call p_setuplevel(gameepisode, gamemap)
    displayplayer = consoleplayer
    gameaction = GA_NOTHING
    call g_clearinput()
    paused = .false.
    do i = 0, MAXPLAYERS - 1
      players(i)%turbo_marked = .false.
    end do
    ! VARIANT sec. 3.3/3.4: a level start ends any action, and player 0 got a body
    tb_action = 0
    tb_action_tic = 0
    call tb_setanchor()
  end procedure g_doloadlevel

  ! ====================================================================== finishing levels (01 sec. 6)
  subroutine g_docompleted()
    integer(int32) :: i
    gameaction = GA_NOTHING
    tb_levelevents = tb_levelevents + 1
    if (tb_debug > 0 .or. timingdemo) write (0, '(a,i0,a,i0,a,i0,a,l1,a,i0)') 'LEVEL COMPLETED E', gameepisode, &
      'M', gamemap, ' leveltime=', leveltime, ' secret=', secretexit, ' gametic=', gametic
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      players(i)%powers = 0
      players(i)%cards = .false.
      if (players(i)%mo /= 0) mobjs(players(i)%mo)%flags = iand(mobjs(players(i)%mo)%flags, not(MF_SHADOWED))
      players(i)%extralight = 0
      players(i)%fixedcolormap = 0
      players(i)%damagecount = 0
      players(i)%bonuscount = 0
    end do
    call ui_levelcompleted()
    if (gamemode /= GM_COMMERCIAL) then
      if (gamemap == 8 .or. (gamemission == GAME_CHEX .and. gamemap == 5)) then
        gameaction = GA_VICTORY
        return
      end if
      if (gamemap == 9) then
        do i = 0, MAXPLAYERS - 1
          players(i)%didsecret = .true.
        end do
      end if
    end if
    wminfo%didsecret = players(consoleplayer)%didsecret
    wminfo%epsd = gameepisode - 1
    wminfo%last = gamemap - 1
    if (gamemode == GM_COMMERCIAL) then
      if (secretexit) then
        if (gamemap == 15) wminfo%next = 30
        if (gamemap == 31) wminfo%next = 31
      else
        if (gamemap == 31 .or. gamemap == 32) then
          wminfo%next = 15
        else
          wminfo%next = gamemap
        end if
      end if
    else
      if (secretexit) then
        wminfo%next = 8
      else if (gamemap == 9) then
        select case (gameepisode)
        case (1); wminfo%next = 3
        case (2); wminfo%next = 5
        case (3); wminfo%next = 6
        case (4); wminfo%next = 2
        end select
      else
        wminfo%next = gamemap
      end if
    end if
    wminfo%maxkills = totalkills
    wminfo%maxitems = totalitems
    wminfo%maxsecret = totalsecret
    wminfo%maxfrags = 0
    ! 6.5 par times
    if (gamemode == GM_COMMERCIAL .or. gameepisode == 4) then
      if (gamemode == GM_COMMERCIAL) then
        i = gamemap
      else
        i = gamemap + 1
      end if
      if (i >= 1 .and. i <= 32) then
        wminfo%partime = 35 * cpars(i)
      else if (i == 33) then
        wminfo%partime = -168538955
      else
        wminfo%partime = 0
      end if
    else if (gameepisode >= 1 .and. gameepisode <= 3 .and. gamemap >= 1 .and. gamemap <= 9) then
      wminfo%partime = 35 * pars(gamemap, gameepisode)
    else
      wminfo%partime = 0
    end if
    wminfo%pnum = consoleplayer
    do i = 0, MAXPLAYERS - 1
      wminfo%plyr(i)%in = playeringame(i)
      wminfo%plyr(i)%skills = players(i)%killcount
      wminfo%plyr(i)%sitems = players(i)%itemcount
      wminfo%plyr(i)%ssecret = players(i)%secretcount
      wminfo%plyr(i)%stime = leveltime
      wminfo%plyr(i)%frags = players(i)%frags
    end do
    gamestate = GS_INTERMISSION
    viewactive = .false.
    automapactive = .false.
    call wi_start()
  end subroutine g_docompleted

  !> 01 sec. 6.4 (G_WorldDone when coming from the intermission, then G_DoWorldDone)
  subroutine g_doworlddone()
    logical :: fin
    if (gamestate == GS_INTERMISSION) then
      if (secretexit) players(consoleplayer)%didsecret = .true.
      if (gamemode == GM_COMMERCIAL) then
        fin = .false.
        select case (gamemap)
        case (15, 31)
          fin = secretexit
        case (6, 11, 20, 30)
          fin = .true.
        end select
        if (fin) then
          call f_start()
          return
        end if
      end if
    end if
    gamestate = GS_LEVEL
    gamemap = wminfo%next + 1
    am_hidesview = .false.
    call g_doloadlevel()
    gameaction = GA_NOTHING
    viewactive = .true.
  end subroutine g_doworlddone

  subroutine g_doscreenshot()
    integer(int32) :: i
    logical :: ex, ok
    character(len=:), allocatable :: fn
    do i = 0, 999
      fn = 'fortdoom' // achar(48 + i / 100) // achar(48 + mod(i / 10, 10)) // achar(48 + mod(i, 10)) // '.bmp'
      inquire (file=fn, exist=ex)
      if (.not. ex) exit
    end do
    call r_screenshot(fn, ok)
    players(consoleplayer)%message = get_text(TXT_SCREENSHOT)
  end subroutine g_doscreenshot

  ! ====================================================================== title loop (01 sec. 7)
  module procedure d_starttitle
    gameaction = GA_NOTHING
    demosequence = -1
    advancedemo = .true.
  end procedure d_starttitle

  subroutine d_doadvancedemo()
    integer(int32) :: nsteps
    players(consoleplayer)%playerstate = PST_LIVE
    advancedemo = .false.
    usergame = .false.
    paused = .false.
    gameaction = GA_NOTHING
    nsteps = 6
    if (gameversion == GV_ULTIMATE .or. gameversion == GV_FINAL) nsteps = 7
    demosequence = mod(demosequence + 1, nsteps)
    select case (demosequence)
    case (0)
      if (gamemode == GM_COMMERCIAL) then
        pagetic = 385
        call s_changemusic(MUS_DM2TTL, .false.)
      else
        pagetic = 170
        call s_changemusic(MUS_INTRO, .false.)
      end if
      gamestate = GS_DEMOSCREEN
      pagename = 'TITLEPIC'
    case (1)
      call g_deferedplaydemo('demo1')
    case (2)
      pagetic = 200
      gamestate = GS_DEMOSCREEN
      pagename = 'CREDIT'
    case (3)
      call g_deferedplaydemo('demo2')
    case (4)
      gamestate = GS_DEMOSCREEN
      if (gamemode == GM_COMMERCIAL) then
        pagetic = 385
        pagename = 'TITLEPIC'
        call s_changemusic(MUS_DM2TTL, .false.)
      else
        pagetic = 200
        if (gameversion >= GV_ULTIMATE) then
          pagename = 'CREDIT'
        else
          pagename = 'HELP2'
        end if
      end if
    case (5)
      call g_deferedplaydemo('demo3')
    case (6)
      call g_deferedplaydemo('demo4')
    end select
  end subroutine d_doadvancedemo

  module procedure d_pagedrawer
    call v_drawpatchname(0, 0, 0, trim(pagename))
  end procedure d_pagedrawer

end submodule g_game
