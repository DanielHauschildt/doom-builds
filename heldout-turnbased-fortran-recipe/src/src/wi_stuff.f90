!> Intermission (10 sec. 5)
submodule (m_ui) wi_stuff
  use m_sound
  implicit none

  integer(int32), parameter :: ST_STATCOUNT = 0, ST_SHOWNEXTLOC = 1, ST_NOSTATE = -1
  integer(int32) :: wstate = ST_STATCOUNT
  integer(int32) :: bcnt = 0, cnt_pause = 0, sp_state = 0, ng_state = 0, dm_state = 0
  logical :: acceleratestage = .false.
  logical :: snl_pointeron = .false.            ! persists since the program started
  integer(int32) :: dofrags = 0                 ! persists (original mistake, 10 sec. 5.5)
  integer(int32) :: cnt_kills(0:3) = 0, cnt_items(0:3) = 0, cnt_secret(0:3) = 0, cnt_frags(0:3) = 0
  integer(int32) :: cnt_time = 0, cnt_par = 0
  integer(int32) :: dm_frags(0:3, 0:3) = 0, dm_totals(0:3) = 0
  integer(int32) :: me = 0
  integer(int32) :: maxk = 1, maxi = 1, maxs = 1

  ! animations
  integer(int32), parameter :: ANIM_ALWAYS = 0, ANIM_LEVEL = 1
  integer(int32) :: na = 0
  integer(int32) :: a_type(10) = 0, a_period(10) = 0, a_np(10) = 0, a_x(10) = 0, a_y(10) = 0, a_data1(10) = 0
  integer(int32) :: a_ctr(10) = -1, a_next(10) = 0, a_pic(3, 10) = -1

  integer(int32), parameter :: lnx(9, 0:2) = reshape([ &
      185, 148, 69, 209, 116, 166, 71, 135, 71, &
      254, 97, 188, 128, 214, 133, 208, 148, 235, &
      156, 48, 174, 265, 130, 279, 198, 140, 281], [9, 3])
  integer(int32), parameter :: lny(9, 0:2) = reshape([ &
      164, 143, 122, 102, 89, 55, 56, 29, 24, &
      25, 50, 64, 78, 92, 130, 136, 140, 158, &
      168, 154, 95, 75, 48, 23, 48, 25, 136], [9, 3])
  integer(int32), parameter :: ep1x(10) = [224, 184, 112, 72, 88, 64, 192, 136, 80, 64]
  integer(int32), parameter :: ep1y(10) = [104, 160, 136, 112, 96, 48, 40, 16, 16, 24]
  integer(int32), parameter :: ep3x(6) = [104, 40, 160, 104, 120, 40]
  integer(int32), parameter :: ep3y(6) = [168, 136, 96, 80, 32, 0]

