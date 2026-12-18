! Input reports, who gets them (chapter 01 section 2.2), menus (chapter 10 section 4) and cheats (chapter 01 section 9).
module m_menu
  use iso_fortran_env, only: int8, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use m_sound
  use p_sim
  use g_game
  use v_video
  use r_render
  use ui
  use am_map
  implicit none

  ! report ring
  integer, parameter :: EV_KEYDOWN = 0, EV_KEYUP = 1
  integer :: ev_type(0:63), ev_data(0:63)
  integer :: ev_head = 0, ev_tail = 0

  ! menus
  integer, parameter :: MN_MAIN = 1, MN_EPI = 2, MN_SKILL = 3, MN_OPT = 4, MN_SND = 5, MN_LOAD = 6, MN_SAVE = 7, &
       MN_READ1 = 8, MN_READ2 = 9, NMENUS = 9
  integer, parameter :: MAXITEMS = 8
  type :: menu_t
    integer :: n = 0, x = 0, y = 0, prev = 0, laston = 0
    character(len=8) :: pic(0:MAXITEMS-1) = ' '
    character :: letter(0:MAXITEMS-1) = ' '
    integer :: status(0:MAXITEMS-1) = 1        ! -1 empty, 1 normal, 2 slider
  end type
  type(menu_t) :: menus(NMENUS)
  integer :: curmenu = MN_MAIN, itemon = 0
  integer :: skullcounter = 10, whichskull = 0
  integer :: epi = 0
  ! notes and questions
  logical :: msg_active = .false., msg_needsinput = .false.
  integer :: msg_kind = 0      ! 1 nightmare, 2 end game, 3 quit, 4 quicksave, 5 quickload
  character(len=:), allocatable :: msg_text
  logical :: msg_lastmenuactive = .false.
  ! load / save
  character(len=24) :: savestrings(0:5) = ' '
  logical :: savestatus(0:5) = .false.
  logical :: savestring_enter = .false.
  integer :: savecharindex = 0, saveslot = 0
  character(len=24) :: saveoldstring = ' '
  integer :: quicksaveslot = -1
  integer :: mouse_sens = 5
  integer :: screensize = 6
  ! cheats
  integer :: cheat_prog(NUMCHEATS) = 0
  character(len=2) :: cheat_param(NUMCHEATS) = '  '
  integer :: cheat_nparam(NUMCHEATS) = 0
  logical :: menu_ready = .false.
