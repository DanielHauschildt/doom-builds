! Menus, keyboard input, cheats and per-tic driver (spec chapters 01 §2 and 10 §10.4)
module m_menu
  use m_display
  use m_play
  implicit none
  integer, parameter :: KEY_ESCAPE=27, KEY_ENTER=13, KEY_BACKSPACE=127, KEY_F1=int(z'BB'), KEY_F11=int(z'D7'), KEY_F12=int(z'D8')
  integer, parameter :: KEY_PAUSE=255, KEY_RCTRL=int(z'9D'), KEY_RSHIFT=int(z'B6'), KEY_RALT=int(z'B8')
  integer, parameter :: mMain=1, mEpi=2, mNew=3, mOpt=4, mSound=5, mRead1=6, mRead2=7
  type menu_t
    integer :: n=0, x=0, y=0, prev=0, laston=0
    integer :: status(0:7)=-1
    character(len=8) :: patch(0:7)=' '
    character(len=1) :: hot(0:7)=' '
  end type
  type(menu_t), save :: menus(7)
  integer, save :: cur=mMain, itemon=0, whichskull=0, skullcounter=10
  integer, save :: epi=0, usegamma=0, mousesens=5
  integer, parameter :: MSG_NONE=0, MSG_INFO=1, MSG_NIGHTMARE=2, MSG_ENDGAME=3, MSG_QUIT=4
  integer, save :: messagekind=MSG_NONE
  logical, save :: messagelastactive=.false., inhelpscreens=.false., menus_ready=.false.
  character(len=400), save :: messagetext=' '
  logical, save :: keydown(0:255)=.false.
  integer, save :: turnheld=0, turbo=100
  ! scripted input for tests: tic, key, 1=down 0=up
  integer, allocatable, save :: script(:,:)
  integer, save :: nscript=0, scriptpos=0
  integer, parameter :: NCHEAT=13
  character(len=10), parameter :: cheat(NCHEAT) = [character(len=10) :: 'iddqd', 'idfa', 'idkfa', 'idspispopd', 'idclip', &
    'idbeholdv', 'idbeholds', 'idbeholdi', 'idbeholdr', 'idbeholda', 'idbeholdl', 'idmypos', 'idchoppers']
  integer, save :: cheatpos(NCHEAT)=0, beholdpos=0, clevpos=0, muspos=0, ddtpos=0, par(2)=0
