! Intermission and finale (chapter 10 §5 and §6, VARIANT §7).
module m_inter
  use m_sim
  use m_draw
  use m_ctl
  use m_deh
  implicit none
  public
  integer, parameter :: PH_STATS = 0, PH_MAP = 1, PH_END = 2
  integer :: wphase = 0, wclock = 0, wcount = 0, wstep = 0, wpause = 0
  logical :: hurry = .false., pointeron = .false., fragsbefore = .false., dofrags = .false.
  integer :: wep = 1, wlast = 1, wnext = 1, wtotk = 1, wtoti = 1, wtots = 1, wpar = 0, wpainted = 0
  logical :: wsecret = .false.
  integer :: wk(0:3) = 0, wi(0:3) = 0, ws(0:3) = 0, wt = 0, wfr(0:3, 0:3) = 0
  integer :: ck(0:3) = 0, ci(0:3) = 0, cs(0:3) = 0, cf(0:3) = 0, ct = 0, cp = 0, cpt = 0, dmf(0:3, 0:3) = 0, dmt(0:3) = 0
  integer :: nanimw = 0, antic(0:9) = 0, anctr(0:9) = -1
  ! finale
  integer :: fstage = 0, fclock = 0                        ! stage 0 text, 1 end picture, 2 cast
  character(len=:), allocatable :: ftext
  integer :: fflat = 0, flast = 0
  integer :: cnum = 1, cstate = 0, ctics = 0, cframes = 0
  logical :: cdeath = .false., conmelee = .false., cattack = .false.
  integer, parameter :: cast(17) = [MT_zombieman, MT_shotgun_guy, MT_chaingunner, MT_imp, MT_demon, MT_lost_soul, MT_cacodemon, MT_hell_knight, MT_baron, &
    MT_arachnotron, MT_pain_elemental, MT_revenant, MT_mancubus, MT_arch_vile, MT_spider_mastermind, MT_cyberdemon, MT_player]
  character(len=20), parameter :: castname(17) = [character(len=20) :: 'zombieman', 'shotgun guy', 'chaingunner', 'imp', 'demon', 'lost soul', 'cacodemon', &
    'hell knight', 'baron', 'arachnotron', 'pain elemental', 'revenant', 'mancubus', 'arch-vile', 'spider mastermind', 'cyberdemon', 'player']
  integer, parameter :: nodex(9, 3) = reshape([185, 148, 69, 209, 116, 166, 71, 135, 71, 254, 97, 188, 128, 214, 133, 208, 148, 235, &
    156, 48, 174, 265, 130, 279, 198, 140, 281], [9, 3])
  integer, parameter :: nodey(9, 3) = reshape([164, 143, 122, 102, 89, 55, 56, 29, 24, 25, 50, 64, 78, 92, 130, 136, 140, 158, &
    168, 154, 95, 75, 48, 23, 48, 25, 136], [9, 3])
  integer, parameter :: ax1(0:9) = [224, 184, 112, 72, 88, 64, 192, 136, 80, 64], ay1(0:9) = [104, 160, 136, 112, 96, 48, 40, 16, 16, 24]
  integer, parameter :: ax2(0:8) = [128, 128, 128, 128, 128, 128, 128, 192, 128], ay2(0:8) = [136, 136, 136, 136, 136, 136, 136, 144, 136]
  integer, parameter :: ax3(0:5) = [104, 40, 160, 104, 120, 40], ay3(0:5) = [168, 136, 96, 80, 32, 0]
