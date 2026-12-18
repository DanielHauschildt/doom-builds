!> UI interface module (chapter 10): status bar + cheats (st_stuff.f90), messages/chat (hu_stuff.f90), automap
!> (am_map.f90), menus (mn_menu.f90), intermission (wi_stuff.f90), finale (f_finale.f90).
!> Implemented as submodules. Entry points and calling rules: docs/ARCH.md section "UI (chapter 10)".
!> Shared UI state and small drawing helpers live here.
module m_ui
  use iso_fortran_env, only: int8, int32, int64
  use m_defs
  use m_wad
  use m_video
  implicit none
  public

  ! ------------------------------------------------------------------ input events (01 sec. 2.1)
  integer(int32), parameter :: EV_KEYDOWN = 0, EV_KEYUP = 1, EV_MOUSE = 2, EV_JOYSTICK = 3
  !> keydown/keyup: data1 = key code. mouse: data1 = buttons (bit0 left, bit1 right, bit2 middle), data2 = x movement
  !> (right positive), data3 = y movement (forward positive). joystick: data1 = buttons, data2 = x axis (-1,0,1), data3 = y axis
  !> (-1 up, 1 down as in the original; data3 == -1 means "up").
  type :: event_t
    integer(int32) :: type = EV_KEYDOWN
    integer(int32) :: data1 = 0, data2 = 0, data3 = 0
  end type event_t

  !> key codes as the original: letters/digits/punctuation in ASCII (small letters), special keys:
  integer(int32), parameter :: KEY_RIGHTARROW = 174, KEY_LEFTARROW = 172, KEY_UPARROW = 173, KEY_DOWNARROW = 175, &
      KEY_ESCAPE = 27, KEY_ENTER = 13, KEY_TAB = 9, KEY_BACKSPACE = 127, KEY_PAUSE = 255, KEY_EQUALS = 61, KEY_MINUS = 45, &
      KEY_RSHIFT = 182, KEY_RCTRL = 157, KEY_RALT = 184, KEY_F1 = 187, KEY_F2 = 188, KEY_F3 = 189, KEY_F4 = 190, &
      KEY_F5 = 191, KEY_F6 = 192, KEY_F7 = 193, KEY_F8 = 194, KEY_F9 = 195, KEY_F10 = 196, KEY_F11 = 215, KEY_F12 = 216

  ! ------------------------------------------------------------------ settings that the UI changes (01 sec. 8.2)
  !> view size setting 3..11 (09 sec. 2) and detail 0 high / 1 low. The renderer reads them; the menu changes them
  !> and sets ui_setsizeneeded (renderer: take over at the next picture, clear the flag).
  integer(int32) :: screenblocks = 9, detaillevel = 0
  logical :: ui_setsizeneeded = .true.
  integer(int32) :: mouse_sensitivity = 5
  integer(int32) :: sfx_volume = 8, music_volume = 8          ! 0..15 (the sound agent reads them; menu sets ui_volumechanged)
  logical :: ui_volumechanged = .false.
  logical :: showmessages = .true.
  character(len=80) :: chatmacros(0:9) = ''                   ! settings chatmacro0..9; '' = default text (get_text(TXT_CHAT_MACRO_n))
  character(len=:), allocatable :: savedir                    ! '' or folder with trailing '/' (-savedir)

  ! ------------------------------------------------------------------ requests to the game loop
  logical :: ui_wantmelt = .false.            !< UI wants a screen melt at the next picture (finale picture, cast). Loop clears.
  logical :: ui_quit_requested = .false.      !< quit the program ...
  integer(int32) :: ui_quit_delay_ms = 0      !< ... after this many ms (sound plays meanwhile; 0 = at once)
  logical :: ui_title_requested = .false.     !< "end game": go to the title loop (D_StartTitle). Loop clears.
  integer(int32) :: ui_gettime = 0            !< real time in tics (1/35 s) as I_GetTime: the loop sets it before responders
  !> save/load requests (like G_SaveGame / G_LoadGame): savegameslot, savedescription, sendsave are in m_defs;
  !> menu sets sendsave=.true. (the next command carries the save button), load sets gameaction=GA_LOADGAME, loadgameslot.
  !> new game: d_skill/d_episode/d_map and gameaction = GA_NEWGAME (G_DeferedInitNew).

  ! ------------------------------------------------------------------ state shared by the parts
  logical :: am_hidesview = .false.           !< 10 sec. 0.5 mark "automap hides the view" (renderer + hu read it)
  logical :: mn_inhelpscreens = .false.       !< a help page is drawn by the menu (set in m_drawer each picture)
  logical :: mn_inhelpstate = .false.         !< value of mn_inhelpscreens of the picture before (kept by m_drawer)
  logical :: hu_chat_on = .false.             !< chat line open
  integer(int32) :: st_palette = -1           !< palette number last set by the status bar
  logical :: st_firsttime = .true.            !< next st_drawer draws completely

  integer(int32), parameter :: HU_FONTSTART = 33, HU_FONTSIZE = 63
  integer(int32) :: hu_fontlump(0:HU_FONTSIZE-1) = -1
  integer(int32) :: hu_fontheight = 7

  ! lump name cache
  integer(int32), parameter :: UI_CACHE = 1024
  character(len=8) :: ui_cname(UI_CACHE) = ''
  integer(int32) :: ui_clump(UI_CACHE) = -1
  integer(int32) :: ui_ncache = 0

  interface
    !> after the WAD, texts and data are loaded (01 sec. 1.1): fonts, menu graphics, default settings
    module subroutine ui_init()
    end subroutine ui_init

    ! ---- status bar (10 sec. 1, cheats 01 sec. 9) ----------------------------------------------------------------
    !> the local player's body was created (level start, rebirth): ST_Start. The game loop calls it (and hu_start) right
    !> after p_spawnplayer of the local player; the playsim may call `playerspawn_hook` (m_defs) which does both.
    module subroutine st_start()
    end subroutine st_start
    !> once per tic of a level, after the game rules (also while paused or waiting), after the automap/menus? no: before
    !> hu_ticker. Makes the face display draw.
    module subroutine st_ticker()
    end subroutine st_ticker
    !> picture of a level: draws the bar if shown and sets the palette. refresh = .true. if the picture begins with a melt
    module subroutine st_drawer(refresh)
      logical, intent(in) :: refresh
    end subroutine st_drawer
    !> cheats: every key going down in a level the chat didn't take. Never eats the key (returns .false.) except
    !> as documented (only keydown events are looked at).
    module function st_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function st_responder

    !> feed a key to the cheats (01 sec. 9); key 0 = automap closed
    module subroutine st_feedcheats(key)
      integer(int32), intent(in) :: key
    end subroutine st_feedcheats
    !> one cheat's matching (01 sec. 9.1) for idx = CHT_xxx: .true. when complete
    module function cheat_check(idx, key) result(done)
      integer(int32), intent(in) :: idx, key
      logical :: done
    end function cheat_check
    module subroutine m_init()
    end subroutine m_init

    ! ---- messages and chat (10 sec. 2) ----------------------------------------------------------------------------
    module subroutine hu_start()
    end subroutine hu_start
    module subroutine hu_ticker()
    end subroutine hu_ticker
    !> restores the border behind the message/chat lines (call before the level picture, 10 sec. 0.5 "Behind texts")
    module subroutine hu_erase()
    end subroutine hu_erase
    !> message, chat line, map title (call after status bar and 3D view)
    module subroutine hu_drawer()
    end subroutine hu_drawer
    module function hu_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function hu_responder
    !> next chat character for the command being made (0 if none) (10 sec. 2.4 "Queue")
    module function hu_nextchatchar() result(c)
      integer(int32) :: c
    end function hu_nextchatchar
    !> give the local player a message; priority = like the menu messages item (10 sec. 2.2)
    module subroutine hu_setmessage(text, priority)
      character(len=*), intent(in) :: text
      logical, intent(in) :: priority
    end subroutine hu_setmessage

    ! ---- automap (10 sec. 3) --------------------------------------------------------------------------------------
    module subroutine am_start()
    end subroutine am_start
    !> closes the map (Tab key, death, level completed). A new/loaded game just sets automapactive = .false.
    module subroutine am_stop()
    end subroutine am_stop
    module subroutine am_ticker()
    end subroutine am_ticker
    module subroutine am_drawer()
    end subroutine am_drawer
    module function am_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function am_responder

    ! ---- menus (10 sec. 4) ----------------------------------------------------------------------------------------
    module function m_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function m_responder
    !> once per tic (skull animation)
    module subroutine m_ticker()
    end subroutine m_ticker
    !> last in the picture: menu or question (10 sec. 0.4 step 8)
    module subroutine m_drawer()
    end subroutine m_drawer
    module subroutine m_startcontrolpanel()
    end subroutine m_startcontrolpanel
    module subroutine m_clearmenus()
    end subroutine m_clearmenus
    !> closing the window: acts like quit (10 sec. 4.5)
    module subroutine m_quitrequest()
    end subroutine m_quitrequest
    !> a note (needinput=.false.) or question (.true.; answer y => the routine id 'yes' is done)
    module subroutine m_startmessage(text, needinput, kind)
      character(len=*), intent(in) :: text
      logical, intent(in) :: needinput
      integer(int32), intent(in) :: kind     ! 0 none, other values internal
    end subroutine m_startmessage

    ! ---- intermission (10 sec. 5) ---------------------------------------------------------------------------------
    !> start with the global wminfo (01 sec. 6.2). When over, it sets gameaction = GA_WORLDDONE.
    module subroutine wi_start()
    end subroutine wi_start
    module subroutine wi_ticker()
    end subroutine wi_ticker
    module subroutine wi_drawer()
    end subroutine wi_drawer

    ! ---- finale (10 sec. 6) ---------------------------------------------------------------------------------------
    module subroutine f_start()
    end subroutine f_start
    module subroutine f_ticker()
    end subroutine f_ticker
    module subroutine f_drawer()
    end subroutine f_drawer
    module function f_responder(ev) result(eaten)
      type(event_t), intent(in) :: ev
      logical :: eaten
    end function f_responder
  end interface

