! Loading a map and starting a level (chapter 03 §2, §3; VARIANT §2.1).
  subroutine setuplevel()
    integer :: p, i, e(5), k, n
    character(len=8) :: name
    integer(int8), pointer, contiguous :: b(:)
    totkills = 0; totitems = 0; totsecrets = 0; totfrags = 0
    do p = 0, 3; pl(p)%kills = 0; pl(p)%items = 0; pl(p)%secrets = 0; end do
    pl(lplayer)%viewz = 1
    call stopall()
    ! nothing of the old level is left
    call clearlevel()
    if (edition == ED_DOOM2) then
      write (name, '("MAP",i2.2)') gmap
    else
      write (name, '("E",i0,"M",i0)') gepisode, gmap
    end if
    maplump = getlump(name); leveltime = 0
    call loadmap(maplump)
    bodyslot = 0; bodyque = 0; ndm = 0; pstart = 0; pstart_ok = .false.
    do p = 0, 3
      pl(p)%mo = 0; pl(p)%attacker = 0; pl(p)%dive = .false.; pl(p)%protect = 0; pl(p)%giveup = 0; pl(p)%usehold = 0; pl(p)%square = 0
    end do
    coverfx = -1000
    b => ldata(maplump + 1); n = size(b)/10
    do i = 0, n-1
      do k = 1, 5; e(k) = i16(b, i*10 + 2*k - 1); end do
      if (edition /= ED_DOOM2) then                        ! only Doom II knows these; the rest of the list is left out too
        select case (e(4))
        case (68, 64, 88, 89, 69, 67, 71, 65, 66, 84); exit
        end select
      end if
      call spawnmapthing(e)
    end do
    if (deathmatch /= 0) then
      do p = 0, 3
        if (ingame(p)) then; pl(p)%mo = 0; call deathmatchspawn(p); end if
      end do
    end if
    iq_head = 0; iq_tail = 0
    call spawnspecials()
    clearcount = -1; hadmonsters = monsters_left() > 0
  end subroutine setuplevel
  subroutine clearlevel()
    integer :: i
    if (.not. allocated(freemo)) allocate (freemo(MAXMO))
    do i = 1, nmo; mo(i)%alive = .false.; mo(i)%flags = 0; end do
    nmo = 0; nfreemo = 0; nmv = 0; nfreemv = 0; thnext(0) = 0; thprev(0) = 0
    pl(:)%mo = 0; linetarget = 0; tmthing = 0
  end subroutine clearlevel
  subroutine loadmap(m)
    integer, intent(in) :: m
    integer(int8), pointer, contiguous :: b(:)
    integer :: i, p, k, s, v, n, w, e, so, no, x, y, o, j
    integer, allocatable :: cnt(:)
    if (allocated(ln)) deallocate (ln, sd, sc, sg, ss, nd, vx, vy, linebuf, bmap, blinks, reject, spechit, dechead, lineseen, splatmark)
    ! points
    b => ldata(m + 4); nvx = size(b)/4; allocate (vx(0:nvx), vy(0:nvx)); vx = 0; vy = 0
    do i = 0, nvx-1; vx(i) = shiftl(i16(b, 4*i+1), 16); vy(i) = shiftl(i16(b, 4*i+3), 16); end do
    ! sectors
    b => ldata(m + 8); nsc = size(b)/26; allocate (sc(0:nsc))
    do i = 0, nsc-1
      p = 26*i + 1
      sc(i)%fh = shiftl(i16(b, p), 16); sc(i)%ch = shiftl(i16(b, p+2), 16)
      sc(i)%fpic = flatnum(str8(b, p+4)); sc(i)%cpic = flatnum(str8(b, p+12))
      sc(i)%light = i16(b, p+20); sc(i)%special = i16(b, p+22); sc(i)%tag = i16(b, p+24)
    end do
    sc(nsc)%fh = 1675863; sc(nsc)%ch = 7341812             ! the made-up one
    ! sides
    b => ldata(m + 3); nsd = size(b)/30; allocate (sd(0:max(nsd, 1)-1))
    do i = 0, nsd-1
      p = 30*i + 1
      sd(i)%xoff = shiftl(i16(b, p), 16); sd(i)%yoff = shiftl(i16(b, p+2), 16)
      sd(i)%top = texnum(str8(b, p+4)); sd(i)%bot = texnum(str8(b, p+12)); sd(i)%mid = texnum(str8(b, p+20))
      sd(i)%sec = i16(b, p+28)
      if (sd(i)%sec < 0 .or. sd(i)%sec >= nsc) call fatal('side '//itoa(i)//' has no sector')
    end do
    ! lines
    b => ldata(m + 2); nln = size(b)/14; allocate (ln(0:max(nln, 1)-1))
    do i = 0, nln-1
      p = 14*i + 1
      associate (l => ln(i))
        l%v1 = iand(i16(b, p), 65535); l%v2 = iand(i16(b, p+2), 65535)
        l%flags = i16(b, p+4); l%special = i16(b, p+6); l%tag = i16(b, p+8)
        l%side(0) = i16(b, p+10); l%side(1) = i16(b, p+12)
        if (l%v1 >= nvx .or. l%v2 >= nvx) call fatal('line '//itoa(i)//' has no points')
        l%x1 = vx(l%v1); l%y1 = vy(l%v1); l%x2 = vx(l%v2); l%y2 = vy(l%v2)
        l%dx = l%x2 - l%x1; l%dy = l%y2 - l%y1
        l%left = min(l%x1, l%x2); l%right = max(l%x1, l%x2); l%bottom = min(l%y1, l%y2); l%top = max(l%y1, l%y2)
        if (l%dx == 0) then; l%slope = 1; else if (l%dy == 0) then; l%slope = 0
        else if (fdiv(l%dy, l%dx) > 0) then; l%slope = 2; else; l%slope = 3; end if
        if (l%side(0) < 0 .or. l%side(0) >= nsd .or. l%side(1) >= nsd) call fatal('line '//itoa(i)//' has no front sector')
        l%fsec = sd(l%side(0))%sec
        if (l%side(1) /= -1) l%bsec = sd(l%side(1))%sec
      end associate
    end do
    ! wall pieces
    b => ldata(m + 5); nsg = size(b)/12; allocate (sg(0:max(nsg, 1)-1))
    do i = 0, nsg-1
      p = 12*i + 1
      associate (g => sg(i))
        v = iand(i16(b, p), 65535); w = iand(i16(b, p+2), 65535)
        if (v >= nvx .or. w >= nvx) call fatal('wall piece '//itoa(i)//' has no points')
        g%x1 = vx(v); g%y1 = vy(v); g%x2 = vx(w); g%y2 = vy(w)
        g%angle = shiftl(i16(b, p+4), 16); g%line = iand(i16(b, p+6), 65535); g%side = iand(i16(b, p+8), 1); g%off = shiftl(i16(b, p+10), 16)
        if (g%line >= nln) call fatal('wall piece '//itoa(i)//' has no line')
        g%sd = ln(g%line)%side(g%side)
        if (g%sd < 0) call fatal('wall piece '//itoa(i)//' has no side')
        g%fsec = sd(g%sd)%sec; g%bsec = -1
        if (iand(ln(g%line)%flags, 4) /= 0) then
          o = ln(g%line)%side(ieor(g%side, 1)); g%bsec = nsc
          if (o >= 0) g%bsec = sd(o)%sec
        end if
      end associate
    end do
    ! subsectors and splits
    b => ldata(m + 6); nss = size(b)/4; allocate (ss(0:max(nss, 1)-1))
    do i = 0, nss-1
      ss(i)%n = iand(i16(b, 4*i+1), 65535); ss(i)%first = iand(i16(b, 4*i+3), 65535)
      if (ss(i)%first < nsg) ss(i)%sec = sg(ss(i)%first)%fsec
    end do
    b => ldata(m + 7); nnd = size(b)/28; allocate (nd(0:max(nnd, 1)-1))
    do i = 0, nnd-1
      p = 28*i + 1
      nd(i)%x = shiftl(i16(b, p), 16); nd(i)%y = shiftl(i16(b, p+2), 16); nd(i)%dx = shiftl(i16(b, p+4), 16); nd(i)%dy = shiftl(i16(b, p+6), 16)
      do k = 0, 1
        do j = 0, 3; nd(i)%bb(j, k) = shiftl(i16(b, p + 8 + 8*k + 2*j), 16); end do
        nd(i)%ch(k) = iand(i16(b, p + 24 + 2*k), 65535)
      end do
    end do
    ! blockmap
    b => ldata(m + 10); n = size(b)/2; allocate (bmap(0:max(n, 5)-1)); bmap = 0
    do i = 0, n-1; bmap(i) = i16(b, 2*i+1); end do
    bmox = shiftl(bmap(0), 16); bmoy = shiftl(bmap(1), 16); bmw = bmap(2); bmh = bmap(3)
    allocate (blinks(0:max(bmw*bmh, 1)-1)); blinks = 0
    ! the lists of lines of the sectors
    allocate (cnt(0:nsc)); cnt = 0
    do i = 0, nln-1
      cnt(ln(i)%fsec) = cnt(ln(i)%fsec) + 1
      if (ln(i)%bsec >= 0 .and. ln(i)%bsec /= ln(i)%fsec) cnt(ln(i)%bsec) = cnt(ln(i)%bsec) + 1
    end do
    nlb = sum(cnt); allocate (linebuf(0:nlb)); linebuf = 0
    k = 0
    do i = 0, nsc-1; sc(i)%first = k; k = k + cnt(i); sc(i)%nlines = 0; end do
    sc(nsc)%first = k
    do i = 0, nln-1
      call addto(ln(i)%fsec)
      if (ln(i)%bsec >= 0 .and. ln(i)%bsec /= ln(i)%fsec) call addto(ln(i)%bsec)
    end do
    do s = 0, nsc-1
      w = MAXINT; so = MAXINT; e = MININT; no = MININT
      do i = 0, sc(s)%nlines-1
        associate (l => ln(linebuf(sc(s)%first + i)))
          do k = 1, 2
            x = merge(l%x1, l%x2, k == 1); y = merge(l%y1, l%y2, k == 1)
            if (x < w) then; w = x; else if (x > e) then; e = x; end if
            if (y < so) then; so = y; else if (y > no) then; no = y; end if
          end do
        end associate
      end do
      sc(s)%sox = (w + e)/2; sc(s)%soy = (so + no)/2
      sc(s)%by2 = min(shifta(no - bmoy + 32*FU, 23), bmh - 1); sc(s)%by1 = max(shifta(so - bmoy - 32*FU, 23), 0)
      sc(s)%bx2 = min(shifta(e - bmox + 32*FU, 23), bmw - 1); sc(s)%bx1 = max(shifta(w - bmox - 32*FU, 23), 0)
      if (sc(s)%nlines == 0) then; sc(s)%sox = 0; sc(s)%soy = 0; end if
    end do
    ! sight table
    b => ldata(m + 9); n = (nsc*nsc + 7)/8; allocate (reject(0:max(n, 1)-1)); reject = 0
    k = min(n, size(b)); if (k > 0) reject(0:k-1) = b(1:k)
    if (k < n) then
      do i = 0, min(15, n-1-k)
        select case (i)
        case (0:3); v = iand(shiftr(4*nlb + 24, 8*i), 255)
        case (8); v = 50
        case (12); v = int(z'11')
        case (13); v = int(z'4A')
        case (14); v = int(z'1D')
        case default; v = 0
        end select
        reject(k + i) = int(merge(v - 256, v, v > 127), int8)
      end do
    end if
    allocate (spechit(64 + 4*nln), dechead(0:max(nsd, 1)-1), lineseen(0:max(nln, 1)-1), splatmark(0:max(nln, 1)-1))
    dechead = 0; lineseen = 0; splatmark = 0; splatcount = 0; dec(:)%side = -1; dec(:)%next = 0; decpos = 0; numspec = 0
    validcount = 1
    call paintgrid()
    mapserial = mapserial + 1
  contains
    subroutine addto(q)
      integer, intent(in) :: q
      linebuf(sc(q)%first + sc(q)%nlines) = i; sc(q)%nlines = sc(q)%nlines + 1
    end subroutine addto
  end subroutine loadmap
  ! The squares, which of them are inside, and the cells of 128 units with the lines that touch them.
  subroutine paintgrid()
    integer :: i, j, l, x1, x2, y1, y2, c, n, a, b, k, pass
    integer(int64) :: py, num, den, lx1, ly1, lx2, ly2, t, q
    integer, allocatable :: best(:), cand(:), ord(:)
    integer(int64), allocatable :: cn(:), cd(:)
    if (allocated(paint)) deallocate (paint, inside, lcstart, lclist)
    x1 = minval(ln(0:nln-1)%left); x2 = maxval(ln(0:nln-1)%right); y1 = minval(ln(0:nln-1)%bottom); y2 = maxval(ln(0:nln-1)%top)
    pgx = shifta(x1, 20); pgy = shifta(y1, 20); pgw = shifta(x2, 20) - pgx + 1; pgh = shifta(y2, 20) - pgy + 1
    allocate (paint(0:pgw-1, 0:pgh-1), inside(0:pgw-1, 0:pgh-1)); paint = 0; inside = .false.
    nyours = 0; ntheirs = 0; paintserial = paintserial + 1
    ! In half units: middle of square (i,j) is (32i+16, 32j+16), moved half a unit north: 32j+17, an odd number, so it never meets an end point.
    allocate (cand(nln), cn(nln), cd(nln), ord(nln), best(0:pgw-1))
    do j = 0, pgh-1
      py = 32_int64*(pgy + j) + 17
      n = 0
      do l = 0, nln-1
        ly1 = 2_int64*shifta(ln(l)%y1, 16); ly2 = 2_int64*shifta(ln(l)%y2, 16)
        if ((ly1 < py) .eqv. (ly2 < py)) cycle
        lx1 = 2_int64*shifta(ln(l)%x1, 16); lx2 = 2_int64*shifta(ln(l)%x2, 16)
        den = ly2 - ly1; num = lx1*den + (py - ly1)*(lx2 - lx1)
        if (den < 0) then; den = -den; num = -num; end if
        n = n + 1; cand(n) = l; cn(n) = num; cd(n) = den      ! x = cn/cd in half units
      end do
      ! the nearest line at or east of each point: smallest x >= px, then lowest number
      best = 0
      do k = 1, n
        ! the last square whose point is at or west of the line
        t = floordiv(cn(k), cd(k)) - 16                    ! whole half units; px = 32*(pgx+i)+16 <= x
        a = int(min(int(pgw-1, int64), floordiv(t, 32_int64) - pgx))
        if (a < 0) cycle
        if (best(a) == 0) then
          best(a) = k
        else
          b = best(a); q = cn(k)*cd(b) - cn(b)*cd(k)
          if (q < 0) best(a) = k                           ! equal: the earlier one has the lower number
        end if
      end do
      c = 0
      do i = pgw-1, 0, -1
        if (best(i) /= 0) then
          if (c == 0) then; c = best(i); else
            q = cn(best(i))*cd(c) - cn(c)*cd(best(i))
            if (q < 0 .or. (q == 0 .and. cand(best(i)) < cand(c))) c = best(i)
          end if
        end if
        if (c /= 0) then                                   ! does it have a side that faces west?
          l = cand(c)
          ! the front side is on the right of the direction: a line going south has its front to the west
          if (ln(l)%dy > 0) then; inside(i, j) = ln(l)%side(1) /= -1; else; inside(i, j) = ln(l)%side(0) /= -1; end if
        end if
      end do
    end do
    ninside = count(inside)
    ! cells
    lcx = shifta(x1, 23); lcy = shifta(y1, 23); lcw = shifta(x2, 23) - lcx + 1; lch = shifta(y2, 23) - lcy + 1
    allocate (lcstart(0:lcw*lch)); lcstart = 0
    do pass = 1, 2
      do l = 0, nln-1
        do j = shifta(ln(l)%bottom, 23) - lcy, shifta(ln(l)%top, 23) - lcy
          do i = shifta(ln(l)%left, 23) - lcx, shifta(ln(l)%right, 23) - lcx
            if (.not. touches(l, i + lcx, j + lcy)) cycle
            c = j*lcw + i
            if (pass == 1) then
              lcstart(c+1) = lcstart(c+1) + 1
            else
              lclist(lcstart(c)) = l; lcstart(c) = lcstart(c) + 1
            end if
          end do
        end do
      end do
      if (pass == 1) then
        do c = 1, lcw*lch; lcstart(c) = lcstart(c) + lcstart(c-1); end do
        allocate (lclist(0:max(lcstart(lcw*lch), 1)-1))
      else
        do c = lcw*lch, 1, -1; lcstart(c) = lcstart(c-1); end do
        lcstart(0) = 0
      end if
    end do
  contains
    pure integer(int64) function floordiv(p, r)
      integer(int64), intent(in) :: p, r
      floordiv = p/r; if (mod(p, r) /= 0 .and. p < 0) floordiv = floordiv - 1
    end function floordiv
    logical function touches(m, cx, cy)                    ! the cell with a margin of a unit
      integer, intent(in) :: m, cx, cy
      integer(int64) :: s(4), ax, ay, bx, by, x, y
      integer :: g
      ax = shifta(ln(m)%x1, 16); ay = shifta(ln(m)%y1, 16); bx = shifta(ln(m)%dx, 16); by = shifta(ln(m)%dy, 16)
      do g = 1, 4
        x = cx*128_int64 + merge(-1, 129, g <= 2); y = cy*128_int64 + merge(-1, 129, mod(g, 2) == 0)
        s(g) = (x - ax)*by - (y - ay)*bx
      end do
      touches = .not. (all(s > 0) .or. all(s < 0))
    end function touches
  end subroutine paintgrid