contains
  subroutine M_Init()
    associate (m => menus(mMain))
      m%n = 6; m%x = 97; m%y = 64; m%status(0:5) = 1
      m%patch(0:5) = [character(len=8) :: 'M_NGAME', 'M_OPTION', 'M_LOADG', 'M_SAVEG', 'M_RDTHIS', 'M_QUITG']
      m%hot(0:5) = ['n', 'o', 'l', 's', 'r', 'q']
      if (gamemode == commercial) then
        m%patch(4) = m%patch(5); m%hot(4) = 'q'; m%n = 5; m%y = 72
      end if
    end associate
    associate (m => menus(mEpi))
      m%n = merge(4, 3, gamemode == retail); m%x = 48; m%y = 63; m%prev = mMain; m%status(0:3) = 1
      m%patch(0:3) = [character(len=8) :: 'M_EPI1', 'M_EPI2', 'M_EPI3', 'M_EPI4']
      m%hot(0:3) = ['k', 't', 'i', 't']
    end associate
    associate (m => menus(mNew))
      m%n = 5; m%x = 48; m%y = 63; m%prev = merge(mMain, mEpi, gamemode == commercial); m%laston = 2; m%status(0:4) = 1
      m%patch(0:4) = [character(len=8) :: 'M_JKILL', 'M_ROUGH', 'M_HURT', 'M_ULTRA', 'M_NMARE']
      m%hot(0:4) = ['i', 'h', 'h', 'u', 'n']
    end associate
    associate (m => menus(mOpt))
      m%n = 8; m%x = 60; m%y = 37; m%prev = mMain
      m%status = [1, 1, 1, 2, -1, 2, -1, 1]
      m%patch = [character(len=8) :: 'M_ENDGAM', 'M_MESSG', 'M_DETAIL', 'M_SCRNSZ', ' ', 'M_MSENS', ' ', 'M_SVOL']
      m%hot = ['e', 'm', 'g', 's', ' ', 'm', ' ', 's']
    end associate
    associate (m => menus(mSound))
      m%n = 4; m%x = 80; m%y = 64; m%prev = mOpt
      m%status(0:3) = [2, -1, 2, -1]
      m%patch(0:3) = [character(len=8) :: 'M_SFXVOL', ' ', 'M_MUSVOL', ' ']
      m%hot(0:3) = ['s', ' ', 'm', ' ']
    end associate
    associate (m => menus(mRead1))
      m%n = 1; m%x = 280; m%y = 185; m%prev = mMain; m%status(0) = 1
      if (gamemode == commercial) then
        m%x = 330; m%y = 165
      end if
    end associate
    associate (m => menus(mRead2))
      m%n = 1; m%x = 330; m%y = 175; m%prev = mRead1; m%status(0) = 1
    end associate
    menu_drawer => M_Drawer
    menus_ready = .true.
  end subroutine

  subroutine M_Ticker()
    skullcounter = skullcounter - 1
    if (skullcounter <= 0) then
      whichskull = ieor(whichskull, 1); skullcounter = 8
    end if
  end subroutine

  subroutine goto_menu(m)
    integer, intent(in) :: m
    cur = m; itemon = menus(m)%laston
  end subroutine
  subroutine M_StartControlPanel()
    if (menuactive) return
    menuactive = .true.
    call goto_menu(mMain)
  end subroutine

  subroutine start_message(kind, text)
    integer, intent(in) :: kind
    character(len=*), intent(in) :: text
    messagelastactive = menuactive
    messagekind = kind; messagetext = text
    menuactive = .true.
  end subroutine

  subroutine select_item(choice)
    integer, intent(in) :: choice
    select case (cur)
    case (mMain)
      select case (trim(menus(mMain)%patch(choice)))
      case ('M_NGAME')
        if (netgame .and. .not. demoplayback) then
          call start_message(MSG_INFO, strtab(str_NEWGAME))
        else
          call goto_menu(merge(mNew, mEpi, gamemode == commercial))
        end if
      case ('M_OPTION'); call goto_menu(mOpt)
      case ('M_LOADG', 'M_SAVEG'); call no_saves()
      case ('M_RDTHIS'); call goto_menu(mRead1)
      case ('M_QUITG'); call quit_doom()
      end select
    case (mEpi)
      if (gamemode == shareware .and. choice /= 0) then
        call start_message(MSG_INFO, strtab(str_SWSTRING))
        call goto_menu(mRead1)
        return
      end if
      epi = choice
      call goto_menu(mNew)
    case (mNew)
      if (choice == 4) then
        call start_message(MSG_NIGHTMARE, strtab(str_NIGHTMARE))
      else
        call G_DeferedInitNew(choice, epi+1, 1)
        menuactive = .false.
      end if
    case (mOpt)
      select case (choice)
      case (0); call end_game()
      case (1); call change_messages()
      case (2); call change_detail()
      case (3); call size_display(1)
      case (5); mousesens = min(9, mousesens + 1)
      case (7); call goto_menu(mSound)
      end select
    case (mSound)
      call slider(choice, 1)
    case (mRead1)
      if (gamemode == commercial) then
        call goto_menu(mMain)
      else
        call goto_menu(mRead2)
      end if
    case (mRead2); call goto_menu(mMain)
    end select
  end subroutine

  subroutine slider(item, dir)
    integer, intent(in) :: item, dir
    integer :: d
    d = 2*dir - 1
    if (cur == mOpt) then
      if (item == 3) call size_display(dir)
      if (item == 5) mousesens = max(0, min(9, mousesens + d))
    else if (cur == mSound) then
      if (item == 0) snd_SfxVolume = max(0, min(15, snd_SfxVolume + d))
      if (item == 2) snd_MusicVolume = max(0, min(15, snd_MusicVolume + d))
    end if
  end subroutine

  subroutine size_display(dir)
    integer, intent(in) :: dir
    if (dir == 0 .and. setblocks > 3) call R_SetViewSize(setblocks - 1, setdetail)
    if (dir == 1 .and. setblocks < 11) call R_SetViewSize(setblocks + 1, setdetail)
  end subroutine
  subroutine change_detail()
    call R_SetViewSize(setblocks, 1 - setdetail)
    call set_message(consoleplayer, trim(strtab(merge(str_DETAILHI, str_DETAILLO, setdetail == 0))))
  end subroutine
  subroutine change_messages()
    showMessages = 1 - showMessages
    call set_message(consoleplayer, trim(strtab(merge(str_MSGOFF, str_MSGON, showMessages == 0))))
    message_force = .true.
  end subroutine
  subroutine end_game()
    if (.not. usergame) then
      call S_StartGlobal(sfx_oof)
    else if (netgame) then
      call start_message(MSG_INFO, strtab(str_NETEND))
    else
      call start_message(MSG_ENDGAME, strtab(str_ENDGAME))
    end if
  end subroutine
  subroutine no_saves()
    call start_message(MSG_INFO, 'savegames are not supported'//nl//'by this port.'//nl//nl//strtab(str_PRESSKEY))
  end subroutine
  subroutine quit_doom()
    call start_message(MSG_QUIT, trim(strtab(str_QUITMSG))//nl//nl//strtab(str_DOSY))
  end subroutine

  ! returns true when the key was used by the menu
  logical function M_Responder(ch) result(eaten)
    integer, intent(in) :: ch
    integer :: k, i
    eaten = .true.
    if (messagekind /= MSG_NONE) then
      if (messagekind /= MSG_INFO .and. all(ch /= [32, iachar('n'), iachar('y'), KEY_ESCAPE])) then
        eaten = .false.
        return
      end if
      menuactive = messagelastactive
      k = messagekind; messagekind = MSG_NONE
      if (ch == iachar('y')) then
        select case (k)
        case (MSG_NIGHTMARE); call G_DeferedInitNew(sk_nightmare, epi+1, 1)
        case (MSG_ENDGAME); menus(cur)%laston = itemon; call D_StartTitle()
        case (MSG_QUIT); quit_requested = .true.
        end select
      end if
      menuactive = .false.
      call S_StartGlobal(sfx_swtchx)
      return
    end if
    if (.not. menuactive) then
      select case (ch)
      case (45, 61)
        if (automapactive) then
          eaten = .false.; return
        end if
        call size_display(merge(1, 0, ch == 61)); call S_StartGlobal(sfx_stnmov)
      case (KEY_F1)
        call M_StartControlPanel(); cur = merge(mRead2, mRead1, gamemode == retail); itemon = 0
        call S_StartGlobal(sfx_swtchn)
      case (KEY_F1+1, KEY_F1+2, KEY_F1+5, KEY_F1+8)
        call S_StartGlobal(sfx_swtchn); call no_saves()
      case (KEY_F1+3)
        call M_StartControlPanel(); cur = mSound; itemon = 0; call S_StartGlobal(sfx_swtchn)
      case (KEY_F1+4); call change_detail(); call S_StartGlobal(sfx_swtchn)
      case (KEY_F1+6); call S_StartGlobal(sfx_swtchn); call end_game()
      case (KEY_F1+7); call change_messages(); call S_StartGlobal(sfx_swtchn)
      case (KEY_F1+9); call S_StartGlobal(sfx_swtchn); call quit_doom()
      case (KEY_F11)
        usegamma = mod(usegamma + 1, 5)
        call set_message(consoleplayer, trim(strtab(str_GAMMALVL0 + usegamma)))
      case (KEY_ESCAPE); call M_StartControlPanel(); call S_StartGlobal(sfx_swtchn)
      case default; eaten = .false.
      end select
      return
    end if
    associate (m => menus(cur))
      select case (ch)
      case (KEY_DOWNARROW, KEY_UPARROW)
        do
          itemon = modulo(itemon + merge(1, -1, ch == KEY_DOWNARROW), m%n)
          call S_StartGlobal(sfx_pstop)
          if (m%status(itemon) /= -1) exit
        end do
      case (KEY_LEFTARROW, KEY_RIGHTARROW)
        if (m%status(itemon) == 2) then
          call S_StartGlobal(sfx_stnmov); call slider(itemon, merge(1, 0, ch == KEY_RIGHTARROW))
        end if
      case (KEY_ENTER)
        if (m%status(itemon) > 0) then
          m%laston = itemon
          if (m%status(itemon) == 2) then
            call slider(itemon, 1); call S_StartGlobal(sfx_stnmov)
          else
            call select_item(itemon); call S_StartGlobal(sfx_pistol)
          end if
        end if
      case (KEY_ESCAPE)
        m%laston = itemon; menuactive = .false.; call S_StartGlobal(sfx_swtchx)
      case (KEY_BACKSPACE)
        m%laston = itemon
        if (m%prev /= 0) then
          call goto_menu(m%prev); call S_StartGlobal(sfx_swtchn)
        end if
      case default
        do k = 1, m%n
          i = mod(itemon + k, m%n)
          if (iachar(m%hot(i)) == ch .and. m%status(i) /= -1) then
            itemon = i; call S_StartGlobal(sfx_pstop)
            return
          end if
        end do
        eaten = .false.
      end select
    end associate
  end function

  subroutine thermo(x, y, width, dot)
    integer, intent(in) :: x, y, width, dot
    integer :: k
    call V_DrawName(x, y, 'M_THERML')
    do k = 0, width-1
      call V_DrawName(x + 8 + 8*k, y, 'M_THERMM')
    end do
    call V_DrawName(x + 8 + 8*width, y, 'M_THERMR')
    call V_DrawName(x + 8 + 8*dot, y, 'M_THERMO')
  end subroutine

  subroutine M_Drawer()
    integer :: i, y, h, p, q
    inhelpscreens = .false.
    if (messagekind /= MSG_NONE) then
      h = patch_height(hufont(0))
      y = 1
      do i = 1, len_trim(messagetext)
        if (messagetext(i:i) == nl) y = y + 1
      end do
      y = 100 - h*y/2
      p = 1
      do while (p <= len_trim(messagetext))
        q = index(messagetext(p:), nl)
        if (q == 0) q = len_trim(messagetext) - p + 2
        call V_DrawText(160 - V_TextWidth(messagetext(p:p+q-2))/2, y, messagetext(p:p+q-2), .false.)
        y = y + h
        p = p + q
      end do
      return
    end if
    if (.not. menuactive) return
    select case (cur)
    case (mMain); call V_DrawName(94, 2, 'M_DOOM')
    case (mEpi); call V_DrawName(54, 38, 'M_EPISOD')
    case (mNew); call V_DrawName(96, 14, 'M_NEWG'); call V_DrawName(54, 38, 'M_SKILL')
    case (mOpt)
      call V_DrawName(108, 15, 'M_OPTTTL')
      call V_DrawName(235, 69, merge('M_GDHIGH', 'M_GDLOW ', setdetail == 0))
      call V_DrawName(180, 53, merge('M_MSGOFF', 'M_MSGON ', showMessages == 0))
      call thermo(60, 133, 10, mousesens)
      call thermo(60, 101, 9, setblocks - 3)
    case (mSound)
      call V_DrawName(60, 38, 'M_SVOL')
      call thermo(80, 80, 16, snd_SfxVolume); call thermo(80, 112, 16, snd_MusicVolume)
    case (mRead1)
      inhelpscreens = .true.
      call V_DrawName(0, 0, merge('HELP ', 'HELP1', gamemode == commercial))
    case (mRead2)
      inhelpscreens = .true.
      call V_DrawName(0, 0, merge('CREDIT', 'HELP2 ', gamemode == retail .or. gamemode == commercial))
    end select
    associate (m => menus(cur))
      do i = 0, m%n-1
        if (m%patch(i) /= ' ') call V_DrawName(m%x, m%y + 16*i, m%patch(i))
      end do
      call V_DrawName(m%x - 32, m%y - 5 + 16*itemon, merge('M_SKULL1', 'M_SKULL2', whichskull == 0))
    end associate
  end subroutine

  ! ======================================================================= input
  subroutine post_key(down, key)
    logical, intent(in) :: down
    integer, intent(in) :: key
    if (down .and. gamestate == GS_LEVEL) then        ! test hooks for -keyscript
      if (key == 300) call G_ExitLevel()
      if (key == 301) call G_SecretExitLevel()
    end if
    if (key > 255) return
    if (down) then
      if (M_Responder(key)) return
    end if
    call G_Responder(down, key)
  end subroutine

  subroutine G_Responder(down, key)
    logical, intent(in) :: down
    integer, intent(in) :: key
    if (gamestate == GS_LEVEL .and. down .and. key == KEY_F12 .and. (singledemo .or. deathmatch == 0)) then
      do
        displayplayer = mod(displayplayer + 1, 4)
        if (playeringame(displayplayer) .or. displayplayer == consoleplayer) exit
      end do
      return
    end if
    if (gameaction == ga_nothing .and. .not. singledemo .and. (demoplayback .or. gamestate == GS_DEMOSCREEN)) then
      if (down) call M_StartControlPanel()
      return
    end if
    if (gamestate == GS_LEVEL) then
      if (down .and. key == KEY_ENTER) then
        message_on = .true.; message_counter = 140
        return
      end if
      if (down .and. .not. demoplayback) call cheats(key)
      if (down .and. automapactive .and. deathmatch == 0) then
        if (track('iddt', ddtpos, key)) am_cheating = mod(am_cheating + 1, 3)
      end if
      if (AM_Responder(down, key)) return
    end if
    if (gamestate == GS_FINALE .and. down) call F_CastKey()
    if (down .and. key == KEY_PAUSE) then
      sendpause = .true.
      return
    end if
    if (key >= 0 .and. key <= 255) keydown(key) = down
  end subroutine

  ! advance one cheat matcher (a mismatching key is not tested again)
  logical function track(seq, pos, key) result(hit)
    character(len=*), intent(in) :: seq
    integer, intent(inout) :: pos
    integer, intent(in) :: key
    hit = .false.
    if (key == iachar(seq(pos+1:pos+1))) then
      pos = pos + 1
      if (pos == len_trim(seq)) then
        pos = 0; hit = .true.
      end if
    else
      pos = 0
    end if
  end function
  ! same with two parameter characters
  logical function track2(seq, pos, key) result(hit)
    character(len=*), intent(in) :: seq
    integer, intent(inout) :: pos
    integer, intent(in) :: key
    integer :: n
    hit = .false.
    n = len(seq)
    if (pos >= n) then
      par(pos-n+1) = key
      pos = pos + 1
      if (pos == n+2) then
        pos = 0; hit = .true.
      end if
    else if (key == iachar(seq(pos+1:pos+1))) then
      pos = pos + 1
    else
      pos = 0
    end if
  end function

  subroutine cheats(key)
    integer, intent(in) :: key
    type(player_t), pointer :: p
    integer :: i, e, m
    character(len=52) :: s
    logical :: ok
    p => players(consoleplayer)
    if (.not. netgame) then
      if (track(cheat(1), cheatpos(1), key)) then
        p%cheats = ieor(p%cheats, CF_GODMODE)
        if (iand(p%cheats, CF_GODMODE) /= 0) then
          if (associated(p%mo)) p%mo%health = 100
          p%health = 100
          call say(str_STSTR_DQDON)
        else
          call say(str_STSTR_DQDOFF)
        end if
      else if (track(cheat(2), cheatpos(2), key)) then
        call all_weapons(); call say(str_STSTR_FAADDED)
      else if (track(cheat(3), cheatpos(3), key)) then
        call all_weapons(); p%cards = .true.; call say(str_STSTR_KFAADDED)
      else if (track2('idmus', muspos, key)) then
        call say(str_STSTR_MUS)
      else
        ok = track(cheat(4), cheatpos(4), key)
        if (.not. ok) ok = track(cheat(5), cheatpos(5), key)
        if (ok) then
          p%cheats = ieor(p%cheats, CF_NOCLIP)
          call say(merge(str_STSTR_NCON, str_STSTR_NCOFF, iand(p%cheats, CF_NOCLIP) /= 0))
        end if
      end if
      do i = 0, 5
        if (.not. track(cheat(6+i), cheatpos(6+i), key)) cycle
        if (p%powers(i) == 0) then
          ok = P_GivePower(consoleplayer, i)
        else if (i /= pw_strength) then
          p%powers(i) = 1
        else
          p%powers(i) = 0
        end if
        call say(str_STSTR_BEHOLDX)
      end do
      if (track('idbehold', beholdpos, key)) then
        call say(str_STSTR_BEHOLD)
      else if (track(cheat(13), cheatpos(13), key)) then
        p%weaponowned(wp_chainsaw) = .true.; p%powers(pw_invulnerability) = 1
        call say(str_STSTR_CHOPPERS)
      else if (track(cheat(12), cheatpos(12), key)) then
        write(s, '("ang=0x",z0,";x,y=(0x",z0,",0x",z0,")")') p%mo%angle, p%mo%x, p%mo%y
        call set_message(consoleplayer, trim(s))
      end if
    end if
    if (track2('idclev', clevpos, key)) then
      if (gamemode == commercial) then
        e = 1; m = (par(1)-48)*10 + par(2) - 48
        ok = m >= 1 .and. m <= 34
      else
        e = par(1) - 48; m = par(2) - 48
        ok = e >= 1 .and. m >= 1 .and. m <= 9 .and. e <= merge(4, merge(3, 1, gamemode == registered), gamemode == retail)
      end if
      if (.not. ok) return
      call say(str_STSTR_CLEV)
      call G_DeferedInitNew(gameskill, e, m)
    end if
  contains
    subroutine say(k)
      integer, intent(in) :: k
      call set_message(consoleplayer, trim(strtab(k)))
    end subroutine
    subroutine all_weapons()
      p%armorpoints = 200; p%armortype = 2
      p%weaponowned = .true.; p%ammo = p%maxammo
    end subroutine
  end subroutine

  ! keyboard part of G_BuildTiccmd; w a s d e are accepted in addition to the original keys
  subroutine G_BuildTiccmd(cmd)
    type(ticcmd_t), intent(out) :: cmd
    integer :: sp, ts, fwd, side, i, fm(0:1), sm(0:1)
    integer, parameter :: at(0:2) = [640, 1280, 320]
    logical :: strafe, kr, kl
    fm = [25, 50]*turbo/100; sm = [24, 40]*turbo/100
    strafe = keydown(KEY_RALT); sp = merge(1, 0, keydown(KEY_RSHIFT))
    kr = keydown(KEY_RIGHTARROW); kl = keydown(KEY_LEFTARROW)
    fwd = 0; side = 0
    if (kr .or. kl) then
      turnheld = turnheld + 1
    else
      turnheld = 0
    end if
    ts = merge(2, sp, turnheld < 6)
    if (strafe) then
      if (kr) side = side + sm(sp)
      if (kl) side = side - sm(sp)
    else
      if (kr) cmd%angleturn = cmd%angleturn - at(ts)
      if (kl) cmd%angleturn = cmd%angleturn + at(ts)
    end if
    if (keydown(KEY_UPARROW) .or. keydown(119)) fwd = fwd + fm(sp)
    if (keydown(KEY_DOWNARROW) .or. keydown(115)) fwd = fwd - fm(sp)
    if (keydown(46) .or. keydown(100)) side = side + sm(sp)
    if (keydown(44) .or. keydown(97)) side = side - sm(sp)
    if (keydown(KEY_RCTRL)) cmd%buttons = ior(cmd%buttons, BT_ATTACK)
    if (keydown(32) .or. keydown(101)) cmd%buttons = ior(cmd%buttons, BT_USE)
    do i = 0, 7
      if (keydown(49+i)) then
        cmd%buttons = ior(cmd%buttons, BT_CHANGE + 8*i)
        exit
      end if
    end do
    cmd%forwardmove = max(-fm(1), min(fm(1), fwd))
    cmd%sidemove = max(-fm(1), min(fm(1), side))
    if (sendpause) then
      sendpause = .false.
      cmd%buttons = BT_SPECIAL + BTS_PAUSE
    end if
  end subroutine

  ! ======================================================================= driver
  subroutine D_StartTitle()
    gameaction = ga_nothing
    demosequence = -1
    advancedemo = .true.
  end subroutine

  subroutine script_open(name)
    character(len=*), intent(in) :: name
    integer :: u, ios, a(3)
    allocate(script(3,4096))
    open(newunit=u, file=name, status='old', action='read', iostat=ios)
    if (ios /= 0) call I_Error("couldn't read "//name)
    do while (nscript < 4096)
      read(u, *, iostat=ios) a
      if (ios /= 0) exit
      nscript = nscript + 1
      script(:,nscript) = a
    end do
    close(u)
  end subroutine

  ! one game tic: local input, title sequence, menu, game
  subroutine run_tic()
    character(len=8) :: dn
    do while (scriptpos < nscript)
      if (script(1,scriptpos+1) > gametic) exit
      scriptpos = scriptpos + 1
      call post_key(script(3,scriptpos) /= 0, script(2,scriptpos))
    end do
    call G_BuildTiccmd(netcmd)
    if (advancedemo) then
      call D_DoAdvanceDemo(dn)
      if (dn /= ' ') then
        defdemoname = dn; gameaction = ga_playdemo
      end if
    end if
    call M_Ticker()
    call G_Ticker()
  end subroutine
end module m_menu
