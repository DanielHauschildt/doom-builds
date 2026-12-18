!> Chapter 11 sound: channels, volume/direction, priorities, display draws, music selection, mixing (software mixer
!> to 44100 Hz stereo 16 bit) and music playback through m_synth.
submodule (m_sound) s_sound
  use iso_fortran_env, only: int8, int16, int64, real32
  use m_fixed
  use m_defs
  use m_wad
  use m_argv
  use m_ui, only: sfx_volume, music_volume
  use m_synth
  use m_sys
  implicit none

  integer(int32), parameter :: MAXCH = 64, OUTRATE = 44100
  type :: chan_t
    logical :: used = .false.
    integer(int32) :: sfx = 0, kind = 0, id = 0, sx = 0, sy = 0, prio = 0, vol = 0, sep = 128, datasfx = 0
    real(8) :: pos = 0.0d0, step = 1.0d0
  end type
  type(chan_t) :: ch(0:MAXCH-1)

  type :: snd_t
    logical :: loaded = .false., valid = .false.
    integer(int32) :: rate = 11025, n = 0
    real(real32), allocatable :: s(:)      ! playable samples (first and last 16 removed), -1..1
  end type
  type(snd_t), target :: cache(0:108)

  logical :: sfx_on = .true., music_on = .true., inited = .false., dev_ok = .false.
  integer(int32) :: curmusic = 0, lastmusvol = -1
  integer(int64) :: lastmix_ms = -1
  integer(int32) :: cur_listener = 0

