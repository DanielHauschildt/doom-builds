! Sound effect logic (chapter 11 sections 1-4). Mixing is done by the platform layer.
module m_sound
  use iso_fortran_env, only: int8, int16, int32
  use m_fixed
  use m_defs
  use m_wad
  implicit none
  integer, parameter :: MAXCHANNELS = 16
  integer :: snd_sfxvolume = 8, snd_musicvolume = 8   ! settings 0..15
  integer :: numchannels = 8
  logical :: sound_on = .true.
  type :: channel_t
    integer :: sfx = 0          ! 0 = free
    integer :: origin = 0
    integer :: vol = 0, sep = 128
    integer :: pos = 0          ! sample position (after the first 16)
    integer :: frac = 0         ! fraction of a sample, 16 bits, used by the mixer
    integer :: lump = -1
  end type
  type(channel_t) :: channels(0:MAXCHANNELS-1)
  integer, parameter :: S_CLIPPING_DIST = 1200*65536, S_CLOSE_DIST = 200*65536
  ! sound lump cache
  type :: sfxdata_t
    logical :: loaded = .false., valid = .false.
    integer :: rate = 11025
    integer(int8), allocatable :: samples(:)
  end type
  type(sfxdata_t) :: sfxcache(0:NUMSFX-1)
  integer :: mus_playing = 0
  logical :: mus_looping = .false., mus_paused = .false., mus_changed = .false.
