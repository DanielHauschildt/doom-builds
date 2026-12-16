! The patch inside a game file (chapter 15), and the key sequences of the cheats that it can change.
module dehacked
  use state
  use wad
  implicit none
  private
  public :: apply_dehacked, apply_patch_text, cheat_t, cheats, finale_bg, cht_mus, cht_choppers, cht_god, cht_ammokeys, &
    cht_ammo, cht_noclip1, cht_noclip2, cht_behold, cht_beholdmenu, cht_clev, cht_mypos, cht_map, numcheats

  type cheat_t
    character(len=12) :: seq = ' '
    integer :: len = 0, params = 0
    logical :: works = .true.
    integer :: progress = 0, got = 0
    character(len=2) :: param = ' '
    character(len=16) :: name = ' '
  end type
  integer, parameter :: cht_mus = 1, cht_choppers = 2, cht_god = 3, cht_ammokeys = 4, cht_ammo = 5, cht_noclip1 = 6, &
    cht_noclip2 = 7, cht_behold = 8, cht_beholdmenu = 14, cht_clev = 15, cht_mypos = 16, cht_map = 17, numcheats = 17
  type(cheat_t), save :: cheats(numcheats) = [ &
    cheat_t('idmus', 5, 2, name='change music'), cheat_t('idchoppers', 10, name='chainsaw'), &
    cheat_t('iddqd', 5, name='god mode'), cheat_t('idkfa', 5, name='ammo & keys'), cheat_t('idfa', 4, name='ammo'), &
    cheat_t('idspispopd', 10, name='no clipping 1'), cheat_t('idclip', 6, name='no clipping 2'), &
    cheat_t('idbeholdv', 9, name='invincibility'), cheat_t('idbeholds', 9, name='berserk'), &
    cheat_t('idbeholdi', 9, name='invisibility'), cheat_t('idbeholdr', 9, name='radiation suit'), &
    cheat_t('idbeholda', 9, name='auto-map'), cheat_t('idbeholdl', 9, name='lite-amp goggles'), &
    cheat_t('idbehold', 8, name='behold menu'), cheat_t('idclev', 6, 2, name='level warp'), &
    cheat_t('idmypos', 7, name='player position'), cheat_t('iddt', 4, name='map cheat')]

  ! Backgrounds of the finale: after episodes 1 to 4, MAP06, 11, 20, 30, 15, 31, and the cast
  character(len=8), save :: finale_bg(11) = ['FLOOR4_8', 'SFLR6_1 ', 'MFLR8_4 ', 'MFLR8_3 ', 'SLIME16 ', 'RROCK14 ', &
    'RROCK07 ', 'RROCK17 ', 'RROCK13 ', 'RROCK19 ', 'BOSSBACK']
  character(len=10), parameter :: bgnames(11) = ['BGFLATE1  ', 'BGFLATE2  ', 'BGFLATE3  ', 'BGFLATE4  ', 'BGFLAT06  ', &
    'BGFLAT11  ', 'BGFLAT20  ', 'BGFLAT30  ', 'BGFLAT15  ', 'BGFLAT31  ', 'BGCASTCALL']
  character, parameter :: lf = achar(10), cr = achar(13), tab = achar(9)

