! Loading the geometry of a map (chapter 03 §2). Objects are placed later by the play module.
module mapload
  use doomdata
  use wad
  use rdata
  implicit none
contains

  subroutine P_LoadMapGeometry(lumpnum)
    integer, intent(in) :: lumpnum
    call load_vertexes(lumpnum + 4)
    call load_sectors(lumpnum + 8)
    call load_sides(lumpnum + 3)
    call load_lines(lumpnum + 2)
    call load_subsectors(lumpnum + 6)
    call load_nodes(lumpnum + 7)
    call load_segs(lumpnum + 5)
    call load_blockmap(lumpnum + 10)
    call load_things(lumpnum + 1)
    call group_lines()
    call load_reject(lumpnum + 9)
  end subroutine

  subroutine load_vertexes(l)
    integer, intent(in) :: l
    integer :: i, p
    numvertexes = W_LumpLength(l) / 4
    if (allocated(vertexes)) deallocate(vertexes)
    allocate(vertexes(0:max(numvertexes,1)-1))
    p = lumppos(l)
    do i = 0, numvertexes - 1
      vertexes(i)%x = rd16(p + 4*i) * FRACUNIT
      vertexes(i)%y = rd16(p + 4*i + 2) * FRACUNIT
    end do
  end subroutine

  subroutine load_sectors(l)
    integer, intent(in) :: l
    integer :: i, p
    numsectors = W_LumpLength(l) / 26
    if (allocated(sectors)) deallocate(sectors)
    allocate(sectors(0:numsectors))
    p = lumppos(l)
    do i = 0, numsectors - 1
      sectors(i)%floorheight = rd16(p) * FRACUNIT
      sectors(i)%ceilingheight = rd16(p + 2) * FRACUNIT
      sectors(i)%floorpic = R_FlatNumForName(rdname(p + 4))
      sectors(i)%ceilingpic = R_FlatNumForName(rdname(p + 12))
      sectors(i)%lightlevel = rd16(p + 20)
      sectors(i)%special = rd16(p + 22)
      sectors(i)%tag = rd16(p + 24)
      p = p + 26
    end do
    ! the made-up sector of chapter 03 §2.5
    sectors(numsectors)%floorheight = 1675863
    sectors(numsectors)%ceilingheight = 7341812
    sectors(numsectors)%floorpic = 0
    sectors(numsectors)%ceilingpic = 0
  end subroutine

  subroutine load_sides(l)
    integer, intent(in) :: l
    integer :: i, p
    numsides = W_LumpLength(l) / 30
    if (allocated(sides)) deallocate(sides)
    allocate(sides(0:max(numsides,1)-1))
    p = lumppos(l)
    do i = 0, numsides - 1
      sides(i)%textureoffset = rd16(p) * FRACUNIT
      sides(i)%rowoffset = rd16(p + 2) * FRACUNIT
      sides(i)%toptexture = R_TextureNumForName(rdname(p + 4))
      sides(i)%bottomtexture = R_TextureNumForName(rdname(p + 12))
      sides(i)%midtexture = R_TextureNumForName(rdname(p + 20))
      sides(i)%sector = rd16(p + 28)
      p = p + 30
    end do
  end subroutine

  subroutine load_lines(l)
    integer, intent(in) :: l
    integer :: i, p
    type(vertex_t) :: v1, v2
    numlines = W_LumpLength(l) / 14
    if (allocated(lines)) deallocate(lines)
    allocate(lines(0:max(numlines,1)-1))
    p = lumppos(l)
    do i = 0, numlines - 1
      lines(i)%v1 = rd16(p)
      lines(i)%v2 = rd16(p + 2)
      lines(i)%flags = rd16(p + 4)
      lines(i)%special = rd16(p + 6)
      lines(i)%tag = rd16(p + 8)
      lines(i)%sidenum(0) = rd16(p + 10)
      lines(i)%sidenum(1) = rd16(p + 12)
      v1 = vertexes(lines(i)%v1); v2 = vertexes(lines(i)%v2)
      lines(i)%dx = v2%x - v1%x
      lines(i)%dy = v2%y - v1%y
      if (lines(i)%dx == 0) then
        lines(i)%slopetype = ST_VERTICAL
      else if (lines(i)%dy == 0) then
        lines(i)%slopetype = ST_HORIZONTAL
      else if (fixdiv(lines(i)%dy, lines(i)%dx) > 0) then
        lines(i)%slopetype = ST_POSITIVE
      else
        lines(i)%slopetype = ST_NEGATIVE
      end if
      if (v1%x < v2%x) then
        lines(i)%bbox(BOXLEFT) = v1%x; lines(i)%bbox(BOXRIGHT) = v2%x
      else
        lines(i)%bbox(BOXLEFT) = v2%x; lines(i)%bbox(BOXRIGHT) = v1%x
      end if
      if (v1%y < v2%y) then
        lines(i)%bbox(BOXBOTTOM) = v1%y; lines(i)%bbox(BOXTOP) = v2%y
      else
        lines(i)%bbox(BOXBOTTOM) = v2%y; lines(i)%bbox(BOXTOP) = v1%y
      end if
      if (lines(i)%sidenum(0) /= -1) then
        lines(i)%frontsector = sides(lines(i)%sidenum(0))%sector
      else
        call I_Error('P_LoadLineDefs: line without front side')
      end if
      if (lines(i)%sidenum(1) /= -1) then
        lines(i)%backsector = sides(lines(i)%sidenum(1))%sector
      else
        lines(i)%backsector = -1
      end if
      p = p + 14
    end do
  end subroutine

  subroutine load_segs(l)
    integer, intent(in) :: l
    integer :: i, p, ln, side, other
    numsegs = W_LumpLength(l) / 12
    if (allocated(segs)) deallocate(segs)
    allocate(segs(0:max(numsegs,1)-1))
    p = lumppos(l)
    do i = 0, numsegs - 1
      segs(i)%v1 = rd16(p)
      segs(i)%v2 = rd16(p + 2)
      segs(i)%angle = ishft(rd16(p + 4), 16)
      ln = rd16(p + 6)
      side = rd16(p + 8)
      segs(i)%offset = rd16(p + 10) * FRACUNIT
      segs(i)%linedef = ln
      segs(i)%side = side
      segs(i)%sidedef = lines(ln)%sidenum(side)
      if (segs(i)%sidedef == -1) call I_Error('P_LoadSegs: seg without side')
      segs(i)%frontsector = sides(segs(i)%sidedef)%sector
      if (iand(lines(ln)%flags, ML_TWOSIDED) /= 0) then
        other = lines(ln)%sidenum(ieor(side, 1))
        if (other /= -1) then
          segs(i)%backsector = sides(other)%sector
        else
          segs(i)%backsector = numsectors
        end if
      else
        segs(i)%backsector = -1
      end if
      p = p + 12
    end do
    ! subsector sectors (chapter 03 §2.6)
    do i = 0, numsubsectors - 1
      subsectors(i)%sector = segs(subsectors(i)%firstline)%frontsector
    end do
  end subroutine

  subroutine load_subsectors(l)
    integer, intent(in) :: l
    integer :: i, p
    numsubsectors = W_LumpLength(l) / 4
    if (allocated(subsectors)) deallocate(subsectors)
    allocate(subsectors(0:max(numsubsectors,1)-1))
    p = lumppos(l)
    do i = 0, numsubsectors - 1
      subsectors(i)%numlines = rdu16(p)
      subsectors(i)%firstline = rdu16(p + 2)
      p = p + 4
    end do
  end subroutine

  subroutine load_nodes(l)
    integer, intent(in) :: l
    integer :: i, p, j, k
    numnodes = W_LumpLength(l) / 28
    if (allocated(nodes)) deallocate(nodes)
    allocate(nodes(0:max(numnodes,1)-1))
    p = lumppos(l)
    do i = 0, numnodes - 1
      nodes(i)%x = rd16(p) * FRACUNIT
      nodes(i)%y = rd16(p + 2) * FRACUNIT
      nodes(i)%dx = rd16(p + 4) * FRACUNIT
      nodes(i)%dy = rd16(p + 6) * FRACUNIT
      do j = 0, 1
        do k = 0, 3
          nodes(i)%bbox(k, j) = rd16(p + 8 + j*8 + k*2) * FRACUNIT
        end do
        nodes(i)%children(j) = rdu16(p + 24 + j*2)
      end do
      p = p + 28
    end do
  end subroutine

  subroutine load_blockmap(l)
    integer, intent(in) :: l
    integer :: i, n, p
    n = W_LumpLength(l) / 2
    if (allocated(blockmaplump)) deallocate(blockmaplump)
    allocate(blockmaplump(0:max(n,4)-1))
    p = lumppos(l)
    do i = 0, n - 1
      blockmaplump(i) = rd16(p + 2*i)
    end do
    bmaporgx = blockmaplump(0) * FRACUNIT
    bmaporgy = blockmaplump(1) * FRACUNIT
    bmapwidth = blockmaplump(2)
    bmapheight = blockmaplump(3)
    bmap_cells_alloc = max(bmapwidth * bmapheight, 1)
    if (allocated(blocklinks)) deallocate(blocklinks)
    allocate(blocklinks(0:bmap_cells_alloc-1))
    blocklinks = 0
  end subroutine

  subroutine load_things(l)
    integer, intent(in) :: l
    integer :: i, p
    nummapthings = W_LumpLength(l) / 10
    if (allocated(mapthings)) deallocate(mapthings)
    allocate(mapthings(5, max(nummapthings,1)))
    p = lumppos(l)
    do i = 1, nummapthings
      mapthings(1, i) = rd16(p)
      mapthings(2, i) = rd16(p + 2)
      mapthings(3, i) = rd16(p + 4)
      mapthings(4, i) = rd16(p + 6)
      mapthings(5, i) = rd16(p + 8)
      p = p + 10
    end do
  end subroutine

  subroutine group_lines()
    integer :: s, i, total, k, j, v, x, y, block
    integer :: bb(0:3)
    ! count
    total = 0
    do i = 0, numlines - 1
      total = total + 1
      if (lines(i)%backsector /= -1 .and. lines(i)%backsector /= lines(i)%frontsector) total = total + 1
    end do
    linebuffersize = total
    if (allocated(linebuffer)) deallocate(linebuffer)
    allocate(linebuffer(0:max(total,1)-1 + 64))
    linebuffer = 0
    k = 0
    do s = 0, numsectors - 1
      sectors(s)%firstline = k
      do i = 0, numlines - 1
        if (lines(i)%frontsector == s .or. lines(i)%backsector == s) then
          linebuffer(k) = i
          k = k + 1
        end if
      end do
      sectors(s)%linecount = k - sectors(s)%firstline
      ! bounding box
      bb(BOXTOP) = MININT; bb(BOXRIGHT) = MININT
      bb(BOXBOTTOM) = MAXINT; bb(BOXLEFT) = MAXINT
      do j = sectors(s)%firstline, k - 1
        do v = 0, 1
          if (v == 0) then
            x = vertexes(lines(linebuffer(j))%v1)%x; y = vertexes(lines(linebuffer(j))%v1)%y
          else
            x = vertexes(lines(linebuffer(j))%v2)%x; y = vertexes(lines(linebuffer(j))%v2)%y
          end if
          if (x < bb(BOXLEFT)) then
            bb(BOXLEFT) = x
          else if (x > bb(BOXRIGHT)) then
            bb(BOXRIGHT) = x
          end if
          if (y < bb(BOXBOTTOM)) then
            bb(BOXBOTTOM) = y
          else if (y > bb(BOXTOP)) then
            bb(BOXTOP) = y
          end if
        end do
      end do
      sectors(s)%bbox = bb
      if (sectors(s)%linecount == 0) then
        sectors(s)%soundorg_x = 0; sectors(s)%soundorg_y = 0
      else
        sectors(s)%soundorg_x = (bb(BOXRIGHT) + bb(BOXLEFT)) / 2
        sectors(s)%soundorg_y = (bb(BOXTOP) + bb(BOXBOTTOM)) / 2
      end if
      block = shifta(bb(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
      if (block >= bmapheight) block = bmapheight - 1
      sectors(s)%blockbox(BOXTOP) = block
      block = shifta(bb(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
      if (block < 0) block = 0
      sectors(s)%blockbox(BOXBOTTOM) = block
      block = shifta(bb(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
      if (block >= bmapwidth) block = bmapwidth - 1
      sectors(s)%blockbox(BOXRIGHT) = block
      block = shifta(bb(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
      if (block < 0) block = 0
      sectors(s)%blockbox(BOXLEFT) = block
    end do
  end subroutine

  subroutine load_reject(l)
    integer, intent(in) :: l
    integer :: need, have, i, v
    integer(int8) :: pad(16)
    need = (numsectors * numsectors + 7) / 8
    have = W_LumpLength(l)
    rejectsize = max(need, have)
    if (allocated(rejectmatrix)) deallocate(rejectmatrix)
    allocate(rejectmatrix(0:rejectsize + 16))
    rejectmatrix = 0
    do i = 0, have - 1
      rejectmatrix(i) = wadbytes(lumppos(l) + i)
    end do
    if (have < need) then
      v = 4 * linebuffersize + 24
      pad = 0
      pad(1) = int(iand(v, 255) - merge(256, 0, iand(v,255) > 127), int8)
      pad(2) = int(iand(ishft(v,-8), 255) - merge(256, 0, iand(ishft(v,-8),255) > 127), int8)
      pad(3) = int(iand(ishft(v,-16), 255) - merge(256, 0, iand(ishft(v,-16),255) > 127), int8)
      pad(4) = int(iand(ishft(v,-24), 255) - merge(256, 0, iand(ishft(v,-24),255) > 127), int8)
      pad(9) = 50
      pad(13) = int(z'11', int8); pad(14) = int(z'4A', int8); pad(15) = int(z'1D', int8)
      do i = 0, 15
        if (have + i < rejectsize + 16) rejectmatrix(have + i) = pad(i + 1)
      end do
    end if
  end subroutine
end module mapload
