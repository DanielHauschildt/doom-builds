! The game loop's rules: starting games and levels, commands, recordings, cheats (chapters 01 and 12).
module m_game
  use m_sim
  use m_ctl
  use m_ui
  use m_menu
  use m_inter
  use m_save
  use m_know
  use m_scene, only: cam_tick
  implicit none
  public
  ! keys, by their numbers in the settings file
  integer :: key_right = 77, key_left = 75, key_up = 72, key_down = 80, key_sl = 51, key_sr = 52, key_fire = 29, key_use = 57, key_strafe = 56, key_speed = 54
  integer :: key_dive = 46, key_pause = 69, key_spy = 88, key_demoquit = 16, key_weapon(8) = [2, 3, 4, 5, 6, 7, 8, 9], key_prevw = 0, key_nextw = 0
  integer :: mb_fire = 0, mb_strafe = -1, mb_forward = 2, mb_dive = 1, mb_speed = 3, mb_sl = -1, mb_sr = -1, mb_tl = -1, mb_tr = -1, mb_back = -1, mb_use = -1
  integer :: mb_prevw = -1, mb_nextw = -1, usemouse = 1, usejoy = 0, dclickuse = 1, numch = 8
  integer :: jb_fire = 0, jb_strafe = 1, jb_use = 3, jb_speed = 2, jb_sl = -1, jb_sr = -1, jb_prevw = -1, jb_nextw = -1
  logical :: down(0:127) = .false., mbut(-1:15) = .false., jbut(-1:31) = .false.
  integer :: mousex = 0, mousey = 0, joyx = 0, joyy = 0, joys = 0
  integer :: turnheld = 0, dcstate(2) = 0, dctime(2) = 0, dcclicks(2) = 0, nextweap = 0, carry = 0
  integer :: fwdmove(0:1) = [25, 50], sidemove(0:1) = [24, 40], ticdup = 1
  logical :: shiftdown = .false., altdown = .false.
  ! aiming in views 2 and 3
  logical :: mouseaim = .false.
  integer :: ptrx = 320, ptry = 100, sincemouse = 1000
  logical :: lastwasdive = .false.
  ! commands that wait
  type(cmd_t) :: cmdq(0:15)
  integer :: cmdmade = 0, cmdused = 0
  ! recordings
  integer(int8), allocatable :: dbuf(:)                    ! 0-based
  integer :: dpos = 0, dsize = 0, dmax = 131072
  character(len=:), allocatable :: demoname, recname
  logical :: demoisfile = .false., ended = .false.         ! ended: the program is to stop after a recording
  logical :: turbo(0:3) = .false.
  integer :: nextmap = 1, prevskill = 0
  integer :: titletics = 0
  logical :: titlenext = .false.
  character(len=8) :: titlepage = 'TITLEPIC'
  integer :: cprog(NUMCHEAT) = 0, cparam(2) = 0
  logical :: shot = .false.                                ! a picture of the screen is wanted
  integer :: startdm = 0
  logical :: p_respawn = .false., p_fast = .false., p_nomon = .false.