contains

  subroutine apply_dehacked()
    integer(b1), pointer, contiguous :: b(:)
    character(len=:), allocatable :: t
    integer :: l, i
    if (has_parm('-nodeh')) return
    if (find_lump('FREEDOOM') < 0) return
    l = find_lump('DEHACKED')
    if (l < 0) return
    b => lump_data(l)
    allocate (character(len=size(b)) :: t)
    do i = 1, size(b)
      t(i:i) = achar(u8(b, i))
    end do
    call apply_patch_text(t)
  end subroutine

  subroutine apply_patch_text(t)
    character(len=*), intent(in) :: t
    integer, parameter :: b_none = 0, b_frame = 1, b_strings = 2, b_cheat = 3, b_other = 4
    integer :: pos, block, frame, e
    logical :: ok, extended, eof
    character(len=:), allocatable :: line, w, name, val
    pos = 1
    extended = .false.
    block = b_none
    frame = -1
    call next_line(.false., line, eof)
    if (eof) return
    if (line /= 'Patch File for DeHackEd v3.0' .and. line /= 'Patch File for DeHackEd v2.3') return
    do
      call next_line(block == b_strings, line, eof)
      if (eof) return
      line = skip_white(line)
      if (len(line) == 0) then
        block = b_none
        cycle
      end if
      if (line(1:1) == '#') then
        if (index(line, '*allow-extended-strings*') > 0) extended = .true.
        cycle
      end if
      if (block == b_none) then
        w = first_word(line)
        select case (lower(w))
        case ('frame')
          block = b_frame
          frame = -1
          if (w == 'Frame') then
            val = skip_white(line(6:))
            if (len(val) > 0) then
              if (val(1:1) >= '0' .and. val(1:1) <= '9') frame = atoi(val)
            end if
            if (frame < 0 .or. frame > 966) frame = -1
          end if
        case ('[strings]')
          if (extended) block = b_strings
        case ('cheat'); block = b_cheat
        case ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'); block = b_other
        end select
        cycle
      end if
      e = index(line, '=')
      if (e == 0) cycle
      name = trim_white(line(1:e-1))
      val = trim_white(line(e+1:))
      ok = .true.
      select case (block)
      case (b_frame); if (frame >= 0) call frame_line(frame, lower(name), atoi(val), ok)
      case (b_strings); call text_line(name, val)
      case (b_cheat); call cheat_line(lower(name), val)
      end select
      if (.not. ok) then
        write (error_unit, '(a)') 'Error in the DEHACKED lump: frame 966, ' // name
        return
      end if
    end do

  contains

    ! The next line without its end. Inside a text block backslashes have a meaning
    subroutine next_line(escapes, s, ended)
      logical, intent(in) :: escapes
      character(len=:), allocatable, intent(out) :: s
      logical, intent(out) :: ended
      character(len=len(t)) :: buf
      integer :: n
      character :: c
      n = 0
      ended = pos > len(t)
      do while (pos <= len(t))
        c = t(pos:pos)
        pos = pos + 1
        if (c == achar(0)) cycle
        if (c == cr .and. pos <= len(t)) then
          if (t(pos:pos) == lf) cycle
        end if
        if (c == lf) exit
        if (escapes .and. c == '\') then
          if (pos > len(t)) exit
          c = t(pos:pos)
          if (c == cr .and. pos < len(t)) then
            if (t(pos+1:pos+1) == lf) then
              pos = pos + 1
              c = lf
            end if
          end if
          pos = pos + 1
          if (c == lf) then
            do while (pos <= len(t))
              if (.not. (iswhite(t(pos:pos)) .and. t(pos:pos) /= lf)) exit
              pos = pos + 1
            end do
            cycle
          end if
          if (c == 'n') c = lf
        end if
        n = n + 1
        buf(n:n) = c
      end do
      s = buf(1:n)
    end subroutine
  end subroutine

  pure logical function iswhite(c)
    character, intent(in) :: c
    iswhite = c == ' ' .or. (iachar(c) >= 9 .and. iachar(c) <= 13)
  end function

  pure function skip_white(a) result(s)
    character(len=*), intent(in) :: a
    character(len=:), allocatable :: s
    integer :: i
    do i = 1, len(a)
      if (.not. iswhite(a(i:i))) exit
    end do
    s = a(i:)
  end function

  pure function trim_white(a) result(s)
    character(len=*), intent(in) :: a
    character(len=:), allocatable :: s
    integer :: i
    s = skip_white(a)
    do i = len(s), 1, -1
      if (.not. iswhite(s(i:i))) exit
    end do
    s = s(1:i)
  end function

  pure function first_word(a) result(s)
    character(len=*), intent(in) :: a
    character(len=:), allocatable :: s
    integer :: i
    do i = 1, len(a)
      if (iswhite(a(i:i))) exit
    end do
    s = a(1:i-1)
  end function

  subroutine frame_line(n, name, v, ok)
    integer, intent(in) :: n, v
    character(len=*), intent(in) :: name
    logical, intent(inout) :: ok
    if (n == 966) then
      select case (name)
      case ('duration'); wi_ammo(0) = v
      case ('codep frame'); wi_up(0) = v
      case ('next frame'); wi_down(0) = v
      case ('unknown 1'); wi_ready(0) = v
      case ('unknown 2'); wi_atk(0) = v
      case default; ok = .false.
      end select
      return
    end if
    select case (name)
    case ('sprite number'); st_sprite(n) = v
    case ('sprite subnumber'); st_frame(n) = v
    case ('duration'); st_tics(n) = v
    case ('next frame'); st_next(n) = v
    case ('unknown 1'); st_misc1(n) = v
    case ('unknown 2'); st_misc2(n) = v
    end select
  end subroutine

  subroutine text_line(name, val)
    character(len=*), intent(in) :: name, val
    integer :: i, k, p, marks
    character(len=:), allocatable :: old, v
    logical, save :: changed(0:numtexts-1) = .false.
    logical, save :: first = .true.
    character(len=textmax), allocatable, save :: orig(:)
    integer, save :: origlen(0:numtexts-1)
    if (first) then
      allocate (orig(0:numtexts-1))
      orig = tx_text
      origlen = tx_len
      first = .false.
    end if
    do i = 1, size(bgnames)
      if (name == bgnames(i)) then
        finale_bg(i) = upper(val)
        return
      end if
    end do
    if (name == 'EMPTYSTRING' .or. index(name, 'HUSTR_CHATMACRO') == 1 .or. len(name) == 0) return
    do i = 0, numtexts - 1
      if (tx_patch(i) == name) exit
    end do
    if (i >= numtexts) return
    if (tx_key(i) == 'startup CD-ROM') return
    if (tx_key(i) == 'ask quicksave' .or. tx_key(i) == 'ask quickload') then
      marks = 0
      p = 1
      do while (p <= len(val))
        if (val(p:p) == '%') then
          if (p == len(val)) return
          if (val(p+1:p+1) == '%') then
            p = p + 1
          else if (val(p+1:p+1) == 's') then
            marks = marks + 1
          else
            return
          end if
        end if
        p = p + 1
      end do
      if (marks > 1) return
    end if
    v = val
    if (len(v) > textmax) v = v(1:textmax)
    old = orig(i)(1:origlen(i))
    do k = 0, numtexts - 1
      if (k /= i) then
        if (changed(k) .or. origlen(k) /= len(old)) cycle
        if (orig(k)(1:origlen(k)) /= old) cycle
        if (tx_key(k) == 'startup CD-ROM' .or. tx_patch(k) == 'EMPTYSTRING' .or. index(tx_patch(k), 'HUSTR_CHATMACRO') == 1) cycle
      end if
      tx_text(k) = v
      tx_len(k) = len(v)
    end do
    changed(i) = .true.
  end subroutine

  subroutine cheat_line(name, val)
    character(len=*), intent(in) :: name, val
    integer :: i, n, p
    if (has_parm('-nocheats')) return
    do i = 1, numcheats
      if (cheats(i)%name == name) exit
    end do
    if (i > numcheats) return
    n = min(len(val), cheats(i)%len)
    p = index(val(1:n), achar(255))
    if (p > 0) n = p - 1
    if (cheats(i)%params > 0 .and. n < cheats(i)%len) cheats(i)%works = .false.
    cheats(i)%seq = val(1:n)
    cheats(i)%len = n
  end subroutine
end module dehacked
