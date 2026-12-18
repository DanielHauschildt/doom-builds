! Sound logic (chapter 11 §1-§5): which sounds start, channels, volume, direction, display draws.
! The actual mixing is done by the platform layer, which reads the channel arrays below.
!
! Sound origins are encoded as one integer:
!   0                 nowhere (full volume, center)
!   1 .. 999999       object (index into mobjs)
!   -1 - s            sector s
!   -2000000 - k      returning switch place k (0..15)
module sound
  use doomdata
  use wad
  implicit none
  integer, parameter :: MAXCHANNELS = 16
  integer :: ch_sfx(0:MAXCHANNELS-1) = 0          ! 0 = free
  integer :: ch_origin(0:MAXCHANNELS-1) = 0
  integer :: ch_vol(0:MAXCHANNELS-1) = 0, ch_sep(0:MAXCHANNELS-1) = 128
  ! mixer state
  integer :: ch_lumppos(0:MAXCHANNELS-1) = 0      ! absolute position of first playable sample
  integer :: ch_len(0:MAXCHANNELS-1) = 0          ! playable samples
  integer :: ch_rate(0:MAXCHANNELS-1) = 11025
  real(8) :: ch_pos(0:MAXCHANNELS-1) = 0          ! position in samples
  logical :: ch_done(0:MAXCHANNELS-1) = .false.   ! mixer reached the end
  integer :: numChannels = 8
  integer :: sfx_lump(0:NUMSFX-1) = -2            ! -2 unknown, -1 missing
  logical :: nosound = .false.
  ! music
  integer :: mus_playing = 0
  logical :: mus_looping = .false.
  logical :: mus_paused = .false.
  integer :: mus_change_count = 0                 ! bumped when music changes (platform restarts the track)
