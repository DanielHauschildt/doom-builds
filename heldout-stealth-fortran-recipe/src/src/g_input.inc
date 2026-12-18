  ! ======================================================================================
  ! Settings file (chapter 01 §8), input reports (§2.1-§2.3), making a command (§2.5, §2.6), cheats (§9)
  ! ======================================================================================

  ! ---- keyboard numbers (scan codes) <-> internal key codes ----
  integer function scan_to_key(sc)
    integer, intent(in) :: sc
    character(len=*), parameter :: row1 = 'qwertyuiop', row2 = 'asdfghjkl', row3 = 'zxcvbnm'
    scan_to_key = 0
    select case (sc)
    case (1); scan_to_key = KEY_ESCAPE
    case (2:10); scan_to_key = 48 + sc - 1
    case (11); scan_to_key = 48
    case (12); scan_to_key = KEY_MINUS
    case (13); scan_to_key = KEY_EQUALS
    case (14); scan_to_key = KEY_BACKSPACE
    case (15); scan_to_key = KEY_TAB
    case (16:25); scan_to_key = iachar(row1(sc-15:sc-15))
    case (26); scan_to_key = iachar('[')
    case (27); scan_to_key = iachar(']')
    case (28); scan_to_key = KEY_ENTER
    case (29); scan_to_key = KEY_RCTRL
    case (30:38); scan_to_key = iachar(row2(sc-29:sc-29))
    case (39); scan_to_key = iachar(';')
    case (40); scan_to_key = iachar("'")
    case (41); scan_to_key = iachar('`')
    case (42, 54); scan_to_key = KEY_RSHIFT
    case (43); scan_to_key = iachar('\')
    case (44:50); scan_to_key = iachar(row3(sc-43:sc-43))
    case (51); scan_to_key = iachar(',')
    case (52); scan_to_key = iachar('.')
    case (53); scan_to_key = iachar('/')
    case (55); scan_to_key = iachar('*')
    case (56); scan_to_key = KEY_RALT
    case (57); scan_to_key = 32
    case (58); scan_to_key = KEY_CAPSLOCK
    case (59:68); scan_to_key = KEY_F1 + sc - 59
    case (69); scan_to_key = KEY_PAUSE
    case (70); scan_to_key = KEY_SCRLCK
    case (71); scan_to_key = KEY_HOME
    case (72); scan_to_key = KEY_UPARROW
    case (73); scan_to_key = KEY_PGUP
    case (74); scan_to_key = KEY_MINUS
    case (75); scan_to_key = KEY_LEFTARROW
    case (77); scan_to_key = KEY_RIGHTARROW
    case (78); scan_to_key = iachar('+')
    case (79); scan_to_key = KEY_END
    case (80); scan_to_key = KEY_DOWNARROW
    case (81); scan_to_key = KEY_PGDN
    case (82); scan_to_key = KEY_INS
    case (83); scan_to_key = KEY_DEL
    case (87); scan_to_key = KEY_F11
    case (88); scan_to_key = KEY_F12
    case (126); scan_to_key = KEY_PRTSCR
    end select
  end function

  integer function key_to_scan(k)
    integer, intent(in) :: k
    integer :: sc
    key_to_scan = 0
    if (k == 0) return
    if (k == KEY_RSHIFT) then
      key_to_scan = 54
      return
    end if
    do sc = 1, 127
      if (scan_to_key(sc) == k) then
        key_to_scan = sc
        return
      end if
    end do
  end function

  ! ---- the settings: name, pointer-free access by index ----
  function setting_name(i) result(nm)
    integer, intent(in) :: i
    character(len=24) :: nm
    character(len=24), parameter :: names(NSETTINGS) = [character(len=24) :: &
         'mouse_sensitivity', 'sfx_volume', 'music_volume', 'show_messages', 'key_right', 'key_left', 'key_up', &
         'key_down', 'key_strafeleft', 'key_straferight', 'key_fire', 'key_use', 'key_strafe', 'key_speed', &
         'use_mouse', 'mouseb_fire', 'mouseb_strafe', 'mouseb_forward', 'use_joystick', 'joyb_fire', &
         'joyb_strafe', 'joyb_use', 'joyb_speed', 'screenblocks', 'detaillevel', 'snd_channels', 'usegamma', &
         'mouseb_speed', 'mouseb_strafeleft', 'mouseb_straferight', 'mouseb_turnleft', 'mouseb_turnright', &
         'mouseb_backward', 'mouseb_use', 'mouseb_prevweapon', 'mouseb_nextweapon', 'joyb_strafeleft', &
         'joyb_straferight', 'joyb_prevweapon', 'joyb_nextweapon', 'dclick_use', 'key_pause', 'key_spy', &
         'key_demo_quit', 'key_weapon1', 'key_weapon2', 'key_weapon3', 'key_weapon4', 'key_weapon5', &
         'key_weapon6', 'key_weapon7', 'key_weapon8', 'key_prevweapon', 'key_nextweapon', 'savedir', &
         'chatmacro0', 'chatmacro1', 'chatmacro2']
    nm = names(i)
  end function

  logical function setting_is_key(i)
    integer, intent(in) :: i
    setting_is_key = (i >= 5 .and. i <= 14) .or. (i >= 42 .and. i <= 54)
  end function

  ! get (set=.false.) or set a numeric setting
  subroutine setting_value(i, v, set)
    integer, intent(in) :: i
    integer, intent(inout) :: v
    logical, intent(in) :: set
    integer :: w
    if (setting_is_key(i) .and. set) then
      w = 0
      if (v >= 0 .and. v <= 127) w = scan_to_key(v)
    else
      w = v
    end if
    select case (i)
    case (1); call sv(mouseSensitivity)
    case (2); call sv(sfxVolume)
    case (3); call sv(musicVolume)
    case (4); call sv(showMessages)
    case (5); call sv(key_right)
    case (6); call sv(key_left)
    case (7); call sv(key_up)
    case (8); call sv(key_down)
    case (9); call sv(key_strafeleft)
    case (10); call sv(key_straferight)
    case (11); call sv(key_fire)
    case (12); call sv(key_use)
    case (13); call sv(key_strafe)
    case (14); call sv(key_speed)
    case (15); call sv(use_mouse)
    case (16); call sv(mouseb_fire)
    case (17); call sv(mouseb_strafe)
    case (18); call sv(mouseb_forward)
    case (19); call sv(use_joystick)
    case (20); call sv(joyb_fire_s)
    case (21); call sv(joyb_strafe)
    case (22); call sv(joyb_use_s)
    case (23); call sv(joyb_speed)
    case (24); call sv(screenblocks)
    case (25); call sv(detaillevel)
    case (26); call sv(snd_channels)
    case (27); call sv(usegamma)
    case (28); call sv(mouseb_speed)
    case (29); call sv(mouseb_strafeleft)
    case (30); call sv(mouseb_straferight)
    case (31); call sv(mouseb_turnleft)
    case (32); call sv(mouseb_turnright)
    case (33); call sv(mouseb_backward)
    case (34); call sv(mouseb_use)
    case (35); call sv(mouseb_prevweapon)
    case (36); call sv(mouseb_nextweapon)
    case (37); call sv(joyb_strafeleft)
    case (38); call sv(joyb_straferight)
    case (39); call sv(joyb_prevweapon)
    case (40); call sv(joyb_nextweapon)
    case (41); call sv(dclick_use)
    case (42); call sv(kb_pause)
    case (43); call sv(kb_spy)
    case (44); call sv(kb_demo_quit)
    case (45:52); call sv(key_weapon(i - 44))
    case (53); call sv(key_prevweapon)
    case (54); call sv(key_nextweapon)
    end select
    if (.not. set) then
      if (setting_is_key(i)) w = key_to_scan(w)
      v = w
    end if
  contains
    subroutine sv(var)
      integer, intent(inout) :: var
      if (set) then
        var = w
      else
        w = var
      end if
    end subroutine
  end subroutine

  integer function parse_number(s, ok)
    character(len=*), intent(in) :: s
    logical, intent(out) :: ok
    integer :: i, base, d, c, sgn, j
    character(len=len(s)) :: t
    t = adjustl(s)
    parse_number = 0
    ok = .false.
    j = len_trim(t)
    if (j == 0) return
    sgn = 1
    i = 1
    if (t(1:1) == '-') then
      sgn = -1; i = 2
    end if
    base = 10
    if (j >= i + 1 .and. (t(i:i+1) == '0x' .or. t(i:i+1) == '0X')) then
      base = 16; i = i + 2
    else if (t(i:i) == '0' .and. j > i) then
      base = 8; i = i + 1
    end if
    do while (i <= j)
      c = iachar(t(i:i))
      if (c >= 48 .and. c <= 57) then
        d = c - 48
      else if (c >= 97 .and. c <= 102) then
        d = c - 87
      else if (c >= 65 .and. c <= 70) then
        d = c - 55
      else
        exit
      end if
      if (d >= base) exit
      parse_number = parse_number * base + d
      ok = .true.
      i = i + 1
    end do
    if (base /= 10 .and. .not. ok) ok = .true.
    parse_number = sgn * parse_number
  end function

  subroutine M_LoadDefaults()
    integer :: u, ios, i, k, v, c
    character(len=1024) :: line
    character(len=64) :: nm
    character(len=:), allocatable :: val
    logical :: ok, ex
    do i = 0, 9
      chatmacro(i) = txt_orig(TXT_CHAT_MACRO_0 + i)%s
    end do
    inquire(file=trim(configfile), exist=ex)
    if (.not. ex) return
    open(newunit=u, file=trim(configfile), status='old', action='read', iostat=ios)
    if (ios /= 0) return
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      ! characters at the end that can't be printed are removed
      k = len_trim(line)
      do while (k > 0)
        c = iachar(line(k:k))
        if (c >= 33 .and. c <= 126) exit
        k = k - 1
      end do
      line = line(1:k)
      line = adjustl(line)
      k = scan(trim(line), ' ' // achar(9))
      if (k == 0) cycle
      nm = line(1:k-1)
      val = trim(adjustl(line(k+1:)))
      do while (len(val) > 0)
        if (val(1:1) /= achar(9)) exit
        val = val(2:)
      end do
      if (len(val) == 0) cycle
      if (val(1:1) == '"') then
        val = val(2:)
        k = index(val, '"', back=.true.)
        if (k > 0) val = val(1:k-1)
        if (trim(nm) == 'savedir') then
          savedir = val
        else if (nm(1:min(9,len_trim(nm))) == 'chatmacro' .and. len_trim(nm) == 10) then
          k = iachar(nm(10:10)) - 48
          if (k >= 0 .and. k <= 9) chatmacro(k) = val
        end if
        cycle
      end if
      do i = 1, NSETTINGS
        if (trim(setting_name(i)) == trim(nm)) then
          v = parse_number(val, ok)
          if (ok) call setting_value(i, v, .true.)
          exit
        end if
      end do
    end do
    close(u)
    screenblocks = max(3, min(11, screenblocks))
    detaillevel = max(0, min(1, detaillevel))
    usegamma = max(0, min(4, usegamma))
    sfxVolume = max(0, min(15, sfxVolume))
    musicVolume = max(0, min(15, musicVolume))
    mouseSensitivity = max(0, min(9, mouseSensitivity))
  end subroutine

  subroutine M_SaveDefaults()
    integer :: u, ios, i, v
    character(len=30) :: nm
    open(newunit=u, file=trim(configfile), status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    do i = 1, 54
      nm = setting_name(i)
      call setting_value(i, v, .false.)
      write(u, '(a,a)') nm, itoa(v)
    end do
    write(u, '(a,a)') 'savedir                       ', '"' // trim(savedir) // '"'
    do i = 0, 9
      write(u, '(a,i1,a,a)') 'chatmacro', i, '                    ', '"' // trim(chatmacro(i)) // '"'
    end do
    close(u)
  end subroutine

  ! ===================== reports (§2.1, §2.2) =====================
  subroutine D_ProcessEvents()
    type(event_t) :: ev
    logical :: r
    do while (eventtail /= eventhead)
      ev = events(eventtail)
      eventtail = iand(eventtail + 1, 63)
      if (gamemode == GM_COMMERCIAL .and. .not. gamemap_has_map01) cycle
      r = M_Responder(ev)
      call G_CheckRequests()
      if (r) cycle
      r = G_Responder(ev)
      call G_CheckRequests()
    end do
  end subroutine

  logical function G_Responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: k, i
    eaten = .false.
    ! F12: view of another player
    if (gamestate == GS_LEVEL .and. ev%type == EV_KEYDOWN .and. ev%data1 == kb_spy .and. &
         (playdemo_opt .or. deathmatch == 0)) then
      do i = 1, 4
        displayplayer = mod(displayplayer + 1, 4)
        if (playeringame(displayplayer) .or. displayplayer == consoleplayer) exit
      end do
      eaten = .true.
      return
    end if
    ! title loop and recordings
    if (gameaction == GA_NOTHING .and. .not. playdemo_opt .and. (demoplayback .or. gamestate == GS_DEMOSCREEN)) then
      if (ev%type == EV_KEYDOWN .or. ((ev%type == EV_MOUSE .or. ev%type == EV_JOYSTICK) .and. ev%data1 /= 0)) then
        call M_StartControlPanel()
        eaten = .true.
      end if
      return
    end if
    if (gamestate == GS_LEVEL) then
      if (HU_Responder(ev)) then
        eaten = .true.
        return
      end if
      if (ev%type == EV_KEYDOWN) call cheat_responder(ev%data1)
      call G_CheckRequests()
      if (AM_Responder(ev)) then
        eaten = .true.
        return
      end if
    end if
    if (gamestate == GS_FINALE) then
      if (F_Responder(ev)) then
        eaten = .true.
        return
      end if
    end if
    select case (ev%type)
    case (EV_KEYDOWN)
      k = ev%data1
      if (k == kb_pause) then
        sendpause = .true.
        eaten = .true.
        return
      end if
      if (k == key_nextweapon .and. k /= 0) next_weapon = 1
      if (k == key_prevweapon .and. k /= 0) next_weapon = -1
      if (k >= 0 .and. k <= 255) gamekeydown(k) = .true.
      eaten = .true.
    case (EV_KEYUP)
      k = ev%data1
      if (k >= 0 .and. k <= 255) gamekeydown(k) = .false.
    case (EV_MOUSE)
      if (use_mouse == 0) return
      do i = 0, 7
        if (btest(ev%data1, i) .and. .not. mousebuttons(i)) then
          if (i == mouseb_nextweapon) next_weapon = 1
          if (i == mouseb_prevweapon) next_weapon = -1
        end if
        mousebuttons(i) = btest(ev%data1, i)
      end do
      mousex = ev%data2 * (mouseSensitivity + 5) / 10
      mousey = ev%data3 * (mouseSensitivity + 5) / 10
      eaten = .true.
    case (EV_JOYSTICK)
      do i = 0, 7
        if (btest(ev%data1, i) .and. .not. joybuttons(i)) then
          if (i == joyb_nextweapon) next_weapon = 1
          if (i == joyb_prevweapon) next_weapon = -1
        end if
        joybuttons(i) = btest(ev%data1, i)
      end do
      joyxmove = ev%data2
      joyymove = ev%data3
      eaten = .true.
    end select
  end function

  logical function mb(i)
    integer, intent(in) :: i
    mb = .false.
    if (i >= 0 .and. i <= 7) mb = mousebuttons(i)
  end function
  logical function jb(i)
    integer, intent(in) :: i
    jb = .false.
    if (i >= 0 .and. i <= 7) jb = joybuttons(i)
  end function
  logical function kd(k)
    integer, intent(in) :: k
    kd = .false.
    if (k > 0 .and. k <= 255) kd = gamekeydown(k)
  end function

  ! §2.6: the weapon number for next/previous weapon
  integer function G_NextWeapon(dir)
    integer, intent(in) :: dir
    integer, parameter :: order(0:8) = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, &
         WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG]
    integer :: cur, i, start, w
    logical :: ok
    associate (p => players(consoleplayer))
      cur = p%readyweapon
      if (p%pendingweapon /= WP_NOCHANGE) cur = p%pendingweapon
      start = 0
      do i = 0, 8
        if (order(i) == cur) start = i
      end do
      i = start
      do
        i = modulo(i + dir, 9)
        w = order(i)
        ok = p%weaponowned(w)
        if (w == WP_SUPERSHOTGUN .and. gamemode /= GM_COMMERCIAL) ok = .false.
        if ((w == WP_PLASMA .or. w == WP_BFG) .and. gamemode == GM_SHAREWARE) ok = .false.
        if (w == WP_FIST .and. p%weaponowned(WP_CHAINSAW) .and. p%powers(PW_STRENGTH) == 0) ok = .false.
        if (ok .or. i == start) exit
      end do
    end associate
    if (w == WP_CHAINSAW) w = WP_FIST
    if (w == WP_SUPERSHOTGUN) w = WP_SHOTGUN
    G_NextWeapon = w
  end function

  ! ===================== making a command (§2.5) =====================
  subroutine G_BuildTiccmd(cmd, tic)
    type(ticcmd_t), intent(out) :: cmd
    integer, intent(in) :: tic
    logical :: strafe, bstrafe, fwdb
    integer :: speed, tspeed, forward, side, i, desired, rounded
    cmd = ticcmd_t()
    cmd%consistancy = consistancy(consoleplayer, mod(tic, 128))
    strafe = kd(key_strafe) .or. mb(mouseb_strafe) .or. jb(joyb_strafe)
    speed = 0
    if (kd(key_speed) .or. jb(joyb_speed) .or. mb(mouseb_speed) .or. joyb_speed >= 20) speed = 1
    forward = 0
    side = 0
    if (joyxmove /= 0 .or. kd(key_right) .or. kd(key_left) .or. mb(mouseb_turnleft) .or. mb(mouseb_turnright)) then
      turnheld = turnheld + ticdup
    else
      turnheld = 0
    end if
    if (turnheld < SLOWTURNTICS) then
      tspeed = 2
    else
      tspeed = speed
    end if
    if (strafe) then
      if (kd(key_right) .or. mb(mouseb_turnright)) side = side + sidemove(speed)
      if (kd(key_left) .or. mb(mouseb_turnleft)) side = side - sidemove(speed)
      if (joyxmove > 0) side = side + sidemove(speed)
      if (joyxmove < 0) side = side - sidemove(speed)
    else
      if (kd(key_right) .or. mb(mouseb_turnright)) cmd%angleturn = cmd%angleturn - angleturn(tspeed)
      if (kd(key_left) .or. mb(mouseb_turnleft)) cmd%angleturn = cmd%angleturn + angleturn(tspeed)
      if (joyxmove > 0) cmd%angleturn = cmd%angleturn - angleturn(tspeed)
      if (joyxmove < 0) cmd%angleturn = cmd%angleturn + angleturn(tspeed)
    end if
    if (kd(key_up)) forward = forward + forwardmove(speed)
    if (kd(key_down) .or. mb(mouseb_backward)) forward = forward - forwardmove(speed)
    if (joyymove < 0) forward = forward + forwardmove(speed)
    if (joyymove > 0) forward = forward - forwardmove(speed)
    if (kd(key_strafeleft) .or. mb(mouseb_strafeleft) .or. jb(joyb_strafeleft)) side = side - sidemove(speed)
    if (kd(key_straferight) .or. mb(mouseb_straferight) .or. jb(joyb_straferight)) side = side + sidemove(speed)
    if (joystrafemove < 0) side = side - sidemove(speed)
    if (joystrafemove > 0) side = side + sidemove(speed)
    cmd%chatchar = HU_DequeueChatChar()
    if (kd(key_fire) .or. mb(mouseb_fire) .or. jb(joyb_fire_s)) cmd%buttons = ior(cmd%buttons, BT_ATTACK)
    if (kd(key_use) .or. mb(mouseb_use) .or. jb(joyb_use_s)) then
      cmd%buttons = ior(cmd%buttons, BT_USE)
      dclicks = 0
    end if
    if (next_weapon /= 0 .and. gamestate == GS_LEVEL) then
      i = G_NextWeapon(next_weapon)
      cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, ishft(i, BT_WEAPONSHIFT)))
    else
      do i = 1, 8
        if (kd(key_weapon(i))) then
          cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, ishft(i - 1, BT_WEAPONSHIFT)))
          exit
        end if
      end do
    end if
    next_weapon = 0
    if (mb(mouseb_forward)) forward = forward + forwardmove(speed)
    ! double clicks
    if (dclick_use /= 0) then
      fwdb = mb(mouseb_forward)
      if (fwdb .neqv. dclickstate .and. dclicktime > 1) then
        dclickstate = fwdb
        if (dclickstate) dclicks = dclicks + 1
        if (dclicks == 2) then
          cmd%buttons = ior(cmd%buttons, BT_USE)
          dclicks = 0
        else
          dclicktime = 0
        end if
      else
        dclicktime = dclicktime + ticdup
        if (dclicktime > 20) then
          dclicks = 0
          dclickstate = .false.
        end if
      end if
      bstrafe = mb(mouseb_strafe) .or. jb(joyb_strafe)
      if (bstrafe .neqv. dclickstate2 .and. dclicktime2 > 1) then
        dclickstate2 = bstrafe
        if (dclickstate2) dclicks2 = dclicks2 + 1
        if (dclicks2 == 2) then
          cmd%buttons = ior(cmd%buttons, BT_USE)
          dclicks2 = 0
        else
          dclicktime2 = 0
        end if
      else
        dclicktime2 = dclicktime2 + ticdup
        if (dclicktime2 > 20) then
          dclicks2 = 0
          dclickstate2 = .false.
        end if
      end if
    end if
    forward = forward + mousey
    if (strafe) then
      side = side + mousex * 2
    else
      cmd%angleturn = cmd%angleturn - mousex * 8
    end if
    mousex = 0
    mousey = 0
    forward = max(-forwardmove(1), min(forwardmove(1), forward))
    side = max(-forwardmove(1), min(forwardmove(1), side))
    cmd%forwardmove = wrap8(forward)
    cmd%sidemove = wrap8(side)
    cmd%angleturn = wrap16(cmd%angleturn)
    if (sendpause) then
      sendpause = .false.
      cmd%buttons = ior(BT_SPECIAL, BTS_PAUSE)
    end if
    if (sendsave) then
      sendsave = .false.
      cmd%buttons = ior(BT_SPECIAL, ior(BTS_SAVEGAME, ishft(savegameslot, BTS_SAVESHIFT)))
    end if
    if (demorecording .or. shorttics) then
      desired = wrap16(cmd%angleturn + carry_turn)
      rounded = wrap16(iand(desired + 128, not(255)))
      carry_turn = wrap16(desired - rounded)
      cmd%angleturn = rounded
    end if
  end subroutine

  ! ===================== cheats (§9) =====================
  ! returns true when the cheat happens
  logical function cht_check(c, key)
    integer, intent(in) :: c, key
    integer :: n
    cht_check = .false.
    if (cheat_never(c)) return
    n = cheat_len(c)
    if (cheat_pos(c) < n) then
      if (key == iachar(cheat_seq(c)(cheat_pos(c)+1:cheat_pos(c)+1))) then
        cheat_pos(c) = cheat_pos(c) + 1
      else
        cheat_pos(c) = 0
      end if
    else if (cheat_pos(c) - n < cheat_nparam(c)) then
      cheat_param(cheat_pos(c) - n + 1, c) = key
      cheat_pos(c) = cheat_pos(c) + 1
    end if
    if (cheat_pos(c) == n + cheat_nparam(c)) then
      cheat_pos(c) = 0
      cht_check = .true.
    end if
  end function

  function hex32(v) result(s)
    integer, intent(in) :: v
    character(len=:), allocatable :: s
    character(len=16) :: b
    write(b, '(z0)') v
    s = lower(trim(b))
  end function

  subroutine cheat_responder(key)
    integer, intent(in) :: key
    integer :: i, a, b, n, mus, epsd, map
    logical :: noclip
    if (gamestate /= GS_LEVEL) return
    if (netgame) return
    associate (plyr => players(consoleplayer))
      if (gameskill /= 4) then
        ! group 1, first only
        if (cht_check(CH_GOD, key)) then
          plyr%cheats = ieor(plyr%cheats, CF_GODMODE)
          if (iand(plyr%cheats, CF_GODMODE) /= 0) then
            if (plyr%mo /= 0) mobjs(plyr%mo)%health = 100
            plyr%health = 100
            call g_msg(txt(TXT_CHEAT_GOD_MODE_ON)%s)
          else
            call g_msg(txt(TXT_CHEAT_GOD_MODE_OFF)%s)
          end if
        else if (cht_check(CH_FA, key)) then
          plyr%armorpoints = 200
          plyr%armortype = 2
          plyr%weaponowned = .true.
          plyr%ammo = plyr%maxammo
          call g_msg(txt(TXT_CHEAT_WEAPONS)%s)
        else if (cht_check(CH_KFA, key)) then
          plyr%armorpoints = 200
          plyr%armortype = 2
          plyr%weaponowned = .true.
          plyr%ammo = plyr%maxammo
          plyr%cards = .true.
          call g_msg(txt(TXT_CHEAT_WEAPONS_AND_KEYS)%s)
        else if (cht_check(CH_MUS, key)) then
          call g_msg(txt(TXT_CHEAT_MUSIC)%s)
          a = cheat_param(1, CH_MUS) - 48
          b = cheat_param(2, CH_MUS) - 48
          if (gamemode == GM_COMMERCIAL .or. gameversion < GV_ULTIMATE) then
            n = a * 10 + b
            if (n > 35) then
              call g_msg(txt(TXT_CHEAT_NO_SUCH_MUSIC)%s)
            else
              mus = S_MusicNum('runnin') + n - 1
              if (mus < 1) call I_Error('Bad music number ' // itoa(mus))
              call S_ChangeMusic(mus, .true.)
            end if
          else
            n = (a - 1) * 9 + (b - 1)
            if (n > 31) then
              call g_msg(txt(TXT_CHEAT_NO_SUCH_MUSIC)%s)
            else
              mus = S_MusicNum('e1m1') + n
              if (mus < 1) call I_Error('Bad music number ' // itoa(mus))
              call S_ChangeMusic(mus, .true.)
            end if
          end if
        else
          if (gamemode == GM_COMMERCIAL) then
            noclip = cht_check(CH_NOCLIP2, key)
          else
            noclip = cht_check(CH_NOCLIP1, key)
          end if
          if (noclip) then
            plyr%cheats = ieor(plyr%cheats, CF_NOCLIP)
            if (iand(plyr%cheats, CF_NOCLIP) /= 0) then
              call g_msg(txt(TXT_CHEAT_NO_CLIPPING_ON)%s)
            else
              call g_msg(txt(TXT_CHEAT_NO_CLIPPING_OFF)%s)
            end if
          end if
        end if
        ! group 2: all six
        do i = 0, 5
          if (cht_check(CH_BEHOLDV + i, key)) then
            if (plyr%powers(i) == 0) then
              if (P_GivePower(consoleplayer, i)) continue
            else if (i /= PW_STRENGTH) then
              plyr%powers(i) = 1
            else
              plyr%powers(i) = 0
            end if
            call g_msg(txt(TXT_CHEAT_POWER_UP_TOGGLED)%s)
          end if
        end do
        ! group 3, first only
        if (cht_check(CH_BEHOLD, key)) then
          call g_msg(txt(TXT_CHEAT_POWER_UP_LIST)%s)
        else if (cht_check(CH_CHOPPERS, key)) then
          plyr%weaponowned(WP_CHAINSAW) = .true.
          plyr%powers(PW_INVULNERABILITY) = 1
          call g_msg(txt(TXT_CHEAT_CHAINSAW)%s)
        else if (cht_check(CH_MYPOS, key)) then
          if (plyr%mo /= 0) call g_msg('ang=0x' // hex32(mobjs(plyr%mo)%angle) // ';x,y=(0x' // &
               hex32(mobjs(plyr%mo)%x) // ',0x' // hex32(mobjs(plyr%mo)%y) // ')')
        end if
      end if
      ! 4. idclev
      if (cht_check(CH_CLEV, key)) then
        a = cheat_param(1, CH_CLEV) - 48
        b = cheat_param(2, CH_CLEV) - 48
        if (gamemode == GM_COMMERCIAL) then
          epsd = 1
          map = a * 10 + b
          if (map < 1 .or. map > 40) return
        else
          epsd = a
          map = b
          if (epsd < 1 .or. map < 1 .or. map > 9) return
          if (epsd > 4) return
          if (epsd == 4 .and. gameversion < GV_ULTIMATE) return
        end if
        call g_msg(txt(TXT_CHEAT_CHANGING_LEVEL)%s)
        call G_DeferedInitNew(gameskill, epsd, map)
      end if
    end associate
  end subroutine
