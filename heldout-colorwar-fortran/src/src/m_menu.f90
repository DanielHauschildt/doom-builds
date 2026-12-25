! The menus (chapter 10 §4).
module m_menu
  use m_sim
  use m_draw
  use m_ctl
  use m_ui
  implicit none
  public
  integer, parameter :: MN_MAIN = 1, MN_EPI = 2, MN_SKILL = 3, MN_OPT = 4, MN_SOUND = 5, MN_LOAD = 6, MN_SAVE = 7, MN_HELP1 = 8, MN_HELP2 = 9
  integer, parameter :: mx(9) = [97, 48, 48, 60, 80, 80, 80, 0, 0], my0(9) = [64, 63, 63, 37, 64, 54, 54, 0, 0]
  integer :: last(9) = [0, 0, 2, 0, 0, 0, 0, 0, 0], cur = MN_MAIN, item = 0
  integer :: skullcount = 10, skull = 0, epi = 0
  ! notes and questions
  integer, parameter :: Q_NOTE = 0, Q_NIGHT = 1, Q_END = 2, Q_QUIT = 3, Q_QSAVE = 4, Q_QLOAD = 5
  integer :: qkind = -1                                    ! -1: none
  character(len=:), allocatable :: qtext
  integer :: quickslot = -1                                ! -1 none yet, -2 the next one is it
  logical :: typing = .false., helpshown = .false., helpkey = .false.
  integer :: typeslot = 0, typelen = 0, quitwait = 0
  character(len=24) :: desc(0:5) = '', olddesc = ''
  logical :: havefile(0:5) = .false.
  integer :: gammapal = 0
  logical :: opened_level = .false.
