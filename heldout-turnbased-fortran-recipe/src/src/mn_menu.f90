!> Menus, notes, questions, help pages, function keys (10 sec. 4)
submodule (m_ui) mn_menu
  use m_sound
  implicit none

  integer(int32), parameter :: MN_MAIN = 1, MN_EPI = 2, MN_SKILL = 3, MN_OPT = 4, MN_SOUND = 5, MN_LOAD = 6, MN_SAVE = 7, &
                               MN_HELP = 8
  ! routines of items
  integer(int32), parameter :: R_NONE = 0, R_NEWGAME = 1, R_OPTIONS = 2, R_LOADGAME = 3, R_SAVEGAME = 4, R_READTHIS = 5, &
      R_QUIT = 6, R_EPISODE = 7, R_SKILL = 8, R_ENDGAME = 9, R_MESSAGES = 10, R_DETAIL = 11, R_SIZE = 12, R_SENS = 13, &
      R_SOUNDVOL = 14, R_SFXVOL = 15, R_MUSVOL = 16, R_LOADSEL = 17, R_SAVESEL = 18, R_HELPNEXT = 19
  ! message (note/question) responses
  integer(int32), parameter :: MR_NONE = 0, MR_ENDGAME = 1, MR_QUIT = 2, MR_NIGHTMARE = 3, MR_QUICKSAVE = 4, MR_QUICKLOAD = 5

  integer(int32) :: mx(8) = 0, my(8) = 0, mnum(8) = 0, mlast(8) = 0, mprev(8) = 0
  integer(int32) :: mstat(8, 8) = -1, mkey(8, 8) = 0, mrout(8, 8) = 0
  character(len=8) :: mname(8, 8) = ''

  integer(int32) :: currentmenu = MN_MAIN, itemon = 0
  integer(int32) :: skullcounter = 10, whichskull = 0
  integer(int32) :: epi = 0

  logical :: msgtoprint = .false., msgneedsinput = .false., msglastmenuactive = .false.
  integer(int32) :: msgroutine = MR_NONE
  character(len=:), allocatable :: msgstring

  character(len=24) :: savestr(0:5) = ''
  integer(int32) :: savelen(0:5) = 0
  integer(int32) :: saveslot = 0, savecharindex = 0, quicksaveslot = -1
  logical :: savestringenter = .false.
  character(len=24) :: saveoldstring = ''
  integer(int32) :: saveoldlen = 0

  integer(int32) :: mousewait = 0, mousey = 0, lasty = 0, mousex = 0, lastx = 0

  ! help pages
  integer(int32) :: help_npages = 1, help_page = 1
  character(len=8) :: help_name(2) = ''
  integer(int32) :: help_sx(2) = 0, help_sy(2) = 0
  logical :: help_backmain = .true.

