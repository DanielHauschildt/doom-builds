! Chapter 01 sec. 2 (input, commands) and sec. 8 (settings file). VARIANT sec. 3.2: wait button (key_wait).
submodule (m_game) g_input
  use m_ui
  use m_video, only: usegamma
  use m_sound, only: snd_channels
  use m_argv
  implicit none

  !> scan code (01 sec. 8.1 table) -> key code of the program
  integer(int32), parameter :: sc2key(0:127) = [ &
    0, 27, 49, 50, 51, 52, 53, 54, 55, 56, 57, 48, 45, 61, 127, 9, &                          ! 0-15
    113, 119, 101, 114, 116, 121, 117, 105, 111, 112, 91, 93, 13, 157, 97, 115, &              ! 16-31
    100, 102, 103, 104, 106, 107, 108, 59, 39, 96, 182, 92, 122, 120, 99, 118, &               ! 32-47
    98, 110, 109, 44, 46, 47, 182, 42, 184, 32, 186, 187, 188, 189, 190, 191, &                ! 48-63
    192, 193, 194, 195, 196, 255, 198, 199, 173, 201, 45, 172, 204, 174, 43, 207, &             ! 64-79
    175, 209, 210, 211, 0, 0, 0, 215, 216, 0, 0, 0, 0, 0, 0, 0, &                              ! 80-95
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &                                         ! 96-111
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 217, 0]                                          ! 112-127

  ! settings: names and kinds (k = key, i = number, s = chat text)
  integer(int32), parameter :: NSET = 67
  character(len=20), parameter :: setnames(NSET) = [character(len=20) :: &
    'mouse_sensitivity', 'sfx_volume', 'music_volume', 'show_messages', 'key_right', 'key_left', 'key_up', &
    'key_down', 'key_strafeleft', 'key_straferight', 'key_fire', 'key_use', 'key_strafe', 'key_speed', 'use_mouse', &
    'mouseb_fire', 'mouseb_strafe', 'mouseb_forward', 'use_joystick', 'joyb_fire', 'joyb_strafe', 'joyb_use', &
    'joyb_speed', 'screenblocks', 'detaillevel', 'snd_channels', 'usegamma', &
    'chatmacro0', 'chatmacro1', 'chatmacro2', 'chatmacro3', 'chatmacro4', 'chatmacro5', 'chatmacro6', 'chatmacro7', &
    'chatmacro8', 'chatmacro9', &
    'mouseb_speed', 'mouseb_strafeleft', 'mouseb_straferight', 'mouseb_turnleft', 'mouseb_turnright', &
    'mouseb_backward', 'mouseb_use', 'mouseb_prevweapon', 'mouseb_nextweapon', 'joyb_strafeleft', &
    'joyb_straferight', 'joyb_prevweapon', 'joyb_nextweapon', 'dclick_use', 'key_pause', 'key_spy', &
    'key_demo_quit', 'key_weapon1', 'key_weapon2', 'key_weapon3', 'key_weapon4', 'key_weapon5', 'key_weapon6', &
    'key_weapon7', 'key_weapon8', 'key_prevweapon', 'key_nextweapon', 'key_wait', 'mouse_grab', 'window_scale']
  integer(int32), parameter :: FIRST_EXTRA = 38   ! from here on: the further controls (-extraconfig file)
  integer(int32) :: window_scale_s = 3, mouse_grab_s = 1

