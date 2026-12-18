  ! ---------------------------------------------------------------- game data and level loading (chapter 03)
  integer function texture_check(name)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    integer :: i
    nm = upper(name)
    if (nm(1:1) == '-') then
      texture_check = 0
      return
    end if
    do i = 0, numtextures - 1
      if (texname(i) == nm) then
        texture_check = i
        return
      end if
    end do
    texture_check = -1
  end function

  integer function texture_num(name)
    character(len=*), intent(in) :: name
    texture_num = texture_check(name)
    if (texture_num == -1) call fatal('R_TextureNumForName: ' // trim(name) // ' not found')
  end function

  integer function flat_num(name)
    character(len=*), intent(in) :: name
    integer :: l
    l = check_num_for_name(name)
    if (l == -1) call fatal('R_FlatNumForName: ' // trim(name) // ' not found')
    flat_num = l - firstflat
  end function

  subroutine read_texture_lump(lname, patchlump, npn)
    character(len=*), intent(in) :: lname
    integer, intent(in) :: npn
    integer, intent(in) :: patchlump(0:)
    integer(int8), allocatable :: b(:)
    integer :: l, n, i, ofs, np, j, k, pn
    l = check_num_for_name(lname)
    if (l < 0) return
    call lump_data(l, b)
    n = rd32(b, 0)
    do i = 0, n - 1
      ofs = rd32(b, 4 + 4 * i)
      if (ofs > size(b)) call fatal('R_InitTextures: bad texture directory')
      k = numtextures
      call grow_textures(k + 1)
      texname(k) = namefrom(b, ofs)
      texwidth(k) = rd16(b, ofs + 12)
      texheight(k) = rd16(b, ofs + 14)
      np = rd16(b, ofs + 20)
      tex_npatch(k) = np
      tex_pfirst(k) = ntp
      call grow_tp(ntp + max(np, 0))
      do j = 0, np - 1
        tp_x(ntp) = rd16(b, ofs + 22 + 10 * j)
        tp_y(ntp) = rd16(b, ofs + 24 + 10 * j)
        pn = rd16(b, ofs + 26 + 10 * j)
        if (pn >= 0 .and. pn < npn) then
          tp_lump(ntp) = patchlump(pn)
        else
          tp_lump(ntp) = -1
        end if
        if (tp_lump(ntp) < 0) call fatal('R_InitTextures: Missing patch in texture ' // trim(texname(k)))
        ntp = ntp + 1
      end do
      numtextures = k + 1
    end do
  end subroutine

  subroutine grow_textures(n)
    integer, intent(in) :: n
    character(len=8), allocatable :: t1(:)
    integer, allocatable :: t2(:)
    integer :: cap
    if (allocated(texname)) then
      if (size(texname) >= n) return
      cap = max(2 * size(texname), n)
      allocate(t1(0:cap-1)); t1(0:size(texname)-1) = texname; call move_alloc(t1, texname)
      call gi(texwidth); call gi(texheight); call gi(tex_npatch); call gi(tex_pfirst)
    else
      cap = max(n, 256)
      allocate(texname(0:cap-1), texwidth(0:cap-1), texheight(0:cap-1), tex_npatch(0:cap-1), tex_pfirst(0:cap-1))
      texwidth = 0; texheight = 0
    end if
  contains
    subroutine gi(a)
      integer, allocatable, intent(inout) :: a(:)
      allocate(t2(0:cap-1)); t2 = 0; t2(0:size(a)-1) = a; call move_alloc(t2, a)
    end subroutine
  end subroutine

  subroutine grow_tp(n)
    integer, intent(in) :: n
    integer :: cap
    integer, allocatable :: t(:)
    if (.not. allocated(tp_x)) then
      cap = max(n, 1024)
      allocate(tp_x(0:cap-1), tp_y(0:cap-1), tp_lump(0:cap-1))
      return
    end if
    if (size(tp_x) >= n) return
    cap = max(2 * size(tp_x), n)
    allocate(t(0:cap-1)); t(0:size(tp_x)-1) = tp_x; call move_alloc(t, tp_x)
    allocate(t(0:cap-1)); t(0:size(tp_y)-1) = tp_y; call move_alloc(t, tp_y)
    allocate(t(0:cap-1)); t(0:size(tp_lump)-1) = tp_lump; call move_alloc(t, tp_lump)
  end subroutine

  subroutine init_game_data()
    integer(int8), allocatable :: b(:)
    integer, allocatable :: patchlump(:)
    integer :: npn, i, l, k, f, lst, episodes
    if (.not. allocated(spechit)) allocate(spechit(64))
    if (.not. allocated(ic_frac)) allocate(ic_frac(512), ic_isaline(512), ic_ref(512))
    ! patches and textures
    call lump_data(get_num_for_name('PNAMES'), b)
    npn = rd32(b, 0)
    allocate(patchlump(0:max(npn, 1) - 1))
    do i = 0, npn - 1
      patchlump(i) = check_num_for_name(namefrom(b, 4 + 8 * i))
    end do
    numtextures = 0
    ntp = 0
    call read_texture_lump('TEXTURE1', patchlump, npn)
    if (check_num_for_name('TEXTURE1') < 0) call fatal('W_GetNumForName: TEXTURE1 not found!')
    call read_texture_lump('TEXTURE2', patchlump, npn)
    allocate(texturetranslation(0:numtextures))
    do i = 0, numtextures
      texturetranslation(i) = i
    end do
    ! flats
    firstflat = get_num_for_name('F_START') + 1
    lastflat = get_num_for_name('F_END') - 1
    numflats = lastflat - firstflat + 1
    allocate(flattranslation(0:max(numflats, 1)))
    do i = 0, max(numflats, 1)
      flattranslation(i) = i
    end do
    skyflatnum = flat_num('F_SKY1')
    ! switches
    if (gamemode == ED_SHAREWARE) then
      episodes = 1
    else if (gamemode == ED_COMMERCIAL) then
      episodes = 3
    else
      episodes = 2
    end if
    numswitchlist = 0
    do i = 1, NUMSWITCHES
      if (SW_GAME(i) <= episodes) then
        switchlist(numswitchlist) = texture_num(SW_OFF(i))
        switchlist(numswitchlist + 1) = texture_num(SW_ON(i))
        numswitchlist = numswitchlist + 2
      end if
    end do
    ! animations
    numanims = 0
    do i = 1, NUMANIMDEFS
      if (AN_ISTEX(i) /= 0) then
        if (texture_check(AN_FIRST(i)) == -1) cycle
        f = texture_num(AN_FIRST(i)); lst = texture_num(AN_LAST(i))
      else
        if (check_num_for_name(AN_FIRST(i)) == -1) cycle
        f = flat_num(AN_FIRST(i)); lst = flat_num(AN_LAST(i))
      end if
      numanims = numanims + 1
      k = numanims
      anim_istexture(k) = AN_ISTEX(i) /= 0
      anim_basepic(k) = f
      anim_numpics(k) = lst - f + 1
      anim_speed(k) = AN_SPEED(i)
      if (anim_numpics(k) < 2) call fatal('P_InitPicAnims: bad cycle from ' // trim(AN_FIRST(i)) // ' to ' // &
        trim(AN_LAST(i)))
    end do
    l = 0
  end subroutine

  ! ------------------------------------------------------------------ level
  subroutine add_to_box(box, x, y)
    integer(int32), intent(inout) :: box(4)
    integer(int32), intent(in) :: x, y
    if (x < box(BOXLEFT)) then
      box(BOXLEFT) = x
    else if (x > box(BOXRIGHT)) then
      box(BOXRIGHT) = x
    end if
    if (y < box(BOXBOTTOM)) then
      box(BOXBOTTOM) = y
    else if (y > box(BOXTOP)) then
      box(BOXTOP) = y
    end if
  end subroutine

  subroutine setup_level(episode, map)
    integer, intent(in) :: episode, map
    character(len=8) :: lname
    integer :: lumpnum, i, n, j, k, s, ld, side, sd, f, b, total, cnt, sec, v
    integer(int8), allocatable :: d(:)
    integer(int32) :: bbox(4), blk
    type(mapthing_t) :: mt
    logical :: spawn, has_start(0:3)
    ! step 1
    totalkills = 0; totalitems = 0; totalsecret = 0
    wminfo_maxfrags = 0
    wminfo_partime = 180
    do i = 0, MAXPLAYERS - 1
      players(i)%killcount = 0; players(i)%secretcount = 0; players(i)%itemcount = 0
    end do
    players(consoleplayer)%viewz = 1
    call s_stop_all()
    call level_music(episode, map)
    call thinkers_clear()
    if (gamemode == ED_COMMERCIAL) then
      write(lname, '(a,i2.2)') 'MAP', map
    else
      write(lname, '(a,i1,a,i1)') 'E', episode, 'M', map
    end if
    lumpnum = get_num_for_name(lname)
    leveltime = 0

    ! vertexes
    call lump_data(lumpnum + 4, d)
    numvertexes = size(d) / 4
    if (allocated(vertexes)) deallocate(vertexes)
    allocate(vertexes(0:max(numvertexes, 1) - 1))
    do i = 0, numvertexes - 1
      vertexes(i)%x = shiftl(rd16(d, 4*i), 16)
      vertexes(i)%y = shiftl(rd16(d, 4*i + 2), 16)
    end do
    ! sectors (+1 made-up sector)
    call lump_data(lumpnum + 8, d)
    numsectors = size(d) / 26
    if (allocated(sectors)) deallocate(sectors)
    allocate(sectors(0:numsectors))
    do i = 0, numsectors - 1
      k = 26 * i
      sectors(i)%floorheight = shiftl(rd16(d, k), 16)
      sectors(i)%ceilingheight = shiftl(rd16(d, k + 2), 16)
      sectors(i)%floorpic = flat_num(namefrom(d, k + 4))
      sectors(i)%ceilingpic = flat_num(namefrom(d, k + 12))
      sectors(i)%lightlevel = rd16(d, k + 20)
      sectors(i)%special = rd16(d, k + 22)
      sectors(i)%tag = rd16(d, k + 24)
      sectors(i)%thinglist = 0
      sectors(i)%specialdata = 0
      sectors(i)%soundtarget = 0
      sectors(i)%soundtraversed = 0
    end do
    sectors(numsectors)%floorheight = 1675863
    sectors(numsectors)%ceilingheight = 7341812
    ! sides
    call lump_data(lumpnum + 3, d)
    numsides = size(d) / 30
    if (allocated(sides)) deallocate(sides)
    allocate(sides(0:max(numsides, 1) - 1))
    do i = 0, numsides - 1
      k = 30 * i
      sides(i)%textureoffset = shiftl(rd16(d, k), 16)
      sides(i)%rowoffset = shiftl(rd16(d, k + 2), 16)
      sides(i)%toptexture = texture_num(namefrom(d, k + 4))
      sides(i)%bottomtexture = texture_num(namefrom(d, k + 12))
      sides(i)%midtexture = texture_num(namefrom(d, k + 20))
      sides(i)%sector = rd16(d, k + 28)
    end do
    ! lines
    call lump_data(lumpnum + 2, d)
    numlines = size(d) / 14
    if (allocated(lines)) deallocate(lines)
    allocate(lines(0:max(numlines, 1) - 1))
    do i = 0, numlines - 1
      k = 14 * i
      lines(i)%v1 = rd16(d, k); lines(i)%v2 = rd16(d, k + 2)
      lines(i)%flags = rd16(d, k + 4)
      lines(i)%special = rd16(d, k + 6)
      lines(i)%tag = rd16(d, k + 8)
      lines(i)%sidenum(1) = rd16(d, k + 10)
      lines(i)%sidenum(2) = rd16(d, k + 12)
      lines(i)%dx = vertexes(lines(i)%v2)%x - vertexes(lines(i)%v1)%x
      lines(i)%dy = vertexes(lines(i)%v2)%y - vertexes(lines(i)%v1)%y
      if (lines(i)%dx == 0) then
        lines(i)%slopetype = ST_VERTICAL
      else if (lines(i)%dy == 0) then
        lines(i)%slopetype = ST_HORIZONTAL
      else if (fdiv(lines(i)%dy, lines(i)%dx) > 0) then
        lines(i)%slopetype = ST_POSITIVE
      else
        lines(i)%slopetype = ST_NEGATIVE
      end if
      lines(i)%bbox(BOXLEFT) = min(vertexes(lines(i)%v1)%x, vertexes(lines(i)%v2)%x)
      lines(i)%bbox(BOXRIGHT) = max(vertexes(lines(i)%v1)%x, vertexes(lines(i)%v2)%x)
      lines(i)%bbox(BOXBOTTOM) = min(vertexes(lines(i)%v1)%y, vertexes(lines(i)%v2)%y)
      lines(i)%bbox(BOXTOP) = max(vertexes(lines(i)%v1)%y, vertexes(lines(i)%v2)%y)
      if (lines(i)%sidenum(1) /= -1) then
        lines(i)%frontsector = sides(lines(i)%sidenum(1))%sector
      else
        call fatal('P_LoadLineDefs: linedef ' // itoa(i) // ' without a front side')
      end if
      if (lines(i)%sidenum(2) /= -1) then
        lines(i)%backsector = sides(lines(i)%sidenum(2))%sector
      else
        lines(i)%backsector = -1
      end if
      lines(i)%validcount = 0
    end do
    ! subsectors
    call lump_data(lumpnum + 6, d)
    numsubsectors = size(d) / 4
    if (allocated(subsectors)) deallocate(subsectors)
    allocate(subsectors(0:max(numsubsectors, 1) - 1))
    do i = 0, numsubsectors - 1
      subsectors(i)%numlines = rd16(d, 4*i)
      subsectors(i)%firstline = rd16(d, 4*i + 2)
    end do
    ! nodes
    call lump_data(lumpnum + 7, d)
    numnodes = size(d) / 28
    if (allocated(nodes)) deallocate(nodes)
    allocate(nodes(0:max(numnodes, 1) - 1))
    do i = 0, numnodes - 1
      k = 28 * i
      nodes(i)%x = shiftl(rd16(d, k), 16); nodes(i)%y = shiftl(rd16(d, k + 2), 16)
      nodes(i)%dx = shiftl(rd16(d, k + 4), 16); nodes(i)%dy = shiftl(rd16(d, k + 6), 16)
      do j = 1, 2
        do s = 1, 4
          nodes(i)%bbox(s, j) = shiftl(rd16(d, k + 8 + 8 * (j - 1) + 2 * (s - 1)), 16)
        end do
        nodes(i)%children(j) = rdu16(d, k + 24 + 2 * (j - 1))
      end do
    end do
    ! segs
    call lump_data(lumpnum + 5, d)
    numsegs = size(d) / 12
    if (allocated(segs)) deallocate(segs)
    allocate(segs(0:max(numsegs, 1) - 1))
    do i = 0, numsegs - 1
      k = 12 * i
      segs(i)%v1 = rd16(d, k); segs(i)%v2 = rd16(d, k + 2)
      segs(i)%angle = shiftl(rdu16(d, k + 4), 16)
      ld = rd16(d, k + 6)
      side = rd16(d, k + 8)
      segs(i)%offset = shiftl(rd16(d, k + 10), 16)
      segs(i)%linedef = ld
      segs(i)%side = side
      sd = lines(ld)%sidenum(side + 1)
      if (sd == -1) call fatal('P_LoadSegs: seg ' // itoa(i) // ' refers to a missing side')
      segs(i)%sidedef = sd
      segs(i)%frontsector = sides(sd)%sector
      if (iand(lines(ld)%flags, 4) /= 0) then
        sd = lines(ld)%sidenum(2 - side)
        if (sd == -1) then
          segs(i)%backsector = numsectors
        else
          segs(i)%backsector = sides(sd)%sector
        end if
      else
        segs(i)%backsector = -1
      end if
    end do
    ! blockmap
    call lump_data(lumpnum + 10, d)
    n = size(d) / 2
    if (allocated(blockmaplump)) deallocate(blockmaplump)
    allocate(blockmaplump(0:max(n, 4) - 1))
    blockmaplump = 0
    do i = 0, n - 1
      v = rdu16(d, 2 * i)
      if (v == 65535) v = -1
      blockmaplump(i) = v
    end do
    bmaporgx = shiftl(rd16(d, 0), 16)
    bmaporgy = shiftl(rd16(d, 2), 16)
    bmapwidth = rd16(d, 4)
    bmapheight = rd16(d, 6)
    nblocklinks = max(bmapwidth * bmapheight, 0)
    if (allocated(blocklinks)) deallocate(blocklinks)
    allocate(blocklinks(0:max(nblocklinks, 1) - 1))
    blocklinks = 0
    ! subsector sectors
    do i = 0, numsubsectors - 1
      subsectors(i)%sector = sides(segs(subsectors(i)%firstline)%sidedef)%sector
    end do
    ! sector line lists
    total = 0
    do i = 0, numlines - 1
      total = total + 1
      if (lines(i)%backsector /= -1 .and. lines(i)%backsector /= lines(i)%frontsector) total = total + 1
    end do
    totallinebuffer = total
    if (allocated(linebuffer)) deallocate(linebuffer)
    allocate(linebuffer(0:max(total, 1) - 1))
    do i = 0, numsectors
      sectors(i)%linecount = 0
    end do
    do i = 0, numlines - 1
      f = lines(i)%frontsector; b = lines(i)%backsector
      sectors(f)%linecount = sectors(f)%linecount + 1
      if (b /= -1 .and. b /= f) sectors(b)%linecount = sectors(b)%linecount + 1
    end do
    cnt = 0
    do sec = 0, numsectors - 1
      sectors(sec)%lines = cnt
      cnt = cnt + sectors(sec)%linecount
    end do
    sectors(numsectors)%lines = cnt
    do sec = 0, numsectors - 1
      sectors(sec)%linecount = 0
    end do
    do i = 0, numlines - 1
      f = lines(i)%frontsector; b = lines(i)%backsector
      linebuffer(sectors(f)%lines + sectors(f)%linecount) = i
      sectors(f)%linecount = sectors(f)%linecount + 1
      if (b /= -1 .and. b /= f) then
        linebuffer(sectors(b)%lines + sectors(b)%linecount) = i
        sectors(b)%linecount = sectors(b)%linecount + 1
      end if
    end do
    do sec = 0, numsectors - 1
      bbox(BOXTOP) = MININT; bbox(BOXRIGHT) = MININT
      bbox(BOXBOTTOM) = MAXINT; bbox(BOXLEFT) = MAXINT
      do j = 0, sectors(sec)%linecount - 1
        ld = linebuffer(sectors(sec)%lines + j)
        call add_to_box(bbox, vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y)
        call add_to_box(bbox, vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y)
      end do
      if (sectors(sec)%linecount == 0) then
        sectors(sec)%sox = 0; sectors(sec)%soy = 0
      else
        sectors(sec)%sox = (bbox(BOXRIGHT) + bbox(BOXLEFT)) / 2
        sectors(sec)%soy = (bbox(BOXTOP) + bbox(BOXBOTTOM)) / 2
      end if
      blk = shifta(bbox(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
      if (blk >= bmapheight) blk = bmapheight - 1
      sectors(sec)%blockbox(BOXTOP) = blk
      blk = shifta(bbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
      if (blk < 0) blk = 0
      sectors(sec)%blockbox(BOXBOTTOM) = blk
      blk = shifta(bbox(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
      if (blk >= bmapwidth) blk = bmapwidth - 1
      sectors(sec)%blockbox(BOXRIGHT) = blk
      blk = shifta(bbox(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
      if (blk < 0) blk = 0
      sectors(sec)%blockbox(BOXLEFT) = blk
    end do
    ! reject
    call lump_data(lumpnum + 9, d)
    rejectlen = size(d)
    if (allocated(rejectmatrix)) deallocate(rejectmatrix)
    allocate(rejectmatrix(max(rejectlen, 1)))
    if (rejectlen > 0) rejectmatrix(1:rejectlen) = d
    ! bodies, deathmatch starts
    bodyqueslot = 0
    bodyque = 0
    numdeathmatchstarts = 0
    ! things
    call lump_data(lumpnum + 1, d)
    n = size(d) / 10
    has_start = .false.
    do i = 0, n - 1
      k = 10 * i
      mt%x = rd16(d, k); mt%y = rd16(d, k + 2); mt%angle = rd16(d, k + 4)
      mt%type = rd16(d, k + 6); mt%options = rd16(d, k + 8)
      spawn = .true.
      if (gamemode /= ED_COMMERCIAL) then
        select case (mt%type)
        case (68, 64, 88, 89, 69, 67, 71, 65, 66, 84)
          spawn = .false.
        end select
      end if
      if (.not. spawn) exit
      if (mt%type >= 1 .and. mt%type <= 4) has_start(mt%type - 1) = .true.
      call spawn_map_thing(mt)
    end do
    if (deathmatch /= 0) then
      do i = 0, MAXPLAYERS - 1
        if (playeringame(i)) then
          players(i)%mo = 0
          call deathmatch_spawn_player(i, .true.)
        end if
      end do
    else
      do i = 0, MAXPLAYERS - 1
        if (playeringame(i) .and. .not. has_start(i)) &
          call fatal('P_SetupLevel: missing player ' // itoa(i + 1) // ' start')
      end do
    end if
    iquehead = 0; iquetail = 0
    call spawn_specials()
  end subroutine
