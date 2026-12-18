! The settings file (chapter 01 section 8).
module m_config
  use m_defs
  use m_sound
  use g_game
  use r_render
  use ui
  use m_menu
  implicit none
  character(len=:), allocatable :: config_file
  logical :: config_loaded = .false.
  character(len=40) :: chatmacro(0:9) = [character(len=40) :: 'No', "I'm ready to kick butt!", "I'm OK.", &
       "I'm not looking too good!", 'Help!', 'You suck!', 'Next time, scumbag...', 'Come here!', &
       "I'll take care of it.", 'Yes']
  integer :: use_mouse = 1, use_joystick = 0
  integer :: mouseb_fire = 0, mouseb_strafe = 1, mouseb_forward = 2
  integer :: joyb_fire = 0, joyb_strafe = 1, joyb_use = 3, joyb_speed_c = 2
contains

  ! scan code to key number of the game; 0 = no key
  integer function scan_to_key(sc) result(k)
    integer, intent(in) :: sc
    character(len=*), parameter :: ROW1 = 'qwertyuiop[]', ROW2 = "asdfghjkl;'`", ROW3 = 'zxcvbnm,./'
    k = 0
    select case (sc)
    case (1); k = 27
    case (2:10); k = 48 + sc - 1
    case (11); k = 48
    case (12); k = 45
    case (13); k = 61
    case (14); k = 127
    case (15); k = 9
    case (16:27); k = iachar(ROW1(sc - 15:sc - 15))
    case (28); k = 13
    case (29); k = 157
    case (30:41); k = iachar(ROW2(sc - 29:sc - 29))
    case (42, 54); k = 182
    case (43); k = 92
    case (44:53); k = iachar(ROW3(sc - 43:sc - 43))
    case (55); k = 42
    case (56); k = 184
    case (57); k = 32
    case (59:68); k = 187 + sc - 59
    case (69); k = 255
    case (71); k = 199
    case (72); k = 173
    case (73); k = 201
    case (74); k = 45
    case (75); k = 172
    case (77); k = 174
    case (78); k = 43
    case (79); k = 207
    case (80); k = 175
    case (81); k = 209
    case (82); k = 210
    case (83); k = 211
    case (87); k = 215
    case (88); k = 216
    end select
  end function

  integer function key_to_scan(k) result(sc)
    integer, intent(in) :: k
    integer :: i
    sc = 0
    if (k == 182) then
      sc = 54
      return
    end if
    do i = 1, 127
      if (scan_to_key(i) == k .and. k /= 0) then
        sc = i
        return
      end if
    end do
  end function

  integer function parse_num(s, ok) result(v)
    character(len=*), intent(in) :: s
    logical, intent(out) :: ok
    integer :: ios
    character(len=:), allocatable :: t
    ok = .true.
    t = s // '   '
    if (len(s) > 2 .and. (t(1:2) == '0x' .or. t(1:2) == '0X')) then
      read(s(3:), '(z16)', iostat=ios) v
    else if (len(s) > 1 .and. t(1:1) == '0') then
      read(s(2:), '(o16)', iostat=ios) v
    else
      read(s, *, iostat=ios) v
    end if
    if (ios /= 0) ok = .false.
  end function

  subroutine config_load()
    integer :: u, ios, i, n, v
    character(len=512) :: line
    character(len=:), allocatable :: nm, val
    logical :: ok
    if (.not. allocated(config_file)) config_file = 'default.cfg'
    open(newunit=u, file=config_file, status='old', action='read', iostat=ios)
    if (ios /= 0) return
    config_loaded = .true.
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      n = len_trim(line)
      do while (n > 0)
        if (iachar(line(n:n)) >= 32 .and. iachar(line(n:n)) < 127) exit
        n = n - 1
      end do
      if (n == 0) cycle
      i = scan(line(1:n), ' ' // achar(9))
      if (i == 0) cycle
      nm = line(1:i - 1)
      val = adjustl(line(i:n))
      val = trim(val)
      if (len(val) == 0) cycle
      if (val(1:1) == '"') then
        val = val(2:)
        if (len(val) > 0) then
          if (val(len(val):len(val)) == '"') val = val(1:len(val) - 1)
        end if
        if (nm(1:min(9, len(nm))) == 'chatmacro' .and. len(nm) == 10) then
          read(nm(10:10), *, iostat=ios) i
          if (ios == 0) chatmacro(i) = val
        end if
        cycle
      end if
      v = parse_num(val, ok)
      if (.not. ok) cycle
      select case (nm)
      case ('mouse_sensitivity'); mouse_sens = v
      case ('sfx_volume'); snd_sfxvolume = v
      case ('music_volume'); snd_musicvolume = v
      case ('show_messages'); show_messages = v /= 0
      case ('key_right'); kb_right = scan_to_key(v)
      case ('key_left'); kb_left = scan_to_key(v)
      case ('key_up'); kb_up = scan_to_key(v)
      case ('key_down'); kb_down = scan_to_key(v)
      case ('key_strafeleft'); kb_strafeleft = scan_to_key(v)
      case ('key_straferight'); kb_straferight = scan_to_key(v)
      case ('key_fire'); kb_fire = scan_to_key(v)
      case ('key_use'); kb_use = scan_to_key(v)
      case ('key_strafe'); kb_strafe = scan_to_key(v)
      case ('key_speed'); kb_speed = scan_to_key(v)
      case ('use_mouse'); use_mouse = v
      case ('mouseb_fire'); mouseb_fire = v
      case ('mouseb_strafe'); mouseb_strafe = v
      case ('mouseb_forward'); mouseb_forward = v
      case ('use_joystick'); use_joystick = v
      case ('joyb_fire'); joyb_fire = v
      case ('joyb_strafe'); joyb_strafe = v
      case ('joyb_use'); joyb_use = v
      case ('joyb_speed'); joyb_speed = v
      case ('screenblocks'); setblocks = max(3, min(11, v)); screensize = setblocks - 3
      case ('detaillevel'); setdetail = max(0, min(1, v))
      case ('snd_channels'); numchannels = max(1, v)
      case ('usegamma'); usegamma = max(0, min(4, v))
      end select
    end do
    close(u)
  end subroutine

  subroutine config_save()
    integer :: u, ios, i
    if (.not. allocated(config_file)) config_file = 'default.cfg'
    open(newunit=u, file=config_file, status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    call wi('mouse_sensitivity', mouse_sens)
    call wi('sfx_volume', snd_sfxvolume)
    call wi('music_volume', snd_musicvolume)
    call wi('show_messages', merge(1, 0, show_messages))
    call wi('key_right', key_to_scan(kb_right))
    call wi('key_left', key_to_scan(kb_left))
    call wi('key_up', key_to_scan(kb_up))
    call wi('key_down', key_to_scan(kb_down))
    call wi('key_strafeleft', key_to_scan(kb_strafeleft))
    call wi('key_straferight', key_to_scan(kb_straferight))
    call wi('key_fire', key_to_scan(kb_fire))
    call wi('key_use', key_to_scan(kb_use))
    call wi('key_strafe', key_to_scan(kb_strafe))
    call wi('key_speed', key_to_scan(kb_speed))
    call wi('use_mouse', use_mouse)
    call wi('mouseb_fire', mouseb_fire)
    call wi('mouseb_strafe', mouseb_strafe)
    call wi('mouseb_forward', mouseb_forward)
    call wi('use_joystick', use_joystick)
    call wi('joyb_fire', joyb_fire)
    call wi('joyb_strafe', joyb_strafe)
    call wi('joyb_use', joyb_use)
    call wi('joyb_speed', joyb_speed)
    call wi('screenblocks', setblocks)
    call wi('detaillevel', setdetail)
    call wi('snd_channels', numchannels)
    call wi('usegamma', usegamma)
    do i = 0, 9
      write(u, '(a,i1,a,a,a,a)') 'chatmacro', i, repeat(' ', 20), '"', trim(chatmacro(i)), '"'
    end do
    close(u)
  contains
    subroutine wi(name, v)
      character(len=*), intent(in) :: name
      integer, intent(in) :: v
      character(len=30) :: col
      col = name
      if (len(name) >= 30) then
        write(u, '(a,1x,i0)') name, v
      else
        write(u, '(a,i0)') col, v
      end if
    end subroutine
  end subroutine
end module m_config

subroutine config_startup()
  use m_config
  use d_args
  if (has_value('-config')) config_file = parm_value('-config')
  call config_load()
end subroutine

subroutine config_shutdown()
  use m_config
  call config_save()
end subroutine
