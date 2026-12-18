!> Music synthesizer (11 §7, §8): plays a MUS score with a small 2-operator FM synth driven by the GENMIDI instruments
!> (9 voices, OPL2-like operators: multiplier, 4 waveforms, ADSR, feedback, FM/additive). Free to differ from the
!> original chip (00 §1.1). No SDL, no game state: pure sample generation.
module m_synth
  use iso_fortran_env, only: int8, int32, int64, real32
  implicit none
  private
  public :: synth_init, synth_load, synth_start, synth_stop, synth_set_volume, synth_set_pause, synth_render, &
      synth_playing, SYNTH_RATE

  integer(int32), parameter :: SYNTH_RATE = 44100, NVOICES = 9
  real, parameter :: PI = 3.14159265358979, TWOPI = 6.28318530717959
  real, parameter :: MULT(0:15) = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 10.0, 12.0, 12.0, 15.0, 15.0]
  integer(int32), parameter :: MTAB(0:127) = [ &
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, &
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, &
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, &
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, &
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, &
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, &
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120, &
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127 ]

  type :: op_t
    real :: mult = 1.0
    integer :: ar = 15, dr = 0, sl = 0, rr = 0, wave = 0, level = 0
    logical :: sust = .false.
    real :: ph = 0.0, att = 96.0
    integer :: st = 0                   ! 0 off, 1 attack, 2 decay, 3 sustain, 4 release
  end type

  type :: voice_t
    logical :: active = .false.
    integer :: chan = 0, note = 0, stamp = 0, which = 1, fb = 0, nv = 0
    logical :: conn = .false.
    real :: hz = 0.0, y1 = 0.0, y2 = 0.0
    real :: extra_mod_level = 0.0
    type(op_t) :: m, c
  end type

  type(voice_t), target :: voices(NVOICES)
  integer(int8), allocatable :: genmidi(:)
  logical :: have_genmidi = .false.
  !> converted score: events at absolute times (samples). kind 0 note off, 1 note on, 2 bend (a 0..255), 3 notes off,
  !> 4 program, 5 volume, 6 reset controllers
  type :: ev_t
    real(8) :: t = 0.0d0
    integer :: kind = 0, chan = 0, a = 0, b = 0
  end type
  type(ev_t), allocatable :: evs(:)
  integer :: nev = 0, evpos = 0
  logical :: loaded = .false., playing = .false., looping = .false., paused = .false.
  real(8) :: now = 0.0d0, base = 0.0d0
  integer :: chinst(0:15) = 0, chvol(0:15) = 100, chbend(0:15) = 128, chlast(0:15) = 127
  integer :: musvol = 100, stampctr = 0

