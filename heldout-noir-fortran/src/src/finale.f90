! Story texts, end pictures and the cast (chapter 10 section 6)
module finale
  use state
  use video
  use sound
  use dehacked
  implicit none
  private
  public :: f_start, f_ticker, f_drawer, f_responder

  integer, parameter :: st_text = 0, st_pic = 1, st_cast = 2
  integer, save :: stage = 0, clock = 0, laststage = 0
  character(len=:), allocatable, save :: text
  character(len=8), save :: flat = ' '
  integer, parameter :: ncast = 17
  integer, parameter :: casttype(0:ncast-1) = [mt_zombieman, mt_shotgun_guy, mt_chaingunner, mt_imp, mt_demon, mt_lost_soul, &
    mt_cacodemon, mt_hell_knight, mt_baron, mt_arachnotron, mt_pain_elemental, mt_revenant, mt_mancubus, mt_arch_vile, &
    mt_spider_mastermind, mt_cyberdemon, mt_player]
  character(len=20), parameter :: castname(0:ncast-1) = [character(len=20) :: 'zombieman', 'shotgun guy', 'chaingunner', 'imp', &
    'demon', 'lost soul', 'cacodemon', 'hell knight', 'baron', 'arachnotron', 'pain elemental', 'revenant', 'mancubus', &
    'arch-vile', 'spider mastermind', 'cyberdemon', 'player']
  integer, save :: cnum = 0, cstate = 0, ctics = 0, cframes = 0
  logical, save :: cdeath = .false., cmelee = .false., cattack = .false.

