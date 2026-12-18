  ! ---------------------------------------------------------------- saved games (chapter 12)
  function save_file_name(slot) result(nm)
    integer, intent(in) :: slot
    character(len=:), allocatable :: nm
    if (allocated(savedir)) then
      nm = savedir // '/doomsav' // i2s(slot) // '.dsg'
    else
      nm = 'doomsav' // i2s(slot) // '.dsg'
    end if
  end function

  subroutine g_do_save_game()
    integer(int8), allocatable :: b(:)
    integer :: n, i, j, k, sd, u, t, m, kind
    character(len=16) :: vtext
    gameaction = GA_NOTHING
    allocate(b(1048576))
    b = 0
    n = 0
    do i = 1, 24
      if (i <= len(savedescription)) call p8(iachar(savedescription(i:i)))
    end do
    vtext = 'version ' // i2s(version_byte())
    do i = 1, 16
      if (vtext(i:i) == ' ' .and. i > 8) then
        call p8(0)
      else
        call p8(iachar(vtext(i:i)))
      end if
    end do
    call p8(gameskill); call p8(gameepisode); call p8(gamemap)
    do i = 0, 3
      call p8(merge(1, 0, playeringame(i)))
    end do
    call p8(iand(shifta(leveltime, 16), 255)); call p8(iand(shifta(leveltime, 8), 255)); call p8(iand(leveltime, 255))
    ! players
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      call pad()
      associate (p => players(i))
        call p32(0); call p32(p%playerstate)
        call p8(p%cmd%forwardmove); call p8(p%cmd%sidemove); call p16(p%cmd%angleturn); call p16(p%cmd%consistancy)
        call p8(p%cmd%chatchar); call p8(p%cmd%buttons)
        call p32(p%viewz); call p32(p%viewheight); call p32(p%deltaviewheight); call p32(p%bob)
        call p32(p%health); call p32(p%armorpoints); call p32(p%armortype)
        do j = 1, 6
          call p32(p%powers(j))
        end do
        do j = 1, 6
          call p32(merge(1, 0, p%cards(j)))
        end do
        call p32(merge(1, 0, p%backpack))
        do j = 0, 3
          call p32(p%frags(j))
        end do
        call p32(p%readyweapon); call p32(p%pendingweapon)
        do j = 0, 8
          call p32(merge(1, 0, p%weaponowned(j)))
        end do
        do j = 0, 3
          call p32(p%ammo(j))
        end do
        do j = 0, 3
          call p32(p%maxammo(j))
        end do
        call p32(merge(1, 0, p%attackdown)); call p32(merge(1, 0, p%usedown))
        call p32(p%cheats); call p32(p%refire)
        call p32(p%killcount); call p32(p%itemcount); call p32(p%secretcount)
        call p32(0); call p32(p%damagecount); call p32(p%bonuscount); call p32(0)
        call p32(p%extralight); call p32(p%fixedcolormap); call p32(p%colormap)
        do j = 1, 2
          call p32(p%psprites(j)%state); call p32(p%psprites(j)%tics)
          call p32(p%psprites(j)%sx); call p32(p%psprites(j)%sy)
        end do
        call p32(merge(1, 0, p%didsecret))
      end associate
    end do
    ! map
    do i = 0, numsectors - 1
      call p16(shifta(sectors(i)%floorheight, 16)); call p16(shifta(sectors(i)%ceilingheight, 16))
      call p16(sectors(i)%floorpic); call p16(sectors(i)%ceilingpic)
      call p16(sectors(i)%lightlevel); call p16(sectors(i)%special); call p16(sectors(i)%tag)
    end do
    do i = 0, numlines - 1
      call p16(lines(i)%flags); call p16(lines(i)%special); call p16(lines(i)%tag)
      do j = 1, 2
        sd = lines(i)%sidenum(j)
        if (sd == -1) cycle
        call p16(shifta(sides(sd)%textureoffset, 16)); call p16(shifta(sides(sd)%rowoffset, 16))
        call p16(sides(sd)%toptexture); call p16(sides(sd)%bottomtexture); call p16(sides(sd)%midtexture)
      end do
    end do
    ! objects
    t = th_head
    do while (t /= 0)
      if (.not. th_removed(t) .and. th_kind(t) == TK_MOBJ) then
        m = th_ref(t)
        call p8(1)
        call pad()
        associate (o => mo(m))
          call p32(0); call p32(0); call p32(0)
          call p32(o%x); call p32(o%y); call p32(o%z)
          call p32(0); call p32(0)
          call p32(o%angle); call p32(o%sprite); call p32(o%frame)
          do k = 1, 5
            call p32(0)
          end do
          call p32(o%radius); call p32(o%height); call p32(o%momx); call p32(o%momy); call p32(o%momz)
          call p32(0); call p32(o%type); call p32(0); call p32(o%tics); call p32(o%state)
          call p32(o%flags); call p32(o%health); call p32(o%movedir); call p32(o%movecount)
          call p32(0); call p32(o%reactiontime); call p32(o%threshold)
          if (o%player >= 0) then
            call p32(o%player + 1)
          else
            call p32(0)
          end if
          call p32(o%lastlook)
          call p16(o%spawnpoint%x); call p16(o%spawnpoint%y); call p16(o%spawnpoint%angle)
          call p16(o%spawnpoint%type); call p16(o%spawnpoint%options)
          call p32(0)
        end associate
      end if
      t = th_next(t)
    end do
    call p8(0)
    ! movers
    t = th_head
    do while (t /= 0)
      if (.not. th_removed(t) .and. th_kind(t) /= TK_MOBJ) then
        m = th_ref(t)
        kind = -1
        select case (th_kind(t))
        case (TK_CEILING)
          if (mv(m)%active .or. any(activeceilings == m)) kind = 0
        case (TK_DOOR); kind = 1
        case (TK_FLOOR); kind = 2
        case (TK_PLAT)
          if (mv(m)%active) kind = 3
        case (TK_FLASH); kind = 4
        case (TK_STROBE); kind = 5
        case (TK_GLOW); kind = 6
        end select
        if (kind >= 0) then
          call p8(kind)
          call pad()
          call p32(0); call p32(0); call p32(merge(1, 0, mv(m)%active))
          associate (v => mv(m))
            select case (kind)
            case (0)
              call p32(v%type); call p32(v%sector); call p32(v%bottomheight); call p32(v%topheight)
              call p32(v%speed); call p32(v%crush); call p32(v%direction); call p32(v%tag); call p32(v%olddirection)
            case (1)
              call p32(v%type); call p32(v%sector); call p32(v%topheight); call p32(v%speed)
              call p32(v%direction); call p32(v%topwait); call p32(v%topcountdown)
            case (2)
              call p32(v%type); call p32(v%crush); call p32(v%sector); call p32(v%direction)
              call p32(v%newspecial); call p16(v%texture); call p32(v%floordestheight); call p32(v%speed)
            case (3)
              call p32(v%sector); call p32(v%speed); call p32(v%low); call p32(v%high); call p32(v%wait)
              call p32(v%count); call p32(v%status); call p32(v%oldstatus); call p32(v%crush); call p32(v%tag)
              call p32(v%type)
            case (4)
              call p32(v%sector); call p32(v%count); call p32(v%maxlight); call p32(v%minlight)
              call p32(v%maxtime); call p32(v%mintime)
            case (5)
              call p32(v%sector); call p32(v%count); call p32(v%minlight); call p32(v%maxlight)
              call p32(v%darktime); call p32(v%brighttime)
            case (6)
              call p32(v%sector); call p32(v%minlight); call p32(v%maxlight); call p32(v%direction)
            end select
          end associate
        end if
      end if
      t = th_next(t)
    end do
    call p8(7)
    call p8(29)
    if (n > 180224) call fatal('Savegame buffer overrun')
    open(newunit=u, file=save_file_name(savegameslot), access='stream', form='unformatted', status='replace')
    write(u) b(1:n)
    close(u)
    savedescription = ' '
    call set_message(consoleplayer, 'game saved')
  contains
    subroutine p8(v)
      integer, intent(in) :: v
      n = n + 1
      b(n) = int(s8(v), int8)
    end subroutine
    subroutine p16(v)
      integer, intent(in) :: v
      call p8(iand(v, 255)); call p8(iand(shifta(v, 8), 255))
    end subroutine
    subroutine p32(v)
      integer(int32), intent(in) :: v
      call p8(iand(v, 255)); call p8(iand(shifta(v, 8), 255))
      call p8(iand(shifta(v, 16), 255)); call p8(iand(shifta(v, 24), 255))
    end subroutine
    subroutine pad()
      do while (mod(n, 4) /= 0)
        call p8(0)
      end do
    end subroutine
  end subroutine

  subroutine g_load_game(slot)
    integer, intent(in) :: slot
    loadslot = slot
    gameaction = GA_LOADGAME
  end subroutine

  subroutine g_do_load_game()
    integer(int8), allocatable :: b(:)
    logical :: ok
    integer :: n, i, j, sd, t, m, kind, p, sec, k, lt
    character(len=16) :: vtext, want
    type(mapthing_t) :: sp
    gameaction = GA_NOTHING
    call read_file_bytes(save_file_name(loadslot), b, ok)
    if (.not. ok) call fatal("Couldn't read file " // save_file_name(loadslot))
    n = 24
    vtext = ' '
    do i = 1, 16
      k = g8()
      if (k /= 0) vtext(i:i) = achar(k)
    end do
    want = 'version ' // i2s(version_byte())
    if (vtext /= want) return
    gameskill = g8(); gameepisode = g8(); gamemap = g8()
    do i = 0, 3
      playeringame(i) = g8() /= 0
    end do
    call g_init_new(gameskill, gameepisode, gamemap)
    lt = shiftl(g8(), 16); lt = lt + shiftl(g8(), 8); lt = lt + g8()
    leveltime = lt
    ! players
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      call gpad()
      associate (pl => players(i))
        k = g32(); pl%playerstate = g32()
        pl%cmd%forwardmove = s8(g8()); pl%cmd%sidemove = s8(g8()); pl%cmd%angleturn = s16(g16())
        pl%cmd%consistancy = s16(g16()); pl%cmd%chatchar = g8(); pl%cmd%buttons = g8()
        pl%viewz = g32(); pl%viewheight = g32(); pl%deltaviewheight = g32(); pl%bob = g32()
        pl%health = g32(); pl%armorpoints = g32(); pl%armortype = g32()
        do j = 1, 6
          pl%powers(j) = g32()
        end do
        do j = 1, 6
          pl%cards(j) = g32() /= 0
        end do
        pl%backpack = g32() /= 0
        do j = 0, 3
          pl%frags(j) = g32()
        end do
        pl%readyweapon = g32(); pl%pendingweapon = g32()
        do j = 0, 8
          pl%weaponowned(j) = g32() /= 0
        end do
        do j = 0, 3
          pl%ammo(j) = g32()
        end do
        do j = 0, 3
          pl%maxammo(j) = g32()
        end do
        pl%attackdown = g32() /= 0; pl%usedown = g32() /= 0
        pl%cheats = g32(); pl%refire = g32()
        pl%killcount = g32(); pl%itemcount = g32(); pl%secretcount = g32()
        k = g32(); pl%damagecount = g32(); pl%bonuscount = g32(); k = g32()
        pl%extralight = g32(); pl%fixedcolormap = g32(); pl%colormap = g32()
        do j = 1, 2
          pl%psprites(j)%state = max(g32(), 0); pl%psprites(j)%tics = g32()
          pl%psprites(j)%sx = g32(); pl%psprites(j)%sy = g32()
        end do
        pl%didsecret = g32() /= 0
        pl%mo = 0
        pl%attacker = 0
        pl%hasmessage = .false.
      end associate
    end do
    ! map
    do i = 0, numsectors - 1
      sectors(i)%floorheight = shiftl(s16(g16()), 16)
      sectors(i)%ceilingheight = shiftl(s16(g16()), 16)
      sectors(i)%floorpic = s16(g16()); sectors(i)%ceilingpic = s16(g16())
      sectors(i)%lightlevel = s16(g16()); sectors(i)%special = s16(g16()); sectors(i)%tag = s16(g16())
      sectors(i)%specialdata = 0
      sectors(i)%soundtarget = 0
    end do
    do i = 0, numlines - 1
      lines(i)%flags = s16(g16()); lines(i)%special = s16(g16()); lines(i)%tag = s16(g16())
      do j = 1, 2
        sd = lines(i)%sidenum(j)
        if (sd == -1) cycle
        sides(sd)%textureoffset = shiftl(s16(g16()), 16)
        sides(sd)%rowoffset = shiftl(s16(g16()), 16)
        sides(sd)%toptexture = s16(g16()); sides(sd)%bottomtexture = s16(g16()); sides(sd)%midtexture = s16(g16())
      end do
    end do
    ! remove the fresh level's objects and movers
    t = th_head
    do while (t /= 0)
      if (.not. th_removed(t) .and. th_kind(t) == TK_MOBJ) call remove_mobj(th_ref(t))
      t = th_next(t)
    end do
    nth = 0; th_head = 0; th_tail = 0
    activeceilings = 0
    activeplats = 0
    do i = 0, numsectors - 1
      sectors(i)%thinglist = 0
    end do
    ! objects
    do
      kind = g8()
      if (kind == 0) exit
      if (kind /= 1) call fatal('Unknown tclass ' // i2s(kind) // 'in savegame')
      call gpad()
      m = new_mobj_slot()
      associate (o => mo(m))
        k = g32(); k = g32(); k = g32()
        o%x = g32(); o%y = g32(); o%z = g32()
        k = g32(); k = g32()
        o%angle = g32(); o%sprite = g32(); o%frame = g32()
        do j = 1, 5
          k = g32()
        end do
        o%radius = g32(); o%height = g32(); o%momx = g32(); o%momy = g32(); o%momz = g32()
        k = g32(); o%type = g32(); k = g32(); o%tics = g32(); o%state = g32()
        o%flags = g32(); o%health = g32(); o%movedir = g32(); o%movecount = g32()
        k = g32(); o%reactiontime = g32(); o%threshold = g32()
        p = g32()
        o%lastlook = g32()
        sp%x = s16(g16()); sp%y = s16(g16()); sp%angle = s16(g16()); sp%type = s16(g16()); sp%options = s16(g16())
        o%spawnpoint = sp
        k = g32()
        o%target = 0
        o%tracer = 0
        o%removed = .false.
        o%validcount = 0
        if (p > 0) then
          o%player = p - 1
          players(p - 1)%mo = m
        else
          o%player = -1
        end if
      end associate
      call set_thing_position(m)
      sec = subsectors(mo(m)%subsector)%sector
      mo(m)%floorz = sectors(sec)%floorheight
      mo(m)%ceilingz = sectors(sec)%ceilingheight
      mo(m)%thinker = thinker_add(TK_MOBJ, m)
    end do
    ! movers
    do
      kind = g8()
      if (kind == 7) exit
      call gpad()
      k = g32(); k = g32()
      select case (kind)
      case (0)
        m = new_mover(TK_CEILING)
        mv(m)%active = g32() /= 0
        mv(m)%type = g32(); mv(m)%sector = g32(); mv(m)%bottomheight = g32(); mv(m)%topheight = g32()
        mv(m)%speed = g32(); mv(m)%crush = g32(); mv(m)%direction = g32(); mv(m)%tag = g32()
        mv(m)%olddirection = g32()
        sectors(mv(m)%sector)%specialdata = m
        do i = 1, 30
          if (activeceilings(i) == 0) then
            activeceilings(i) = m
            exit
          end if
        end do
      case (1)
        m = new_mover(TK_DOOR)
        k = g32()
        mv(m)%type = g32(); mv(m)%sector = g32(); mv(m)%topheight = g32(); mv(m)%speed = g32()
        mv(m)%direction = g32(); mv(m)%topwait = g32(); mv(m)%topcountdown = g32()
        sectors(mv(m)%sector)%specialdata = m
      case (2)
        m = new_mover(TK_FLOOR)
        k = g32()
        mv(m)%type = g32(); mv(m)%crush = g32(); mv(m)%sector = g32(); mv(m)%direction = g32()
        mv(m)%newspecial = g32(); mv(m)%texture = s16(g16()); mv(m)%floordestheight = g32(); mv(m)%speed = g32()
        sectors(mv(m)%sector)%specialdata = m
      case (3)
        m = new_mover(TK_PLAT)
        mv(m)%active = g32() /= 0
        mv(m)%sector = g32(); mv(m)%speed = g32(); mv(m)%low = g32(); mv(m)%high = g32(); mv(m)%wait = g32()
        mv(m)%count = g32(); mv(m)%status = g32(); mv(m)%oldstatus = g32(); mv(m)%crush = g32(); mv(m)%tag = g32()
        mv(m)%type = g32()
        sectors(mv(m)%sector)%specialdata = m
        do i = 1, 31
          if (i == 31) call fatal('P_AddActivePlat: no more plats!')
          if (activeplats(i) == 0) then
            activeplats(i) = m
            exit
          end if
        end do
      case (4)
        m = new_mover(TK_FLASH)
        k = g32()
        mv(m)%sector = g32(); mv(m)%count = g32(); mv(m)%maxlight = g32(); mv(m)%minlight = g32()
        mv(m)%maxtime = g32(); mv(m)%mintime = g32()
      case (5)
        m = new_mover(TK_STROBE)
        k = g32()
        mv(m)%sector = g32(); mv(m)%count = g32(); mv(m)%minlight = g32(); mv(m)%maxlight = g32()
        mv(m)%darktime = g32(); mv(m)%brighttime = g32()
      case (6)
        m = new_mover(TK_GLOW)
        k = g32()
        mv(m)%sector = g32(); mv(m)%minlight = g32(); mv(m)%maxlight = g32(); mv(m)%direction = g32()
      case default
        call fatal('P_UnarchiveSpecials:Unknown tclass ' // i2s(kind) // 'in savegame')
      end select
    end do
    if (g8() /= 29) call fatal('Bad savegame')
  contains
    integer function g8()
      if (n < size(b)) then
        g8 = iand(int(b(n + 1)), 255)
      else
        g8 = 0
      end if
      n = n + 1
    end function
    integer function g16()
      g16 = g8()
      g16 = g16 + 256 * g8()
    end function
    integer(int32) function g32()
      integer(int64) :: v
      v = g8()
      v = v + 256_int64 * g8()
      v = v + 65536_int64 * g8()
      v = v + 16777216_int64 * g8()
      g32 = int(iand(v, 4294967295_int64) - merge(4294967296_int64, 0_int64, v >= 2147483648_int64), int32)
    end function
    subroutine gpad()
      do while (mod(n, 4) /= 0)
        n = n + 1
      end do
    end subroutine
  end subroutine