contains

  subroutine def_item(menu, i, status, name, key, rout)
    integer(int32), intent(in) :: menu, i, status, rout
    character(len=*), intent(in) :: name
    character(len=1), intent(in) :: key
    mstat(i + 1, menu) = status
    mname(i + 1, menu) = name
    mkey(i + 1, menu) = iachar(key)
    mrout(i + 1, menu) = rout
  end subroutine def_item

  module procedure m_init
    integer(int32) :: i
    mstat = -1; mname = ''; mkey = 0; mrout = 0
    ! main
    mx(MN_MAIN) = 97; my(MN_MAIN) = 64; mprev(MN_MAIN) = 0; mlast(MN_MAIN) = 0
    call def_item(MN_MAIN, 0, 1, 'M_NGAME', 'n', R_NEWGAME)
    call def_item(MN_MAIN, 1, 1, 'M_OPTION', 'o', R_OPTIONS)
    call def_item(MN_MAIN, 2, 1, 'M_LOADG', 'l', R_LOADGAME)
    call def_item(MN_MAIN, 3, 1, 'M_SAVEG', 's', R_SAVEGAME)
    if (gamemode == GM_COMMERCIAL) then
      call def_item(MN_MAIN, 4, 1, 'M_QUITG', 'q', R_QUIT)
      mnum(MN_MAIN) = 5
      my(MN_MAIN) = 72
    else
      call def_item(MN_MAIN, 4, 1, 'M_RDTHIS', 'r', R_READTHIS)
      call def_item(MN_MAIN, 5, 1, 'M_QUITG', 'q', R_QUIT)
      mnum(MN_MAIN) = 6
    end if
    ! episodes
    mx(MN_EPI) = 48; my(MN_EPI) = 63; mprev(MN_EPI) = MN_MAIN; mlast(MN_EPI) = 0
    call def_item(MN_EPI, 0, 1, 'M_EPI1', 'k', R_EPISODE)
    call def_item(MN_EPI, 1, 1, 'M_EPI2', 't', R_EPISODE)
    call def_item(MN_EPI, 2, 1, 'M_EPI3', 'i', R_EPISODE)
    call def_item(MN_EPI, 3, 1, 'M_EPI4', 't', R_EPISODE)
    mnum(MN_EPI) = 3
    if (gamemode == GM_RETAIL) mnum(MN_EPI) = 4
    ! skill
    mx(MN_SKILL) = 48; my(MN_SKILL) = 63
    mprev(MN_SKILL) = MN_EPI
    if (gamemode == GM_COMMERCIAL) mprev(MN_SKILL) = MN_MAIN
    mlast(MN_SKILL) = 2
    call def_item(MN_SKILL, 0, 1, 'M_JKILL', 'i', R_SKILL)
    call def_item(MN_SKILL, 1, 1, 'M_ROUGH', 'h', R_SKILL)
    call def_item(MN_SKILL, 2, 1, 'M_HURT', 'h', R_SKILL)
    call def_item(MN_SKILL, 3, 1, 'M_ULTRA', 'u', R_SKILL)
    call def_item(MN_SKILL, 4, 1, 'M_NMARE', 'n', R_SKILL)
    mnum(MN_SKILL) = 5
    ! options
    mx(MN_OPT) = 60; my(MN_OPT) = 37; mprev(MN_OPT) = MN_MAIN; mlast(MN_OPT) = 0; mnum(MN_OPT) = 8
    call def_item(MN_OPT, 0, 1, 'M_ENDGAM', 'e', R_ENDGAME)
    call def_item(MN_OPT, 1, 1, 'M_MESSG', 'm', R_MESSAGES)
    call def_item(MN_OPT, 2, 1, 'M_DETAIL', 'g', R_DETAIL)
    call def_item(MN_OPT, 3, 2, 'M_SCRNSZ', 's', R_SIZE)
    call def_item(MN_OPT, 4, -1, '', ' ', R_NONE)
    call def_item(MN_OPT, 5, 2, 'M_MSENS', 'm', R_SENS)
    call def_item(MN_OPT, 6, -1, '', ' ', R_NONE)
    call def_item(MN_OPT, 7, 1, 'M_SVOL', 's', R_SOUNDVOL)
    ! sound
    mx(MN_SOUND) = 80; my(MN_SOUND) = 64; mprev(MN_SOUND) = MN_OPT; mlast(MN_SOUND) = 0; mnum(MN_SOUND) = 4
    call def_item(MN_SOUND, 0, 2, 'M_SFXVOL', 's', R_SFXVOL)
    call def_item(MN_SOUND, 1, -1, '', ' ', R_NONE)
    call def_item(MN_SOUND, 2, 2, 'M_MUSVOL', 'm', R_MUSVOL)
    call def_item(MN_SOUND, 3, -1, '', ' ', R_NONE)
    ! load / save
    do i = 0, 5
      call def_item(MN_LOAD, i, 1, '', achar(iachar('1') + i), R_LOADSEL)
      call def_item(MN_SAVE, i, 1, '', achar(iachar('1') + i), R_SAVESEL)
    end do
    mx(MN_LOAD) = 80; my(MN_LOAD) = 54; mprev(MN_LOAD) = MN_MAIN; mlast(MN_LOAD) = 0; mnum(MN_LOAD) = 6
    mx(MN_SAVE) = 80; my(MN_SAVE) = 54; mprev(MN_SAVE) = MN_MAIN; mlast(MN_SAVE) = 0; mnum(MN_SAVE) = 6
    ! help (one item, the skull)
    mnum(MN_HELP) = 1
    call def_item(MN_HELP, 0, 1, '', ' ', R_HELPNEXT)
    currentmenu = MN_MAIN
    itemon = mlast(MN_MAIN)
    do i = 0, 5
      savestr(i) = get_text(TXT_EMPTY_SLOT)
      savelen(i) = len_trim(savestr(i))
    end do
  end procedure m_init

  ! ---------------------------------------------------------------------- helpers
  subroutine snd(sfx)
    integer(int32), intent(in) :: sfx
    call s_startsound(0, sfx)
  end subroutine snd

  module procedure m_startcontrolpanel
    if (menuactive) return
    menuactive = .true.
    currentmenu = MN_MAIN
    itemon = mlast(MN_MAIN)
  end procedure m_startcontrolpanel

  module procedure m_clearmenus
    menuactive = .false.
  end procedure m_clearmenus

  module procedure m_startmessage
    msglastmenuactive = menuactive
    msgtoprint = .true.
    msgroutine = kind
    msgneedsinput = needinput
    msgstring = text
    menuactive = .true.
  end procedure m_startmessage

  subroutine setup_next(m)
    integer(int32), intent(in) :: m
    currentmenu = m
    itemon = mlast(m)
  end subroutine setup_next

  function fmt_s(fmt, s) result(r)
    character(len=*), intent(in) :: fmt, s
    character(len=:), allocatable :: r
    integer :: p
    p = index(fmt, '%s')
    if (p == 0) then
      r = fmt
    else
      r = fmt(1:p-1) // s // fmt(p+2:)
    end if
  end function fmt_s

  subroutine read_save_strings()
    integer(int32) :: i, u, ios, k
    integer(int64) :: sz
    character(len=24) :: b
    do i = 0, 5
      savestr(i) = get_text(TXT_EMPTY_SLOT)
      savelen(i) = len_trim(savestr(i))
      mstat(i + 1, MN_LOAD) = 0
      open (newunit=u, file=ui_savefilename(i), access='stream', form='unformatted', status='old', action='read', iostat=ios)
      if (ios /= 0) cycle
      inquire (unit=u, size=sz)
      if (sz >= 24) then
        read (u, iostat=ios) b
        if (ios == 0) then
          k = index(b, achar(0)) - 1
          if (k < 0) k = 24
          savestr(i) = ''
          if (k > 0) savestr(i) = b(1:k)
          savelen(i) = k
          mstat(i + 1, MN_LOAD) = 1
        end if
      end if
      close (u)
    end do
  end subroutine read_save_strings

  subroutine set_help(viafkey)
    logical, intent(in) :: viafkey
    help_page = 1
    if (gamemode == GM_COMMERCIAL) then
      help_npages = 1
      help_name(1) = 'HELP'
      help_sx(1) = 298
      help_sy(1) = merge(170, 160, gameversion >= GV_FINAL)
      help_backmain = .true.
      if (viafkey .and. gameversion >= GV_FINAL) help_backmain = .false.
    else if (gameversion >= GV_ULTIMATE) then
      help_npages = 1
      help_name(1) = 'HELP1'
      help_sx(1) = 298; help_sy(1) = 170
      help_backmain = .not. viafkey
    else
      help_npages = 2
      help_name(1) = 'HELP2'; help_sx(1) = 248; help_sy(1) = 180
      help_name(2) = 'HELP1'; help_sx(2) = 298; help_sy(2) = 170
      help_backmain = .true.
    end if
    currentmenu = MN_HELP
    itemon = 0
  end subroutine set_help

  ! ---------------------------------------------------------------------- game requests
  subroutine defered_newgame(skill, ep, map)
    integer(int32), intent(in) :: skill, ep, map
    d_skill = skill
    d_episode = ep
    d_map = map
    gameaction = GA_NEWGAME
  end subroutine defered_newgame

  subroutine do_save(slot)
    integer(int32), intent(in) :: slot
    savegameslot = slot
    savedescription = savestr(slot)
    sendsave = .true.
    call m_clearmenus()
    if (quicksaveslot == -2) quicksaveslot = slot
  end subroutine do_save

  subroutine load_select(slot)
    integer(int32), intent(in) :: slot
    loadgameslot = slot
    gameaction = GA_LOADGAME
    call m_clearmenus()
  end subroutine load_select

  ! ---------------------------------------------------------------------- item effects
  subroutine size_display(choice)
    integer(int32), intent(in) :: choice
    select case (choice)
    case (0)
      if (screenblocks > 3) screenblocks = screenblocks - 1
    case (1)
      if (screenblocks < 11) screenblocks = screenblocks + 1
    end select
    ! the slider is 0..8 = screenblocks 3..11; the original clamps the slider (screenSize) and screenblocks together
    ui_setsizeneeded = .true.
  end subroutine size_display

  subroutine change_messages()
    showmessages = .not. showmessages
    if (showmessages) then
      call hu_setmessage(get_text(TXT_MESSAGES_ON), .true.)
    else
      call hu_setmessage(get_text(TXT_MESSAGES_OFF), .true.)
    end if
  end subroutine change_messages

  subroutine change_detail()
    detaillevel = 1 - detaillevel
    ui_setsizeneeded = .true.
    if (detaillevel == 0) then
      players(consoleplayer)%message = get_text(TXT_HIGH_DETAIL)
    else
      players(consoleplayer)%message = get_text(TXT_LOW_DETAIL)
    end if
  end subroutine change_detail

  subroutine end_game()
    if (.not. usergame) then
      call snd(SFX_OOF)
      return
    end if
    if (netgame) then
      call m_startmessage(get_text(TXT_NOTE_END_NETWORK_GAME), .false., MR_NONE)
      return
    end if
    call m_startmessage(get_text(TXT_ASK_END_GAME), .true., MR_ENDGAME)
  end subroutine end_game

  subroutine quit_doom()
    character(len=:), allocatable :: s
    integer(int32) :: n
    n = mod(gametic, 8)
    if (gamemode == GM_COMMERCIAL) then
      s = get_text(TXT_QUIT_DOOM_II_0 + n)
    else
      s = get_text(TXT_QUIT_DOOM_I_0 + n)
    end if
    s = s // achar(10) // achar(10) // get_text(TXT_QUIT_ENDING)
    call m_startmessage(s, .true., MR_QUIT)
  end subroutine quit_doom

  subroutine quit_yes()
    integer(int32) :: n
    integer(int32), parameter :: q1(0:7) = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK]
    integer(int32), parameter :: q2(0:7) = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK]
    if (.not. netgame) then
      n = iand(shifta(gametic, 2), 7)
      if (gamemode == GM_COMMERCIAL) then
        call snd(q2(n))
      else
        call snd(q1(n))
      end if
      ui_quit_delay_ms = 1500
    else
      ui_quit_delay_ms = 0
    end if
    ui_quit_requested = .true.
  end subroutine quit_yes

  module procedure m_quitrequest
    if (msgtoprint .and. msgroutine == MR_QUIT) then
      call quit_yes()
      return
    end if
    if (.not. menuactive .or. .not. msgtoprint) call quit_doom()
  end procedure m_quitrequest

  subroutine new_game()
    if (netgame .and. .not. demoplayback) then
      call m_startmessage(get_text(TXT_NOTE_NEW_GAME_IN_NETWORK_GAME), .false., MR_NONE)
      return
    end if
    if (gamemode == GM_COMMERCIAL) then
      call setup_next(MN_SKILL)
    else
      call setup_next(MN_EPI)
    end if
  end subroutine new_game

  subroutine load_game()
    if (netgame) then
      call m_startmessage(get_text(TXT_NOTE_LOAD_IN_NETWORK_GAME), .false., MR_NONE)
      return
    end if
    call setup_next(MN_LOAD)
    call read_save_strings()
  end subroutine load_game

  subroutine save_game()
    if (.not. usergame) then
      call m_startmessage(get_text(TXT_NOTE_SAVE_WITHOUT_GAME), .false., MR_NONE)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    call setup_next(MN_SAVE)
    call read_save_strings()
  end subroutine save_game

  subroutine quick_save()
    if (.not. usergame) then
      call snd(SFX_OOF)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    if (quicksaveslot < 0) then
      call m_startcontrolpanel()
      call read_save_strings()
      call setup_next(MN_SAVE)
      quicksaveslot = -2
      return
    end if
    call m_startmessage(fmt_s(get_text(TXT_ASK_QUICKSAVE), savestr(quicksaveslot)(1:savelen(quicksaveslot))), .true., MR_QUICKSAVE)
  end subroutine quick_save

  subroutine quick_load()
    if (netgame) then
      call m_startmessage(get_text(TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME), .false., MR_NONE)
      return
    end if
    if (quicksaveslot < 0) then
      call m_startmessage(get_text(TXT_NOTE_NO_QUICKSAVE_SLOT), .false., MR_NONE)
      return
    end if
    call m_startmessage(fmt_s(get_text(TXT_ASK_QUICKLOAD), savestr(quicksaveslot)(1:savelen(quicksaveslot))), .true., MR_QUICKLOAD)
  end subroutine quick_load

  !> routine of an item; choice = item number (or 0/1 for sliders: left/right)
  subroutine do_routine(r, choice)
    integer(int32), intent(in) :: r, choice
    select case (r)
    case (R_NEWGAME); call new_game()
    case (R_OPTIONS); call setup_next(MN_OPT)
    case (R_LOADGAME); call load_game()
    case (R_SAVEGAME); call save_game()
    case (R_READTHIS)
      call set_help(.false.)
    case (R_QUIT); call quit_doom()
    case (R_EPISODE)
      if (gamemode == GM_SHAREWARE .and. choice /= 0) then
        call m_startmessage(get_text(TXT_NOTE_SHAREWARE), .false., MR_NONE)
        call set_help(.false.)
        return
      end if
      epi = choice
      call setup_next(MN_SKILL)
    case (R_SKILL)
      if (choice == SK_NIGHTMARE) then
        call m_startmessage(get_text(TXT_ASK_NIGHTMARE), .true., MR_NIGHTMARE)
        return
      end if
      call defered_newgame(choice, epi + 1, 1)
      call m_clearmenus()
    case (R_ENDGAME); call end_game()
    case (R_MESSAGES); call change_messages()
    case (R_DETAIL); call change_detail()
    case (R_SIZE); call size_display(choice)
    case (R_SENS)
      if (choice == 0) then
        if (mouse_sensitivity > 0) mouse_sensitivity = mouse_sensitivity - 1
      else
        if (mouse_sensitivity < 9) mouse_sensitivity = mouse_sensitivity + 1
      end if
    case (R_SOUNDVOL); call setup_next(MN_SOUND)
    case (R_SFXVOL)
      if (choice == 0) then
        if (sfx_volume > 0) sfx_volume = sfx_volume - 1
      else
        if (sfx_volume < 15) sfx_volume = sfx_volume + 1
      end if
      ui_volumechanged = .true.
    case (R_MUSVOL)
      if (choice == 0) then
        if (music_volume > 0) music_volume = music_volume - 1
      else
        if (music_volume < 15) music_volume = music_volume + 1
      end if
      ui_volumechanged = .true.
    case (R_LOADSEL); call load_select(choice)
    case (R_SAVESEL)
      savestringenter = .true.
      saveslot = choice
      saveoldstring = savestr(choice)
      saveoldlen = savelen(choice)
      if (savestr(choice) == get_text(TXT_EMPTY_SLOT)) then
        savestr(choice) = ''
        savelen(choice) = 0
      end if
      savecharindex = savelen(choice)
    case (R_HELPNEXT)
      if (help_page < help_npages) then
        help_page = help_page + 1
      else
        call setup_next(MN_MAIN)
      end if
    end select
  end subroutine do_routine

  subroutine message_response(ch)
    integer(int32), intent(in) :: ch
    select case (msgroutine)
    case (MR_ENDGAME)
      if (ch == iachar('y')) then
        mlast(currentmenu) = itemon
        call m_clearmenus()
        ui_title_requested = .true.
      end if
    case (MR_QUIT)
      if (ch == iachar('y')) call quit_yes()
    case (MR_NIGHTMARE)
      if (ch == iachar('y')) then
        call defered_newgame(SK_NIGHTMARE, epi + 1, 1)
        call m_clearmenus()
      end if
    case (MR_QUICKSAVE)
      if (ch == iachar('y')) then
        call do_save(quicksaveslot)
        call snd(SFX_SWTCHX)
      end if
    case (MR_QUICKLOAD)
      if (ch == iachar('y')) then
        call load_select(quicksaveslot)
        call snd(SFX_SWTCHX)
      end if
    end select
  end subroutine message_response

  ! ---------------------------------------------------------------------- responder
  module procedure m_responder
    integer(int32) :: ch, i, n
    logical :: found
    eaten = .false.
    ch = -1
    select case (ev%type)
    case (EV_JOYSTICK)
      if (.not. menuactive) return
      if (ev%data3 == -1) then
        ch = KEY_UPARROW
      else if (ev%data3 == 1) then
        ch = KEY_DOWNARROW
      end if
      if (ev%data2 == -1) then
        ch = KEY_LEFTARROW
      else if (ev%data2 == 1) then
        ch = KEY_RIGHTARROW
      end if
      if (iand(ev%data1, 1) /= 0) ch = KEY_ENTER
      if (iand(ev%data1, 2) /= 0) ch = KEY_BACKSPACE
      if (msgtoprint .and. msgneedsinput) then
        if (ch == KEY_ENTER) ch = iachar('y')
        if (ch == KEY_BACKSPACE) ch = iachar('n')
      end if
      if (savestringenter .and. ch == KEY_BACKSPACE .and. iand(ev%data1, 2) /= 0) ch = KEY_ESCAPE
    case (EV_MOUSE)
      if (.not. menuactive) return
      if (mousewait < ui_gettime) then
        mousey = mousey + ev%data3
        if (mousey < lasty - 30) then
          ch = KEY_DOWNARROW
          mousewait = ui_gettime + 5
          lasty = lasty - 30
          mousey = lasty
        else if (mousey > lasty + 30) then
          ch = KEY_UPARROW
          mousewait = ui_gettime + 5
          lasty = lasty + 30
          mousey = lasty
        end if
        mousex = mousex + ev%data2
        if (mousex < lastx - 30) then
          ch = KEY_LEFTARROW
          mousewait = ui_gettime + 5
          lastx = lastx - 30
          mousex = lastx
        else if (mousex > lastx + 30) then
          ch = KEY_RIGHTARROW
          mousewait = ui_gettime + 5
          lastx = lastx + 30
          mousex = lastx
        end if
        if (iand(ev%data1, 1) /= 0) then
          ch = KEY_ENTER
          mousewait = ui_gettime + 15
        end if
        if (iand(ev%data1, 2) /= 0) then
          ch = KEY_BACKSPACE
          mousewait = ui_gettime + 15
        end if
        if (msgtoprint .and. msgneedsinput) then
          if (ch == KEY_ENTER) ch = iachar('y')
          if (ch == KEY_BACKSPACE) ch = iachar('n')
        end if
      end if
    case (EV_KEYDOWN)
      ch = ev%data1
    end select
    if (ch == -1) return

    ! ---- typing a description
    if (savestringenter) then
      eaten = .true.
      select case (ch)
      case (KEY_BACKSPACE)
        if (savecharindex > 0) then
          savecharindex = savecharindex - 1
          savelen(saveslot) = savecharindex
          savestr(saveslot)(savecharindex+1:savecharindex+1) = ' '
        end if
      case (KEY_ESCAPE)
        savestringenter = .false.
        savestr(saveslot) = saveoldstring
        savelen(saveslot) = saveoldlen
      case (KEY_ENTER)
        savestringenter = .false.
        if (savelen(saveslot) > 0) call do_save(saveslot)
      case default
        n = ch
        if (n >= 97 .and. n <= 122) n = n - 32
        if (n /= 32) then
          if (n - HU_FONTSTART < 0 .or. n - HU_FONTSTART >= HU_FONTSIZE) return
        end if
        if (n >= 32 .and. n <= 127 .and. savecharindex < 23 .and. &
            ui_textwidth(savestr(saveslot)(1:savecharindex)) < 22 * 8) then
          savecharindex = savecharindex + 1
          savestr(saveslot)(savecharindex:savecharindex) = achar(n)
          savelen(saveslot) = savecharindex
        end if
      end select
      return
    end if

    ! ---- notes and questions
    if (msgtoprint) then
      if (msgneedsinput) then
        if (.not. (ch == 32 .or. ch == iachar('n') .or. ch == iachar('y') .or. ch == KEY_ESCAPE)) return
      end if
      menuactive = msglastmenuactive
      msgtoprint = .false.
      call message_response(ch)
      menuactive = .false.
      call snd(SFX_SWTCHX)
      eaten = .true.
      return
    end if

    ! ---- developer mode screenshot
    if (devparm .and. ch == KEY_F1) then
      gameaction = GA_SCREENSHOT
      eaten = .true.
      return
    end if

    ! ---- function keys
    if (.not. menuactive) then
      select case (ch)
      case (KEY_MINUS)
        if (automapactive .or. hu_chat_on) return
        call size_display(0)
        call snd(SFX_STNMOV)
        eaten = .true.
      case (KEY_EQUALS)
        if (automapactive .or. hu_chat_on) return
        call size_display(1)
        call snd(SFX_STNMOV)
        eaten = .true.
      case (KEY_F1)
        call m_startcontrolpanel()
        call set_help(.true.)
        call snd(SFX_SWTCHN)
        eaten = .true.
      case (KEY_F2)
        call m_startcontrolpanel()
        call snd(SFX_SWTCHN)
        call save_game()
        eaten = .true.
      case (KEY_F3)
        call m_startcontrolpanel()
        call snd(SFX_SWTCHN)
        call load_game()
        eaten = .true.
      case (KEY_F4)
        call m_startcontrolpanel()
        currentmenu = MN_SOUND
        itemon = 0
        call snd(SFX_SWTCHN)
        eaten = .true.
      case (KEY_F5)
        call change_detail()
        call snd(SFX_SWTCHN)
        eaten = .true.
      case (KEY_F6)
        call snd(SFX_SWTCHN)
        call quick_save()
        eaten = .true.
      case (KEY_F7)
        call snd(SFX_SWTCHN)
        call end_game()
        eaten = .true.
      case (KEY_F8)
        call change_messages()
        call snd(SFX_SWTCHN)
        eaten = .true.
      case (KEY_F9)
        call snd(SFX_SWTCHN)
        call quick_load()
        eaten = .true.
      case (KEY_F10)
        call snd(SFX_SWTCHN)
        call quit_doom()
        eaten = .true.
      case (KEY_F11)
        usegamma = usegamma + 1
        if (usegamma > 4) usegamma = 0
        players(consoleplayer)%message = get_text(TXT_GAMMA_0 + usegamma)
        cur_palette = 0
        eaten = .true.
      case (KEY_ESCAPE)
        call m_startcontrolpanel()
        call snd(SFX_SWTCHN)
        eaten = .true.
      end select
      return
    end if

    ! ---- keys in the menu
    eaten = .true.
    select case (ch)
    case (KEY_DOWNARROW)
      do
        if (itemon + 1 > mnum(currentmenu) - 1) then
          itemon = 0
        else
          itemon = itemon + 1
        end if
        call snd(SFX_PSTOP)
        if (mstat(itemon + 1, currentmenu) /= -1) exit
      end do
    case (KEY_UPARROW)
      do
        if (itemon == 0) then
          itemon = mnum(currentmenu) - 1
        else
          itemon = itemon - 1
        end if
        call snd(SFX_PSTOP)
        if (mstat(itemon + 1, currentmenu) /= -1) exit
      end do
    case (KEY_LEFTARROW)
      if (currentmenu /= MN_HELP) then
        if (mrout(itemon + 1, currentmenu) /= R_NONE .and. mstat(itemon + 1, currentmenu) == 2) then
          call snd(SFX_STNMOV)
          call do_routine(mrout(itemon + 1, currentmenu), 0)
        end if
      end if
    case (KEY_RIGHTARROW)
      if (currentmenu /= MN_HELP) then
        if (mrout(itemon + 1, currentmenu) /= R_NONE .and. mstat(itemon + 1, currentmenu) == 2) then
          call snd(SFX_STNMOV)
          call do_routine(mrout(itemon + 1, currentmenu), 1)
        end if
      end if
    case (KEY_ENTER)
      if (mrout(itemon + 1, currentmenu) /= R_NONE .and. mstat(itemon + 1, currentmenu) /= 0 .and. &
          mstat(itemon + 1, currentmenu) /= -1) then
        mlast(currentmenu) = itemon
        if (mstat(itemon + 1, currentmenu) == 2) then
          call do_routine(mrout(itemon + 1, currentmenu), 1)
          call snd(SFX_STNMOV)
        else
          call do_routine(mrout(itemon + 1, currentmenu), itemon)
          call snd(SFX_PISTOL)
        end if
      end if
    case (KEY_ESCAPE)
      mlast(currentmenu) = itemon
      call m_clearmenus()
      call snd(SFX_SWTCHX)
    case (KEY_BACKSPACE)
      mlast(currentmenu) = itemon
      if (currentmenu == MN_HELP) then
        if (help_page > 1) then
          help_page = help_page - 1
          call snd(SFX_SWTCHN)
        else if (help_backmain) then
          call setup_next(MN_MAIN)
          call snd(SFX_SWTCHN)
        end if
      else if (mprev(currentmenu) /= 0) then
        currentmenu = mprev(currentmenu)
        itemon = mlast(currentmenu)
        call snd(SFX_SWTCHN)
      end if
    case default
      found = .false.
      if (currentmenu /= MN_HELP) then
        do i = itemon + 1, mnum(currentmenu) - 1
          if (mkey(i + 1, currentmenu) == ch) then
            itemon = i
            call snd(SFX_PSTOP)
            found = .true.
            exit
          end if
        end do
        if (.not. found) then
          do i = 0, itemon
            if (mkey(i + 1, currentmenu) == ch) then
              itemon = i
              call snd(SFX_PSTOP)
              found = .true.
              exit
            end if
          end do
        end if
      end if
      if (.not. found) eaten = .false.
    end select
  end procedure m_responder

  ! ---------------------------------------------------------------------- ticker and drawing
  module procedure m_ticker
    skullcounter = skullcounter - 1
    if (skullcounter <= 0) then
      whichskull = 1 - whichskull
      skullcounter = 8
    end if
  end procedure m_ticker

  subroutine drawitem(x, y, name)
    integer(int32), intent(in) :: x, y
    character(len=*), intent(in) :: name
    integer(int32) :: l
    l = ui_lumpcheck(name)
    if (l >= 0) call v_drawpatch(x, y, 0, l)
  end subroutine drawitem

  subroutine draw_thermo(x, y, width, dot)
    integer(int32), intent(in) :: x, y, width, dot
    integer(int32) :: xx, i
    xx = x
    call ui_dp(xx, y, 'M_THERML')
    xx = xx + 8
    do i = 1, width
      call ui_dp(xx, y, 'M_THERMM')
      xx = xx + 8
    end do
    call ui_dp(xx, y, 'M_THERMR')
    call ui_dp(x + 8 + dot * 8, y, 'M_THERMO')
  end subroutine draw_thermo

  subroutine draw_saveload_border(x, y)
    integer(int32), intent(in) :: x, y
    integer(int32) :: i, xx
    xx = x
    call ui_dp(xx - 8, y + 7, 'M_LSLEFT')
    do i = 1, 24
      call ui_dp(xx, y + 7, 'M_LSCNTR')
      xx = xx + 8
    end do
    call ui_dp(xx, y + 7, 'M_LSRGHT')
  end subroutine draw_saveload_border

  module procedure m_drawer
    integer(int32) :: i, x, y, start, nl, w
    character(len=:), allocatable :: line
    mn_inhelpstate = mn_inhelpscreens
    mn_inhelpscreens = .false.
    if (msgtoprint) then
      ! lines centered
      nl = 1
      do i = 1, len(msgstring)
        if (msgstring(i:i) == achar(10)) nl = nl + 1
      end do
      y = 100 - (nl * hu_fontheight) / 2
      start = 1
      do while (start <= len(msgstring))
        i = index(msgstring(start:), achar(10))
        if (i == 0) then
          line = msgstring(start:)
          start = len(msgstring) + 1
        else
          line = msgstring(start:start + i - 2)
          start = start + i
        end if
        x = 160 - ui_textwidth(line) / 2
        call ui_writetext(x, y, line)
        y = y + hu_fontheight
      end do
      return
    end if
    if (.not. menuactive) return
    ! titles
    select case (currentmenu)
    case (MN_MAIN)
      call ui_dp(94, 2, 'M_DOOM')
    case (MN_EPI)
      call ui_dp(54, 38, 'M_EPISOD')
    case (MN_SKILL)
      call ui_dp(96, 14, 'M_NEWG')
      call ui_dp(54, 38, 'M_SKILL')
    case (MN_OPT)
      call ui_dp(108, 15, 'M_OPTTTL')
      if (showmessages) then
        call ui_dp(180, 53, 'M_MSGON')
      else
        call ui_dp(180, 53, 'M_MSGOFF')
      end if
      if (detaillevel == 0) then
        call ui_dp(235, 69, 'M_GDHIGH')
      else
        call ui_dp(235, 69, 'M_GDLOW')
      end if
      call draw_thermo(60, 37 + 16 * 4, 9, screenblocks - 3)
      call draw_thermo(60, 37 + 16 * 6, 10, mouse_sensitivity)
    case (MN_SOUND)
      call ui_dp(60, 38, 'M_SVOL')
      call draw_thermo(80, 64 + 16, 16, sfx_volume)
      call draw_thermo(80, 64 + 48, 16, music_volume)
    case (MN_LOAD)
      call ui_dp(72, 28, 'M_LOADG')
      do i = 0, 5
        call draw_saveload_border(80, 54 + 16 * i)
        call ui_writetext(80, 54 + 16 * i, savestr(i)(1:savelen(i)))
      end do
    case (MN_SAVE)
      call ui_dp(72, 28, 'M_SAVEG')
      do i = 0, 5
        call draw_saveload_border(80, 54 + 16 * i)
        call ui_writetext(80, 54 + 16 * i, savestr(i)(1:savelen(i)))
      end do
      if (savestringenter) then
        w = ui_textwidth(savestr(saveslot)(1:savelen(saveslot)))
        call ui_writetext(80 + w, 54 + 16 * saveslot, '_')
      end if
    case (MN_HELP)
      mn_inhelpscreens = .true.
      call ui_dp(0, 0, help_name(help_page))
      call ui_dp(help_sx(help_page), help_sy(help_page), merge('M_SKULL1', 'M_SKULL2', whichskull == 0))
      return
    end select
    ! items
    x = mx(currentmenu); y = my(currentmenu)
    do i = 0, mnum(currentmenu) - 1
      if (len_trim(mname(i + 1, currentmenu)) > 0) call drawitem(x, y, mname(i + 1, currentmenu))
      y = y + 16
    end do
    ! skull
    call ui_dp(x - 32, my(currentmenu) - 5 + itemon * 16, merge('M_SKULL1', 'M_SKULL2', whichskull == 0))
  end procedure m_drawer

end submodule mn_menu
