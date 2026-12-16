! Menus, questions and help pages (chapter 10 section 4)
module menu
  use state
  use video
  use sound
  use hud
  use saveg
  implicit none
  private
  public :: m_responder, m_ticker, m_drawer, m_open, inhelp, m_quit_request, quit_sound

  integer, parameter :: m_main = 1, m_epis = 2, m_skill = 3, m_options = 4, m_sound = 5, m_load = 6, m_save = 7, &
    m_help1 = 8, m_help2 = 9
  type item_t
    character(len=8) :: pic = ' '
    character :: letter = ' '
    integer :: status = -1                  ! -1 empty, 1 ordinary, 2 slider
  end type
  type menu_t
    integer :: n = 0, x = 0, y = 0, prev = 0, last = 0
    type(item_t) :: it(0:7)
  end type
  type(menu_t), save :: menus(9)
  logical, save :: ready = .false.
  integer, save :: cur = m_main, itemon = 0
  integer, save :: skullcount = 10, skull = 0
  logical, save :: inhelp = .false.
  integer, save :: quicksaveslot = -1
  integer, save :: episode = 0
  ! a note or question
  integer, parameter :: q_none = 0, q_note = 1, q_nightmare = 2, q_endgame = 3, q_quit = 4, q_quicksave = 5, q_quickload = 6
  integer, save :: asking = q_none
  character(len=:), allocatable, save :: question
  integer, save :: quit_sound = 0
  ! saved games
  character(len=24), save :: desc(0:5) = ' ', olddesc = ' '
  logical, save :: present(0:5) = .false.
  logical, save :: typing = .false.
  integer, save :: typeslot = 0, typelen = 0
  ! mouse
  integer, save :: mousewait = 0, mousex = 0, mousey = 0, clock = 0

