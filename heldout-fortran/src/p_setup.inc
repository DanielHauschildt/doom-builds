  ! ===== p_setup: level loading (chapter 03) =====
  subroutine P_SetupLevel()
    character(len=8) :: name
    integer :: base, i
    totalkills = 0; totalitems = 0; totalsecret = 0; wminfo%maxfrags = 0; wminfo%partime = 180
    do i = 0, 3
      players(i)%killcount = 0; players(i)%secretcount = 0; players(i)%itemcount = 0
    end do
    players(consoleplayer)%viewz = 1
    call S_Start()
    call free_all_nodes()
    call P_InitThinkers()
    if (gamemode == commercial) then
      write(name, '("MAP",i2.2)') gamemap
    else
      name = 'E'//achar(48+gameepisode)//'M'//achar(48+gamemap)
    end if
    base = W_GetNumForName(name)
    leveltime = 0
    call P_LoadBlockMap(base+10)
    call P_LoadSectors(base+8)
    call P_LoadSideDefs(base+3)
    call P_LoadLineDefs(base+2, base+4)
    call P_LoadSubsectors(base+6)
    call P_LoadNodes(base+7)
    call P_LoadSegs(base+5, base+4)
    rejectpos = lumppos(base+9); rejectsize = lumpsize(base+9)
    call P_GroupLines()
    bodyqueslot = 0
    numdmstarts = 0
    call P_LoadThings(base+1)
    if (deathmatch /= 0) then
      do i = 0, 3
        if (playeringame(i)) then
          players(i)%mo => null()
          call G_DeathMatchSpawnPlayer(i)
        end if
      end do
    end if
    iquehead = 0; iquetail = 0
    call P_SpawnSpecials()
  end subroutine

  subroutine P_LoadBlockMap(l)
    integer, intent(in) :: l
    integer :: n, i
    n = lumpsize(l)/2
    if (allocated(blockmaplump)) deallocate(blockmaplump)
    allocate(blockmaplump(0:n-1))
    do i = 0, n-1
      blockmaplump(i) = i16(lumppos(l) + 2*i)
    end do
    bmaporgx = blockmaplump(0)*65536; bmaporgy = blockmaplump(1)*65536
    bmapwidth = blockmaplump(2); bmapheight = blockmaplump(3)
    if (allocated(blocklinks)) deallocate(blocklinks)
    allocate(blocklinks(0:bmapwidth*bmapheight-1))
  end subroutine

  subroutine P_LoadSectors(l)
    integer, intent(in) :: l
    integer :: i, p
    numsectors = lumpsize(l)/26
    if (allocated(sectors)) deallocate(sectors)
    allocate(sectors(0:numsectors-1))
    do i = 0, numsectors-1
      p = lumppos(l) + 26*i
      sectors(i)%floorheight = i16(p)*65536
      sectors(i)%ceilingheight = i16(p+2)*65536
      sectors(i)%floorpic = R_FlatNumForName(str8(p+4))
      sectors(i)%ceilingpic = R_FlatNumForName(str8(p+12))
      sectors(i)%lightlevel = i16(p+20)
      sectors(i)%special = i16(p+22)
      sectors(i)%tag = i16(p+24)
    end do
  end subroutine

  subroutine P_LoadSideDefs(l)
    integer, intent(in) :: l
    integer :: i, p
    numsides = lumpsize(l)/30
    if (allocated(sides)) deallocate(sides)
    allocate(sides(0:numsides-1))
    do i = 0, numsides-1
      p = lumppos(l) + 30*i
      sides(i)%textureoffset = i16(p)*65536
      sides(i)%rowoffset = i16(p+2)*65536
      sides(i)%toptexture = R_TextureNumForName(str8(p+4))
      sides(i)%bottomtexture = R_TextureNumForName(str8(p+12))
      sides(i)%midtexture = R_TextureNumForName(str8(p+20))
      sides(i)%sector = i16(p+28)
    end do
  end subroutine

  subroutine P_LoadLineDefs(l, lv)
    integer, intent(in) :: l, lv
    integer :: i, p, v
    numlines = lumpsize(l)/14
    if (allocated(lines)) deallocate(lines)
    allocate(lines(-1:numlines-1))          ! -1 = the "junk" line of boss specials
    do i = 0, numlines-1
      p = lumppos(l) + 14*i
      associate (ld => lines(i))
        ld%v1 = u16(p); ld%v2 = u16(p+2)
        v = lumppos(lv) + 4*ld%v1
        ld%x1 = i16(v)*65536; ld%y1 = i16(v+2)*65536
        v = lumppos(lv) + 4*ld%v2
        ld%x2 = i16(v)*65536; ld%y2 = i16(v+2)*65536
        ld%flags = i16(p+4); ld%special = i16(p+6); ld%tag = i16(p+8)
        ld%sidenum(0) = i16(p+10); ld%sidenum(1) = i16(p+12)
        ld%dx = ld%x2 - ld%x1; ld%dy = ld%y2 - ld%y1
        if (ld%dx == 0) then
          ld%slopetype = ST_VERTICAL
        else if (ld%dy == 0) then
          ld%slopetype = ST_HORIZONTAL
        else if (FixedDiv(ld%dy, ld%dx) > 0) then
          ld%slopetype = ST_POSITIVE
        else
          ld%slopetype = ST_NEGATIVE
        end if
        ld%bbox(BOXLEFT) = min(ld%x1, ld%x2); ld%bbox(BOXRIGHT) = max(ld%x1, ld%x2)
        ld%bbox(BOXBOTTOM) = min(ld%y1, ld%y2); ld%bbox(BOXTOP) = max(ld%y1, ld%y2)
        if (ld%sidenum(0) /= -1) ld%front = sides(ld%sidenum(0))%sector
        if (ld%sidenum(1) /= -1) ld%back = sides(ld%sidenum(1))%sector
      end associate
    end do
  end subroutine

  subroutine P_LoadSubsectors(l)
    integer, intent(in) :: l
    integer :: i
    numsubsectors = lumpsize(l)/4
    if (allocated(subsectors)) deallocate(subsectors)
    allocate(subsectors(0:numsubsectors-1))
    do i = 0, numsubsectors-1
      subsectors(i)%numlines = u16(lumppos(l) + 4*i)
      subsectors(i)%firstline = u16(lumppos(l) + 4*i + 2)
    end do
  end subroutine

  subroutine P_LoadNodes(l)
    integer, intent(in) :: l
    integer :: i, p, j, k
    numnodes = lumpsize(l)/28
    if (allocated(nodes)) deallocate(nodes)
    allocate(nodes(0:max(0, numnodes-1)))
    do i = 0, numnodes-1
      p = lumppos(l) + 28*i
      nodes(i)%x = i16(p)*65536; nodes(i)%y = i16(p+2)*65536
      nodes(i)%dx = i16(p+4)*65536; nodes(i)%dy = i16(p+6)*65536
      do j = 0, 1
        do k = 0, 3
          nodes(i)%bbox(k, j) = i16(p + 8 + 8*j + 2*k)*65536
        end do
        nodes(i)%children(j) = u16(p + 24 + 2*j)
      end do
    end do
  end subroutine

  subroutine P_LoadSegs(l, lv)
    integer, intent(in) :: l, lv
    integer :: i, p, v, side, o
    numsegs = lumpsize(l)/12
    if (allocated(segs)) deallocate(segs)
    allocate(segs(0:numsegs-1))
    do i = 0, numsegs-1
      p = lumppos(l) + 12*i
      associate (sg => segs(i))
        sg%v1 = u16(p); sg%v2 = u16(p+2)
        v = lumppos(lv) + 4*sg%v1
        sg%x1 = i16(v)*65536; sg%y1 = i16(v+2)*65536
        v = lumppos(lv) + 4*sg%v2
        sg%x2 = i16(v)*65536; sg%y2 = i16(v+2)*65536
        sg%angle = i16(p+4)*65536
        sg%linedef = u16(p+6)
        side = i16(p+8)
        sg%offset = i16(p+10)*65536
        sg%sidedef = lines(sg%linedef)%sidenum(side)
        sg%front = sides(sg%sidedef)%sector
        if (iand(lines(sg%linedef)%flags, ML_TWOSIDED) /= 0) then
          o = lines(sg%linedef)%sidenum(ieor(side, 1))
          if (o >= 0) sg%back = sides(o)%sector
        end if
      end associate
    end do
  end subroutine

  subroutine P_GroupLines()
    integer :: i, s, n, b, box(0:3)
    integer, allocatable :: fill(:), boxes(:,:)
    do i = 0, numsubsectors-1
      subsectors(i)%sector = segs(subsectors(i)%firstline)%front
    end do
    totallines = 0
    do i = 0, numlines-1
      totallines = totallines + 1
      sectors(lines(i)%front)%linecount = sectors(lines(i)%front)%linecount + 1
      if (lines(i)%back /= -1 .and. lines(i)%back /= lines(i)%front) then
        sectors(lines(i)%back)%linecount = sectors(lines(i)%back)%linecount + 1
        totallines = totallines + 1
      end if
    end do
    if (allocated(linebuffer)) deallocate(linebuffer)
    allocate(linebuffer(0:totallines-1), fill(0:numsectors-1), boxes(0:3, 0:numsectors-1))
    n = 0
    do s = 0, numsectors-1
      sectors(s)%firstline = n
      fill(s) = n
      n = n + sectors(s)%linecount
      call M_ClearBox(box)
      boxes(:, s) = box
    end do
    ! visiting the lines once in index order fills every sector's list in index order
    do i = 0, numlines-1
      call add(lines(i)%front)
      if (lines(i)%back /= -1 .and. lines(i)%back /= lines(i)%front) call add(lines(i)%back)
    end do
    do s = 0, numsectors-1
      box = boxes(:, s)
      sectors(s)%soundx = (box(BOXRIGHT) + box(BOXLEFT))/2
      sectors(s)%soundy = (box(BOXTOP) + box(BOXBOTTOM))/2
      b = shifta(box(BOXTOP) - bmaporgy + MAXRADIUS, 23);    sectors(s)%blockbox(BOXTOP) = min(b, bmapheight-1)
      b = shifta(box(BOXBOTTOM) - bmaporgy - MAXRADIUS, 23); sectors(s)%blockbox(BOXBOTTOM) = max(b, 0)
      b = shifta(box(BOXRIGHT) - bmaporgx + MAXRADIUS, 23);  sectors(s)%blockbox(BOXRIGHT) = min(b, bmapwidth-1)
      b = shifta(box(BOXLEFT) - bmaporgx - MAXRADIUS, 23);   sectors(s)%blockbox(BOXLEFT) = max(b, 0)
    end do
  contains
    subroutine add(q)
      integer, intent(in) :: q
      linebuffer(fill(q)) = i
      fill(q) = fill(q) + 1
      call M_AddToBox(boxes(:, q), lines(i)%x1, lines(i)%y1)
      call M_AddToBox(boxes(:, q), lines(i)%x2, lines(i)%y2)
    end subroutine
  end subroutine

  subroutine P_LoadThings(l)
    integer, intent(in) :: l
    integer :: i, p
    type(mapthing_t) :: mt
    do i = 0, lumpsize(l)/10 - 1
      p = lumppos(l) + 10*i
      mt = mapthing_t(i16(p), i16(p+2), i16(p+4), i16(p+6), i16(p+8))
      if (gamemode /= commercial) then
        if (any(mt%type == [68,64,88,89,69,67,71,65,66,84])) exit
      end if
      call P_SpawnMapThing(mt)
    end do
  end subroutine

  subroutine P_SpawnMapThing(mt)
    type(mapthing_t), intent(in) :: mt
    type(mobj_t), pointer :: mo
    integer :: bit, i, z
    if (mt%type == 11) then
      if (numdmstarts < 10) then
        deathmatchstarts(numdmstarts) = mt
        numdmstarts = numdmstarts + 1
      end if
      return
    end if
    if (mt%type <= 4) then
      if (mt%type <= 0) return
      playerstarts(mt%type-1) = mt
      if (deathmatch == 0) call P_SpawnPlayer(mt)
      return
    end if
    if (.not. netgame .and. iand(mt%options, 16) /= 0) return
    if (gameskill == sk_baby) then
      bit = 1
    else if (gameskill == sk_nightmare) then
      bit = 4
    else
      bit = shiftl(1, gameskill-1)
    end if
    if (iand(mt%options, bit) == 0) return
    do i = 0, NUMMOBJTYPES-1
      if (mi_doomednum(i) == mt%type) exit
    end do
    if (i == NUMMOBJTYPES) call I_Error('P_SpawnMapThing: Unknown type '//itoa(mt%type)//' at ('//itoa(mt%x)//', '//itoa(mt%y)//')')
    if (deathmatch /= 0 .and. iand(mi_flags(i), MF_NOTDMATCH) /= 0) return
    if (nomonsters .and. (i == MT_SKULL .or. iand(mi_flags(i), MF_COUNTKILL) /= 0)) return
    z = merge(ONCEILINGZ, ONFLOORZ, iand(mi_flags(i), MF_SPAWNCEILING) /= 0)
    mo => P_SpawnMobj(mt%x*65536, mt%y*65536, z, i)
    mo%spawnpoint = mt
    if (mo%tics > 0) mo%tics = 1 + mod(P_Random(), mo%tics)
    if (iand(mo%flags, MF_COUNTKILL) /= 0) totalkills = totalkills + 1
    if (iand(mo%flags, MF_COUNTITEM) /= 0) totalitems = totalitems + 1
    mo%angle = ANG45*(mt%angle/45)
    if (iand(mt%options, 8) /= 0) mo%flags = ior(mo%flags, MF_AMBUSH)
  end subroutine

  subroutine P_SpawnPlayer(mt)
    type(mapthing_t), intent(in) :: mt
    type(player_t), pointer :: p
    type(mobj_t), pointer :: mo
    integer :: pn
    pn = mt%type - 1
    if (.not. playeringame(pn)) return
    p => players(pn)
    if (p%playerstate == PST_REBORN) call G_PlayerReborn(pn)
    mo => P_SpawnMobj(mt%x*65536, mt%y*65536, ONFLOORZ, MT_PLAYER)
    if (mt%type > 1) mo%flags = ior(mo%flags, shiftl(mt%type - 1, 26))
    mo%angle = ANG45*(mt%angle/45)
    mo%player = pn
    mo%health = p%health
    p%mo => mo
    p%playerstate = PST_LIVE
    p%refire = 0; p%hasmsg = .false.; p%damagecount = 0; p%bonuscount = 0
    p%extralight = 0; p%fixedcolormap = 0
    p%viewheight = VIEWHEIGHT
    call P_SetupPsprites(pn)
    if (deathmatch /= 0) p%cards = .true.
    if (pn == consoleplayer) then
      call ST_Start()
      call HU_Start()
    end if
  end subroutine
