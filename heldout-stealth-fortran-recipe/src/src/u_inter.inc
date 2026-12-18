! ---------------------------------------------------------------------------------------------
! Intermission (chapter 10 §5). Reads wminfo (epsd and last/next are counted from 0).
! ---------------------------------------------------------------------------------------------

  subroutine WI_Init()
    integer :: i
    integer, parameter :: x0(0:9) = [224, 184, 112, 72, 88, 64, 192, 136, 80, 64]
    integer, parameter :: y0(0:9) = [104, 160, 136, 112, 96, 48, 40, 16, 16, 24]
    integer, parameter :: x2(0:5) = [104, 40, 160, 104, 120, 40]
    integer, parameter :: y2(0:5) = [168, 136, 96, 80, 32, 0]
    ! types: 0 always, 2 level
    do i = 0, 9
      an_type(i, 0) = 0; an_period(i, 0) = 11; an_nanims(i, 0) = 3
      an_x(i, 0) = x0(i); an_y(i, 0) = y0(i)
    end do
    do i = 0, 8
      an_type(i, 1) = 2; an_period(i, 1) = 11; an_nanims(i, 1) = 1
      an_x(i, 1) = 128; an_y(i, 1) = 136; an_data1(i, 1) = i + 1
    end do
    an_nanims(7, 1) = 3; an_x(7, 1) = 192; an_y(7, 1) = 144; an_data1(7, 1) = 8
    an_data1(8, 1) = 8
    do i = 0, 5
      an_type(i, 2) = 0; an_period(i, 2) = 11; an_nanims(i, 2) = 3
      an_x(i, 2) = x2(i); an_y(i, 2) = y2(i)
    end do
    an_period(5, 2) = 8
  end subroutine

  subroutine WI_loadAnims()
    integer :: j, i
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL .or. wi_epsd > 2) return
    do j = 0, an_n(wi_epsd) - 1
      do i = 0, an_nanims(j, wi_epsd) - 1
        if (wi_epsd /= 1 .or. j /= 8) then
          write(nm, '(a,i1,i2.2,i2.2)') 'WIA', wi_epsd, j, i
          an_lump(i, j, wi_epsd) = glump(nm)
        else
          an_lump(i, j, wi_epsd) = an_lump(i, 4, wi_epsd)
        end if
      end do
    end do
  end subroutine

  subroutine WI_initAnimatedBack()
    integer :: i
    if (gamemode == GM_COMMERCIAL .or. wi_epsd > 2) return
    do i = 0, an_n(wi_epsd) - 1
      an_ctr(i, wi_epsd) = -1
      if (an_type(i, wi_epsd) == 0) then
        an_nexttic(i, wi_epsd) = wi_bcnt + 1 + mod(M_Random(), an_period(i, wi_epsd))
      else
        an_nexttic(i, wi_epsd) = wi_bcnt + 1
      end if
    end do
  end subroutine

  subroutine WI_updateAnimatedBack()
    integer :: i, e
    if (gamemode == GM_COMMERCIAL .or. wi_epsd > 2) return
    e = wi_epsd
    do i = 0, an_n(e) - 1
      if (wi_bcnt == an_nexttic(i, e)) then
        if (an_type(i, e) == 0) then
          an_ctr(i, e) = an_ctr(i, e) + 1
          if (an_ctr(i, e) >= an_nanims(i, e)) an_ctr(i, e) = 0
          an_nexttic(i, e) = wi_bcnt + an_period(i, e)
        else
          if (.not. (wi_state == WI_STATCOUNT .and. i == 7) .and. wminfo%next == an_data1(i, e)) then
            an_ctr(i, e) = an_ctr(i, e) + 1
            if (an_ctr(i, e) == an_nanims(i, e)) an_ctr(i, e) = an_ctr(i, e) - 1
            an_nexttic(i, e) = wi_bcnt + an_period(i, e)
          end if
        end if
      end if
    end do
  end subroutine

  subroutine WI_drawAnimatedBack()
    integer :: i, e
    if (gamemode == GM_COMMERCIAL .or. wi_epsd > 2) return
    e = wi_epsd
    do i = 0, an_n(e) - 1
      if (an_ctr(i, e) >= 0) call V_DrawPatch(an_x(i, e), an_y(i, e), an_lump(an_ctr(i, e), i, e), .false.)
    end do
  end subroutine

  ! lump of a map name graphic (map counted from 0)
  integer function wi_lname(m)
    integer, intent(in) :: m
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL) then
      write(nm, '(a,i2.2)') 'CWILV', m
    else
      write(nm, '(a,i1,i1)') 'WILV', wi_epsd, m
    end if
    wi_lname = glump(nm)
  end function

  integer function WI_fragSum(p)
    integer, intent(in) :: p
    integer :: i
    WI_fragSum = 0
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i) .and. i /= p) WI_fragSum = WI_fragSum + wminfo%plyr(p)%frags(i)
    end do
    WI_fragSum = WI_fragSum - wminfo%plyr(p)%frags(p)
  end function

  subroutine WI_Start()
    integer :: i, j
    wi_accel = 0
    wi_cnt = 0
    wi_bcnt = 0
    wi_me = wminfo%pnum
    wi_maxitems = wminfo%maxitems; if (wi_maxitems == 0) wi_maxitems = 1
    wi_maxsecret = wminfo%maxsecret; if (wi_maxsecret == 0) wi_maxsecret = 1
    wi_maxkills = wminfo%maxkills; if (wi_maxkills == 0) wi_maxkills = 1
    wi_epsd = wminfo%epsd
    if (gamemode /= GM_RETAIL .and. wi_epsd > 2) wi_epsd = wi_epsd - 3
    am_hides_view = .true.
    st_palette = -1
    call WI_loadAnims()
    if (deathmatch /= 0) then
      wi_state = WI_STATCOUNT
      wi_accel = 0
      dm_state = 1
      cnt_pause = TICRATE
      do i = 0, MAXPLAYERS - 1
        if (playeringame(i)) then
          do j = 0, MAXPLAYERS - 1
            if (playeringame(j)) dm_frags(i, j) = 0
          end do
          dm_totals(i) = 0
        end if
      end do
      call WI_initAnimatedBack()
    else if (netgame) then
      wi_state = WI_STATCOUNT
      wi_accel = 0
      ng_state = 1
      cnt_pause = TICRATE
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        cnt_kills(i) = 0; cnt_items(i) = 0; cnt_secret(i) = 0; cnt_frags(i) = 0
        wi_dofrags = wi_dofrags + WI_fragSum(i)
      end do
      if (wi_dofrags /= 0) wi_dofrags = 1
      call WI_initAnimatedBack()
    else
      wi_state = WI_STATCOUNT
      wi_accel = 0
      sp_state = 1
      cnt_kills(0) = -1; cnt_items(0) = -1; cnt_secret(0) = -1
      cnt_time = -1; cnt_par = -1
      cnt_pause = TICRATE
      call WI_initAnimatedBack()
    end if
  end subroutine

  subroutine WI_initShowNextLoc()
    wi_state = WI_SHOWNEXTLOC
    wi_accel = 0
    wi_cnt = 4 * TICRATE
    call WI_initAnimatedBack()
  end subroutine

  subroutine WI_initNoState()
    wi_state = WI_NOSTATE
    wi_accel = 0
    wi_cnt = 10
  end subroutine

  subroutine wi_next_phase()
    if (gamemode == GM_COMMERCIAL) then
      call WI_initNoState()
    else
      call WI_initShowNextLoc()
    end if
  end subroutine

  subroutine WI_updateStats()
    integer :: gk, gi, gs, gt, gp
    call WI_updateAnimatedBack()
    gk = (wminfo%plyr(wi_me)%skills * 100) / wi_maxkills
    gi = (wminfo%plyr(wi_me)%sitems * 100) / wi_maxitems
    gs = (wminfo%plyr(wi_me)%ssecret * 100) / wi_maxsecret
    gt = wminfo%plyr(wi_me)%stime / TICRATE
    gp = wminfo%partime / TICRATE
    if (wi_accel /= 0 .and. sp_state /= 10) then
      wi_accel = 0
      cnt_kills(0) = gk; cnt_items(0) = gi; cnt_secret(0) = gs
      cnt_time = gt; cnt_par = gp
      call S_StartSound(0, sfx_barexp)
      sp_state = 10
    end if
    if (sp_state == 2) then
      cnt_kills(0) = cnt_kills(0) + 2
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      if (cnt_kills(0) >= gk) then
        cnt_kills(0) = gk
        call S_StartSound(0, sfx_barexp)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 4) then
      cnt_items(0) = cnt_items(0) + 2
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      if (cnt_items(0) >= gi) then
        cnt_items(0) = gi
        call S_StartSound(0, sfx_barexp)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 6) then
      cnt_secret(0) = cnt_secret(0) + 2
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      if (cnt_secret(0) >= gs) then
        cnt_secret(0) = gs
        call S_StartSound(0, sfx_barexp)
        sp_state = sp_state + 1
      end if
    else if (sp_state == 8) then
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      cnt_time = cnt_time + 3
      if (cnt_time >= gt) cnt_time = gt
      cnt_par = cnt_par + 3
      if (cnt_par >= gp) then
        cnt_par = gp
        if (cnt_time >= gt) then
          call S_StartSound(0, sfx_barexp)
          sp_state = sp_state + 1
        end if
      end if
    else if (sp_state == 10) then
      if (wi_accel /= 0) then
        call S_StartSound(0, sfx_sgcock)
        call wi_next_phase()
      end if
    else if (iand(sp_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        sp_state = sp_state + 1
        cnt_pause = TICRATE
      end if
    end if
  end subroutine

  subroutine WI_updateNetgameStats()
    integer :: i, fsum, g
    logical :: still
    call WI_updateAnimatedBack()
    if (wi_accel /= 0 .and. ng_state /= 10) then
      wi_accel = 0
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        cnt_kills(i) = (wminfo%plyr(i)%skills * 100) / wi_maxkills
        cnt_items(i) = (wminfo%plyr(i)%sitems * 100) / wi_maxitems
        cnt_secret(i) = (wminfo%plyr(i)%ssecret * 100) / wi_maxsecret
        if (wi_dofrags /= 0) cnt_frags(i) = WI_fragSum(i)
      end do
      call S_StartSound(0, sfx_barexp)
      ng_state = 10
    end if
    if (ng_state == 2 .or. ng_state == 4 .or. ng_state == 6) then
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      still = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        select case (ng_state)
        case (2)
          g = (wminfo%plyr(i)%skills * 100) / wi_maxkills
          cnt_kills(i) = cnt_kills(i) + 2
          if (cnt_kills(i) >= g) then
            cnt_kills(i) = g
          else
            still = .true.
          end if
        case (4)
          g = (wminfo%plyr(i)%sitems * 100) / wi_maxitems
          cnt_items(i) = cnt_items(i) + 2
          if (cnt_items(i) >= g) then
            cnt_items(i) = g
          else
            still = .true.
          end if
        case (6)
          g = (wminfo%plyr(i)%ssecret * 100) / wi_maxsecret
          cnt_secret(i) = cnt_secret(i) + 2
          if (cnt_secret(i) >= g) then
            cnt_secret(i) = g
          else
            still = .true.
          end if
        end select
      end do
      if (.not. still) then
        call S_StartSound(0, sfx_barexp)
        if (ng_state == 6) then
          ng_state = ng_state + 1 + 2 * (1 - wi_dofrags)
        else
          ng_state = ng_state + 1
        end if
      end if
    else if (ng_state == 8) then
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
      still = .false.
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        cnt_frags(i) = cnt_frags(i) + 1
        fsum = WI_fragSum(i)
        if (cnt_frags(i) >= fsum) then
          cnt_frags(i) = fsum
        else
          still = .true.
        end if
      end do
      if (.not. still) then
        call S_StartSound(0, sfx_pldeth)
        ng_state = ng_state + 1
      end if
    else if (ng_state == 10) then
      if (wi_accel /= 0) then
        call S_StartSound(0, sfx_sgcock)
        call wi_next_phase()
      end if
    else if (iand(ng_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        ng_state = ng_state + 1
        cnt_pause = TICRATE
      end if
    end if
  end subroutine

  subroutine WI_updateDeathmatchStats()
    integer :: i, j
    logical :: still
    call WI_updateAnimatedBack()
    if (wi_accel /= 0 .and. dm_state /= 4) then
      wi_accel = 0
      do i = 0, MAXPLAYERS - 1
        if (playeringame(i)) then
          do j = 0, MAXPLAYERS - 1
            if (playeringame(j)) dm_frags(i, j) = wminfo%plyr(i)%frags(j)
          end do
          dm_totals(i) = WI_fragSum(i)
        end if
      end do
      call S_StartSound(0, sfx_barexp)
      dm_state = 4
    end if
    if (dm_state == 2) then
      if (iand(wi_bcnt, 3) == 0) call S_StartSound(0, sfx_pistol)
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
            if (dm_frags(i, j) > 99) dm_frags(i, j) = 99
            if (dm_frags(i, j) < -99) dm_frags(i, j) = -99
            still = .true.
          end if
        end do
        dm_totals(i) = WI_fragSum(i)
        if (dm_totals(i) > 99) dm_totals(i) = 99
        if (dm_totals(i) < -99) dm_totals(i) = -99
      end do
      if (.not. still) then
        call S_StartSound(0, sfx_barexp)
        dm_state = dm_state + 1
      end if
    else if (dm_state == 4) then
      if (wi_accel /= 0) then
        call S_StartSound(0, sfx_slop)
        call wi_next_phase()
      end if
    else if (iand(dm_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        dm_state = dm_state + 1
        cnt_pause = TICRATE
      end if
    end if
  end subroutine

  subroutine WI_checkForAccelerate()
    integer :: i
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_ATTACK) /= 0) then
        if (.not. players(i)%attackdown) wi_accel = 1
        players(i)%attackdown = .true.
      else
        players(i)%attackdown = .false.
      end if
      if (iand(players(i)%cmd%buttons, BT_USE) /= 0) then
        if (.not. players(i)%usedown) wi_accel = 1
        players(i)%usedown = .true.
      else
        players(i)%usedown = .false.
      end if
    end do
  end subroutine

  ! once per tic of the intermission
  subroutine WI_Ticker()
    wi_bcnt = wi_bcnt + 1
    if (wi_bcnt == 1) then
      if (gamemode == GM_COMMERCIAL) then
        call S_ChangeMusic(S_MusicNum('dm2int'), .true.)
      else
        call S_ChangeMusic(S_MusicNum('inter'), .true.)
      end if
    end if
    call WI_checkForAccelerate()
    select case (wi_state)
    case (WI_STATCOUNT)
      if (deathmatch /= 0) then
        call WI_updateDeathmatchStats()
      else if (netgame) then
        call WI_updateNetgameStats()
      else
        call WI_updateStats()
      end if
    case (WI_SHOWNEXTLOC)
      call WI_updateAnimatedBack()
      wi_cnt = wi_cnt - 1
      if (wi_cnt == 0 .or. wi_accel /= 0) then
        call WI_initNoState()
      else
        snl_pointeron = iand(wi_cnt, 31) < 20
      end if
    case (WI_NOSTATE)
      call WI_updateAnimatedBack()
      wi_cnt = wi_cnt - 1
      if (wi_cnt == 0) req_worlddone = .true.
    end select
  end subroutine

  ! ---- drawing ----
  ! number right-aligned at x; digits < 0: as many as needed. Returns the new x.
  integer function WI_drawNum(x0, y, n0, digits0) result(x)
    integer, intent(in) :: x0, y, n0, digits0
    integer :: fw, n, digits, temp, l
    logical :: neg
    x = x0
    l = glump('WINUM0')
    fw = pwidth(l)
    n = n0
    digits = digits0
    if (digits < 0) then
      if (n == 0) then
        digits = 1
      else
        digits = 0
        temp = n
        do while (temp /= 0)
          temp = temp / 10
          digits = digits + 1
        end do
      end if
    end if
    neg = n < 0
    if (neg) n = -n
    if (n == 1994) return
    do while (digits > 0)
      digits = digits - 1
      x = x - fw
      call V_DrawPatch(x, y, wi_numlump(mod(n, 10)), .false.)
      n = n / 10
    end do
    if (neg) then
      l = W_CheckNumForName('WIMINUS')
      x = x - 8
      if (l >= 0) call V_DrawPatch(x, y, l, .false.)
    end if
  end function

  integer function wi_numlump(d)
    integer, intent(in) :: d
    character(len=8) :: nm
    write(nm, '(a,i1)') 'WINUM', d
    wi_numlump = glump(nm)
  end function

  subroutine WI_drawPercent(x, y, p)
    integer, intent(in) :: x, y, p
    integer :: r
    if (p < 0) return
    call V_DrawPatchName(x, y, 'WIPCNT')
    r = WI_drawNum(x, y, p, -1)
  end subroutine

  subroutine WI_drawTime(x0, y, t)
    integer, intent(in) :: x0, y, t
    integer :: x, dv, n, lc
    if (t < 0) return
    x = x0
    if (t <= 61 * 59) then
      lc = glump('WICOLON')
      dv = 1
      do
        n = mod(t / dv, 60)
        x = WI_drawNum(x, y, n, 2) - pwidth(lc)
        dv = dv * 60
        if (dv == 60 .or. t / dv /= 0) call V_DrawPatch(x, y, lc, .false.)
        if (t / dv == 0) exit
      end do
    else
      lc = glump('WISUCKS')
      call V_DrawPatch(x - pwidth(lc), y, lc, .false.)
    end if
  end subroutine

  subroutine WI_slamBackground()
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL) then
      nm = 'INTERPIC'
    else
      write(nm, '(a,i1)') 'WIMAP', wi_epsd
      if (gamemode == GM_RETAIL .and. wi_epsd == 3) nm = 'INTERPIC'
    end if
    call V_DrawPatchName(0, 0, trim(nm))
  end subroutine

  ! "finished"
  subroutine WI_drawLF()
    integer :: y, ln, lf
    y = 2
    lf = glump('WIF')
    if (gamemode /= GM_COMMERCIAL .or. wminfo%last < 32) then
      ln = wi_lname(wminfo%last)
      call V_DrawPatch((320 - pwidth(ln)) / 2, y, ln, .false.)
      y = y + (5 * pheight(ln)) / 4
      call V_DrawPatch((320 - pwidth(lf)) / 2, y, lf, .false.)
    else if (wminfo%last == 32) then
      call V_DrawPatch((320 - pwidth(lf)) / 2, y, lf, .false.)
    else
      call I_Error('WI_drawLF: Bad map number')
    end if
  end subroutine

  ! "entering"
  subroutine WI_drawEL()
    integer :: y, ln, le
    y = 2
    le = glump('WIENTER')
    call V_DrawPatch((320 - pwidth(le)) / 2, y, le, .false.)
    ln = wi_lname(wminfo%next)
    y = y + (5 * pheight(ln)) / 4
    call V_DrawPatch((320 - pwidth(ln)) / 2, y, ln, .false.)
  end subroutine

  subroutine WI_drawOnLnode(n, lmp, nl)
    integer, intent(in) :: n, nl
    integer, intent(in) :: lmp(nl)
    integer, parameter :: lx(0:8, 0:2) = reshape([185, 148, 69, 209, 116, 166, 71, 135, 71, &
         254, 97, 188, 128, 214, 133, 208, 148, 235, 156, 48, 174, 265, 130, 279, 198, 140, 281], [9, 3])
    integer, parameter :: ly(0:8, 0:2) = reshape([164, 143, 122, 102, 89, 55, 56, 29, 24, &
         25, 50, 64, 78, 92, 130, 136, 140, 158, 168, 154, 95, 75, 48, 23, 48, 25, 136], [9, 3])
    integer :: i, left, top, right, bottom, x, y
    x = lx(n, wi_epsd); y = ly(n, wi_epsd)
    do i = 1, nl
      left = x - pleft(lmp(i))
      top = y - ptop(lmp(i))
      right = left + pwidth(lmp(i))
      bottom = top + pheight(lmp(i))
      if (left >= 0 .and. right < 320 .and. top >= 0 .and. bottom < 200) then
        call V_DrawPatch(x, y, lmp(i), .false.)
        return
      end if
    end do
  end subroutine

  subroutine WI_drawShowNextLoc()
    integer :: i, last
    integer :: splat(1), yah(2)
    call WI_slamBackground()
    call WI_drawAnimatedBack()
    if (gamemode /= GM_COMMERCIAL) then
      if (wi_epsd > 2) then
        call WI_drawEL()
        return
      end if
      splat(1) = glump('WISPLAT')
      yah(1) = glump('WIURH0'); yah(2) = glump('WIURH1')
      if (wminfo%last == 8) then
        last = wminfo%next - 1
      else
        last = wminfo%last
      end if
      do i = 0, last
        call WI_drawOnLnode(i, splat, 1)
      end do
      if (wminfo%didsecret) call WI_drawOnLnode(8, splat, 1)
      if (snl_pointeron) call WI_drawOnLnode(wminfo%next, yah, 2)
    end if
    if (gamemode /= GM_COMMERCIAL .or. wminfo%next /= 30) call WI_drawEL()
  end subroutine

  subroutine WI_drawStats()
    integer :: lh
    lh = (3 * pheight(glump('WINUM0'))) / 2
    call WI_slamBackground()
    call WI_drawAnimatedBack()
    call WI_drawLF()
    call V_DrawPatchName(50, 50, 'WIOSTK')
    call WI_drawPercent(320 - 50, 50, cnt_kills(0))
    call V_DrawPatchName(50, 50 + lh, 'WIOSTI')
    call WI_drawPercent(320 - 50, 50 + lh, cnt_items(0))
    call V_DrawPatchName(50, 50 + 2 * lh, 'WISCRT2')
    call WI_drawPercent(320 - 50, 50 + 2 * lh, cnt_secret(0))
    call V_DrawPatchName(16, 168, 'WITIME')
    call WI_drawTime(320 / 2 - 16, 168, cnt_time)
    if (wi_epsd < 3) then
      call V_DrawPatchName(320 / 2 + 16, 168, 'WIPAR')
      call WI_drawTime(320 - 16, 168, cnt_par)
    end if
  end subroutine

  subroutine WI_drawNetgameStats()
    integer :: pwid, i, x, y, statsx, lk, li, ls, lfr, lstar, lp, r
    character(len=8) :: nm
    pwid = pwidth(glump('WIPCNT'))
    lstar = glump('STFST01')
    statsx = 32 + pwidth(lstar) / 2
    if (wi_dofrags == 0) statsx = statsx + 32
    call WI_slamBackground()
    call WI_drawAnimatedBack()
    call WI_drawLF()
    lk = glump('WIOSTK')
    li = W_CheckNumForName('WIOBJ')
    if (li < 0) li = glump('WIOSTI')
    ls = glump('WIOSTS')
    lfr = glump('WIFRGS')
    call V_DrawPatch(statsx + 64 - pwidth(lk), 50, lk, .false.)
    call V_DrawPatch(statsx + 128 - pwidth(li), 50, li, .false.)
    call V_DrawPatch(statsx + 192 - pwidth(ls), 50, ls, .false.)
    if (wi_dofrags /= 0) call V_DrawPatch(statsx + 256 - pwidth(lfr), 50, lfr, .false.)
    y = 50 + pheight(lk)
    do i = 0, MAXPLAYERS - 1
      if (.not. playeringame(i)) cycle
      x = statsx
      write(nm, '(a,i1)') 'STPB', i
      lp = glump(nm)
      call V_DrawPatch(x - pwidth(lp), y, lp, .false.)
      if (i == wi_me) call V_DrawPatch(x - pwidth(lp), y, lstar, .false.)
      x = x + 64
      call WI_drawPercent(x - pwid, y + 10, cnt_kills(i)); x = x + 64
      call WI_drawPercent(x - pwid, y + 10, cnt_items(i)); x = x + 64
      call WI_drawPercent(x - pwid, y + 10, cnt_secret(i)); x = x + 64
      if (wi_dofrags /= 0) r = WI_drawNum(x, y + 10, cnt_frags(i), -1)
      y = y + 33
    end do
  end subroutine

  subroutine WI_drawDeathmatchStats()
    integer :: i, j, x, y, w, lt, lp, r
    character(len=8) :: nm
    call WI_slamBackground()
    call WI_drawAnimatedBack()
    call WI_drawLF()
    lt = glump('WIMSTT')
    call V_DrawPatch(269 - pwidth(lt) / 2, 68 - 33 + 10, lt, .false.)
    call V_DrawPatchName(10, 100, 'WIKILRS')
    call V_DrawPatchName(5, 50, 'WIVCTMS')
    x = 42 + 40; y = 68
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i)) then
        write(nm, '(a,i1)') 'STPB', i
        lp = glump(nm)
        call V_DrawPatch(x - pwidth(lp) / 2, 68 - 33, lp, .false.)
        call V_DrawPatch(42 - pwidth(lp) / 2, y, lp, .false.)
        if (i == wi_me) then
          call V_DrawPatch(x - pwidth(lp) / 2, 68 - 33, glump('STFDEAD0'), .false.)
          call V_DrawPatch(42 - pwidth(lp) / 2, y, glump('STFST01'), .false.)
        end if
      end if
      x = x + 40; y = y + 33
    end do
    y = 68 + 10
    w = pwidth(glump('WINUM0'))
    do i = 0, MAXPLAYERS - 1
      x = 42 + 40
      if (playeringame(i)) then
        do j = 0, MAXPLAYERS - 1
          if (playeringame(j)) r = WI_drawNum(x + w, y, dm_frags(i, j), 2)
          x = x + 40
        end do
        r = WI_drawNum(269 + w, y, dm_totals(i), 2)
      end if
      y = y + 33
    end do
  end subroutine

  subroutine WI_Drawer()
    select case (wi_state)
    case (WI_STATCOUNT)
      if (deathmatch /= 0) then
        call WI_drawDeathmatchStats()
      else if (netgame) then
        call WI_drawNetgameStats()
      else
        call WI_drawStats()
      end if
    case (WI_SHOWNEXTLOC)
      call WI_drawShowNextLoc()
    case (WI_NOSTATE)
      snl_pointeron = .true.
      call WI_drawShowNextLoc()
    end select
  end subroutine