contains
  ! ------------------------------------------------------------------ characters of the keys
  pure character(len=1) function keychar(k)
    integer, intent(in) :: k
    character(len=58), parameter :: t = '  1234567890-=  qwertyuiop[]  asdfghjkl;''` \zxcvbnm,./ * '
    keychar = achar(0)
    if (k == 57) then; keychar = ' '; return; end if
    if (k == 74) then; keychar = '-'; return; end if
    if (k == 78) then; keychar = '='; return; end if
    if (k < 2 .or. k > 53) return
    if (k == 14 .or. k == 15 .or. k == 28 .or. k == 29 .or. k == 42) return
    keychar = t(k+1:k+1)
  end function keychar
  ! ------------------------------------------------------------------ starting
  subroutine fastrules(old)                                ! chapter 01 §4.4
    integer, intent(in) :: old
    integer :: i
    if (fastparm .or. (gskill == 4 .and. old /= 4)) then
      do i = 477, 489; st_tics(i) = shifta(st_tics(i), 1); end do
      ti_speed(MT_baron_shot) = 20*FU; ti_speed(MT_cacodemon_shot) = 20*FU; ti_speed(MT_imp_shot) = 20*FU
    else if (gskill /= 4 .and. old == 4) then
      do i = 477, 489; st_tics(i) = shiftl(st_tics(i), 1); end do
      ti_speed(MT_baron_shot) = 15*FU; ti_speed(MT_cacodemon_shot) = 10*FU; ti_speed(MT_imp_shot) = 10*FU
    end if
  end subroutine fastrules
  subroutine initnew(skill0, ep0, map0)                    ! chapter 01 §4.1
    integer, intent(in) :: skill0, ep0, map0
    integer :: skill, ep, map, p
    skill = min(skill0, 4); ep = ep0; map = map0
    paused = .false.
    if (version >= V_ULT) then
      if (ep == 0) ep = 4
    else
      ep = max(1, min(3, ep))
    end if
    if (edition == ED_SHAREWARE .and. ep > 1) ep = 1
    map = max(1, map); if (edition /= ED_DOOM2) map = min(9, map)
    prnd = 0; mrnd = 0
    respawnmon = skill == 4 .or. respawnparm
    p = gskill; gskill = skill; call fastrules(p)
    do p = 0, 3; pl(p)%life = 2; end do
    usergame = .true.; demoplay = .false.; viewactive = .true.
    if (automap) call am_close()
    gepisode = ep; gmap = map
    call choosesky()
    call loadlevel()
  end subroutine initnew
  subroutine choosesky()
    if (edition == ED_DOOM2) then
      if (gmap < 12) then; skytex = texnum('SKY1'); else if (gmap < 21) then; skytex = texnum('SKY2'); else; skytex = texnum('SKY3'); end if
    else
      skytex = texnum('SKY'//achar(48 + merge(gepisode, 1, gepisode >= 1 .and. gepisode <= 4)))
    end if
  end subroutine choosesky
  subroutine loadlevel()
    integer :: p
    integer, parameter :: e4(9) = [MUS_e3m4, MUS_e3m2, MUS_e3m3, MUS_e1m5, MUS_e2m7, MUS_e2m4, MUS_e2m6, MUS_e2m5, MUS_e1m9]
    wantmelt = .true.; gstate = GS_LEVEL
    if (version == V_FINAL2 .or. version == V_CHEX) call choosesky()
    do p = 0, 3
      if (ingame(p) .and. pl(p)%life == 1) pl(p)%life = 2
      pl(p)%frags = 0; turbo(p) = .false.
    end do
    if (edition == ED_DOOM2) then
      music = MUS_runnin + gmap - 1
    else if (gepisode >= 4) then
      music = e4(gmap)
    else
      music = MUS_e1m1 + (gepisode - 1)*9 + gmap - 1
    end if
    musicchange = .true.
    call setuplevel()
    vplayer = lplayer; gaction = GA_NONE
    call releaseall()
    sendpause = .false.; sendsave = .false.; paused = .false.
    levelstarted = .true.
  end subroutine loadlevel
  subroutine releaseall()
    down = .false.; mbut = .false.; jbut = .false.; mousex = 0; mousey = 0; joyx = 0; joyy = 0; joys = 0
  end subroutine releaseall
  subroutine localspawn()                                  ! the local player got a body
    call st_start(); call hud_start()
  end subroutine localspawn
  ! ------------------------------------------------------------------ recordings
  subroutine start_demo()                                  ! gaction GA_PLAYDEMO
    integer :: l, p, u, ios, skill, ep, map
    character(len=:), allocatable :: f
    logical :: there
    integer(int8), pointer, contiguous :: b(:)
    gaction = GA_NONE
    if (allocated(dbuf)) deallocate (dbuf)
    there = .false.
    if (demoisfile) then
      f = demoname
      if (len(f) < 4) then; f = f//'.lmp'; else if (lower(f(len(f)-3:)) /= '.lmp') then; f = f//'.lmp'; end if
      inquire (file=f, exist=there)
      if (.not. there) then; inquire (file=demoname, exist=there); if (there) f = demoname; end if
      if (there) then
        open (newunit=u, file=f, access='stream', form='unformatted', status='old', action='read', iostat=ios)
        if (ios /= 0) then
          there = .false.
        else
          inquire (unit=u, size=dsize); allocate (dbuf(0:max(dsize, 1)-1)); if (dsize > 0) read (u, iostat=ios) dbuf(0:dsize-1); close (u)
        end if
      end if
    end if
    if (.not. there) then
      l = getlump(demoname); b => ldata(l); dsize = size(b); allocate (dbuf(0:max(dsize, 1)-1)); if (dsize > 0) dbuf(0:dsize-1) = b
    end if
    if (dsize < 13) call fatal('Demo '//demoname//' is too short')
    p = iand(int(dbuf(0)), 255)
    if (p /= vernum() .or. version == V_12) call fatal('Demo is from a different game version! (read '//itoa(p)//', should be '//itoa(vernum())//')')
    skill = u8(dbuf(1)); ep = u8(dbuf(2)); map = u8(dbuf(3)); deathmatch = u8(dbuf(4))
    respawnparm = dbuf(5) /= 0; fastparm = dbuf(6) /= 0; nomonsters = dbuf(7) /= 0; lplayer = iand(int(dbuf(8)), 3)
    do p = 0, 3; ingame(p) = dbuf(9+p) /= 0; end do
    netgame = ingame(1) .or. parm('-solo-net') > 0 .or. parm('-netdemo') > 0
    dpos = 13
    call initnew(skill, ep, map)
    usergame = .false.; demoplay = .true.
  end subroutine start_demo
  logical function read_cmd(c)                             ! false: the recording has ended
    type(cmd_t), intent(inout) :: c
    read_cmd = .false.
    if (dpos >= dsize) return
    if (dbuf(dpos) == -128) return
    if (dpos + 3 >= dsize) return
    c%fwd = dbuf(dpos); c%side = dbuf(dpos+1); c%turn = shiftl(int(dbuf(dpos+2)), 8); c%btn = u8(dbuf(dpos+3))
    dpos = dpos + 4; read_cmd = .true.
  end function read_cmd
  subroutine end_demo()
    demoplay = .false.; netgame = .false.; deathmatch = 0; ingame(1:3) = .false.
    respawnparm = .false.; fastparm = .false.; nomonsters = .false.; lplayer = 0
    if (singledemo) then; ended = .true.; else; wanttitle = .false.; titlestep = titlestep + 1; titlenext = .true.; end if
  end subroutine end_demo
  subroutine start_record()
    integer :: p
    if (allocated(dbuf)) deallocate (dbuf)
    allocate (dbuf(0:dmax + 63)); dpos = 0; demorec = .true.
    call putb(vernum()); call putb(gskill); call putb(gepisode); call putb(gmap); call putb(deathmatch)
    call putb(merge(1, 0, respawnparm)); call putb(merge(1, 0, fastparm)); call putb(merge(1, 0, nomonsters)); call putb(lplayer)
    do p = 0, 3; call putb(merge(1, 0, ingame(p))); end do
  end subroutine start_record
  subroutine putb(v)
    integer, intent(in) :: v
    dbuf(dpos) = transfer(v, dbuf(0)); dpos = dpos + 1
  end subroutine putb
  subroutine stop_record()
    integer :: u, ios
    if (.not. demorec) return
    demorec = .false.; call putb(128)
    open (newunit=u, file=recname, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios == 0) then; write (u) dbuf(0:dpos-1); close (u); print '(a)', 'Demo '//recname//' recorded'; else; print '(a)', 'cannot write '//recname; end if
    ended = .true.
  end subroutine stop_record
  subroutine write_cmd(c)
    type(cmd_t), intent(inout) :: c
    integer :: t
    if (down(key_demoquit) .or. dpos > dmax - 16 .or. c%fwd == -128) then; call stop_record(); return; end if
    t = iand(shifta(c%turn + 128, 8), 255)
    call putb(iand(c%fwd, 255)); call putb(iand(c%side, 255)); call putb(t); call putb(c%btn)
    c%turn = shiftl(t, 8); if (c%turn > 32767) c%turn = c%turn - 65536
  end subroutine write_cmd
  ! ------------------------------------------------------------------ the end of a level
  subroutine complete_level()                              ! chapter 01 §6.2
    integer :: p
    gaction = GA_NONE
    do p = 0, 3
      if (.not. ingame(p)) cycle
      associate (q => pl(p))
        q%power = 0; q%key = .false.; if (q%mo /= 0) mo(q%mo)%flags = iand(mo(q%mo)%flags, not(MF_shadowed))
        q%extralight = 0; q%fixedcm = 0; q%dmgcount = 0; q%bonus = 0
      end associate
    end do
    if (automap) call am_close()
    if (edition /= ED_DOOM2) then
      if (gmap == 8 .or. (version == V_CHEX .and. gmap == 5)) then; gaction = GA_VICTORY; return; end if
      if (gmap == 9) pl(:)%didsecret = .true.
    end if
    wsecret = pl(lplayer)%didsecret; wep = gepisode; wlast = gmap
    if (edition == ED_DOOM2) then
      if (secretexit) then
        if (gmap == 15) nextmap = 31
        if (gmap == 31) nextmap = 32
      else
        select case (gmap)
        case (31, 32); nextmap = 16
        case default; nextmap = gmap + 1
        end select
      end if
    else if (secretexit) then
      nextmap = 9
    else if (gmap == 9) then
      select case (gepisode)
      case (1); nextmap = 4
      case (2); nextmap = 6
      case (3); nextmap = 7
      case (4); nextmap = 3
      end select
    else
      nextmap = gmap + 1
    end if
    wnext = nextmap
    wtotk = totkills; wtoti = totitems; wtots = totsecrets
    if (edition == ED_DOOM2) then
      wpar = 35*cpars(min(gmap, 32)); if (gmap == 33) wpar = -168538955
    else if (gepisode < 4) then
      wpar = 35*pars(gmap, max(1, gepisode))
    else
      wpar = 35*cpars(gmap + 1)
    end if
    do p = 0, 3
      wk(p) = pl(p)%kills; wi(p) = pl(p)%items; ws(p) = pl(p)%secrets; wfr(:, p) = pl(p)%frags
    end do
    wt = leveltime; wpainted = share()
    gstate = GS_INTER; viewactive = .false.
    music = merge(MUS_dm2int, MUS_inter, edition == ED_DOOM2); musicchange = .true.
    call inter_start()
  end subroutine complete_level
  subroutine load_game()
    integer :: skill, ep, map, time, p
    logical :: ok, who(0:3)
    gaction = GA_NONE
    call load_open(savefile(loadslot), ok, skill, ep, map, who, time)
    if (.not. ok) return
    ingame = who; gskill = skill
    p = sp; call initnew(skill, ep, map); sp = p
    leveltime = time
    call load_rest()
    call localspawn()
  end subroutine load_game
  ! ------------------------------------------------------------------ one tic (chapter 01 §3.1)
  subroutine run_tic()
    integer :: p
    type(cmd_t) :: c
    logical :: got
    if (wanttitle) then; wanttitle = .false.; titlestep = 0; titlenext = .true.; usergame = .false.; end if
    if (titlenext) call title_step()
    do p = 0, 3
      if (ingame(p) .and. pl(p)%life == 2 .and. gstate == GS_LEVEL) call reborn(p)
    end do
    do while (gaction /= GA_NONE)
      select case (gaction)
      case (GA_LOADLEVEL); call loadlevel()
      case (GA_NEWGAME)
        demoplay = .false.; netgame = .false.; deathmatch = 0; ingame = [.true., .false., .false., .false.]; lplayer = 0
        respawnparm = .false.; fastparm = .false.; nomonsters = .false.; gaction = GA_NONE
        singledemo = .false.
        call initnew(g_skill, g_episode, g_map)
      case (GA_LOADGAME); call load_game()
      case (GA_SAVEGAME)
        call save_game(savefile(saveslot), savedesc, got); gaction = GA_NONE; savedesc = ''
        if (got) call setmsg(lplayer, text('game saved'))
      case (GA_PLAYDEMO); call start_demo()
      case (GA_COMPLETED); call complete_level()
      case (GA_VICTORY); call finale_start()
      case (GA_WORLDDONE); gmap = wnext; viewactive = .true.; gaction = GA_NONE; call loadlevel()
      case (GA_SHOT); gaction = GA_NONE; shot = .true.; call setmsg(lplayer, text('screenshot'))
      case default; gaction = GA_NONE
      end select
    end do
    c = cmd_t()
    if (cmdused < cmdmade) then; c = cmdq(iand(cmdused, 15)); cmdused = cmdused + 1; end if
    do p = 0, 3
      if (.not. ingame(p)) cycle
      associate (q => pl(p)%cmd)
        if (p == lplayer) then; q = c; else if (.not. demoplay) then; q = cmd_t(); end if
        if (demoplay) then
          if (.not. read_cmd(q)) then
            call end_demo(); if (ended) return
          end if
        end if
        if (demorec) then; call write_cmd(q); if (ended) return; end if
        if (q%fwd > 50) turbo(p) = .true.
        if (iand(gametic, 31) == 0 .and. iand(shiftr(gametic, 5), 3) == p .and. turbo(p)) then
          call setmsg(lplayer, turboname(p)//' is turbo!'); turbo(p) = .false.
        end if
      end associate
    end do
    do p = 0, 3
      if (.not. ingame(p)) cycle
      if (iand(pl(p)%cmd%btn, 128) == 0) cycle
      select case (iand(pl(p)%cmd%btn, 3))
      case (1); paused = .not. paused
      case (2)
        if (savedesc == '') savedesc = 'NET GAME'
        saveslot = iand(shiftr(pl(p)%cmd%btn, 2), 7); gaction = GA_SAVEGAME
      end select
    end do
    sndtime = sndtime + 1
    select case (gstate)
    case (GS_LEVEL)
      do p = 1, nmo; mo(p)%ox = mo(p)%x; mo(p)%oy = mo(p)%y; end do
      call level_tick()
      if (.not. nodraw) then
        do p = 0, 3; if (ingame(p)) call know_update(p); end do
        call cam_tick()
      end if
      call st_tick(); call am_tick(); call hud_tick()
      if (am_fed) then; am_fed = .false.; call cheats(achar(0)); end if
    case (GS_INTER); call inter_tick()
    case (GS_FINALE); call finale_tick()
    case (GS_DEMO)
      titletics = titletics - 1; if (titletics < 0) then; titlestep = titlestep + 1; titlenext = .true.; end if
    end select
  end subroutine run_tic
  function turboname(p) result(r)
    integer, intent(in) :: p
    character(len=:), allocatable :: r
    select case (p)
    case (0); r = 'Green: '
    case (1); r = 'Indigo: '
    case (2); r = 'Brown: '
    case default; r = 'Red: '
    end select
  end function turboname
  ! ------------------------------------------------------------------ title loop (chapter 01 §7)
  subroutine title_step()
    integer :: n
    titlenext = .false.
    pl(lplayer)%life = 0; usergame = .false.; paused = .false.; gaction = GA_NONE
    n = merge(7, 6, version == V_ULT .or. version == V_FINAL)
    titlestep = mod(titlestep, n)
    select case (titlestep)
    case (0)
      call page('TITLEPIC', merge(385, 170, edition == ED_DOOM2)); music = merge(MUS_dm2ttl, MUS_intro, edition == ED_DOOM2); musicchange = .true.
    case (1); call demo('DEMO1')
    case (2); call page('CREDIT', 200)
    case (3); call demo('DEMO2')
    case (4)
      if (edition == ED_DOOM2) then; call page('TITLEPIC', 385); music = MUS_dm2ttl; musicchange = .true.
      else if (version >= V_ULT) then; call page('CREDIT', 200); else; call page('HELP2', 200); end if
    case (5); call demo('DEMO3')
    case (6); call demo('DEMO4')
    end select
  contains
    subroutine page(nm, t)
      character(len=*), intent(in) :: nm
      integer, intent(in) :: t
      titlepage = nm; titletics = t; gstate = GS_DEMO
    end subroutine page
    subroutine demo(nm)
      character(len=*), intent(in) :: nm
      demoname = nm; demoisfile = .false.; gaction = GA_PLAYDEMO
    end subroutine demo
  end subroutine title_step
  ! ------------------------------------------------------------------ input
  ! kind 1: key down, 2: key up
  subroutine key_event(k, isdown, repeated)
    integer, intent(in) :: k
    logical, intent(in) :: isdown, repeated
    character(len=1) :: c
    logical :: used
    if (k < 1 .or. k > 127) return
    if (edition == ED_DOOM2) then; if (findlump('MAP01') < 0) return; end if
    if (k == 54) shiftdown = isdown
    if (k == 56) altdown = isdown
    c = keychar(k)
    if (isdown) then
      used = menu_key(k, c)
      if (used) return
    end if
    if (repeated .and. .not. chaton) return
    if (gstate == GS_LEVEL .and. isdown .and. .not. repeated) then
      if (k == key_spy .and. (singledemo .or. deathmatch == 0)) then
        do; vplayer = iand(vplayer + 1, 3); if (ingame(vplayer) .or. vplayer == lplayer) exit; end do
        levelstarted = .true.; return
      end if
      if (k == 14 .and. .not. menu_open .and. .not. chaton) then; view = iand(view + 1, 3); levelstarted = .true.; return; end if
    end if
    if (gaction == GA_NONE .and. .not. singledemo .and. (demoplay .or. gstate == GS_DEMO)) then
      if (isdown) call menu_open_()
      return
    end if
    if (gstate == GS_LEVEL) then
      if (isdown) then
        if (hud_key(merge(achar(8), c, k == 14), k == 28, shiftdown, altdown)) return
        if (.not. repeated) call cheats(c)
      end if
      if (am_key(k, c, isdown)) then; call feed(); return; end if
      call feed()
    end if
    if (gstate == GS_FINALE .and. isdown) then; if (finale_key()) return; end if
    if (isdown) then
      if (k == key_pause) then; sendpause = .true.; return; end if
      if (k == key_prevw .and. k /= 0) nextweap = -1
      if (k == key_nextw .and. k /= 0) nextweap = 1
      down(k) = .true.
      if (k == key_fire .and. sincemouse >= 70) mouseaim = .false.
    else
      down(k) = .false.
    end if
  contains
    subroutine feed()
      if (am_fed) then; am_fed = .false.; call cheats(achar(0)); end if
    end subroutine feed
  end subroutine key_event
  subroutine mouse_event(buttons, dx, dy)                  ! dy: forward is positive
    integer, intent(in) :: buttons, dx, dy
    integer :: i
    integer, save :: wait = 0, sumx = 0, sumy = 0, lastt = 0
    if (usemouse == 0) return
    if (menu_open .or. qkind >= 0) then
      i = 0
      if (sndtime < wait .and. wait - sndtime < 100) return
      sumy = sumy + dy
      if (sumy > 30) then; i = 72; sumy = 0; end if
      if (sumy < -30) then; i = 80; sumy = 0; end if
      if (i /= 0) wait = sndtime + 5
      sumx = sumx + dx
      if (sumx > 30) then; i = 77; sumx = 0; wait = sndtime + 5; end if
      if (sumx < -30) then; i = 75; sumx = 0; wait = sndtime + 5; end if
      if (btest(buttons, 0)) then; i = 28; wait = sndtime + 15; end if
      if (btest(buttons, 1)) then; i = 14; wait = sndtime + 15; end if
      if (i /= 0) then; if (menu_key(i, achar(0))) return; end if
      if (i == 0) return
    end if
    if (gaction == GA_NONE .and. .not. singledemo .and. (demoplay .or. gstate == GS_DEMO)) then
      if (buttons /= 0) call menu_open_()
      return
    end if
    if (aimview()) then
      if (dx /= 0 .or. dy /= 0 .or. any([(btest(buttons, i) .and. .not. mbut(i), i = 0, 7)])) then; mouseaim = .true.; sincemouse = 0; end if
    end if
    do i = 0, 7
      if (btest(buttons, i) .and. .not. mbut(i)) then
        if (i == mb_prevw) nextweap = -1
        if (i == mb_nextw) nextweap = 1
      end if
      mbut(i) = btest(buttons, i)
    end do
    if (aimview()) then
      ptrx = max(0, min(639, ptrx + dx*(mousesens + 5)/10)); ptry = max(0, min(335, ptry - dy*(mousesens + 5)/10))
      mousex = 0; mousey = 0
    else
      mousex = dx*(mousesens + 5)/10; mousey = dy*(mousesens + 5)/10
    end if
  end subroutine mouse_event
  logical function aimview()                               ! the controls of views 2 and 3 hold
    aimview = view >= 2 .and. gstate == GS_LEVEL .and. vplayer == lplayer .and. .not. demoplay
  end function aimview
  logical function key(k)
    integer, intent(in) :: k
    key = .false.; if (k > 0 .and. k < 128) key = down(k)
  end function key
  logical function mb(b)
    integer, intent(in) :: b
    mb = .false.; if (b >= 0 .and. b < 16) mb = mbut(b)
  end function mb
  logical function jb(b)
    integer, intent(in) :: b
    jb = .false.; if (b >= 0 .and. b < 32) jb = jbut(b)
  end function jb
  subroutine make_cmd()                                    ! chapter 01 §2.5
    type(cmd_t) :: c
    integer :: run, i, f, s, t, sp1, w
    logical :: strafe, av
    if (cmdmade - cmdused >= 15) return
    c = cmd_t()
    c%cons = 0
    run = merge(1, 0, key(key_speed) .or. mb(mb_speed) .or. jb_speed >= 20 .or. jb(jb_speed))
    strafe = key(key_strafe) .or. mb(mb_strafe) .or. jb(jb_strafe)
    av = aimview()
    f = 0; s = 0; t = 0
    if (sincemouse < 100000) sincemouse = sincemouse + 1
    if (av) then
      call aimcmd(run, strafe, f, s, t)
      turnheld = 0
    else
      if (key(key_right) .or. key(key_left) .or. mb(mb_tl) .or. mb(mb_tr) .or. joyx /= 0) then; turnheld = turnheld + ticdup; else; turnheld = 0; end if
      sp1 = 320; if (turnheld >= 6) sp1 = merge(1280, 640, run == 1)
      if (strafe) then
        if (key(key_right) .or. mb(mb_tr)) s = s + sidemove(run)
        if (key(key_left) .or. mb(mb_tl)) s = s - sidemove(run)
        if (joyx > 0) s = s + sidemove(run)
        if (joyx < 0) s = s - sidemove(run)
      else
        if (key(key_right) .or. mb(mb_tr)) t = t - sp1
        if (key(key_left) .or. mb(mb_tl)) t = t + sp1
        if (joyx > 0) t = t - sp1
        if (joyx < 0) t = t + sp1
      end if
      if (key(key_up)) f = f + fwdmove(run)
      if (key(key_down)) f = f - fwdmove(run)
      if (joyy < 0) f = f + fwdmove(run)
      if (joyy > 0) f = f - fwdmove(run)
      if (key(key_sl) .or. mb(mb_sl) .or. jb(jb_sl)) s = s - sidemove(run)
      if (key(key_sr) .or. mb(mb_sr) .or. jb(jb_sr)) s = s + sidemove(run)
      if (joys < 0) s = s - sidemove(run)
      if (joys > 0) s = s + sidemove(run)
    end if
    c%chat = unqueue()
    if (key(key_fire) .or. mb(mb_fire) .or. jb(jb_fire)) c%btn = ior(c%btn, 1)
    if (key(key_use) .or. mb(mb_use) .or. jb(jb_use)) then; c%btn = ior(c%btn, 2); dcclicks(1) = 0; end if
    if (key(key_dive) .or. mb(mb_dive)) c%btn = ior(c%btn, 64)
    if (jb(jb_prevw)) nextweap = -1
    if (jb(jb_nextw)) nextweap = 1
    if (gstate == GS_LEVEL .and. nextweap /= 0) then
      w = cycleweapon(nextweap); c%btn = ior(c%btn, ior(4, shiftl(w, 3)))
    else
      do i = 1, 8
        if (key(key_weapon(i))) then; c%btn = ior(c%btn, ior(4, shiftl(i - 1, 3))); exit; end if
      end do
    end if
    nextweap = 0
    if (.not. av) then
      if (mb(mb_forward)) f = f + fwdmove(run)
      if (mb(mb_back)) f = f - fwdmove(run)
      if (dclickuse /= 0) then
        call dclick(1, mb(mb_forward)); call dclick(2, mb(mb_strafe) .or. jb(jb_strafe))
      end if
      f = f + mousey
      if (strafe) then; s = s + mousex*2; else; t = t - mousex*8; end if
    end if
    mousex = 0; mousey = 0
    f = max(-fwdmove(1), min(fwdmove(1), f)); s = max(-fwdmove(1), min(fwdmove(1), s))
    c%fwd = s8(f); c%side = s8(s)
    if (sendpause) then; sendpause = .false.; c%btn = 129; end if
    if (sendsave) then; sendsave = .false.; sendpause = .false.; c%btn = 130 + 4*saveslot; end if
    c%turn = s16(t)
    if (demorec .or. parm('-shorttics') > 0) then
      if (av) carry = 0
      i = s16(c%turn + carry); w = s16(shiftl(shifta(i + 128, 8), 8)); carry = s16(i - w); c%turn = w
      if (av) carry = 0
    end if
    cmdq(iand(cmdmade, 15)) = c; cmdmade = cmdmade + 1
  contains
    subroutine dclick(n, isd)
      integer, intent(in) :: n
      logical, intent(in) :: isd
      integer :: st
      st = merge(1, 0, isd)
      if (st /= dcstate(n) .and. dctime(n) > 1) then
        dcstate(n) = st; if (st == 1) dcclicks(n) = dcclicks(n) + 1
        if (dcclicks(n) == 2) then; c%btn = ior(c%btn, 2); dcclicks(n) = 0; else; dctime(n) = 0; end if
      else
        dctime(n) = dctime(n) + ticdup
        if (dctime(n) > 20) then; dcclicks(n) = 0; dcstate(n) = 0; end if
      end if
    end subroutine dclick
  end subroutine make_cmd
  pure integer function s8(v)
    integer, intent(in) :: v
    s8 = iand(v, 255); if (s8 > 127) s8 = s8 - 256
  end function s8
  pure integer function s16(v)
    integer, intent(in) :: v
    s16 = iand(v, 65535); if (s16 > 32767) s16 = s16 - 65536
  end function s16
  integer function cycleweapon(d)                          ! chapter 01 §2.6
    integer, intent(in) :: d
    integer, parameter :: o(0:8) = [0, 7, 1, 2, 8, 3, 4, 5, 6]
    integer :: i, s, w
    w = pl(lplayer)%pend; if (w == 10) w = pl(lplayer)%ready
    do i = 0, 8; if (o(i) == w) exit; end do
    i = min(i, 8); s = i
    do
      i = modulo(i + d, 9)
      if (i == s .or. can(o(i))) exit
    end do
    cycleweapon = o(i); if (cycleweapon == 7) cycleweapon = 0
    if (cycleweapon == 8) cycleweapon = 2
  contains
    logical function can(x)
      integer, intent(in) :: x
      can = hasweapon(lplayer, x)
      if (x == 8 .and. edition /= ED_DOOM2) can = .false.
      if ((x == 5 .or. x == 6) .and. edition == ED_SHAREWARE) can = .false.
      if (x == 0 .and. pl(lplayer)%own(7) .and. pl(lplayer)%power(1) == 0) can = .false.
    end function can
  end function cycleweapon
  ! the controls of views 2 and 3 (VARIANT-views §4)
  subroutine aimcmd(run, strafe, f, s, t)
    integer, intent(in) :: run
    logical, intent(in) :: strafe
    integer, intent(out) :: f, s, t
    integer :: dx, dy, i, cur, want, b, o, size1
    real(real64) :: ma, px, py, z, a1, b2, ex, ny, d
    logical :: moving
    f = 0; s = 0; t = 0
    b = pl(lplayer)%mo; if (b == 0) return
    dx = 0; dy = 0
    if (key(key_right) .or. key(32) .or. key(key_sr) .or. joyx > 0) dx = dx + 1   ! D
    if (key(key_left) .or. key(30) .or. key(key_sl) .or. joyx < 0) dx = dx - 1    ! A
    if (key(key_up) .or. key(17) .or. joyy < 0) dy = dy + 1                       ! W
    if (key(key_down) .or. key(31) .or. joyy > 0) dy = dy - 1                     ! S
    moving = dx /= 0 .or. dy /= 0
    cur = mo(b)%angle
    do i = cmdused, cmdmade-1; cur = cur + shiftl(cmdq(iand(i, 15))%turn, 16); end do
    want = cur
    ma = 0
    if (moving) then
      ma = atan2(real(dy, real64), real(dx, real64))*45/atan(1.0_real64)
      ma = ma + merge(-45, 0, view == 2 .and. .not. automap)
    end if
    if (mouseaim) then
      px = mo(b)%x/65536.0_real64; py = mo(b)%y/65536.0_real64
      o = pick(ptrx, ptry)
      if (o > 0) then; if (.not. mo(o)%alive .or. iand(mo(o)%flags, MF_shootable) == 0 .or. mo(o)%health <= 0 .or. o == b) o = 0; end if
      if (o > 0) then
        ex = mo(o)%x/65536.0_real64 - px; ny = mo(o)%y/65536.0_real64 - py
      else
        z = 0.5_real64*(zoom + 1)
        a1 = (ptrx - 320)/z; b2 = (168 - ptry)/z
        if (view == 2) then
          b2 = b2 - (mo(b)%floorz/65536.0_real64 - cenz)*0.75_real64
          ex = 0.8_real64*a1 + 1.6_real64*b2; ny = 1.6_real64*b2 - 0.8_real64*a1
        else
          ex = a1*4/3; ny = b2*4/3
        end if
        ex = ex + cenx - px; ny = ny + ceny - py
      end if
      d = sqrt(ex*ex + ny*ny)
      if (d >= 16) want = deg2ang(atan2(ny, ex)*45/atan(1.0_real64))
    else if (moving .and. .not. strafe) then
      want = deg2ang(ma)
    end if
    t = shifta(want - cur, 16)/ticdup
    t = max(-32768, min(32767, t))
    if (demorec .or. parm('-shorttics') > 0) t = shiftl(shifta(t + 128, 8), 8)
    if (moving) then
      cur = cur + shiftl(t*ticdup, 16)
      size1 = fwdmove(run)
      d = (ma - ang2deg(cur))*atan(1.0_real64)/45
      f = nint(size1*cos(d)); s = nint(-size1*sin(d))
      s = max(-sidemove(1), min(sidemove(1), s))
    end if
  end subroutine aimcmd
  pure integer function deg2ang(d)
    real(real64), intent(in) :: d
    deg2ang = int(iand(nint(d/360*4294967296.0_real64, int64), 4294967295_int64))
  end function deg2ang
  pure real(real64) function ang2deg(a)
    integer, intent(in) :: a
    ang2deg = a/4294967296.0_real64*360
  end function ang2deg
  ! ------------------------------------------------------------------ cheats (chapter 01 §9)
  subroutine cheats(c)
    character(len=1), intent(in) :: c
    integer :: i, clip, e, m, k, w
    logical :: hit
    if (netgame) return
    clip = merge(CH_CLIP2, CH_CLIP1, edition == ED_DOOM2)
    associate (q => pl(lplayer))
      if (gskill /= 4) then
        if (typed(CH_GOD)) then
          q%cheats = ieor(q%cheats, 2)
          if (iand(q%cheats, 2) /= 0) then
            if (q%mo /= 0) mo(q%mo)%health = 100
            q%health = 100; call setmsg(lplayer, text('cheat god mode on'))
          else
            call setmsg(lplayer, text('cheat god mode off'))
          end if
        else if (typed(CH_FA)) then
          call allweapons(); call setmsg(lplayer, text('cheat weapons'))
        else if (typed(CH_KFA)) then
          call allweapons(); q%key = .true.; call setmsg(lplayer, text('cheat weapons and keys'))
        else if (typed(CH_MUS)) then
          e = cparam(1) - 48; m = cparam(2) - 48
          if (edition == ED_DOOM2 .or. version < V_ULT) then
            k = e*10 + m; w = MUS_runnin + k - 1; hit = k <= 35
          else
            k = (e - 1)*9 + m - 1; w = MUS_e1m1 + k; hit = k <= 31
          end if
          if (hit) then; music = w; musicchange = .true.; call setmsg(lplayer, text('cheat music')); else; call setmsg(lplayer, text('cheat no such music')); end if
        else if (typed(clip)) then
          q%cheats = ieor(q%cheats, 1)
          if (iand(q%cheats, 1) /= 0) then; call setmsg(lplayer, text('cheat no clipping on')); else; call setmsg(lplayer, text('cheat no clipping off')); end if
        end if
        do i = 0, 5
          if (typed(CH_PW + i)) then
            if (q%power(i) == 0) then; hit = givepower(lplayer, i); else if (i /= 1) then; q%power(i) = 1; else; q%power(i) = 0; end if
            call setmsg(lplayer, text('cheat power-up toggled'))
          end if
        end do
        if (typed(CH_HOLD)) then
          call setmsg(lplayer, text('cheat power-up list'))
        else if (typed(CH_CHOP)) then
          q%own(7) = .true.; q%power(0) = 1; call setmsg(lplayer, text('cheat chainsaw'))
        else if (typed(CH_POS)) then
          call setmsg(lplayer, 'ang=0x'//hex(mo(q%mo)%angle)//';x,y=(0x'//hex(mo(q%mo)%x)//',0x'//hex(mo(q%mo)%y)//')')
        end if
      end if
      if (typed(CH_CLEV)) then
        e = cparam(1) - 48; m = cparam(2) - 48
        if (edition == ED_DOOM2) then
          m = e*10 + m; e = 0; if (m < 1 .or. m > 40) return
        else
          if (e < 1 .or. e > 4 .or. m < 1 .or. m > 9) return
          if (e == 4 .and. version < V_ULT) return
        end if
        call setmsg(lplayer, text('cheat changing level'))
        g_skill = gskill; g_episode = e; g_map = m; gaction = GA_NEWGAME
      end if
    end associate
  contains
    logical function typed(n)
      integer, intent(in) :: n
      integer :: np
      typed = .false.; if (ch_dead(n)) return
      np = merge(2, 0, n == CH_MUS .or. n == CH_CLEV)
      if (ch_len(n) == 0) then; typed = .true.; return; end if
      if (cprog(n) >= ch_len(n)) then
        cparam(cprog(n) - ch_len(n) + 1) = iachar(c); cprog(n) = cprog(n) + 1
      else if (ch_seq(n)(cprog(n)+1:cprog(n)+1) == c) then
        cprog(n) = cprog(n) + 1
      else
        cprog(n) = 0
      end if
      if (cprog(n) >= ch_len(n) + np) then; cprog(n) = 0; typed = .true.; end if
    end function typed
    subroutine allweapons()
      associate (q => pl(lplayer)); q%armor = 200; q%armorcl = 2; q%own = .true.; q%ammo(0) = q%maxammo(0); end associate
    end subroutine allweapons
    function hex(v) result(r)
      integer, intent(in) :: v
      character(len=:), allocatable :: r
      character(len=8) :: t
      write (t, '(z0)') v; r = lower(trim(t))
    end function hex
  end subroutine cheats
end module m_game