contains

  ! ------------------------------------------------------------------ init
  module procedure s_init
    integer :: gm
    logical :: ok
    integer(int8), pointer :: p(:)
    sfx_on = m_checkparm('-nosound') == 0 .and. m_checkparm('-nosfx') == 0
    music_on = m_checkparm('-nosound') == 0 .and. m_checkparm('-nomusic') == 0
    inited = .true.
    if (sfx_on .or. music_on) dev_ok = i_audio_open(OUTRATE)
    gm = w_checknumforname('GENMIDI')
    if (gm >= 0) then
      p => w_lump(gm)
      call synth_init(p)
    end if
    call synth_set_volume(music_volume * 8)
    lastmusvol = music_volume
  end procedure

  module procedure s_shutdown
    call synth_stop()
    call i_audio_close()
  end procedure

  module procedure s_set_enabled
    sfx_on = sfx; music_on = music
    if (.not. music) call synth_stop()
  end procedure

  ! ------------------------------------------------------------------ volume / direction (11 §2)
  !> position of a source
  subroutine src_pos(kind, id, sx, sy, x, y)
    integer(int32), intent(in) :: kind, id, sx, sy
    integer(int32), intent(out) :: x, y
    select case (kind)
    case (1); x = mobjs(id)%x; y = mobjs(id)%y
    case (2); x = sectors(id)%soundorg_x; y = sectors(id)%soundorg_y
    case default; x = sx; y = sy
    end select
  end subroutine

  !> 11 §2.2/2.3 for a source at x,y. audible false if too far. exactcenter: a source exactly at the listener is centered
  subroutine adjust(x, y, exactcenter, vol, sep, audible)
    integer(int32), intent(in) :: x, y
    logical, intent(in) :: exactcenter
    integer(int32), intent(out) :: vol, sep
    logical, intent(out) :: audible
    integer(int32) :: lx, ly, la, dist, n, ang, v
    type(mobj_t), pointer :: l
    l => mobjs(cur_listener)
    lx = l%x; ly = l%y; la = l%angle
    v = sfx_volume * 8
    dist = shiftr(approx_distance(lx - x, ly - y), 16)
    audible = .true.
    vol = v
    if (gamemap /= 8 .and. dist > 1200) then
      audible = .false.; vol = 0; sep = 128; return
    end if
    if (dist >= 200) then
      if (dist > 1200) dist = 1200
      n = 1200 - dist
      if (gamemap == 8) then
        vol = 15 + (v - 15) * n / 1000
      else
        vol = v * n / 1000
      end if
    end if
    if (vol <= 0) audible = .false.
    if (exactcenter .and. lx == x .and. ly == y) then
      sep = 128
    else
      ang = point_to_angle(lx, ly, x, y) - la
      if (ule(point_to_angle(lx, ly, x, y), la)) ang = ang - 1
      sep = 128 - shifta(96 * fsin(ang), 16)
    end if
    sep = max(33, min(224, sep))
    if (vol > 127) vol = 127
  end subroutine

  ! ------------------------------------------------------------------ sound data (11 §6.1)
  subroutine load_sfx(n)
    integer(int32), intent(in) :: n
    integer(int32) :: lump, c, i
    integer(int8), pointer :: p(:)
    if (cache(n)%loaded) return
    cache(n)%loaded = .true.
    lump = w_checknumforname('DS' // trim(sfxinfo(n)%name))
    if (lump < 0) call i_error('S_Start: unknown sound lump DS' // trim(sfxinfo(n)%name))
    p => w_lump(lump)
    if (size(p) < 8) return
    if (rd_u8(p, 0) + 256 * rd_u8(p, 1) /= 3) return
    c = rd_s32(p, 4)
    if (c > size(p) - 8 .or. c <= 48 .or. c < 0) return
    cache(n)%rate = rd_u8(p, 2) + 256 * rd_u8(p, 3)
    if (cache(n)%rate <= 0) return
    cache(n)%n = c - 32
    allocate(cache(n)%s(0:c-33))
    do i = 0, c - 33
      cache(n)%s(i) = real(rd_u8(p, 8 + 16 + i) - 128) / 128.0
    end do
    cache(n)%valid = .true.
  end subroutine

  ! ------------------------------------------------------------------ starting (11 §3)
  subroutine start_common(kind, id, sx, sy, sfx)
    integer(int32), intent(in) :: kind, id, sx, sy, sfx
    integer(int32) :: vol, sep, pitch, x, y, i, c, datasfx, r
    logical :: audible, islistener, nowhere
    if (sfx < 1 .or. sfx > 109) call i_error('Bad sfx #: ' // itoa(sfx))
    if (sfx > 108) call i_error('Bad sfx #: ' // itoa(sfx))
    vol = sfx_volume * 8
    pitch = 128
    datasfx = sfx
    if (sfxinfo(sfx)%link /= 0) then
      pitch = sfxinfo(sfx)%pitch
      if (sfxinfo(sfx)%volume > -1) vol = vol + sfxinfo(sfx)%volume
      if (vol < 1) return
      if (vol > sfx_volume * 8) vol = sfx_volume * 8
      datasfx = sfxinfo(sfx)%link
    end if
    nowhere = kind == 0 .or. cur_listener == 0
    islistener = kind == 1 .and. id == cur_listener
    sep = 128
    if (.not. nowhere .and. .not. islistener) then
      call src_pos(kind, id, sx, sy, x, y)
      call adjust(x, y, .true., vol, sep, audible)
      if (.not. audible) return
    else
      x = 0; y = 0
    end if
    ! step 4: display draw
    if (sfx /= SFX_ITEMUP .and. sfx /= SFX_TINK) then
      r = m_random()
      if (sfx >= SFX_SAWUP .and. sfx <= SFX_SAWHIT) then
        pitch = max(0, min(255, pitch + 8 - mod(r, 16)))
      else
        pitch = max(0, min(255, pitch + 16 - mod(r, 32)))
      end if
    end if
    if (.not. snd_pitchshift) pitch = 128
    ! step 5: same source
    do i = 0, snd_channels - 1
      if (ch(i)%used .and. ch(i)%kind == kind) then
        if (kind == 0 .or. (kind == 3 .and. ch(i)%sx == sx .and. ch(i)%sy == sy) .or. &
            (kind /= 3 .and. ch(i)%id == id)) then
          ch(i)%used = .false.
          exit
        end if
      end if
    end do
    ! step 6: channel
    c = -1
    do i = 0, snd_channels - 1
      if (.not. ch(i)%used) then
        c = i; exit
      end if
    end do
    if (c < 0) then
      do i = 0, snd_channels - 1
        if (ch(i)%prio >= sfxinfo(sfx)%priority) then
          c = i; exit
        end if
      end do
      if (c < 0) return
    end if
    if (sfx_on) call load_sfx(datasfx)
    ch(c) = chan_t(.true., sfx, kind, id, sx, sy, sfxinfo(sfx)%priority, vol, sep, datasfx, 0.0d0, 1.0d0)
    if (pitch /= 128) ch(c)%step = 1.0d0 / (2.0d0 - real(pitch, 8) / 128.0d0)
  end subroutine

  module procedure s_startsound
    cur_listener = players(consoleplayer)%mo
    call start_common(merge(1, 0, mo > 0), mo, 0, 0, sfx)
  end procedure

  module procedure s_startsound_sector
    cur_listener = players(consoleplayer)%mo
    call start_common(2, sec, 0, 0, sfx)
  end procedure

  module procedure s_startsound_xy
    cur_listener = players(consoleplayer)%mo
    call start_common(3, 0, x, y, sfx)
  end procedure

  module procedure s_stopsound
    integer :: i
    do i = 0, MAXCH - 1
      if (ch(i)%used .and. ch(i)%kind == 1 .and. ch(i)%id == mo) ch(i)%used = .false.
    end do
  end procedure

  ! ------------------------------------------------------------------ updating (11 §4)
  module procedure s_updatesounds
    integer :: i
    integer(int32) :: x, y, vol, sep
    logical :: audible
    cur_listener = listener_mo
    if (listener_mo == 0) return
    do i = 0, snd_channels - 1
      if (.not. ch(i)%used) cycle
      if (.not. cache(ch(i)%datasfx)%valid .and. cache(ch(i)%datasfx)%loaded) then
        ch(i)%used = .false.; cycle                 ! invalid sound is silent: freed at the next update
      end if
      if (ch(i)%pos >= real(cache(ch(i)%datasfx)%n, 8) .and. cache(ch(i)%datasfx)%loaded) then
        ch(i)%used = .false.; cycle
      end if
      if (ch(i)%kind == 0 .or. (ch(i)%kind == 1 .and. ch(i)%id == listener_mo)) cycle
      call src_pos(ch(i)%kind, ch(i)%id, ch(i)%sx, ch(i)%sy, x, y)
      call adjust(x, y, .false., vol, sep, audible)
      if (.not. audible) then
        ch(i)%used = .false.
      else
        ch(i)%vol = vol; ch(i)%sep = sep
      end if
    end do
  end procedure

  module procedure s_channels_busy
    integer :: i
    n = 0
    do i = 0, MAXCH - 1
      if (ch(i)%used) n = n + 1
    end do
  end procedure

  ! ------------------------------------------------------------------ music (11 §5)
  integer(int32) function music_by_name(name) result(m)
    character(len=*), intent(in) :: name
    integer :: i
    m = -1
    do i = 0, NUMMUSIC - 1
      if (trim(musicnames(i)) == name) then
        m = i; return
      end if
    end do
  end function

  module procedure s_changemusic
    integer(int32) :: m, lump
    integer(int8), pointer :: p(:)
    logical :: ok
    m = mus
    if (m < 1 .or. m > 67) call i_error('Bad music number ' // itoa(m))
    if (m == curmusic) return
    if (m == MUS_INTRO .and. w_checknumforname('D_INTROA') >= 0) m = MUS_INTROA
    lump = w_checknumforname('D_' // trim(musicnames(m)))
    if (lump < 0) call i_error('S_ChangeMusic: missing lump D_' // trim(musicnames(m)))
    curmusic = mus
    call synth_stop()
    if (.not. music_on) return
    p => w_lump(lump)
    ok = synth_load(p)
    if (ok) call synth_start(looping)
  end procedure

  module procedure s_start_level
    integer(int32) :: m
    integer :: i
    character(len=8) :: nm
    ch(:)%used = .false.
    if (gamemode /= GM_COMMERCIAL) then
      if (gameepisode < 4) then
        write (nm, '(a,i1,a,i1)') 'e', gameepisode, 'm', gamemap
      else
        select case (gamemap)
        case (1); nm = 'e3m4'
        case (2); nm = 'e3m2'
        case (3); nm = 'e3m3'
        case (4); nm = 'e1m5'
        case (5); nm = 'e2m7'
        case (6); nm = 'e2m4'
        case (7); nm = 'e2m6'
        case (8); nm = 'e2m5'
        case default; nm = 'e1m9'
        end select
      end if
      m = music_by_name(trim(nm))
    else
      m = MUS_RUNNIN + gamemap - 1
    end if
    curmusic = 0
    call s_changemusic(m, .true.)
  end procedure

  module procedure s_pausesound
    call synth_set_pause(.true.)
  end procedure

  module procedure s_resumesound
    call synth_set_pause(.false.)
  end procedure

  ! ------------------------------------------------------------------ mixing (11 §6.2)
  module procedure s_mix_render
    integer(int32) :: f0, nf, i, k, c
    real(real32) :: l(1024), r(1024), mono(1024), gl, gr, a, b, fr, x
    integer(int32) :: ip, left, right, last
    real(8) :: pp
    type(snd_t), pointer :: sn
    if (music_volume /= lastmusvol) then
      call synth_set_volume(music_volume * 8); lastmusvol = music_volume
    end if
    f0 = 0
    do while (f0 < nframes)
      nf = min(1024, nframes - f0)
      l(1:nf) = 0.0; r(1:nf) = 0.0; mono(1:nf) = 0.0
      if (sfx_on) then
        do c = 0, min(snd_channels, 16) - 1
          if (.not. ch(c)%used) cycle
          sn => cache(ch(c)%datasfx)
          if (.not. sn%valid) cycle
          left = (254 - ch(c)%sep) * ch(c)%vol / 127
          right = ch(c)%sep * ch(c)%vol / 127
          gl = real(left) / 255.0; gr = real(right) / 255.0
          last = sn%n - 1
          do i = 1, nf
            pp = ch(c)%pos
            ip = int(pp)
            if (ip > last) exit
            fr = real(pp - ip)
            a = sn%s(ip); b = sn%s(min(ip + 1, last))
            x = a + (b - a) * fr
            l(i) = l(i) + x * gl; r(i) = r(i) + x * gr
            ch(c)%pos = pp + ch(c)%step * real(sn%rate, 8) / OUTRATE
          end do
        end do
      end if
      if (music_on) call synth_render(mono, nf)
      do i = 1, nf
        k = 2 * (f0 + i)
        out(k - 1) = clip16(32767.0 * (l(i) + 1.0 * mono(i)))
        out(k) = clip16(32767.0 * (r(i) + 1.0 * mono(i)))
      end do
      f0 = f0 + nf
    end do
  end procedure

  integer(int16) function clip16(x) result(v)
    real(real32), intent(in) :: x
    v = int(max(-32768.0, min(32767.0, x)), int16)
  end function

  module procedure s_mix_and_queue
    integer(int16), allocatable :: buf(:)
    integer(int64) :: now
    integer(int32) :: want
    if (.not. inited) return
    now = i_get_time_ms()
    if (dev_ok) then
      want = OUTRATE / 10 - i_audio_queued_bytes() / 4
      if (want > OUTRATE / 4) want = OUTRATE / 4
    else
      want = int(min(250_int64, now - lastmix_ms) * OUTRATE / 1000)
      if (lastmix_ms < 0) want = 0
    end if
    lastmix_ms = now
    if (want < 64) return
    allocate(buf(2 * want))
    call s_mix_render(buf, want)
    if (dev_ok) call i_audio_queue(buf, want)
  end procedure

end submodule s_sound