contains

  !> number of the lump with this name via a small cache (-1 if missing)
  integer(int32) function ui_lumpcheck(name) result(l)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    integer(int32) :: i
    nm = name8(name)
    do i = 1, ui_ncache
      if (ui_cname(i) == nm) then
        l = ui_clump(i)
        return
      end if
    end do
    l = w_checknumforname(nm)
    if (l >= 0 .and. ui_ncache < UI_CACHE) then
      ui_ncache = ui_ncache + 1
      ui_cname(ui_ncache) = nm
      ui_clump(ui_ncache) = l
    end if
  end function ui_lumpcheck

  !> as ui_lumpcheck but a missing lump is a fatal error
  integer(int32) function ui_lump(name) result(l)
    character(len=*), intent(in) :: name
    l = ui_lumpcheck(name)
    if (l < 0) call i_error('W_GetNumForName: ' // trim(name8(name)) // ' not found!')
  end function ui_lump

  !> draw the patch called name at x, y (offsets applied) into screen scrn
  subroutine ui_dp(x, y, name, scrn)
    integer(int32), intent(in) :: x, y
    character(len=*), intent(in) :: name
    integer(int32), intent(in), optional :: scrn
    integer(int32) :: s
    s = 0
    if (present(scrn)) s = scrn
    call v_drawpatch(x, y, s, ui_lump(name))
  end subroutine ui_dp

  integer(int32) function ui_pw(name) result(w)
    character(len=*), intent(in) :: name
    w = v_patch_width(ui_lump(name))
  end function ui_pw

  integer(int32) function ui_ph(name) result(h)
    character(len=*), intent(in) :: name
    h = v_patch_height(ui_lump(name))
  end function ui_ph

  logical function ui_has(name) result(r)
    character(len=*), intent(in) :: name
    r = ui_lumpcheck(name) >= 0
  end function ui_has

  !> name made of a text and numbers e.g. ui_nm('STFST', 1, 2, ...) helpers
  function ui_i2(n) result(s)
    integer(int32), intent(in) :: n
    character(len=2) :: s
    write (s, '(i2.2)') n
  end function ui_i2

  function ui_i1(n) result(s)
    integer(int32), intent(in) :: n
    character(len=1) :: s
    write (s, '(i1)') mod(abs(n), 10)
  end function ui_i1

  !> font lump of character ch (ASCII, capitals made of small letters), -1 if it has none
  integer(int32) function ui_fontidx(ch) result(i)
    integer(int32), intent(in) :: ch
    integer(int32) :: c
    c = ch
    if (c >= 97 .and. c <= 122) c = c - 32
    i = c - HU_FONTSTART
    if (i < 0 .or. i >= HU_FONTSIZE) i = -1
  end function ui_fontidx

  !> width of a text in pixels (10 sec. 0.3, one line)
  integer(int32) function ui_textwidth(s) result(w)
    character(len=*), intent(in) :: s
    integer(int32) :: i, k
    w = 0
    do i = 1, len(s)
      k = ui_fontidx(iachar(s(i:i)))
      if (k < 0) then
        w = w + 4
      else
        w = w + v_patch_width(hu_fontlump(k))
      end if
    end do
  end function ui_textwidth

  !> menu text (M_WriteText): newline goes back to x and 12 down; a character that would go beyond column 320 ends it
  subroutine ui_writetext(x, y, s)
    integer(int32), intent(in) :: x, y
    character(len=*), intent(in) :: s
    integer(int32) :: cx, cy, i, k, w
    cx = x; cy = y
    do i = 1, len(s)
      if (s(i:i) == achar(10)) then
        cx = x; cy = cy + 12
        cycle
      end if
      k = ui_fontidx(iachar(s(i:i)))
      if (k < 0) then
        cx = cx + 4
        cycle
      end if
      w = v_patch_width(hu_fontlump(k))
      if (cx + w > SCREENWIDTH) exit
      call v_drawpatch(cx, cy, 0, hu_fontlump(k))
      cx = cx + w
    end do
  end subroutine ui_writetext

  !> a map cheat/log helper: lower-case hex of an unsigned 32 bit pattern
  function ui_hex(v) result(s)
    integer(int32), intent(in) :: v
    character(len=:), allocatable :: s
    character(len=8) :: b
    write (b, '(z8.8)') v
    s = b
    do while (len(s) > 1 .and. s(1:1) == '0')
      s = s(2:)
    end do
    s = lower_s(s)
  end function ui_hex

  pure function lower_s(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i
    r = s
    do i = 1, len(s)
      if (s(i:i) >= 'A' .and. s(i:i) <= 'Z') r(i:i) = achar(iachar(s(i:i)) + 32)
    end do
  end function lower_s

  !> path of the saved game of a slot (12 sec. 4.1)
  function ui_savefilename(slot) result(s)
    integer(int32), intent(in) :: slot
    character(len=:), allocatable :: s
    if (allocated(savedir)) then
      s = savedir // 'doomsav' // itoa(slot) // '.dsg'
    else
      s = 'doomsav' // itoa(slot) // '.dsg'
    end if
  end function ui_savefilename

  !> 10 sec. 0.4 step 7: the pause graphic, if paused (any screen). Call before m_drawer.
  subroutine ui_drawpause()
    integer(int32) :: v, h, wx, wy, y
    if (.not. paused) return
    if (screenblocks >= 10) then
      v = 320; h = 168; wx = 0; wy = 0
    else
      v = 32 * screenblocks
      h = iand((screenblocks * 168) / 10, not(7))
      wx = (320 - v) / 2
      wy = (168 - h) / 2
    end if
    if (automapactive) then
      y = 4
    else
      y = wy + 4
    end if
    call ui_dp(wx + (v - 68) / 2, y, 'M_PAUSE')
  end subroutine ui_drawpause

  !> the game loop calls this when a level is completed (01 sec. 6.2 step 2): the automap closes, mark set (10 sec. 0.5)
  subroutine ui_levelcompleted()
    if (automapactive) call am_stop()
    am_hidesview = .true.
    cur_palette = 0
    st_palette = -1
  end subroutine ui_levelcompleted

  !> player 0..3 -> pointer-free helper: is gamemode commercial (Doom II file)
  logical function ui_commercial() result(r)
    r = (gamemode == GM_COMMERCIAL)
  end function ui_commercial

end module m_ui
