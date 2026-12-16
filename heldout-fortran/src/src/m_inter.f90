! Intermission, finale and title pages (spec chapter 10 §10.5-§10.7)
module m_inter
  use m_video
  use m_state
  use m_strings
  use m_rdata
  use m_sound
  implicit none
  integer, parameter :: StatCount=0, ShowNextLoc=1, NoState=2
  logical, save :: wi_finished=.false.
  integer, save :: wi_state=StatCount, accel=0, cnt=0, bcnt=0, me=0, sp_state=0, ng_state=0, dm_state=0, cnt_pause=0
  integer, save :: cnt_k(0:3)=0, cnt_i(0:3)=0, cnt_s(0:3)=0, cnt_f(0:3)=0, cnt_time=0, cnt_par=0, dofrags=0
  integer, save :: dm_frags(0:3,0:3)=0, dm_totals(0:3)=0
  logical, save :: snl_on=.false.
  integer, save :: a_ctr(0:9)=-1, a_next(0:9)=0
  integer, parameter :: a_n(0:2) = [10, 9, 6]
  integer, parameter :: lnx(0:8,0:2) = reshape([185,148,69,209,116,166,71,135,71, 254,97,188,128,214,133,208,148,235, &
    156,48,174,265,130,279,198,140,281], [9,3])
  integer, parameter :: lny(0:8,0:2) = reshape([164,143,122,102,89,55,56,29,24, 25,50,64,78,92,130,136,140,158, &
    168,154,95,75,48,23,48,25,136], [9,3])
  integer, parameter :: ax(0:9,0:2) = reshape([224,184,112,72,88,64,192,136,80,64, 128,128,128,128,128,128,128,192,128,0, &
    104,40,160,104,120,40,0,0,0,0], [10,3])
  integer, parameter :: ay(0:9,0:2) = reshape([104,160,136,112,96,48,40,16,16,24, 136,136,136,136,136,136,136,144,136,0, &
    168,136,96,80,32,0,0,0,0,0], [10,3])
  ! ---- finale ----
  integer, save :: finalestage=0, finalecount=0, finale_text=0, finale_flat=0, bunny_laststage=0
  integer, save :: castnum=0, caststate=0, casttics=0, castframes=0, castonmelee=0
  logical, save :: castdeath=.false., castattacking=.false.
  integer, parameter :: casttype(0:16) = [MT_POSSESSED, MT_SHOTGUY, MT_CHAINGUY, MT_TROOP, MT_SERGEANT, MT_SKULL, MT_HEAD, &
    MT_KNIGHT, MT_BRUISER, MT_BABY, MT_PAIN, MT_UNDEAD, MT_FATSO, MT_VILE, MT_SPIDER, MT_CYBORG, MT_PLAYER]
  ! ---- title pages ----
  integer, save :: demosequence=-1, pagetic=0
  character(len=8), save :: pagename='TITLEPIC'
