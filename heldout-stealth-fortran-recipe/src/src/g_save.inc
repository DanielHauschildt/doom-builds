  ! ======================================================================================
  ! Saved games (chapter 12 §4-§6, VARIANT §7: time last seen at object offset 120)
  ! ======================================================================================

  function save_name(slot) result(s)
    integer, intent(in) :: slot
    character(len=:), allocatable :: s
    s = trim(savedir) // '/doomsav' // itoa(slot) // '.dsg'
  end function

  subroutine G_LoadGame(slot)
    integer, intent(in) :: slot
    loadname = save_name(slot)
    gameaction = GA_LOADGAME
  end subroutine

  ! ---- writing ----
  subroutine sb_put(buf, n, v, size)
    integer(int8), allocatable, intent(inout) :: buf(:)
    integer, intent(inout) :: n
    integer, intent(in) :: v, size
    integer(int8), allocatable :: t(:)
    integer :: k
    if (n + size > ubound(buf, 1)) then
      allocate(t(0:2 * ubound(buf, 1) + 64))
      t = 0
      t(0:n-1) = buf(0:n-1)
      call move_alloc(t, buf)
    end if
    do k = 0, size - 1
      buf(n + k) = int(wrap8(iand(shifta(v, 8 * k), 255)), int8)
    end do
    n = n + size
  end subroutine

  subroutine sb_pad(buf, n)
    integer(int8), allocatable, intent(inout) :: buf(:)
    integer, intent(inout) :: n
    do while (mod(n, 4) /= 0)
      call sb_put(buf, n, 0, 1)
    end do
  end subroutine

  integer function lg(l)
    logical, intent(in) :: l
    lg = merge(1, 0, l)
  end function

  ! builds the saved game in memory
  subroutine G_ArchiveGame(buf, n, desc)
    integer(int8), allocatable, intent(inout) :: buf(:)
    integer, intent(out) :: n
    character(len=*), intent(in) :: desc
    integer :: i, k, j, s, th, m, kind
    character(len=24) :: d
    character(len=16) :: vs
    if (allocated(buf)) deallocate(buf)
    allocate(buf(0:65535))
    buf = 0
    n = 0
    d = desc
    do k = 1, 24
      if (k > len_trim(desc)) then
        call sb_put(buf, n, 0, 1)
      else
        call sb_put(buf, n, iachar(d(k:k)), 1)
      end if
    end do
    vs = 'version ' // itoa(demo_version())
    do k = 1, 16
      if (k > len_trim(vs)) then
        call sb_put(buf, n, 0, 1)
      else
        call sb_put(buf, n, iachar(vs(k:k)), 1)
      end if
    end do
    call sb_put(buf, n, gameskill, 1)
    call sb_put(buf, n, gameepisode, 1)
    call sb_put(buf, n, gamemap, 1)
    do i = 0, 3
      call sb_put(buf, n, lg(playeringame(i)), 1)
    end do
    call sb_put(buf, n, iand(shifta(leveltime, 16), 255), 1)
    call sb_put(buf, n, iand(shifta(leveltime, 8), 255), 1)
    call sb_put(buf, n, iand(leveltime, 255), 1)
    ! players
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      call sb_pad(buf, n)
      associate (p => players(i))
        call sb_put(buf, n, 0, 4)
        call sb_put(buf, n, p%playerstate, 4)
        call sb_put(buf, n, p%cmd%forwardmove, 1)
        call sb_put(buf, n, p%cmd%sidemove, 1)
        call sb_put(buf, n, p%cmd%angleturn, 2)
        call sb_put(buf, n, p%cmd%consistancy, 2)
        call sb_put(buf, n, p%cmd%chatchar, 1)
        call sb_put(buf, n, p%cmd%buttons, 1)
        call sb_put(buf, n, p%viewz, 4)
        call sb_put(buf, n, p%viewheight, 4)
        call sb_put(buf, n, p%deltaviewheight, 4)
        call sb_put(buf, n, p%bob, 4)
        call sb_put(buf, n, p%health, 4)
        call sb_put(buf, n, p%armorpoints, 4)
        call sb_put(buf, n, p%armortype, 4)
        do k = 0, 5
          call sb_put(buf, n, p%powers(k), 4)
        end do
        do k = 0, 5
          call sb_put(buf, n, lg(p%cards(k)), 4)
        end do
        call sb_put(buf, n, lg(p%backpack), 4)
        do k = 0, 3
          call sb_put(buf, n, p%frags(k), 4)
        end do
        call sb_put(buf, n, p%readyweapon, 4)
        call sb_put(buf, n, p%pendingweapon, 4)
        do k = 0, 8
          call sb_put(buf, n, lg(p%weaponowned(k)), 4)
        end do
        do k = 0, 3
          call sb_put(buf, n, p%ammo(k), 4)
        end do
        do k = 0, 3
          call sb_put(buf, n, p%maxammo(k), 4)
        end do
        call sb_put(buf, n, lg(p%attackdown), 4)
        call sb_put(buf, n, lg(p%usedown), 4)
        call sb_put(buf, n, p%cheats, 4)
        call sb_put(buf, n, p%refire, 4)
        call sb_put(buf, n, p%killcount, 4)
        call sb_put(buf, n, p%itemcount, 4)
        call sb_put(buf, n, p%secretcount, 4)
        call sb_put(buf, n, 0, 4)
        call sb_put(buf, n, p%damagecount, 4)
        call sb_put(buf, n, p%bonuscount, 4)
        call sb_put(buf, n, 0, 4)
        call sb_put(buf, n, p%extralight, 4)
        call sb_put(buf, n, p%fixedcolormap, 4)
        call sb_put(buf, n, p%colormap, 4)
        do k = 0, 1
          call sb_put(buf, n, p%psp_state(k), 4)
          call sb_put(buf, n, p%psp_tics(k), 4)
          call sb_put(buf, n, p%psp_sx(k), 4)
          call sb_put(buf, n, p%psp_sy(k), 4)
        end do
        call sb_put(buf, n, lg(p%didsecret), 4)
      end associate
    end do
    ! map
    do s = 0, numsectors - 1
      call sb_put(buf, n, shifta(sectors(s)%floorheight, 16), 2)
      call sb_put(buf, n, shifta(sectors(s)%ceilingheight, 16), 2)
      call sb_put(buf, n, sectors(s)%floorpic, 2)
      call sb_put(buf, n, sectors(s)%ceilingpic, 2)
      call sb_put(buf, n, sectors(s)%lightlevel, 2)
      call sb_put(buf, n, sectors(s)%special, 2)
      call sb_put(buf, n, sectors(s)%tag, 2)
    end do
    do i = 0, numlines - 1
      call sb_put(buf, n, lines(i)%flags, 2)
      call sb_put(buf, n, lines(i)%special, 2)
      call sb_put(buf, n, lines(i)%tag, 2)
      do j = 0, 1
        s = lines(i)%sidenum(j)
        if (s < 0) cycle
        call sb_put(buf, n, shifta(sides(s)%textureoffset, 16), 2)
        call sb_put(buf, n, shifta(sides(s)%rowoffset, 16), 2)
        call sb_put(buf, n, sides(s)%toptexture, 2)
        call sb_put(buf, n, sides(s)%bottomtexture, 2)
        call sb_put(buf, n, sides(s)%midtexture, 2)
      end do
    end do
    ! objects
    th = th_next(0)
    do while (th /= 0)
      if (.not. th_dead(th) .and. th_kind(th) == TK_MOBJ) then
        m = th_idx(th)
        if (.not. mobjs(m)%removed) then
          call sb_put(buf, n, 1, 1)
          call sb_pad(buf, n)
          associate (o => mobjs(m))
            call sb_put(buf, n, 0, 12)
            call sb_put(buf, n, o%x, 4)
            call sb_put(buf, n, o%y, 4)
            call sb_put(buf, n, o%z, 4)
            call sb_put(buf, n, 0, 8)
            call sb_put(buf, n, o%angle, 4)
            call sb_put(buf, n, o%sprite, 4)
            call sb_put(buf, n, o%frame, 4)
            call sb_put(buf, n, 0, 20)
            call sb_put(buf, n, o%radius, 4)
            call sb_put(buf, n, o%height, 4)
            call sb_put(buf, n, o%momx, 4)
            call sb_put(buf, n, o%momy, 4)
            call sb_put(buf, n, o%momz, 4)
            call sb_put(buf, n, 0, 4)
            call sb_put(buf, n, o%type, 4)
            call sb_put(buf, n, 0, 4)
            call sb_put(buf, n, o%tics, 4)
            call sb_put(buf, n, o%state, 4)
            call sb_put(buf, n, o%flags, 4)
            call sb_put(buf, n, o%health, 4)
            call sb_put(buf, n, o%movedir, 4)
            call sb_put(buf, n, o%movecount, 4)
            call sb_put(buf, n, o%lastseen, 4)
            call sb_put(buf, n, o%reactiontime, 4)
            call sb_put(buf, n, o%threshold, 4)
            call sb_put(buf, n, o%player, 4)
            call sb_put(buf, n, o%lastlook, 4)
            call sb_put(buf, n, o%sp_x, 2)
            call sb_put(buf, n, o%sp_y, 2)
            call sb_put(buf, n, o%sp_angle, 2)
            call sb_put(buf, n, o%sp_type, 2)
            call sb_put(buf, n, o%sp_options, 2)
            call sb_put(buf, n, 0, 4)
          end associate
        end if
      end if
      th = th_next(th)
    end do
    call sb_put(buf, n, 0, 1)
    ! movers
    th = th_next(0)
    do while (th /= 0)
      if (.not. th_dead(th) .and. th_kind(th) /= TK_MOBJ) then
        m = th_idx(th)
        kind = -1
        if (.not. movers(m)%removed) then
          select case (movers(m)%kind)
          case (TK_CEILING); kind = 0
          case (TK_DOOR); kind = 1
          case (TK_FLOOR); kind = 2
          case (TK_PLAT)
            if (.not. movers(m)%inactive) kind = 3
          case (TK_LIGHTFLASH); kind = 4
          case (TK_STROBE); kind = 5
          case (TK_GLOW); kind = 6
          end select
        end if
        if (kind >= 0) then
          call sb_put(buf, n, kind, 1)
          call sb_pad(buf, n)
          associate (v => movers(m))
            call sb_put(buf, n, 0, 8)
            call sb_put(buf, n, lg(.not. v%inactive), 4)
            select case (kind)
            case (0)
              call sb_put(buf, n, v%type, 4); call sb_put(buf, n, v%sector, 4)
              call sb_put(buf, n, v%bottomheight, 4); call sb_put(buf, n, v%topheight, 4)
              call sb_put(buf, n, v%speed, 4); call sb_put(buf, n, v%crush, 4)
              call sb_put(buf, n, v%direction, 4); call sb_put(buf, n, v%tag, 4)
              call sb_put(buf, n, v%olddirection, 4)
            case (1)
              call sb_put(buf, n, v%type, 4); call sb_put(buf, n, v%sector, 4)
              call sb_put(buf, n, v%topheight, 4); call sb_put(buf, n, v%speed, 4)
              call sb_put(buf, n, v%direction, 4); call sb_put(buf, n, v%topwait, 4)
              call sb_put(buf, n, v%topcountdown, 4)
            case (2)
              call sb_put(buf, n, v%type, 4); call sb_put(buf, n, v%crush, 4)
              call sb_put(buf, n, v%sector, 4); call sb_put(buf, n, v%direction, 4)
              call sb_put(buf, n, v%newspecial, 4); call sb_put(buf, n, v%texture, 2)
              call sb_put(buf, n, v%floordestheight, 4); call sb_put(buf, n, v%speed, 4)
            case (3)
              call sb_put(buf, n, v%sector, 4); call sb_put(buf, n, v%speed, 4)
              call sb_put(buf, n, v%low, 4); call sb_put(buf, n, v%high, 4)
              call sb_put(buf, n, v%wait, 4); call sb_put(buf, n, v%count, 4)
              call sb_put(buf, n, v%status, 4); call sb_put(buf, n, v%oldstatus, 4)
              call sb_put(buf, n, v%crush, 4); call sb_put(buf, n, v%tag, 4)
              call sb_put(buf, n, v%type, 4)
            case (4)
              call sb_put(buf, n, v%sector, 4); call sb_put(buf, n, v%count, 4)
              call sb_put(buf, n, v%maxlight, 4); call sb_put(buf, n, v%minlight, 4)
              call sb_put(buf, n, v%maxtime, 4); call sb_put(buf, n, v%mintime, 4)
            case (5)
              call sb_put(buf, n, v%sector, 4); call sb_put(buf, n, v%count, 4)
              call sb_put(buf, n, v%minlight, 4); call sb_put(buf, n, v%maxlight, 4)
              call sb_put(buf, n, v%darktime, 4); call sb_put(buf, n, v%brighttime, 4)
            case (6)
              call sb_put(buf, n, v%sector, 4); call sb_put(buf, n, v%minlight, 4)
              call sb_put(buf, n, v%maxlight, 4); call sb_put(buf, n, v%direction, 4)
            end select
          end associate
        end if
      end if
      th = th_next(th)
    end do
    call sb_put(buf, n, 7, 1)
    call sb_put(buf, n, 29, 1)
  end subroutine

  subroutine write_bytes(fname, buf, n)
    character(len=*), intent(in) :: fname
    integer(int8), intent(in) :: buf(0:)
    integer, intent(in) :: n
    integer :: u, ios
    open(newunit=u, file=fname, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios /= 0) then
      write(0, '(a)') 'could not write ' // fname
      return
    end if
    write(u, iostat=ios) buf(0:n-1)
    close(u)
  end subroutine

  subroutine G_DoSaveGame()
    integer(int8), allocatable :: buf(:)
    integer :: n
    call G_ArchiveGame(buf, n, savedescription)
    if (n > 180224) call I_Error('Savegame buffer overrun')
    call write_bytes(save_name(savegameslot), buf, n)
    gameaction = GA_NOTHING
    savedescription = ' '
    call g_msg(txt(TXT_GAME_SAVED)%s)
    if (debug_savehash) write(*, '(a,i0,a,i0,a,z8.8)') 'saved slot ', savegameslot, ' leveltime ', leveltime, &
         ' hash ', G_StateHash(.false.)
  end subroutine

  ! ---- reading ----
  integer function lb(buf, p, size)
    integer(int8), intent(in) :: buf(0:)
    integer, intent(inout) :: p
    integer, intent(in) :: size
    integer :: k, v
    if (p + size > ubound(buf, 1) + 1) call I_Error('Bad savegame')
    v = 0
    do k = 0, size - 1
      v = ior(v, ishft(ub(buf(p + k)), 8 * k))
    end do
    if (size == 1) v = wrap8(v)
    if (size == 2) v = wrap16(v)
    p = p + size
    lb = v
  end function

  integer function lbu(buf, p)
    integer(int8), intent(in) :: buf(0:)
    integer, intent(inout) :: p
    lbu = iand(lb(buf, p, 1), 255)
  end function

  subroutine lpad(p)
    integer, intent(inout) :: p
    p = p + modulo(-p, 4)
  end subroutine

  subroutine G_DoLoadGame()
    integer(int8), allocatable :: fbuf(:)
    integer(int8), allocatable :: buf(:)
    integer(int64) :: n64
    integer :: p, i, k, j, s, m, kind, skill, episode, map, lt, th
    character(len=16) :: vs, want
    logical :: ok
    gameaction = GA_NOTHING
    ok = read_file(trim(loadname), fbuf, n64)
    if (.not. ok) call I_Error("Couldn't read file " // trim(loadname))
    allocate(buf(0:int(n64) - 1))
    buf(0:int(n64) - 1) = fbuf(1:int(n64))
    if (n64 < 50) return
    vs = ' '
    do k = 1, 16
      if (buf(23 + k) /= 0) vs(k:k) = achar(ub(buf(23 + k)))
    end do
    want = 'version ' // itoa(demo_version())
    if (vs /= want) return
    ! the end of a running playback
    p = 40
    skill = lbu(buf, p)
    episode = lbu(buf, p)
    map = lbu(buf, p)
    do i = 0, 3
      playeringame(i) = lbu(buf, p) /= 0
    end do
    ! a new game with the skill of the file already in force (chapter 12 §6.2)
    gameskill = skill
    call G_InitNew(skill, episode, map)
    lt = lbu(buf, p)
    lt = ior(ishft(lt, 8), lbu(buf, p))
    lt = ior(ishft(lt, 8), lbu(buf, p))
    leveltime = lt
    ! players
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      call lpad(p)
      associate (pl => players(i))
        k = lb(buf, p, 4)
        pl%playerstate = lb(buf, p, 4)
        pl%cmd%forwardmove = lb(buf, p, 1)
        pl%cmd%sidemove = lb(buf, p, 1)
        pl%cmd%angleturn = lb(buf, p, 2)
        pl%cmd%consistancy = lb(buf, p, 2)
        pl%cmd%chatchar = lbu(buf, p)
        pl%cmd%buttons = lbu(buf, p)
        pl%viewz = lb(buf, p, 4)
        pl%viewheight = lb(buf, p, 4)
        pl%deltaviewheight = lb(buf, p, 4)
        pl%bob = lb(buf, p, 4)
        pl%health = lb(buf, p, 4)
        pl%armorpoints = lb(buf, p, 4)
        pl%armortype = lb(buf, p, 4)
        do k = 0, 5
          pl%powers(k) = lb(buf, p, 4)
        end do
        do k = 0, 5
          pl%cards(k) = lb(buf, p, 4) /= 0
        end do
        pl%backpack = lb(buf, p, 4) /= 0
        do k = 0, 3
          pl%frags(k) = lb(buf, p, 4)
        end do
        pl%readyweapon = lb(buf, p, 4)
        pl%pendingweapon = lb(buf, p, 4)
        do k = 0, 8
          pl%weaponowned(k) = lb(buf, p, 4) /= 0
        end do
        do k = 0, 3
          pl%ammo(k) = lb(buf, p, 4)
        end do
        do k = 0, 3
          pl%maxammo(k) = lb(buf, p, 4)
        end do
        pl%attackdown = lb(buf, p, 4) /= 0
        pl%usedown = lb(buf, p, 4) /= 0
        pl%cheats = lb(buf, p, 4)
        pl%refire = lb(buf, p, 4)
        pl%killcount = lb(buf, p, 4)
        pl%itemcount = lb(buf, p, 4)
        pl%secretcount = lb(buf, p, 4)
        k = lb(buf, p, 4)
        pl%damagecount = lb(buf, p, 4)
        pl%bonuscount = lb(buf, p, 4)
        k = lb(buf, p, 4)
        pl%extralight = lb(buf, p, 4)
        pl%fixedcolormap = lb(buf, p, 4)
        pl%colormap = lb(buf, p, 4)
        do k = 0, 1
          pl%psp_state(k) = lb(buf, p, 4)
          pl%psp_tics(k) = lb(buf, p, 4)
          pl%psp_sx(k) = lb(buf, p, 4)
          pl%psp_sy(k) = lb(buf, p, 4)
        end do
        pl%didsecret = lb(buf, p, 4) /= 0
        pl%mo = 0
        pl%attacker = 0
        pl%hasmessage = .false.
      end associate
    end do
    ! map
    do s = 0, numsectors - 1
      sectors(s)%floorheight = lb(buf, p, 2) * FRACUNIT
      sectors(s)%ceilingheight = lb(buf, p, 2) * FRACUNIT
      sectors(s)%floorpic = lb(buf, p, 2)
      sectors(s)%ceilingpic = lb(buf, p, 2)
      sectors(s)%lightlevel = lb(buf, p, 2)
      sectors(s)%special = lb(buf, p, 2)
      sectors(s)%tag = lb(buf, p, 2)
      sectors(s)%specialdata = 0
      sectors(s)%soundtarget = 0
      sectors(s)%soundtraversed = 0
    end do
    do i = 0, numlines - 1
      lines(i)%flags = lb(buf, p, 2)
      lines(i)%special = lb(buf, p, 2)
      lines(i)%tag = lb(buf, p, 2)
      do j = 0, 1
        s = lines(i)%sidenum(j)
        if (s < 0) cycle
        sides(s)%textureoffset = lb(buf, p, 2) * FRACUNIT
        sides(s)%rowoffset = lb(buf, p, 2) * FRACUNIT
        sides(s)%toptexture = lb(buf, p, 2)
        sides(s)%bottomtexture = lb(buf, p, 2)
        sides(s)%midtexture = lb(buf, p, 2)
      end do
    end do
    ! remove the objects and movers of the fresh level (ordinary removal), in order of creation
    th = th_next(0)
    do while (th /= 0)
      if (.not. th_dead(th) .and. th_kind(th) == TK_MOBJ) call P_RemoveMobj(th_idx(th))
      th = th_next(th)
    end do
    call P_InitThinkers()
    activeceilings = 0
    activeplats = 0
    numbraintargets = 0
    ! objects
    do
      kind = lbu(buf, p)
      if (kind == 0) exit
      if (kind /= 1) call I_Error('Unknown tclass ' // itoa(kind) // ' in savegame')
      call lpad(p)
      m = new_loaded_mobj()
      associate (o => mobjs(m))
        p = p + 12
        o%x = lb(buf, p, 4)
        o%y = lb(buf, p, 4)
        o%z = lb(buf, p, 4)
        p = p + 8
        o%angle = lb(buf, p, 4)
        o%sprite = lb(buf, p, 4)
        o%frame = lb(buf, p, 4)
        p = p + 20
        o%radius = lb(buf, p, 4)
        o%height = lb(buf, p, 4)
        o%momx = lb(buf, p, 4)
        o%momy = lb(buf, p, 4)
        o%momz = lb(buf, p, 4)
        p = p + 4
        o%type = lb(buf, p, 4)
        p = p + 4
        o%tics = lb(buf, p, 4)
        o%state = lb(buf, p, 4)
        o%flags = lb(buf, p, 4)
        o%health = lb(buf, p, 4)
        o%movedir = lb(buf, p, 4)
        o%movecount = lb(buf, p, 4)
        o%lastseen = lb(buf, p, 4)
        o%reactiontime = lb(buf, p, 4)
        o%threshold = lb(buf, p, 4)
        o%player = lb(buf, p, 4)
        o%lastlook = lb(buf, p, 4)
        o%sp_x = lb(buf, p, 2)
        o%sp_y = lb(buf, p, 2)
        o%sp_angle = lb(buf, p, 2)
        o%sp_type = lb(buf, p, 2)
        o%sp_options = lb(buf, p, 2)
        p = p + 4
        o%target = 0
        o%tracer = 0
      end associate
      call P_SetThingPosition(m)
      mobjs(m)%floorz = sectors(mobjs(m)%sector)%floorheight
      mobjs(m)%ceilingz = sectors(mobjs(m)%sector)%ceilingheight
      mobjs(m)%thinker = P_AddThinker(TK_MOBJ, m)
      if (mobjs(m)%player > 0 .and. mobjs(m)%player <= 4) players(mobjs(m)%player - 1)%mo = m
    end do
    ! movers
    do
      kind = lbu(buf, p)
      if (kind == 7) exit
      call lpad(p)
      select case (kind)
      case (0)
        m = P_NewMover(TK_CEILING)
      case (1)
        m = P_NewMover(TK_DOOR)
      case (2)
        m = P_NewMover(TK_FLOOR)
      case (3)
        m = P_NewMover(TK_PLAT)
      case (4)
        m = P_NewMover(TK_LIGHTFLASH)
      case (5)
        m = P_NewMover(TK_STROBE)
      case (6)
        m = P_NewMover(TK_GLOW)
      case default
        call I_Error('P_UnarchiveSpecials:Unknown tclass ' // itoa(kind) // ' in savegame')
      end select
      associate (v => movers(m))
        p = p + 8
        k = lb(buf, p, 4)
        ! the sector is the first or second value of every kind: check it before it is used
        j = p
        if (kind == 2) j = p + 8
        if (kind == 0 .or. kind == 1) j = p + 4
        s = lb(buf, j, 4)
        if (s < 0 .or. s >= numsectors) call I_Error('Bad savegame: sector ' // itoa(s))
        v%inactive = .false.
        if (kind == 0 .or. kind == 3) v%inactive = (k == 0)
        select case (kind)
        case (0)
          v%type = lb(buf, p, 4); v%sector = lb(buf, p, 4)
          v%bottomheight = lb(buf, p, 4); v%topheight = lb(buf, p, 4)
          v%speed = lb(buf, p, 4); v%crush = lb(buf, p, 4)
          v%direction = lb(buf, p, 4); v%tag = lb(buf, p, 4)
          v%olddirection = lb(buf, p, 4)
          sectors(v%sector)%specialdata = m
          call P_AddActiveCeiling(m)
        case (1)
          v%type = lb(buf, p, 4); v%sector = lb(buf, p, 4)
          v%topheight = lb(buf, p, 4); v%speed = lb(buf, p, 4)
          v%direction = lb(buf, p, 4); v%topwait = lb(buf, p, 4)
          v%topcountdown = lb(buf, p, 4)
          sectors(v%sector)%specialdata = m
        case (2)
          v%type = lb(buf, p, 4); v%crush = lb(buf, p, 4)
          v%sector = lb(buf, p, 4); v%direction = lb(buf, p, 4)
          v%newspecial = lb(buf, p, 4); v%texture = lb(buf, p, 2)
          v%floordestheight = lb(buf, p, 4); v%speed = lb(buf, p, 4)
          sectors(v%sector)%specialdata = m
        case (3)
          v%sector = lb(buf, p, 4); v%speed = lb(buf, p, 4)
          v%low = lb(buf, p, 4); v%high = lb(buf, p, 4)
          v%wait = lb(buf, p, 4); v%count = lb(buf, p, 4)
          v%status = lb(buf, p, 4); v%oldstatus = lb(buf, p, 4)
          v%crush = lb(buf, p, 4); v%tag = lb(buf, p, 4)
          v%type = lb(buf, p, 4)
          sectors(v%sector)%specialdata = m
          call P_AddActivePlat(m)
        case (4)
          v%sector = lb(buf, p, 4); v%count = lb(buf, p, 4)
          v%maxlight = lb(buf, p, 4); v%minlight = lb(buf, p, 4)
          v%maxtime = lb(buf, p, 4); v%mintime = lb(buf, p, 4)
        case (5)
          v%sector = lb(buf, p, 4); v%count = lb(buf, p, 4)
          v%minlight = lb(buf, p, 4); v%maxlight = lb(buf, p, 4)
          v%darktime = lb(buf, p, 4); v%brighttime = lb(buf, p, 4)
        case (6)
          v%sector = lb(buf, p, 4); v%minlight = lb(buf, p, 4)
          v%maxlight = lb(buf, p, 4); v%direction = lb(buf, p, 4)
        end select
      end associate
    end do
    if (lbu(buf, p) /= 29) call I_Error('Bad savegame')
    if (debug_savehash) write(*, '(a,i0,a,z8.8)') 'loaded leveltime ', leveltime, ' hash ', G_StateHash(.false.)
    if (resave_slot >= 0) then
      savegameslot = resave_slot
      savedescription = ' '
      do k = 1, 24
        if (buf(k - 1) == 0) exit
        savedescription(k:k) = achar(ub(buf(k - 1)))
      end do
      call G_DoSaveGame()
      resave_slot = -1
    end if
  end subroutine

  ! a new object slot without draws (chapter 12 §6.1 step 8)
  integer function new_loaded_mobj()
    type(mobj_t), allocatable :: t(:)
    if (nummobjs + 1 > size(mobjs)) then
      allocate(t(1:2*size(mobjs)))
      t(1:nummobjs) = mobjs(1:nummobjs)
      call move_alloc(t, mobjs)
    end if
    nummobjs = nummobjs + 1
    mobjs(nummobjs) = mobj_t()
    new_loaded_mobj = nummobjs
  end function
