! ---------------------------------------------------------------------------------------------
! Menus, notes, questions, function keys, help pages (chapter 10 §4).
! ---------------------------------------------------------------------------------------------

  subroutine set_item(m, i, name, status, key)
    integer, intent(in) :: m, i, status
    character(len=*), intent(in) :: name, key
    it_name(i, m) = name
    it_status(i, m) = status
    if (len(key) > 0) then
      it_key(i, m) = iachar(key(1:1))
    else
      it_key(i, m) = 0
    end if
  end subroutine

  subroutine M_Init()
    integer :: i
    character(len=1) :: d
    ! main
    mn_numitems(MN_MAIN) = 6; mn_x(MN_MAIN) = 97; mn_y(MN_MAIN) = 64; mn_prev(MN_MAIN) = 0
    call set_item(MN_MAIN, 0, 'M_NGAME', 1, 'n')
    call set_item(MN_MAIN, 1, 'M_OPTION', 1, 'o')
    call set_item(MN_MAIN, 2, 'M_LOADG', 1, 'l')
    call set_item(MN_MAIN, 3, 'M_SAVEG', 1, 's')
    call set_item(MN_MAIN, 4, 'M_RDTHIS', 1, 'r')
    call set_item(MN_MAIN, 5, 'M_QUITG', 1, 'q')
    ! episodes
    mn_numitems(MN_EPI) = 4; mn_x(MN_EPI) = 48; mn_y(MN_EPI) = 63; mn_prev(MN_EPI) = MN_MAIN
    call set_item(MN_EPI, 0, 'M_EPI1', 1, 'k')
    call set_item(MN_EPI, 1, 'M_EPI2', 1, 't')
    call set_item(MN_EPI, 2, 'M_EPI3', 1, 'i')
    call set_item(MN_EPI, 3, 'M_EPI4', 1, 't')
    ! skill
    mn_numitems(MN_NEW) = 5; mn_x(MN_NEW) = 48; mn_y(MN_NEW) = 63; mn_prev(MN_NEW) = MN_EPI
    mn_laston(MN_NEW) = 2
    call set_item(MN_NEW, 0, 'M_JKILL', 1, 'i')
    call set_item(MN_NEW, 1, 'M_ROUGH', 1, 'h')
    call set_item(MN_NEW, 2, 'M_HURT', 1, 'h')
    call set_item(MN_NEW, 3, 'M_ULTRA', 1, 'u')
    call set_item(MN_NEW, 4, 'M_NMARE', 1, 'n')
    ! options
    mn_numitems(MN_OPT) = 8; mn_x(MN_OPT) = 60; mn_y(MN_OPT) = 37; mn_prev(MN_OPT) = MN_MAIN
    call set_item(MN_OPT, 0, 'M_ENDGAM', 1, 'e')
    call set_item(MN_OPT, 1, 'M_MESSG', 1, 'm')
    call set_item(MN_OPT, 2, 'M_DETAIL', 1, 'g')
    call set_item(MN_OPT, 3, 'M_SCRNSZ', 2, 's')
    call set_item(MN_OPT, 4, '', -1, '')
    call set_item(MN_OPT, 5, 'M_MSENS', 2, 'm')
    call set_item(MN_OPT, 6, '', -1, '')
    call set_item(MN_OPT, 7, 'M_SVOL', 1, 's')
    ! sound
    mn_numitems(MN_SND) = 4; mn_x(MN_SND) = 80; mn_y(MN_SND) = 64; mn_prev(MN_SND) = MN_OPT
    call set_item(MN_SND, 0, 'M_SFXVOL', 2, 's')
    call set_item(MN_SND, 1, '', -1, '')
    call set_item(MN_SND, 2, 'M_MUSVOL', 2, 'm')
    call set_item(MN_SND, 3, '', -1, '')
    ! load / save
    do i = 0, 5
      write(d, '(i1)') i + 1
      call set_item(MN_LOAD, i, '', 1, d)
      call set_item(MN_SAVE, i, '', 1, d)
    end do
    mn_numitems(MN_LOAD) = 6; mn_x(MN_LOAD) = 80; mn_y(MN_LOAD) = 54; mn_prev(MN_LOAD) = MN_MAIN
    mn_numitems(MN_SAVE) = 6; mn_x(MN_SAVE) = 80; mn_y(MN_SAVE) = 54; mn_prev(MN_SAVE) = MN_MAIN
    ! help pages
    mn_numitems(MN_READ1) = 1; mn_x(MN_READ1) = 280; mn_y(MN_READ1) = 185; mn_prev(MN_READ1) = MN_MAIN
    call set_item(MN_READ1, 0, '', 1, '')
    mn_numitems(MN_READ2) = 1; mn_x(MN_READ2) = 330; mn_y(MN_READ2) = 175; mn_prev(MN_READ2) = MN_READ1
    call set_item(MN_READ2, 0, '', 1, '')
    select case (gamemode)
    case (GM_COMMERCIAL)
      call set_item(MN_MAIN, 4, 'M_QUITG', 1, 'q')
      mn_numitems(MN_MAIN) = 5
      mn_y(MN_MAIN) = mn_y(MN_MAIN) + 8
      mn_prev(MN_NEW) = MN_MAIN
      mn_x(MN_READ1) = 330; mn_y(MN_READ1) = 165
    case (GM_SHAREWARE, GM_REGISTERED)
      mn_numitems(MN_EPI) = 3
    case default
      mn_prev(MN_READ2) = 0       ! Ultimate Doom: one page, Backspace does nothing
    end select
    currentmenu = MN_MAIN
    menuactive = .false.
    itemon = mn_laston(currentmenu)
    whichskull = 0
    skullanimcounter = 10
    msg_active = .false.
    msg_lastmenuactive = menuactive
    msg_string = ''
  end subroutine

  ! menu animation, once per time step (not during a melt)
  subroutine M_Ticker()
    menu_time = menu_time + 1
    skullanimcounter = skullanimcounter - 1
    if (skullanimcounter <= 0) then
      whichskull = ieor(whichskull, 1)
      skullanimcounter = 8
    end if
  end subroutine

  subroutine M_StartControlPanel()
    if (menuactive) return
    menuactive = .true.
    currentmenu = MN_MAIN
    itemon = mn_laston(currentmenu)
  end subroutine

  subroutine M_ClearMenus()
    menuactive = .false.
  end subroutine

  subroutine M_SetupNextMenu(m)
    integer, intent(in) :: m
    currentmenu = m
    itemon = mn_laston(m)
  end subroutine

  subroutine M_StartMessage(s, routine, input)
    character(len=*), intent(in) :: s
    integer, intent(in) :: routine
    logical, intent(in) :: input
    msg_lastmenuactive = menuactive
    msg_active = .true.
    msg_string = s
    msg_routine = routine
    msg_needsinput = input
    menuactive = .true.
  end subroutine

  ! text with %s replaced
  function fmt_s(t, a) result(r)
    character(len=*), intent(in) :: t, a
    character(len=:), allocatable :: r
    integer :: k
    k = index(t, '%s')
    if (k == 0) then
      r = t
    else
      r = t(1:k-1) // a // t(k+2:)
    end if
  end function

  ! ---- save descriptions ----
  subroutine M_ReadSaveStrings()
    integer :: i, u, ios, n, k
    integer(int8) :: buf(24)
    character(len=1) :: d
    logical :: ex
    do i = 0, 5
      write(d, '(i1)') i
      inquire(file=trim(savedir) // '/doomsav' // d // '.dsg', exist=ex)
      n = 0
      if (ex) then
        open(newunit=u, file=trim(savedir) // '/doomsav' // d // '.dsg', access='stream', form='unformatted', &
             status='old', action='read', iostat=ios)
        if (ios == 0) then
          inquire(unit=u, size=n)
          n = min(n, 24)
          buf = 0
          if (n > 0) read(u, iostat=ios) buf(1:n)
          close(u)
        else
          ex = .false.
        end if
      end if
      if (.not. ex) then
        savegamestrings(i) = txt_orig(TXT_EMPTY_SLOT)%s
        it_status(i, MN_LOAD) = 0
        cycle
      end if
      savegamestrings(i) = ' '
      do k = 1, n
        if (buf(k) == 0) exit
        savegamestrings(i)(k:k) = achar(ub(buf(k)))
      end do
      if (n < 24) then
        it_status(i, MN_LOAD) = 0
      else
        it_status(i, MN_LOAD) = 1
      end if
    end do
  end subroutine

  integer function savelen(i)
    integer, intent(in) :: i
    if (savestringenter .and. i == saveslot) then
      savelen = savecharindex
    else
      savelen = len_trim(savegamestrings(i))
    end if
  end function

  ! ---- item effects ----
  subroutine M_NewGame()
    if (netgame .and. .not. demoplayback) then
      call M_StartMessage(txt(TXT_NOTE_NEW_GAME_IN_NETWORK_GAME)%s, MR_NONE, .false.)
      return
    end if
    if (gamemode == GM_COMMERCIAL) then
      call M_SetupNextMenu(MN_NEW)
    else
      call M_SetupNextMenu(MN_EPI)
    end if
  end subroutine

  subroutine M_Episode(choice0)
    integer, intent(in) :: choice0
    integer :: choice
    choice = choice0
    if (gamemode == GM_SHAREWARE .and. choice /= 0) then
      call M_StartMessage(txt(TXT_NOTE_SHAREWARE)%s, MR_NONE, .false.)
      call M_SetupNextMenu(MN_READ1)
      return
    end if
    if (gamemode == GM_REGISTERED .and. choice > 2) choice = 0
    menu_epi = choice
    call M_SetupNextMenu(MN_NEW)
  end subroutine

  subroutine start_new_game(skill)
    integer, intent(in) :: skill
    d_skill = skill
    if (gamemode == GM_COMMERCIAL) then
      d_episode = 1
    else
      d_episode = menu_epi + 1
    end if
    d_map = 1
    req_newgame = .true.
  end subroutine

  subroutine M_ChooseSkill(choice)
    integer, intent(in) :: choice
    if (choice == 4) then
      call M_StartMessage(txt(TXT_ASK_NIGHTMARE)%s, MR_NIGHTMARE, .true.)
      return
    end if
    call start_new_game(choice)
    call M_ClearMenus()
  end subroutine

  subroutine M_EndGame()
    if (.not. usergame) then
      call S_StartSound(0, sfx_oof)
      return
    end if
    if (netgame) then
      call M_StartMessage(txt(TXT_NOTE_END_NETWORK_GAME)%s, MR_NONE, .false.)
      return
    end if
    call M_StartMessage(txt(TXT_ASK_END_GAME)%s, MR_ENDGAME, .true.)
  end subroutine

  subroutine M_ChangeMessages()
    showMessages = 1 - showMessages
    if (showMessages == 0) then
      call set_message(consoleplayer, txt(TXT_MESSAGES_OFF)%s)
    else
      call set_message(consoleplayer, txt(TXT_MESSAGES_ON)%s)
    end if
    message_priority = .true.
  end subroutine

  subroutine M_ChangeDetail()
    detaillevel = 1 - detaillevel
    call R_SetViewSize(screenblocks, detaillevel)
    if (detaillevel == 0) then
      call set_message(consoleplayer, txt(TXT_HIGH_DETAIL)%s)
    else
      call set_message(consoleplayer, txt(TXT_LOW_DETAIL)%s)
    end if
  end subroutine

  subroutine M_SizeDisplay(choice)
    integer, intent(in) :: choice
    if (choice == 0) then
      if (screenblocks - 3 > 0) screenblocks = screenblocks - 1
    else
      if (screenblocks - 3 < 8) screenblocks = screenblocks + 1
    end if
    call R_SetViewSize(screenblocks, detaillevel)
  end subroutine

  subroutine M_ChangeSensitivity(choice)
    integer, intent(in) :: choice
    if (choice == 0) then
      if (mouseSensitivity > 0) mouseSensitivity = mouseSensitivity - 1
    else
      if (mouseSensitivity < 9) mouseSensitivity = mouseSensitivity + 1
    end if
  end subroutine

  subroutine M_SfxVol(choice)
    integer, intent(in) :: choice
    if (choice == 0) then
      if (sfxVolume > 0) sfxVolume = sfxVolume - 1
    else
      if (sfxVolume < 15) sfxVolume = sfxVolume + 1
    end if
  end subroutine

  subroutine M_MusicVol(choice)
    integer, intent(in) :: choice
    if (choice == 0) then
      if (musicVolume > 0) musicVolume = musicVolume - 1
    else
      if (musicVolume < 15) musicVolume = musicVolume + 1
    end if
  end subroutine

  subroutine M_LoadGame()
    if (netgame) then
      call M_StartMessage(txt(TXT_NOTE_LOAD_IN_NETWORK_GAME)%s, MR_NONE, .false.)
      return
    end if
    call M_SetupNextMenu(MN_LOAD)
    call M_ReadSaveStrings()
  end subroutine

  subroutine M_LoadSelect(choice)
    integer, intent(in) :: choice
    req_slot = choice
    req_loadgame = .true.
    call M_ClearMenus()
  end subroutine

  subroutine M_SaveGame()
    if (.not. usergame) then
      call M_StartMessage(txt(TXT_NOTE_SAVE_WITHOUT_GAME)%s, MR_NONE, .false.)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    call M_SetupNextMenu(MN_SAVE)
    call M_ReadSaveStrings()
  end subroutine

  subroutine M_SaveSelect(choice)
    integer, intent(in) :: choice
    savestringenter = .true.
    saveslot = choice
    saveoldstring = savegamestrings(choice)
    if (savegamestrings(choice) == txt_orig(TXT_EMPTY_SLOT)%s) savegamestrings(choice) = ' '
    savecharindex = len_trim(savegamestrings(choice))
  end subroutine

  subroutine M_DoSave(slot)
    integer, intent(in) :: slot
    req_slot = slot
    savedescription = savegamestrings(slot)
    req_savegame = .true.
    call M_ClearMenus()
    if (quickSaveSlot == -2) quickSaveSlot = slot
  end subroutine

  subroutine M_QuickSave()
    if (.not. usergame) then
      call S_StartSound(0, sfx_oof)
      return
    end if
    if (gamestate /= GS_LEVEL) return
    if (quickSaveSlot < 0) then
      call M_StartControlPanel()
      call M_ReadSaveStrings()
      call M_SetupNextMenu(MN_SAVE)
      quickSaveSlot = -2
      return
    end if
    call M_StartMessage(fmt_s(txt(TXT_ASK_QUICKSAVE)%s, trim(savegamestrings(quickSaveSlot))), MR_QSAVE, .true.)
  end subroutine

  subroutine M_QuickLoad()
    if (netgame) then
      call M_StartMessage(txt(TXT_NOTE_QUICKLOAD_IN_NETWORK_GAME)%s, MR_NONE, .false.)
      return
    end if
    if (quickSaveSlot < 0) then
      call M_StartMessage(txt(TXT_NOTE_NO_QUICKSAVE_SLOT)%s, MR_NONE, .false.)
      return
    end if
    call M_StartMessage(fmt_s(txt(TXT_ASK_QUICKLOAD)%s, trim(savegamestrings(quickSaveSlot))), MR_QLOAD, .true.)
  end subroutine

  subroutine M_QuitDOOM()
    integer :: n
    n = mod(gametic, 8)
    if (n < 0) n = n + 8
    if (gamemode == GM_COMMERCIAL) then
      call M_StartMessage(txt(TXT_QUIT_DOOM_II_0 + n)%s // achar(10) // achar(10) // txt(TXT_QUIT_ENDING)%s, &
           MR_QUIT, .true.)
    else
      call M_StartMessage(txt(TXT_QUIT_DOOM_I_0 + n)%s // achar(10) // achar(10) // txt(TXT_QUIT_ENDING)%s, &
           MR_QUIT, .true.)
    end if
  end subroutine

  ! window closed: like quit; if the quit question is already there, it counts as yes
  subroutine M_QuitRequest()
    type(event_t) :: ev
    logical :: e
    if (msg_active .and. msg_routine == MR_QUIT) then
      ev%type = EV_KEYDOWN; ev%data1 = iachar('y')
      e = M_Responder(ev)
    else
      if (msg_active) then
        msg_active = .false.
        menuactive = .false.
      end if
      savestringenter = .false.
      call M_StartControlPanel()
      call M_QuitDOOM()
    end if
  end subroutine

  subroutine M_QuitResponse(ch)
    integer, intent(in) :: ch
    integer, parameter :: q1(0:7) = [sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, &
         sfx_posit3, sfx_sgtatk]
    integer, parameter :: q2(0:7) = [sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, &
         sfx_bspact, sfx_sgtatk]
    if (ch /= iachar('y')) return
    if (.not. netgame) then
      if (gamemode == GM_COMMERCIAL) then
        call S_StartSound(0, q2(iand(shifta(gametic, 2), 7)))
      else
        call S_StartSound(0, q1(iand(shifta(gametic, 2), 7)))
      end if
    end if
    req_quit = .true.
  end subroutine

  subroutine M_ReadThis()
    if (gamemode == GM_RETAIL) then
      call M_SetupNextMenu(MN_READ2)
    else
      call M_SetupNextMenu(MN_READ1)
    end if
  end subroutine

  ! effect of the chosen item
  subroutine M_ItemEffect(m, i, choice)
    integer, intent(in) :: m, i, choice
    select case (m)
    case (MN_MAIN)
      select case (i)
      case (0); call M_NewGame()
      case (1); call M_SetupNextMenu(MN_OPT)
      case (2); call M_LoadGame()
      case (3); call M_SaveGame()
      case (4)
        if (gamemode == GM_COMMERCIAL) then
          call M_QuitDOOM()
        else
          call M_ReadThis()
        end if
      case (5); call M_QuitDOOM()
      end select
    case (MN_EPI); call M_Episode(i)
    case (MN_NEW); call M_ChooseSkill(i)
    case (MN_OPT)
      select case (i)
      case (0); call M_EndGame()
      case (1); call M_ChangeMessages()
      case (2); call M_ChangeDetail()
      case (3); call M_SizeDisplay(choice)
      case (5); call M_ChangeSensitivity(choice)
      case (7); call M_SetupNextMenu(MN_SND)
      end select
    case (MN_SND)
      if (i == 0) call M_SfxVol(choice)
      if (i == 2) call M_MusicVol(choice)
    case (MN_LOAD); call M_LoadSelect(i)
    case (MN_SAVE); call M_SaveSelect(i)
    case (MN_READ1)
      if (gamemode == GM_COMMERCIAL) then
        call M_SetupNextMenu(MN_MAIN)
      else
        call M_SetupNextMenu(MN_READ2)
      end if
    case (MN_READ2); call M_SetupNextMenu(MN_MAIN)
    end select
  end subroutine

  ! answer to a note or question
  subroutine M_MessageRoutine(r, ch)
    integer, intent(in) :: r, ch
    select case (r)
    case (MR_NIGHTMARE)
      if (ch /= iachar('y')) return
      call start_new_game(4)
      call M_ClearMenus()
    case (MR_ENDGAME)
      if (ch /= iachar('y')) return
      mn_laston(currentmenu) = itemon
      call M_ClearMenus()
      req_starttitle = .true.
    case (MR_QUIT)
      call M_QuitResponse(ch)
    case (MR_QSAVE)
      if (ch == iachar('y')) then
        call M_DoSave(quickSaveSlot)
        call S_StartSound(0, sfx_swtchx)
      end if
    case (MR_QLOAD)
      if (ch == iachar('y')) then
        call M_LoadSelect(quickSaveSlot)
        call S_StartSound(0, sfx_swtchx)
      end if
    end select
  end subroutine

  ! ---- input ----
  logical function M_Responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: ch, i, b
    eaten = .false.
    ch = -1
    if (ev%type == EV_JOYSTICK) then
      if (.not. menuactive) return
      if (ev%data3 < 0) then
        ch = KEY_UPARROW
      else if (ev%data3 > 0) then
        ch = KEY_DOWNARROW
      end if
      if (ev%data2 < 0) then
        ch = KEY_LEFTARROW
      else if (ev%data2 > 0) then
        ch = KEY_RIGHTARROW
      end if
      if (btest(ev%data1, joyb_fire)) then
        ch = KEY_ENTER
        if (msg_active .and. msg_needsinput) ch = iachar('y')
      end if
      if (btest(ev%data1, joyb_use)) then
        ch = KEY_BACKSPACE
        if (msg_active .and. msg_needsinput) ch = iachar('n')
        if (savestringenter) ch = KEY_ESCAPE
      end if
    else if (ev%type == EV_MOUSE) then
      if (.not. menuactive) return
      if (mousewait < menu_time) then
        menu_mousey = menu_mousey + ev%data3
        if (menu_mousey < -30) then
          ch = KEY_DOWNARROW
          mousewait = menu_time + 5
          menu_mousey = 0
        else if (menu_mousey > 30) then
          ch = KEY_UPARROW
          mousewait = menu_time + 5
          menu_mousey = 0
        end if
        menu_mousex = menu_mousex + ev%data2
        if (menu_mousex < -30) then
          ch = KEY_LEFTARROW
          mousewait = menu_time + 5
          menu_mousex = 0
        else if (menu_mousex > 30) then
          ch = KEY_RIGHTARROW
          mousewait = menu_time + 5
          menu_mousex = 0
        end if
        if (iand(ev%data1, 1) /= 0) then
          ch = KEY_ENTER
          mousewait = menu_time + 15
        end if
        if (iand(ev%data1, 2) /= 0) then
          ch = KEY_BACKSPACE
          mousewait = menu_time + 15
        end if
      end if
    else if (ev%type == EV_KEYDOWN) then
      ch = ev%data1
    end if
    if (ch == -1) return

    ! typing a save description
    if (savestringenter) then
      select case (ch)
      case (KEY_BACKSPACE)
        if (savecharindex > 0) then
          savegamestrings(saveslot)(savecharindex:savecharindex) = ' '
          savecharindex = savecharindex - 1
        end if
      case (KEY_ESCAPE)
        savestringenter = .false.
        savegamestrings(saveslot) = saveoldstring
      case (KEY_ENTER)
        savestringenter = .false.
        if (savecharindex > 0) call M_DoSave(saveslot)
      case default
        if (ch >= 97 .and. ch <= 122) ch = ch - 32
        if (ch >= 32 .and. ch <= 95) then
          if (savecharindex < 23 .and. text_width(savegamestrings(saveslot)(1:savecharindex)) < 176) then
            savecharindex = savecharindex + 1
            savegamestrings(saveslot)(savecharindex:savecharindex) = achar(ch)
          end if
        end if
      end select
      eaten = .true.
      return
    end if

    ! notes and questions
    if (msg_active) then
      if (msg_needsinput .and. .not. (ch == 32 .or. ch == iachar('n') .or. ch == iachar('y') .or. &
          ch == KEY_ESCAPE)) return
      menuactive = msg_lastmenuactive
      msg_active = .false.
      call M_MessageRoutine(msg_routine, ch)
      menuactive = .false.
      if (.not. req_quit) call S_StartSound(0, sfx_swtchx)
      eaten = .true.
      return
    end if

    if (devparm .and. ch == KEY_F1) then
      gameaction = GA_SCREENSHOT
      eaten = .true.
      return
    end if

    ! function keys
    if (.not. menuactive) then
      eaten = .true.
      select case (ch)
      case (KEY_MINUS)
        if (automapactive .or. chat_on) then
          eaten = .false.
          return
        end if
        call M_SizeDisplay(0)
        call S_StartSound(0, sfx_stnmov)
        return
      case (KEY_EQUALS)
        if (automapactive .or. chat_on) then
          eaten = .false.
          return
        end if
        call M_SizeDisplay(1)
        call S_StartSound(0, sfx_stnmov)
        return
      case (KEY_F1)
        call M_StartControlPanel()
        if (gamemode == GM_RETAIL) then
          currentmenu = MN_READ2
        else
          currentmenu = MN_READ1
        end if
        itemon = 0
        call S_StartSound(0, sfx_swtchn)
        return
      case (KEY_F2)
        call M_StartControlPanel()
        call S_StartSound(0, sfx_swtchn)
        call M_SaveGame()
        return
      case (KEY_F3)
        call M_StartControlPanel()
        call S_StartSound(0, sfx_swtchn)
        call M_LoadGame()
        return
      case (KEY_F4)
        call M_StartControlPanel()
        currentmenu = MN_SND
        itemon = 0
        call S_StartSound(0, sfx_swtchn)
        return
      case (KEY_F5)
        call M_ChangeDetail()
        call S_StartSound(0, sfx_swtchn)
        return
      case (KEY_F6)
        call S_StartSound(0, sfx_swtchn)
        call M_QuickSave()
        return
      case (KEY_F7)
        call S_StartSound(0, sfx_swtchn)
        call M_EndGame()
        return
      case (KEY_F8)
        call M_ChangeMessages()
        call S_StartSound(0, sfx_swtchn)
        return
      case (KEY_F9)
        call S_StartSound(0, sfx_swtchn)
        call M_QuickLoad()
        return
      case (KEY_F10)
        call S_StartSound(0, sfx_swtchn)
        call M_QuitDOOM()
        return
      case (KEY_F11)
        usegamma = usegamma + 1
        if (usegamma > 4) usegamma = 0
        call set_message(consoleplayer, txt(TXT_GAMMA_0 + usegamma)%s)
        cur_palette = 0
        return
      end select
      eaten = .false.
    end if

    ! pop-up menu
    if (.not. menuactive) then
      if (ch == KEY_ESCAPE) then
        call M_StartControlPanel()
        call S_StartSound(0, sfx_swtchn)
        eaten = .true.
      end if
      return
    end if

    ! keys in a menu
    eaten = .true.
    select case (ch)
    case (KEY_DOWNARROW)
      do
        if (itemon + 1 > mn_numitems(currentmenu) - 1) then
          itemon = 0
        else
          itemon = itemon + 1
        end if
        call S_StartSound(0, sfx_pstop)
        if (it_status(itemon, currentmenu) /= -1) exit
      end do
    case (KEY_UPARROW)
      do
        if (itemon == 0) then
          itemon = mn_numitems(currentmenu) - 1
        else
          itemon = itemon - 1
        end if
        call S_StartSound(0, sfx_pstop)
        if (it_status(itemon, currentmenu) /= -1) exit
      end do
    case (KEY_LEFTARROW)
      if (it_status(itemon, currentmenu) == 2) then
        call S_StartSound(0, sfx_stnmov)
        call M_ItemEffect(currentmenu, itemon, 0)
      end if
    case (KEY_RIGHTARROW)
      if (it_status(itemon, currentmenu) == 2) then
        call S_StartSound(0, sfx_stnmov)
        call M_ItemEffect(currentmenu, itemon, 1)
      end if
    case (KEY_ENTER)
      b = it_status(itemon, currentmenu)
      if (b > 0) then
        mn_laston(currentmenu) = itemon
        if (b == 2) then
          call M_ItemEffect(currentmenu, itemon, 1)
          call S_StartSound(0, sfx_stnmov)
        else
          call M_ItemEffect(currentmenu, itemon, itemon)
          call S_StartSound(0, sfx_pistol)
        end if
      end if
    case (KEY_ESCAPE)
      mn_laston(currentmenu) = itemon
      call M_ClearMenus()
      call S_StartSound(0, sfx_swtchx)
    case (KEY_BACKSPACE)
      mn_laston(currentmenu) = itemon
      if (mn_prev(currentmenu) /= 0) then
        currentmenu = mn_prev(currentmenu)
        itemon = mn_laston(currentmenu)
        call S_StartSound(0, sfx_swtchn)
      end if
    case default
      do i = itemon + 1, mn_numitems(currentmenu) - 1
        if (it_key(i, currentmenu) == ch) then
          itemon = i
          call S_StartSound(0, sfx_pstop)
          return
        end if
      end do
      do i = 0, itemon
        if (it_key(i, currentmenu) == ch) then
          itemon = i
          call S_StartSound(0, sfx_pstop)
          return
        end if
      end do
      eaten = .false.
    end select
  end function

  ! ---- drawing ----
  subroutine M_DrawThermo(x, y, w, dot)
    integer, intent(in) :: x, y, w, dot
    integer :: xx, i, lm
    xx = x
    call V_DrawPatchName(xx, y, 'M_THERML')
    xx = xx + 8
    lm = glump('M_THERMM')
    do i = 0, w - 1
      call V_DrawPatch(xx, y, lm, .false.)
      xx = xx + 8
    end do
    call V_DrawPatchName(xx, y, 'M_THERMR')
    call V_DrawPatchName(x + 8 + dot * 8, y, 'M_THERMO')
  end subroutine

  subroutine M_DrawSaveLoadBorder(x0, y)
    integer, intent(in) :: x0, y
    integer :: i, x, lc
    x = x0
    call V_DrawPatchName(x - 8, y + 7, 'M_LSLEFT')
    lc = glump('M_LSCNTR')
    do i = 0, 23
      call V_DrawPatch(x, y + 7, lc, .false.)
      x = x + 8
    end do
    call V_DrawPatchName(x, y + 7, 'M_LSRGHT')
  end subroutine

  subroutine M_DrawMenuRoutine()
    integer :: i, x, y
    x = mn_x(currentmenu); y = mn_y(currentmenu)
    select case (currentmenu)
    case (MN_MAIN)
      call V_DrawPatchName(94, 2, 'M_DOOM')
    case (MN_EPI)
      call V_DrawPatchName(54, 38, 'M_EPISOD')
    case (MN_NEW)
      call V_DrawPatchName(96, 14, 'M_NEWG')
      call V_DrawPatchName(54, 38, 'M_SKILL')
    case (MN_OPT)
      call V_DrawPatchName(108, 15, 'M_OPTTTL')
      if (detaillevel == 0) then
        call V_DrawPatchName(x + 175, y + 16 * 2, 'M_GDHIGH')
      else
        call V_DrawPatchName(x + 175, y + 16 * 2, 'M_GDLOW')
      end if
      if (showMessages == 0) then
        call V_DrawPatchName(x + 120, y + 16 * 1, 'M_MSGOFF')
      else
        call V_DrawPatchName(x + 120, y + 16 * 1, 'M_MSGON')
      end if
      call M_DrawThermo(x, y + 16 * 6, 10, mouseSensitivity)
      call M_DrawThermo(x, y + 16 * 4, 9, screenblocks - 3)
    case (MN_SND)
      call V_DrawPatchName(60, 38, 'M_SVOL')
      call M_DrawThermo(x, y + 16 * 1, 16, sfxVolume)
      call M_DrawThermo(x, y + 16 * 3, 16, musicVolume)
    case (MN_LOAD, MN_SAVE)
      if (currentmenu == MN_LOAD) then
        call V_DrawPatchName(72, 28, 'M_LOADG')
      else
        call V_DrawPatchName(72, 28, 'M_SAVEG')
      end if
      do i = 0, 5
        call M_DrawSaveLoadBorder(x, y + 16 * i)
        call M_WriteText(x, y + 16 * i, savegamestrings(i)(1:savelen(i)))
      end do
      if (currentmenu == MN_SAVE .and. savestringenter) then
        i = text_width(savegamestrings(saveslot)(1:savecharindex))
        call M_WriteText(x + i, y + 16 * saveslot, '_')
      end if
    case (MN_READ1)
      inhelpscreens = .true.
      if (gamemode == GM_COMMERCIAL) then
        call V_DrawPatchName(0, 0, 'HELP')
      else
        call V_DrawPatchName(0, 0, 'HELP2')
      end if
    case (MN_READ2)
      inhelpscreens = .true.
      call V_DrawPatchName(0, 0, 'HELP1')
    end select
  end subroutine

  subroutine M_Drawer()
    integer :: i, x, y, start, k, nl, l
    character(len=:), allocatable :: line
    inhelpscreens = .false.
    if (msg_active) then
      nl = 1
      do i = 1, len(msg_string)
        if (msg_string(i:i) == achar(10)) nl = nl + 1
      end do
      y = 100 - (nl * font_height) / 2
      start = 1
      do while (start <= len(msg_string))
        k = index(msg_string(start:), achar(10))
        if (k > 0) then
          line = msg_string(start:start + k - 2)
          start = start + k
        else
          line = msg_string(start:)
          start = len(msg_string) + 1
        end if
        x = 160 - text_width(line) / 2
        call M_WriteText(x, y, line)
        y = y + font_height
      end do
      return
    end if
    if (.not. menuactive) return
    call M_DrawMenuRoutine()
    x = mn_x(currentmenu); y = mn_y(currentmenu)
    do i = 0, mn_numitems(currentmenu) - 1
      if (len_trim(it_name(i, currentmenu)) > 0) then
        l = W_CheckNumForName(trim(it_name(i, currentmenu)))
        if (l >= 0) call V_DrawPatch(x, y, l, .false.)
      end if
      y = y + 16
    end do
    if (whichskull == 0) then
      call V_DrawPatchName(x - 32, mn_y(currentmenu) - 5 + itemon * 16, 'M_SKULL1')
    else
      call V_DrawPatchName(x - 32, mn_y(currentmenu) - 5 + itemon * 16, 'M_SKULL2')
    end if
  end subroutine
