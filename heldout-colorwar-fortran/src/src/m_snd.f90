! Which sound plays, how loud and where (chapter 11 §1-§4), and the mixer (§6).
module m_snd
  use m_world
  use m_wad
  implicit none
  public
  integer, parameter :: SRC_NONE = 0, SRC_MOBJ = 1, SRC_SEC = 2, SRC_BTN = 3
  type chan_t
    integer :: sfx = 0, kind = 0, id = 0, vol = 0, sep = 128
    integer(int64) :: pos = 0                              ! 48.16 position in the sample
    integer :: len = 0, step = 65536
    integer(int8), pointer, contiguous :: s(:) => null()
    logical :: on = .false.
    integer :: endtic = 0
  end type chan_t
  integer, parameter :: MAXCH = 64
  type(chan_t) :: ch(0:MAXCH-1)
  integer :: nch = 8, sfxvol = 8, musvol = 8
  logical :: mixing = .false., pitchshift = .false.
  integer :: sndtime = 0                                   ! tics of sound output, so that sounds end without a mixer
contains
  subroutine stopch(c)
    integer, intent(in) :: c
    ch(c)%on = .false.; ch(c)%sfx = 0
  end subroutine stopch
  logical function audible(kind, id, vol, sep)
    integer, intent(in) :: kind, id
    integer, intent(inout) :: vol, sep
    integer :: x, y, d, ang, n, v
    v = sfxvol*8
    call srcpos(kind, id, x, y)
    associate (l => mo(pl(lplayer)%mo))
      d = adist(l%x - x, l%y - y)
      audible = .false.
      if (gmap /= 8 .and. d > 1200*FU) return
      ang = pt2ang(l%x, l%y, x, y)
      if (ugt(ang, l%angle)) then; ang = ang - l%angle; else; ang = ang + (-1 - l%angle); end if
      sep = 128 - shifta(fmul(96*FU, fsin(ang)), 16)
      if (d < 200*FU) then
        vol = v
      else if (gmap == 8) then
        if (d > 1200*FU) d = 1200*FU
        n = shifta(1200*FU - d, 16); vol = 15 + ((v - 15)*n)/1000
      else
        n = shifta(1200*FU - d, 16); vol = (v*n)/1000
      end if
    end associate
    audible = vol > 0
  end function audible
  subroutine srcpos(kind, id, x, y)
    integer, intent(in) :: kind, id
    integer, intent(out) :: x, y
    x = 0; y = 0
    select case (kind)
    case (SRC_MOBJ); x = mo(id)%x; y = mo(id)%y
    case (SRC_SEC); x = sc(id)%sox; y = sc(id)%soy
    case (SRC_BTN); if (id < MAXBTN) x = btn_time(id+1)
    end select
  end subroutine srcpos
  subroutine startsnd(kind, id, sfx)
    integer, intent(in) :: kind, id, sfx
    integer :: vol, sep, c, s, pitch, r
    if (sfx < 1 .or. sfx >= NUMSFX + 1) call fatal('Bad sfx #: '//itoa(sfx))
    s = sfx; vol = sfxvol*8; pitch = 128
    if (s < NUMSFX) then
      if (sfx_link(s) /= 0) then
        vol = vol + sfx_volch(s); if (vol < 1) return
        vol = min(vol, sfxvol*8)
      end if
    end if
    sep = 128
    if (.not. (kind == SRC_NONE .or. (kind == SRC_MOBJ .and. id == pl(lplayer)%mo) .or. (kind == SRC_MOBJ .and. id == 0))) then
      if (pl(lplayer)%mo == 0) return
      if (.not. audible(kind, id, vol, sep)) return
      if (kind == SRC_MOBJ) then
        if (mo(id)%x == mo(pl(lplayer)%mo)%x .and. mo(id)%y == mo(pl(lplayer)%mo)%y) sep = 128
      end if
    end if
    if (s >= SFX_sawup .and. s <= SFX_sawhit) then
      r = m_rnd(); pitch = pitch + 8 - iand(r, 15)
    else if (s /= SFX_itemup .and. s /= SFX_tink) then
      r = m_rnd(); pitch = pitch + 16 - iand(r, 31)
    end if
    if (.not. pitchshift) pitch = 128
    pitch = max(0, min(255, pitch))
    do c = 0, nch-1
      if (ch(c)%on .and. ch(c)%kind == kind .and. ch(c)%id == id) then; call stopch(c); exit; end if
    end do
    do c = 0, nch-1
      if (.not. ch(c)%on) exit
    end do
    if (c == nch) then
      do c = 0, nch-1
        if (sfx_prio(ch(c)%sfx) >= sfx_prio(min(s, NUMSFX-1))) exit
      end do
      if (c == nch) return
      call stopch(c)
    end if
    ch(c)%on = .true.; ch(c)%sfx = min(s, NUMSFX-1); ch(c)%kind = kind; ch(c)%id = id; ch(c)%vol = vol; ch(c)%sep = sep; ch(c)%pos = 0
    call loadsfx(ch(c), s, pitch)
  end subroutine startsnd
  subroutine loadsfx(c, s0, pitch)
    type(chan_t), intent(inout) :: c
    integer, intent(in) :: s0, pitch
    integer(int8), pointer, contiguous :: b(:)
    integer :: n, l, rate, s
    s = s0; c%len = 0; c%step = 65536; c%endtic = sndtime
    if (s >= NUMSFX) return
    if (sfx_link(s) /= 0) s = sfx_link(s)
    l = findlump('ds'//sfx_name(s)(1:6))
    if (l < 0) then
      if (mixing) call fatal('W_GetNumForName: ds'//trim(sfx_name(s))//' not found!')
      return
    end if
    b => ldata(l)
    if (size(b) < 8) return
    n = i32(b, 5)
    if (i16(b, 1) /= 3 .or. n > size(b) - 8 .or. n <= 48) return
    rate = iand(i16(b, 3), 65535)
    c%s => b(25:8+n-16); c%len = n - 32
    c%step = int(rate*65536_int64/11025)
    if (pitch /= 128) c%step = int(c%step*128_int64/max(1, 256 - pitch))
    c%endtic = sndtime + int((c%len*65536_int64/max(c%step, 1) + 314)/315)
  end subroutine loadsfx
  subroutine stopsrc(kind, id)
    integer, intent(in) :: kind, id
    integer :: c
    do c = 0, nch-1
      if (ch(c)%on .and. ch(c)%kind == kind .and. ch(c)%id == id) then; call stopch(c); return; end if
    end do
  end subroutine stopsrc
  subroutine stopall()
    integer :: c
    do c = 0, MAXCH-1; call stopch(c); end do
  end subroutine stopall
  subroutine updsounds()                                   ! once per picture, §4
    integer :: c, vol, sep
    do c = 0, nch-1
      if (.not. ch(c)%on) cycle
      if (sndtime >= ch(c)%endtic) then; call stopch(c); cycle; end if
      if (ch(c)%kind == SRC_NONE .or. (ch(c)%kind == SRC_MOBJ .and. (ch(c)%id == pl(lplayer)%mo .or. ch(c)%id == 0)) .or. pl(lplayer)%mo == 0) cycle
      vol = ch(c)%vol; sep = ch(c)%sep
      if (audible(ch(c)%kind, ch(c)%id, vol, sep)) then
        ch(c)%vol = vol; ch(c)%sep = sep
      else
        call stopch(c)
      end if
    end do
  end subroutine updsounds
  subroutine mix(buf, n)                                   ! n sample frames of 11025 Hz stereo
    integer, intent(in) :: n
    integer(int16), intent(out) :: buf(2, n)
    integer :: acc(2, n), c, i, l, r, p, v, f, a, b
    acc = 0
    do c = 0, min(nch, 16)-1
      if (.not. ch(c)%on .or. ch(c)%len <= 0) cycle
      l = (254 - ch(c)%sep)*ch(c)%vol/127; r = ch(c)%sep*ch(c)%vol/127
      do i = 1, n
        p = int(shiftr(ch(c)%pos, 16))
        if (p >= ch(c)%len) exit
        f = int(iand(ch(c)%pos, 65535_int64)); a = u8(ch(c)%s(p+1)) - 128; b = a
        if (p + 1 < ch(c)%len) b = u8(ch(c)%s(p+2)) - 128
        v = a*256 + shifta((b - a)*f, 8)
        acc(1, i) = acc(1, i) + v*l/255; acc(2, i) = acc(2, i) + v*r/255
        ch(c)%pos = ch(c)%pos + ch(c)%step
      end do
    end do
    do i = 1, n
      buf(1, i) = int(max(-32768, min(32767, acc(1, i))), int16); buf(2, i) = int(max(-32768, min(32767, acc(2, i))), int16)
    end do
  end subroutine mix
  ! short forms
  subroutine snd_mo(m, sfx)
    integer, intent(in) :: m, sfx
    call startsnd(SRC_MOBJ, m, sfx)
  end subroutine snd_mo
  subroutine snd_sec(s, sfx)
    integer, intent(in) :: s, sfx
    call startsnd(SRC_SEC, s, sfx)
  end subroutine snd_sec
  subroutine snd_none(sfx)
    integer, intent(in) :: sfx
    call startsnd(SRC_NONE, 0, sfx)
  end subroutine snd_none
end module m_snd