contains
  ! ------------------------------------------------------------------ intermission: the rules
  subroutine inter_start()                                 ! the numbers of the level are set
    integer :: i, j
    wclock = 0; hurry = .false.; wphase = PH_STATS
    wtotk = max(1, wtotk); wtoti = max(1, wtoti); wtots = max(1, wtots)
    dofrags = .false.
    cpt = 0
    if (deathmatch /= 0) then
      wstep = 1; wpause = 35; dmf = 0; dmt = 0
    else if (netgame) then
      ck = 0; ci = 0; cs = 0; cf = 0; wstep = 1; wpause = 35
      j = merge(1, 0, fragsbefore)
      do i = 0, 3; if (ingame(i)) j = j + fragsum(i); end do
      dofrags = j /= 0; fragsbefore = dofrags
    else
      ck = -1; ci = -1; cs = -1; ct = -1; cp = -1; cpt = -1; wstep = 1; wpause = 35
    end if
    call initanims()
  end subroutine inter_start
  integer function fragsum(p)
    integer, intent(in) :: p
    integer :: i
    fragsum = 0
    do i = 0, 3; if (ingame(i) .and. i /= p) fragsum = fragsum + wfr(i, p); end do
    fragsum = fragsum - wfr(p, p)
  end function fragsum
  subroutine initanims()
    integer :: i
    anctr = -1; nanimw = 0
    if (edition == ED_DOOM2 .or. wep > 3) return
    nanimw = merge(10, merge(9, 6, wep == 2), wep == 1)
    do i = 0, nanimw-1
      if (wep == 2) then; antic(i) = wclock + 1; else; antic(i) = wclock + 1 + mod(m_rnd(), period(i)); end if
    end do
  end subroutine initanims
  integer function period(i)
    integer, intent(in) :: i
    period = merge(8, 11, wep == 3 .and. i == 5)
  end function period
  subroutine runanims()
    integer :: i, n
    do i = 0, nanimw-1
      if (wclock /= antic(i)) cycle
      if (wep == 2) then
        if (wphase == PH_STATS .and. i == 7) cycle
        if (wnext /= merge(9, i + 2, i >= 7)) cycle
        n = merge(3, 1, i == 7)
        anctr(i) = min(anctr(i) + 1, n - 1); antic(i) = wclock + 11
      else
        anctr(i) = mod(anctr(i) + 1, 3); antic(i) = wclock + period(i)
      end if
    end do
  end subroutine runanims
  subroutine inter_tick()
    integer :: p
    logical :: f, u
    wclock = wclock + 1
    do p = 0, 3
      if (.not. ingame(p)) cycle
      f = iand(pl(p)%cmd%btn, 1) /= 0; u = iand(pl(p)%cmd%btn, 2) /= 0
      if (f) then; if (pl(p)%attdown == 0) hurry = .true.; pl(p)%attdown = 1; else; pl(p)%attdown = 0; end if
      if (u) then; if (pl(p)%usedown == 0) hurry = .true.; pl(p)%usedown = 1; else; pl(p)%usedown = 0; end if
    end do
    call runanims()
    select case (wphase)
    case (PH_STATS)
      if (deathmatch /= 0) then; call dm_count(); else; call st_count(); end if
    case (PH_MAP)
      wcount = wcount - 1
      if (wcount == 0 .or. hurry) then
        call endphase()
      else
        pointeron = iand(wcount, 31) < 20
      end if
    case (PH_END)
      wcount = wcount - 1
      if (wcount == 0) then                                ! the intermission is over
        gaction = GA_WORLDDONE
        if (secretexit) pl(lplayer)%didsecret = .true.
        if (has_finale()) call finale_start()
      end if
    end select
  end subroutine inter_tick
  subroutine endphase()
    hurry = .false.; wphase = PH_END; wcount = 10; pointeron = .true.
  end subroutine endphase
  subroutine leavestats()
    hurry = .false.
    if (edition == ED_DOOM2) then
      call endphase(); pointeron = pointeron
    else
      wphase = PH_MAP; wcount = 140; call initanims()
    end if
  end subroutine leavestats
  ! steps: 1 pause, 2 kills, 3 pause, 4 items, 5 pause, 6 secrets, 7 pause, 8 painted, 9 pause, 10 times or frags, 11 pause, 12 wait
  subroutine st_count()
    integer :: p
    logical :: alldone, coop
    coop = netgame
    if (hurry .and. wstep < 12) then
      hurry = .false.
      do p = 0, 3
        if (coop .and. .not. ingame(p)) cycle
        ck(p) = wk(p)*100/wtotk; ci(p) = wi(p)*100/wtoti; cs(p) = ws(p)*100/wtots
        if (dofrags) cf(p) = fragsum(p)
      end do
      ct = wt/35; cp = wpar/35; cpt = wpainted
      call snd_none(SFX_barexp); wstep = 12; return
    end if
    select case (wstep)
    case (2, 4, 6, 8)
      if (iand(wclock, 3) == 0) call snd_none(SFX_pistol)
      alldone = .true.
      if (wstep == 8) then
        cpt = cpt + 2
        if (cpt >= wpainted) then; cpt = wpainted; else; alldone = .false.; end if
      else
        do p = 0, 3
          if (coop) then; if (.not. ingame(p)) cycle; else; if (p /= lplayer) cycle; end if
          if (wstep == 2) call up(ck(p), wk(p)*100/wtotk)
          if (wstep == 4) call up(ci(p), wi(p)*100/wtoti)
          if (wstep == 6) call up(cs(p), ws(p)*100/wtots)
        end do
      end if
      if (alldone) then
        call snd_none(SFX_barexp); wstep = wstep + 1; wpause = 35
        if (coop .and. .not. dofrags .and. wstep == 9) wstep = 11
      end if
    case (10)
      if (iand(wclock, 3) == 0) call snd_none(SFX_pistol)
      if (coop) then
        alldone = .true.
        do p = 0, 3
          if (.not. ingame(p)) cycle
          cf(p) = cf(p) + 1
          if (cf(p) >= fragsum(p)) then; cf(p) = fragsum(p); else; alldone = .false.; end if
        end do
        if (alldone) then; call snd_none(SFX_pldeth); wstep = 11; wpause = 35; end if
      else
        ct = min(ct + 3, wt/35); cp = min(cp + 3, wpar/35)
        if (ct == wt/35 .and. cp == wpar/35) then; call snd_none(SFX_barexp); wstep = 11; wpause = 35; end if
      end if
    case (12)
      if (hurry) then; call snd_none(SFX_sgcock); call leavestats(); end if
    case default
      wpause = wpause - 1
      if (wpause == 0) then
        wstep = wstep + 1; wpause = 35
      end if
    end select
  contains
    subroutine up(c, goal)
      integer, intent(inout) :: c
      integer, intent(in) :: goal
      c = c + 2
      if (c >= goal) then; c = goal; else; alldone = .false.; end if
    end subroutine up
  end subroutine st_count
  subroutine dm_count()
    integer :: i, j
    logical :: still
    if (hurry .and. wstep < 4) then
      hurry = .false.
      do i = 0, 3
        if (.not. ingame(i)) cycle
        do j = 0, 3; if (ingame(j)) dmf(j, i) = wfr(j, i); end do
        dmt(i) = fragsum(i)
      end do
      call snd_none(SFX_barexp); wstep = 4; return
    end if
    select case (wstep)
    case (2)
      if (iand(wclock, 3) == 0) call snd_none(SFX_pistol)
      still = .false.
      do i = 0, 3
        if (.not. ingame(i)) cycle
        do j = 0, 3
          if (ingame(j) .and. dmf(j, i) /= wfr(j, i)) then
            dmf(j, i) = max(-99, min(99, dmf(j, i) + merge(-1, 1, wfr(j, i) < 0))); still = .true.
          end if
        end do
        dmt(i) = max(-99, min(99, fragsum(i)))
      end do
      if (.not. still) then; call snd_none(SFX_barexp); wstep = 3; wpause = 35; end if
    case (4)
      if (hurry) call leavestats()                         ! slop is never played (VARIANT §7)
    case default
      wpause = wpause - 1; if (wpause == 0) then; wstep = wstep + 1; wpause = 35; end if
    end select
  end subroutine dm_count
  ! ------------------------------------------------------------------ intermission: the picture
  function dig(b, n, w) result(r)
    character(len=*), intent(in) :: b
    integer, intent(in) :: n, w
    character(len=8) :: r
    integer :: i, k
    k = n; r = b
    do i = w, 1, -1; r(len(b)+i:len(b)+i) = achar(48 + mod(k, 10)); k = k/10; end do
  end function dig
  integer function inum(x0, y, n0, digits0) result(x)      ! right-aligned; gives the left edge
    integer, intent(in) :: x0, y, n0, digits0
    integer :: n, d, t
    type(pic_t), pointer :: p
    x = x0; n = n0; d = digits0; if (n == 1994) return
    p => getpicn('WINUM0')
    if (d < 0) then
      if (n == 0) then; d = 1; else; d = 0; t = n; do while (t /= 0); t = t/10; d = d + 1; end do; end if
    end if
    t = abs(n)
    do while (d > 0)
      x = x - p%w; call patch(x, y, dig('WINUM', mod(t, 10), 1)); t = t/10; d = d - 1
    end do
    if (n < 0) then; if (findlump('WIMINUS') >= 0) then; x = x - 8; call patch(x, y, 'WIMINUS'); end if; end if
  end function inum
  subroutine pct(x, y, n)
    integer, intent(in) :: x, y, n
    integer :: k
    if (n < 0) return
    call patch(x, y, 'WIPCNT'); k = inum(x, y, n, -1)
  end subroutine pct
  subroutine wtime(x0, y, t)
    integer, intent(in) :: x0, y, t
    integer :: x, n, d
    type(pic_t), pointer :: p
    if (t < 0) return
    x = x0
    if (t <= 61*59) then
      p => getpicn('WICOLON'); d = 1
      do
        n = mod(t/d, 60); x = inum(x, y, n, 2) - p%w; d = d*60
        if (d == 60 .or. t/d /= 0) call patch(x, y, 'WICOLON')
        if (t/d == 0) exit
      end do
    else
      p => getpicn('WISUCKS'); call patch(x - p%w, y, 'WISUCKS')
    end if
  end subroutine wtime
  function levname(m) result(r)                            ! map from 1
    integer, intent(in) :: m
    character(len=8) :: r
    if (edition == ED_DOOM2) then; r = dig('CWILV', m - 1, 2); else; r = dig('WILV', (wep - 1)*10 + m - 1, 2); end if
  end function levname
  subroutine center(y, name)
    integer, intent(in) :: y
    character(len=*), intent(in) :: name
    type(pic_t), pointer :: p
    p => getpicn(name); call patch((320 - p%w)/2, y, name)
  end subroutine center
  subroutine finished()
    type(pic_t), pointer :: p
    if (edition == ED_DOOM2 .and. wlast > 32) then; call center(2, 'WIF'); return; end if
    p => getpicn(levname(wlast)); call center(2, levname(wlast)); call center(2 + 5*p%h/4, 'WIF')
  end subroutine finished
  subroutine entering()
    type(pic_t), pointer :: p
    if (edition == ED_DOOM2 .and. wnext == 31) return
    p => getpicn(levname(wnext)); call center(2, 'WIENTER'); call center(2 + 5*p%h/4, levname(wnext))
  end subroutine entering
  subroutine inter_draw()
    integer :: i, h, x, y, l, w, n
    type(pic_t), pointer :: p, q
    character(len=8) :: nm
    if (edition == ED_DOOM2 .or. wep > 3) then; call patch(0, 0, 'INTERPIC'); else; call patch(0, 0, dig('WIMAP', wep - 1, 1)); end if
    do i = 0, nanimw-1
      if (anctr(i) < 0) cycle
      n = i; if (wep == 2 .and. i == 8) n = 4
      nm = dig('WIA', ((wep - 1)*100 + n)*100 + anctr(i), 5)
      select case (wep)
      case (1); call patch(ax1(i), ay1(i), nm)
      case (2); call patch(ax2(i), ay2(i), nm)
      case (3); call patch(ax3(i), ay3(i), nm)
      end select
    end do
    if (wphase /= PH_STATS) then
      if (edition /= ED_DOOM2 .and. wep <= 3) then
        n = merge(wnext - 1, wlast, wlast == 9)
        do i = 1, n; call onnode(i, 'WISPLAT ', 'WISPLAT '); end do
        if (wsecret) call onnode(9, 'WISPLAT ', 'WISPLAT ')
        if (pointeron) call onnode(wnext, 'WIURH0  ', 'WIURH1  ')
      end if
      call entering(); return
    end if
    call finished()
    if (deathmatch /= 0) then
      p => getpicn('WIMSTT'); call patch(269 - p%w/2, 45, 'WIMSTT'); call patch(10, 100, 'WIKILRS'); call patch(5, 50, 'WIVCTMS')
      q => getpicn('WINUM0')
      do i = 0, 3
        if (.not. ingame(i)) cycle
        p => getpicn(dig('STPB', i, 1)); x = 82 + 40*i; y = 68 + 33*i
        call patch(x - p%w/2, 35, dig('STPB', i, 1)); call patch(42 - p%w/2, y, dig('STPB', i, 1))
        if (i == lplayer) then; call patch(x - p%w/2, 35, 'STFDEAD0'); call patch(42 - p%w/2, y, 'STFST01'); end if
      end do
      do i = 0, 3
        if (.not. ingame(i)) cycle
        y = 78 + 33*i
        do l = 0, 3; if (ingame(l)) n = inum(82 + 40*l + q%w, y, dmf(l, i), 2); end do
        n = inum(269 + q%w, y, dmt(i), 2)
      end do
    else if (netgame) then
      p => getpicn('STFST01'); l = 32 + p%w/2; if (.not. dofrags) l = l + 32
      call ends(l + 64, 'WIOSTK'); if (findlump('WIOBJ') >= 0) then; call ends(l + 128, 'WIOBJ'); else; call ends(l + 128, 'WIOSTI'); end if
      call ends(l + 192, 'WIOSTS'); if (dofrags) call ends(l + 256, 'WIFRGS')
      p => getpicn('WIOSTK'); y = 50 + p%h; q => getpicn('WIPCNT')
      do i = 0, 3
        if (.not. ingame(i)) cycle
        p => getpicn(dig('STPB', i, 1)); call patch(l - p%w, y, dig('STPB', i, 1)); if (i == lplayer) call patch(l - p%w, y, 'STFST01')
        call pct(l + 64 - q%w, y + 10, ck(i)); call pct(l + 128 - q%w, y + 10, ci(i)); call pct(l + 192 - q%w, y + 10, cs(i))
        if (dofrags) n = inum(l + 256, y + 10, cf(i), -1)
        y = y + 33
      end do
      call painted(16, 182, 176)
    else
      p => getpicn('WINUM0'); h = 3*p%h/2
      call patch(50, 50, 'WIOSTK'); call pct(270, 50, ck(lplayer))
      call patch(50, 50 + h, 'WIOSTI'); call pct(270, 50 + h, ci(lplayer))
      call patch(50, 50 + 2*h, 'WISCRT2'); call pct(270, 50 + 2*h, cs(lplayer))
      call painted(50, 50 + 3*h, 270)
      call patch(16, 168, 'WITIME'); call wtime(144, 168, ct)
      if (wep <= 3) then; call patch(176, 168, 'WIPAR'); call wtime(304, 168, cp); end if
    end if
    w = 0
  contains
    subroutine ends(xe, name)
      integer, intent(in) :: xe
      character(len=*), intent(in) :: name
      type(pic_t), pointer :: pp
      pp => getpicn(name); call patch(xe - pp%w, 50, name)
    end subroutine ends
    subroutine painted(xx, yy, xe)
      integer, intent(in) :: xx, yy, xe
      type(pic_t), pointer :: pp
      pp => getpicn('WINUM0')
      call print(xx, yy + max(0, (pp%h - fonth)/2), 'PAINTED'); call pct(xe, yy, cpt)
    end subroutine painted
    subroutine onnode(m, n1, n2)
      integer, intent(in) :: m
      character(len=8), intent(in) :: n1, n2
      integer :: k, xx, yy
      type(pic_t), pointer :: pp
      character(len=8) :: nn
      do k = 1, 2
        nn = merge(n1, n2, k == 1)
        pp => getpicn(nn); xx = nodex(m, wep) - pp%lo; yy = nodey(m, wep) - pp%to
        if (xx >= 0 .and. xx + pp%w < 320 .and. yy >= 0 .and. yy + pp%h < 200) then; call patch(nodex(m, wep), nodey(m, wep), nn); return; end if
      end do
    end subroutine onnode
  end subroutine inter_draw
  ! ------------------------------------------------------------------ finale
  logical function has_finale()                            ! Doom II: a text after this map
    has_finale = .false.
    if (edition /= ED_DOOM2) return
    select case (gmap)
    case (6, 11, 20, 30); has_finale = .true.
    case (15, 31); has_finale = secretexit
    end select
  end function has_finale
  subroutine finale_start()
    character(len=:), allocatable :: k
    integer :: n
    gaction = GA_NONE; gstate = GS_FINALE; viewactive = .false.; automap = .false.; fstage = 0; fclock = 0; flast = 0
    if (edition /= ED_DOOM2) then
      n = max(1, min(gepisode, 4)); k = 'finale E'//achar(48 + n)
      if (gepisode > 4) then; ftext = ''; else; ftext = text(k); end if
      fflat = flatnum(bg_val(n)); music = MUS_victor
    else
      select case (gmap)
      case (6); n = 5
      case (11); n = 6
      case (20); n = 7
      case (30); n = 8
      case (15); n = 9
      case default; n = 10
      end select
      k = 'finale '; if (game == G_PLUT) k = 'finale Plutonia '; if (game == G_TNT) k = 'finale TNT '
      k = k//'MAP'//achar(48 + gmap/10)//achar(48 + mod(gmap, 10))
      ftext = text(k); fflat = flatnum(bg_val(n)); music = MUS_read_m
    end if
    musicchange = .true.
  end subroutine finale_start
  subroutine finale_tick()
    if (edition == ED_DOOM2 .and. fclock > 50) then
      if (any([pl(0)%cmd%btn, pl(1)%cmd%btn, pl(2)%cmd%btn, pl(3)%cmd%btn] /= 0)) then
        if (gmap == 30) then; call cast_start(); else; gaction = GA_WORLDDONE; end if
      end if
    end if
    fclock = fclock + 1
    if (fstage == 2) then; call cast_tick(); return; end if
    if (edition == ED_DOOM2) return
    if (fstage == 0 .and. fclock > 3*len(ftext) + 250) then
      fclock = 0; fstage = 1; wantmelt = .true.
      if (gepisode == 3) then; music = MUS_bunny; musicchange = .true.; end if
    end if
  end subroutine finale_tick
  subroutine cast_start()
    wantmelt = .true.; fstage = 2; cnum = 1; cstate = ti_see(cast(1)); ctics = st_tics(cstate); cdeath = .false.; cframes = 0; conmelee = .false.; cattack = .false.
    music = MUS_evil; musicchange = .true.
  end subroutine cast_start
  subroutine cast_tick()
    integer :: s
    logical :: skip
    ctics = ctics - 1; if (ctics > 0) return
    skip = .false.
    if (st_tics(cstate) == -1 .or. st_next(cstate) == 0) then
      cnum = mod(cnum, 17) + 1; cdeath = .false.
      if (ti_seesnd(cast(cnum)) /= 0) call snd_none(ti_seesnd(cast(cnum)))
      cstate = ti_see(cast(cnum)); cframes = 0
    else
      if (cstate == S_player_attack_1) then
        cattack = .false.; cframes = 0; cstate = ti_see(cast(cnum)); skip = .true.
      else
        cstate = st_next(cstate); cframes = cframes + 1; s = 0
        select case (cstate)
        case (S_player_attack_1); s = SFX_dshtgn
        case (185); s = SFX_pistol
        case (218); s = SFX_shotgn
        case (256); s = SFX_vilatk
        case (336); s = SFX_skeswg
        case (338); s = SFX_skepch
        case (340); s = SFX_skeatk
        case (377, 380, 383); s = SFX_firsht
        case (417, 418, 419); s = SFX_shotgn
        case (454); s = SFX_claw
        case (486); s = SFX_sgtatk
        case (505, 538, 567); s = SFX_firsht
        case (590); s = SFX_sklatk
        case (616, 617); s = SFX_shotgn
        case (648); s = SFX_plasma
        case (685, 687, 689); s = SFX_rlaunc
        case (710); s = SFX_sklatk
        end select
        if (s /= 0) call snd_none(s)
      end if
    end if
    if (.not. skip) then
      if (cframes == 12) then
        cattack = .true.
        if (conmelee) then; cstate = ti_melee(cast(cnum)); else; cstate = ti_missile(cast(cnum)); end if
        conmelee = .not. conmelee
        if (cstate == 0) then
          if (conmelee) then; cstate = ti_melee(cast(cnum)); else; cstate = ti_missile(cast(cnum)); end if
        end if
      end if
      if (cattack) then
        if (cframes == 24 .or. cstate == ti_see(cast(cnum))) then
          cattack = .false.; cframes = 0; cstate = ti_see(cast(cnum))
        end if
      end if
    end if
    ctics = st_tics(cstate); if (ctics == -1) ctics = 15
  end subroutine cast_tick
  logical function finale_key()                            ! a key goes down
    finale_key = fstage == 2
    if (fstage /= 2 .or. cdeath) return
    cdeath = .true.; cstate = ti_death(cast(cnum)); ctics = st_tics(cstate); cframes = 0; cattack = .false.
    if (ti_deathsnd(cast(cnum)) /= 0 .and. .not. ismonster(cast(cnum))) call snd_none(ti_deathsnd(cast(cnum)))
  end function finale_key
  subroutine finale_draw()
    integer :: x, y, i, n, s
    type(pic_t), pointer :: p, q
    character(len=1) :: c
    character(len=:), allocatable :: t
    type(frame_t), pointer :: f
    select case (fstage)
    case (0)
      call tile(scr, 200, fflat)
      x = 10; y = 10
      do i = 1, min(len(ftext), max(0, (fclock - 10)/3))
        c = ftext(i:i)
        if (c == achar(10)) then; x = 10; y = y + 11; cycle; end if
        p => fontpic(c)
        if (.not. associated(p)) then; x = x + 4; cycle; end if
        if (x + p%w > 320) exit
        if (y + p%h <= 200) call patchto(scr, 200, x, y, p)
        x = x + p%w
      end do
    case (1)
      select case (gepisode)
      case (1); if (version >= V_ULT) then; call patch(0, 0, 'CREDIT'); else; call patch(0, 0, 'HELP2'); end if
      case (2); call patch(0, 0, 'VICTORY2')
      case (4); call patch(0, 0, 'ENDPIC')
      case (3)
        p => getpicn('PFUB2'); q => getpicn('PFUB1')
        s = max(0, min(320, 320 - (fclock - 230)/2))
        do x = 0, 319
          n = x + s
          do y = 0, 199
            if (n < 320) then
              if (y < p%h .and. n < p%w) then; if (p%px(y, n) >= 0) scr(x, y) = p%px(y, n); end if
            else
              if (y < q%h .and. n - 320 < q%w) then; if (q%px(y, n-320) >= 0) scr(x, y) = q%px(y, n-320); end if
            end if
          end do
        end do
        if (fclock >= 1130 .and. fclock < 1180) then; call patch(108, 68, 'END0'); flast = 0; end if
        if (fclock >= 1180) then
          n = min(6, (fclock - 1180)/5)
          if (n > flast) then; call snd_none(SFX_pistol); flast = n; end if
          call patch(108, 68, dig('END', n, 1))
        end if
      end select
    case (2)
      call patch(0, 0, trim(bg_val(11)))
      t = text('cast '//trim(castname(cnum)))
      call print(160 - textw(t)/2, 180, t)
      f => spr(st_sprite(cstate))%f(iand(st_frame(cstate), 32767))
      if (f%lmp(0) >= 0) then
        p => getpic(f%lmp(0)); call patchto(scr, 200, 160, 170, p, f%flip(0))
      end if
    end select
  end subroutine finale_draw
end module m_inter
