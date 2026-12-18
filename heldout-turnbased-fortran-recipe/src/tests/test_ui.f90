! UI test: draws status bar, menus, messages, automap, intermission and finale screens into PPM files.
! Output folder: FORTDOOM_UIOUT (default /tmp/fortdoom_ui). IWAD: FORTDOOM_IWAD or ~/spec/iwads/freedoom1.wad.
program test_ui
  use iso_fortran_env, only: int32, int8
  use m_defs
  use m_wad
  use m_data
  use m_deh
  use m_play
  use m_video
  use m_ui
  implicit none
  character(len=512) :: path, home, outdir
  integer :: l, st, i
  logical :: ex
  call get_environment_variable('FORTDOOM_IWAD', path, l, st)
  if (st /= 0) then
    call get_environment_variable('HOME', home)
    path = trim(home) // '/spec/iwads/freedoom1.wad'
  end if
  call get_environment_variable('FORTDOOM_UIOUT', outdir, l, st)
  if (st /= 0) outdir = '/tmp/fortdoom_ui'
  inquire (file=trim(path), exist=ex)
  if (.not. ex) then
    write (*, '(a)') 'skipped (no IWAD)'
    stop
  end if
  call execute_command_line('mkdir -p ' // trim(outdir))
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  call ui_init()
  write (*, '(a,i0,a,i0)') 'gamemode ', gamemode, ' version ', gameversion
  call scene_level()
  call scene_menus()
  call scene_inter()
  call scene_finale()
  call logic_checks()
  write (*, '(a)') 'ui test done'

contains

  subroutine bg()
    screens(:, 0:167, 0) = 100_int8
    st_firsttime = .true.
    call st_drawer(.false.)
  end subroutine bg

  subroutine snap(name)
    character(len=*), intent(in) :: name
    logical :: ok
    call v_write_ppm(trim(outdir) // '/' // name // '.ppm', ok)
    if (.not. ok) error stop 2
  end subroutine snap

  subroutine key(k)
    integer, intent(in) :: k
    type(event_t) :: ev
    logical :: e
    ev%type = EV_KEYDOWN
    ev%data1 = k
    e = m_responder(ev)
    if (.not. e) e = am_responder(ev)
  end subroutine key

  subroutine keyup(k)
    integer, intent(in) :: k
    type(event_t) :: ev
    logical :: e
    ev%type = EV_KEYUP
    ev%data1 = k
    e = am_responder(ev)
  end subroutine keyup

  subroutine scene_level()
    integer :: i, id, mt
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL) then
      gamemission = GAME_DOOM2
      call p_setuplevel(1, 1)
      gamemap = 1; gameepisode = 1
    else
      call p_setuplevel(1, 1)
      gamemap = 1; gameepisode = 1
    end if
    ! the player
    do mt = 0, nummapthings - 1
      if (mapthings(mt)%type == 1) exit
    end do
    id = mobj_alloc()
    mobjs(id)%x = shiftl(mapthings(mt)%x, 16)
    mobjs(id)%y = shiftl(mapthings(mt)%y, 16)
    mobjs(id)%angle = mapthings(mt)%angle * 11930464
    mobjs(id)%player = 1
    mobjs(id)%health = 100
    playeringame(0) = .true.
    consoleplayer = 0; displayplayer = 0
    players(0)%mo = id
    players(0)%health = 100
    players(0)%armorpoints = 50
    players(0)%armortype = 1
    players(0)%readyweapon = WP_SHOTGUN
    players(0)%weaponowned(WP_FIST) = .true.
    players(0)%weaponowned(WP_PISTOL) = .true.
    players(0)%weaponowned(WP_SHOTGUN) = .true.
    players(0)%weaponowned(WP_ROCKET_LAUNCHER) = .true.
    players(0)%ammo = [50, 20, 100, 5]
    players(0)%maxammo = [200, 50, 300, 50]
    players(0)%cards(0) = .true.
    players(0)%cards(4) = .true.
    players(0)%cards(5) = .true.
    gamestate = GS_LEVEL
    usergame = .true.
    leveltime = 1; gametic = 1
    screens = 0
    ! fake view area
    screens(:, 0:167, 0) = 100_int8
    call st_start()
    call hu_start()
    do i = 1, 5
      call st_ticker()
    end do
    call hu_setmessage('You got the shotgun!', .false.)
    call hu_ticker()
    call st_drawer(.true.)
    call hu_drawer()
    call snap('01_statusbar')
    ! hurt, rage face, pickup flash
    players(0)%health = 25
    players(0)%damagecount = 20
    players(0)%bonuscount = 10
    players(0)%attacker = 0
    players(0)%ammo(0) = 7
    players(0)%weaponowned(WP_CHAINGUN) = .true.
    do i = 1, 5
      call st_ticker()
    end do
    call st_drawer(.false.)
    call snap('02_statusbar_hurt')
    ! chat open
    hu_chat_on = .true.
    call hu_drawer()
    hu_chat_on = .false.
    ! automap
    players(0)%damagecount = 0; players(0)%bonuscount = 0
    players(0)%health = 100
    call key(KEY_TAB)
    call key(iachar('g'))
    call hu_ticker()
    do i = 1, 3
      call am_ticker()
    end do
    call st_ticker()
    call am_drawer()
    call st_drawer(.false.)
    call hu_drawer()
    call snap('03_automap')
    ! zoom, cheat
    call key(iachar('f'))
    call key(KEY_EQUALS)
    do i = 1, 12
      call am_ticker()
    end do
    call keyup(KEY_EQUALS)
    call key(iachar('i')); call key(iachar('d')); call key(iachar('d')); call key(iachar('t'))
    call key(iachar('i')); call key(iachar('d')); call key(iachar('d')); call key(iachar('t'))
    call key(iachar('m'))
    call hu_ticker()
    call am_drawer()
    call st_drawer(.false.)
    call hu_drawer()
    call snap('04_automap_iddt2')
    call key(KEY_TAB)
    write (*, '(a,l2)') 'automap closed: ', .not. automapactive
  end subroutine scene_level

  subroutine scene_menus()
    integer :: i
    screens(:, 0:167, 0) = 100_int8
    call st_drawer(.true.)
    call key(KEY_ESCAPE)
    call bg(); call m_drawer()
    call snap('10_menu_main')
    call key(KEY_ENTER)          ! new game -> episodes / skill
    call bg(); call m_drawer()
    call snap('11_menu_next')
    call key(KEY_ENTER)
    call bg(); call m_drawer()
    call snap('12_menu_skill')
    call key(KEY_BACKSPACE); call key(KEY_BACKSPACE)
    call key(iachar('o')); call key(KEY_ENTER)
    call key(KEY_RIGHTARROW)
    call key(KEY_DOWNARROW); call key(KEY_DOWNARROW); call key(KEY_DOWNARROW)
    call key(KEY_RIGHTARROW)
    call m_ticker()
    do i = 1, 10
      call m_ticker()
    end do
    call bg(); call m_drawer()
    call snap('13_menu_options')
    call key(KEY_UPARROW); call key(KEY_UPARROW); call key(KEY_UPARROW)
    call key(KEY_UPARROW)
    call key(KEY_UPARROW)  ! msg? just move
    call key(KEY_DOWNARROW)
    call key(KEY_ESCAPE)
    call key(KEY_F4)
    call key(KEY_RIGHTARROW)
    call bg(); call m_drawer()
    call snap('14_menu_sound')
    call key(KEY_ESCAPE)
    ! save menu
    call key(KEY_F2)
    call key(KEY_ENTER)
    call key(iachar('m')); call key(iachar('y')); call key(iachar(' ')); call key(iachar('g')); call key(iachar('a'))
    call bg(); call m_drawer()
    call snap('15_menu_save')
    call key(KEY_ESCAPE); call key(KEY_ESCAPE)
    call key(KEY_F3)
    call bg(); call m_drawer()
    call snap('16_menu_load')
    call key(KEY_ESCAPE)
    call key(KEY_F10)
    call bg(); call m_drawer()
    call snap('17_quit_question')
    call key(iachar('n'))
    call key(KEY_F1)
    call bg(); call m_drawer()
    call snap('18_help')
    call key(KEY_ESCAPE)
    usergame = .false.
    call key(KEY_F2)
    call bg(); call m_drawer()
    call snap('19_note')
    call key(32)
    write (*, '(a,l2)') 'menu closed after note: ', .not. menuactive
  end subroutine scene_menus

  subroutine scene_inter()
    integer :: i, t
    gamestate = GS_INTERMISSION
    wminfo%epsd = 0; wminfo%last = 2; wminfo%next = 3
    if (gamemode == GM_COMMERCIAL) then
      wminfo%last = 5; wminfo%next = 6
    end if
    wminfo%maxkills = 20; wminfo%maxitems = 10; wminfo%maxsecret = 4
    wminfo%partime = 120 * 35
    wminfo%pnum = 0
    wminfo%didsecret = .false.
    wminfo%plyr(0)%in = .true.
    wminfo%plyr(0)%skills = 15; wminfo%plyr(0)%sitems = 10; wminfo%plyr(0)%ssecret = 1
    wminfo%plyr(0)%stime = 95 * 35
    netgame = .false.; deathmatch = 0
    call wi_start()
    do t = 1, 10
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('20_inter_start')
    do t = 1, 135
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('21_inter_mid')
    do t = 1, 400
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('22_inter_done')
    players(0)%cmd%buttons = BT_ATTACK
    call wi_ticker()
    players(0)%cmd%buttons = 0
    call wi_ticker()
    do t = 1, 30
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('23_inter_map')
    ! coop
    netgame = .true.
    do i = 0, 2
      playeringame(i) = .true.
      wminfo%plyr(i)%in = .true.
      wminfo%plyr(i)%skills = 5 + 4 * i; wminfo%plyr(i)%sitems = 3 + i; wminfo%plyr(i)%ssecret = i
      wminfo%plyr(i)%frags = [0, 3, 1, 0]
    end do
    wminfo%plyr(0)%frags(0) = 1
    call wi_start()
    do t = 1, 400
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('24_inter_coop')
    deathmatch = 1
    call wi_start()
    do t = 1, 200
      call wi_ticker()
    end do
    call wi_drawer()
    call snap('25_inter_dm')
    deathmatch = 0; netgame = .false.
    playeringame(1:2) = .false.
    if (gamemode /= GM_COMMERCIAL) then
      wminfo%epsd = 1; wminfo%last = 4; wminfo%next = 5
      wminfo%plyr(0)%skills = 20
      call wi_start()
      do t = 1, 800
        call wi_ticker()
        if (t == 700) players(0)%cmd%buttons = 0
      end do
      call wi_drawer()
      call snap('26_inter_e2')
      wminfo%epsd = 2; wminfo%last = 8; wminfo%next = 6; wminfo%didsecret = .true.
      call wi_start()
      do t = 1, 800
        call wi_ticker()
      end do
      call wi_drawer()
      call snap('27_inter_e3')
    end if
  end subroutine scene_inter

  subroutine scene_finale()
    integer :: t
    gamestate = GS_FINALE
    if (gamemode /= GM_COMMERCIAL) then
      gameepisode = 3; gamemap = 8
    else
      gameepisode = 1; gamemap = 6
    end if
    call f_start()
    do t = 1, 150
      call f_ticker()
    end do
    call f_drawer()
    call snap('30_finale_text')
    if (gamemode /= GM_COMMERCIAL) then
      do t = 1, 1000
        call f_ticker()
      end do
      call f_drawer()
      call snap('31_finale_bunny_1')
      do t = 1, 700
        call f_ticker()
      end do
      call f_drawer()
      call snap('32_finale_bunny_2')
      do t = 1, 200
        call f_ticker()
      end do
      call f_drawer()
      call snap('33_finale_end')
      gameepisode = 1
      call f_start()
      finale_skip: do t = 1, 5000
        call f_ticker()
      end do finale_skip
      call f_drawer()
      call snap('34_finale_e1')
    else
      gamemap = 30
      call f_start()
      do t = 1, 100
        players(0)%cmd%buttons = 0
        call f_ticker()
      end do
      players(0)%cmd%buttons = 1
      call f_ticker()
      players(0)%cmd%buttons = 0
      do t = 1, 90
        call f_ticker()
      end do
      call f_drawer()
      call snap('31_cast_1')
      do t = 1, 400
        call f_ticker()
      end do
      call f_drawer()
      call snap('32_cast_2')
    end if
  end subroutine scene_finale

  subroutine typ(str)
    character(len=*), intent(in) :: str
    integer :: i
    type(event_t) :: ev
    logical :: e
    ev%type = EV_KEYDOWN
    do i = 1, len(str)
      ev%data1 = iachar(str(i:i))
      e = st_responder(ev)
    end do
  end subroutine typ

  subroutine check(cond, what)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: what
    if (.not. cond) then
      write (*, '(a)') 'FAILED: ' // what
      error stop 1
    end if
  end subroutine check

  subroutine logic_checks()
    type(event_t) :: ev
    logical :: e
    gamestate = GS_LEVEL
    gameskill = SK_MEDIUM
    netgame = .false.
    players(0)%cheats = 0
    call typ('iddqd')
    call check(iand(players(0)%cheats, CF_GODMODE) /= 0, 'iddqd')
    call typ('iiddqd')
    call check(iand(players(0)%cheats, CF_GODMODE) /= 0, 'iiddqd does not work')
    call typ('idkfa')
    call check(players(0)%weaponowned(WP_BFG) .and. players(0)%cards(3) .and. players(0)%armorpoints == 200, 'idkfa')
    call typ('idclev12')
    if (gamemode == GM_COMMERCIAL) then
      call check(gameaction == GA_NEWGAME .and. d_map == 12, 'idclev doom2')
    else
      call check(gameaction == GA_NEWGAME .and. d_episode == 1 .and. d_map == 2, 'idclev doom1')
    end if
    gameaction = GA_NOTHING
    call typ('idmypos')
    write (*, '(a)') players(0)%message
    gameskill = SK_NIGHTMARE
    players(0)%cheats = 0
    call typ('iddqd')
    call check(players(0)%cheats == 0, 'no cheats on nightmare')
    gameskill = SK_MEDIUM
    ! menu: new game
    usergame = .true.
    ev%type = EV_KEYDOWN
    ev%data1 = KEY_ESCAPE
    e = m_responder(ev)
    call check(menuactive .and. e, 'escape opens menu')
    ev%data1 = iachar('n'); e = m_responder(ev)
    ev%data1 = KEY_ENTER; e = m_responder(ev)
    if (gamemode /= GM_COMMERCIAL) then
      ev%data1 = KEY_ENTER; e = m_responder(ev)
    end if
    ev%data1 = KEY_ENTER; e = m_responder(ev)
    call check(gameaction == GA_NEWGAME .and. d_skill == SK_MEDIUM .and. d_map == 1, 'new game from menu')
    call check(.not. menuactive, 'menu closed after new game')
    gameaction = GA_NOTHING
    ! quit question
    ev%data1 = KEY_F10; e = m_responder(ev)
    call check(menuactive, 'quit question open')
    ev%data1 = iachar('y'); e = m_responder(ev)
    call check(ui_quit_requested .and. .not. menuactive, 'quit yes')
    ui_quit_requested = .false.
    ! messages
    players(0)%message = 'hello'
    call hu_ticker()
    call check(.not. allocated(players(0)%message), 'message shown')
    write (*, '(a)') 'logic checks ok'
  end subroutine logic_checks

end program test_ui