contains

  integer(int32) function key_of_sc(sc)
    integer(int32), intent(in) :: sc
    key_of_sc = 0
    if (sc >= 0 .and. sc <= 127) key_of_sc = sc2key(sc)
  end function key_of_sc

  integer(int32) function sc_of_key(key)
    integer(int32), intent(in) :: key
    integer(int32) :: i
    sc_of_key = 0
    if (key == 0) return
    if (key == 182) then
      sc_of_key = 54; return
    end if
    do i = 0, 127
      if (sc2key(i) == key) then
        sc_of_key = i; return
      end if
    end do
  end function sc_of_key

  !> pointer-free access: get/set setting i as integer (keys as key codes)
  subroutine setting_set(i, v, sv)
    integer(int32), intent(in) :: i, v
    character(len=*), intent(in) :: sv
    select case (trim(setnames(i)))
    case ('mouse_sensitivity'); mouse_sensitivity = v
    case ('sfx_volume'); sfx_volume = max(0, min(15, v))
    case ('music_volume'); music_volume = max(0, min(15, v))
    case ('show_messages'); showmessages = v /= 0
    case ('key_right'); key_right = key_of_sc(v)
    case ('key_left'); key_left = key_of_sc(v)
    case ('key_up'); key_up = key_of_sc(v)
    case ('key_down'); key_down = key_of_sc(v)
    case ('key_strafeleft'); key_strafeleft = key_of_sc(v)
    case ('key_straferight'); key_straferight = key_of_sc(v)
    case ('key_fire'); key_fire = key_of_sc(v)
    case ('key_use'); key_use = key_of_sc(v)
    case ('key_strafe'); key_strafe = key_of_sc(v)
    case ('key_speed'); key_speed = key_of_sc(v)
    case ('use_mouse'); use_mouse = v
    case ('mouseb_fire'); mouseb_fire = v
    case ('mouseb_strafe'); mouseb_strafe = v
    case ('mouseb_forward'); mouseb_forward = v
    case ('use_joystick'); use_joystick = v
    case ('joyb_fire'); joyb_fire = v
    case ('joyb_strafe'); joyb_strafe = v
    case ('joyb_use'); joyb_use = v
    case ('joyb_speed'); joyb_speed = v
    case ('screenblocks'); screenblocks = max(3, min(11, v)); ui_setsizeneeded = .true.
    case ('detaillevel'); detaillevel = max(0, min(1, v)); ui_setsizeneeded = .true.
    case ('snd_channels'); snd_channels = v
    case ('usegamma'); usegamma = max(0, min(4, v))
    case ('mouseb_speed'); mouseb_speed = v
    case ('mouseb_strafeleft'); mouseb_strafeleft = v
    case ('mouseb_straferight'); mouseb_straferight = v
    case ('mouseb_turnleft'); mouseb_turnleft = v
    case ('mouseb_turnright'); mouseb_turnright = v
    case ('mouseb_backward'); mouseb_backward = v
    case ('mouseb_use'); mouseb_use = v
    case ('mouseb_prevweapon'); mouseb_prevweapon = v
    case ('mouseb_nextweapon'); mouseb_nextweapon = v
    case ('joyb_strafeleft'); joyb_strafeleft = v
    case ('joyb_straferight'); joyb_straferight = v
    case ('joyb_prevweapon'); joyb_prevweapon = v
    case ('joyb_nextweapon'); joyb_nextweapon = v
    case ('dclick_use'); dclick_use = v
    case ('key_pause'); key_pausek = key_of_sc(v)
    case ('key_spy'); key_spy = key_of_sc(v)
    case ('key_demo_quit'); key_demo_quit = key_of_sc(v)
    case ('key_weapon1'); key_weapon(1) = key_of_sc(v)
    case ('key_weapon2'); key_weapon(2) = key_of_sc(v)
    case ('key_weapon3'); key_weapon(3) = key_of_sc(v)
    case ('key_weapon4'); key_weapon(4) = key_of_sc(v)
    case ('key_weapon5'); key_weapon(5) = key_of_sc(v)
    case ('key_weapon6'); key_weapon(6) = key_of_sc(v)
    case ('key_weapon7'); key_weapon(7) = key_of_sc(v)
    case ('key_weapon8'); key_weapon(8) = key_of_sc(v)
    case ('key_prevweapon'); key_prevweapon = key_of_sc(v)
    case ('key_nextweapon'); key_nextweapon = key_of_sc(v)
    case ('key_wait'); key_wait = key_of_sc(v)
    case ('mouse_grab'); mouse_grab_s = v
    case ('window_scale'); window_scale_s = v
    case default
      if (setnames(i)(1:9) == 'chatmacro') chatmacros(iachar(setnames(i)(10:10)) - 48) = sv
    end select
  end subroutine setting_set

  !> value to write: number, or text for chat macros (str = .true.)
  subroutine setting_get(i, v, sv, str)
    integer(int32), intent(in) :: i
    integer(int32), intent(out) :: v
    character(len=:), allocatable, intent(out) :: sv
    logical, intent(out) :: str
    integer(int32) :: n
    str = .false.; sv = ''; v = 0
    select case (trim(setnames(i)))
    case ('mouse_sensitivity'); v = mouse_sensitivity
    case ('sfx_volume'); v = sfx_volume
    case ('music_volume'); v = music_volume
    case ('show_messages'); v = merge(1, 0, showmessages)
    case ('key_right'); v = sc_of_key(key_right)
    case ('key_left'); v = sc_of_key(key_left)
    case ('key_up'); v = sc_of_key(key_up)
    case ('key_down'); v = sc_of_key(key_down)
    case ('key_strafeleft'); v = sc_of_key(key_strafeleft)
    case ('key_straferight'); v = sc_of_key(key_straferight)
    case ('key_fire'); v = sc_of_key(key_fire)
    case ('key_use'); v = sc_of_key(key_use)
    case ('key_strafe'); v = sc_of_key(key_strafe)
    case ('key_speed'); v = sc_of_key(key_speed)
    case ('use_mouse'); v = use_mouse
    case ('mouseb_fire'); v = mouseb_fire
    case ('mouseb_strafe'); v = mouseb_strafe
    case ('mouseb_forward'); v = mouseb_forward
    case ('use_joystick'); v = use_joystick
    case ('joyb_fire'); v = joyb_fire
    case ('joyb_strafe'); v = joyb_strafe
    case ('joyb_use'); v = joyb_use
    case ('joyb_speed'); v = joyb_speed
    case ('screenblocks'); v = screenblocks
    case ('detaillevel'); v = detaillevel
    case ('snd_channels'); v = snd_channels
    case ('usegamma'); v = usegamma
    case ('mouseb_speed'); v = mouseb_speed
    case ('mouseb_strafeleft'); v = mouseb_strafeleft
    case ('mouseb_straferight'); v = mouseb_straferight
    case ('mouseb_turnleft'); v = mouseb_turnleft
    case ('mouseb_turnright'); v = mouseb_turnright
    case ('mouseb_backward'); v = mouseb_backward
    case ('mouseb_use'); v = mouseb_use
    case ('mouseb_prevweapon'); v = mouseb_prevweapon
    case ('mouseb_nextweapon'); v = mouseb_nextweapon
    case ('joyb_strafeleft'); v = joyb_strafeleft
    case ('joyb_straferight'); v = joyb_straferight
    case ('joyb_prevweapon'); v = joyb_prevweapon
    case ('joyb_nextweapon'); v = joyb_nextweapon
    case ('dclick_use'); v = dclick_use
    case ('key_pause'); v = sc_of_key(key_pausek)
    case ('key_spy'); v = sc_of_key(key_spy)
    case ('key_demo_quit'); v = sc_of_key(key_demo_quit)
    case ('key_weapon1':'key_weapon8')
      n = iachar(setnames(i)(11:11)) - 48
      v = sc_of_key(key_weapon(n))
    case ('key_prevweapon'); v = sc_of_key(key_prevweapon)
    case ('key_nextweapon'); v = sc_of_key(key_nextweapon)
    case ('key_wait'); v = sc_of_key(key_wait)
    case ('mouse_grab'); v = mouse_grab_s
    case ('window_scale'); v = window_scale_s
    case default
      if (setnames(i)(1:9) == 'chatmacro') then
        str = .true.
        n = iachar(setnames(i)(10:10)) - 48
        sv = trim(chatmacros(n))
        if (len(sv) == 0) sv = get_text_by_key('chat macro ' // achar(48 + n))
      end if
    end select
  end subroutine setting_get

  !> number in decimal, 0x hexadecimal or leading-0 octal (01 sec. 8.1)
  integer(int32) function parse_num(s, ok) result(v)
    character(len=*), intent(in) :: s
    logical, intent(out) :: ok
    integer(int32) :: base, i, d, st
    logical :: neg
    v = 0; ok = .false.; st = 1; neg = .false.
    if (len(s) == 0) return
    if (s(1:1) == '-') then
      neg = .true.; st = 2
    end if
    base = 10
    if (len(s) >= st + 1) then
      if (s(st:st) == '0' .and. (s(st+1:st+1) == 'x' .or. s(st+1:st+1) == 'X')) then
        base = 16; st = st + 2
      else if (s(st:st) == '0') then
        base = 8
      end if
    end if
    do i = st, len(s)
      select case (s(i:i))
      case ('0':'9'); d = iachar(s(i:i)) - 48
      case ('a':'f'); d = iachar(s(i:i)) - 87
      case ('A':'F'); d = iachar(s(i:i)) - 55
      case default; exit
      end select
      if (d >= base) exit
      v = v * base + d
      ok = .true.
    end do
    if (neg) v = -v
  end function parse_num

  subroutine read_file(path)
    character(len=*), intent(in) :: path
    integer :: u, ios, i, p
    character(len=512) :: line
    character(len=:), allocatable :: nm, val
    integer(int32) :: v
    logical :: ok, ex
    inquire (file=path, exist=ex)
    if (.not. ex) return
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      ! characters that can't be printed are removed at the end
      p = len_trim(line)
      do while (p > 0)
        if (iachar(line(p:p)) > 32 .and. iachar(line(p:p)) < 127) exit
        p = p - 1
      end do
      line = line(1:p)
      line = adjustl(line)
      i = scan(trim(line), ' ' // achar(9))
      if (i == 0) cycle
      nm = line(1:i-1)
      val = trim(adjustl(line(i+1:)))
      if (len(val) == 0) cycle
      do i = 1, NSET
        if (trim(setnames(i)) == nm) then
          if (val(1:1) == '"') then
            val = val(2:)
            p = index(val, '"', back=.true.)
            if (p > 0) val = val(1:p-1)
            call setting_set(i, 0, val)
          else
            v = parse_num(val, ok)
            if (ok) call setting_set(i, v, '')
          end if
          exit
        end if
      end do
    end do
    close (u)
  end subroutine read_file

  module procedure g_load_settings
    character(len=512) :: home
    integer :: n
    if (len(m_arg_after('-config')) > 0) then
      configfile = m_arg_after('-config')
    else
      call get_environment_variable('HOME', home, length=n)
      if (n > 0) then
        configfile = trim(home) // '/.config/fortdoom/default.cfg'
      else
        configfile = 'default.cfg'
      end if
    end if
    if (len(m_arg_after('-extraconfig')) > 0) extraconfigfile = m_arg_after('-extraconfig')
    call read_file(configfile)
    if (allocated(extraconfigfile)) call read_file(extraconfigfile)
  end procedure g_load_settings

  module procedure g_save_settings
    integer :: u, ios, i, k
    integer(int32) :: v
    character(len=:), allocatable :: sv
    logical :: str
    if (.not. allocated(configfile)) return
    k = index(configfile, '/', back=.true.)
    if (k > 1) call execute_command_line('mkdir -p "' // configfile(1:k-1) // '"', exitstat=ios)
    open (newunit=u, file=configfile, status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    do i = 1, NSET
      if (i == FIRST_EXTRA .and. allocated(extraconfigfile)) then
        close (u)
        open (newunit=u, file=extraconfigfile, status='replace', action='write', iostat=ios)
        if (ios /= 0) return
      end if
      call setting_get(i, v, sv, str)
      if (str) then
        write (u, '(a)') pad30(trim(setnames(i))) // '"' // sv // '"'
      else
        write (u, '(a)') pad30(trim(setnames(i))) // itoa(v)
      end if
    end do
    close (u)
  end procedure g_save_settings

  function pad30(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    r = s // repeat(' ', max(1, 30 - len(s)))
  end function pad30

  logical function mb(b)
    integer(int32), intent(in) :: b
    mb = .false.
    if (b >= 0 .and. b <= 7) mb = mousebuttons(b)
  end function mb

  logical function jb(b)
    integer(int32), intent(in) :: b
    jb = .false.
    if (b >= 0 .and. b <= 7) jb = joybuttons(b)
  end function jb

  logical function kd(k)
    integer(int32), intent(in) :: k
    kd = .false.
    if (k > 0 .and. k <= 255) kd = gamekeydown(k)
  end function kd

  module procedure g_clearinput
    gamekeydown = .false.
    mousebuttons = .false.; joybuttons = .false.
    mousex = 0; mousey = 0; joyxmove = 0; joyymove = 0
    sendpause = .false.; sendsave = .false.
  end procedure g_clearinput

  !> 01 sec. 2.2 steps 2-6 (the menu had the report first)
  module procedure g_responder
    integer(int32) :: i, sens
    logical :: was
    eaten = .false.
    ! screen shot (01 sec. 3.2): Print Screen, or F12 when there is no other player to look at
    if (ev%type == EV_KEYDOWN .and. (ev%data1 == 217 .or. (ev%data1 == key_spy .and. &
        count(playeringame) <= 1 .and. .not. demoplayback))) then
      gameaction = GA_SCREENSHOT
      eaten = .true.
      return
    end if
    if (gamestate == GS_LEVEL .and. ev%type == EV_KEYDOWN .and. ev%data1 == key_spy .and. &
        (singledemo .or. deathmatch == 0)) then
      do
        displayplayer = mod(displayplayer + 1, MAXPLAYERS)
        if (playeringame(displayplayer) .or. displayplayer == consoleplayer) exit
      end do
      eaten = .true.
      return
    end if
    if (gameaction == GA_NOTHING .and. .not. singledemo .and. (demoplayback .or. gamestate == GS_DEMOSCREEN)) then
      if (ev%type == EV_KEYDOWN .or. ((ev%type == EV_MOUSE .or. ev%type == EV_JOYSTICK) .and. ev%data1 /= 0)) then
        call m_startcontrolpanel()
        eaten = .true.
      end if
      return
    end if
    if (gamestate == GS_LEVEL) then
      if (hu_responder(ev)) then
        eaten = .true.; return
      end if
      if (st_responder(ev)) then
        eaten = .true.; return
      end if
      if (am_responder(ev)) then
        eaten = .true.; return
      end if
    end if
    if (gamestate == GS_FINALE) then
      if (f_responder(ev)) then
        eaten = .true.; return
      end if
    end if
    select case (ev%type)
    case (EV_KEYDOWN)
      if (ev%data1 == key_pausek) then
        sendpause = .true.
        eaten = .true.
        return
      end if
      if (key_prevweapon > 0 .and. ev%data1 == key_prevweapon) next_weapon_req = -1
      if (key_nextweapon > 0 .and. ev%data1 == key_nextweapon) next_weapon_req = 1
      if (ev%data1 >= 0 .and. ev%data1 <= 255) gamekeydown(ev%data1) = .true.
      eaten = .true.
    case (EV_KEYUP)
      if (ev%data1 >= 0 .and. ev%data1 <= 255) gamekeydown(ev%data1) = .false.
    case (EV_MOUSE)
      if (use_mouse == 0) return
      do i = 0, 7
        was = mousebuttons(i)
        mousebuttons(i) = btest(ev%data1, i)
        if (mousebuttons(i) .and. .not. was) then
          if (i == mouseb_prevweapon) next_weapon_req = -1
          if (i == mouseb_nextweapon) next_weapon_req = 1
        end if
      end do
      sens = mouse_sensitivity + 5
      mousex = ev%data2 * sens / 10
      mousey = ev%data3 * sens / 10
      eaten = .true.
    case (EV_JOYSTICK)
      if (use_joystick == 0) return
      do i = 0, 7
        was = joybuttons(i)
        joybuttons(i) = btest(ev%data1, i)
        if (joybuttons(i) .and. .not. was) then
          if (i == joyb_prevweapon) next_weapon_req = -1
          if (i == joyb_nextweapon) next_weapon_req = 1
        end if
      end do
      joyxmove = ev%data2
      joyymove = ev%data3
      eaten = .true.
    end select
  end procedure g_responder

  !> 01 sec. 2.6: weapon number for next (dir 1) / previous (dir -1)
  integer(int32) function next_weapon_num(dir) result(num)
    integer(int32), intent(in) :: dir
    integer(int32), parameter :: order(0:8) = [0, 7, 1, 2, 8, 3, 4, 5, 6]
    integer(int32), parameter :: slot(0:8) = [0, 0, 1, 2, 2, 3, 4, 5, 6]
    integer(int32) :: cur, start, i, w
    associate (p => players(consoleplayer))
      cur = p%readyweapon
      if (p%pendingweapon /= WP_NOCHANGE .and. p%pendingweapon >= 0 .and. p%pendingweapon <= 8) cur = p%pendingweapon
      start = 0
      do i = 0, 8
        if (order(i) == cur) start = i
      end do
      i = start
      do
        i = modulo(i + dir, 9)
        if (i == start) exit
        w = order(i)
        if (.not. p%weaponowned(w)) cycle
        if (w == WP_SUPER_SHOTGUN .and. gamemode /= GM_COMMERCIAL) cycle
        if ((w == WP_PLASMA_RIFLE .or. w == WP_BFG) .and. gamemode == GM_SHAREWARE) cycle
        if (w == WP_FIST .and. p%weaponowned(WP_CHAINSAW) .and. p%powers(PW_STRENGTH) == 0) cycle
        exit
      end do
      num = slot(i)
    end associate
  end function next_weapon_num

  !> 01 sec. 2.5
  module procedure g_buildticcmd
    logical :: strafe, bstrafe
    integer(int32) :: speed, tspeed, forward, side, i, maxmove, desired, actual
    cmd = ticcmd_t()
    cmd%consistancy = consistancy(consoleplayer, mod(maketic, 128))
    strafe = kd(key_strafe) .or. mb(mouseb_strafe) .or. jb(joyb_strafe)
    speed = 0
    if (kd(key_speed) .or. jb(joyb_speed) .or. mb(mouseb_speed) .or. joyb_speed >= 20) speed = 1
    forward = 0; side = 0
    ! 2. how long a turn is held
    if (joyxmove /= 0 .or. kd(key_right) .or. kd(key_left) .or. mb(mouseb_turnleft) .or. mb(mouseb_turnright)) then
      turnheld = turnheld + ticdup
    else
      turnheld = 0
    end if
    if (turnheld < 6) then
      tspeed = 2
    else
      tspeed = speed
    end if
    ! 3. right and left
    if (strafe) then
      if (kd(key_right) .or. mb(mouseb_turnright)) side = side + sidemove(speed)
      if (kd(key_left) .or. mb(mouseb_turnleft)) side = side - sidemove(speed)
      if (joyxmove > 0) side = side + sidemove(speed)
      if (joyxmove < 0) side = side - sidemove(speed)
    else
      if (kd(key_right) .or. mb(mouseb_turnright)) cmd%angleturn = cmd%angleturn - angleturn_t(tspeed)
      if (kd(key_left) .or. mb(mouseb_turnleft)) cmd%angleturn = cmd%angleturn + angleturn_t(tspeed)
      if (joyxmove > 0) cmd%angleturn = cmd%angleturn - angleturn_t(tspeed)
      if (joyxmove < 0) cmd%angleturn = cmd%angleturn + angleturn_t(tspeed)
    end if
    ! 4. forward and backward
    if (kd(key_up)) forward = forward + forwardmove(speed)
    if (kd(key_down)) forward = forward - forwardmove(speed)
    if (joyymove < 0) forward = forward + forwardmove(speed)
    if (joyymove > 0) forward = forward - forwardmove(speed)
    if (mb(mouseb_backward)) forward = forward - forwardmove(speed)
    ! 5. strafe keys
    if (kd(key_straferight) .or. mb(mouseb_straferight) .or. jb(joyb_straferight)) side = side + sidemove(speed)
    if (kd(key_strafeleft) .or. mb(mouseb_strafeleft) .or. jb(joyb_strafeleft)) side = side - sidemove(speed)
    ! 6. chat
    cmd%chatchar = hu_nextchatchar()
    ! 7. fire, use, and the variant's wait button
    if (kd(key_fire) .or. mb(mouseb_fire) .or. jb(joyb_fire)) cmd%buttons = ior(cmd%buttons, BT_ATTACK)
    if (kd(key_use) .or. jb(joyb_use) .or. mb(mouseb_use)) then
      cmd%buttons = ior(cmd%buttons, BT_USE)
      dclicks = 0
    end if
    if (kd(key_wait)) cmd%buttons = ior(cmd%buttons, BT_WAIT)
    ! 8. weapon
    if (next_weapon_req /= 0 .and. gamestate == GS_LEVEL) then
      cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, ishft(next_weapon_num(next_weapon_req), BT_WEAPONSHIFT)))
    else
      do i = 1, 8
        if (kd(key_weapon(i))) then
          cmd%buttons = ior(cmd%buttons, ior(BT_CHANGE, ishft(i - 1, BT_WEAPONSHIFT)))
          exit
        end if
      end do
    end if
    next_weapon_req = 0
    ! 9. mouse forward button
    if (mb(mouseb_forward)) forward = forward + forwardmove(speed)
    ! 10. double clicks
    if (dclick_use /= 0) then
      if ((merge(1, 0, mb(mouseb_forward)) /= dclickstate) .and. dclicktime > 1) then
        dclickstate = merge(1, 0, mb(mouseb_forward))
        if (dclickstate /= 0) dclicks = dclicks + 1
        if (dclicks == 2) then
          cmd%buttons = ior(cmd%buttons, BT_USE); dclicks = 0
        else
          dclicktime = 0
        end if
      else
        dclicktime = dclicktime + ticdup
        if (dclicktime > 20) then
          dclicks = 0; dclickstate = 0
        end if
      end if
      bstrafe = mb(mouseb_strafe) .or. jb(joyb_strafe)
      if ((merge(1, 0, bstrafe) /= dclickstate2) .and. dclicktime2 > 1) then
        dclickstate2 = merge(1, 0, bstrafe)
        if (dclickstate2 /= 0) dclicks2 = dclicks2 + 1
        if (dclicks2 == 2) then
          cmd%buttons = ior(cmd%buttons, BT_USE); dclicks2 = 0
        else
          dclicktime2 = 0
        end if
      else
        dclicktime2 = dclicktime2 + ticdup
        if (dclicktime2 > 20) then
          dclicks2 = 0; dclickstate2 = 0
        end if
      end if
    end if
    ! 11. mouse movement
    forward = forward + mousey
    if (strafe) then
      side = side + mousex * 2
    else
      cmd%angleturn = cmd%angleturn - mousex * 8
    end if
    mousex = 0; mousey = 0
    ! 12. limits
    maxmove = forwardmove(1)
    forward = max(-maxmove, min(maxmove, forward))
    side = max(-maxmove, min(maxmove, side))
    cmd%forwardmove = s8(forward)
    cmd%sidemove = s8(side)
    ! 13. pause and save
    if (sendpause) then
      sendpause = .false.
      cmd%buttons = ior(BT_SPECIAL, BTS_PAUSE)
    end if
    if (sendsave) then
      sendsave = .false.
      cmd%buttons = ior(ior(BT_SPECIAL, BTS_SAVEGAME), ishft(savegameslot, BTS_SAVESHIFT))
    end if
    cmd%buttons = iand(cmd%buttons, 255)
    ! 14. coarse turning
    cmd%angleturn = s16(cmd%angleturn)
    if (demorecording .or. shorttics) then
      desired = s16(cmd%angleturn + lowres_carry)
      actual = s16(iand(desired + 128, 65280))
      lowres_carry = s16(desired - actual)
      cmd%angleturn = actual
    end if
  end procedure g_buildticcmd

end submodule g_input