contains

  subroutine f_start()
    character(len=:), allocatable :: prefix, key
    integer :: k
    character(len=2), parameter :: mapno(5:10) = ['06', '11', '20', '30', '15', '31']
    gameaction = ga_nothing
    gamestate = gs_finale
    viewactive = .false.
    automapactive = .false.
    stage = st_text
    clock = 0
    if (.not. isdoom2()) then
      call s_change_music(mus_victor, .true.)
      k = max(1, min(4, gameepisode))
      key = 'finale E' // itoa(k)
      flat = finale_bg(k)
    else
      call s_change_music(mus_read_m, .true.)
      prefix = 'finale '
      if (mission == gm_plutonia) prefix = 'finale Plutonia '
      if (mission == gm_tnt) prefix = 'finale TNT '
      select case (gamemap)
      case (6); k = 5
      case (11); k = 6
      case (20); k = 7
      case (15); k = 9
      case (31); k = 10
      case default; k = 8
      end select
      flat = finale_bg(k)
      key = prefix // 'MAP' // mapno(k)
    end if
    text = txt(key)
  end subroutine

  subroutine f_ticker()
    integer :: i
    if (isdoom2() .and. clock > 50) then
      do i = 0, 3
        if (players(i)%cmd%buttons /= 0) exit
      end do
      if (i < 4) then
        if (gamemap == 30) then
          call start_cast()
        else
          gameaction = ga_worlddone
        end if
      end if
    end if
    clock = clock + 1
    if (stage == st_cast) then
      call cast_ticker()
      return
    end if
    if (isdoom2()) return
    if (stage == st_text .and. clock > 3*len(text) + 250) then
      clock = 0
      stage = st_pic
      laststage = 0
      force_melt = .true.
      if (gameepisode == 3) call s_change_music(mus_bunny, .false.)
    end if
  end subroutine

  subroutine start_cast()
    force_melt = .true.
    stage = st_cast
    cnum = 0
    cstate = mi_seestate(casttype(0))
    ctics = st_tics(cstate)
    cdeath = .false.; cattack = .false.; cmelee = .false.
    cframes = 0
    call s_change_music(mus_evil, .true.)
  end subroutine

  subroutine cast_ticker()
    integer :: s
    logical :: stopattack
    ctics = ctics - 1
    if (ctics > 0) return
    stopattack = .false.
    if (st_tics(cstate) == -1 .or. st_next(cstate) == 0) then
      cnum = mod(cnum + 1, ncast)
      cdeath = .false.
      if (mi_seesound(casttype(cnum)) /= 0) call s_start_none(mi_seesound(casttype(cnum)))
      cstate = mi_seestate(casttype(cnum))
      cframes = 0
    else if (cstate == 154) then
      stopattack = .true.
    else
      cstate = st_next(cstate)
      cframes = cframes + 1
      select case (cstate)
      case (154); s = sfx_dshtgn
      case (185); s = sfx_pistol
      case (218, 417, 418, 419, 616, 617); s = sfx_shotgn
      case (256); s = sfx_vilatk
      case (336); s = sfx_skeswg
      case (338); s = sfx_skepch
      case (340); s = sfx_skeatk
      case (377, 380, 383, 505, 538, 567); s = sfx_firsht
      case (454); s = sfx_claw
      case (486); s = sfx_sgtatk
      case (590, 710); s = sfx_sklatk
      case (648); s = sfx_plasma
      case (685, 687, 689); s = sfx_rlaunc
      case default; s = 0
      end select
      if (s /= 0) call s_start_none(s)
    end if
    if (.not. stopattack) then
      if (cframes == 12) then
        cattack = .true.
        cstate = attack_state(cmelee)
        cmelee = .not. cmelee
        if (cstate == 0) cstate = attack_state(cmelee)
      end if
      if (cattack) stopattack = cframes == 24 .or. cstate == mi_seestate(casttype(cnum))
    end if
    if (stopattack) then
      cattack = .false.
      cframes = 0
      cstate = mi_seestate(casttype(cnum))
    end if
    ctics = st_tics(cstate)
    if (ctics == -1) ctics = 15
  contains
    integer function attack_state(melee)
      logical, intent(in) :: melee
      attack_state = merge(mi_meleestate(casttype(cnum)), mi_missilestate(casttype(cnum)), melee)
    end function
  end subroutine

  ! A key went down. True if it is used up
  logical function f_responder() result(eaten)
    eaten = stage == st_cast .and. gamestate == gs_finale
    if (.not. eaten .or. cdeath) return
    cdeath = .true.
    cstate = mi_deathstate(casttype(cnum))
    ctics = st_tics(cstate)
    cframes = 0
    cattack = .false.
    if (mi_deathsound(casttype(cnum)) /= 0) call s_start_none(mi_deathsound(casttype(cnum)))
  end function

  subroutine f_drawer()
    select case (stage)
    case (st_text); call draw_text()
    case (st_cast); call draw_cast()
    case (st_pic)
      select case (gameepisode)
      case (1); call draw_name(0, 0, merge('CREDIT', 'HELP2 ', version >= v_ultimate))
      case (2); call draw_name(0, 0, 'VICTORY2')
      case (3); call draw_bunny()
      case (4); call draw_name(0, 0, 'ENDPIC')
      end select
    end select
  end subroutine

  subroutine draw_text()
    integer :: n, i, x, y, w
    call fill_flat(flat)
    n = max(0, (clock - 10)/3)
    x = 10; y = 10
    do i = 1, min(n, len(text))
      if (text(i:i) == achar(10)) then
        x = 10
        y = y + 11
        cycle
      end if
      w = char_width(text(i:i))
      if (iachar(upper(text(i:i))) >= 33 .and. iachar(upper(text(i:i))) <= 95) then
        if (x + w > 320) exit
        call draw_char(x, y, text(i:i))
      end if
      x = x + w
    end do
  end subroutine

  subroutine draw_cast()
    integer :: w, x, i, l
    character(len=:), allocatable :: s
    call draw_name(0, 0, finale_bg(11))
    s = txt('cast ' // trim(castname(cnum)))
    w = text_width(s)
    x = 160 - w/2
    do i = 1, len(s)
      call draw_char(x, 180, s(i:i))
      x = x + char_width(s(i:i))
    end do
    associate (fr => spritedefs(st_sprite(cstate))%f(iand(st_frame(cstate), 32767)))
      l = fr%lump(0)
      call draw_pic(160, 170, l, fr%flip(0))
    end associate
  end subroutine

  subroutine draw_bunny()
    integer :: first, c, n, k
    first = 320 - (clock - 230)/2
    first = max(0, min(320, first))
    do c = 0, 319
      k = first + c
      if (k < 320) then
        call column(get_lump('PFUB2'), k, c)
      else
        call column(get_lump('PFUB1'), k - 320, c)
      end if
    end do
    if (clock < 1130) return
    if (clock < 1180) then
      call draw_name(108, 68, 'END0')
      laststage = 0
      return
    end if
    n = min(6, (clock - 1180)/5)
    if (n > laststage) then
      call s_start_none(sfx_pistol)
      laststage = n
    end if
    call draw_name(108, 68, 'END' // itoa(n))
  contains
    subroutine column(l, from, to)
      integer, intent(in) :: l, from, to
      integer(b1), pointer, contiguous :: p(:)
      integer :: o, t, n, i
      p => lump_data(l)
      if (from >= s16(p, 1)) return
      o = s32(p, 9 + 4*from) + 1
      do
        t = u8(p, o)
        if (t == 255) exit
        n = u8(p, o+1)
        do i = 0, n - 1
          if (t + i < 200) scr((t + i)*320 + to) = u8(p, o + 3 + i)
        end do
        o = o + n + 4
      end do
    end subroutine
  end subroutine
end module finale