contains
  subroutine origin_pos(origin, x, y, ok)
    integer, intent(in) :: origin
    integer(int32), intent(out) :: x, y
    logical, intent(out) :: ok
    integer :: k
    ok = .true.
    x = 0; y = 0
    if (origin > 0) then
      x = mo(origin)%x; y = mo(origin)%y
    else if (origin <= SO_SWITCHBASE) then
      k = SO_SWITCHBASE - origin       ! 0-based place
      if (k < MAXBUTTONS - 1) then
        x = btn_timer(k + 2)
      else
        x = 0
      end if
      y = 0
    else if (origin < 0) then
      k = -origin - 1
      x = sectors(k)%sox; y = sectors(k)%soy
    else
      ok = .false.
    end if
  end subroutine

  ! returns audible
  logical function adjust_sound_params(lx, ly, langle, sx, sy, vol, sep)
    integer(int32), intent(in) :: lx, ly, langle, sx, sy
    integer, intent(inout) :: vol
    integer, intent(out) :: sep
    integer(int32) :: adx, ady, approx, ang
    integer :: v
    v = snd_sfxvolume * 8
    adx = iabs32(lx - sx); ady = iabs32(ly - sy)
    approx = adx + ady - shifta(min(adx, ady), 1)
    if (gamemap /= 8 .and. approx > S_CLIPPING_DIST) then
      adjust_sound_params = .false.
      return
    end if
    ang = point_to_angle2(lx, ly, sx, sy)
    if (ugt(ang, langle)) then
      ang = ang - langle
    else
      ang = ang + (-1 - langle)
    end if
    sep = 128 - shifta(fmul(96*FRACUNIT, finesine(fineidx(ang))), 16)
    if (approx < S_CLOSE_DIST) then
      vol = v
    else if (gamemap == 8) then
      if (approx > S_CLIPPING_DIST) approx = S_CLIPPING_DIST
      vol = 15 + ((v - 15) * shifta(S_CLIPPING_DIST - approx, 16)) / 1000
    else
      vol = (v * shifta(S_CLIPPING_DIST - approx, 16)) / 1000
    end if
    adjust_sound_params = (vol > 0)
  end function

  subroutine s_start_sound(origin, sfx_id)
    integer, intent(in) :: origin, sfx_id
    integer :: sfx, vol, sep, cnum, i, lmo, rr
    integer(int32) :: sx, sy
    logical :: ok
    if (sfx_id < 1 .or. sfx_id > NUMSFX) then
      call fatal('Bad sfx #')
    end if
    sfx = sfx_id
    vol = snd_sfxvolume * 8
    if (SFX_LINK(sfx + 1) /= 0) then
      vol = vol + SFX_VOLCH(sfx + 1)
      if (vol < 1) return
      if (vol > snd_sfxvolume * 8) vol = snd_sfxvolume * 8
    end if
    sep = 128
    lmo = players(consoleplayer)%mo
    if (origin /= 0 .and. origin /= lmo) then
      if (lmo == 0) return
      call origin_pos(origin, sx, sy, ok)
      if (.not. adjust_sound_params(mo(lmo)%x, mo(lmo)%y, mo(lmo)%angle, sx, sy, vol, sep)) return
      if (sx == mo(lmo)%x .and. sy == mo(lmo)%y) sep = 128
    end if
    ! display draw for pitch
    if (sfx /= SFX_ITEMUP .and. sfx /= SFX_TINK) rr = m_random()
    call s_stop_sound(origin)
    ! get channel
    cnum = -1
    do i = 0, numchannels - 1
      if (channels(i)%sfx == 0) then
        cnum = i; exit
      end if
    end do
    if (cnum < 0) then
      do i = 0, numchannels - 1
        if (SFX_PRIO(channels(i)%sfx + 1) >= SFX_PRIO(sfx + 1)) then
          cnum = i; exit
        end if
      end do
      if (cnum < 0) return
      call stop_channel(cnum)
    end if
    if (cnum >= MAXCHANNELS) return
    channels(cnum)%sfx = sfx
    channels(cnum)%origin = origin
    channels(cnum)%vol = vol
    channels(cnum)%sep = sep
    channels(cnum)%pos = 0
    channels(cnum)%frac = 0
    if (sound_on) call load_sfx(sfx)
  end subroutine

  subroutine stop_channel(c)
    integer, intent(in) :: c
    channels(c)%sfx = 0
    channels(c)%origin = 0
  end subroutine

  subroutine s_stop_sound(origin)
    integer, intent(in) :: origin
    integer :: i
    do i = 0, numchannels - 1
      if (channels(i)%sfx /= 0 .and. channels(i)%origin == origin) then
        call stop_channel(i)
        exit
      end if
    end do
  end subroutine

  subroutine s_stop_all()
    integer :: i
    do i = 0, MAXCHANNELS - 1
      call stop_channel(i)
    end do
  end subroutine

  ! once per picture
  subroutine s_update_sounds()
    integer :: i, lmo, vol, sep
    integer(int32) :: sx, sy
    logical :: ok
    lmo = players(consoleplayer)%mo
    do i = 0, numchannels - 1
      if (i >= MAXCHANNELS) exit
      if (channels(i)%sfx == 0) cycle
      if (sound_on) then
        call load_sfx(channels(i)%sfx)
        if (.not. sfxcache(sfx_lumpid(channels(i)%sfx))%valid) then
          call stop_channel(i); cycle
        end if
        if (channels(i)%pos >= size(sfxcache(sfx_lumpid(channels(i)%sfx))%samples)) then
          call stop_channel(i); cycle
        end if
      end if
      if (channels(i)%origin /= 0 .and. channels(i)%origin /= lmo) then
        if (lmo == 0) then
          call stop_channel(i); cycle
        end if
        vol = snd_sfxvolume * 8
        call origin_pos(channels(i)%origin, sx, sy, ok)
        if (.not. adjust_sound_params(mo(lmo)%x, mo(lmo)%y, mo(lmo)%angle, sx, sy, vol, sep)) then
          call stop_channel(i)
        else
          channels(i)%vol = vol; channels(i)%sep = sep
        end if
      end if
    end do
  end subroutine

  integer function sfx_lumpid(sfx)
    integer, intent(in) :: sfx
    if (SFX_LINK(sfx + 1) /= 0) then
      sfx_lumpid = SFX_LINK(sfx + 1)
    else
      sfx_lumpid = sfx
    end if
  end function

  subroutine load_sfx(sfx0)
    integer, intent(in) :: sfx0
    integer :: sfx, lump, n, c
    integer(int8), allocatable :: b(:)
    sfx = sfx_lumpid(sfx0)
    if (sfxcache(sfx)%loaded) return
    sfxcache(sfx)%loaded = .true.
    lump = check_num_for_name('DS' // trim(SFXNAMES(sfx)))
    if (lump < 0) then
      call fatal('W_GetNumForName: DS' // trim(upper(SFXNAMES(sfx))) // ' not found!')
    end if
    call lump_data(lump, b)
    if (size(b) < 8) return
    if (rdu16(b, 0) /= 3) return
    c = rd32(b, 4)
    if (c > size(b) - 8 .or. c <= 48) return
    sfxcache(sfx)%rate = rdu16(b, 2)
    n = c - 32
    allocate(sfxcache(sfx)%samples(n))
    sfxcache(sfx)%samples = b(8 + 16 + 1:8 + 16 + n)
    sfxcache(sfx)%valid = .true.
  end subroutine

  integer function mus_index(name)
    character(len=*), intent(in) :: name
    integer :: i
    do i = 1, 67
      if (trim(MUSNAMES(i)) == trim(name)) then
        mus_index = i
        return
      end if
    end do
    mus_index = 0
  end function

  ! chapter 11 section 5.1
  subroutine s_change_music(num, looping)
    integer, intent(in) :: num
    logical, intent(in) :: looping
    if (num < 1 .or. num > 67) call fatal('Bad music number ' // trim(itoa_s(num)))
    if (num == mus_playing) return
    if (check_num_for_name('D_' // trim(upper(MUSNAMES(num)))) < 0) &
      call fatal('W_GetNumForName: D_' // trim(upper(MUSNAMES(num))) // ' not found!')
    mus_playing = num
    mus_looping = looping
    mus_paused = .false.
    mus_changed = .true.
  end subroutine

  function itoa_s(i) result(s)
    integer, intent(in) :: i
    character(len=16) :: s
    write(s, '(i0)') i
  end function
end module m_sound
