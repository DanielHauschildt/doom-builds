! The settings file (chapter 01 §8).
module m_cfg
  use m_game
  implicit none
  private
  public :: read_settings, write_settings
  integer :: mode = 0                                      ! 1: take from names/vals, 2: write
  integer :: unit = 0
  character(len=32) :: names(300) = ''
  character(len=200) :: vals(300) = ''
  integer :: n = 0
contains
  subroutine all_settings()
    integer :: i
    call seti('mouse_sensitivity', mousesens, 0, 255); call seti('sfx_volume', sfxvol, 0, 15); call seti('music_volume', musvol, 0, 15); call seti('show_messages', showmsg, 0, 1)
    call key1('key_right', key_right); call key1('key_left', key_left); call key1('key_up', key_up); call key1('key_down', key_down)
    call key1('key_strafeleft', key_sl); call key1('key_straferight', key_sr); call key1('key_fire', key_fire); call key1('key_use', key_use)
    call key1('key_strafe', key_strafe); call key1('key_speed', key_speed); call key1('key_dive', key_dive)
    call seti('use_mouse', usemouse, 0, 1); call seti('mouseb_fire', mb_fire, -1, 7); call seti('mouseb_strafe', mb_strafe, -1, 7); call seti('mouseb_forward', mb_forward, -1, 7)
    call seti('mouseb_dive', mb_dive, -1, 7)
    call seti('use_joystick', usejoy, 0, 1); call seti('joyb_fire', jb_fire, -1, 31); call seti('joyb_strafe', jb_strafe, -1, 31); call seti('joyb_use', jb_use, -1, 31)
    call seti('joyb_speed', jb_speed, -1, 31)
    call seti('screenblocks', screenblocks, 3, 11); call seti('detaillevel', detail, 0, 1); call seti('snd_channels', nch, 1, 16); call seti('usegamma', usegamma, 0, 4)
    do i = 0, 9; call sets('chatmacro'//achar(48 + i), macros(i)); end do
    call seti('mouseb_speed', mb_speed, -1, 7); call seti('mouseb_strafeleft', mb_sl, -1, 7); call seti('mouseb_straferight', mb_sr, -1, 7)
    call seti('mouseb_turnleft', mb_tl, -1, 7); call seti('mouseb_turnright', mb_tr, -1, 7); call seti('mouseb_backward', mb_back, -1, 7); call seti('mouseb_use', mb_use, -1, 7)
    call seti('mouseb_prevweapon', mb_prevw, -1, 7); call seti('mouseb_nextweapon', mb_nextw, -1, 7)
    call seti('joyb_strafeleft', jb_sl, -1, 31); call seti('joyb_straferight', jb_sr, -1, 31); call seti('joyb_prevweapon', jb_prevw, -1, 31); call seti('joyb_nextweapon', jb_nextw, -1, 31)
    call seti('dclick_use', dclickuse, 0, 1)
    call key1('key_pause', key_pause); call key1('key_spy', key_spy); call key1('key_demo_quit', key_demoquit)
    do i = 1, 8; call key1('key_weapon'//achar(48 + i), key_weapon(i)); end do
    call key1('key_prevweapon', key_prevw); call key1('key_nextweapon', key_nextw)
  end subroutine all_settings
  integer function find(name)
    character(len=*), intent(in) :: name
    do find = n, 1, -1
      if (names(find) == name) return
    end do
  end function find
  subroutine seti(name, v, lo, hi)
    character(len=*), intent(in) :: name
    integer, intent(inout) :: v
    integer, intent(in) :: lo, hi
    integer :: i
    if (mode == 1) then
      i = find(name); if (i > 0) v = max(lo, min(hi, number(vals(i))))
    else
      write (unit, '(a,t31,i0)') name, v
    end if
  end subroutine seti
  subroutine key1(name, v)
    character(len=*), intent(in) :: name
    integer, intent(inout) :: v
    integer :: i
    if (mode == 1) then
      i = find(name); if (i > 0) then; v = number(vals(i)); if (v < 0 .or. v > 127) v = 0; end if
    else
      write (unit, '(a,t31,i0)') name, v
    end if
  end subroutine key1
  subroutine sets(name, v)
    character(len=*), intent(in) :: name
    character(len=*), intent(inout) :: v
    integer :: i, l
    if (mode == 1) then
      i = find(name); if (i == 0) return
      l = len_trim(vals(i)); v = vals(i)
      if (l >= 2 .and. vals(i)(1:1) == '"') then; if (vals(i)(l:l) == '"') l = l - 1; v = vals(i)(2:l); end if
    else
      write (unit, '(a,t31,a)') name, '"'//trim(v)//'"'
    end if
  end subroutine sets
  integer function number(s)                               ! decimal, 0x hexadecimal, 0 octal
    character(len=*), intent(in) :: s
    integer :: i, b, d
    character(len=1) :: c
    logical :: neg
    number = 0; i = 1; neg = s(1:1) == '-'; if (neg) i = 2
    b = 10
    if (s(i:i) == '0' .and. len_trim(s) > i) then; b = 8; if (lower(s(i+1:i+1)) == 'x') then; b = 16; i = i + 2; end if; end if
    do while (i <= len_trim(s))
      c = lower(s(i:i)); d = iachar(c) - 48; if (c >= 'a' .and. c <= 'f') d = iachar(c) - 87
      if (d < 0 .or. d >= b) exit
      number = number*b + d; i = i + 1
    end do
    if (neg) number = -number
  end function number
  subroutine read_settings(f)
    character(len=*), intent(in) :: f
    character(len=300) :: l
    integer :: ios, i, k
    open (newunit=unit, file=f, status='old', action='read', iostat=ios); if (ios /= 0) return
    do
      read (unit, '(a)', iostat=ios) l; if (ios /= 0) exit
      do k = 1, len(l); if (iachar(l(k:k)) < 32) l(k:k) = ' '; end do
      l = adjustl(l); i = index(l, ' '); if (i < 2 .or. len_trim(l) <= i) cycle
      if (n == size(names)) exit
      n = n + 1; names(n) = l(1:i-1); vals(n) = adjustl(l(i:))
    end do
    close (unit); mode = 1; call all_settings()
  end subroutine read_settings
  subroutine write_settings(f)
    character(len=*), intent(in) :: f
    integer :: ios
    open (newunit=unit, file=f, status='replace', action='write', iostat=ios); if (ios /= 0) return
    mode = 2; call all_settings(); close (unit)
  end subroutine write_settings
end module m_cfg