contains

  subroutine menu_init()
    integer :: i
    menus(MN_MAIN)%n = 6; menus(MN_MAIN)%x = 97; menus(MN_MAIN)%y = 64; menus(MN_MAIN)%prev = 0
    menus(MN_MAIN)%pic(0:5) = [character(len=8) :: 'M_NGAME', 'M_OPTION', 'M_LOADG', 'M_SAVEG', 'M_RDTHIS', 'M_QUITG']
    menus(MN_MAIN)%letter(0:5) = ['n', 'o', 'l', 's', 'r', 'q']
    if (gamemode == ED_COMMERCIAL) then
      menus(MN_MAIN)%pic(4) = 'M_QUITG'; menus(MN_MAIN)%letter(4) = 'q'
      menus(MN_MAIN)%n = 5; menus(MN_MAIN)%y = 72
    end if
    menus(MN_EPI)%n = 3; menus(MN_EPI)%x = 48; menus(MN_EPI)%y = 63; menus(MN_EPI)%prev = MN_MAIN
    menus(MN_EPI)%pic(0:3) = [character(len=8) :: 'M_EPI1', 'M_EPI2', 'M_EPI3', 'M_EPI4']
    menus(MN_EPI)%letter(0:3) = ['k', 't', 'i', 't']
    if (gameversion >= GV_ULTIMATE .and. gamemode /= ED_COMMERCIAL) menus(MN_EPI)%n = 4
    menus(MN_SKILL)%n = 5; menus(MN_SKILL)%x = 48; menus(MN_SKILL)%y = 63; menus(MN_SKILL)%prev = MN_EPI
    if (gamemode == ED_COMMERCIAL) menus(MN_SKILL)%prev = MN_MAIN
    menus(MN_SKILL)%pic(0:4) = [character(len=8) :: 'M_JKILL', 'M_ROUGH', 'M_HURT', 'M_ULTRA', 'M_NMARE']
    menus(MN_SKILL)%letter(0:4) = ['i', 'h', 'h', 'u', 'n']
    menus(MN_SKILL)%laston = 2
    menus(MN_OPT)%n = 8; menus(MN_OPT)%x = 60; menus(MN_OPT)%y = 37; menus(MN_OPT)%prev = MN_MAIN
    menus(MN_OPT)%pic(0:7) = [character(len=8) :: 'M_ENDGAM', 'M_MESSG', 'M_DETAIL', 'M_SCRNSZ', ' ', 'M_MSENS', ' ', &
         'M_SVOL']
    menus(MN_OPT)%letter(0:7) = ['e', 'm', 'g', 's', ' ', 'm', ' ', 's']
    menus(MN_OPT)%status(0:7) = [1, 1, 1, 2, -1, 2, -1, 1]
    menus(MN_SND)%n = 4; menus(MN_SND)%x = 80; menus(MN_SND)%y = 64; menus(MN_SND)%prev = MN_OPT
    menus(MN_SND)%pic(0:3) = [character(len=8) :: 'M_SFXVOL', ' ', 'M_MUSVOL', ' ']
    menus(MN_SND)%letter(0:3) = ['s', ' ', 'm', ' ']
    menus(MN_SND)%status(0:3) = [2, -1, 2, -1]
    do i = MN_LOAD, MN_SAVE
      menus(i)%n = 6; menus(i)%x = 80; menus(i)%y = 54; menus(i)%prev = MN_MAIN
      menus(i)%pic = ' '
      menus(i)%letter(0:5) = ['1', '2', '3', '4', '5', '6']
    end do
    menus(MN_READ1)%n = 1; menus(MN_READ1)%prev = MN_MAIN; menus(MN_READ1)%pic(0) = ' '
    menus(MN_READ2)%n = 1; menus(MN_READ2)%prev = MN_READ1; menus(MN_READ2)%pic(0) = ' '
    if (gameversion < GV_ULTIMATE .and. gamemode /= ED_COMMERCIAL) then
      menus(MN_READ1)%x = 248; menus(MN_READ1)%y = 180      ! help2 first
      menus(MN_READ2)%x = 298; menus(MN_READ2)%y = 170
    else if (gamemode == ED_COMMERCIAL) then
      menus(MN_READ1)%x = 298; menus(MN_READ1)%y = 160
    else
      menus(MN_READ1)%x = 298; menus(MN_READ1)%y = 170
    end if
    screensize = setblocks - 3
    curmenu = MN_MAIN
    itemon = 0
    menu_drawer => m_drawer
    menu_ready = .true.
  end subroutine

  ! ------------------------------------------------------------------ report ring
  subroutine post_event(t, k)
    integer, intent(in) :: t, k
    ev_type(ev_head) = t
    ev_data(ev_head) = k
    ev_head = iand(ev_head + 1, 63)
  end subroutine

  subroutine process_events()
    if (am_feed_cheat_pending) then
      am_feed_cheat_pending = .false.
      if (gamestate == GS_LEVEL) call cheat_responder(0)
    end if
    do while (ev_tail /= ev_head)
      call dispatch(ev_type(ev_tail), ev_data(ev_tail))
      ev_tail = iand(ev_tail + 1, 63)
    end do
  end subroutine

  subroutine dispatch(t, k)
    integer, intent(in) :: t, k
    if (trace) write(*,*) 'event', t, k, 'gametic', gametic, 'menu', menuactive, curmenu, itemon
    if (.not. menu_ready) call menu_init()
    if (m_responder(t, k)) return
    ! looking through another player's eyes
    if (gamestate == GS_LEVEL .and. t == EV_KEYDOWN .and. k == KEY_F12 .and. (deathmatch == 0 .or. singledemo)) then
      do
        displayplayer = iand(displayplayer + 1, 3)
        if (playeringame(displayplayer) .or. displayplayer == consoleplayer) exit
      end do
      return
    end if
    ! title loop
    if (gameaction == GA_NOTHING .and. .not. singledemo .and. (demoplayback .or. gamestate == GS_DEMOSCREEN)) then
      if (t == EV_KEYDOWN) call start_control_panel()
      return
    end if
    if (gamestate == GS_LEVEL) then
      ! Enter shows the last message again (chapter 10 section 2.3)
      if (t == EV_KEYDOWN .and. k == KEY_ENTER .and. .not. chat_on) then
        if (.not. allocated(hu_lastmessage)) hu_lastmessage = ''
        hu_text = hu_lastmessage
        hu_on = .true.
        hu_counter = 140
        return
      end if
      if (t == EV_KEYDOWN) call cheat_responder(k)
      if (am_responder(t, k)) then
        if (am_feed_cheat_pending) then
          am_feed_cheat_pending = .false.
          call cheat_responder(0)
        end if
        return
      end if
      if (am_feed_cheat_pending) then
        am_feed_cheat_pending = .false.
        call cheat_responder(0)
      end if
    end if
    if (gamestate == GS_FINALE .and. t == EV_KEYDOWN) then
      if (finalestage == 2) then
        if (f_cast_responder()) return
      end if
    end if
    ! the player's controls
    if (t == EV_KEYDOWN) then
      if (k == kb_pause) then
        sendpause = .true.
        return
      end if
      if (k >= 0 .and. k <= 255) gamekeydown(k) = .true.
    else
      if (k >= 0 .and. k <= 255) gamekeydown(k) = .false.
    end if
  end subroutine

  ! ------------------------------------------------------------------ menu
  subroutine start_control_panel()
    if (menuactive) return
    menuactive = .true.
    curmenu = MN_MAIN
    itemon = menus(MN_MAIN)%laston
  end subroutine

  subroutine clear_menus()
    menuactive = .false.
    inhelpscreens = .false.
  end subroutine

  subroutine setup_next_menu(m)
    integer, intent(in) :: m
    curmenu = m
    itemon = menus(m)%laston
  end subroutine

  subroutine start_message(s, kind, needsinput)
    character(len=*), intent(in) :: s
    integer, intent(in) :: kind
    logical, intent(in) :: needsinput
    msg_lastmenuactive = menuactive
    msg_active = .true.
    msg_text = s
    msg_kind = kind
    msg_needsinput = needsinput
    menuactive = .true.
  end subroutine

  subroutine local_message(s, prio)
    character(len=*), intent(in) :: s
    logical, intent(in) :: prio
    players(consoleplayer)%message = s
    players(consoleplayer)%hasmessage = .true.
    if (prio) hu_priority = .true.
  end subroutine

  subroutine menu_ticker()
    if (.not. menu_ready) call menu_init()
    skullcounter = skullcounter - 1
    if (skullcounter <= 0) then
      whichskull = ieor(whichskull, 1)
      skullcounter = 8
    end if
  end subroutine

  logical function m_responder(t, k) result(used)
    integer, intent(in) :: t, k
    integer :: i, ch
    used = .false.
    if (t /= EV_KEYDOWN) return
    ch = k
    ! typing a description
    if (savestring_enter) then
      used = .true.
      select case (ch)
      case (KEY_BACKSPACE)
        if (savecharindex > 0) then
          savestrings(saveslot)(savecharindex:savecharindex) = ' '
          savecharindex = savecharindex - 1
        end if
      case (KEY_ESCAPE)
        savestring_enter = .false.
        savestrings(saveslot) = saveoldstring
      case (KEY_ENTER)
        savestring_enter = .false.
        if (savecharindex > 0) call do_save(saveslot)
      case default
        if (ch >= 97 .and. ch <= 122) ch = ch - 32
        if (ch >= 32 .and. ch <= 95 .and. savecharindex < 23) then
          if (text_width(savestrings(saveslot)(1:savecharindex)) < 176) then
            savecharindex = savecharindex + 1
            savestrings(saveslot)(savecharindex:savecharindex) = achar(ch)
          end if
        end if
      end select
      return
    end if
    if (devparm .and. ch == KEY_F1) then
      gameaction = GA_SCREENSHOT
      used = .true.
      return
    end if
    ! note or question
    if (msg_active) then
      if (msg_needsinput .and. .not. (ch == 32 .or. ch == 110 .or. ch == 121 .or. ch == KEY_ESCAPE)) return
      msg_active = .false.
      menuactive = msg_lastmenuactive
      call message_answer(msg_kind, ch == 121)
      if (msg_kind == 3 .and. ch == 121) then
        used = .true.
        return
      end if
      menuactive = .false.
      call s_start_sound(0, SFX_SWTCHX)
      used = .true.
      return
    end if
    if (.not. menuactive) then
      if (ch == KEY_ESCAPE) then
        call start_control_panel()
        call s_start_sound(0, SFX_SWTCHN)
        used = .true.
        return
      end if
      used = .true.
      select case (ch)
      case (KEY_MINUS, KEY_EQUALS)
        if (automapactive .or. chat_on) then
          used = .false.
          return
        end if
        call size_display(merge(0, 1, ch == KEY_MINUS))
        call s_start_sound(0, SFX_STNMOV)
      case (KEY_F1)
        call start_control_panel()
        if (gamemode == ED_COMMERCIAL .or. gameversion >= GV_ULTIMATE) then
          call setup_next_menu(MN_READ1)
        else
          call setup_next_menu(MN_READ1)
        end if
        inhelpscreens = .true.
        itemon = 0
        call s_start_sound(0, SFX_SWTCHN)
      case (KEY_F2)
        call start_control_panel()
        call s_start_sound(0, SFX_SWTCHN)
        call item_save()
      case (KEY_F3)
        call start_control_panel()
        call s_start_sound(0, SFX_SWTCHN)
        call item_load()
      case (KEY_F4)
        call start_control_panel()
        curmenu = MN_SND
        itemon = 0
        call s_start_sound(0, SFX_SWTCHN)
      case (KEY_F5)
        call item_detail()
        call s_start_sound(0, SFX_SWTCHN)
      case (KEY_F6)
        call s_start_sound(0, SFX_SWTCHN)
        call quick_save()
      case (KEY_F7)
        call s_start_sound(0, SFX_SWTCHN)
        call item_end_game()
      case (KEY_F8)
        call item_messages()
        call s_start_sound(0, SFX_SWTCHN)
      case (KEY_F9)
        call s_start_sound(0, SFX_SWTCHN)
        call quick_load()
      case (KEY_F10)
        call s_start_sound(0, SFX_SWTCHN)
        call item_quit()
      case (KEY_F11)
        usegamma = usegamma + 1
        if (usegamma > 4) usegamma = 0
        call local_message(txt('gamma ' // achar(48 + usegamma)), .false.)
        shown_palette = 0
      case default
        used = .false.
      end select
      return
    end if
    ! an open menu
    used = .true.
    associate (m => menus(curmenu))
      select case (ch)
      case (KEY_DOWNARROW)
        do
          itemon = itemon + 1
          if (itemon > m%n - 1) itemon = 0
          call s_start_sound(0, SFX_PSTOP)
          if (m%status(itemon) /= -1) exit
        end do
      case (KEY_UPARROW)
        do
          if (itemon == 0) then
            itemon = m%n - 1
          else
            itemon = itemon - 1
          end if
          call s_start_sound(0, SFX_PSTOP)
          if (m%status(itemon) /= -1) exit
        end do
      case (KEY_LEFTARROW, KEY_RIGHTARROW)
        if (m%status(itemon) == 2) then
          call s_start_sound(0, SFX_STNMOV)
          if (choose(curmenu, itemon, merge(0, 1, ch == KEY_LEFTARROW))) continue
        end if
      case (KEY_ENTER)
        m%laston = itemon
        if (m%status(itemon) == 2) then
          if (choose(curmenu, itemon, 1)) continue
          call s_start_sound(0, SFX_STNMOV)
        else if (m%status(itemon) == 1) then
          if (choose(curmenu, itemon, -1)) call s_start_sound(0, SFX_PISTOL)
        end if
      case (KEY_ESCAPE)
        m%laston = itemon
        call clear_menus()
        call s_start_sound(0, SFX_SWTCHX)
      case (KEY_BACKSPACE)
        m%laston = itemon
        if (m%prev /= 0) then
          if (curmenu == MN_READ1 .and. (gamemode == ED_COMMERCIAL .or. gameversion >= GV_ULTIMATE)) then
            continue
          else
            curmenu = m%prev
            itemon = menus(curmenu)%laston
            inhelpscreens = curmenu == MN_READ1 .or. curmenu == MN_READ2
            call s_start_sound(0, SFX_SWTCHN)
          end if
        end if
      case default
        do i = itemon + 1, m%n - 1
          if (m%letter(i) == achar(ch) .and. m%status(i) /= -1) then
            itemon = i
            call s_start_sound(0, SFX_PSTOP)
            return
          end if
        end do
        do i = 0, itemon
          if (m%letter(i) == achar(ch) .and. m%status(i) /= -1) then
            itemon = i
            call s_start_sound(0, SFX_PSTOP)
            return
          end if
        end do
        used = .false.
      end select
    end associate
  end function

  ! the effect of an item; returns true if it could be chosen (for the sound)
  logical function choose(mn, it, dir) result(ok)
    integer, intent(in) :: mn, it, dir
    ok = .true.
    select case (mn)
    case (MN_MAIN)
      select case (menus(MN_MAIN)%pic(it))
      case ('M_NGAME')
        if (netgame .and. .not. demoplayback) then
          call start_message(txt('note new game in network game'), 0, .false.)
        else if (gamemode == ED_COMMERCIAL) then
          call setup_next_menu(MN_SKILL)
        else
          call setup_next_menu(MN_EPI)
        end if
      case ('M_OPTION')
        call setup_next_menu(MN_OPT)
      case ('M_LOADG')
        call item_load()
      case ('M_SAVEG')
        call item_save()
      case ('M_RDTHIS')
        inhelpscreens = .true.
        call setup_next_menu(MN_READ1)
      case ('M_QUITG')
        call item_quit()
      end select
    case (MN_EPI)
      if (gamemode == ED_SHAREWARE .and. it /= 0) then
        call start_message(txt('note shareware'), 0, .false.)
        call setup_next_menu(MN_READ1)
        return
      end if
      epi = it
      call setup_next_menu(MN_SKILL)
    case (MN_SKILL)
      if (it == 4) then
        call start_message(txt('ask nightmare'), 1, .true.)
        return
      end if
      call g_defered_init_new(it, epi + 1, 1)
      call clear_menus()
    case (MN_OPT)
      select case (it)
      case (0); call item_end_game()
      case (1); call item_messages()
      case (2); call item_detail()
      case (3); call size_display(dir)
      case (5)
        if (dir == 0) then
          if (mouse_sens > 0) mouse_sens = mouse_sens - 1
        else
          if (mouse_sens < 9) mouse_sens = mouse_sens + 1
        end if
      case (7); call setup_next_menu(MN_SND)
      end select
    case (MN_SND)
      if (it == 0) then
        if (dir == 0) then
          if (snd_sfxvolume > 0) snd_sfxvolume = snd_sfxvolume - 1
        else
          if (snd_sfxvolume < 15) snd_sfxvolume = snd_sfxvolume + 1
        end if
      else if (it == 2) then
        if (dir == 0) then
          if (snd_musicvolume > 0) snd_musicvolume = snd_musicvolume - 1
        else
          if (snd_musicvolume < 15) snd_musicvolume = snd_musicvolume + 1
        end if
      end if
    case (MN_LOAD)
      if (.not. savestatus(it)) then
        ok = .false.
        return
      end if
      call g_load_game(it)
      call clear_menus()
    case (MN_SAVE)
      saveslot = it
      savestring_enter = .true.
      saveoldstring = savestrings(it)
      if (savestrings(it) == txt('empty slot')) savestrings(it) = ' '
      savecharindex = len_trim(savestrings(it))
    case (MN_READ1)
      if (gameversion < GV_ULTIMATE .and. gamemode /= ED_COMMERCIAL) then
        call setup_next_menu(MN_READ2)
      else
        inhelpscreens = .false.
        call setup_next_menu(MN_MAIN)
      end if
    case (MN_READ2)
      inhelpscreens = .false.
      call setup_next_menu(MN_MAIN)
    end select
  end function

  subroutine size_display(dir)
    integer, intent(in) :: dir
    if (dir == 0) then
      if (screensize > 0) then
        setblocks = setblocks - 1
        screensize = screensize - 1
      end if
    else
      if (screensize < 8) then
        setblocks = setblocks + 1
        screensize = screensize + 1
      end if
    end if
    setsizeneeded = .true.
  end subroutine

  subroutine item_messages()
    show_messages = .not. show_messages
    if (show_messages) then
      call local_message(txt('messages on'), .true.)
    else
      call local_message(txt('messages off'), .true.)
    end if
  end subroutine

  subroutine item_detail()
    setdetail = 1 - setdetail
    setsizeneeded = .true.
    if (setdetail == 0) then
      call local_message(txt('high detail'), .false.)
    else
      call local_message(txt('low detail'), .false.)
    end if
  end subroutine

  subroutine item_end_game()
    if (.not. usergame) then
      call s_start_sound(0, SFX_OOF)
      return
    end if
    if (netgame) then
      call start_message(txt('note end network game'), 0, .false.)
      return
    end if
    call start_message(txt('ask end game'), 2, .true.)
  end subroutine

  subroutine item_quit()
    character(len=24) :: k
    if (gamemode == ED_COMMERCIAL) then
      write(k, '(a,i1)') 'quit Doom II ', mod(gametic, 8)
    else
      write(k, '(a,i1)') 'quit Doom I ', mod(gametic, 8)
    end if
    call start_message(txt(trim(k)) // achar(10) // achar(10) // txt('quit ending'), 3, .true.)
  end subroutine

  subroutine read_save_strings()
    integer :: i, u, ios
    character(len=24) :: s
    do i = 0, 5
      open(newunit=u, file=save_file_name(i), access='stream', form='unformatted', status='old', iostat=ios)
      if (ios /= 0) then
        savestrings(i) = txt('empty slot')
        savestatus(i) = .false.
        cycle
      end if
      read(u, iostat=ios) s
      close(u)
      if (ios /= 0) then
        savestrings(i) = txt('empty slot')
        savestatus(i) = .false.
        cycle
      end if
      where_zero: block
        integer :: j
        do j = 1, 24
          if (iachar(s(j:j)) == 0) then
            s(j:) = ' '
            exit
          end if
        end do
      end block where_zero
      savestrings(i) = s
      savestatus(i) = .true.
    end do
  end subroutine

  subroutine item_load()
    if (netgame) then
      call start_message(txt('note load in network game'), 0, .false.)
      return
    end if
    call setup_next_menu(MN_LOAD)
    call read_save_strings()
  end subroutine

  subroutine item_save()
    if (.not. usergame) then
      call start_message(txt('note save without game'), 0, .false.)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    call setup_next_menu(MN_SAVE)
    call read_save_strings()
  end subroutine

  subroutine do_save(slot)
    integer, intent(in) :: slot
    savegameslot = slot
    savedescription = savestrings(slot)
    sendsave = .true.
    call clear_menus()
    if (quicksaveslot == -2) quicksaveslot = slot
  end subroutine

  subroutine quick_save()
    if (.not. usergame) then
      call s_start_sound(0, SFX_OOF)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    if (quicksaveslot < 0) then
      call start_control_panel()
      call read_save_strings()
      call setup_next_menu(MN_SAVE)
      quicksaveslot = -2
      return
    end if
    call start_message(subst(txt('ask quicksave'), trim(savestrings(quicksaveslot))), 4, .true.)
  end subroutine

  subroutine quick_load()
    if (netgame) then
      call start_message(txt('note quickload in network game'), 0, .false.)
      return
    end if
    if (quicksaveslot < 0) then
      call start_message(txt('note no quicksave slot'), 0, .false.)
      return
    end if
    call read_save_strings()
    call start_message(subst(txt('ask quickload'), trim(savestrings(quicksaveslot))), 5, .true.)
  end subroutine

  function subst(s, v) result(r)
    character(len=*), intent(in) :: s, v
    character(len=:), allocatable :: r
    integer :: i
    i = index(s, '%s')
    if (i == 0) then
      r = s
    else
      r = s(1:i-1) // v // s(i+2:)
    end if
  end function

  subroutine message_answer(kind, yes)
    integer, intent(in) :: kind
    logical, intent(in) :: yes
    integer :: snd
    integer(int64) :: t0
    integer, parameter :: QS1(0:7) = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, &
         SFX_SGTATK]
    integer, parameter :: QS2(0:7) = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, &
         SFX_SGTATK]
    external :: platform_audio_update, platform_wait
    if (.not. yes) return
    select case (kind)
    case (1)
      call g_defered_init_new(4, epi + 1, 1)
      menus(MN_SKILL)%laston = itemon
    case (2)
      menus(curmenu)%laston = itemon
      call clear_menus()
      call d_start_title()
    case (3)
      if (.not. netgame) then
        if (gamemode == ED_COMMERCIAL) then
          snd = QS2(mod(gametic / 4, 8))
        else
          snd = QS1(mod(gametic / 4, 8))
        end if
        call s_start_sound(0, snd)
        t0 = now_tics()
        do while (now_tics() < t0 + 52)
          call platform_audio_update()
          call platform_wait()
        end do
      end if
      call game_exit(0)
    case (4)
      call do_save(quicksaveslot)
      call s_start_sound(0, SFX_SWTCHX)
    case (5)
      call g_load_game(quicksaveslot)
      call s_start_sound(0, SFX_SWTCHX)
    end select
  end subroutine

  ! quit from the window
  subroutine window_quit()
    if (msg_active .and. msg_kind == 3) call message_answer(3, .true.)
    call message_answer(3, .true.)
  end subroutine

  ! ------------------------------------------------------------------ drawing (sections 4.1, 4.5)
  subroutine write_text(x, y, s)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: s
    integer :: cx, cy, i, c, w
    cx = x; cy = y
    do i = 1, len(s)
      if (s(i:i) == achar(10)) then
        cx = x
        cy = cy + 12
        cycle
      end if
      c = iachar(upper_c(s(i:i)))
      if (c < 33 .or. c > 95) then
        cx = cx + 4
        cycle
      end if
      w = pic_width(hu_font(c))
      if (cx + w > SCREENWIDTH) exit
      call v_draw_patch(cx, cy, hu_font(c))
      cx = cx + w
    end do
  end subroutine

  subroutine m_drawer()
    integer :: nlines, y, i, s, e, x, l
    character(len=:), allocatable :: line
    if (.not. menu_ready) call menu_init()
    inhelpscreens_draw: block
    end block inhelpscreens_draw
    if (msg_active) then
      nlines = 1
      do i = 1, len(msg_text)
        if (msg_text(i:i) == achar(10)) nlines = nlines + 1
      end do
      y = 100 - (nlines * font_height) / 2
      s = 1
      do
        e = index(msg_text(s:), achar(10))
        if (e == 0) then
          line = msg_text(s:)
        else
          line = msg_text(s:s + e - 2)
        end if
        x = 160 - text_width(line) / 2
        call write_text(x, y, line)
        y = y + font_height
        if (e == 0) exit
        s = s + e
      end do
      return
    end if
    if (.not. menuactive) return
    select case (curmenu)
    case (MN_MAIN)
      call dp(94, 2, 'M_DOOM')
    case (MN_EPI)
      call dp(54, 38, 'M_EPISOD')
    case (MN_SKILL)
      call dp(96, 14, 'M_NEWG')
      call dp(54, 38, 'M_SKILL')
    case (MN_OPT)
      call dp(108, 15, 'M_OPTTTL')
      if (show_messages) then
        call dp(180, 53, 'M_MSGON')
      else
        call dp(180, 53, 'M_MSGOFF')
      end if
      if (setdetail == 0) then
        call dp(235, 69, 'M_GDHIGH')
      else
        call dp(235, 69, 'M_GDLOW')
      end if
      call thermo(60, 101, 9, screensize)
      call thermo(60, 133, 10, mouse_sens)
    case (MN_SND)
      call dp(60, 38, 'M_SVOL')
      call thermo(80, 80, 16, snd_sfxvolume)
      call thermo(80, 112, 16, snd_musicvolume)
    case (MN_LOAD, MN_SAVE)
      if (curmenu == MN_LOAD) then
        call dp(72, 28, 'M_LOADG')
      else
        call dp(72, 28, 'M_SAVEG')
      end if
      do i = 0, 5
        y = 54 + 16 * i
        call dp(72, y + 7, 'M_LSLEFT')
        do l = 0, 23
          call dp(80 + 8 * l, y + 7, 'M_LSCNTR')
        end do
        call dp(272, y + 7, 'M_LSRGHT')
        call write_text(80, y, trim(savestrings(i)))
      end do
      if (savestring_enter) then
        call write_text(80 + text_width(savestrings(saveslot)(1:savecharindex)), 54 + 16 * saveslot, '_')
      end if
    case (MN_READ1)
      if (gamemode == ED_COMMERCIAL) then
        call dp(0, 0, 'HELP')
      else if (gameversion < GV_ULTIMATE) then
        call dp(0, 0, 'HELP2')
      else
        call dp(0, 0, 'HELP1')
      end if
    case (MN_READ2)
      call dp(0, 0, 'HELP1')
    end select
    associate (m => menus(curmenu))
      do i = 0, m%n - 1
        if (m%pic(i) /= ' ') then
          if (check_num_for_name(trim(m%pic(i))) >= 0) call dp(m%x, m%y + 16 * i, trim(m%pic(i)))
        end if
      end do
      if (whichskull == 0) then
        call dp(m%x - 32, m%y - 5 + itemon * 16, 'M_SKULL1')
      else
        call dp(m%x - 32, m%y - 5 + itemon * 16, 'M_SKULL2')
      end if
    end associate
  end subroutine

  subroutine thermo(x, y, n, v)
    integer, intent(in) :: x, y, n, v
    integer :: k
    call dp(x, y, 'M_THERML')
    do k = 0, n - 1
      call dp(x + 8 + 8 * k, y, 'M_THERMM')
    end do
    call dp(x + 8 + 8 * n, y, 'M_THERMR')
    call dp(x + 8 + 8 * v, y, 'M_THERMO')
  end subroutine

  ! ------------------------------------------------------------------ cheats (chapter 01 section 9)
  ! offer a key to cheat i; returns true when the cheat is complete
  logical function cheat_check(i, k) result(done)
    integer, intent(in) :: i, k
    integer :: n, np
    done = .false.
    n = len(cheat_code(i)%s)
    np = 0
    if (i == CH_MUS .or. i == CH_CLEV) np = 2
    if (cheat_prog(i) >= n) then
      cheat_nparam(i) = cheat_nparam(i) + 1
      cheat_param(i)(cheat_nparam(i):cheat_nparam(i)) = achar(k)
      if (cheat_nparam(i) == np) then
        done = .true.
        cheat_prog(i) = 0
        cheat_nparam(i) = 0
      end if
      return
    end if
    if (k == iachar(cheat_code(i)%s(cheat_prog(i) + 1:cheat_prog(i) + 1))) then
      cheat_prog(i) = cheat_prog(i) + 1
    else
      cheat_prog(i) = 0
    end if
    if (cheat_prog(i) == n .and. np == 0) then
      done = .true.
      cheat_prog(i) = 0
    end if
  end function

  subroutine cheat_responder(k)
    integer, intent(in) :: k
    integer :: p, m, i, noclip
    logical :: nm
    character(len=64) :: buf
    if (netgame) return
    p = consoleplayer
    m = players(p)%mo
    nm = gameskill == 4
    if (.not. nm) then
      noclip = CH_NOCLIP1
      if (gamemode == ED_COMMERCIAL) noclip = CH_NOCLIP2
      if (cheat_check(CH_GOD, k)) then
        players(p)%cheats = ieor(players(p)%cheats, CF_GODMODE)
        if (iand(players(p)%cheats, CF_GODMODE) /= 0) then
          if (m /= 0) mo(m)%health = 100
          players(p)%health = 100
          call local_message(txt('cheat god mode on'), .false.)
        else
          call local_message(txt('cheat god mode off'), .false.)
        end if
      else if (cheat_check(CH_AMMONOKEY, k)) then
        call give_all(.false.)
        call local_message(txt('cheat weapons'), .false.)
      else if (cheat_check(CH_AMMO, k)) then
        call give_all(.true.)
        call local_message(txt('cheat weapons and keys'), .false.)
      else if (cheat_check(CH_MUS, k)) then
        call cheat_music()
      else if (cheat_check(noclip, k)) then
        players(p)%cheats = ieor(players(p)%cheats, CF_NOCLIP)
        if (iand(players(p)%cheats, CF_NOCLIP) /= 0) then
          call local_message(txt('cheat no clipping on'), .false.)
        else
          call local_message(txt('cheat no clipping off'), .false.)
        end if
      end if
      do i = 0, 5
        if (cheat_check(CH_BEHOLDV + i, k)) then
          if (players(p)%powers(i + 1) == 0) then
            if (give_power(p, i + 1)) continue
          else if (i + 1 /= PW_STRENGTH) then
            players(p)%powers(i + 1) = 1
          else
            players(p)%powers(i + 1) = 0
          end if
          call local_message(txt('cheat power-up toggled'), .false.)
        end if
      end do
      if (cheat_check(CH_BEHOLD, k)) then
        call local_message(txt('cheat power-up list'), .false.)
      else if (cheat_check(CH_CHOPPERS, k)) then
        players(p)%weaponowned(WP_CHAINSAW) = .true.
        players(p)%powers(PW_INVULN) = 1
        call local_message(txt('cheat chainsaw'), .false.)
      else if (cheat_check(CH_MYPOS, k)) then
        if (m /= 0) then
          buf = txt('cheat position')
          call local_message(fmt_pos(txt('cheat position'), mo(m)%angle, mo(m)%x, mo(m)%y), .false.)
        end if
      end if
    end if
    if (cheat_check(CH_CLEV, k)) call cheat_level()
  end subroutine

  function hex(v) result(s)
    integer(int32), intent(in) :: v
    character(len=:), allocatable :: s
    character(len=8) :: b
    write(b, '(z0)') v
    s = lower_s(trim(b))
  end function

  function lower_s(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i
    r = s
    do i = 1, len(s)
      if (s(i:i) >= 'A' .and. s(i:i) <= 'Z') r(i:i) = achar(iachar(s(i:i)) + 32)
    end do
  end function

  function fmt_pos(f, a, x, y) result(r)
    character(len=*), intent(in) :: f
    integer(int32), intent(in) :: a, x, y
    character(len=:), allocatable :: r, rest
    integer :: i, n
    integer(int32) :: vals(3)
    vals = [a, x, y]
    r = ''
    rest = f
    n = 0
    do
      i = index(rest, '%x')
      if (i == 0 .or. n == 3) exit
      n = n + 1
      r = r // rest(1:i-1) // hex(vals(n))
      rest = rest(i+2:)
    end do
    r = r // rest
  end function

  subroutine give_all(keys)
    logical, intent(in) :: keys
    integer :: p, i
    p = consoleplayer
    players(p)%armorpoints = 200
    players(p)%armortype = 2
    players(p)%weaponowned = .true.
    do i = 0, 3
      players(p)%ammo(i) = players(p)%maxammo(i)
    end do
    if (keys) players(p)%cards = .true.
  end subroutine

  subroutine cheat_music()
    integer :: a, b, n
    a = iachar(cheat_param(CH_MUS)(1:1)) - 48
    b = iachar(cheat_param(CH_MUS)(2:2)) - 48
    if (gamemode == ED_COMMERCIAL .or. gameversion < GV_ULTIMATE) then
      n = 10 * a + b
      if (n > 35) then
        call local_message(txt('cheat no such music'), .false.)
        return
      end if
      call local_message(txt('cheat music'), .false.)
      call s_change_music(mus_index('runnin') + n - 1, .true.)
    else
      n = 9 * (a - 1) + (b - 1)
      if (n > 31) then
        call local_message(txt('cheat no such music'), .false.)
        return
      end if
      call local_message(txt('cheat music'), .false.)
      call s_change_music(mus_index('e1m1') + n, .true.)
    end if
  end subroutine

  subroutine cheat_level()
    integer :: ep, map, a, b
    a = iachar(cheat_param(CH_CLEV)(1:1)) - 48
    b = iachar(cheat_param(CH_CLEV)(2:2)) - 48
    if (gamemode == ED_COMMERCIAL) then
      ep = 1
      map = 10 * a + b
      if (map < 1 .or. map > 40) return
    else
      ep = a; map = b
      if (ep < 1 .or. map < 1 .or. map > 9) return
      if (ep > 4 .or. (ep == 4 .and. gameversion < GV_ULTIMATE)) return
      if (gamemode == ED_SHAREWARE .and. ep > 1) return
      if (gamemode == ED_REGISTERED .and. ep > 3) return
    end if
    call local_message(txt('cheat changing level'), .false.)
    call g_defered_init_new(gameskill, ep, map)
  end subroutine
end module m_menu

subroutine d_post_event(t, k)
  use m_menu
  integer, intent(in) :: t, k
  call post_event(t, k)
end subroutine

subroutine d_process_events()
  use m_menu
  call process_events()
end subroutine

subroutine d_menu_ticker()
  use m_menu
  call menu_ticker()
end subroutine

subroutine game_quit_request()
  use m_menu
  call window_quit()
end subroutine