contains
  ! ======== intermission ========
  subroutine WI_Start()
    integer :: i
    accel = 0; cnt = 0; bcnt = 0; me = wminfo%pnum
    if (wminfo%maxkills == 0) wminfo%maxkills = 1
    if (wminfo%maxitems == 0) wminfo%maxitems = 1
    if (wminfo%maxsecret == 0) wminfo%maxsecret = 1
    if (gamemode /= retail .and. wminfo%epsd > 2) wminfo%epsd = wminfo%epsd - 3
    wi_state = StatCount; cnt_pause = 35; wi_finished = .false.
    if (deathmatch /= 0) then
      dm_state = 1
      dm_frags = 0; dm_totals = 0
    else if (netgame) then
      ng_state = 1
      do i = 0, 3
        if (.not. wminfo%plyr(i)%in) cycle
        cnt_k(i) = 0; cnt_i(i) = 0; cnt_s(i) = 0; cnt_f(i) = 0
        dofrags = dofrags + fragsum(i)
      end do
      dofrags = merge(1, 0, dofrags /= 0)
    else
      sp_state = 1
      cnt_k(me) = -1; cnt_i(me) = -1; cnt_s(me) = -1; cnt_time = -1; cnt_par = -1
    end if
    call init_anims()
  end subroutine

  integer function fragsum(p) result(f)
    integer, intent(in) :: p
    integer :: i
    f = 0
    do i = 0, 3
      if (wminfo%plyr(i)%in .and. i /= p) f = f + wminfo%plyr(p)%frags(i)
    end do
    f = f - wminfo%plyr(p)%frags(p)
  end function

  logical function has_anims()
    has_anims = gamemode /= commercial .and. wminfo%epsd <= 2
  end function
  integer function a_period(j)
    integer, intent(in) :: j
    a_period = merge(8, 11, wminfo%epsd == 2 .and. j == 5)
  end function
  integer function a_frames(j)
    integer, intent(in) :: j
    a_frames = 3
    if (wminfo%epsd == 1 .and. j /= 7) a_frames = 1
  end function

  subroutine init_anims()
    integer :: j
    if (.not. has_anims()) return
    do j = 0, a_n(wminfo%epsd)-1
      a_ctr(j) = -1
      if (wminfo%epsd == 1) then
        a_next(j) = bcnt + 1
      else
        a_next(j) = bcnt + 1 + mod(M_Random(), a_period(j))
      end if
    end do
  end subroutine
  subroutine update_anims()
    integer :: j, d
    if (.not. has_anims()) return
    do j = 0, a_n(wminfo%epsd)-1
      if (bcnt /= a_next(j)) cycle
      if (wminfo%epsd == 1) then
        d = min(8, j+1)
        if (.not. (wi_state == StatCount .and. j == 7) .and. wminfo%next == d) then
          a_ctr(j) = min(a_ctr(j) + 1, a_frames(j) - 1)
          a_next(j) = bcnt + a_period(j)
        end if
      else
        a_ctr(j) = a_ctr(j) + 1
        if (a_ctr(j) >= a_frames(j)) a_ctr(j) = 0
        a_next(j) = bcnt + a_period(j)
      end if
    end do
  end subroutine

  subroutine WI_Ticker()
    integer :: i
    bcnt = bcnt + 1
    if (bcnt == 1) call S_ChangeMusic(merge(mus_dm2int, mus_inter, gamemode == commercial))
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, BT_ATTACK) /= 0) then
        if (.not. players(i)%attackdown) accel = 1
        players(i)%attackdown = .true.
      else
        players(i)%attackdown = .false.
      end if
      if (iand(players(i)%cmd%buttons, BT_USE) /= 0) then
        if (.not. players(i)%usedown) accel = 1
        players(i)%usedown = .true.
      else
        players(i)%usedown = .false.
      end if
    end do
    call update_anims()
    select case (wi_state)
    case (StatCount)
      if (deathmatch /= 0) then
        call update_dm()
      else if (netgame) then
        call update_ng()
      else
        call update_sp()
      end if
    case (ShowNextLoc)
      cnt = cnt - 1
      if (cnt == 0 .or. accel /= 0) then
        call init_nostate()
      else
        snl_on = iand(cnt, 31) < 20
      end if
    case (NoState)
      cnt = cnt - 1
      if (cnt == 0) wi_finished = .true.
    end select
  end subroutine
  subroutine init_nostate()
    wi_state = NoState; accel = 0; cnt = 10
  end subroutine
  subroutine leave_stats(sfx)
    integer, intent(in) :: sfx
    call S_StartGlobal(sfx)
    if (gamemode == commercial) then
      call init_nostate()
    else
      wi_state = ShowNextLoc; accel = 0; cnt = 140
      call init_anims()
    end if
  end subroutine

  subroutine targets(i, k, it, s)
    integer, intent(in) :: i
    integer, intent(out) :: k, it, s
    k = (wminfo%plyr(i)%skills*100)/wminfo%maxkills
    it = (wminfo%plyr(i)%sitems*100)/wminfo%maxitems
    s = (wminfo%plyr(i)%ssecret*100)/wminfo%maxsecret
  end subroutine

  subroutine update_sp()
    integer :: k, it, s, t, p
    call targets(me, k, it, s)
    t = wminfo%plyr(me)%stime/35; p = wminfo%partime/35
    if (accel /= 0 .and. sp_state /= 10) then
      accel = 0
      cnt_k(me) = k; cnt_i(me) = it; cnt_s(me) = s; cnt_time = t; cnt_par = p
      call S_StartGlobal(sfx_barexp)
      sp_state = 10
    end if
    select case (sp_state)
    case (2); call up(cnt_k(me), k)
    case (4); call up(cnt_i(me), it)
    case (6); call up(cnt_s(me), s)
    case (8)
      if (iand(bcnt, 3) == 0) call S_StartGlobal(sfx_pistol)
      cnt_time = min(cnt_time + 3, t)
      cnt_par = cnt_par + 3
      if (cnt_par >= p) then
        cnt_par = p
        if (cnt_time >= t) then
          call S_StartGlobal(sfx_barexp); sp_state = sp_state + 1
        end if
      end if
    case (10)
      if (accel /= 0) call leave_stats(sfx_sgcock)
    case default
      if (iand(sp_state, 1) /= 0) then
        cnt_pause = cnt_pause - 1
        if (cnt_pause == 0) then
          sp_state = sp_state + 1; cnt_pause = 35
        end if
      end if
    end select
  contains
    subroutine up(c, tgt)
      integer, intent(inout) :: c
      integer, intent(in) :: tgt
      c = c + 2
      if (iand(bcnt, 3) == 0) call S_StartGlobal(sfx_pistol)
      if (c >= tgt) then
        c = tgt
        call S_StartGlobal(sfx_barexp); sp_state = sp_state + 1
      end if
    end subroutine
  end subroutine

  subroutine update_ng()
    integer :: i, k, it, s, f
    logical :: ticking
    if (accel /= 0 .and. ng_state /= 10) then
      accel = 0
      do i = 0, 3
        if (.not. wminfo%plyr(i)%in) cycle
        call targets(i, cnt_k(i), cnt_i(i), cnt_s(i))
        if (dofrags /= 0) cnt_f(i) = fragsum(i)
      end do
      call S_StartGlobal(sfx_barexp)
      ng_state = 10
    end if
    select case (ng_state)
    case (2, 4, 6, 8)
      if (iand(bcnt, 3) == 0) call S_StartGlobal(sfx_pistol)
      ticking = .false.
      do i = 0, 3
        if (.not. wminfo%plyr(i)%in) cycle
        call targets(i, k, it, s)
        select case (ng_state)
        case (2); call up(cnt_k(i), k, 2)
        case (4); call up(cnt_i(i), it, 2)
        case (6); call up(cnt_s(i), s, 2)
        case (8); f = fragsum(i); call up(cnt_f(i), f, 1)
        end select
      end do
      if (.not. ticking) then
        call S_StartGlobal(merge(sfx_pldeth, sfx_barexp, ng_state == 8))
        if (ng_state == 6 .and. dofrags == 0) then
          ng_state = ng_state + 3
        else
          ng_state = ng_state + 1
        end if
      end if
    case (10)
      if (accel /= 0) call leave_stats(sfx_sgcock)
    case default
      if (iand(ng_state, 1) /= 0) then
        cnt_pause = cnt_pause - 1
        if (cnt_pause == 0) then
          ng_state = ng_state + 1; cnt_pause = 35
        end if
      end if
    end select
  contains
    subroutine up(c, tgt, st)
      integer, intent(inout) :: c
      integer, intent(in) :: tgt, st
      c = c + st
      if (c >= tgt) then
        c = tgt
      else
        ticking = .true.
      end if
    end subroutine
  end subroutine

  subroutine update_dm()
    integer :: i, j
    logical :: ticking
    if (accel /= 0 .and. dm_state /= 4) then
      accel = 0
      do i = 0, 3
        if (.not. wminfo%plyr(i)%in) cycle
        do j = 0, 3
          if (wminfo%plyr(j)%in) dm_frags(i,j) = wminfo%plyr(i)%frags(j)
        end do
        dm_totals(i) = fragsum(i)
      end do
      call S_StartGlobal(sfx_barexp)
      dm_state = 4
    end if
    if (dm_state == 2) then
      if (iand(bcnt, 3) == 0) call S_StartGlobal(sfx_pistol)
      ticking = .false.
      do i = 0, 3
        if (.not. wminfo%plyr(i)%in) cycle
        do j = 0, 3
          if (.not. wminfo%plyr(j)%in) cycle
          if (dm_frags(i,j) /= wminfo%plyr(i)%frags(j)) then
            dm_frags(i,j) = max(-99, min(99, dm_frags(i,j) + merge(-1, 1, wminfo%plyr(i)%frags(j) < 0)))
            ticking = .true.
          end if
        end do
        dm_totals(i) = max(-99, min(99, fragsum(i)))
      end do
      if (.not. ticking) then
        call S_StartGlobal(sfx_barexp); dm_state = dm_state + 1
      end if
    else if (dm_state == 4) then
      if (accel /= 0) call leave_stats(sfx_slop)
    else if (iand(dm_state, 1) /= 0) then
      cnt_pause = cnt_pause - 1
      if (cnt_pause == 0) then
        dm_state = dm_state + 1; cnt_pause = 35
      end if
    end if
  end subroutine

  ! ---- drawing ----
  subroutine WI_Drawer()
    integer :: j, i, n, l, last
    character(len=8) :: nm
    if (gamemode == commercial .or. wminfo%epsd > 2) then
      call V_DrawName(0, 0, 'INTERPIC')
    else
      call V_DrawName(0, 0, 'WIMAP'//achar(48+wminfo%epsd))
    end if
    if (has_anims()) then
      do j = 0, a_n(wminfo%epsd)-1
        if (a_ctr(j) < 0) cycle
        n = j
        if (wminfo%epsd == 1 .and. j == 8) n = 4
        write(nm, '("WIA",i1,i2.2,i2.2)') wminfo%epsd, n, a_ctr(j)
        l = W_CheckNumForName(nm)
        call V_DrawPatch(ax(j, wminfo%epsd), ay(j, wminfo%epsd), 0, l)
      end do
    end if
    if (wi_state == StatCount) then
      if (deathmatch /= 0) then
        call draw_dm()
      else if (netgame) then
        call draw_ng()
      else
        call draw_sp()
      end if
      return
    end if
    if (wi_state == NoState) snl_on = .true.
    if (gamemode /= commercial .and. wminfo%epsd <= 2) then
      last = merge(wminfo%next - 1, wminfo%last, wminfo%last == 8)
      do i = 0, last
        call on_node(i, 'WISPLAT ', 'WISPLAT ')
      end do
      if (wminfo%didsecret) call on_node(8, 'WISPLAT ', 'WISPLAT ')
      if (snl_on) call on_node(wminfo%next, 'WIURH0  ', 'WIURH1  ')
    end if
    if (gamemode /= commercial .or. wminfo%next /= 30) then
      call center(W_CheckNumForName('WIENTER'), 2)
      l = lname(wminfo%next)
      if (l >= 0) call center(l, 2 + (5*patch_height(l))/4)
    end if
  end subroutine
  integer function lname(m)
    integer, intent(in) :: m
    character(len=8) :: nm
    if (gamemode == commercial) then
      write(nm, '("CWILV",i2.2)') m
    else
      nm = 'WILV'//achar(48+wminfo%epsd)//achar(48+m)
    end if
    lname = W_CheckNumForName(nm)
  end function
  subroutine center(l, y)
    integer, intent(in) :: l, y
    if (l < 0) return
    call V_DrawPatch((320 - patch_width(l))/2, y, 0, l)
  end subroutine
  subroutine on_node(n, c0, c1)
    integer, intent(in) :: n
    character(len=*), intent(in) :: c0, c1
    integer :: k, l, x, y
    do k = 0, 1
      l = W_CheckNumForName(merge(c0, c1, k == 0))
      if (l < 0) cycle
      x = lnx(n, wminfo%epsd) - i16(lumppos(l)+4)
      y = lny(n, wminfo%epsd) - i16(lumppos(l)+6)
      if (x >= 0 .and. y >= 0 .and. x + patch_width(l) < 320 .and. y + patch_height(l) < 200) then
        call V_DrawPatch(lnx(n, wminfo%epsd), lny(n, wminfo%epsd), 0, l)
        return
      end if
    end do
  end subroutine
  subroutine draw_lf()
    integer :: l
    l = lname(wminfo%last)
    if (l < 0) return
    call center(l, 2)
    call center(W_CheckNumForName('WIF'), 2 + (5*patch_height(l))/4)
  end subroutine
  subroutine wnum(x, y, n0, d0)
    integer, intent(inout) :: x
    integer, intent(in) :: y, n0, d0
    integer :: n, d, fw
    n = abs(n0); d = d0
    if (d < 0) d = max(1, len_trim(itoa(n)))
    if (n == 1994) return
    fw = patch_width(W_GetNumForName('WINUM0'))
    do while (d > 0)
      x = x - fw
      call V_DrawName(x, y, 'WINUM'//achar(48+mod(n,10)))
      n = n/10; d = d - 1
    end do
    if (n0 < 0) then
      x = x - 8
      call V_DrawName(x, y, 'WIMINUS')
    end if
  end subroutine
  subroutine wpct(x0, y, p)
    integer, intent(in) :: x0, y, p
    integer :: x
    if (p < 0) return
    call V_DrawName(x0, y, 'WIPCNT')
    x = x0
    call wnum(x, y, p, -1)
  end subroutine
  subroutine wtime(x0, y, t)
    integer, intent(in) :: x0, y, t
    integer :: x, d
    if (t < 0) return
    x = x0
    if (t <= 3599) then
      d = 1
      do
        call wnum(x, y, mod(t/d, 60), 2)
        x = x - patch_width(W_GetNumForName('WICOLON'))
        d = d*60
        if (d == 60 .or. t/d /= 0) call V_DrawName(x, y, 'WICOLON')
        if (t/d == 0) exit
      end do
    else
      call V_DrawName(x - patch_width(W_GetNumForName('WISUCKS')), y, 'WISUCKS')
    end if
  end subroutine
  subroutine draw_sp()
    integer :: lh
    lh = (3*patch_height(W_GetNumForName('WINUM0')))/2
    call draw_lf()
    call V_DrawName(50, 50, 'WIOSTK');        call wpct(270, 50, cnt_k(me))
    call V_DrawName(50, 50+lh, 'WIOSTI');     call wpct(270, 50+lh, cnt_i(me))
    call V_DrawName(50, 50+2*lh, 'WISCRT2');  call wpct(270, 50+2*lh, cnt_s(me))
    call V_DrawName(16, 168, 'WITIME');       call wtime(144, 168, cnt_time)
    if (wminfo%epsd < 3) then
      call V_DrawName(176, 168, 'WIPAR');     call wtime(304, 168, cnt_par)
    end if
  end subroutine
  subroutine draw_ng()
    integer :: sx, y, i, pw, l, x
    call draw_lf()
    sx = 32 + patch_width(W_GetNumForName('STFST01'))/2 + merge(0, 32, dofrags /= 0)
    call hdr('WIOSTK  ', 64); call hdr('WIOSTI  ', 128); call hdr('WIOSTS  ', 192)
    if (dofrags /= 0) call hdr('WIFRGS  ', 256)
    y = 50 + patch_height(W_GetNumForName('WIOSTK'))
    pw = patch_width(W_GetNumForName('WIPCNT'))
    do i = 0, 3
      if (.not. wminfo%plyr(i)%in) cycle
      l = W_GetNumForName('STPB'//achar(48+i))
      call V_DrawPatch(sx - patch_width(l), y, 0, l)
      if (i == me) call V_DrawName(sx - patch_width(l), y, 'STFST01')
      call wpct(sx + 64 - pw, y + 10, cnt_k(i))
      call wpct(sx + 128 - pw, y + 10, cnt_i(i))
      call wpct(sx + 192 - pw, y + 10, cnt_s(i))
      x = sx + 256
      if (dofrags /= 0) call wnum(x, y + 10, cnt_f(i), -1)
      y = y + 33
    end do
  contains
    subroutine hdr(n, dx)
      character(len=8), intent(in) :: n
      integer, intent(in) :: dx
      integer :: q
      q = W_GetNumForName(n)
      call V_DrawPatch(sx + dx - patch_width(q), 50, 0, q)
    end subroutine
  end subroutine
  subroutine draw_dm()
    integer :: i, j, x, y, l, w, q
    call draw_lf()
    l = W_GetNumForName('WIMSTT')
    call V_DrawPatch(269 - patch_width(l)/2, 45, 0, l)
    call V_DrawName(10, 100, 'WIKILRS'); call V_DrawName(5, 50, 'WIVCTMS')
    w = patch_width(W_GetNumForName('WINUM0'))
    do i = 0, 3
      if (.not. wminfo%plyr(i)%in) cycle
      x = 82 + 40*i; y = 68 + 33*i
      l = W_GetNumForName('STPB'//achar(48+i)); q = patch_width(l)/2
      call V_DrawPatch(x - q, 35, 0, l)
      call V_DrawPatch(42 - q, y, 0, l)
      if (i == me) then
        call V_DrawName(x - q, 35, 'STFDEAD0'); call V_DrawName(42 - q, y, 'STFST01')
      end if
      do j = 0, 3
        x = 82 + 40*j + w
        if (wminfo%plyr(j)%in) call wnum(x, y + 10, dm_frags(i,j), 2)
      end do
      x = 269 + w
      call wnum(x, y + 10, dm_totals(i), 2)
    end do
  end subroutine

  ! ======== finale ========
  subroutine F_StartFinale()
    character(len=8) :: f
    gameaction = ga_nothing
    gamestate = GS_FINALE
    viewactive = .false.; automapactive = .false.
    f = 'F_SKY1'; finale_text = str_C1TEXT
    if (gamemode == commercial) then
      call S_ChangeMusic(mus_read_m)
      select case (gamemap)
      case (6); f = 'SLIME16'; finale_text = str_C1TEXT
      case (11); f = 'RROCK14'; finale_text = str_C2TEXT
      case (20); f = 'RROCK07'; finale_text = str_C3TEXT
      case (30); f = 'RROCK17'; finale_text = str_C4TEXT
      case (15); f = 'RROCK13'; finale_text = str_C5TEXT
      case (31); f = 'RROCK19'; finale_text = str_C6TEXT
      end select
    else
      call S_ChangeMusic(mus_victor)
      select case (gameepisode)
      case (1); f = 'FLOOR4_8'; finale_text = str_E1TEXT
      case (2); f = 'SFLR6_1'; finale_text = str_E2TEXT
      case (3); f = 'MFLR8_4'; finale_text = str_E3TEXT
      case (4); f = 'MFLR8_3'; finale_text = str_E4TEXT
      end select
    end if
    finale_flat = W_CheckNumForName(f)
    finalestage = 0; finalecount = 0
  end subroutine

  subroutine F_Ticker()
    integer :: i
    if (gamemode == commercial .and. finalecount > 50) then
      do i = 0, 3
        if (players(i)%cmd%buttons /= 0) exit
      end do
      if (i < 4) then
        if (gamemap == 30) then
          call F_StartCast()
        else
          gameaction = ga_worlddone
        end if
      end if
    end if
    finalecount = finalecount + 1
    if (finalestage == 2) then
      call F_CastTicker()
      return
    end if
    if (gamemode == commercial) return
    if (finalestage == 0 .and. finalecount > len_trim(strtab(finale_text))*3 + 250) then
      finalecount = 0; finalestage = 1
      wipegamestate = -1
      if (gameepisode == 3) call S_ChangeMusic(mus_bunny)
    end if
  end subroutine

  subroutine F_StartCast()
    wipegamestate = -1
    castnum = 0
    caststate = mi_seestate(casttype(0)); casttics = st_tics(caststate)
    castdeath = .false.; finalestage = 2; castframes = 0; castonmelee = 0; castattacking = .false.
    call S_ChangeMusic(mus_evil)
  end subroutine

  subroutine F_CastTicker()
    integer :: sfx, mt
    logical :: stopatk
    casttics = casttics - 1
    if (casttics > 0) return
    stopatk = .false.
    mt = casttype(castnum)
    if (st_tics(caststate) == -1 .or. st_next(caststate) == S_NULL) then
      castnum = mod(castnum + 1, 17); castdeath = .false.
      mt = casttype(castnum)
      if (mi_seesound(mt) /= 0) call S_StartGlobal(mi_seesound(mt))
      caststate = mi_seestate(mt); castframes = 0
    else if (caststate == S_PLAY_ATK1) then
      stopatk = .true.
    else
      caststate = st_next(caststate); castframes = castframes + 1
      sfx = 0
      select case (caststate)
      case (S_PLAY_ATK1); sfx = sfx_dshtgn
      case (S_POSS_ATK2); sfx = sfx_pistol
      case (S_SPOS_ATK2, S_CPOS_ATK2, S_CPOS_ATK3, S_CPOS_ATK4, S_SPID_ATK2, S_SPID_ATK3); sfx = sfx_shotgn
      case (S_VILE_ATK2); sfx = sfx_vilatk
      case (S_SKEL_FIST2); sfx = sfx_skeswg
      case (S_SKEL_FIST4); sfx = sfx_skepch
      case (S_SKEL_MISS2); sfx = sfx_skeatk
      case (S_FATT_ATK8, S_FATT_ATK5, S_FATT_ATK2, S_BOSS_ATK2, S_BOS2_ATK2, S_HEAD_ATK2); sfx = sfx_firsht
      case (S_TROO_ATK3); sfx = sfx_claw
      case (S_SARG_ATK2); sfx = sfx_sgtatk
      case (S_SKULL_ATK2, S_PAIN_ATK3); sfx = sfx_sklatk
      case (S_BSPI_ATK2); sfx = sfx_plasma
      case (S_CYBER_ATK2, S_CYBER_ATK4, S_CYBER_ATK6); sfx = sfx_rlaunc
      end select
      if (sfx /= 0) call S_StartGlobal(sfx)
    end if
    if (.not. stopatk) then
      if (castframes == 12) then
        castattacking = .true.
        caststate = merge(mi_meleestate(mt), mi_missilestate(mt), castonmelee /= 0)
        castonmelee = ieor(castonmelee, 1)
        if (caststate == S_NULL) caststate = merge(mi_meleestate(mt), mi_missilestate(mt), castonmelee /= 0)
      end if
      if (castattacking) stopatk = castframes == 24 .or. caststate == mi_seestate(mt)
    end if
    if (stopatk) then
      castattacking = .false.; castframes = 0; caststate = mi_seestate(mt)
    end if
    casttics = st_tics(caststate)
    if (casttics == -1) casttics = 15
  end subroutine

  subroutine F_CastKey()                 ! any key while the cast is shown
    integer :: mt
    if (finalestage /= 2 .or. castdeath) return
    mt = casttype(castnum)
    castdeath = .true.
    caststate = mi_deathstate(mt); casttics = st_tics(caststate)
    castframes = 0; castattacking = .false.
    if (mi_deathsound(mt) /= 0) call S_StartGlobal(mi_deathsound(mt))
  end subroutine

  subroutine F_Drawer()
    integer :: x, y, cx, cy, n, i, c, w, l, scr, stage, f
    character(len=8) :: nm
    character(len=80) :: s
    select case (finalestage)
    case (0)
      do y = 0, 199
        do x = 0, 319
          screens(y*320+x, 0) = u8(lumppos(finale_flat) + iand(y,63)*64 + iand(x,63))
        end do
      end do
      cx = 10; cy = 10
      n = max(0, (finalecount - 10)/3)
      do i = 1, min(n, len_trim(strtab(finale_text)))
        c = iachar(strtab(finale_text)(i:i))
        if (c == 10) then
          cx = 10; cy = cy + 11; cycle
        end if
        if (c >= 97 .and. c <= 122) c = c - 32
        c = c - 33
        if (c < 0 .or. c > 62) then
          cx = cx + 4; cycle
        end if
        w = patch_width(hufont(c))
        if (cx + w > 320) exit
        call V_DrawPatch(cx, cy, 0, hufont(c))
        cx = cx + w
      end do
    case (1)
      select case (gameepisode)
      case (1); call V_DrawName(0, 0, merge('CREDIT  ', 'HELP2   ', gameversion >= exe_ultimate))
      case (2); call V_DrawName(0, 0, 'VICTORY2')
      case (3)
        scr = max(0, min(320, 320 - (finalecount - 230)/2))
        do x = 0, 319
          if (x + scr < 320) then
            call rawcol(x, 'PFUB2', x + scr)
          else
            call rawcol(x, 'PFUB1', x + scr - 320)
          end if
        end do
        if (finalecount < 1130) return
        if (finalecount < 1180) then
          call V_DrawName(108, 68, 'END0'); bunny_laststage = 0
          return
        end if
        stage = min((finalecount - 1180)/5, 6)
        if (stage > bunny_laststage) then
          call S_StartGlobal(sfx_pistol); bunny_laststage = stage
        end if
        call V_DrawName(108, 68, 'END'//achar(48+stage))
      case (4); call V_DrawName(0, 0, 'ENDPIC')
      end select
    case (2)
      call V_DrawName(0, 0, 'BOSSBACK')
      s = strtab(str_CC_ZOMBIE + castnum)
      call V_DrawText(160 - V_TextWidth(trim(s))/2, 180, trim(s), .false.)
      f = iand(st_frame(caststate), 32767)
      l = sprframes(f, st_sprite(caststate))%lump(0)
      call V_DrawPatch(160, 170, 0, l + firstspritelump, sprframes(f, st_sprite(caststate))%flip(0))
    end select
    nm = ' '
  contains
    subroutine rawcol(dx, name, col)
      integer, intent(in) :: dx, col
      character(len=*), intent(in) :: name
      integer :: p, q, k, d
      p = lumppos(W_GetNumForName(name))
      q = p + i32(p + 8 + 4*col)
      do while (u8(q) /= 255)
        d = u8(q)*320 + dx
        do k = 0, u8(q+1)-1
          screens(d, 0) = u8(q+3+k); d = d + 320
        end do
        q = q + u8(q+1) + 4
      end do
    end subroutine
  end subroutine

  ! ======== title loop ========
  subroutine D_PageTicker()
    pagetic = pagetic - 1
    if (pagetic < 0) advancedemo = .true.
  end subroutine
  ! returns the demo to start, or blank
  subroutine D_DoAdvanceDemo(demo)
    character(len=*), intent(out) :: demo
    demo = ' '
    players(consoleplayer)%playerstate = PST_LIVE
    advancedemo = .false.; usergame = .false.; paused = .false.; gameaction = ga_nothing
    demosequence = mod(demosequence + 1, merge(7, 6, gameversion == exe_ultimate .or. gameversion == exe_final))
    select case (demosequence)
    case (0)
      pagetic = merge(385, 170, gamemode == commercial); gamestate = GS_DEMOSCREEN; pagename = 'TITLEPIC'
      call S_ChangeMusic(merge(mus_dm2ttl, mus_intro, gamemode == commercial))
    case (1); demo = 'DEMO1'
    case (2); pagetic = 200; gamestate = GS_DEMOSCREEN; pagename = 'CREDIT'
    case (3); demo = 'DEMO2'
    case (4)
      gamestate = GS_DEMOSCREEN
      if (gamemode == commercial) then
        pagetic = 385; pagename = 'TITLEPIC'
        call S_ChangeMusic(mus_dm2ttl)
      else
        pagetic = 200; pagename = merge('CREDIT  ', 'HELP2   ', gameversion >= exe_ultimate)
      end if
    case (5); demo = 'DEMO3'
    case (6); demo = 'DEMO4'
    end select
  end subroutine
end module m_inter
