! The numbers and the map between two levels (chapter 10 section 5)
module intermission
  use state
  use video
  use sound
  implicit none
  private
  public :: wi_start, wi_ticker, wi_drawer, wi_finished

  integer, parameter :: st_stats = 0, st_map = 1, st_end = 2
  logical, save :: wi_finished = .false.
  integer, save :: phase = 0, bcnt = 0, cnt = 0, pause = 0, step = 0
  logical, save :: hurry = .false., pointeron = .false.
  integer, save :: ckills(0:3) = 0, citems(0:3) = 0, csecret(0:3) = 0, cfrags(0:3) = 0, ctime = 0, cpar = 0
  integer, save :: dfrags(0:3, 0:3) = 0, dtotals(0:3) = 0
  integer, save :: dofrags = 0
  ! animations
  integer, parameter :: nanims(0:2) = [10, 9, 6]
  integer, save :: actr(0:9) = -1, anext(0:9) = 0
  integer, parameter :: ax(0:9, 0:2) = reshape([224, 184, 112, 72, 88, 64, 192, 136, 80, 64, &
    128, 128, 128, 128, 128, 128, 128, 192, 128, 0, 104, 40, 160, 104, 120, 40, 0, 0, 0, 0], [10, 3])
  integer, parameter :: ay(0:9, 0:2) = reshape([104, 160, 136, 112, 96, 48, 40, 16, 16, 24, &
    136, 136, 136, 136, 136, 136, 136, 144, 136, 0, 168, 136, 96, 80, 32, 0, 0, 0, 0, 0], [10, 3])
  integer, parameter :: mapx(0:8, 0:2) = reshape([185, 148, 69, 209, 116, 166, 71, 135, 71, &
    254, 97, 188, 128, 214, 133, 208, 148, 235, 156, 48, 174, 265, 130, 279, 198, 140, 281], [9, 3])
  integer, parameter :: mapy(0:8, 0:2) = reshape([164, 143, 122, 102, 89, 55, 56, 29, 24, &
    25, 50, 64, 78, 92, 130, 136, 140, 158, 168, 154, 95, 75, 48, 23, 48, 25, 136], [9, 3])