contains

  ! ---------------------------------------------------------------------- names
  function lname(map) result(nm)
    integer(int32), intent(in) :: map      ! 0-based
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL) then
      write (nm, '(a,i2.2)') 'CWILV', map
    else
      write (nm, '(a,i1,i1)') 'WILV', wminfo%epsd, map
    end if
  end function lname

  integer(int32) function frag_sum(pn) result(f)
    integer(int32), intent(in) :: pn
    integer(int32) :: i
    f = 0
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i) .and. i /= pn) f = f + wminfo%plyr(pn)%frags(i)
    end do
    f = f - wminfo%plyr(pn)%frags(pn)
  end function frag_sum

  ! ---------------------------------------------------------------------- drawing helpers
  !> WI_drawNum: right-aligned at x; digits < 0 = as many as needed. returns x of the leftmost digit
  integer(int32) function draw_num(x0, y, n0, digits0) result(x)
    integer(int32), intent(in) :: x0, y, n0, digits0
    integer(int32) :: fw, digits, temp, n, k
    logical :: neg
    x = x0
    fw = ui_pw('WINUM0')
    digits = digits0
    if (digits < 0) then
      if (n0 == 0) then
        digits = 1
      else
        digits = 0
        temp = n0
        do while (temp /= 0)
          temp = temp / 10
          digits = digits + 1
        end do
      end if
    end if
    neg = n0 < 0
    n = n0
    if (neg) n = -n
    if (n0 == 1994) return
    do k = 1, digits
      x = x - fw
      call ui_dp(x, y, 'WINUM' // ui_i1(mod(n, 10)))
      n = n / 10
    end do
    if (neg .and. ui_has('WIMINUS')) then
      x = x - 8
      call ui_dp(x, y, 'WIMINUS')
    end if
  end function draw_num

  subroutine draw_percent(x, y, p)
    integer(int32), intent(in) :: x, y, p
    integer(int32) :: dummy
    if (p < 0) return
    call ui_dp(x, y, 'WIPCNT')
    dummy = draw_num(x, y, p, -1)
  end subroutine draw_percent

  subroutine draw_time(x0, y, t)
    integer(int32), intent(in) :: x0, y, t
    integer(int32) :: x, div, n
    x = x0
    if (t < 0) return
    if (t <= 61 * 59) then
      div = 1
      do
        n = mod(t / div, 60)
        x = draw_num(x, y, n, 2) - ui_pw('WICOLON')
        div = div * 60
        if (div == 60 .or. t / div /= 0) call ui_dp(x, y, 'WICOLON')
        if (t / div == 0) exit
      end do
    else
      call ui_dp(x0 - ui_pw('WISUCKS'), y, 'WISUCKS')
    end if
  end subroutine draw_time

  subroutine draw_lf()
    integer(int32) :: y, last
    character(len=8) :: nm
    y = 2
    last = wminfo%last
    if (gamemode == GM_COMMERCIAL) then
      if (last > 32) call i_error('WI_drawLF: unknown map')
      if (last == 32) then
        call ui_dp((320 - ui_pw('WIF')) / 2, y, 'WIF')
        return
      end if
    end if
    nm = lname(last)
    call ui_dp((320 - ui_pw(nm)) / 2, y, nm)
    y = y + (5 * ui_ph(nm)) / 4
    call ui_dp((320 - ui_pw('WIF')) / 2, y, 'WIF')
  end subroutine draw_lf

  subroutine draw_el()
    integer(int32) :: y
    character(len=8) :: nm
    y = 2
    call ui_dp((320 - ui_pw('WIENTER')) / 2, y, 'WIENTER')
    nm = lname(wminfo%next)
    y = y + (5 * ui_ph(nm)) / 4
    call ui_dp((320 - ui_pw(nm)) / 2, y, nm)
  end subroutine draw_el

  subroutine draw_on_lnode(n, name0, name1)
    integer(int32), intent(in) :: n
    character(len=*), intent(in) :: name0
    character(len=*), intent(in), optional :: name1
    integer(int32) :: l, i, x, y, left, top
    character(len=8) :: nm
    x = lnx(n + 1, wminfo%epsd)
    y = lny(n + 1, wminfo%epsd)
    do i = 0, 1
      if (i == 0) then
        nm = name0
      else
        if (.not. present(name1)) return
        nm = name1
      end if
      l = ui_lump(nm)
      left = x - v_patch_leftoffset(l)
      top = y - v_patch_topoffset(l)
      if (left >= 0 .and. left + v_patch_width(l) < 320 .and. top >= 0 .and. top + v_patch_height(l) < 200) then
        call v_drawpatch(x, y, 0, l)
        return
      end if
    end do
  end subroutine draw_on_lnode

  subroutine draw_background()
    if (gamemode == GM_COMMERCIAL .or. wminfo%epsd > 2) then
      call ui_dp(0, 0, 'INTERPIC')
    else
      call ui_dp(0, 0, 'WIMAP' // ui_i1(wminfo%epsd))
    end if
  end subroutine draw_background

  subroutine draw_animated_back()
    integer(int32) :: i
    do i = 1, na
      if (a_ctr(i) >= 0 .and. a_pic(a_ctr(i) + 1, i) >= 0) call v_drawpatch(a_x(i), a_y(i), 0, a_pic(a_ctr(i) + 1, i))
    end do
  end subroutine draw_animated_back

  ! ---------------------------------------------------------------------- animations
  subroutine load_animations()
    integer(int32) :: i, j
    character(len=16) :: nm
    na = 0
    if (gamemode == GM_COMMERCIAL .or. wminfo%epsd > 2) return
    select case (wminfo%epsd)
    case (0)
      na = 10
      do i = 1, 10
        a_type(i) = ANIM_ALWAYS; a_period(i) = 11; a_np(i) = 3; a_x(i) = ep1x(i); a_y(i) = ep1y(i); a_data1(i) = 0
      end do
    case (1)
      na = 9
      do i = 1, 7
        a_type(i) = ANIM_LEVEL; a_period(i) = 35; a_np(i) = 1; a_x(i) = 128; a_y(i) = 136; a_data1(i) = i
      end do
      a_type(8) = ANIM_LEVEL; a_period(8) = 11; a_np(8) = 3; a_x(8) = 192; a_y(8) = 144; a_data1(8) = 8
      a_type(9) = ANIM_LEVEL; a_period(9) = 35; a_np(9) = 1; a_x(9) = 128; a_y(9) = 136; a_data1(9) = 8
    case (2)
      na = 6
      do i = 1, 6
        a_type(i) = ANIM_ALWAYS; a_period(i) = 11; a_np(i) = 3; a_x(i) = ep3x(i); a_y(i) = ep3y(i); a_data1(i) = 0
      end do
      a_period(6) = 8
    end select
    a_pic = -1
    do i = 1, na
      do j = 1, a_np(i)
        if (wminfo%epsd == 1 .and. i == 9) then
          a_pic(j, i) = a_pic(j, 5)
        else
          write (nm, '(a,i1,i2.2,i2.2)') 'WIA', wminfo%epsd, i - 1, j - 1
          a_pic(j, i) = ui_lumpcheck(trim(nm))
        end if
      end do
    end do
  end subroutine load_animations

  subroutine init_animated_back()
    integer(int32) :: i, r
    if (gamemode == GM_COMMERCIAL .or. wminfo%epsd > 2) return
    do i = 1, na
      a_ctr(i) = -1
      if (a_type(i) == ANIM_ALWAYS) then
        r = m_random()
        a_next(i) = bcnt + 1 + mod(r, a_period(i))
      else
        a_next(i) = bcnt + 1
      end if
    end do
  end subroutine init_animated_back

  subroutine update_animated_back()
    integer(int32) :: i
    if (gamemode == GM_COMMERCIAL .or. wminfo%epsd > 2) return
    do i = 1, na
      if (bcnt == a_next(i)) then
        if (a_type(i) == ANIM_ALWAYS) then
          a_ctr(i) = a_ctr(i) + 1
          if (a_ctr(i) >= a_np(i)) a_ctr(i) = 0
          a_next(i) = bcnt + a_period(i)
        else
          if (.not. (wstate == ST_STATCOUNT .and. i == 8) .and. wminfo%next == a_data1(i)) then
            a_ctr(i) = a_ctr(i) + 1
            if (a_ctr(i) == a_np(i)) a_ctr(i) = a_ctr(i) - 1
            a_next(i) = bcnt + a_period(i)
          end if
        end if
      end if
    end do
  end subroutine update_animated_back

  ! ---------------------------------------------------------------------- phases
  subroutine init_no_state()
    wstate = ST_NOSTATE
    acceleratestage = .false.
    cnt_pause = 10
  end subroutine init_no_state

  subroutine init_show_next_loc()
    wstate = ST_SHOWNEXTLOC
    acceleratestage = .false.
    cnt_pause = 140
    call init_animated_back()
  end subroutine init_show_next_loc

  subroutine next_phase()
    if (gamemode == GM_COMMERCIAL) then
      call init_no_state()
    else
      call init_show_next_loc()
    end if
  end subroutine next_phase

  subroutine init_stats()
    integer(int32) :: i
    wstate = ST_STATCOUNT
    acceleratestage = .false.
    if (deathmatch /= 0) then
      dm_state = 1
      cnt_pause = 35
      dm_frags = 0
      dm_totals = 0
    else if (netgame) then
      ng_state = 1
      cnt_pause = 35
      do i = 0, MAXPLAYERS - 1
        if (.not. wminfo%plyr(i)%in) cycle
        cnt_kills(i) = 0; cnt_items(i) = 0; cnt_secret(i) = 0; cnt_frags(i) = 0
        dofrags = dofrags + frag_sum(i)
      end do
      dofrags = merge(1, 0, dofrags /= 0)
    else
      sp_state = 1
      cnt_kills(0) = -1; cnt_items(0) = -1; cnt_secret(0) = -1
      cnt_time = -1; cnt_par = -1
      cnt_pause = 35
    end if
    call init_animated_back()
  end subroutine init_stats

  module procedure wi_start
    gamestate = GS_INTERMISSION
    viewactive = .false.
    automapactive = .false.
    acceleratestage = .false.
    bcnt = 0
    me = wminfo%pnum
    maxk = max(1, wminfo%maxkills)
    maxi = max(1, wminfo%maxitems)
    maxs = max(1, wminfo%maxsecret)
    call load_animations()
    call init_stats()
  end procedure wi_start

  subroutine check_for_accelerate()
    integer(int32) :: i
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_ATTACK) /= 0) then
        if (.not. players(i)%attackdown) acceleratestage = .true.
        players(i)%attackdown = .true.
      else
        players(i)%attackdown = .false.
      end if
      if (iand(players(i)%cmd%buttons, BT_USE) /= 0) then
        if (.not. players(i)%usedown) acceleratestage = .true.
        players(i)%usedown = .true.
      else
        players(i)%usedown = .false.
      end if
    end do
  end subroutine check_for_accelerate

  subroutine goals_single(k, it, sc, tm, pr)
    integer(int32), intent(out) :: k, it, sc, tm, pr
    k = (wminfo%plyr(me)%skills * 100) / maxk
    it = (wminfo%plyr(me)%sitems * 100) / maxi
    sc = (wminfo%plyr(me)%ssecret * 100) / maxs
    tm = wminfo%plyr(me)%stime / TICRATE
    pr = wminfo%partime / TICRATE
  end subroutine goals_single

  subroutine update_stats()
    integer(int32) :: gk, gi, gs, gt, gp
    call update_animated_back()
    call goals_single(gk, gi, gs, gt, gp)
    if (acceleratestage .and. sp_state /= 10) then
      acceleratestage = .false.
      cnt_kills(0) = gk; cnt_items(0) = gi; cnt_secret(0) = gs
      cnt_time = gt; cnt_par = gp
      call s_startsound(0, SFX_BAREXP)
      sp_state = 10
    end if
    select case (sp_state)
    case (2)
      cnt_kills(0) = cnt_kills(0) + 2
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      if (cnt_kills(0) >= gk) then
        cnt_kills(0) = gk
        call s_startsound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    case (4)
      cnt_items(0) = cnt_items(0) + 2
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      if (cnt_items(0) >= gi) then
        cnt_items(0) = gi
        call s_startsound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    case (6)
      cnt_secret(0) = cnt_secret(0) + 2
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      if (cnt_secret(0) >= gs) then
        cnt_secret(0) = gs
        call s_startsound(0, SFX_BAREXP)
        sp_state = sp_state + 1
      end if
    case (8)
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      cnt_time = cnt_time + 3
      if (cnt_time >= gt) cnt_time = gt
      cnt_par = cnt_par + 3
      if (cnt_par >= gp) then
        cnt_par = gp
        if (cnt_time >= gt) then
          call s_startsound(0, SFX_BAREXP)
          sp_state = sp_state + 1
        end if
      end if
    case (10)
      if (acceleratestage) then
        call s_startsound(0, SFX_SGCOCK)
        call next_phase()
      end if
    case default
      if (iand(sp_state, 1) /= 0) then
        cnt_pause = cnt_pause - 1
        if (cnt_pause == 0) then
          sp_state = sp_state + 1
          cnt_pause = 35
        end if
      end if
    end select
  end subroutine update_stats

  subroutine update_netgame_stats()
    integer(int32) :: i, goal, fsum
    logical :: still
    call update_animated_back()
    if (acceleratestage .and. ng_state /= 10) then
      acceleratestage = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        cnt_kills(i) = (wminfo%plyr(i)%skills * 100) / maxk
        cnt_items(i) = (wminfo%plyr(i)%sitems * 100) / maxi
        cnt_secret(i) = (wminfo%plyr(i)%ssecret * 100) / maxs
        if (dofrags /= 0) cnt_frags(i) = frag_sum(i)
      end do
      call s_startsound(0, SFX_BAREXP)
      ng_state = 10
    end if
    select case (ng_state)
    case (2, 4, 6)
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      still = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        select case (ng_state)
        case (2)
          cnt_kills(i) = cnt_kills(i) + 2
          goal = (wminfo%plyr(i)%skills * 100) / maxk
          if (cnt_kills(i) >= goal) then
            cnt_kills(i) = goal
          else
            still = .true.
          end if
        case (4)
          cnt_items(i) = cnt_items(i) + 2
          goal = (wminfo%plyr(i)%sitems * 100) / maxi
          if (cnt_items(i) >= goal) then
            cnt_items(i) = goal
          else
            still = .true.
          end if
        case default
          cnt_secret(i) = cnt_secret(i) + 2
          goal = (wminfo%plyr(i)%ssecret * 100) / maxs
          if (cnt_secret(i) >= goal) then
            cnt_secret(i) = goal
          else
            still = .true.
          end if
        end select
      end do
      if (.not. still) then
        call s_startsound(0, SFX_BAREXP)
        if (ng_state == 6) then
          ng_state = ng_state + 1 + 2 * merge(0, 1, dofrags /= 0)
        else
          ng_state = ng_state + 1
        end if
      end if
    case (8)
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      still = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        cnt_frags(i) = cnt_frags(i) + 1
        fsum = frag_sum(i)
        if (cnt_frags(i) >= fsum) then
          cnt_frags(i) = fsum
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call s_startsound(0, SFX_PLDETH)
        ng_state = ng_state + 1
      end if
    case (10)
      if (acceleratestage) then
        call s_startsound(0, SFX_SGCOCK)
        call next_phase()
      end if
    case default
      if (iand(ng_state, 1) /= 0) then
        cnt_pause = cnt_pause - 1
        if (cnt_pause == 0) then
          ng_state = ng_state + 1
          cnt_pause = 35
        end if
      end if
    end select
  end subroutine update_netgame_stats

  subroutine update_deathmatch_stats()
    integer(int32) :: i, j
    logical :: still
    call update_animated_back()
    if (acceleratestage .and. dm_state /= 4) then
      acceleratestage = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        do j = 0, MAXPLAYERS - 1
          if (playeringame(j)) dm_frags(i, j) = wminfo%plyr(i)%frags(j)
        end do
        dm_totals(i) = frag_sum(i)
      end do
      call s_startsound(0, SFX_BAREXP)
      dm_state = 4
    end if
    select case (dm_state)
    case (2)
      if (iand(bcnt, 3) == 0) call s_startsound(0, SFX_PISTOL)
      still = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        do j = 0, MAXPLAYERS - 1
          if (playeringame(j) .and. dm_frags(i, j) /= wminfo%plyr(i)%frags(j)) then
            if (wminfo%plyr(i)%frags(j) < 0) then
              dm_frags(i, j) = dm_frags(i, j) - 1
            else
              dm_frags(i, j) = dm_frags(i, j) + 1
            end if
            dm_frags(i, j) = max(-99, min(99, dm_frags(i, j)))
            still = .true.
          end if
        end do
        dm_totals(i) = max(-99, min(99, frag_sum(i)))
      end do
      if (.not. still) then
        call s_startsound(0, SFX_BAREXP)
        dm_state = dm_state + 1
      end if
    case (4)
      if (acceleratestage) then
        call s_startsound(0, SFX_SLOP)
        call next_phase()
      end if
    case default
      if (iand(dm_state, 1) /= 0) then
        cnt_pause = cnt_pause - 1
        if (cnt_pause == 0) then
          dm_state = dm_state + 1
          cnt_pause = 35
        end if
      end if
    end select
  end subroutine update_deathmatch_stats

  module procedure wi_ticker
    bcnt = bcnt + 1
    if (bcnt == 1) then
      if (gamemode == GM_COMMERCIAL) then
        call s_changemusic(MUS_DM2INT, .true.)
      else
        call s_changemusic(MUS_INTER, .true.)
      end if
    end if
    call check_for_accelerate()
    select case (wstate)
    case (ST_STATCOUNT)
      if (deathmatch /= 0) then
        call update_deathmatch_stats()
      else if (netgame) then
        call update_netgame_stats()
      else
        call update_stats()
      end if
    case (ST_SHOWNEXTLOC)
      call update_animated_back()
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0 .or. acceleratestage) then
        call init_no_state()
      else
        snl_pointeron = iand(cnt_pause, 31) < 20
      end if
    case default
      call update_animated_back()
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) gameaction = GA_WORLDDONE
    end select
  end procedure wi_ticker

  ! ---------------------------------------------------------------------- drawing
  subroutine draw_stats()
    integer(int32) :: lh, dummy
    lh = (3 * ui_ph('WINUM0')) / 2
    call draw_background()
    call draw_animated_back()
    call draw_lf()
    call ui_dp(50, 50, 'WIOSTK')
    call draw_percent(320 - 50, 50, cnt_kills(0))
    call ui_dp(50, 50 + lh, 'WIOSTI')
    call draw_percent(320 - 50, 50 + lh, cnt_items(0))
    call ui_dp(50, 50 + 2 * lh, 'WISCRT2')
    call draw_percent(320 - 50, 50 + 2 * lh, cnt_secret(0))
    call ui_dp(16, 168, 'WITIME')
    call draw_time(160 - 16, 168, cnt_time)
    if (wminfo%epsd < 3) then
      call ui_dp(160 + 16, 168, 'WIPAR')
      call draw_time(320 - 16, 168, cnt_par)
    end if
    dummy = 0
  end subroutine draw_stats

  subroutine draw_netgame_stats()
    integer(int32) :: x, y, i, pw, statsx, dummy
    character(len=8) :: nm
    statsx = 32 + ui_pw('STFST01') / 2
    if (dofrags == 0) statsx = statsx + 32
    call draw_background()
    call draw_animated_back()
    call draw_lf()
    call ui_dp(statsx + 64 - ui_pw('WIOSTK'), 50, 'WIOSTK')
    if (ui_has('WIOBJ')) then
      call ui_dp(statsx + 128 - ui_pw('WIOBJ'), 50, 'WIOBJ')
    else
      call ui_dp(statsx + 128 - ui_pw('WIOSTI'), 50, 'WIOSTI')
    end if
    call ui_dp(statsx + 192 - ui_pw('WIOSTS'), 50, 'WIOSTS')
    if (dofrags /= 0) call ui_dp(statsx + 256 - ui_pw('WIFRGS'), 50, 'WIFRGS')
    y = 50 + ui_ph('WIOSTK')
    pw = ui_pw('WIPCNT')
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      x = statsx
      nm = 'STPB' // ui_i1(i)
      call ui_dp(x - ui_pw(nm), y, nm)
      if (i == me) call ui_dp(x - ui_pw(nm), y, 'STFST01')
      x = x + 64
      call draw_percent(x - pw, y + 10, cnt_kills(i))
      x = x + 64
      call draw_percent(x - pw, y + 10, cnt_items(i))
      x = x + 64
      call draw_percent(x - pw, y + 10, cnt_secret(i))
      x = x + 64
      if (dofrags /= 0) dummy = draw_num(x, y + 10, cnt_frags(i), -1)
      y = y + 33
    end do
  end subroutine draw_netgame_stats

  subroutine draw_deathmatch_stats()
    integer(int32) :: i, j, x, y, w, dummy
    character(len=8) :: nm
    call draw_background()
    call draw_animated_back()
    call draw_lf()
    call ui_dp(269 - ui_pw('WIMSTT') / 2, 45, 'WIMSTT')
    call ui_dp(10, 100, 'WIKILRS')
    call ui_dp(5, 50, 'WIVCTMS')
    x = 42 + 40
    y = 68
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i)) then
        nm = 'STPB' // ui_i1(i)
        call ui_dp(x - ui_pw(nm) / 2, 68 - 33, nm)
        call ui_dp(42 - ui_pw(nm) / 2, y, nm)
        if (i == me) then
          call ui_dp(x - ui_pw(nm) / 2, 68 - 33, 'STFDEAD0')
          call ui_dp(42 - ui_pw(nm) / 2, y, 'STFST01')
        end if
      end if
      x = x + 40
      y = y + 33
    end do
    y = 68 + 10
    w = ui_pw('WINUM0')
    do i = 0, MAXPLAYERS - 1
      x = 42 + 40
      if (playeringame(i)) then
        do j = 0, MAXPLAYERS - 1
          if (playeringame(j)) dummy = draw_num(x + w, y, dm_frags(i, j), 2)
          x = x + 40
        end do
        dummy = draw_num(269 + w, y, dm_totals(i), 2)
      end if
      y = y + 33
    end do
  end subroutine draw_deathmatch_stats

  subroutine draw_show_next_loc()
    integer(int32) :: i, last
    call draw_background()
    call draw_animated_back()
    if (gamemode /= GM_COMMERCIAL) then
      if (wminfo%epsd > 2) then
        call draw_el()
        return
      end if
      if (wminfo%last == 8) then
        last = wminfo%next - 1
      else
        last = wminfo%last
      end if
      do i = 0, last
        call draw_on_lnode(i, 'WISPLAT')
      end do
      if (wminfo%didsecret) call draw_on_lnode(8, 'WISPLAT')
      if (snl_pointeron) call draw_on_lnode(wminfo%next, 'WIURH0', 'WIURH1')
    end if
    if (gamemode /= GM_COMMERCIAL .or. wminfo%next /= 30) call draw_el()
  end subroutine draw_show_next_loc

  module procedure wi_drawer
    select case (wstate)
    case (ST_STATCOUNT)
      if (deathmatch /= 0) then
        call draw_deathmatch_stats()
      else if (netgame) then
        call draw_netgame_stats()
      else
        call draw_stats()
      end if
    case (ST_SHOWNEXTLOC)
      call draw_show_next_loc()
    case default
      snl_pointeron = .true.
      call draw_show_next_loc()
    end select
  end procedure wi_drawer

end submodule wi_stuff
