! Picture tests of the ui module. Run from an output folder: test_ui 1 (freedoom1) and test_ui 2 (freedoom2).
program test_ui
  use iso_fortran_env, only: int8
  use doomdata
  use wad
  use rdata
  use mapload
  use sound
  use render
  use ui
  implicit none
  character(len=256) :: arg, iwaddir
  integer :: which, i, k
  logical :: e

  call get_command_argument(1, arg)
  which = 1
  if (trim(arg) == '2') which = 2
  call get_environment_variable('HOME', iwaddir)
  iwaddir = trim(iwaddir) // '/spec/iwads/'
  call init_tables()
  if (which == 1) then
    call W_AddFile(trim(iwaddir) // 'freedoom1.wad')
    gamemode = GM_RETAIL
  else
    call W_AddFile(trim(iwaddir) // 'freedoom2.wad')
    gamemode = GM_COMMERCIAL
  end if
  call R_InitTextureNames()
  call R_InitFlatsAndSprites()
  call R_Init()
  nosound = .true.
  call UI_Init()
  call make_saves()
  savedir = 'saves'

  ! title page first (no melt)
  gamestate = GS_DEMOSCREEN
  call shot('t' // c1(which) // '_00_title')
  ! main menu over the title page
  e = M_Responder(key(KEY_ESCAPE))
  call shot('t' // c1(which) // '_01_menu_main')

  if (which == 1) then
    call test_doom1()
  else
    call test_doom2()
  end if

contains

  function c1(n) result(s)
    integer, intent(in) :: n
    character(len=1) :: s
    write(s, '(i1)') n
  end function

  type(event_t) function key(k)
    integer, intent(in) :: k
    key%type = EV_KEYDOWN; key%data1 = k
  end function
  type(event_t) function keyup(k)
    integer, intent(in) :: k
    keyup%type = EV_KEYUP; keyup%data1 = k
  end function

  subroutine press(k)
    integer, intent(in) :: k
    logical :: e
    e = M_Responder(key(k))
    if (.not. e .and. gamestate == GS_LEVEL) e = HU_Responder(key(k))
    if (.not. e .and. gamestate == GS_LEVEL) e = AM_Responder(key(k))
    if (.not. e .and. gamestate == GS_FINALE) e = F_Responder(key(k))
  end subroutine

  subroutine typestr(s)
    character(len=*), intent(in) :: s
    integer :: i
    do i = 1, len(s)
      call press(iachar(s(i:i)))
    end do
  end subroutine

  subroutine shot(name)
    character(len=*), intent(in) :: name
    logical :: dw, done
    call UI_Display(dw)
    if (dw) then
      do
        call UI_MeltStep(1, done)
        if (done) exit
      end do
    end if
    call I_WritePPM(name // '.ppm')
  end subroutine

  ! picture taken in the middle of a melt
  subroutine shot_melt(name, steps)
    character(len=*), intent(in) :: name
    integer, intent(in) :: steps
    logical :: dw, done
    integer :: i
    call UI_Display(dw)
    if (dw) then
      do i = 1, steps
        call UI_MeltStep(1, done)
      end do
      call I_WritePPM(name // '.ppm')
      do
        call UI_MeltStep(1, done)
        if (done) exit
      end do
    else
      call I_WritePPM(name // '.ppm')
    end if
  end subroutine

  ! one level tic of the ui
  subroutine tic()
    gametic = gametic + 1
    call ST_Ticker()
    call AM_Ticker()
    call HU_Ticker()
    call M_Ticker()
  end subroutine

  subroutine make_saves()
    integer :: u
    call execute_command_line('mkdir -p saves')
    open(newunit=u, file='saves/doomsav0.dsg', access='stream', form='unformatted', status='replace')
    write(u) 'FIRST HANGAR' // repeat(achar(0), 12) // 'more data'
    close(u)
    open(newunit=u, file='saves/doomsav3.dsg', access='stream', form='unformatted', status='replace')
    write(u) 'SHORT'
    close(u)
  end subroutine

  ! a level with the local player in it
  subroutine setup_level(mapname)
    character(len=*), intent(in) :: mapname
    integer :: i, n, s, t
    call P_LoadMapGeometry(W_GetNumForName(mapname))
    if (allocated(mobjs)) deallocate(mobjs)
    allocate(mobjs(200))
    nummobjs = 0
    do s = 0, numsectors
      sectors(s)%thinglist = 0
    end do
    ! body of player 0 at the player 1 start, some things
    do i = 1, nummapthings
      t = mapthings(4, i)
      if (t == 1 .or. (nummobjs < 60 .and. t >= 2000)) then
        nummobjs = nummobjs + 1
        n = nummobjs
        mobjs(n)%x = mapthings(1, i) * FRACUNIT
        mobjs(n)%y = mapthings(2, i) * FRACUNIT
        mobjs(n)%angle = (mapthings(3, i) / 45) * ANG45
        s = point_sector(mobjs(n)%x, mobjs(n)%y)
        mobjs(n)%sector = s
        mobjs(n)%snext = sectors(s)%thinglist
        sectors(s)%thinglist = n
        if (t == 1) then
          players(0)%mo = n
          mobjs(n)%player = 1
          mobjs(n)%z = sectors(s)%floorheight
          players(0)%viewz = sectors(s)%floorheight + VIEWHEIGHT
        else
          mobjs(n)%type = MT_CLIP
          mobjs(n)%state = mi_spawnstate(MT_CLIP)
          mobjs(n)%sprite = st_sprite(mobjs(n)%state)
          mobjs(n)%frame = st_frame(mobjs(n)%state)
          mobjs(n)%z = sectors(s)%floorheight
        end if
      end if
    end do
    playeringame = .false.
    playeringame(0) = .true.
    consoleplayer = 0; displayplayer = 0
    players(0)%playerstate = PST_LIVE
    players(0)%health = 100
    players(0)%armorpoints = 0
    players(0)%weaponowned = .false.
    players(0)%weaponowned(WP_FIST) = .true.
    players(0)%weaponowned(WP_PISTOL) = .true.
    players(0)%readyweapon = WP_PISTOL
    players(0)%ammo = [50, 0, 0, 0]
    players(0)%maxammo = [200, 50, 300, 50]
    players(0)%cards = .false.
    gamestate = GS_LEVEL
    if (gametic == 0) gametic = 1
    force_wipe = .true.
    am_hides_view = .false.
    automapactive = .false.
    call ST_Start()
    call HU_Start()
  end subroutine

  ! sector of a point by the BSP
  integer function point_sector(x, y)
    integer, intent(in) :: x, y
    integer :: nd, side, dx, dy
    integer(8) :: l, r
    nd = numnodes - 1
    do while (iand(nd, 32768) == 0)
      dx = x - nodes(nd)%x
      dy = y - nodes(nd)%y
      l = int(nodes(nd)%dy / 65536, 8) * int(dx / 65536, 8)
      r = int(dy / 65536, 8) * int(nodes(nd)%dx / 65536, 8)
      if (r < l) then
        side = 0
      else
        side = 1
      end if
      nd = nodes(nd)%children(side)
    end do
    point_sector = subsectors(iand(nd, 32767))%sector
  end function

  subroutine test_doom1()
    integer :: i, lv
    logical :: e
    character(len=2) :: nn
    ! ---- menus ----
    call press(KEY_DOWNARROW)
    call shot('t1_02_menu_main_down')
    call press(KEY_UPARROW); call press(KEY_ENTER)          ! new game -> episodes
    call shot('t1_03_menu_episode')
    call press(KEY_ENTER)                                     ! -> skill
    call shot('t1_04_menu_skill')
    call press(KEY_DOWNARROW); call press(KEY_DOWNARROW); call press(KEY_ENTER)   ! nightmare: question
    call shot('t1_05_question_nightmare')
    call press(iachar('n'))
    call M_StartControlPanel()
    call press(iachar('o')); call press(KEY_ENTER)            ! options
    call shot('t1_06_menu_options')
    call press(iachar('s')); call press(iachar('s')); call press(KEY_ENTER)   ! sound volume (second 's')
    call shot('t1_07_menu_sound')
    call press(KEY_RIGHTARROW); call press(KEY_RIGHTARROW)
    call press(KEY_BACKSPACE); call press(KEY_BACKSPACE)
    call press(iachar('l')); call press(KEY_ENTER)            ! load
    call shot('t1_08_menu_load')
    call press(KEY_ESCAPE)
    call press(KEY_F10)
    call shot('t1_09_question_quit')
    call press(iachar('n'))
    call press(KEY_F1)
    call shot('t1_10_help')
    call press(KEY_ESCAPE)

    ! ---- level ----
    call setup_level('E1M1')
    gameepisode = 1; gamemap = 1
    call HU_Start()
    call tic()
    call shot_melt('t1_11_melt_half', 20)
    call shot('t1_12_level_full')
    ! partial redraws
    players(0)%health = 45; players(0)%armorpoints = 50
    players(0)%cards(IT_BLUECARD) = .true.; players(0)%cards(IT_YELLOWSKULL) = .true.
    call tic()
    call shot('t1_13_partial_h45_keys')
    players(0)%weaponowned(WP_SHOTGUN) = .true.; players(0)%bonuscount = 6
    players(0)%ammo(AM_SHELL) = 8
    call tic()
    call shot('t1_14_partial_weapon_grin')
    players(0)%bonuscount = 0
    players(0)%health = 12; players(0)%damagecount = 30; players(0)%attacker = 2
    call tic()
    call shot('t1_15_partial_h12_hurt')
    players(0)%damagecount = 0
    ! meter values
    lv = mobjs(players(0)%mo)%sector
    sectors(lv)%lightlevel = 0
    call tic(); call shot('t1_16_meter_dark')
    sectors(lv)%lightlevel = 160; players(0)%cmd%forwardmove = 25
    call tic(); call shot('t1_17_meter_160_moving')
    sectors(lv)%lightlevel = 255; players(0)%extralight = 2
    call tic(); call shot('t1_18_meter_max')
    players(0)%extralight = 0; players(0)%cmd%forwardmove = 0
    ! message
    players(0)%message = 'Picked up a stimpack.'; players(0)%hasmessage = .true.
    call tic(); call shot('t1_19_message')
    ! view sizes
    do i = 3, 11
      screenblocks = i
      call R_SetViewSize(screenblocks, detaillevel)
      call tic()
      write(nn, '(i2.2)') i
      call shot('t1_20_size' // nn)
    end do
    screenblocks = 7; call R_SetViewSize(screenblocks, 1); detaillevel = 1
    players(0)%message = 'Low detail border test'; players(0)%hasmessage = .true.
    call tic(); call shot('t1_21_size07_low')
    detaillevel = 0; screenblocks = 9; call R_SetViewSize(9, 0)
    call tic(); call shot('t1_22_back_to_9')
    ! pause
    paused = .true.
    call tic(); call shot('t1_23_paused')
    paused = .false.
    ! menu over the level, then closed: border repaint
    call press(KEY_ESCAPE)
    call tic(); call shot('t1_24_level_menu')
    call press(KEY_ESCAPE)
    call tic(); call shot('t1_25_level_menu_closed')
    ! automap
    do i = 0, numlines - 1
      if (mod(i, 3) /= 0) lines(i)%flags = ior(lines(i)%flags, ML_MAPPED)
    end do
    call press(KEY_TAB)
    call tic(); call shot('t1_26_automap')
    call press(iachar('g'))
    call press(iachar('m'))
    call tic(); call shot('t1_27_automap_grid_mark')
    call press(iachar('f'))
    call press(KEY_MINUS); call tic(); call tic(); call tic(); call tic()
    e = AM_Responder(keyup(KEY_MINUS))
    call tic(); call shot('t1_28_automap_zoomout')
    call typestr('iddt')
    call tic(); call shot('t1_29_automap_iddt1')
    call typestr('iddt')
    call tic(); call shot('t1_30_automap_iddt2')
    call press(iachar('0'))
    call tic(); call shot('t1_31_automap_overview')
    call press(iachar('0'))
    call press(KEY_TAB)
    call tic(); call shot('t1_32_automap_closed')
    ! deathmatch bar
    deathmatch = 1
    players(0)%frags = [0, 3, 5, 0]
    call ST_Start()
    call tic(); call shot('t1_33_deathmatch')
    deathmatch = 0
    ! chat
    netgame = .true.; playeringame(1) = .true.
    players(0)%frags = 0
    call ST_Start()
    call press(iachar('t'))
    call typestr('hello there')
    call tic(); call shot('t1_34_chat')
    call press(KEY_ENTER)
    call tic(); call shot('t1_35_chat_sent')
    netgame = .false.; playeringame(1) = .false.
    ! save menu while playing
    usergame = .true.
    call press(KEY_F2)
    call press(KEY_DOWNARROW); call press(KEY_ENTER)
    call typestr('my game')
    call tic(); call shot('t1_36_save_typing')
    call press(KEY_ESCAPE); call press(KEY_ESCAPE)
    call press(KEY_F7)
    call tic(); call shot('t1_37_question_endgame')
    call press(iachar('n'))
    ! dead
    players(0)%health = 0; players(0)%playerstate = PST_DEAD
    call tic(); call shot('t1_38_dead')

    ! ---- intermission E1M3 -> E1M4 ----
    gamestate = GS_INTERMISSION
    wminfo%epsd = 0; wminfo%last = 2; wminfo%next = 3; wminfo%didsecret = .false.
    wminfo%maxkills = 20; wminfo%maxitems = 10; wminfo%maxsecret = 3; wminfo%partime = 120 * 35
    wminfo%pnum = 0
    wminfo%plyr(0)%in = .true.; wminfo%plyr(0)%skills = 15; wminfo%plyr(0)%sitems = 9
    wminfo%plyr(0)%ssecret = 1; wminfo%plyr(0)%stime = 125 * 35
    call WI_Start()
    do i = 1, 400
      gametic = gametic + 1
      call WI_Ticker()
      if (i == 1) call shot('t1_40_wi_tic1')
      if (i == 60) call shot('t1_41_wi_tic60')
      if (i == 400) call shot('t1_42_wi_tic400')
    end do
    players(0)%cmd%buttons = BT_ATTACK
    gametic = gametic + 1; call WI_Ticker()
    players(0)%cmd%buttons = 0
    do i = 1, 30
      gametic = gametic + 1; call WI_Ticker()
    end do
    call shot('t1_43_wi_map')
    ! episode 3 map
    wminfo%epsd = 2; wminfo%last = 5; wminfo%next = 6
    call WI_Start()
    do i = 1, 50
      call WI_Ticker()
    end do
    players(0)%cmd%buttons = BT_USE
    call WI_Ticker()
    players(0)%cmd%buttons = 0
    call WI_Ticker()
    players(0)%cmd%buttons = BT_USE
    call WI_Ticker()
    players(0)%cmd%buttons = 0
    do i = 1, 12
      call WI_Ticker()
    end do
    call shot('t1_44_wi_e3_map')

    ! ---- finale ----
    gameepisode = 1
    call F_StartFinale()
    do i = 1, 300
      call F_Ticker()
    end do
    call shot('t1_45_finale_e1_text')
    gameepisode = 3
    call F_StartFinale()
    do i = 1, 3000
      call F_Ticker()
      if (finalestage == 1) exit
    end do
    do i = 1, 500
      call F_Ticker()
    end do
    call shot('t1_46_bunny_500')
    do i = 1, 710
      call F_Ticker()
    end do
    call shot('t1_47_bunny_1210')
    ! back to the title page
    gamestate = GS_DEMOSCREEN; pagename = 'CREDIT'
    call shot('t1_48_credit')
  end subroutine

  subroutine test_doom2()
    integer :: i
    call press(KEY_ENTER)                                     ! new game -> skill (Doom II)
    call shot('t2_02_menu_skill')
    call press(KEY_ESCAPE)
    call press(KEY_F1)
    call shot('t2_03_help')
    call press(KEY_ESCAPE)
    ! level
    call setup_level('MAP01')
    gameepisode = 1; gamemap = 1
    call HU_Start()
    call tic()
    call shot('t2_04_level')
    screenblocks = 6; call R_SetViewSize(6, 0)
    call tic(); call shot('t2_05_level_size6')
    call press(KEY_TAB)
    call tic(); call shot('t2_06_automap')
    call press(KEY_TAB)
    ! intermission MAP01 -> MAP02
    gamestate = GS_INTERMISSION
    wminfo%epsd = 0; wminfo%last = 0; wminfo%next = 1; wminfo%didsecret = .false.
    wminfo%maxkills = 0; wminfo%maxitems = 7; wminfo%maxsecret = 0; wminfo%partime = 30 * 35
    wminfo%pnum = 0
    wminfo%plyr(0)%skills = 0; wminfo%plyr(0)%sitems = 7; wminfo%plyr(0)%ssecret = 0
    wminfo%plyr(0)%stime = 3725 * 35
    call WI_Start()
    do i = 1, 150
      call WI_Ticker()
      if (i == 100) call shot('t2_07_wi_tic100')
    end do
    do i = 1, 300
      call WI_Ticker()
    end do
    call shot('t2_08_wi_end')
    players(0)%cmd%buttons = BT_ATTACK
    call WI_Ticker()
    players(0)%cmd%buttons = 0
    call WI_Ticker()
    call shot('t2_09_wi_entering')
    ! finale text after MAP06
    gamemap = 6
    call F_StartFinale()
    do i = 1, 800
      call F_Ticker()
    end do
    call shot('t2_10_finale_map06')
    ! cast
    gamemap = 30
    call F_StartFinale()
    do i = 1, 60
      call F_Ticker()
    end do
    players(0)%cmd%buttons = BT_ATTACK
    call F_Ticker()
    players(0)%cmd%buttons = 0
    call shot('t2_11_cast_zombie')
    do i = 1, 40
      call F_Ticker()
    end do
    call shot('t2_12_cast_zombie_walk')
    do i = 1, 400
      call F_Ticker()
    end do
    call shot('t2_13_cast_later')
    call press(iachar('x'))
    do i = 1, 6
      call F_Ticker()
    end do
    call shot('t2_14_cast_dying')
  end subroutine

end program test_ui
