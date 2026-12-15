! Sound channels, distance attenuation, mixer, .wav output (spec chapter 11)
module m_sound
  use m_wad
  use m_state
  implicit none
  integer, parameter :: ORG_NONE=0, ORG_MOBJ=1, ORG_SECTOR=2, ORG_BUTTON=3
  integer, parameter :: S_CLIPPING_DIST=1200*65536, S_CLOSE_DIST=200*65536, S_ATTENUATOR=1000
  integer, parameter :: MAXCHAN=32
  type channel_t
    integer :: sfx=0, okind=0, oid=0             ! sfx 0 = free
    type(mobj_t), pointer :: omo => null()
    ! voice
    logical :: playing=.false.
    integer :: pos=0, endpos=0                  ! byte positions in the wad buffer
    integer :: frac=0, step=65536, left=0, right=0
  end type
  type(channel_t), save, target :: chan(0:MAXCHAN-1)
  integer, save :: numChannels=3, snd_SfxVolume=8, snd_MusicVolume=8     ! menu scale 0..15
  integer, save :: button_x(0:16)=0
  logical, save :: audio_on=.false.             ! voices are only advanced when something consumes them
  integer, save :: wavunit=-1, wavframes=0
  integer, save :: mus_playing=0
contains
  integer function sfxvol()
    sfxvol = snd_SfxVolume*8
  end function

  subroutine S_Start()
    integer :: i, mnum
    integer, parameter :: spmus(9) = [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9]
    do i = 0, numChannels-1
      if (chan(i)%sfx /= 0) call S_StopChannel(i)
    end do
    if (gamemode == commercial) then
      mnum = mus_runnin + gamemap - 1
    else if (gameepisode < 4) then
      mnum = mus_e1m1 + (gameepisode-1)*9 + gamemap - 1
    else
      mnum = spmus(min(9, max(1, gamemap)))
    end if
    call S_ChangeMusic(mnum)
  end subroutine

  subroutine S_ChangeMusic(m)
    integer, intent(in) :: m
    if (m <= 0 .or. m >= NUMMUSIC) call I_Error('Bad music number '//itoa(m))
    mus_playing = m        ! music synthesis is not implemented; only the selection is tracked
  end subroutine

  subroutine S_StopChannel(c)
    integer, intent(in) :: c
    chan(c)%sfx = 0; chan(c)%okind = 0; chan(c)%playing = .false.
    chan(c)%omo => null()
  end subroutine

  logical function same_origin(c, okind, omo, oid)
    integer, intent(in) :: c, okind, oid
    type(mobj_t), pointer, intent(in) :: omo
    same_origin = .false.
    if (chan(c)%okind /= okind) return
    select case (okind)
    case (ORG_NONE); same_origin = .true.
    case (ORG_MOBJ); same_origin = associated(chan(c)%omo, omo)
    case default;    same_origin = chan(c)%oid == oid
    end select
  end function

  subroutine origin_xy(okind, omo, oid, x, y)
    integer, intent(in) :: okind, oid
    type(mobj_t), pointer, intent(in) :: omo
    integer, intent(out) :: x, y
    x = 0; y = 0
    select case (okind)
    case (ORG_MOBJ);   x = omo%x; y = omo%y
    case (ORG_SECTOR); x = sectors(oid)%soundx; y = sectors(oid)%soundy
    case (ORG_BUTTON); x = button_x(oid)
    end select
  end subroutine

  logical function S_AdjustSoundParams(x, y, vol, sep)
    integer, intent(in) :: x, y
    integer, intent(out) :: vol, sep
    integer :: adx, ady, dist, angle
    type(mobj_t), pointer :: l
    l => players(consoleplayer)%mo
    adx = abs(l%x - x); ady = abs(l%y - y)
    dist = adx + ady - shifta(min(adx, ady), 1)
    vol = 0; sep = 128
    S_AdjustSoundParams = .false.
    if (gamemap /= 8 .and. dist > S_CLIPPING_DIST) return
    angle = PointToAngle2(l%x, l%y, x, y)
    if (bgt(angle, l%angle)) then
      angle = angle - l%angle
    else
      angle = angle + (-1 - l%angle)
    end if
    angle = shiftr(angle, 19)
    sep = 128 - shifta(FixedMul(96*65536, finesine(angle)), 16)
    if (dist < S_CLOSE_DIST) then
      vol = sfxvol()
    else if (gamemap == 8) then
      if (dist > S_CLIPPING_DIST) dist = S_CLIPPING_DIST
      vol = 15 + ((sfxvol()-15)*shifta(S_CLIPPING_DIST - dist, 16))/S_ATTENUATOR
    else
      vol = (sfxvol()*shifta(S_CLIPPING_DIST - dist, 16))/S_ATTENUATOR
    end if
    S_AdjustSoundParams = vol > 0
  end function

  subroutine S_StartSound(mo, sfx)
    type(mobj_t), pointer, intent(in) :: mo
    integer, intent(in) :: sfx
    if (associated(mo)) then
      call start_sound(ORG_MOBJ, mo, 0, sfx)
    else
      call start_sound(ORG_NONE, mo, 0, sfx)
    end if
  end subroutine
  subroutine S_StartGlobal(sfx)
    integer, intent(in) :: sfx
    type(mobj_t), pointer :: n
    n => null()
    call start_sound(ORG_NONE, n, 0, sfx)
  end subroutine
  subroutine S_StartSectorSound(sec, sfx)
    integer, intent(in) :: sec, sfx
    type(mobj_t), pointer :: n
    n => null()
    call start_sound(ORG_SECTOR, n, sec, sfx)
  end subroutine
  subroutine S_StartButtonSound(slot, sfx)
    integer, intent(in) :: slot, sfx
    type(mobj_t), pointer :: n
    n => null()
    call start_sound(ORG_BUTTON, n, slot, sfx)
  end subroutine

  subroutine start_sound(okind, omo, oid, sfx)
    integer, intent(in) :: okind, oid, sfx
    type(mobj_t), pointer, intent(in) :: omo
    integer :: vol, sep, x, y, c, r
    logical :: rc, positional
    if (sfx < 1 .or. sfx > NUMSFX) call I_Error('Bad sfx #: '//itoa(sfx))
    vol = sfxvol(); sep = 128
    positional = okind /= ORG_NONE
    if (okind == ORG_MOBJ) positional = .not. associated(omo, players(consoleplayer)%mo)
    if (positional .and. associated(players(consoleplayer)%mo)) then
      call origin_xy(okind, omo, oid, x, y)
      rc = S_AdjustSoundParams(x, y, vol, sep)
      if (x == players(consoleplayer)%mo%x .and. y == players(consoleplayer)%mo%y) sep = 128
      if (.not. rc) return
    end if
    ! pitch variation: the value is unused (no pitch shifting in v1.9) but the RNG call counts
    if (sfx /= sfx_itemup .and. sfx /= sfx_tink) r = M_Random()
    call stop_origin(okind, omo, oid)
    ! S_getChannel
    do c = 0, numChannels-1
      if (chan(c)%sfx == 0) exit
      if (okind /= ORG_NONE .and. same_origin(c, okind, omo, oid)) then
        call S_StopChannel(c); exit
      end if
    end do
    if (c == numChannels) then
      do c = 0, numChannels-1
        if (sfx_priority(chan(c)%sfx) >= sfx_priority(sfx)) exit
      end do
      if (c == numChannels) return
      call S_StopChannel(c)
    end if
    chan(c)%sfx = sfx; chan(c)%okind = okind; chan(c)%oid = oid
    chan(c)%omo => null()
    if (okind == ORG_MOBJ) chan(c)%omo => omo
    call start_voice(c, sfx, vol, sep)
  end subroutine

  subroutine stop_origin(okind, omo, oid)
    integer, intent(in) :: okind, oid
    type(mobj_t), pointer, intent(in) :: omo
    integer :: c
    do c = 0, numChannels-1
      if (chan(c)%sfx == 0) cycle
      if (same_origin(c, okind, omo, oid)) then
        call S_StopChannel(c); exit
      end if
    end do
  end subroutine
  subroutine S_StopSound(mo)
    type(mobj_t), pointer, intent(in) :: mo
    call stop_origin(ORG_MOBJ, mo, 0)
  end subroutine

  subroutine start_voice(c, sfx, vol, sep)
    integer, intent(in) :: c, sfx, vol, sep
    integer :: l, p, n, rate, i
    chan(c)%playing = .false.
    if (.not. audio_on) return
    l = W_CheckNumForName('DS'//sfx_name(merge(sfx_pistol, sfx, sfx == sfx_chgun)))
    if (l < 0) return
    p = lumppos(l)
    if (lumpsize(l) < 8) return
    if (u16(p) /= 3) return
    rate = u16(p+2); n = i32(p+4)
    if (n > lumpsize(l) - 8 .or. n <= 48) return
    select case (sfx)         ! these never overlap themselves
    case (sfx_sawup, sfx_sawidl, sfx_sawful, sfx_sawhit, sfx_stnmov, sfx_pistol)
      do i = 0, numChannels-1
        if (i /= c .and. chan(i)%sfx == sfx) chan(i)%playing = .false.
      end do
    end select
    chan(c)%pos = p + 8 + 16; chan(c)%endpos = p + 8 + n - 16
    chan(c)%frac = 0; chan(c)%step = int((int(rate, int64)*65536)/11025)
    call set_vol(c, vol, sep)
    chan(c)%playing = .true.
  end subroutine

  subroutine set_vol(c, vol, sep)
    integer, intent(in) :: c, vol, sep
    integer :: s
    s = sep + 1
    chan(c)%left = min(127, max(0, vol - shifta(vol*s*s, 16)))
    chan(c)%right = min(127, max(0, vol - shifta(vol*(s-257)*(s-257), 16)))
  end subroutine

  ! once per displayed frame: re-pan, re-attenuate, free finished channels
  subroutine S_UpdateSounds()
    integer :: c, x, y, vol, sep
    logical :: pos
    if (.not. audio_on) return
    do c = 0, numChannels-1
      if (chan(c)%sfx == 0) cycle
      if (.not. chan(c)%playing) then
        call S_StopChannel(c); cycle
      end if
      vol = sfxvol(); sep = 128
      pos = chan(c)%okind /= ORG_NONE
      if (chan(c)%okind == ORG_MOBJ) pos = .not. associated(chan(c)%omo, players(consoleplayer)%mo)
      if (.not. associated(players(consoleplayer)%mo)) pos = .false.
      if (pos) then
        call origin_xy(chan(c)%okind, chan(c)%omo, chan(c)%oid, x, y)
        if (.not. S_AdjustSoundParams(x, y, vol, sep)) then
          call S_StopChannel(c)
        else
          call set_vol(c, vol, sep)
        end if
      else if (chan(c)%okind == ORG_MOBJ .or. chan(c)%okind == ORG_NONE) then
        continue
      end if
    end do
  end subroutine

  ! mix n stereo frames of signed 16 bit audio at 11025 Hz
  subroutine S_Mix(buf, n)
    integer, intent(in) :: n
    integer(int16), intent(out) :: buf(2, n)
    integer :: acc(2, n), c, i, s
    acc = 0
    do c = 0, numChannels-1
      if (.not. chan(c)%playing) cycle
      do i = 1, n
        s = u8(chan(c)%pos) - 128
        acc(1,i) = acc(1,i) + (chan(c)%left*s*256)/127
        acc(2,i) = acc(2,i) + (chan(c)%right*s*256)/127
        chan(c)%frac = chan(c)%frac + chan(c)%step
        chan(c)%pos = chan(c)%pos + shifta(chan(c)%frac, 16)
        chan(c)%frac = iand(chan(c)%frac, 65535)
        if (chan(c)%pos >= chan(c)%endpos) then
          chan(c)%playing = .false.
          exit
        end if
      end do
    end do
    buf = int(min(32767, max(-32768, acc)), int16)
  end subroutine

  subroutine wav_open(name)
    character(len=*), intent(in) :: name
    integer :: ios
    open(newunit=wavunit, file=name, access='stream', form='unformatted', status='replace', iostat=ios)
    if (ios /= 0) call I_Error("couldn't write "//name)
    audio_on = .true.; wavframes = 0
    call wav_header()
  end subroutine
  subroutine wav_header()
    write(wavunit, pos=1) 'RIFF', 36 + wavframes*4, 'WAVE', 'fmt ', 16, 1_int16, 2_int16, 11025, 44100, 4_int16, 16_int16, &
      'data', wavframes*4
  end subroutine
  ! advance the mixer by one video frame; write it when the frame is shown
  subroutine wav_frame(emit)
    logical, intent(in) :: emit
    integer(int16) :: buf(2, 315)
    if (wavunit == -1) return
    call S_Mix(buf, 315)
    if (emit) then
      write(wavunit) buf
      wavframes = wavframes + 315
    end if
  end subroutine
  subroutine wav_close()
    if (wavunit == -1) return
    call wav_header()
    close(wavunit); wavunit = -1
  end subroutine
end module m_sound