contains

  subroutine S_Init()
    numChannels = max(1, min(snd_channels, MAXCHANNELS))
    ch_sfx = 0
  end subroutine

  subroutine origin_pos(origin, x, y, ok)
    integer, intent(in) :: origin
    integer, intent(out) :: x, y
    logical, intent(out) :: ok
    integer :: k
    ok = .true.; x = 0; y = 0
    if (origin > 0) then
      x = mobjs(origin)%x; y = mobjs(origin)%y
    else if (origin < 0 .and. origin > -2000000) then
      k = -1 - origin
      x = sectors(k)%soundorg_x; y = sectors(k)%soundorg_y
    else if (origin <= -2000000) then
      k = -2000000 - origin
      if (k < MAXBUTTONS - 1) then
        x = buttonlist_btimer(k + 1)
      else
        x = 0
      end if
      y = 0
    else
      ok = .false.
    end if
  end subroutine

  integer function listener_mobj()
    listener_mobj = players(consoleplayer)%mo
  end function

  ! chapter 11 §2.2 and §2.3; returns audible
  logical function S_AdjustSoundParams(lis, origin, vol, sep)
    integer, intent(in) :: lis, origin
    integer, intent(inout) :: vol
    integer, intent(out) :: sep
    integer :: sx, sy, adx, ady, approx_dist, angle, la, n
    logical :: ok
    integer, parameter :: S_CLIPPING_DIST = 1200 * FRACUNIT, S_CLOSE_DIST = 200 * FRACUNIT
    call origin_pos(origin, sx, sy, ok)
    adx = abs(mobjs(lis)%x - sx)
    ady = abs(mobjs(lis)%y - sy)
    approx_dist = adx + ady - shifta(min(adx, ady), 1)
    if (gamemap /= 8 .and. approx_dist > S_CLIPPING_DIST) then
      S_AdjustSoundParams = .false.
      sep = 128
      return
    end if
    angle = R_PointToAngle2(mobjs(lis)%x, mobjs(lis)%y, sx, sy)
    la = mobjs(lis)%angle
    if (ugt(angle, la)) then
      angle = angle - la
    else
      angle = angle + (-1 - la)
    end if
    angle = ishft(angle, -ANGLETOFINESHIFT)
    sep = 128 - shifta(fixmul(96 * FRACUNIT, finesine(angle)), FRACBITS)
    if (approx_dist < S_CLOSE_DIST) then
      vol = sfxVolume * 8
    else if (gamemap == 8) then
      if (approx_dist > S_CLIPPING_DIST) approx_dist = S_CLIPPING_DIST
      n = shifta(S_CLIPPING_DIST - approx_dist, FRACBITS)
      vol = 15 + ((sfxVolume * 8 - 15) * n) / 1000
    else
      n = shifta(S_CLIPPING_DIST - approx_dist, FRACBITS)
      vol = (sfxVolume * 8 * n) / 1000
    end if
    S_AdjustSoundParams = vol > 0
  end function

  subroutine S_StopChannel(c)
    integer, intent(in) :: c
    ch_sfx(c) = 0
    ch_origin(c) = 0
  end subroutine

  subroutine S_StopSound(origin)
    integer, intent(in) :: origin
    integer :: c
    do c = 0, numChannels - 1
      if (ch_sfx(c) /= 0 .and. ch_origin(c) == origin) then
        call S_StopChannel(c)
        exit
      end if
    end do
  end subroutine

  subroutine S_StopAllSounds()
    integer :: c
    do c = 0, MAXCHANNELS - 1
      if (ch_sfx(c) /= 0) call S_StopChannel(c)
    end do
  end subroutine

  subroutine S_StartSound(origin, sfx_id)
    integer, intent(in) :: origin, sfx_id
    integer :: sfx, vol, sep, c, lis, sx, sy, pr, rc
    logical :: ok
    if (sfx_id < 1 .or. sfx_id > NUMSFX) call I_Error('Bad sfx #: ' // itoa(sfx_id))
    sfx = sfx_id
    vol = sfxVolume * 8
    if (sfx_link(sfx) /= 0) then
      vol = vol + sfx_volume(sfx)
      if (vol < 1) return
      if (vol > sfxVolume * 8) vol = sfxVolume * 8
    end if
    sep = 128
    lis = listener_mobj()
    if (origin /= 0 .and. origin /= lis) then
      if (lis <= 0) return
      vol = sfxVolume * 8
      if (.not. S_AdjustSoundParams(lis, origin, vol, sep)) return
      call origin_pos(origin, sx, sy, ok)
      if (sx == mobjs(lis)%x .and. sy == mobjs(lis)%y) sep = 128
    end if
    if (sfx /= sfx_itemup .and. sfx /= sfx_tink) rc = M_Random()
    ! stop the sound of the same source (lowest channel)
    call S_StopSound(origin)
    ! channel
    pr = sfx_priority(sfx)
    c = -1
    do rc = 0, numChannels - 1
      if (ch_sfx(rc) == 0) then
        c = rc
        exit
      end if
    end do
    if (c < 0) then
      do rc = 0, numChannels - 1
        if (sfx_priority(ch_sfx(rc)) >= pr) then
          c = rc
          exit
        end if
      end do
      if (c < 0) return
      call S_StopChannel(c)
    end if
    ch_sfx(c) = sfx
    ch_origin(c) = origin
    ch_vol(c) = vol
    ch_sep(c) = sep
    call setup_mix(c, sfx)
  end subroutine

  subroutine setup_mix(c, sfx)
    integer, intent(in) :: c, sfx
    integer :: s, l, p, n, fmt
    ch_pos(c) = 0
    ch_done(c) = .false.
    ch_len(c) = 0
    s = sfx
    if (sfx_link(s) /= 0) s = sfx_link(s)
    if (sfx_lump(s) == -2) sfx_lump(s) = W_CheckNumForName('DS' // trim(sfx_name(s)))
    l = sfx_lump(s)
    if (l < 0) then
      if (.not. nosound) call I_Error('W_GetNumForName: DS' // trim(upper(sfx_name(s))) // ' not found!')
      ch_done(c) = .true.
      return
    end if
    if (lumpsize(l) < 8) then
      ch_done(c) = .true.; return
    end if
    p = lumppos(l)
    fmt = rdu16(p)
    n = rd32(p + 4)
    if (fmt /= 3 .or. n > lumpsize(l) - 8 .or. n <= 48) then
      ch_done(c) = .true.; return
    end if
    ch_rate(c) = rdu16(p + 2)
    ch_lumppos(c) = p + 8 + 16
    ch_len(c) = n - 32
  end subroutine

  ! once per displayed picture (chapter 11 §4)
  subroutine S_UpdateSounds()
    integer :: c, lis, vol, sep
    lis = listener_mobj()
    do c = 0, numChannels - 1
      if (ch_sfx(c) == 0) cycle
      if (ch_done(c)) then
        call S_StopChannel(c)
        cycle
      end if
      if (ch_origin(c) == 0 .or. ch_origin(c) == lis) cycle
      if (lis <= 0) cycle
      vol = sfxVolume * 8
      if (.not. S_AdjustSoundParams(lis, ch_origin(c), vol, sep)) then
        call S_StopChannel(c)
      else
        ch_vol(c) = vol
        ch_sep(c) = sep
      end if
    end do
  end subroutine

  ! ---- music (chapter 11 §5) ----
  subroutine S_ChangeMusic(musnum, looping)
    integer, intent(in) :: musnum
    logical, intent(in) :: looping
    if (musnum < 1 .or. musnum >= NUMMUSIC) call I_Error('Bad music number ' // itoa(musnum))
    if (mus_playing == musnum) return
    if (W_CheckNumForName('D_' // trim(mus_name(musnum))) < 0) &
         call I_Error('W_GetNumForName: D_' // trim(upper(mus_name(musnum))) // ' not found!')
    mus_playing = musnum
    mus_looping = looping
    mus_paused = .false.
    mus_change_count = mus_change_count + 1
  end subroutine

  integer function S_MusicNum(name)
    character(len=*), intent(in) :: name
    integer :: i
    do i = 1, NUMMUSIC - 1
      if (trim(mus_name(i)) == trim(name)) then
        S_MusicNum = i
        return
      end if
    end do
    S_MusicNum = 0
  end function

  subroutine S_PauseSound()
    mus_paused = .true.
  end subroutine
  subroutine S_ResumeSound()
    mus_paused = .false.
  end subroutine

  ! level start: stop sounds, choose level music (chapter 11 §5.2)
  subroutine S_Start()
    integer :: mnum
    character(len=8), parameter :: e4mus(9) = [character(len=8) :: 'e3m4', 'e3m2', 'e3m3', 'e1m5', 'e2m7', &
         'e2m4', 'e2m6', 'e2m5', 'e1m9']
    call S_StopAllSounds()
    mus_paused = .false.
    if (gamemode == GM_COMMERCIAL) then
      mnum = S_MusicNum('runnin') + gamemap - 1
    else if (gameepisode < 4) then
      mnum = S_MusicNum('e1m1') + (gameepisode - 1) * 9 + gamemap - 1
    else
      mnum = S_MusicNum(trim(e4mus(gamemap)))
    end if
    call S_ChangeMusic(mnum, .true.)
  end subroutine
end module sound
