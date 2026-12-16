  ! ===================================================== loading a level (chapter 03 sections 2 and 3)

  function map_name(episode, map) result(name)
    integer, intent(in) :: episode, map
    character(len=8) :: name
    if (isdoom2()) then
      write (name, '("MAP",i2.2)') map
    else
      name = 'E' // itoa(episode) // 'M' // itoa(map)
    end if
  end function

  subroutine setup_level(episode, map)
    integer, intent(in) :: episode, map
    integer :: p, l, i
    character(len=8) :: name
    totalkills = 0; totalitems = 0; totalsecret = 0
    wbs%partime = 180
    do p = 0, 3
      players(p)%kills = 0; players(p)%items = 0; players(p)%secrets = 0
    end do
    players(consoleplayer)%viewz = 1
    call s_stop_all()
    call s_music_for_level()
    call init_thinkers()
    do p = 0, 3
      nullify (players(p)%mo, players(p)%attacker)
    end do
    nullify (tmthing, linetarget, shootthing, usething, slidemo)
    name = map_name(episode, map)
    l = get_lump(name)
    leveltime = 0
    call load_vertexes(l + 4)
    call load_sectors(l + 8)
    call load_sides(l + 3)
    call load_lines(l + 2)
    call load_blockmap(l + 10)
    call load_segs(l + 5)
    call load_subsectors(l + 6)
    call load_nodes(l + 7)
    call group_lines()
    call load_reject(l + 9)
    bodyqueslot = 0
    do i = 0, 31
      nullify (bodyque(i)%p)
    end do
    numdmstarts = 0
    starthere = .false.
    call load_things(l + 1)
    if (deathmatch /= 0) then
      do p = 0, 3
        if (playeringame(p)) then
          nullify (players(p)%mo)
          call deathmatch_spawn(p, .true.)
        end if
      end do
    end if
    iquehead = 0; iquetail = 0
    call spawn_specials()
  end subroutine

  subroutine load_vertexes(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i
    b => lump_data(l)
    numverts = size(b)/4
    if (allocated(vx)) deallocate (vx, vy)
    allocate (vx(0:max(numverts,1)-1), vy(0:max(numverts,1)-1))
    do i = 0, numverts - 1
      vx(i) = shiftl(s16(b, 4*i+1), 16)
      vy(i) = shiftl(s16(b, 4*i+3), 16)
    end do
  end subroutine

  subroutine load_sectors(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, o
    b => lump_data(l)
    numsectors = size(b)/26
    if (allocated(sectors)) deallocate (sectors)
    allocate (sectors(0:numsectors))
    do i = 0, numsectors - 1
      o = 26*i
      sectors(i)%floorh = shiftl(s16(b, o+1), 16)
      sectors(i)%ceilh = shiftl(s16(b, o+3), 16)
      sectors(i)%floorpic = flat_num(getname8(b, o+5))
      sectors(i)%ceilpic = flat_num(getname8(b, o+13))
      sectors(i)%light = s16(b, o+21)
      sectors(i)%special = s16(b, o+23)
      sectors(i)%tag = s16(b, o+25)
    end do
    ! stands behind a wall piece that is flagged two-sided without another side
    sectors(numsectors)%floorh = 1675863
    sectors(numsectors)%ceilh = 7341812
  end subroutine

  subroutine load_sides(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, o
    b => lump_data(l)
    numsides = size(b)/30
    if (allocated(sides)) deallocate (sides)
    allocate (sides(0:max(numsides,1)-1))
    do i = 0, numsides - 1
      o = 30*i
      sides(i)%xoff = shiftl(s16(b, o+1), 16)
      sides(i)%yoff = shiftl(s16(b, o+3), 16)
      sides(i)%top = texture_num(getname8(b, o+5))
      sides(i)%bottom = texture_num(getname8(b, o+13))
      sides(i)%mid = texture_num(getname8(b, o+21))
      sides(i)%sector = s16(b, o+29)
    end do
  end subroutine

  subroutine load_lines(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, o, x2, y2
    b => lump_data(l)
    numlines = size(b)/14
    if (allocated(lines)) deallocate (lines)
    allocate (lines(0:max(numlines,1)-1))
    do i = 0, numlines - 1
      o = 14*i
      associate (li => lines(i))
        li%v1 = u16(b, o+1)
        li%v2 = u16(b, o+3)
        li%flags = s16(b, o+5)
        li%special = s16(b, o+7)
        li%tag = s16(b, o+9)
        li%side(0) = s16(b, o+11)
        li%side(1) = s16(b, o+13)
        li%x1 = vx(li%v1); li%y1 = vy(li%v1)
        x2 = vx(li%v2); y2 = vy(li%v2)
        li%dx = x2 - li%x1
        li%dy = y2 - li%y1
        li%bleft = min(li%x1, x2); li%bright = max(li%x1, x2)
        li%bbottom = min(li%y1, y2); li%btop = max(li%y1, y2)
        if (li%dx == 0) then
          li%slope = 1
        else if (li%dy == 0) then
          li%slope = 0
        else if (fdiv(li%dy, li%dx) > 0) then
          li%slope = 2
        else
          li%slope = 3
        end if
        if (li%side(0) == -1) call fatal('Line ' // itoa(i) // ' without a front side')
        li%front = sides(iand(li%side(0), 65535))%sector
        if (li%side(1) /= -1) li%back = sides(iand(li%side(1), 65535))%sector
      end associate
    end do
  end subroutine

  subroutine load_blockmap(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, n
    b => lump_data(l)
    n = size(b)/2
    if (allocated(blockmap)) deallocate (blockmap)
    allocate (blockmap(0:n-1))
    do i = 0, n - 1
      blockmap(i) = s16(b, 2*i+1)
    end do
    bmaporgx = shiftl(blockmap(0), 16)
    bmaporgy = shiftl(blockmap(1), 16)
    bmapwidth = blockmap(2)
    bmapheight = blockmap(3)
    bmapcells = bmapwidth*bmapheight
    if (allocated(blocklinks)) deallocate (blocklinks)
    allocate (blocklinks(0:max(bmapcells,1)-1))
  end subroutine

  subroutine load_segs(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, o, s2
    b => lump_data(l)
    numsegs = size(b)/12
    if (allocated(segs)) deallocate (segs)
    allocate (segs(0:max(numsegs,1)-1))
    do i = 0, numsegs - 1
      o = 12*i
      associate (sg => segs(i))
        sg%v1 = u16(b, o+1)
        sg%v2 = u16(b, o+3)
        sg%angle = shiftl(s16(b, o+5), 16)
        sg%line = u16(b, o+7)
        sg%side = s16(b, o+9)
        sg%offset = shiftl(s16(b, o+11), 16)
        sg%sidedef = lines(sg%line)%side(iand(sg%side, 1))
        if (sg%sidedef == -1) call fatal('Wall piece ' // itoa(i) // ' on a side that does not exist')
        sg%front = sides(sg%sidedef)%sector
        if (iand(lines(sg%line)%flags, ml_twosided) /= 0) then
          s2 = lines(sg%line)%side(ieor(iand(sg%side, 1), 1))
          if (s2 == -1) then
            sg%back = numsectors
          else
            sg%back = sides(s2)%sector
          end if
        end if
      end associate
    end do
  end subroutine

  subroutine load_subsectors(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i
    b => lump_data(l)
    numsubs = size(b)/4
    if (allocated(subs)) deallocate (subs)
    allocate (subs(0:max(numsubs,1)-1))
    do i = 0, numsubs - 1
      subs(i)%n = u16(b, 4*i+1)
      subs(i)%first = u16(b, 4*i+3)
      subs(i)%sector = segs(subs(i)%first)%front
    end do
  end subroutine

  subroutine load_nodes(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, k, j, o
    b => lump_data(l)
    numnodes = size(b)/28
    if (allocated(nodes)) deallocate (nodes)
    allocate (nodes(0:max(numnodes,1)-1))
    do i = 0, numnodes - 1
      o = 28*i
      nodes(i)%x = shiftl(s16(b, o+1), 16)
      nodes(i)%y = shiftl(s16(b, o+3), 16)
      nodes(i)%dx = shiftl(s16(b, o+5), 16)
      nodes(i)%dy = shiftl(s16(b, o+7), 16)
      do k = 0, 1
        do j = 0, 3
          nodes(i)%bbox(j, k) = shiftl(s16(b, o + 9 + 8*k + 2*j), 16)
        end do
        nodes(i)%child(k) = u16(b, o + 25 + 2*k)
      end do
    end do
  end subroutine

  subroutine group_lines()
    integer :: i, s, k, l, r, t, b, w, x, y
    integer, allocatable :: fill(:)
    do i = 0, numlines - 1
      sectors(lines(i)%front)%nlines = sectors(lines(i)%front)%nlines + 1
      if (lines(i)%back >= 0 .and. lines(i)%back /= lines(i)%front) &
        sectors(lines(i)%back)%nlines = sectors(lines(i)%back)%nlines + 1
    end do
    totalseclines = 0
    allocate (fill(0:numsectors-1))
    do s = 0, numsectors - 1
      sectors(s)%firstline = totalseclines
      fill(s) = totalseclines
      totalseclines = totalseclines + sectors(s)%nlines
    end do
    if (allocated(seclines)) deallocate (seclines)
    allocate (seclines(0:max(totalseclines,1)-1))
    do i = 0, numlines - 1
      s = lines(i)%front
      seclines(fill(s)) = i
      fill(s) = fill(s) + 1
      if (lines(i)%back >= 0 .and. lines(i)%back /= s) then
        s = lines(i)%back
        seclines(fill(s)) = i
        fill(s) = fill(s) + 1
      end if
    end do
    do s = 0, numsectors - 1
      w = maxint; r = minint; b = maxint; t = minint
      do k = 0, sectors(s)%nlines - 1
        l = seclines(sectors(s)%firstline + k)
        do i = 0, 1
          x = vx(merge(lines(l)%v1, lines(l)%v2, i == 0))
          y = vy(merge(lines(l)%v1, lines(l)%v2, i == 0))
          if (x < w) then
            w = x
          else if (x > r) then
            r = x
          end if
          if (y < b) then
            b = y
          else if (y > t) then
            t = y
          end if
        end do
      end do
      sectors(s)%sx = (w + r)/2
      sectors(s)%sy = (b + t)/2
      if (sectors(s)%nlines == 0) then
        sectors(s)%sx = 0
        sectors(s)%sy = 0
      end if
      sectors(s)%bbt = min(shifta(t - bmaporgy + maxradius, 23), bmapheight - 1)
      sectors(s)%bbb = max(shifta(b - bmaporgy - maxradius, 23), 0)
      sectors(s)%bbr = min(shifta(r - bmaporgx + maxradius, 23), bmapwidth - 1)
      sectors(s)%bbl = max(shifta(w - bmaporgx - maxradius, 23), 0)
    end do
  end subroutine

  subroutine load_reject(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: need, i, pad(0:15)
    b => lump_data(l)
    need = (numsectors*numsectors + 7)/8
    if (allocated(reject)) deallocate (reject)
    allocate (reject(0:max(need, size(b)) - 1))
    reject = 0
    do i = 0, size(b) - 1
      reject(i) = u8(b, i+1)
    end do
    pad = 0
    i = 4*totalseclines + 24
    pad(0:3) = [iand(i, 255), iand(shiftr(i, 8), 255), iand(shiftr(i, 16), 255), iand(shiftr(i, 24), 255)]
    pad(8) = 50
    pad(12:14) = [int(z'11'), int(z'4A'), int(z'1D')]
    do i = 0, 15
      if (size(b) + i < need) reject(size(b) + i) = pad(i)
    end do
  end subroutine

  subroutine load_things(l)
    integer, intent(in) :: l
    integer(b1), pointer :: b(:)
    integer :: i, o, p
    type(mapthing_t) :: mt
    b => lump_data(l)
    do i = 0, size(b)/10 - 1
      o = 10*i
      mt = mapthing_t(s16(b, o+1), s16(b, o+3), s16(b, o+5), s16(b, o+7), s16(b, o+9))
      if (.not. isdoom2()) then
        select case (mt%typ)
        case (64:69, 71, 84, 88, 89); exit
        end select
      end if
      call spawn_map_thing(mt)
    end do
    if (deathmatch == 0) then
      do p = 0, 3
        if (playeringame(p) .and. .not. starthere(p)) call fatal('P_LoadThings: Player ' // itoa(p + 1) // ' start missing')
      end do
    end if
  end subroutine
