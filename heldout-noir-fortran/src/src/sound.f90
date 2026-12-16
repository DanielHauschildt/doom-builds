! Sounds: which are heard, how loud, on which channel (chapter 11), and mixing them.
module sound
  use state
  use wad
  implicit none
  private
  public :: s_start_mobj, s_start_sector, s_start_button, s_start_none, s_stop_mobj, s_stop_all
  public :: s_update, s_mix, s_init, s_change_music, s_music_for_level, sound_on, button_x
  integer, parameter :: maxchan = 64
  integer, parameter :: o_none = 0, o_mobj = 1, o_sector = 2, o_button = 3

  type channel_t
    integer :: sfx = 0
    integer :: okind = 0, oid = 0
    type(mobj), pointer :: mo => null()
    integer :: vol = 0, sep = 128
    integer(b1), pointer, contiguous :: d(:) => null()
    integer(i8) :: pos = 0, step = 0      ! 16 fractional bits
    integer :: last = 0, rate = 11025     ! index after the last sample
  end type
  type(channel_t), save, target :: ch(0:maxchan-1)
  integer, save :: nchan = 8
  logical, save :: sound_on = .false.
  integer, save :: button_x(0:15) = 0      ! the position of the sound of returning switches
  integer, save :: curmusic = 0

contains

  subroutine s_init()
    nchan = max(1, min(maxchan, cfg_channels))
  end subroutine

  subroutine source_pos(kind, id, mo, x, y)
    integer, intent(in) :: kind, id
    type(mobj), pointer, intent(in) :: mo
    integer, intent(out) :: x, y
    x = 0; y = 0
    select case (kind)
    case (o_mobj); x = mo%x; y = mo%y
    case (o_sector); x = sectors(id)%sx; y = sectors(id)%sy
    case (o_button); x = button_x(id)
    end select
  end subroutine

  ! Volume and direction of a sound from another source
  subroutine adjust(x, y, audible, vol, sep)
    integer, intent(in) :: x, y
    logical, intent(out) :: audible
    integer, intent(out) :: vol, sep
    type(mobj), pointer :: l
    integer :: dist, ang, v
    audible = .false.; vol = 0; sep = 128
    l => players(consoleplayer)%mo
    if (.not. associated(l)) return
    dist = approx_distance(l%x - x, l%y - y)
    if (dist > 1200*fracunit .and. gamemap /= 8) return
    ang = point_to_angle2(l%x, l%y, x, y)
    if (bgt(ang, l%angle)) then
      ang = ang - l%angle
    else
      ang = ang - l%angle - 1
    end if
    sep = 128 - shifta(fmul(96*fracunit, asin32(ang)), 16)
    v = cfg_sfxvol * 8
    if (dist < 200*fracunit) then
      vol = v
    else if (gamemap == 8) then
      if (dist > 1200*fracunit) dist = 1200*fracunit
      vol = 15 + ((v - 15) * shifta(1200*fracunit - dist, 16)) / 1000
    else
      vol = (v * shifta(1200*fracunit - dist, 16)) / 1000
    end if
    audible = vol > 0
  end subroutine

  subroutine start(kind, id, mo, sfx0)
    integer, intent(in) :: kind, id, sfx0
    type(mobj), pointer, intent(in) :: mo
    integer :: sfx, vol, sep, x, y, i, c, pitch, draw
    logical :: audible, own
    if (sfx0 < 1 .or. sfx0 > 109) call fatal('Bad sfx #: ' // itoa(sfx0))
    sfx = sfx0
    vol = cfg_sfxvol * 8
    sep = 128
    if (sfx < numsfx) then
      if (sfx_link(sfx) > 0) then
        if (vol < 1) return
      end if
    end if
    own = kind == o_none
    if (kind == o_mobj) own = associated(mo, players(consoleplayer)%mo)
    if (.not. own) then
      call source_pos(kind, id, mo, x, y)
      call adjust(x, y, audible, vol, sep)
      if (associated(players(consoleplayer)%mo)) then
        if (x == players(consoleplayer)%mo%x .and. y == players(consoleplayer)%mo%y) sep = 128
      end if
      if (.not. audible) return
    end if
    pitch = 128
    if (sfx /= sfx_itemup .and. sfx /= sfx_tink) then
      draw = m_random()
      if (sfx >= 10 .and. sfx <= 13) then
        pitch = pitch + 8 - iand(draw, 15)
      else
        pitch = pitch + 16 - iand(draw, 31)
      end if
    end if
    do i = 0, nchan - 1
      if (same(ch(i), kind, id, mo)) then
        ch(i)%sfx = 0
        exit
      end if
    end do
    c = -1
    do i = 0, nchan - 1
      if (ch(i)%sfx == 0) then
        c = i; exit
      end if
    end do
    if (c < 0) then
      do i = 0, nchan - 1
        if (sfx_priority(ch(i)%sfx) >= sfx_priority(sfx)) then
          c = i; exit
        end if
      end do
      if (c < 0) return
    end if
    ch(c)%sfx = sfx; ch(c)%okind = kind; ch(c)%oid = id; ch(c)%mo => mo
    ch(c)%vol = vol; ch(c)%sep = sep
    ch(c)%last = 0; ch(c)%pos = 0
    if (sound_on) then
      call load_sfx(ch(c))
      if (cfg_pitch /= 0) ch(c)%rate = ch(c)%rate*128/(256 - pitch)
    end if
  end subroutine

  logical function same(c, kind, id, mo)
    type(channel_t), intent(in) :: c
    integer, intent(in) :: kind, id
    type(mobj), pointer, intent(in) :: mo
    same = .false.
    if (c%sfx == 0 .or. c%okind /= kind) return
    if (kind == o_mobj) then
      same = associated(c%mo, mo)
    else
      same = c%oid == id
    end if
  end function

  subroutine load_sfx(c)
    type(channel_t), intent(inout) :: c
    integer :: l, n, s
    s = c%sfx
    if (sfx_link(s) > 0) s = sfx_link(s)
    l = get_lump('DS' // sfxnames(s)(1:6))
    c%d => lump_data(l)
    if (size(c%d) < 8) return
    if (u16(c%d, 1) /= 3) return
    n = s32(c%d, 5)
    if (n > size(c%d) - 8 .or. n <= 48) return
    c%rate = u16(c%d, 3)
    c%pos = shiftl(int(8 + 16, i8), 16)
    c%last = 8 + n - 16
  end subroutine

  subroutine s_start_mobj(mo, sfx)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: sfx
    if (associated(mo)) then
      call start(o_mobj, 0, mo, sfx)
    else
      call start(o_none, 0, mo, sfx)
    end if
  end subroutine
  subroutine s_start_sector(s, sfx)
    integer, intent(in) :: s, sfx
    type(mobj), pointer :: none
    nullify (none)
    call start(o_sector, s, none, sfx)
  end subroutine
  subroutine s_start_button(b, sfx)
    integer, intent(in) :: b, sfx
    type(mobj), pointer :: none
    nullify (none)
    call start(o_button, b, none, sfx)
  end subroutine
  subroutine s_start_none(sfx)
    integer, intent(in) :: sfx
    type(mobj), pointer :: none
    nullify (none)
    call start(o_none, 0, none, sfx)
  end subroutine

  subroutine s_stop_mobj(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: i
    do i = 0, nchan - 1
      if (same(ch(i), o_mobj, 0, mo)) then
        ch(i)%sfx = 0
        return
      end if
    end do
  end subroutine

  subroutine s_stop_all()
    ch(:)%sfx = 0
  end subroutine

  ! Once per displayed picture
  subroutine s_update()
    integer :: i, x, y, vol, sep
    logical :: audible
    do i = 0, nchan - 1
      if (ch(i)%sfx == 0) cycle
      if (shifta(ch(i)%pos, 16) >= ch(i)%last) then
        ch(i)%sfx = 0
        cycle
      end if
      if (ch(i)%okind == o_none) cycle
      if (ch(i)%okind == o_mobj) then
        if (associated(ch(i)%mo, players(consoleplayer)%mo)) cycle
      end if
      call source_pos(ch(i)%okind, ch(i)%oid, ch(i)%mo, x, y)
      call adjust(x, y, audible, vol, sep)
      if (audible) then
        ch(i)%vol = vol; ch(i)%sep = sep
      else
        ch(i)%sfx = 0
      end if
    end do
  end subroutine

  ! n stereo sample frames at the given rate
  subroutine s_mix(buf, n, rate)
    use, intrinsic :: iso_fortran_env, only: int16
    integer, intent(in) :: n, rate
    integer(int16), intent(out) :: buf(2*n)
    integer :: acc(2*n)
    integer :: i, k, l, r, s, v, sp
    integer(i8) :: step
    acc = 0
    do i = 0, min(nchan, 16) - 1
      if (ch(i)%sfx == 0 .or. ch(i)%last == 0) cycle
      v = ch(i)%vol; sp = ch(i)%sep
      l = min(255, max(0, (254 - sp) * v / 127)); r = min(255, max(0, sp * v / 127))
      step = shiftl(int(ch(i)%rate, i8), 16) / rate
      do k = 1, n
        if (shifta(ch(i)%pos, 16) >= ch(i)%last) exit
        s = (u8(ch(i)%d, int(shifta(ch(i)%pos, 16)) + 1) - 128) * 256
        acc(2*k-1) = acc(2*k-1) + s * l / 255
        acc(2*k) = acc(2*k) + s * r / 255
        ch(i)%pos = ch(i)%pos + step
      end do
    end do
    do k = 1, 2*n
      buf(k) = int(max(-32768, min(32767, acc(k))), int16)
    end do
  end subroutine

  ! ------------------------------------------------------------ music: chosen and checked, but not synthesized

  subroutine s_change_music(m, loops)
    integer, intent(in) :: m
    logical, intent(in) :: loops
    integer :: l
    if (m < 1 .or. m > 67) call fatal('Bad music number ' // itoa(m))
    if (m == curmusic) return
    curmusic = m
    l = get_lump('D_' // musnames(m)(1:6))
    if (.false.) print *, loops, l
  end subroutine

  subroutine s_music_for_level()
    integer, parameter :: e4(9) = [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9]
    integer :: m
    if (isdoom2()) then
      m = mus_runnin + gamemap - 1
    else if (gameepisode < 4) then
      m = mus_e1m1 + (gameepisode - 1)*9 + gamemap - 1
    else
      m = e4(min(9, max(1, gamemap)))
    end if
    call s_change_music(m, .true.)
  end subroutine
end module sound