contains
  integer function items(m)
    integer, intent(in) :: m
    select case (m)
    case (MN_MAIN); items = merge(5, 6, edition == ED_DOOM2)
    case (MN_EPI); items = merge(4, 3, version >= V_ULT)
    case (MN_SKILL); items = 5
    case (MN_OPT); items = 8
    case (MN_SOUND); items = 4
    case (MN_LOAD, MN_SAVE); items = 6
    case default; items = 1
    end select
  end function items
  integer function kind(m, i)                              ! -1 empty, 1 ordinary, 2 slider
    integer, intent(in) :: m, i
    kind = 1
    if (m == MN_OPT) then
      if (i == 4 .or. i == 6) kind = -1
      if (i == 3 .or. i == 5) kind = 2
    else if (m == MN_SOUND) then
      kind = merge(2, -1, mod(i, 2) == 0)
    else if (m == MN_LOAD) then
      if (.not. havefile(i)) kind = 0
    end if
  end function kind
  function letters(m) result(r)
    integer, intent(in) :: m
    character(len=8) :: r
    select case (m)
    case (MN_MAIN); r = merge('nolsq ', 'nolsrq', edition == ED_DOOM2)
    case (MN_EPI); r = 'ktit'
    case (MN_SKILL); r = 'ihhun'
    case (MN_OPT); r = 'emgs m s'
    case (MN_SOUND); r = 's m'
    case (MN_LOAD, MN_SAVE); r = '123456'
    case default; r = ''
    end select
  end function letters
  integer function my(m)
    integer, intent(in) :: m
    my = my0(m); if (m == MN_MAIN .and. edition == ED_DOOM2) my = my + 8
  end function my
  subroutine go(m)
    integer, intent(in) :: m
    cur = m; item = last(m)
  end subroutine go
  subroutine menu_open_()
    if (menu_open) return
    menu_open = .true.; call go(MN_MAIN)
  end subroutine menu_open_
  subroutine menu_tick()
    skullcount = skullcount - 1; if (skullcount <= 0) then; skull = 1 - skull; skullcount = 8; end if
    if (quitwait > 0) then; quitwait = quitwait - 1; if (quitwait == 0) quitting = .true.; end if
  end subroutine menu_tick
  subroutine ask(k, t)
    integer, intent(in) :: k
    character(len=*), intent(in) :: t
    qkind = k; qtext = t; menu_open = .true.
  end subroutine ask
  function fill(key, name) result(r)
    character(len=*), intent(in) :: key, name
    character(len=:), allocatable :: r
    integer :: i
    r = text(key); i = index(r, '%s'); if (i > 0) r = r(1:i-1)//trim(name)//r(i+2:)
  end function fill
  function savefile(n) result(r)
    integer, intent(in) :: n
    character(len=:), allocatable :: r
    r = savedir//'doomsav'//achar(48 + n)//'.dsg'
  end function savefile
  subroutine readdescs()
    integer :: i, u, ios, sz
    character(len=24) :: d
    do i = 0, 5
      havefile(i) = .false.; desc(i) = 'empty slot'
      open (newunit=u, file=savefile(i), access='stream', form='unformatted', status='old', action='read', iostat=ios)
      if (ios /= 0) cycle
      inquire (unit=u, size=sz)
      if (sz >= 24) then
        read (u, iostat=ios) d
        if (ios == 0) then; havefile(i) = .true.; desc(i) = d; if (index(d, achar(0)) > 0) desc(i) = d(1:index(d, achar(0))-1); end if
      end if
      close (u)
    end do
  end subroutine readdescs
  subroutine newgame()
    g_skill = last(MN_SKILL); g_episode = epi + 1; g_map = 1; gaction = GA_NEWGAME
  end subroutine newgame
  subroutine do_load()
    if (netgame) then; call ask(Q_NOTE, text('note load in network game')); return; end if
    call readdescs(); call go(MN_LOAD)
  end subroutine do_load
  subroutine do_save()
    if (.not. usergame) then; call ask(Q_NOTE, text('note save without game')); return; end if
    if (gstate /= GS_LEVEL) return
    call readdescs(); call go(MN_SAVE)
  end subroutine do_save
  subroutine do_end()
    if (.not. usergame) then; call snd_none(SFX_oof); return; end if
    if (netgame) then; call ask(Q_NOTE, text('note end network game')); return; end if
    call ask(Q_END, text('ask end game'))
  end subroutine do_end
  subroutine do_msgs()
    showmsg = 1 - showmsg
    if (showmsg == 0) then; call setmsg(lplayer, text('messages off')); else; call setmsg(lplayer, text('messages on')); end if
    cleanmessage = .true.
  end subroutine do_msgs
  subroutine do_detail()
    detail = 1 - detail; sizechanged = .true.
    if (detail == 0) then; call setmsg(lplayer, text('high detail')); else; call setmsg(lplayer, text('low detail')); end if
  end subroutine do_detail
  subroutine do_size(d)
    integer, intent(in) :: d
    screenblocks = max(3, min(11, screenblocks + d)); sizechanged = .true.
  end subroutine do_size
  subroutine do_quit()
    character(len=:), allocatable :: t
    if (edition == ED_DOOM2) then; t = text('quit Doom II '//achar(48 + mod(gametic, 8))); else; t = text('quit Doom I '//achar(48 + mod(gametic, 8))); end if
    call ask(Q_QUIT, t//achar(10)//achar(10)//text('quit ending'))
  end subroutine do_quit
  subroutine do_help(bykey)
    logical, intent(in) :: bykey
    helpkey = bykey
    if (edition == ED_DOOM2 .or. version >= V_ULT) then; call go(MN_HELP2); else; call go(MN_HELP1); end if
  end subroutine do_help
  subroutine slide(up)
    logical, intent(in) :: up
    integer :: d
    d = merge(1, -1, up)
    if (cur == MN_OPT .and. item == 3) call do_size(d)
    if (cur == MN_OPT .and. item == 5) mousesens = max(0, min(9, mousesens + d))
    if (cur == MN_SOUND .and. item == 0) sfxvol = max(0, min(15, sfxvol + d))
    if (cur == MN_SOUND .and. item == 2) musvol = max(0, min(15, musvol + d))
  end subroutine slide
  subroutine choose()                                      ! Enter on an ordinary item
    integer :: i
    i = item
    select case (cur)
    case (MN_MAIN)
      if (edition == ED_DOOM2 .and. i == 4) i = 5
      select case (i)
      case (0)
        if (netgame .and. .not. demoplay) then; call ask(Q_NOTE, text('note new game in network game')); return; end if
        if (edition == ED_DOOM2) then; epi = 0; call go(MN_SKILL); else; call go(MN_EPI); end if
      case (1); call go(MN_OPT)
      case (2); call do_load()
      case (3); call do_save()
      case (4); call do_help(.false.)
      case (5); call do_quit()
      end select
    case (MN_EPI)
      if (edition == ED_SHAREWARE .and. i > 0) then; call ask(Q_NOTE, text('note shareware')); cur = MN_HELP1; return; end if
      epi = i; call go(MN_SKILL)
    case (MN_SKILL)
      if (i == 4) then; call ask(Q_NIGHT, text('ask nightmare')); return; end if
      last(MN_SKILL) = i; call newgame(); menu_open = .false.
    case (MN_OPT)
      select case (i)
      case (0); call do_end()
      case (1); call do_msgs()
      case (2); call do_detail()
      case (7); call go(MN_SOUND)
      end select
    case (MN_LOAD)
      loadslot = i; gaction = GA_LOADGAME; menu_open = .false.
    case (MN_SAVE)
      typing = .true.; typeslot = i; olddesc = desc(i); if (desc(i) == 'empty slot') desc(i) = ''
      typelen = len_trim(desc(i))
    case (MN_HELP1); call go(MN_HELP2)
    case (MN_HELP2); call go(MN_MAIN)
    end select
  end subroutine choose
  subroutine answer(yes)
    logical, intent(in) :: yes
    integer :: k, s
    integer, parameter :: q1(0:7) = [SFX_pldeth, SFX_dmpain, SFX_popain, 0, SFX_telept, SFX_posit1, SFX_posit3, SFX_sgtatk]
    integer, parameter :: q2(0:7) = [SFX_vilact, SFX_getpow, SFX_boscub, 0, SFX_skeswg, SFX_kntdth, SFX_bspact, SFX_sgtatk]
    k = qkind; qkind = -1; menu_open = .false.
    if (yes) then
      select case (k)
      case (Q_NIGHT); last(MN_SKILL) = 4; call newgame()
      case (Q_END); wanttitle = .true.
      case (Q_QUIT)
        if (netgame) then
          quitting = .true.
        else
          s = iand(shiftr(gametic, 2), 7)
          if (edition == ED_DOOM2) then; s = q2(s); else; s = q1(s); end if
          if (s /= 0) call snd_none(s)
          quitwait = 52
        end if
      case (Q_QSAVE); savedesc = desc(quickslot); saveslot = quickslot; sendsave = .true.; call snd_none(SFX_swtchx)
      case (Q_QLOAD); loadslot = quickslot; gaction = GA_LOADGAME; call snd_none(SFX_swtchx)
      end select
    end if
    call snd_none(SFX_swtchx)
  end subroutine answer
  ! k: scan code, c: its character
  logical function menu_key(k, c)
    integer, intent(in) :: k
    character(len=1), intent(in) :: c
    integer :: i, n
    character(len=8) :: l
    character(len=1) :: u
    menu_key = .true.
    if (qkind >= 0) then
      if (qkind /= Q_NOTE) then
        if (.not. (c == 'y' .or. c == 'n' .or. k == 57 .or. k == 1)) then; menu_key = .false.; return; end if
      end if
      call answer(c == 'y'); return
    end if
    if (typing) then
      select case (k)
      case (28)
        typing = .false.
        if (len_trim(desc(typeslot)) > 0) then
          savedesc = desc(typeslot); saveslot = typeslot; sendsave = .true.; menu_open = .false.
          if (quickslot == -2) quickslot = typeslot
        end if
      case (1); typing = .false.; desc(typeslot) = olddesc
      case (14); if (typelen > 0) then; desc(typeslot)(typelen:typelen) = ' '; typelen = typelen - 1; end if
      case default
        u = upper(c)
        if (iachar(u) >= 32 .and. iachar(u) <= 95 .and. c /= achar(0)) then
          if (typelen < 23 .and. textw(desc(typeslot)(1:typelen)) < 176) then; typelen = typelen + 1; desc(typeslot)(typelen:typelen) = u; end if
        end if
      end select
      return
    end if
    if (devparm .and. k == 59) then; gaction = GA_SHOT; return; end if
    if (.not. menu_open) then
      select case (k)
      case (12, 13)
        if (automap .or. chaton) then; menu_key = .false.; return; end if
        if (view >= 2 .and. gstate == GS_LEVEL) then; zoom = max(0, min(2, zoom + merge(-1, 1, k == 12))); return; end if
        call do_size(merge(-1, 1, k == 12)); call snd_none(SFX_stnmov)
      case (59); menu_open = .true.; call do_help(.true.); call snd_none(SFX_swtchn)
      case (60); call menu_open_(); call snd_none(SFX_swtchn); call do_save()
      case (61); call menu_open_(); call snd_none(SFX_swtchn); call do_load()
      case (62); menu_open = .true.; cur = MN_SOUND; item = 0; call snd_none(SFX_swtchn)
      case (63); call do_detail(); call snd_none(SFX_swtchn)
      case (64); call snd_none(SFX_swtchn); call quicksave()
      case (65); call snd_none(SFX_swtchn); call do_end()
      case (66); call do_msgs(); call snd_none(SFX_swtchn)
      case (67); call snd_none(SFX_swtchn); call quickload()
      case (68); call snd_none(SFX_swtchn); call do_quit()
      case (87); usegamma = mod(usegamma + 1, 5); call setmsg(lplayer, text('gamma '//achar(48 + usegamma))); shownpal = 0
      case (1); call menu_open_(); call snd_none(SFX_swtchn)
      case default; menu_key = .false.
      end select
      return
    end if
    n = items(cur)
    select case (k)
    case (80); do; item = mod(item + 1, n); call snd_none(SFX_pstop); if (kind(cur, item) /= -1) exit; end do
    case (72); do; item = mod(item + n - 1, n); call snd_none(SFX_pstop); if (kind(cur, item) /= -1) exit; end do
    case (75, 77); if (kind(cur, item) == 2) then; call snd_none(SFX_stnmov); call slide(k == 77); end if
    case (28)
      if (kind(cur, item) == 2) then
        last(cur) = item; call slide(.true.); call snd_none(SFX_stnmov)
      else if (kind(cur, item) == 1) then
        last(cur) = item; call choose(); call snd_none(SFX_pistol)
      end if
    case (1); last(cur) = item; menu_open = .false.; call snd_none(SFX_swtchx)
    case (14)
      last(cur) = item
      select case (cur)
      case (MN_EPI, MN_OPT, MN_LOAD, MN_SAVE, MN_HELP1); call go(MN_MAIN)
      case (MN_SKILL); call go(merge(MN_MAIN, MN_EPI, edition == ED_DOOM2))
      case (MN_SOUND); call go(MN_OPT)
      case (MN_HELP2); if (version >= V_ULT) return; call go(merge(MN_MAIN, MN_HELP1, edition == ED_DOOM2))
      case default; return
      end select
      call snd_none(SFX_swtchn)
    case default
      l = letters(cur)
      do i = 1, n
        if (c /= achar(0) .and. c /= ' ' .and. l(mod(item + i, n)+1:mod(item + i, n)+1) == c) then
          item = mod(item + i, n); call snd_none(SFX_pstop); return
        end if
      end do
      menu_key = .false.
    end select
  end function menu_key
  subroutine quicksave()
    if (.not. usergame) then; call snd_none(SFX_oof); return; end if
    if (gstate /= GS_LEVEL) return
    if (quickslot < 0) then
      menu_open = .true.; call readdescs(); call go(MN_SAVE); quickslot = -2; return
    end if
    call ask(Q_QSAVE, fill('ask quicksave', desc(quickslot)))
  end subroutine quicksave
  subroutine quickload()
    if (netgame) then; call ask(Q_NOTE, text('note quickload in network game')); return; end if
    if (quickslot < 0) then; call ask(Q_NOTE, text('note no quicksave slot')); return; end if
    call ask(Q_QLOAD, fill('ask quickload', desc(quickslot)))
  end subroutine quickload
  subroutine thermo(x, y, n, v)
    integer, intent(in) :: x, y, n, v
    integer :: i
    call patch(x, y, 'M_THERML')
    do i = 0, n-1; call patch(x + 8 + 8*i, y, 'M_THERMM'); end do
    call patch(x + 8 + 8*n, y, 'M_THERMR'); call patch(x + 8 + 8*v, y, 'M_THERMO')
  end subroutine thermo
  subroutine menu_draw()
    integer :: i, y, a, b, n, x
    character(len=8) :: nm
    helpshown = .false.
    if (qkind >= 0) then
      n = 1; do i = 1, len(qtext); if (qtext(i:i) == achar(10)) n = n + 1; end do
      y = 100 - (n*fonth)/2; a = 1
      do i = 1, n
        b = index(qtext(a:), achar(10)); if (b == 0) then; b = len(qtext); else; b = a + b - 2; end if
        call print(160 - textw(qtext(a:b))/2, y, qtext(a:b)); y = y + fonth; a = b + 2
        if (a > len(qtext) + 1) exit
      end do
      return
    end if
    if (.not. menu_open) return
    select case (cur)
    case (MN_MAIN); call patch(94, 2, 'M_DOOM')
    case (MN_EPI); call patch(54, 38, 'M_EPISOD')
    case (MN_SKILL); call patch(96, 14, 'M_NEWG'); call patch(54, 38, 'M_SKILL')
    case (MN_OPT)
      call patch(108, 15, 'M_OPTTTL')
      call patch(60 + 175, 37 + 32, merge('M_GDHIGH', 'M_GDLOW ', detail == 0)); call patch(60 + 120, 37 + 16, merge('M_MSGON ', 'M_MSGOFF', showmsg /= 0))
      call thermo(60, 37 + 96, 10, mousesens); call thermo(60, 37 + 64, 9, screenblocks - 3)
    case (MN_SOUND); call patch(60, 38, 'M_SVOL'); call thermo(80, 80, 16, sfxvol); call thermo(80, 112, 16, musvol)
    case (MN_LOAD, MN_SAVE)
      call patch(72, 28, merge('M_LOADG', 'M_SAVEG', cur == MN_LOAD))
      do i = 0, 5
        y = 54 + 16*i
        call patch(72, y + 7, 'M_LSLEFT'); do x = 0, 23; call patch(80 + 8*x, y + 7, 'M_LSCNTR'); end do
        call patch(272, y + 7, 'M_LSRGHT'); call print(80, y, trim(desc(i)))
        if (typing .and. i == typeslot) call print(80 + textw(desc(i)(1:typelen)), y, '_')
      end do
    case (MN_HELP1); helpshown = .true.; call patch(0, 0, 'HELP2'); call patch(248, 180, skullname()); return
    case (MN_HELP2)
      helpshown = .true.
      if (edition == ED_DOOM2 .or. version >= V_FINAL) then; call patch(0, 0, 'HELP'); else; call patch(0, 0, 'HELP1'); end if
      call patch(298, merge(160, 170, edition == ED_DOOM2 .and. version < V_FINAL), skullname()); return
    end select
    do i = 0, items(cur)-1
      nm = ''
      select case (cur)
      case (MN_MAIN)
        a = i; if (edition == ED_DOOM2 .and. i == 4) a = 5
        select case (a)
        case (0); nm = 'M_NGAME'
        case (1); nm = 'M_OPTION'
        case (2); nm = 'M_LOADG'
        case (3); nm = 'M_SAVEG'
        case (4); nm = 'M_RDTHIS'
        case (5); nm = 'M_QUITG'
        end select
      case (MN_EPI); nm = 'M_EPI'//achar(49 + i)
      case (MN_SKILL)
        select case (i)
        case (0); nm = 'M_JKILL'
        case (1); nm = 'M_ROUGH'
        case (2); nm = 'M_HURT'
        case (3); nm = 'M_ULTRA'
        case (4); nm = 'M_NMARE'
        end select
      case (MN_OPT)
        select case (i)
        case (0); nm = 'M_ENDGAM'
        case (1); nm = 'M_MESSG'
        case (2); nm = 'M_DETAIL'
        case (3); nm = 'M_SCRNSZ'
        case (5); nm = 'M_MSENS'
        case (7); nm = 'M_SVOL'
        end select
      case (MN_SOUND)
        if (i == 0) nm = 'M_SFXVOL'
        if (i == 2) nm = 'M_MUSVOL'
      end select
      if (nm /= '') then; if (findlump(nm) >= 0) call patch(mx(cur), my(cur) + 16*i, nm); end if
    end do
    call patch(mx(cur) - 32, my(cur) - 5 + 16*item, skullname())
  contains
    function skullname() result(r)
      character(len=8) :: r
      r = merge('M_SKULL1', 'M_SKULL2', skull == 0)
    end function skullname
  end subroutine menu_draw
end module m_menu