contains

  subroutine synth_init(gm)
    integer(int8), intent(in) :: gm(0:)
    if (allocated(genmidi)) deallocate(genmidi)
    allocate(genmidi(0:size(gm)-1)); genmidi = gm
    have_genmidi = size(gm) >= 6308
  end subroutine

  integer function u8(a, i)
    integer(int8), intent(in) :: a(0:)
    integer, intent(in) :: i
    u8 = iand(int(a(i)), 255)
  end function

  subroutine add_ev(t, kind, chan, a, b)
    real(8), intent(in) :: t
    integer, intent(in) :: kind, chan, a, b
    type(ev_t), allocatable :: tmp(:)
    if (.not. allocated(evs)) allocate(evs(4096))
    if (nev == size(evs)) then
      allocate(tmp(2 * nev)); tmp(1:nev) = evs(1:nev); call move_alloc(tmp, evs)
    end if
    nev = nev + 1
    evs(nev) = ev_t(t, kind, chan, a, b)
  end subroutine

  !> store a music lump (MUS, or a standard MIDI file when it starts with MThd and is shorter than 98304 bytes).
  !> False = invalid (no music plays)
  logical function synth_load(lump) result(ok)
    integer(int8), intent(in) :: lump(0:)
    ok = .false.; loaded = .false.; playing = .false.
    nev = 0
    if (size(lump) >= 14 .and. size(lump) < 98304) then
      if (u8(lump, 0) == 77 .and. u8(lump, 1) == 84 .and. u8(lump, 2) == 104 .and. u8(lump, 3) == 100) then
        ok = load_midi(lump)
        loaded = ok
        return
      end if
    end if
    ok = load_mus(lump)
    loaded = ok
  end function

  logical function load_mus(lump) result(ok)
    integer(int8), intent(in) :: lump(0:)
    integer :: n, p, b, t, ch, c2, i, sc, k
    integer :: last(0:15)
    real(8) :: tm
    integer, allocatable :: score(:)
    ok = .false.
    n = size(lump)
    if (n < 16) return
    p = u8(lump, 6) + 256 * u8(lump, 7)
    if (p >= n) return
    sc = n - p
    allocate(score(0:sc-1))
    do i = 0, sc - 1
      score(i) = iand(int(lump(p + i)), 255)
    end do
    last = 127
    tm = 0.0d0; i = 0
    do
      if (i >= sc) then
        nev = 0; return
      end if
      b = score(i); i = i + 1
      t = iand(ishft(b, -4), 7); ch = iand(b, 15)
      select case (t)
      case (0)
        if (i >= sc) then; nev = 0; return; end if
        call add_ev(tm, 0, ch, iand(score(i), 127), 0); i = i + 1
      case (1)
        if (i >= sc) then; nev = 0; return; end if
        c2 = score(i); i = i + 1
        if (iand(c2, 128) /= 0) then
          if (i >= sc) then; nev = 0; return; end if
          last(ch) = iand(score(i), 127); i = i + 1
        end if
        call add_ev(tm, 1, ch, iand(c2, 127), last(ch))
      case (2)
        if (i >= sc) then; nev = 0; return; end if
        call add_ev(tm, 2, ch, score(i), 0); i = i + 1
      case (3)
        if (i >= sc) then; nev = 0; return; end if
        k = score(i); i = i + 1
        if (k < 10 .or. k > 14) then; nev = 0; return; end if
        if (k == 10 .or. k == 11) call add_ev(tm, 3, ch, 0, 0)
        if (k == 14) call add_ev(tm, 6, ch, 0, 0)
      case (4)
        if (i + 1 >= sc) then; nev = 0; return; end if
        k = score(i); c2 = score(i + 1); i = i + 2
        if (k > 9) then; nev = 0; return; end if
        if (k == 0) call add_ev(tm, 4, ch, iand(c2, 127), 0)
        if (k == 3) call add_ev(tm, 5, ch, min(127, c2), 0)
      case (6)
        call add_ev(tm, 8, 0, 0, 0)
        ok = .true.; return
      case default
        nev = 0; return
      end select
      if (iand(b, 128) /= 0) then
        k = 0
        do
          if (i >= sc) then; nev = 0; return; end if
          c2 = score(i); i = i + 1
          k = k * 128 + iand(c2, 127)
          if (iand(c2, 128) == 0) exit
        end do
        tm = tm + real(k, 8) * SYNTH_RATE / 140.0d0
      end if
    end do
  end function

  integer function be16(a, i)
    integer(int8), intent(in) :: a(0:)
    integer, intent(in) :: i
    be16 = 256 * u8(a, i) + u8(a, i + 1)
  end function

  !> standard MIDI file (format 0 or 1) -> events
  logical function load_midi(m) result(ok)
    integer(int8), intent(in) :: m(0:)
    integer :: n, ntr, div, pos, tr, tlen, tend, st, run, d, c, e, k, nraw, i, ch
    integer(int64) :: tick
    integer(int64), allocatable :: key(:)
    integer, allocatable :: rk(:), rc(:), ra(:), rb(:)
    integer(int64), allocatable :: rt(:)
    integer :: cap
    real(8) :: tm, tempo
    integer(int64) :: lastt
    ok = .false.
    n = size(m)
    ntr = be16(m, 10); div = be16(m, 12)
    if (div <= 0 .or. div >= 32768 .or. ntr < 1) return
    cap = 4096; nraw = 0
    allocate(rk(cap), rc(cap), ra(cap), rb(cap), rt(cap))
    pos = 8 + 6
    do tr = 1, ntr
      if (pos + 8 > n) exit
      tlen = ((u8(m, pos + 4) * 256 + u8(m, pos + 5)) * 256 + u8(m, pos + 6)) * 256 + u8(m, pos + 7)
      pos = pos + 8
      tend = min(n, pos + tlen)
      tick = 0; run = 0
      do while (pos < tend)
        d = 0
        do
          if (pos >= tend) exit
          c = u8(m, pos); pos = pos + 1
          d = d * 128 + iand(c, 127)
          if (iand(c, 128) == 0) exit
        end do
        tick = tick + d
        if (pos >= tend) exit
        st = u8(m, pos)
        if (st >= 128) then
          pos = pos + 1
          if (st < 240) run = st
        else
          st = run
        end if
        if (st == 255) then
          if (pos >= tend) exit
          e = u8(m, pos); pos = pos + 1
          k = 0
          do
            c = u8(m, pos); pos = pos + 1
            k = k * 128 + iand(c, 127)
            if (iand(c, 128) == 0) exit
          end do
          if (e == 81 .and. k >= 3) call raw(7, 0, u8(m, pos) * 65536 + u8(m, pos + 1) * 256 + u8(m, pos + 2), 0)
          pos = pos + k
          if (e == 47) exit
        else if (st == 240 .or. st == 247) then
          k = 0
          do
            c = u8(m, pos); pos = pos + 1
            k = k * 128 + iand(c, 127)
            if (iand(c, 128) == 0) exit
          end do
          pos = pos + k
        else if (st >= 128) then
          ch = iand(st, 15)
          select case (ishft(st, -4))
          case (8); call raw(0, ch, u8(m, pos), 0); pos = pos + 2
          case (9); call raw(merge(0, 1, u8(m, pos + 1) == 0), ch, u8(m, pos), u8(m, pos + 1)); pos = pos + 2
          case (10); pos = pos + 2
          case (11)
            c = u8(m, pos); k = u8(m, pos + 1); pos = pos + 2
            if (c == 7) call raw(5, ch, k, 0)
            if (c == 120 .or. c == 123) call raw(3, ch, 0, 0)
            if (c == 121) call raw(6, ch, 0, 0)
          case (12); call raw(4, ch, u8(m, pos), 0); pos = pos + 1
          case (13); pos = pos + 1
          case (14); call raw(2, ch, ishft(u8(m, pos) + 128 * u8(m, pos + 1), -6), 0); pos = pos + 2
          case default; pos = pos + 1
          end select
        else
          exit
        end if
      end do
      pos = tend
    end do
    if (nraw == 0) return
    ! sort by tick, stable
    allocate(key(nraw))
    do i = 1, nraw
      key(i) = rt(i) * 16777216_int64 + (i - 1)
    end do
    call heapsort(key, nraw)
    tm = 0.0d0; tempo = 500000.0d0; lastt = 0
    nev = 0
    do i = 1, nraw
      k = int(iand(key(i), 16777215_int64)) + 1
      tm = tm + real(rt(k) - lastt, 8) * tempo * 1.0d-6 / div * SYNTH_RATE
      lastt = rt(k)
      if (rk(k) == 7) then
        tempo = real(ra(k), 8)
        cycle
      end if
      ch = rc(k)
      if (ch == 9) then
        ch = 15
      else if (ch == 15) then
        ch = 9
      end if
      call add_ev(tm, rk(k), ch, ra(k), rb(k))
    end do
    call add_ev(tm + 0.3d0 * SYNTH_RATE, 8, 0, 0, 0)
    ok = .true.
  contains
    subroutine raw(kind, chn, a, b)
      integer, intent(in) :: kind, chn, a, b
      integer, allocatable :: t1(:)
      integer(int64), allocatable :: t2(:)
      if (nraw == cap) then
        allocate(t1(2 * cap)); t1(1:cap) = rk; call move_alloc(t1, rk)
        allocate(t1(2 * cap)); t1(1:cap) = rc; call move_alloc(t1, rc)
        allocate(t1(2 * cap)); t1(1:cap) = ra; call move_alloc(t1, ra)
        allocate(t1(2 * cap)); t1(1:cap) = rb; call move_alloc(t1, rb)
        allocate(t2(2 * cap)); t2(1:cap) = rt; call move_alloc(t2, rt)
        cap = 2 * cap
      end if
      nraw = nraw + 1
      rk(nraw) = kind; rc(nraw) = chn; ra(nraw) = a; rb(nraw) = b; rt(nraw) = tick
    end subroutine
  end function

  subroutine heapsort(a, n)
    integer(int64), intent(inout) :: a(:)
    integer, intent(in) :: n
    integer :: i, e
    integer(int64) :: t
    do i = n / 2, 1, -1
      call sift(a, i, n)
    end do
    do e = n, 2, -1
      t = a(1); a(1) = a(e); a(e) = t
      call sift(a, 1, e - 1)
    end do
  contains
    subroutine sift(a, lo, hi)
      integer(int64), intent(inout) :: a(:)
      integer, intent(in) :: lo, hi
      integer :: r, c
      integer(int64) :: v
      r = lo; v = a(lo)
      do
        c = 2 * r
        if (c > hi) exit
        if (c < hi) then
          if (a(c + 1) > a(c)) c = c + 1
        end if
        if (a(c) <= v) exit
        a(r) = a(c); r = c
      end do
      a(r) = v
    end subroutine
  end subroutine

  subroutine reset_channels()
    chinst = 0; chvol = 100; chbend = 128
  end subroutine

  subroutine all_off()
    integer :: i
    do i = 1, NVOICES
      voices(i)%active = .false.
    end do
  end subroutine

  subroutine synth_start(loop)
    logical, intent(in) :: loop
    if (.not. loaded) return
    call all_off()
    call reset_channels()
    evpos = 1; now = 0.0d0; base = 0.0d0; playing = .true.; looping = loop; paused = .false.
    chlast = 127
  end subroutine

  subroutine synth_stop()
    playing = .false.
    call all_off()
  end subroutine

  logical function synth_playing()
    synth_playing = playing
  end function

  subroutine synth_set_pause(on)
    logical, intent(in) :: on
    paused = on
  end subroutine

  !> music volume 0..127 (setting * 8); limits the channel volumes of notes started afterwards and sounding ones follow
  subroutine synth_set_volume(v)
    integer, intent(in) :: v
    integer :: i
    musvol = max(0, min(127, v))
    do i = 1, NVOICES
      if (voices(i)%active) call set_levels(voices(i))
    end do
  end subroutine

  subroutine set_levels(v)
    type(voice_t), intent(inout) :: v
    integer :: cv, lv
    cv = min(chvol(v%chan), musvol)
    lv = 63 - (MTAB(v%nv) * 2 * (MTAB(max(0, min(127, cv))) + 1)) / 512
    lv = max(0, min(63, lv))
    v%c%level = lv
    v%extra_mod_level = real(lv)
  end subroutine

  ! ------------------------------------------------------------------ voice setup from GENMIDI
  subroutine setup_op(o, base)
    type(op_t), intent(out) :: o
    integer, intent(in) :: base            ! offset of the 6 bytes (tremolo/mult, ad, sr, wave, ksl, level)
    integer :: a
    a = u8(genmidi, base)
    o%mult = MULT(iand(a, 15)); o%sust = iand(a, 32) /= 0
    a = u8(genmidi, base + 1); o%ar = ishft(a, -4); o%dr = iand(a, 15)
    a = u8(genmidi, base + 2); o%sl = ishft(a, -4); o%rr = iand(a, 15)
    o%wave = iand(u8(genmidi, base + 3), 3)
    o%level = iand(u8(genmidi, base + 5), 63)
    o%st = 1; o%att = 96.0; o%ph = 0.0
  end subroutine

  integer function pick_voice(avoid) result(k)
    integer, intent(in) :: avoid
    integer :: i, best
    best = huge(1); k = 0
    do i = 1, NVOICES
      if (i == avoid) cycle
      if (.not. voices(i)%active .and. voices(i)%stamp < best) then
        best = voices(i)%stamp; k = i
      end if
    end do
  end function

  integer function steal_voice() result(k)
    integer :: i, j, order(NVOICES), t
    ! sort by stamp ascending (longest used first)
    do i = 1, NVOICES; order(i) = i; end do
    do i = 2, NVOICES
      t = order(i); j = i - 1
      do while (j >= 1)
        if (voices(order(j))%stamp <= voices(t)%stamp) exit
        order(j + 1) = order(j); j = j - 1
      end do
      order(j + 1) = t
    end do
    k = order(1)
    do i = 2, NVOICES
      if (voices(order(i))%which == 2 .or. voices(order(i))%chan >= voices(k)%chan) k = order(i)
    end do
    voices(k)%active = .false.
  end function

  real function pitch_hz(note0, semis, bend, fixed, fine) result(hz)
    integer, intent(in) :: note0, semis, bend, fine
    logical, intent(in) :: fixed
    integer :: note, idx, oct, fnum
    note = note0
    if (.not. fixed) note = note + semis
    do while (note < 0); note = note + 12; end do
    do while (note > 95); note = note - 12; end do
    idx = 64 + 32 * note + (bend / 2 - 64) + fine
    if (idx < 0) idx = 0
    oct = 0
    if (idx >= 284) then
      oct = min(7, (idx - 284) / 384)
      idx = (idx - 284) - ((idx - 284) / 384) * 384 + 284
      if (oct == 7 .and. idx > 284 + 383) idx = 284 + 383
    end if
    fnum = nint(306.8 * 2.0**(real(idx) / 384.0))
    hz = real(fnum) * 49716.0 / 2.0**(20 - oct)
  end function

  subroutine start_voice(vi, chan, note, nv, inst, which)
    integer, intent(in) :: vi, chan, note, nv, inst, which
    integer :: base, props, vb, semis, fine, pnote
    logical :: fixed
    type(voice_t), pointer :: v
    v => voices(vi)
    base = 8 + inst * 36
    props = u8(genmidi, base) + 256 * u8(genmidi, base + 1)
    fixed = iand(props, 1) /= 0
    vb = base + 4 + (which - 1) * 16
    call setup_op(v%m, vb)
    call setup_op(v%c, vb + 7)
    v%fb = iand(ishft(u8(genmidi, vb + 6), -1), 7)
    v%conn = iand(u8(genmidi, vb + 6), 1) /= 0
    semis = u8(genmidi, vb + 14) + 256 * u8(genmidi, vb + 15)
    if (semis >= 32768) semis = semis - 65536
    fine = 0
    if (which == 2) fine = u8(genmidi, base + 2) / 2 - 64
    pnote = note
    if (chan == 15) pnote = 60
    if (fixed) pnote = u8(genmidi, base + 3)
    v%hz = pitch_hz(pnote, semis, chbend(chan), fixed, fine)
    v%chan = chan; v%note = note; v%which = which; v%nv = nv
    v%y1 = 0; v%y2 = 0
    stampctr = stampctr + 1; v%stamp = stampctr
    v%active = .true.
    call set_levels(v)
    if (v%conn .and. v%m%level /= 63) v%m%level = max(v%m%level, v%c%level)
  end subroutine

  subroutine note_on(chan, note, nv)
    integer, intent(in) :: chan, note, nv
    integer :: inst, vi, v2, props
    if (.not. have_genmidi) return
    if (nv == 0) then
      call note_off(chan, note); return
    end if
    if (chan == 15) then
      if (note < 35 .or. note > 81) return
      inst = 128 + (note - 35)
    else
      inst = chinst(chan)
    end if
    vi = pick_voice(0)
    if (vi == 0) vi = steal_voice()
    call start_voice(vi, chan, note, nv, inst, 1)
    props = u8(genmidi, 8 + inst * 36) + 256 * u8(genmidi, 9 + inst * 36)
    if (iand(props, 4) /= 0) then
      v2 = pick_voice(vi)
      if (v2 /= 0) call start_voice(v2, chan, note, nv, inst, 2)
    end if
  end subroutine

  subroutine note_off(chan, note)
    integer, intent(in) :: chan, note
    integer :: i
    do i = 1, NVOICES
      if (voices(i)%active .and. voices(i)%chan == chan .and. voices(i)%note == note) call release(voices(i))
    end do
  end subroutine

  subroutine release(v)
    type(voice_t), intent(inout) :: v
    if (v%m%st /= 0) v%m%st = 4
    if (v%c%st /= 0) v%c%st = 4
  end subroutine

  subroutine chan_notes_off(chan)
    integer, intent(in) :: chan
    integer :: i
    do i = 1, NVOICES
      if (voices(i)%active .and. voices(i)%chan == chan) call release(voices(i))
    end do
  end subroutine

  subroutine bend_chan(chan)
    integer, intent(in) :: chan
    integer :: i, base, vb, semis, fine, pnote, props, inst
    logical :: fixed
    do i = 1, NVOICES
      if (.not. voices(i)%active .or. voices(i)%chan /= chan) cycle
      inst = merge(128 + voices(i)%note - 35, chinst(chan), chan == 15)
      base = 8 + inst * 36
      props = u8(genmidi, base) + 256 * u8(genmidi, base + 1)
      fixed = iand(props, 1) /= 0
      vb = base + 4 + (voices(i)%which - 1) * 16
      semis = u8(genmidi, vb + 14) + 256 * u8(genmidi, vb + 15)
      if (semis >= 32768) semis = semis - 65536
      fine = 0
      if (voices(i)%which == 2) fine = u8(genmidi, base + 2) / 2 - 64
      pnote = voices(i)%note
      if (chan == 15) pnote = 60
      if (fixed) pnote = u8(genmidi, base + 3)
      voices(i)%hz = pitch_hz(pnote, semis, chbend(chan), fixed, fine)
    end do
  end subroutine

  ! ------------------------------------------------------------------ score playback
  !> handle one event
  subroutine do_event(e)
    type(ev_t), intent(in) :: e
    integer :: ch
    ch = e%chan
    select case (e%kind)
    case (0); call note_off(ch, e%a)
    case (1); call note_on(ch, e%a, e%b)
    case (2); chbend(ch) = e%a; call bend_chan(ch)
    case (3); call chan_notes_off(ch)
    case (4); chinst(ch) = e%a
    case (5); chvol(ch) = e%a
    case (6); chvol(ch) = 100; chbend(ch) = 128
    case (8)
      if (looping) then
        call reset_channels()
        call all_off()
        evpos = 0
        base = now + 0.005d0 * SYNTH_RATE
      else
        playing = .false.
      end if
    end select
  end subroutine

  ! ------------------------------------------------------------------ sample generation
  real function wavef(x, w)
    real, intent(in) :: x
    integer, intent(in) :: w
    real :: f, s
    f = x - floor(x)
    s = sin(TWOPI * f)
    select case (w)
    case (0); wavef = s
    case (1); wavef = max(s, 0.0)
    case (2); wavef = abs(s)
    case default; wavef = merge(abs(s), 0.0, f < 0.25 .or. (f >= 0.5 .and. f < 0.75))
    end select
  end function

  subroutine env_step(o)
    type(op_t), intent(inout) :: o
    real :: t_ms
    select case (o%st)
    case (1)
      if (o%ar == 0) return
      t_ms = 2826.0 / 2.0**(o%ar - 1)
      o%att = o%att - 96.0 / (t_ms * 0.001 * SYNTH_RATE)
      if (o%att <= 0.0 .or. o%ar >= 15) then
        o%att = 0.0; o%st = 2
      end if
    case (2)
      if (o%att >= real(o%sl) * 3.0 .and. o%sust) then
        o%st = 3
      else if (o%dr > 0) then
        t_ms = 39280.0 / 2.0**(o%dr - 1)
        o%att = o%att + 96.0 / (t_ms * 0.001 * SYNTH_RATE)
        if (o%att >= real(o%sl) * 3.0 .and. o%sust) then
          o%att = real(o%sl) * 3.0; o%st = 3
        end if
      end if
    case (4)
      if (o%rr > 0) then
        t_ms = 39280.0 / 2.0**(o%rr - 1)
        o%att = o%att + 96.0 / (t_ms * 0.001 * SYNTH_RATE)
      else
        o%att = o%att + 96.0 / (30.0 * SYNTH_RATE)
      end if
    end select
    if (o%att >= 96.0) then
      o%att = 96.0; o%st = 0
    end if
  end subroutine

  !> add n mono samples (about +-1 at the loudest) into buf(1:n); no output while not playing or paused
  subroutine synth_render(buf, n)
    real(real32), intent(inout) :: buf(:)
    integer, intent(in) :: n
    integer :: i, k, done
    real(8) :: tt
    if (.not. playing .or. paused) return
    done = 0
    do while (done < n)
      if (evpos >= 1 .and. evpos <= nev) then
        tt = evs(evpos)%t + base
        if (tt <= now) then
          evpos = evpos + 1
          call do_event(evs(evpos - 1))
          if (.not. playing) exit
          cycle
        end if
        k = int(min(real(n - done, 8), real(ceiling(tt - now), 8)))
        k = max(1, k)
      else if (evpos == 0) then
        ! restarting: wait for base
        k = int(min(real(n - done, 8), max(1.0d0, real(ceiling(base - now), 8))))
        if (now >= base) evpos = 1
      else
        playing = .false.; exit
      end if
      do i = 1, NVOICES
        if (voices(i)%active) call gen(voices(i), buf(done + 1:done + k), k)
      end do
      now = now + k
      done = done + k
    end do
  end subroutine

  subroutine gen(v, out, n)
    type(voice_t), intent(inout) :: v
    real(real32), intent(inout) :: out(:)
    integer, intent(in) :: n
    integer :: s
    real :: ym, ac, am, fbm, o, incm, incc, avg
    incm = v%hz * v%m%mult / SYNTH_RATE
    incc = v%hz * v%c%mult / SYNTH_RATE
    do s = 1, n
      call env_step(v%m); call env_step(v%c)
      if (v%c%st == 0) then
        v%active = .false.; return
      end if
      am = exp(-0.11513 * (v%m%att + 0.75 * real(v%m%level)))
      ac = exp(-0.11513 * (v%c%att + 0.75 * real(v%c%level)))
      avg = 0.5 * (v%y1 + v%y2)
      fbm = 0.0
      if (v%fb > 0) fbm = 2.0 * avg * 2.0**(v%fb - 7)
      ym = wavef(v%m%ph + fbm, v%m%wave) * am
      v%y2 = v%y1; v%y1 = ym
      v%m%ph = v%m%ph + incm; v%m%ph = v%m%ph - floor(v%m%ph)
      if (v%conn) then
        o = wavef(v%c%ph, v%c%wave) * ac + ym
      else
        o = wavef(v%c%ph + 2.0 * ym, v%c%wave) * ac
      end if
      v%c%ph = v%c%ph + incc; v%c%ph = v%c%ph - floor(v%c%ph)
      out(s) = out(s) + 0.22 * o
    end do
  end subroutine

end module m_synth