contains

  subroutine wi_start()
    wi_finished = .false.
    phase = st_stats
    bcnt = 0
    hurry = .false.
    pause = 35
    step = 1
    if (deathmatch /= 0) then
      cfrags = 0; dfrags = 0; dtotals = 0
    else if (netgame) then
      ckills = 0; citems = 0; csecret = 0; cfrags = 0
      dofrags = dofrags + frag_total()
      if (dofrags /= 0) dofrags = 1
    else
      ckills = -1; citems = -1; csecret = -1
      ctime = -1; cpar = -1
    end if
    call init_anims()
  end subroutine

  integer function frag_sum(p) result(n)
    integer, intent(in) :: p
    integer :: i
    n = 0
    do i = 0, 3
      if (wbs%plyr(i)%in .and. i /= p) n = n + wbs%plyr(p)%frags(i)
    end do
    n = n - wbs%plyr(p)%frags(p)
  end function

  integer function frag_total() result(n)
    integer :: i
    n = 0
    do i = 0, 3
      if (wbs%plyr(i)%in) n = n + frag_sum(i)
    end do
  end function

  logical function has_map()
    has_map = .not. isdoom2() .and. wbs%epsd >= 0 .and. wbs%epsd <= 2
  end function

  integer function period(i)
    integer, intent(in) :: i
    period = 11
    if (wbs%epsd == 2 .and. i == 5) period = 8
  end function
  integer function pictures(i)
    integer, intent(in) :: i
    pictures = 3
    if (wbs%epsd == 1 .and. i /= 7) pictures = 1
  end function

  subroutine init_anims()
    integer :: i
    actr = -1
    if (.not. has_map()) return
    do i = 0, nanims(wbs%epsd) - 1
      if (wbs%epsd == 1) then
        anext(i) = bcnt + 1
      else
        anext(i) = bcnt + 1 + mod(m_random(), period(i))
      end if
    end do
  end subroutine

  subroutine update_anims()
    integer :: i, when
    if (.not. has_map()) return
    do i = 0, nanims(wbs%epsd) - 1
      if (bcnt /= anext(i)) cycle
      if (wbs%epsd == 1) then
        when = merge(i + 1, 8, i < 7)
        if ((phase == st_stats .and. i == 7) .or. wbs%next /= when) cycle
        actr(i) = min(actr(i) + 1, pictures(i) - 1)
      else
        actr(i) = mod(actr(i) + 1, pictures(i))
      end if
      anext(i) = bcnt + period(i)
    end do
  end subroutine

  subroutine wi_ticker()
    integer :: i
    logical :: f, u
    bcnt = bcnt + 1
    if (bcnt == 1) call s_change_music(merge(mus_dm2int, mus_inter, isdoom2()), .true.)
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      f = iand(players(i)%cmd%buttons, 1) /= 0
      u = iand(players(i)%cmd%buttons, 2) /= 0
      if (f .and. .not. players(i)%attackdown) hurry = .true.
      players(i)%attackdown = f
      if (u .and. .not. players(i)%usedown) hurry = .true.
      players(i)%usedown = u
    end do
    select case (phase)
    case (st_stats)
      call update_anims()
      if (deathmatch /= 0) then
        call count_dm()
      else if (netgame) then
        call count_coop()
      else
        call count_single()
      end if
    case (st_map)
      call update_anims()
      cnt = cnt - 1
      if (cnt == 0 .or. hurry) then
        call begin_end()
      else
        pointeron = iand(cnt, 31) < 20
      end if
    case (st_end)
      call update_anims()
      cnt = cnt - 1
      if (cnt == 0) wi_finished = .true.
    end select
  end subroutine

  subroutine begin_end()
    phase = st_end
    hurry = .false.
    cnt = 10
    pointeron = .true.
  end subroutine

  subroutine next_phase()
    if (isdoom2()) then
      call begin_end()
    else
      phase = st_map
      hurry = .false.
      cnt = 140
      call init_anims()
    end if
  end subroutine

  integer function pct(n, total)
    integer, intent(in) :: n, total
    pct = n*100/max(1, total)
  end function

  subroutine tick_sound()
    if (iand(bcnt, 3) == 0) call s_start_none(sfx_pistol)
  end subroutine

  ! one step of a percentage; true when it is at its goal
  logical function up2(v, goal) result(there)
    integer, intent(inout) :: v
    integer, intent(in) :: goal
    v = v + 2
    there = v >= goal
    if (there) v = goal
  end function

  subroutine count_pause()
    pause = pause - 1
    if (pause == 0) then
      step = step + 1
      pause = 35
    end if
  end subroutine

  subroutine count_single()
    integer :: gk, gi, gs, gt, gp
    logical :: there
    associate (p => wbs%plyr(wbs%pnum))
      gk = pct(p%kills, wbs%maxkills); gi = pct(p%items, wbs%maxitems); gs = pct(p%secrets, wbs%maxsecret)
      gt = p%time/35
    end associate
    gp = wbs%partime/35
    if (hurry .and. step /= 10) then
      hurry = .false.
      ckills(0) = gk; citems(0) = gi; csecret(0) = gs
      ctime = gt; cpar = gp
      call s_start_none(sfx_barexp)
      step = 10
    end if
    select case (step)
    case (2, 4, 6)
      call tick_sound()
      select case (step)
      case (2); there = up2(ckills(0), gk)
      case (4); there = up2(citems(0), gi)
      case default; there = up2(csecret(0), gs)
      end select
      if (there) then
        call s_start_none(sfx_barexp)
        step = step + 1
      end if
    case (8)
      call tick_sound()
      ctime = min(ctime + 3, gt)
      cpar = min(cpar + 3, gp)
      if (ctime >= gt .and. cpar >= gp) then
        call s_start_none(sfx_barexp)
        step = step + 1
      end if
    case (10)
      if (hurry) then
        call s_start_none(sfx_sgcock)
        call next_phase()
      end if
    case default; call count_pause()
    end select
  end subroutine

  subroutine count_coop()
    integer :: i, g(0:3, 3)
    logical :: all_there
    g = 0
    do i = 0, 3
      if (.not. wbs%plyr(i)%in) cycle
      g(i, 1) = pct(wbs%plyr(i)%kills, wbs%maxkills)
      g(i, 2) = pct(wbs%plyr(i)%items, wbs%maxitems)
      g(i, 3) = pct(wbs%plyr(i)%secrets, wbs%maxsecret)
    end do
    if (hurry .and. step /= 10) then
      hurry = .false.
      do i = 0, 3
        if (.not. wbs%plyr(i)%in) cycle
        ckills(i) = g(i, 1); citems(i) = g(i, 2); csecret(i) = g(i, 3)
        if (dofrags /= 0) cfrags(i) = frag_sum(i)
      end do
      call s_start_none(sfx_barexp)
      step = 10
    end if
    select case (step)
    case (2, 4, 6)
      call tick_sound()
      all_there = .true.
      do i = 0, 3
        if (.not. wbs%plyr(i)%in) cycle
        select case (step)
        case (2); if (.not. up2(ckills(i), g(i, 1))) all_there = .false.
        case (4); if (.not. up2(citems(i), g(i, 2))) all_there = .false.
        case (6); if (.not. up2(csecret(i), g(i, 3))) all_there = .false.
        end select
      end do
      if (all_there) then
        call s_start_none(sfx_barexp)
        step = step + 1
        if (step == 7 .and. dofrags == 0) step = 9
      end if
    case (8)
      call tick_sound()
      all_there = .true.
      do i = 0, 3
        if (.not. wbs%plyr(i)%in) cycle
        cfrags(i) = cfrags(i) + 1
        if (cfrags(i) >= frag_sum(i)) then
          cfrags(i) = frag_sum(i)
        else
          all_there = .false.
        end if
      end do
      if (all_there) then
        call s_start_none(sfx_pldeth)
        step = step + 1
      end if
    case (10)
      if (hurry) then
        call s_start_none(sfx_sgcock)
        call next_phase()
      end if
    case default; call count_pause()
    end select
  end subroutine

  subroutine count_dm()
    integer :: i, j
    logical :: still
    if (hurry .and. step /= 4) then
      hurry = .false.
      do i = 0, 3
        if (.not. wbs%plyr(i)%in) cycle
        do j = 0, 3
          if (wbs%plyr(j)%in) dfrags(j, i) = wbs%plyr(i)%frags(j)
        end do
        dtotals(i) = frag_sum(i)
      end do
      call s_start_none(sfx_barexp)
      step = 4
    end if
    select case (step)
    case (2)
      call tick_sound()
      still = .false.
      do i = 0, 3
        if (.not. wbs%plyr(i)%in) cycle
        do j = 0, 3
          if (wbs%plyr(j)%in .and. dfrags(j, i) /= wbs%plyr(i)%frags(j)) then
            dfrags(j, i) = dfrags(j, i) + merge(-1, 1, wbs%plyr(i)%frags(j) < 0)
            dfrags(j, i) = max(-99, min(99, dfrags(j, i)))
            still = .true.
          end if
        end do
        dtotals(i) = max(-99, min(99, frag_sum(i)))
      end do
      if (.not. still) then
        call s_start_none(sfx_barexp)
        step = step + 1
      end if
    case (4)
      if (hurry) then
        call s_start_none(sfx_slop)
        call next_phase()
      end if
    case default; call count_pause()
    end select
  end subroutine

  ! ------------------------------------------------------------ drawing

  function map_pic(m) result(name)
    integer, intent(in) :: m
    character(len=8) :: name
    if (isdoom2()) then
      write (name, '("CWILV",i2.2)') m
    else
      write (name, '("WILV",i1,i1)') wbs%epsd, m
    end if
  end function

  subroutine centered(y, name)
    integer, intent(in) :: y
    character(len=*), intent(in) :: name
    call draw_name((320 - name_width(name))/2, y, name)
  end subroutine

  subroutine draw_finished()
    character(len=8) :: n
    integer :: y
    y = 2
    if (.not. (isdoom2() .and. wbs%last == 32)) then
      if (isdoom2() .and. wbs%last > 32) call fatal('intermission after a map above 33')
      n = map_pic(wbs%last)
      call centered(y, n)
      y = y + 5*name_height(n)/4
    end if
    call centered(y, 'WIF')
  end subroutine

  subroutine draw_entering()
    character(len=8) :: n
    if (isdoom2() .and. wbs%next == 30) return
    n = map_pic(wbs%next)
    call centered(2, 'WIENTER')
    call centered(2 + 5*name_height(n)/4, n)
  end subroutine

  integer function draw_num(x0, y, n0, digits0) result(x)
    integer, intent(in) :: x0, y, n0, digits0
    integer :: n, d, w, i
    character(len=6) :: name
    n = n0; d = digits0; x = x0
    if (d < 0) then
      if (n == 0) then
        d = 1
      else
        d = 0
        i = abs(n)
        do while (i /= 0)
          i = i/10; d = d + 1
        end do
      end if
    end if
    if (n0 == 1994) then
      x = 0
      return
    end if
    n = abs(n0)
    w = name_width('WINUM0')
    do i = 1, d
      x = x - w
      write (name, '("WINUM",i1)') mod(n, 10)
      call draw_name(x, y, name)
      n = n/10
    end do
    if (n0 < 0) then
      x = x - 8
      if (find_lump('WIMINUS') >= 0) call draw_name(x, y, 'WIMINUS')
    end if
  end function

  subroutine draw_percent(x, y, n)
    integer, intent(in) :: x, y, n
    integer :: d
    if (n < 0) return
    call draw_name(x, y, 'WIPCNT')
    d = draw_num(x, y, n, -1)
  end subroutine

  subroutine draw_time(x0, y, t)
    integer, intent(in) :: x0, y, t
    integer :: x
    if (t < 0) return
    if (t <= 3599) then
      x = draw_num(x0, y, mod(t, 60), 2) - name_width('WICOLON')
      call draw_name(x, y, 'WICOLON')
      if (t >= 60) x = draw_num(x, y, t/60, 2)
    else
      call draw_name(x0 - name_width('WISUCKS'), y, 'WISUCKS')
    end if
  end subroutine

  subroutine wi_drawer()
    character(len=8) :: name
    integer :: i
    if (has_map()) then
      write (name, '("WIMAP",i1)') wbs%epsd
    else
      name = 'INTERPIC'
    end if
    call draw_name(0, 0, name)
    if (has_map()) then
      do i = 0, nanims(wbs%epsd) - 1
        if (actr(i) < 0) cycle
        if (wbs%epsd == 1 .and. i == 8) then
          write (name, '("WIA",i1,i2.2,i2.2)') wbs%epsd, 4, actr(i)
        else
          write (name, '("WIA",i1,i2.2,i2.2)') wbs%epsd, i, actr(i)
        end if
        call draw_name(ax(i, wbs%epsd), ay(i, wbs%epsd), name)
      end do
    end if
    if (phase /= st_stats) then
      call draw_map()
    else if (deathmatch /= 0) then
      call draw_dm()
    else if (netgame) then
      call draw_coop()
    else
      call draw_single()
    end if
  end subroutine

  subroutine draw_map()
    integer :: i, last
    if (has_map()) then
      last = wbs%last
      if (wbs%last == 8) last = wbs%next - 1
      do i = 0, last
        call splat(i)
      end do
      if (wbs%didsecret) call splat(8)
      if (pointeron) then
        i = wbs%next
        if (fits(i, 'WIURH0')) then
          call draw_name(mapx(i, wbs%epsd), mapy(i, wbs%epsd), 'WIURH0')
        else if (fits(i, 'WIURH1')) then
          call draw_name(mapx(i, wbs%epsd), mapy(i, wbs%epsd), 'WIURH1')
        end if
      end if
    end if
    call draw_entering()
  contains
    logical function fits(m, n)
      integer, intent(in) :: m
      character(len=*), intent(in) :: n
      integer(b1), pointer, contiguous :: p(:)
      integer :: x, y
      fits = .false.
      if (m < 0 .or. m > 8) return
      p => lump_data(get_lump(n))
      x = mapx(m, wbs%epsd) - s16(p, 5)
      y = mapy(m, wbs%epsd) - s16(p, 7)
      fits = x >= 0 .and. y >= 0 .and. x + s16(p, 1) < 320 .and. y + s16(p, 3) < 200
    end function
    subroutine splat(m)
      integer, intent(in) :: m
      if (fits(m, 'WISPLAT')) call draw_name(mapx(m, wbs%epsd), mapy(m, wbs%epsd), 'WISPLAT')
    end subroutine
  end subroutine

  subroutine draw_single()
    integer :: h
    h = 3*name_height('WINUM0')/2
    call draw_finished()
    call draw_name(50, 50, 'WIOSTK')
    call draw_percent(270, 50, ckills(0))
    call draw_name(50, 50 + h, 'WIOSTI')
    call draw_percent(270, 50 + h, citems(0))
    call draw_name(50, 50 + 2*h, 'WISCRT2')
    call draw_percent(270, 50 + 2*h, csecret(0))
    call draw_name(16, 168, 'WITIME')
    call draw_time(144, 168, ctime)
    if (isdoom2() .or. wbs%epsd < 3) then
      call draw_name(176, 168, 'WIPAR')
      call draw_time(304, 168, cpar)
    end if
  end subroutine

  subroutine draw_coop()
    integer :: l, y, i, w, d
    character(len=8) :: name, items
    call draw_finished()
    l = 32 + name_width('STFST01')/2
    if (dofrags == 0) l = l + 32
    items = 'WIOSTI'
    if (find_lump('WIOBJ') >= 0) items = 'WIOBJ'
    call heading('WIOSTK', 64)
    call heading(items, 128)
    call heading('WIOSTS', 192)
    if (dofrags /= 0) call heading('WIFRGS', 256)
    y = 50 + name_height('WIOSTK')
    w = name_width('WIPCNT')
    do i = 0, 3
      if (.not. wbs%plyr(i)%in) cycle
      write (name, '("STPB",i1)') i
      call draw_name(l - name_width(name), y, name)
      if (i == wbs%pnum) call draw_name(l - name_width(name), y, 'STFST01')
      call draw_percent(l + 64 - w, y + 10, ckills(i))
      call draw_percent(l + 128 - w, y + 10, citems(i))
      call draw_percent(l + 192 - w, y + 10, csecret(i))
      if (dofrags /= 0) d = draw_num(l + 256, y + 10, cfrags(i), -1)
      y = y + 33
    end do
  contains
    subroutine heading(n, x)
      character(len=*), intent(in) :: n
      integer, intent(in) :: x
      call draw_name(l + x - name_width(n), 50, n)
    end subroutine
  end subroutine

  subroutine draw_dm()
    integer :: i, j, w, d, x, y
    character(len=8) :: name
    call draw_finished()
    call draw_name(269 - name_width('WIMSTT')/2, 45, 'WIMSTT')
    call draw_name(10, 100, 'WIKILRS')
    call draw_name(5, 50, 'WIVCTMS')
    do i = 0, 3
      if (.not. wbs%plyr(i)%in) cycle
      x = 82 + 40*i
      y = 68 + 33*i
      write (name, '("STPB",i1)') i
      d = name_width(name)/2
      call draw_name(x - d, 35, name)
      call draw_name(42 - d, y, name)
      if (i == wbs%pnum) then
        call draw_name(x - d, 35, 'STFDEAD0')
        call draw_name(42 - d, y, 'STFST01')
      end if
    end do
    w = name_width('WINUM0')
    do i = 0, 3
      if (.not. wbs%plyr(i)%in) cycle
      y = 78 + 33*i
      do j = 0, 3
        if (wbs%plyr(j)%in) d = draw_num(82 + 40*j + w, y, dfrags(j, i), 2)
      end do
      d = draw_num(269 + w, y, dtotals(i), 2)
    end do
  end subroutine
end module intermission