contains

  subroutine setup()
    integer :: i
    ready = .true.
    menus(m_main) = make(97, 64, 0, [character(len=8) :: 'NGAME', 'OPTION', 'LOADG', 'SAVEG', 'RDTHIS', 'QUITG'], 'nolsrq')
    if (isdoom2()) then
      menus(m_main)%it(4) = menus(m_main)%it(5)
      menus(m_main)%n = 5
      menus(m_main)%y = 72
    end if
    menus(m_epis) = make(48, 63, m_main, [character(len=8) :: 'EPI1', 'EPI2', 'EPI3', 'EPI4'], 'ktit')
    if (version < v_ultimate) menus(m_epis)%n = 3
    menus(m_skill) = make(48, 63, m_epis, [character(len=8) :: 'JKILL', 'ROUGH', 'HURT', 'ULTRA', 'NMARE'], 'ihhun')
    menus(m_skill)%last = 2
    if (isdoom2()) menus(m_skill)%prev = m_main
    menus(m_options) = make(60, 37, m_main, [character(len=8) :: 'ENDGAM', 'MESSG', 'DETAIL', 'SCRNSZ', '', 'MSENS', '', &
      'SVOL'], 'emgs m s')
    menus(m_options)%it(3)%status = 2
    menus(m_options)%it(5)%status = 2
    menus(m_sound) = make(80, 64, m_options, [character(len=8) :: 'SFXVOL', '', 'MUSVOL', ''], 's m ')
    menus(m_sound)%it(0)%status = 2
    menus(m_sound)%it(2)%status = 2
    menus(m_load) = make(80, 54, m_main, [character(len=8) :: '', '', '', '', '', ''], '123456')
    menus(m_save) = menus(m_load)
    menus(m_help1) = make(330, 175, 0, [character(len=8) :: ''], achar(0))
    menus(m_help2) = menus(m_help1)
    if (isdoom2() .and. version < v_final) then
      menus(m_help1)%y = 165
      menus(m_help1)%prev = m_main
    else if (version < v_ultimate) then
      menus(m_help1)%x = 280; menus(m_help1)%y = 185
      menus(m_help1)%prev = m_main
      menus(m_help2)%prev = m_help1
    end if
    do i = 1, 9
      if (menus(i)%prev == 0) cycle
    end do
  contains
    function make(x, y, prev, pics, letters) result(m)
      integer, intent(in) :: x, y, prev
      character(len=8), intent(in) :: pics(:)
      character(len=*), intent(in) :: letters
      type(menu_t) :: m
      integer :: k
      m%x = x; m%y = y; m%prev = prev; m%n = size(pics)
      do k = 1, size(pics)
        m%it(k-1) = item_t(pics(k), letters(k:k), merge(-1, 1, letters(k:k) == ' '))
      end do
    end function
  end subroutine

  subroutine m_open()
    if (.not. ready) call setup()
    if (menuactive) return
    menuactive = .true.
    call switch_to(m_main)
  end subroutine

  subroutine switch_to(m)
    integer, intent(in) :: m
    cur = m
    itemon = menus(m)%last
  end subroutine

  subroutine m_ticker()
    clock = clock + 1
    skullcount = skullcount - 1
    if (skullcount <= 0) then
      skull = ieor(skull, 1)
      skullcount = 8
    end if
  end subroutine

  subroutine ask(kind, s)
    integer, intent(in) :: kind
    character(len=*), intent(in) :: s
    asking = kind
    question = s
    menuactive = .true.
  end subroutine

  subroutine m_quit_request()
    if (.not. ready) call setup()
    if (asking == q_quit) then
      call do_quit()
    else
      call s_start_none(sfx_swtchn)
      call quit_item()
    end if
  end subroutine

  subroutine do_quit()
    integer, parameter :: s1(0:7) = [sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk]
    integer, parameter :: s2(0:7) = [sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk]
    quit_sound = 0
    if (.not. netgame) then
      quit_sound = merge(s2(iand(shiftr(gametic, 2), 7)), s1(iand(shiftr(gametic, 2), 7)), isdoom2())
      call s_start_none(quit_sound)
    end if
    quit_wanted = .true.
  end subroutine

  subroutine quit_item()
    character(len=:), allocatable :: s
    integer :: n
    n = iand(gametic, 7)
    if (isdoom2()) then
      s = txt('quit Doom II ' // itoa(n))
    else
      s = txt('quit Doom I ' // itoa(n))
    end if
    call ask(q_quit, s // achar(10) // achar(10) // txt('quit ending'))
  end subroutine

  subroutine answer(kind, yes)
    integer, intent(in) :: kind
    logical, intent(in) :: yes
    if (.not. yes) return
    select case (kind)
    case (q_nightmare); call begin_game(4)
    case (q_endgame); want_title = .true.
    case (q_quit); call do_quit()
    case (q_quicksave)
      call do_save(quicksaveslot)
      call s_start_none(sfx_swtchx)
    case (q_quickload)
      call do_load(quicksaveslot)
      call s_start_none(sfx_swtchx)
    end select
  end subroutine

  subroutine begin_game(skill)
    integer, intent(in) :: skill
    d_skill = skill
    d_episode = episode + 1
    d_map = 1
    gameaction = ga_newgame
    menuactive = .false.
  end subroutine

  subroutine do_save(slot)
    integer, intent(in) :: slot
    saveslot = slot
    savedescription = desc(slot)
    sendsave = .true.
    menuactive = .false.
    if (quicksaveslot == -2) quicksaveslot = slot
  end subroutine

  subroutine do_load(slot)
    integer, intent(in) :: slot
    loadslot = slot
    gameaction = ga_loadgame
    menuactive = .false.
  end subroutine

  subroutine read_descriptions()
    integer :: i, k, u, ios
    integer(b1) :: b(24)
    do i = 0, 5
      desc(i) = 'empty slot'
      present(i) = .false.
      open (newunit=u, file=save_name(i), access='stream', form='unformatted', status='old', action='read', iostat=ios)
      if (ios /= 0) cycle
      read (u, iostat=ios) b
      close (u)
      if (ios /= 0) cycle
      present(i) = .true.
      desc(i) = ' '
      do k = 1, 24
        if (b(k) == 0) exit
        desc(i)(k:k) = achar(iand(int(b(k)), 255))
      end do
    end do
  end subroutine

  ! The effect of Enter (dir 2), or a step of a slider (dir 0 less, 1 more)
  subroutine choose(m, i, dir)
    integer, intent(in) :: m, i, dir
    select case (m)
    case (m_main)
      select case (menus(m)%it(i)%pic)
      case ('NGAME')
        if (netgame .and. .not. demoplayback) then
          call ask(q_note, txt('note new game in network game'))
        else if (isdoom2()) then
          call switch_to(m_skill)
        else
          call switch_to(m_epis)
        end if
      case ('OPTION'); call switch_to(m_options)
      case ('LOADG'); call load_item()
      case ('SAVEG'); call save_item()
      case ('RDTHIS'); call switch_to(m_help1)
      case ('QUITG'); call quit_item()
      end select
    case (m_epis)
      if (edition == ed_shareware .and. i > 0) then
        call switch_to(m_help1)
        call ask(q_note, txt('note shareware'))
      else
        episode = i
        call switch_to(m_skill)
      end if
    case (m_skill)
      if (i == 4) then
        call ask(q_nightmare, txt('ask nightmare'))
      else
        call begin_game(i)
      end if
    case (m_options)
      select case (i)
      case (0); call end_item()
      case (1); call messages_item()
      case (2); call detail_item()
      case (3); call size_item(dir)
      case (5); cfg_mouse = max(0, min(9, cfg_mouse + merge(-1, 1, dir == 0)))
      case (7); call switch_to(m_sound)
      end select
    case (m_sound)
      if (i == 0) cfg_sfxvol = max(0, min(15, cfg_sfxvol + merge(-1, 1, dir == 0)))
      if (i == 2) cfg_musvol = max(0, min(15, cfg_musvol + merge(-1, 1, dir == 0)))
    case (m_load); if (present(i)) call do_load(i)
    case (m_save)
      typing = .true.
      typeslot = i
      olddesc = desc(i)
      if (.not. present(i)) desc(i) = ' '
    case (m_help1)
      if (menus(m_help1)%x == 280) then
        call switch_to(m_help2)
      else
        call switch_to(m_main)
      end if
    case (m_help2); call switch_to(m_main)
    end select
  end subroutine

  subroutine load_item()
    if (netgame) then
      call ask(q_note, txt('note load in network game'))
      return
    end if
    call switch_to(m_load)
    call read_descriptions()
  end subroutine

  subroutine save_item()
    if (.not. usergame) then
      call ask(q_note, txt('note save without game'))
      return
    end if
    if (gamestate /= gs_level) return
    call switch_to(m_save)
    call read_descriptions()
  end subroutine

  subroutine end_item()
    if (.not. usergame) then
      call s_start_none(sfx_oof)
    else if (netgame) then
      call ask(q_note, txt('note end network game'))
    else
      call ask(q_endgame, txt('ask end game'))
    end if
  end subroutine

  subroutine messages_item()
    cfg_messages = 1 - cfg_messages
    if (cfg_messages == 0) then
      call set_message(consoleplayer, txt('messages off'))
    else
      call set_message(consoleplayer, txt('messages on'))
    end if
    message_priority = .true.
  end subroutine

  subroutine detail_item()
    cfg_detail = 1 - cfg_detail
    setsizeneeded = .true.
    if (cfg_detail == 0) then
      call set_message(consoleplayer, txt('high detail'))
    else
      call set_message(consoleplayer, txt('low detail'))
    end if
  end subroutine

  subroutine size_item(dir)
    integer, intent(in) :: dir
    if (dir == 0) then
      cfg_blocks = max(3, cfg_blocks - 1)
    else
      cfg_blocks = min(11, cfg_blocks + 1)
    end if
    setsizeneeded = .true.
  end subroutine

  subroutine quick_save()
    if (.not. usergame) then
      call s_start_none(sfx_oof)
      return
    end if
    if (gamestate /= gs_level) return
    if (quicksaveslot < 0) then
      call m_open()
      call read_descriptions()
      call switch_to(m_save)
      quicksaveslot = -2
      return
    end if
    call ask(q_quicksave, fill(txt('ask quicksave'), trim(desc(quicksaveslot))))
  end subroutine

  subroutine quick_load()
    if (netgame) then
      call ask(q_note, txt('note quickload in network game'))
    else if (quicksaveslot < 0) then
      call ask(q_note, txt('note no quicksave slot'))
    else
      call ask(q_quickload, fill(txt('ask quickload'), trim(desc(quicksaveslot))))
    end if
  end subroutine

  function fill(s, name) result(r)
    character(len=*), intent(in) :: s, name
    character(len=:), allocatable :: r
    integer :: k
    r = s
    k = index(s, '%s')
    if (k > 0) r = s(1:k-1) // name // s(k+2:)
  end function

  logical function m_responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: key, i, k, n
    if (.not. ready) call setup()
    eaten = .false.
    key = -1
    if (ev%kind == ev_mouse) then
      if (menuactive .and. clock > mousewait) then
        mousey = mousey + ev%y
        if (mousey < -30) then
          key = key_down
          mousewait = clock + 5
          mousey = 0
        else if (mousey > 30) then
          key = key_up
          mousewait = clock + 5
          mousey = 0
        end if
        mousex = mousex + ev%x
        if (mousex < -30) then
          key = key_left
          mousewait = clock + 5
          mousex = 0
        else if (mousex > 30) then
          key = key_right
          mousewait = clock + 5
          mousex = 0
        end if
        if (iand(ev%a, 1) /= 0) then
          key = key_enter
          mousewait = clock + 15
        end if
        if (iand(ev%a, 2) /= 0) then
          key = key_backspace
          mousewait = clock + 15
        end if
      end if
    else if (ev%kind == ev_down) then
      key = ev%a
    end if
    if (key == -1) return
    if (typing) then
      call type_description(key)
      eaten = .true.
      return
    end if
    if (asking /= q_none) then
      if (asking /= q_note) then
        if (key /= 32 .and. key /= key_escape .and. key /= iachar('y') .and. key /= iachar('n')) return
      end if
      k = asking
      asking = q_none
      menuactive = .true.
      call answer(k, key == iachar('y'))
      if (asking == q_none) menuactive = .false.
      call s_start_none(sfx_swtchx)
      eaten = .true.
      return
    end if
    if (devparm .and. key == key_f1) then
      gameaction = ga_screenshot
      eaten = .true.
      return
    end if
    if (.not. menuactive) then
      eaten = .true.
      select case (key)
      case (iachar('-'), iachar('='))
        if (automapactive .or. chat_on) then
          eaten = .false.
          return
        end if
        call size_item(merge(0, 1, key == iachar('-')))
        call s_start_none(sfx_stnmov)
      case (key_f1)
        call m_open()
        call switch_to(m_help1)
        call s_start_none(sfx_swtchn)
      case (key_f2)
        call m_open()
        call s_start_none(sfx_swtchn)
        call save_item()
      case (key_f3)
        call m_open()
        call s_start_none(sfx_swtchn)
        call load_item()
      case (key_f4)
        call m_open()
        call switch_to(m_sound)
        itemon = 0
        call s_start_none(sfx_swtchn)
      case (key_f5)
        call detail_item()
        call s_start_none(sfx_swtchn)
      case (key_f6)
        call s_start_none(sfx_swtchn)
        call quick_save()
      case (key_f7)
        call s_start_none(sfx_swtchn)
        call end_item()
      case (key_f8)
        call messages_item()
        call s_start_none(sfx_swtchn)
      case (key_f9)
        call s_start_none(sfx_swtchn)
        call quick_load()
      case (key_f10)
        call s_start_none(sfx_swtchn)
        call quit_item()
      case (key_f11)
        cfg_gamma = mod(cfg_gamma + 1, 5)
        call set_message(consoleplayer, txt('gamma ' // itoa(cfg_gamma)))
        palnum = 0
      case (key_escape)
        call m_open()
        call s_start_none(sfx_swtchn)
      case default; eaten = .false.
      end select
      return
    end if
    n = menus(cur)%n
    eaten = .true.
    select case (key)
    case (key_down, key_up)
      do
        itemon = modulo(itemon + merge(1, -1, key == key_down), n)
        call s_start_none(sfx_pstop)
        if (menus(cur)%it(itemon)%status /= -1) exit
      end do
    case (key_left, key_right)
      if (menus(cur)%it(itemon)%status == 2) then
        call s_start_none(sfx_stnmov)
        call choose(cur, itemon, merge(0, 1, key == key_left))
      end if
    case (key_enter)
      menus(cur)%last = itemon
      if (menus(cur)%it(itemon)%status == 2) then
        call choose(cur, itemon, 1)
        call s_start_none(sfx_stnmov)
      else if (menus(cur)%it(itemon)%status == 1) then
        if (cur == m_load) then
          if (.not. present(itemon)) return
        end if
        call choose(cur, itemon, 2)
        call s_start_none(sfx_pistol)
      end if
    case (key_escape)
      menus(cur)%last = itemon
      menuactive = .false.
      call s_start_none(sfx_swtchx)
    case (key_backspace)
      menus(cur)%last = itemon
      if (menus(cur)%prev /= 0) then
        call switch_to(menus(cur)%prev)
        call s_start_none(sfx_swtchn)
      end if
    case default
      if (key > 0 .and. key < 128) then
        do i = 1, n
          k = mod(itemon + i, n)
          if (menus(cur)%it(k)%status /= -1 .and. menus(cur)%it(k)%letter == achar(key)) then
            itemon = k
            call s_start_none(sfx_pstop)
            return
          end if
        end do
      end if
      eaten = .false.
    end select
  end function

  subroutine type_description(key)
    integer, intent(in) :: key
    integer :: c, n
    n = len_trim(desc(typeslot))
    if (typelen >= n) n = typelen
    select case (key)
    case (key_backspace)
      if (n > 0) desc(typeslot)(n:n) = ' '
      typelen = max(0, n - 1)
    case (key_escape)
      typing = .false.
      typelen = 0
      desc(typeslot) = olddesc
    case (key_enter)
      typing = .false.
      typelen = 0
      if (len_trim(desc(typeslot)) > 0) then
        present(typeslot) = .true.
        call do_save(typeslot)
      end if
    case default
      c = key
      if (c >= 97 .and. c <= 122) c = c - 32
      if (c >= 32 .and. c <= 95 .and. n < 23) then
        if (text_width(desc(typeslot)(1:n)) < 176) then
          desc(typeslot)(n+1:n+1) = achar(c)
          typelen = n + 1
        end if
      end if
    end select
  end subroutine

  subroutine write_text(x0, y0, s)
    integer, intent(in) :: x0, y0
    character(len=*), intent(in) :: s
    integer :: i, x, y, w, c
    x = x0; y = y0
    do i = 1, len(s)
      if (s(i:i) == achar(10)) then
        x = x0
        y = y + 12
        cycle
      end if
      c = iachar(upper(s(i:i)))
      w = char_width(s(i:i))
      if (c >= 33 .and. c <= 95) then
        if (x + w > 320) exit
        call draw_char(x, y, s(i:i))
      end if
      x = x + w
    end do
  end subroutine

  subroutine slider(x, y, n, v)
    integer, intent(in) :: x, y, n, v
    integer :: k
    call draw_name(x, y, 'M_THERML')
    do k = 0, n - 1
      call draw_name(x + 8 + 8*k, y, 'M_THERMM')
    end do
    call draw_name(x + 8 + 8*n, y, 'M_THERMR')
    call draw_name(x + 8 + 8*v, y, 'M_THERMO')
  end subroutine

  subroutine m_drawer()
    integer :: i, k, y, a, b, n
    if (.not. ready) call setup()
    inhelp = .false.
    if (asking /= q_none) then
      n = 1
      do i = 1, len(question)
        if (question(i:i) == achar(10)) n = n + 1
      end do
      y = 100 - (n*fontheight)/2
      a = 1
      do while (a <= len(question))
        b = index(question(a:), achar(10))
        if (b == 0) then
          b = len(question) + 1
        else
          b = a + b - 1
        end if
        call write_text(160 - text_width(question(a:b-1))/2, y, question(a:b-1))
        y = y + fontheight
        a = b + 1
      end do
      return
    end if
    if (.not. menuactive) return
    select case (cur)
    case (m_main); call draw_name(94, 2, 'M_DOOM')
    case (m_epis); call draw_name(54, 38, 'M_EPISOD')
    case (m_skill)
      call draw_name(96, 14, 'M_NEWG')
      call draw_name(54, 38, 'M_SKILL')
    case (m_options)
      call draw_name(108, 15, 'M_OPTTTL')
      call draw_name(235, 69, merge('M_GDHIGH', 'M_GDLOW ', cfg_detail == 0))
      call draw_name(180, 53, merge('M_MSGOFF', 'M_MSGON ', cfg_messages == 0))
      call slider(60, 133, 10, max(0, min(9, cfg_mouse)))
      call slider(60, 101, 9, cfg_blocks - 3)
    case (m_sound)
      call draw_name(60, 38, 'M_SVOL')
      call slider(80, 80, 16, cfg_sfxvol)
      call slider(80, 112, 16, cfg_musvol)
    case (m_load, m_save)
      call draw_name(72, 28, merge('M_LOADG', 'M_SAVEG', cur == m_load))
      do i = 0, 5
        y = 54 + 16*i
        call draw_name(72, y + 7, 'M_LSLEFT')
        do k = 0, 23
          call draw_name(80 + 8*k, y + 7, 'M_LSCNTR')
        end do
        call draw_name(272, y + 7, 'M_LSRGHT')
        k = len_trim(desc(i))
        if (typing .and. i == typeslot) k = max(k, typelen)
        call write_text(80, y, desc(i)(1:k))
        if (typing .and. i == typeslot) call write_text(80 + text_width(desc(i)(1:k)), y, '_')
      end do
    case (m_help1, m_help2)
      inhelp = .true.
      if (isdoom2() .or. version == v_final .or. version == v_final2) then
        call draw_name(0, 0, 'HELP')
      else if (version >= v_ultimate .or. cur == m_help2) then
        call draw_name(0, 0, 'HELP1')
      else
        call draw_name(0, 0, 'HELP2')
      end if
    end select
    do i = 0, menus(cur)%n - 1
      if (len_trim(menus(cur)%it(i)%pic) == 0) cycle
      if (find_lump('M_' // menus(cur)%it(i)%pic(1:6)) < 0) cycle
      call draw_name(menus(cur)%x, menus(cur)%y + 16*i, 'M_' // menus(cur)%it(i)%pic(1:6))
    end do
    call draw_name(menus(cur)%x - 32, menus(cur)%y - 5 + 16*itemon, merge('M_SKULL1', 'M_SKULL2', skull == 0))
  end subroutine
end module menu
