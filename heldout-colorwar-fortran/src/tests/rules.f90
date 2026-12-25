! Checks the list of VARIANT.md §9 with exact numbers. Built by tests/rules.sh from the game's own sources.
program rules
  use m_start
  implicit none
  integer :: i, k, n, m, t0, sh, bad = 0, c, l, x, y, hits, tries, runs, tm = 1
  type(cmd_t) :: none
  call startup();  i = parmv('-map', 1); if (i > 0) tm = atoi(trim(args(i+1))); titlenext = .false.; wanttitle = .false.; none = cmd_t()
  ! 1. the share
  call fresh(tm); call check('share 0 at the start', nyours == 0 .and. ntheirs == 0)
  sh = 0; call clear_monsters()
  do i = 1, 600
    none = cmd_t(); none%btn = 1; none%turn = 400
    call tic(none); if (nyours < sh) call check('share never falls from own shots', .false.); sh = max(sh, nyours)
  end do
  call check('share grows: '//itoa(nyours), nyours > 0)
  ! 2. an imp and a cacodemon surrender
  call fresh(tm); call clear_monsters()
  c = pl(0)%mo
  m = spawnmobj(mo(c)%x + 100*FU, mo(c)%y, -2147483647-1, MT_Imp); n = monsters_left()
  call check('one monster left', n == 1)
  k = pl(0)%kills
  call damage(m, c, c, 1000); call check('imp has surrendered, counted once', monsters_left() == 0 .and. pl(0)%kills == k + 1 .and. iand(mo(m)%flags, MF_surrendered) /= 0)
  call damage(m, c, c, 1000); call check('counted once only', pl(0)%kills == k + 1)
  x = mo(m)%x; y = mo(m)%y; do i = 1, 100; call tic(cmd_t()); end do
  call check('imp stands still', mo(m)%alive .and. mo(m)%x == x .and. mo(m)%y == y)
  call check('can be walked through', iand(mo(m)%flags, MF_solid) == 0)
  ! 3. all clear after 1050 tics; or by holding use
  hadmonsters = .true.
  call fresh(tm); call clear_monsters(); c = pl(0)%mo; m = spawnmobj(mo(c)%x + 100*FU, mo(c)%y, -2147483647-1, MT_Cacodemon); hadmonsters = .true.
  mo(m)%z = mo(m)%floorz + 40*FU
  call tic(cmd_t()); call check('no countdown yet', clearcount == -1)
  call damage(m, c, c, 2000); call tic(cmd_t()); t0 = leveltime; call check('countdown 1050', clearcount == 1050)
  do while (gaction == GA_NONE .and. gstate == GS_LEVEL .and. leveltime < t0 + 2000); call tic(cmd_t()); if (leveltime == t0 + 100) call check('cacodemon is on the floor', mo(m)%z == mo(m)%floorz); end do
  call check('level ends after '//itoa(leveltime - t0), leveltime - t0 == 1050)
  call fresh(tm); call clear_monsters(); c = pl(0)%mo; m = spawnmobj(mo(c)%x + 100*FU, mo(c)%y, -2147483647-1, MT_Imp); hadmonsters = .true.
  call damage(m, c, c, 2000); do i = 1, 10; call tic(cmd_t()); end do
  none = cmd_t(); none%btn = 2; t0 = leveltime
  do while (gaction == GA_NONE .and. gstate == GS_LEVEL .and. leveltime < t0 + 2000); call tic(none); end do
  call check('held use ends it after '//itoa(leveltime - t0), leveltime - t0 == 35)
  ! 4. diving fills the tank
  n = 0
  do k = 0, 15
    call fresh(tm); call clear_monsters(); c = pl(0)%mo
    call splat(mo(c)%x, mo(c)%y, 60, 1, 0)
    do i = 1, 40 + k; call tic(cmd_t()); end do
    pl(0)%ammo(0) = 0; none = cmd_t(); none%btn = 64; t0 = leveltime
    do while (pl(0)%ammo(0) < 200 .and. leveltime < t0 + 500); call tic(none); end do
    i = leveltime - t0; if (i == 97) n = ior(n, 1); if (i == 98) n = ior(n, 2); if (i < 97 .or. i > 98) call check('dive fills in '//itoa(i), .false.)
  end do
  call check('dive fills in 97 or 98 tics', n > 0)
  ! 5. the fire button does nothing while diving
  pl(0)%ammo(0) = 100; none%btn = 65; k = pl(0)%ammo(0)
  do i = 1, 15; call tic(none); end do; call check('no shot while diving', pl(0)%ammo(0) >= k)
  ! 6. seen at 100 units, not at 300
  do l = 1, 3                                              ! the third time without diving
    hits = 0
    do tries = 1, 20
      call fresh(tm); call clear_monsters(); c = pl(0)%mo; call splat(mo(c)%x, mo(c)%y, 60, 1, 0)
      none = cmd_t(); none%btn = merge(0, 64, l == 3); call tic(none); call tic(none)
      call openway(c, merge(100, 300, l == 2)*FU, x, y)
      m = spawnmobj(x, y, -2147483647-1, MT_Imp); mo(m)%angle = pt2ang(x, y, mo(c)%x, mo(c)%y)
      prnd = tries*7
      do i = 1, 60                                         ! held in place, so that the distance stays
        call tic(none); mo(m)%reaction = 0
        if (abs(mo(m)%x - x) + abs(mo(m)%y - y) > 12*FU) then; call unlink_set(m, x, y); end if
        if (count(mo(:)%alive .and. mo(:)%typ == MT_imp_shot) > 0) then; hits = hits + 1; exit; end if
      end do
    end do
    if (l == 1) call check('diving, imp at 300: shots '//itoa(hits), hits == 0)
    if (l == 3) call check('not diving, imp at 300: shots '//itoa(hits), hits > 0)
    if (l == 2) call check('diving, imp at 100: shots '//itoa(hits), hits > 0)
  end do
  ! 7. diving west over a line that ends the level
  runs = 0
  call fresh(tm); call clear_monsters()
  do k = 0, 31
    call fresh(tm); call clear_monsters(); c = pl(0)%mo
    call openway(c, 400*FU, x, y)                          ! a free way; run along it to the west
    call westline(c, l); if (l < 0) then; call check('found a line for the run west', .false.); exit; end if
    ln(l)%special = 52; ln(l)%tag = 0
    x = (ln(l)%x1 + ln(l)%x2)/2 + 250*FU + k*FU/2; y = (ln(l)%y1 + ln(l)%y2)/2
    call unlink_set(c, x, y); mo(c)%angle = -2147483647 - 1; mo(c)%momx = -29*FU; mo(c)%momy = 0
    do i = 0, 30; call splat(x - i*16*FU, y, 60, 1, 0); end do
    none = cmd_t(); none%btn = 64; none%fwd = 50
    do i = 1, 25; call tic(none); if (gstate /= GS_LEVEL .or. gaction /= GA_NONE) exit; end do
    if (i <= 25) runs = runs + 1
  end do
  call check('runs west that end the level: '//itoa(runs)//' of 32', runs == 32)
  ! 8. being covered
  call fresh(tm); call clear_monsters(); c = pl(0)%mo; call splat(mo(c)%x, mo(c)%y, 60, 1, 0); k = nyours
  x = mo(c)%x; y = mo(c)%y; call damage(c, 0, 0, 10000); call tic(cmd_t())
  call check('covered: 100 health, at the start, paint is there', pl(0)%health == 100 .and. mo(pl(0)%mo)%x == x .and. mo(pl(0)%mo)%y == y .and. nyours + ntheirs >= k .and. pl(0)%covered == 1)
  ! 9. thin walls and doors
  call doors()
  print '(a,i0)', 'failures: ', bad
contains
  subroutine check(t, ok)
    character(len=*), intent(in) :: t
    logical, intent(in) :: ok
    print '(a,a)', merge('ok    ', 'WRONG ', ok), t; if (.not. ok) bad = bad + 1
  end subroutine check
  subroutine tic(cc)
    type(cmd_t), intent(in) :: cc
    cmdq(iand(cmdmade, 15)) = cc; cmdmade = cmdmade + 1; call run_tic(); gametic = gametic + 1
  end subroutine tic
  subroutine fresh(mp)
    integer, intent(in) :: mp
    g_skill = 2; g_episode = 1; g_map = mp; gaction = GA_NEWGAME; call tic(cmd_t())
  end subroutine fresh
  subroutine clear_monsters()
    integer :: j
    do j = 1, MAXMO
      if (mo(j)%alive) then; if (ismonster(mo(j)%typ)) call removemobj(j); end if
    end do
  end subroutine clear_monsters
  subroutine unlink_set(j, px, py)
    integer, intent(in) :: j, px, py
    call unlink_mo(j); mo(j)%x = px; mo(j)%y = py; call link_mo(j); mo(j)%floorz = sc(mo(j)%sec)%fh; mo(j)%ceilz = sc(mo(j)%sec)%ch; mo(j)%z = mo(j)%floorz
  end subroutine unlink_set
  subroutine openway(j, d, px, py)                         ! a place at distance d with a free line of sight
    integer, intent(in) :: j, d
    integer, intent(out) :: px, py
    integer :: a, e, s
    do a = 0, 63
      px = mo(j)%x + fmul(d, fcos(shiftl(a, 26))); py = mo(j)%y + fmul(d, fsin(shiftl(a, 26))); s = secat(px, py)
      do e = 0, nln - 1
        if (.not. waycross(mo(j)%x, mo(j)%y, px, py, e)) cycle
        if (ln(e)%bsec < 0) exit
        if (min(sc(ln(e)%fsec)%ch, sc(ln(e)%bsec)%ch) - max(sc(ln(e)%fsec)%fh, sc(ln(e)%bsec)%fh) < 64*FU .or. abs(sc(ln(e)%fsec)%fh - sc(ln(e)%bsec)%fh) > 8*FU) exit
      end do
      if (e >= nln .and. sc(s)%ch - sc(s)%fh >= 64*FU) return
    end do
    print *, 'no open way', px, py, mo(j)%floorz, sc(s)%fh, e, mo(j)%x, mo(j)%y
  end subroutine openway
  subroutine westline(j, r)                                ! a north-south line with level open floor to the east
    integer, intent(in) :: j
    integer, intent(out) :: r
    integer :: e, q, yy, xx, q2
    do r = 0, nln - 1
      if (ln(r)%bsec < 0 .or. ln(r)%x1 /= ln(r)%x2) cycle
      if (abs(ln(r)%y1 - ln(r)%y2) < 60*FU) cycle
      if (ln(r)%special /= 0 .or. iand(ln(r)%flags, 1) /= 0) cycle
      if (abs(sc(ln(r)%fsec)%fh - sc(ln(r)%bsec)%fh) > 0) cycle
      yy = (ln(r)%y1 + ln(r)%y2)/2; xx = ln(r)%x1; q2 = 0
      if (min(sc(ln(r)%fsec)%ch, sc(ln(r)%bsec)%ch) - sc(ln(r)%fsec)%fh < 56*FU) cycle
      do q = -1, 1
        do e = 0, nln - 1
          if (e == r) cycle
          if (waycross(xx + 280*FU, yy + q*18*FU, xx - 40*FU, yy + q*18*FU, e)) then
            if (ln(e)%bsec < 0) then; q2 = 1; else; if (abs(sc(ln(e)%fsec)%fh - sc(ln(e)%bsec)%fh) > 0) q2 = 1; end if
          end if
        end do
      end do
      if (q2 == 0 .and. inside_at(xx + 280*FU, yy)) return
    end do
    r = -1; if (j < 0) return
  end subroutine westline
  logical function inside_at(px, py)
    integer, intent(in) :: px, py
    integer :: a, b
    a = shifta(px, 20) - pgx; b = shifta(py, 20) - pgy; inside_at = a >= 0 .and. a < pgw .and. b >= 0 .and. b < pgh
    if (inside_at) inside_at = inside(a, b)
  end function inside_at
  subroutine doors()                                       ! paint at a closed door, then at the open one
    integer :: e, s, mx, my, dx, dy, behind(2), q, a, b, sd, fx, fy
    real(8) :: len
    call fresh(tm); call clear_monsters()
    do e = 0, nln - 1
      if (ln(e)%special /= 1) cycle
      s = ln(e)%bsec; if (sc(s)%ch /= sc(s)%fh) cycle
      mx = ln(e)%x1/2 + ln(e)%x2/2; my = ln(e)%y1/2 + ln(e)%y2/2; dx = shifta(ln(e)%x2 - ln(e)%x1, 16); dy = shifta(ln(e)%y2 - ln(e)%y1, 16)
      len = sqrt(real(dx, 8)**2 + real(dy, 8)**2); fx = int(dy/len*8*FU); fy = int(-dx/len*8*FU)
      do q = 1, 2
        if (q == 2) sc(s)%ch = sc(s)%fh + 72*FU
        paint = 0
        call splat(mx + fx, my + fy, 60, 1, 0)
        behind(q) = 0
        do b = 0, pgh - 1; do a = 0, pgw - 1
          if (paint(a, b) == 0) cycle
          sd = lineside(shiftl(a + pgx, 20) + 8*FU, shiftl(b + pgy, 20) + 8*FU, e); if (sd == 1 .and. waycross(mx + fx, my + fy, shiftl(a + pgx, 20) + 8*FU, shiftl(b + pgy, 20) + 8*FU, e)) behind(q) = behind(q) + 1
        end do; end do
      end do
      call check('squares behind a door, closed and open: '//itoa(behind(1))//' '//itoa(behind(2)), behind(1) == 0 .and. behind(2) > 0); return
    end do
    call check('found a door', .false.)
  end subroutine doors
end program rules
