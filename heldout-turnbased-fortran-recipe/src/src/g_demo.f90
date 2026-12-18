! Chapter 12: recordings (sec. 1-3, 16.5.18) and saved games (sec. 4-6, decision 21). VARIANT sec. 7.
submodule (m_game) g_demo
  use m_ui
  use m_play
  use m_wad
  use m_fixed
  use m_argv
  implicit none

  integer(int8), allocatable :: sb(:)       ! save buffer
  integer(int32) :: sp = 0                  ! position in it
  integer(int32), parameter :: SAVEGAMESIZE = 180224

contains

  !> number of the emulated version (16.1) for headers and saved games
  integer(int32) function version_num()
    select case (gameversion)
    case (GV_1_5); version_num = 105
    case (GV_1_666); version_num = 106
    case (GV_1_7); version_num = 107
    case (GV_1_8); version_num = 108
    case default; version_num = 109
    end select
  end function version_num

  integer(int32) function u8(b)
    integer(int8), intent(in) :: b
    u8 = iand(int(b, int32), 255)
  end function u8

  subroutine write_bytes(fname, buf, n, ok)
    character(len=*), intent(in) :: fname
    integer(int8), intent(in) :: buf(0:)
    integer(int32), intent(in) :: n
    logical, intent(out) :: ok
    integer :: u, ios
    ok = .false.
    open (newunit=u, file=fname, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    if (n > 0) write (u, iostat=ios) buf(0:n-1)
    close (u)
    ok = ios == 0
  end subroutine write_bytes

  ! ====================================================================== recording (12 sec. 2)
  module procedure g_recorddemo
    integer(int32) :: sz
    demoname = name // '.lmp'
    sz = maxdemo_kb * 1024
    if (allocated(demobuffer)) deallocate (demobuffer)
    allocate (demobuffer(0:max(sz, 64) - 1))
    demobuffer = 0
    demoend = sz
    demo_p = 0
    usergame = .false.
    demorecording = .true.
  end procedure g_recorddemo

  module procedure g_beginrecording
    integer(int32) :: i, sk, ep, mp
    sk = gameskill; ep = gameepisode; mp = gamemap
    if (gameaction == GA_LOADGAME) then
      sk = 0; ep = 0; mp = 0
    end if
    demo_p = 0
    if (gameversion == GV_1_2) then
      demobuffer(0) = int(sk, int8); demobuffer(1) = int(ep, int8); demobuffer(2) = int(mp, int8)
      do i = 0, 3
        demobuffer(3 + i) = merge(1_int8, 0_int8, playeringame(i))
      end do
      demo_p = 7
    else
      demobuffer(0) = int(version_num(), int8)
      demobuffer(1) = int(sk, int8); demobuffer(2) = int(ep, int8); demobuffer(3) = int(mp, int8)
      demobuffer(4) = int(deathmatch, int8)
      demobuffer(5) = merge(1_int8, 0_int8, respawnparm)
      demobuffer(6) = merge(1_int8, 0_int8, fastparm)
      demobuffer(7) = merge(1_int8, 0_int8, nomonsters)
      demobuffer(8) = int(consoleplayer, int8)
      do i = 0, 3
        demobuffer(9 + i) = merge(1_int8, 0_int8, playeringame(i))
      end do
      demo_p = 13
    end if
  end procedure g_beginrecording

  module procedure g_writedemoticcmd
    integer(int32) :: t
    if (gamekeydown(iand(key_demo_quit, 255)) .and. key_demo_quit > 0) then
      call end_recording()
      return
    end if
    if (cmd%forwardmove == -128 .or. demo_p > demoend - 16) then
      call end_recording()
      return
    end if
    t = ishft(cmd%angleturn + 128, -8)
    demobuffer(demo_p) = int(iand(cmd%forwardmove, 255), int8)
    demobuffer(demo_p + 1) = int(iand(cmd%sidemove, 255), int8)
    demobuffer(demo_p + 2) = int(iand(t, 255), int8)
    demobuffer(demo_p + 3) = int(iand(cmd%buttons, 255), int8)
    ! the player acts on what a playback reads
    cmd%forwardmove = s8(u8(demobuffer(demo_p)))
    cmd%sidemove = s8(u8(demobuffer(demo_p + 1)))
    cmd%angleturn = s16(ishft(u8(demobuffer(demo_p + 2)), 8))
    cmd%buttons = u8(demobuffer(demo_p + 3))
    demo_p = demo_p + 4
  end procedure g_writedemoticcmd

  module procedure g_finishrecording
    logical :: ok
    if (.not. demorecording) return
    demorecording = .false.
    demobuffer(demo_p) = int(z'80', int8)
    call write_bytes(demoname, demobuffer, demo_p + 1, ok)
  end procedure g_finishrecording

  subroutine end_recording()
    call g_finishrecording()
    write (*, '(a)') 'Demo ' // demoname // ' recorded'
    call g_quit(0)
  end subroutine end_recording

  ! ====================================================================== playback (12 sec. 3)
  module procedure g_deferedplaydemo
    defdemoname = name
    gameaction = GA_PLAYDEMO
  end procedure g_deferedplaydemo

  module procedure g_timedemo
    timingdemo = .true.
    nodrawers = m_checkparm('-nodraw') > 0
    call g_deferedplaydemo(name)
  end procedure g_timedemo

  module procedure g_doplaydemo
    integer(int32) :: l, n, v, sk, ep, mp, i
    integer(int8), pointer :: p(:)
    gameaction = GA_NOTHING
    l = w_checknumforname(name8(defdemoname))
    if (l < 0) call i_error('W_GetNumForName: ' // upper(defdemoname) // ' not found!')
    p => w_lump(l)
    n = w_lumplength(l)
    if (allocated(demobuffer)) deallocate (demobuffer)
    allocate (demobuffer(0:max(n, 1) - 1))
    if (n > 0) demobuffer(0:n-1) = p(0:n-1)
    demoend = n
    demo_p = 0
    v = 0
    if (n > 0) v = u8(demobuffer(0))
    if (v > 4) then
      if (v /= version_num() .or. gameversion == GV_1_2) call bad_version(v)
      sk = u8(demobuffer(1)); ep = u8(demobuffer(2)); mp = u8(demobuffer(3))
      deathmatch = u8(demobuffer(4))
      respawnparm = demobuffer(5) /= 0
      fastparm = demobuffer(6) /= 0
      nomonsters = demobuffer(7) /= 0
      consoleplayer = u8(demobuffer(8))
      do i = 0, 3
        playeringame(i) = demobuffer(9 + i) /= 0
      end do
      demo_p = 13
    else
      if (gameversion /= GV_1_2) call bad_version(v)
      sk = v; ep = u8(demobuffer(1)); mp = u8(demobuffer(2))
      deathmatch = 0; respawnparm = .false.; fastparm = .false.; nomonsters = .false.; consoleplayer = 0
      do i = 0, 3
        playeringame(i) = demobuffer(3 + i) /= 0
      end do
      demo_p = 7
    end if
    if (playeringame(1) .or. m_checkparm('-solo-net') > 0 .or. m_checkparm('-netdemo') > 0) then
      netgame = .true.
      netdemo = .true.
    end if
    precache = .false.
    call g_initnew(sk, ep, mp)
    precache = .true.
    usergame = .false.
    demoplayback = .true.
    if (timingdemo) demo_starttime = g_time_ms()
  end procedure g_doplaydemo

  subroutine bad_version(v)
    integer(int32), intent(in) :: v
    integer(int32) :: want
    want = version_num()
    if (gameversion == GV_1_2) want = 0
    call i_error('Demo is from a different game version! (read ' // itoa(v) // ', should be ' // itoa(want) // ')')
  end subroutine bad_version

  module procedure g_readdemoticcmd
    ok = .true.
    if (demo_p >= demoend) then
      ok = g_checkdemostatus(); ok = .false.; return
    end if
    if (u8(demobuffer(demo_p)) == 128) then
      ok = g_checkdemostatus(); ok = .false.; return
    end if
    cmd%forwardmove = s8(u8(demobuffer(demo_p)))
    if (demo_p + 3 < demoend) then
      cmd%sidemove = s8(u8(demobuffer(demo_p + 1)))
      cmd%angleturn = s16(ishft(u8(demobuffer(demo_p + 2)), 8))
      cmd%buttons = u8(demobuffer(demo_p + 3))
    end if
    demo_p = demo_p + 4
  end procedure g_readdemoticcmd

  module procedure g_checkdemostatus
    integer(int64) :: realtics
    ended = .false.
    if (demoplayback .and. (tb_debug > 0 .or. timingdemo) .and. players(consoleplayer)%mo /= 0) &
      write (0, '(a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0,a,i0)') 'DEMO END gametic=', gametic, ' leveltime=', leveltime, &
        ' x=', shifta(mobjs(players(consoleplayer)%mo)%x, 16), ' y=', shifta(mobjs(players(consoleplayer)%mo)%y, 16), &
        ' health=', players(consoleplayer)%health, ' kills=', players(consoleplayer)%killcount, '/', totalkills, &
        ' items=', players(consoleplayer)%itemcount
    if (timingdemo .and. demoplayback) then
      realtics = (g_time_ms() - demo_starttime) * 35_int64 / 1000_int64
      write (*, '(a,i0,a,i0,a)') 'timed ', gametic, ' gametics in ', realtics, ' realtics'
      if (realtics > 0) write (*, '(a,f8.1)') 'fps (tics per second): ', real(gametic - levelstarttic) * 35.0 / real(realtics)
      call g_quit(0)
      return
    end if
    if (demoplayback) then
      if (singledemo) then
        call g_quit(0)
        return
      end if
      demoplayback = .false.
      netdemo = .false.
      netgame = .false.
      deathmatch = 0
      playeringame(1:MAXPLAYERS-1) = .false.
      respawnparm = .false.
      fastparm = .false.
      nomonsters = .false.
      consoleplayer = 0
      advancedemo = .true.
      ended = .true.
      return
    end if
    if (demorecording) call end_recording()
  end procedure g_checkdemostatus

  ! ====================================================================== saved games (12 sec. 4-6)
  subroutine pad()
    do while (iand(sp, 3) /= 0)
      call w1(0)
    end do
  end subroutine pad

  subroutine w1(v)
    integer(int32), intent(in) :: v
    if (sp >= SAVEGAMESIZE) call i_error('Savegame buffer overrun')
    sb(sp) = int(iand(v, 255), int8)
    sp = sp + 1
  end subroutine w1

  subroutine w2(v)
    integer(int32), intent(in) :: v
    call w1(v); call w1(ishft(v, -8))
  end subroutine w2

  subroutine w4(v)
    integer(int32), intent(in) :: v
    call w1(v); call w1(ishft(v, -8)); call w1(ishft(v, -16)); call w1(ishft(v, -24))
  end subroutine w4

  subroutine wl(v)
    logical, intent(in) :: v
    call w4(merge(1, 0, v))
  end subroutine wl

  integer(int32) function r1()
    if (sp > ubound(sb, 1)) call i_error('Bad savegame')
    r1 = iand(int(sb(sp), int32), 255)
    sp = sp + 1
  end function r1

  integer(int32) function r2()
    integer(int32) :: a, b
    a = r1(); b = r1()
    r2 = s16(ior(a, ishft(b, 8)))
  end function r2

  integer(int32) function r4()
    integer(int32) :: a, b, c, d
    a = r1(); b = r1(); c = r1(); d = r1()
    r4 = ior(ior(a, ishft(b, 8)), ior(ishft(c, 16), ishft(d, 24)))
  end function r4

  subroutine rpad()
    do while (iand(sp, 3) /= 0)
      sp = sp + 1
    end do
  end subroutine rpad

  module procedure g_dosavegame
    character(len=16) :: vtext
    integer(int32) :: i, j, t, s, side
    logical :: ok
    gameaction = GA_NOTHING
    if (allocated(sb)) deallocate (sb)
    allocate (sb(0:SAVEGAMESIZE - 1))
    sb = 0
    sp = 0
    do i = 1, 24
      if (i <= len_trim(savedescription)) then
        call w1(iachar(savedescription(i:i)))
      else
        call w1(0)
      end if
    end do
    vtext = 'version ' // itoa(version_num())
    do i = 1, 16
      if (i <= len_trim(vtext)) then
        call w1(iachar(vtext(i:i)))
      else
        call w1(0)
      end if
    end do
    call w1(gameskill); call w1(gameepisode); call w1(gamemap)
    do i = 0, 3
      call w1(merge(1, 0, playeringame(i)))
    end do
    call w1(ishft(leveltime, -16)); call w1(ishft(leveltime, -8)); call w1(leveltime)
    ! players (5.2)
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      call pad()
      associate (p => players(i))
        call w4(0)
        call w4(p%playerstate)
        call w1(p%cmd%forwardmove); call w1(p%cmd%sidemove); call w2(p%cmd%angleturn)
        call w2(p%cmd%consistancy); call w1(p%cmd%chatchar); call w1(p%cmd%buttons)
        call w4(p%viewz); call w4(p%viewheight); call w4(p%deltaviewheight); call w4(p%bob)
        call w4(p%health); call w4(p%armorpoints); call w4(p%armortype)
        do j = 0, 5
          call w4(p%powers(j))
        end do
        do j = 0, 5
          call wl(p%cards(j))
        end do
        call wl(p%backpack)
        do j = 0, 3
          call w4(p%frags(j))
        end do
        call w4(p%readyweapon); call w4(p%pendingweapon)
        do j = 0, 8
          call wl(p%weaponowned(j))
        end do
        do j = 0, 3
          call w4(p%ammo(j))
        end do
        do j = 0, 3
          call w4(p%maxammo(j))
        end do
        call wl(p%attackdown); call wl(p%usedown); call w4(p%cheats); call w4(p%refire)
        call w4(p%killcount); call w4(p%itemcount); call w4(p%secretcount); call w4(0)
        call w4(p%damagecount); call w4(p%bonuscount); call w4(0)
        call w4(p%extralight); call w4(p%fixedcolormap); call w4(p%colormap)
        do j = 0, 1
          call w4(p%psprites(j)%state); call w4(p%psprites(j)%tics)
          call w4(p%psprites(j)%sx); call w4(p%psprites(j)%sy)
        end do
        call wl(p%didsecret)
      end associate
    end do
    ! map (5.3)
    do i = 0, numsectors - 1
      associate (sc => sectors(i))
        call w2(shifta(sc%floorheight, 16)); call w2(shifta(sc%ceilingheight, 16))
        call w2(sc%floorpic); call w2(sc%ceilingpic); call w2(sc%lightlevel); call w2(sc%special); call w2(sc%tag)
      end associate
    end do
    do i = 0, numlines - 1
      call w2(lines(i)%flags); call w2(lines(i)%special); call w2(lines(i)%tag)
      do j = 0, 1
        side = lines(i)%sidenum(j)
        if (side < 0) cycle
        call w2(shifta(sides(side)%textureoffset, 16)); call w2(shifta(sides(side)%rowoffset, 16))
        call w2(sides(side)%toptexture); call w2(sides(side)%bottomtexture); call w2(sides(side)%midtexture)
      end do
    end do
    ! objects (5.4)
    t = th_next(0)
    do while (t /= 0)
      if (th_kind(t) == TH_MOBJ) then
        call w1(1)
        call pad()
        associate (m => mobjs(th_ref(t)))
          do j = 1, 3
            call w4(0)
          end do
          call w4(m%x); call w4(m%y); call w4(m%z); call w4(0); call w4(0)
          call w4(m%angle); call w4(m%sprite); call w4(m%frame)
          do j = 1, 5
            call w4(0)
          end do
          call w4(m%radius); call w4(m%height); call w4(m%momx); call w4(m%momy); call w4(m%momz)
          call w4(0); call w4(m%type); call w4(0); call w4(m%tics); call w4(m%state); call w4(m%flags)
          call w4(m%health); call w4(m%movedir); call w4(m%movecount); call w4(0); call w4(m%reactiontime)
          call w4(m%threshold); call w4(m%player); call w4(m%lastlook)
          call w2(m%spawnpoint%x); call w2(m%spawnpoint%y); call w2(m%spawnpoint%angle)
          call w2(m%spawnpoint%type); call w2(m%spawnpoint%options)
          call w4(0)
        end associate
      end if
      t = th_next(t)
    end do
    call w1(0)
    ! movers (5.5)
    t = th_next(0)
    do while (t /= 0)
      s = th_ref(t)
      select case (th_kind(t))
      case (TH_CEILING)
        call mover_head(0, ceilings(s)%direction /= 0)
        associate (c => ceilings(s))
          call w4(c%type); call w4(c%sector); call w4(c%bottomheight); call w4(c%topheight); call w4(c%speed)
          call w4(c%crush); call w4(c%direction); call w4(c%tag); call w4(c%olddirection)
        end associate
      case (TH_DOOR)
        call mover_head(1, .true.)
        associate (d => doors(s))
          call w4(d%type); call w4(d%sector); call w4(d%topheight); call w4(d%speed); call w4(d%direction)
          call w4(d%topwait); call w4(d%topcountdown)
        end associate
      case (TH_FLOOR)
        call mover_head(2, .true.)
        associate (f => floors(s))
          call w4(f%type); call w4(f%crush); call w4(f%sector); call w4(f%direction); call w4(f%newspecial)
          call w2(f%texture); call w4(f%floordestheight); call w4(f%speed)
        end associate
      case (TH_PLAT)
        if (plats(s)%status /= PLAT_INSTASIS) then
          call mover_head(3, .true.)
          associate (p => plats(s))
            call w4(p%sector); call w4(p%speed); call w4(p%low); call w4(p%high); call w4(p%wait)
            call w4(p%count); call w4(p%status); call w4(p%oldstatus); call w4(p%crush); call w4(p%tag)
            call w4(p%type)
          end associate
        end if
      case (TH_LIGHTFLASH)
        call mover_head(4, .true.)
        associate (l => lightflashes(s))
          call w4(l%sector); call w4(l%count); call w4(l%maxlight); call w4(l%minlight); call w4(l%maxtime)
          call w4(l%mintime)
        end associate
      case (TH_STROBE)
        call mover_head(5, .true.)
        associate (l => strobes(s))
          call w4(l%sector); call w4(l%count); call w4(l%minlight); call w4(l%maxlight); call w4(l%darktime)
          call w4(l%brighttime)
        end associate
      case (TH_GLOW)
        call mover_head(6, .true.)
        associate (l => glows(s))
          call w4(l%sector); call w4(l%minlight); call w4(l%maxlight); call w4(l%direction)
        end associate
      end select
      t = th_next(t)
    end do
    call w1(7)
    call w1(int(z'1D'))
    call write_bytes(ui_savefilename(savegameslot), sb, sp, ok)
    savedescription = ''
    players(consoleplayer)%message = get_text(TXT_GAME_SAVED)
    deallocate (sb)
  end procedure g_dosavegame

  subroutine mover_head(kind, running)
    integer(int32), intent(in) :: kind
    logical, intent(in) :: running
    call w1(kind)
    call pad()
    call w4(0); call w4(0); call w4(merge(1, 0, running))
  end subroutine mover_head

  module procedure g_doloadgame
    character(len=16) :: vtext, rtext
    integer(int32) :: i, j, t, id, side, sk, ep, mp, kind, s, n, a, b, c
    logical :: ok
    integer(int8), allocatable :: rbuf(:)
    gameaction = GA_NOTHING
    call w_read_file(ui_savefilename(loadgameslot), rbuf, ok)
    if (.not. ok) call i_error('Couldn''t read file ' // ui_savefilename(loadgameslot))
    n = size(rbuf)
    if (allocated(sb)) deallocate (sb)
    allocate (sb(0:max(n, 1) - 1))
    sb(0:n-1) = rbuf(:)
    if (n < 51) return
    sp = 24
    vtext = 'version ' // itoa(version_num())
    rtext = ''
    do i = 1, 16
      j = r1()
      if (j /= 0) rtext(i:i) = achar(j)
      if (j == 0 .and. i <= len_trim(vtext)) return
    end do
    if (rtext /= vtext) return
    sk = r1(); ep = r1(); mp = r1()
    do i = 0, 3
      playeringame(i) = r1() /= 0
    end do
    gameskill = sk                  ! the file's skill is already in force (12 sec. 6.2)
    call g_initnew(sk, ep, mp)
    a = r1(); b = r1(); c = r1()
    leveltime = ior(ior(ishft(a, 16), ishft(b, 8)), c)
    ! players
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      call rpad()
      associate (p => players(i))
        j = r4()
        p%playerstate = r4()
        p%cmd%forwardmove = s8(r1()); p%cmd%sidemove = s8(r1()); p%cmd%angleturn = r2()
        p%cmd%consistancy = iand(r2(), 65535); p%cmd%chatchar = r1(); p%cmd%buttons = r1()
        p%viewz = r4(); p%viewheight = r4(); p%deltaviewheight = r4(); p%bob = r4()
        p%health = r4(); p%armorpoints = r4(); p%armortype = r4()
        do j = 0, 5
          p%powers(j) = r4()
        end do
        do j = 0, 5
          p%cards(j) = r4() /= 0
        end do
        p%backpack = r4() /= 0
        do j = 0, 3
          p%frags(j) = r4()
        end do
        p%readyweapon = r4(); p%pendingweapon = r4()
        do j = 0, 8
          p%weaponowned(j) = r4() /= 0
        end do
        do j = 0, 3
          p%ammo(j) = r4()
        end do
        do j = 0, 3
          p%maxammo(j) = r4()
        end do
        p%attackdown = r4() /= 0; p%usedown = r4() /= 0; p%cheats = r4(); p%refire = r4()
        p%killcount = r4(); p%itemcount = r4(); p%secretcount = r4(); j = r4()
        p%damagecount = r4(); p%bonuscount = r4(); j = r4()
        p%extralight = r4(); p%fixedcolormap = r4(); p%colormap = r4()
        do j = 0, 1
          p%psprites(j)%state = r4(); p%psprites(j)%tics = r4()
          p%psprites(j)%sx = r4(); p%psprites(j)%sy = r4()
          if (p%psprites(j)%state < 0) p%psprites(j)%state = 0
        end do
        p%didsecret = r4() /= 0
        p%mo = 0
        p%attacker = 0
        p%message = ''
      end associate
    end do
    ! map
    do i = 0, numsectors - 1
      associate (sc => sectors(i))
        sc%floorheight = ishft(r2(), 16); sc%ceilingheight = ishft(r2(), 16)
        sc%floorpic = r2(); sc%ceilingpic = r2(); sc%lightlevel = r2(); sc%special = r2(); sc%tag = r2()
        sc%specialdata = 0
        sc%soundtarget = 0
        sc%soundtraversed = 0
      end associate
    end do
    do i = 0, numlines - 1
      lines(i)%flags = r2(); lines(i)%special = r2(); lines(i)%tag = r2()
      do j = 0, 1
        side = lines(i)%sidenum(j)
        if (side < 0) cycle
        sides(side)%textureoffset = ishft(r2(), 16); sides(side)%rowoffset = ishft(r2(), 16)
        sides(side)%toptexture = r2(); sides(side)%bottomtexture = r2(); sides(side)%midtexture = r2()
      end do
    end do
    ! remove everything of the fresh level
    t = th_next(0)
    do while (t /= 0)
      if (th_kind(t) == TH_MOBJ) then
        call p_removemobj(th_ref(t))
      else if (th_kind(t) /= TH_REMOVED) then
        call th_remove(t)
      end if
      t = th_next(t)
    end do
    activeceilings = 0
    activeplats = 0
    call pools_reserve(4096)
    ! objects
    do
      kind = r1()
      if (kind == 0) exit
      if (kind /= 1) call i_error('Unknown tclass ' // itoa(kind) // ' in savegame')
      call rpad()
      id = mobj_alloc()
      associate (m => mobjs(id))
        sp = sp + 12
        m%x = r4(); m%y = r4(); m%z = r4(); sp = sp + 8
        m%angle = r4(); m%sprite = r4(); m%frame = r4(); sp = sp + 20
        m%radius = r4(); m%height = r4(); m%momx = r4(); m%momy = r4(); m%momz = r4(); sp = sp + 4
        m%type = r4(); sp = sp + 4; m%tics = r4(); m%state = r4(); m%flags = r4()
        m%health = r4(); m%movedir = r4(); m%movecount = r4(); sp = sp + 4; m%reactiontime = r4()
        m%threshold = r4(); m%player = r4(); m%lastlook = r4()
        m%spawnpoint%x = r2(); m%spawnpoint%y = r2(); m%spawnpoint%angle = r2()
        m%spawnpoint%type = r2(); m%spawnpoint%options = r2()
        sp = sp + 4
        m%target = 0
        m%tracer = 0
      end associate
      if (mobjs(id)%player > 0) players(mobjs(id)%player - 1)%mo = id
      call p_setthingposition(id)
      s = subsectors(mobjs(id)%subsector)%sector
      mobjs(id)%floorz = sectors(s)%floorheight
      mobjs(id)%ceilingz = sectors(s)%ceilingheight
      mobjs(id)%thinker = th_add(TH_MOBJ, id)
    end do
    ! movers
    do
      kind = r1()
      if (kind == 7) exit
      if (kind < 0 .or. kind > 6) call i_error('P_UnarchiveSpecials:Unknown tclass ' // itoa(kind) // ' in savegame')
      call rpad()
      sp = sp + 8
      j = r4()                          ! running (0 = paused)
      select case (kind)
      case (0)
        s = new_ceiling()
        associate (c => ceilings(s))
          c%type = r4(); c%sector = r4(); c%bottomheight = r4(); c%topheight = r4(); c%speed = r4()
          c%crush = r4(); c%direction = r4(); c%tag = r4(); c%olddirection = r4()
          sectors(c%sector)%specialdata = c%thinker
        end associate
        call p_addactiveceiling(s)
      case (1)
        s = new_door()
        associate (d => doors(s))
          d%type = r4(); d%sector = r4(); d%topheight = r4(); d%speed = r4(); d%direction = r4()
          d%topwait = r4(); d%topcountdown = r4()
          sectors(d%sector)%specialdata = d%thinker
        end associate
      case (2)
        s = new_floor()
        associate (f => floors(s))
          f%type = r4(); f%crush = r4(); f%sector = r4(); f%direction = r4(); f%newspecial = r4()
          f%texture = r2(); f%floordestheight = r4(); f%speed = r4()
          sectors(f%sector)%specialdata = f%thinker
        end associate
      case (3)
        s = new_plat()
        associate (p => plats(s))
          p%sector = r4(); p%speed = r4(); p%low = r4(); p%high = r4(); p%wait = r4()
          p%count = r4(); p%status = r4(); p%oldstatus = r4(); p%crush = r4(); p%tag = r4()
          p%type = r4()
          sectors(p%sector)%specialdata = p%thinker
        end associate
        call p_addactiveplat(s)
      case (4)
        s = new_lightflash()
        associate (l => lightflashes(s))
          l%sector = r4(); l%count = r4(); l%maxlight = r4(); l%minlight = r4(); l%maxtime = r4()
          l%mintime = r4()
        end associate
      case (5)
        s = new_strobe()
        associate (l => strobes(s))
          l%sector = r4(); l%count = r4(); l%minlight = r4(); l%maxlight = r4(); l%darktime = r4()
          l%brighttime = r4()
        end associate
      case (6)
        s = new_glow()
        associate (l => glows(s))
          l%sector = r4(); l%minlight = r4(); l%maxlight = r4(); l%direction = r4()
        end associate
      end select
    end do
    if (r1() /= int(z'1D')) call i_error('Bad savegame')
    deallocate (sb)
    ! VARIANT sec. 7: no action under way; player 0 got a body
    tb_action = 0
    tb_action_tic = 0
    call tb_setanchor()
  end procedure g_doloadgame

end submodule g_demo
