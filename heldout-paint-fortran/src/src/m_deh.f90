! The patch inside the Freedoom files (chapter 15).
module m_deh
  use m_base
  use m_wad
  implicit none
  public
  integer, parameter :: NUMCHEAT = 16
  character(len=24), parameter :: ch_name(NUMCHEAT) = [character(len=24) :: 'change music', 'chainsaw', 'god mode', 'ammo & keys', 'ammo', &
    'no clipping 1', 'no clipping 2', 'invincibility', 'berserk', 'invisibility', 'radiation suit', 'auto-map', 'lite-amp goggles', &
    'behold menu', 'level warp', 'player position']
  integer, parameter :: CH_MUS = 1, CH_CHOP = 2, CH_GOD = 3, CH_KFA = 4, CH_FA = 5, CH_CLIP1 = 6, CH_CLIP2 = 7, CH_PW = 8, CH_HOLD = 14, CH_CLEV = 15, CH_POS = 16
  character(len=12) :: ch_seq(NUMCHEAT) = [character(len=12) :: 'idmus', 'idchoppers', 'iddqd', 'idkfa', 'idfa', 'idspispopd', 'idclip', &
    'idbeholdv', 'idbeholds', 'idbeholdi', 'idbeholdr', 'idbeholda', 'idbeholdl', 'idbehold', 'idclev', 'idmypos']
  integer :: ch_len(NUMCHEAT) = [5, 10, 5, 5, 4, 10, 6, 9, 9, 9, 9, 9, 9, 8, 6, 7]
  logical :: ch_dead(NUMCHEAT) = .false.
  character(len=12) :: map_seq = 'iddt'
  integer :: map_len = 4
  character(len=8), parameter :: bg_name(11) = [character(len=8) :: 'BGFLATE1', 'BGFLATE2', 'BGFLATE3', 'BGFLATE4', 'BGFLAT06', 'BGFLAT11', &
    'BGFLAT20', 'BGFLAT30', 'BGFLAT15', 'BGFLAT31', 'BGCASTCA']
  character(len=8) :: bg_val(11) = [character(len=8) :: 'FLOOR4_8', 'SFLR6_1', 'MFLR8_4', 'MFLR8_3', 'SLIME16', 'RROCK14', &
    'RROCK07', 'RROCK17', 'RROCK13', 'RROCK19', 'BOSSBACK']
contains
  subroutine apply_deh()
    integer(int8), pointer, contiguous :: b(:)
    character(len=:), allocatable :: s, line, name, val, w
    character(len=len(tx_text)), allocatable :: orig(:)
    integer, allocatable :: olen(:)
    integer :: p, n, e, block, num, i
    logical :: ext, ok, first
    if (parm('-nodeh') > 0) return
    if (findlump('FREEDOOM') < 0) return
    i = findlump('DEHACKED'); if (i < 0) return
    orig = tx_text; olen = tx_len
    b => ldata(i)
    allocate (character(len=size(b)) :: s); n = 0
    do i = 1, size(b)
      if (b(i) == 0) cycle
      if (b(i) == 13 .and. i < size(b)) then; if (b(i+1) == 10) cycle; end if
      n = n + 1; s(n:n) = achar(iand(int(b(i)), 255))
    end do
    p = 1; block = 0; num = -1; ext = .false.; first = .true.
    do while (p <= n)
      line = nextline()
      if (first) then
        first = .false.
        if (line /= 'Patch File for DeHackEd v3.0' .and. line /= 'Patch File for DeHackEd v2.3') return
        cycle
      end if
      line = trimws(line)
      if (len(line) == 0) then; block = 0; cycle; end if
      if (line(1:1) == '#') then
        if (index(line, '*allow-extended-strings*') > 0) ext = .true.
        cycle
      end if
      if (block == 0) then
        e = scan(line, ' '//achar(9)); w = line; if (e > 0) w = line(1:e-1)
        select case (lower(w))
        case ('frame')
          block = 1; num = -1
          if (w == 'Frame' .and. e > 0) then
            val = trimws(line(e:)); if (len(val) > 0) then; if (scan(val(1:1), '+-0123456789') > 0) num = atoi(val); end if
          end if
          if (num > 966) num = -1
        case ('[strings]'); if (ext) block = 2
        case ('cheat'); block = 3
        case ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer'); block = 9
        end select
        cycle
      end if
      e = index(line, '='); if (e == 0) cycle
      name = trimws(line(1:e-1)); val = trimws(line(e+1:))
      select case (block)
      case (1); if (num >= 0) then; call frame(ok); if (.not. ok) return; end if
      case (2); call strings()
      case (3); if (parm('-nocheats') == 0) call cheat()
      end select
    end do
  contains
    function nextline() result(r)
      character(len=:), allocatable :: r
      integer :: k
      logical :: skip
      allocate (character(len=0) :: r); k = p; skip = .false.
      do while (p <= n)
        if (s(p:p) == achar(10)) exit
        if (block == 2 .and. s(p:p) == '\') then
          r = r//s(k:p-1)
          if (p == n) then; p = p + 1; k = p; exit; end if
          if (s(p+1:p+1) == achar(10)) then
            p = p + 2
            do while (p <= n)
              if (scan(s(p:p), ' '//achar(9)) == 0) exit
              p = p + 1
            end do
          else if (s(p+1:p+1) == 'n') then
            r = r//achar(10); p = p + 2
          else
            r = r//s(p+1:p+1); p = p + 2
          end if
          k = p; cycle
        end if
        p = p + 1
      end do
      if (p > k) r = r//s(k:p-1)
      p = p + 1
    end function nextline
    function trimws(t) result(r)
      character(len=*), intent(in) :: t
      character(len=:), allocatable :: r
      integer :: a, z
      a = 1; z = len(t)
      do while (a <= z); if (iachar(t(a:a)) > 32) exit; a = a + 1; end do
      do while (z >= a); if (iachar(t(z:z)) > 32) exit; z = z - 1; end do
      r = t(a:z)
    end function trimws
    subroutine frame(good)
      logical, intent(out) :: good
      integer :: v
      good = .true.; v = atoi(val)
      if (num == 966) then
        select case (lower(name))
        case ('duration'); wp_ammo(0) = v
        case ('codep frame'); wp_up(0) = v
        case ('next frame'); wp_down(0) = v
        case ('unknown 1'); wp_ready(0) = v
        case ('unknown 2'); wp_atk(0) = v
        case default; good = .false.
        end select
        return
      end if
      select case (lower(name))
      case ('sprite number'); st_sprite(num) = v
      case ('sprite subnumber'); st_frame(num) = v
      case ('duration'); st_tics(num) = v
      case ('next frame'); st_next(num) = v
      case ('unknown 1'); st_m1(num) = v
      case ('unknown 2'); st_m2(num) = v
      end select
    end subroutine frame
    subroutine strings()
      integer :: j, k, m
      character(len=:), allocatable :: v
      do j = 1, 11
        if (name(1:min(8, len(name))) == bg_name(j) .and. (j < 11 .or. name == 'BGCASTCALL')) then; bg_val(j) = upper(val(1:min(8, len(val)))); return; end if
      end do
      do j = 1, NUMTX
        if (tx_patch(j) == '' .or. tx_patch(j) /= name) cycle
        if (tx_key(j) == 'startup CD-ROM') cycle
        v = val
        if (tx_key(j) == 'ask quicksave' .or. tx_key(j) == 'ask quickload') then
          m = 0; k = 1
          do while (k <= len(v))
            if (v(k:k) == '%') then
              if (k == len(v)) return
              if (v(k+1:k+1) == '%') then; k = k + 2; cycle; end if
              if (v(k+1:k+1) /= 's') return
              m = m + 1; if (m > 1) return
            end if
            k = k + 1
          end do
        end if
        do k = 1, NUMTX
          if (olen(k) /= olen(j)) cycle
          if (orig(k) /= orig(j) .or. tx_key(k) == 'empty slot' .or. tx_key(k)(1:min(10, len(tx_key))) == 'chat macro') cycle
          tx_text(k) = v; tx_len(k) = min(len(v), len(tx_text))
        end do
      end do
    end subroutine strings
    subroutine cheat()
      integer :: j, k, l
      character(len=:), allocatable :: v
      v = val
      do j = 1, len(v); if (iachar(v(j:j)) == 255) then; v = v(1:j-1); exit; end if; end do
      if (lower(name) == 'map cheat') then
        l = min(len(v), 4); map_seq = v(1:l); map_len = l; return
      end if
      do k = 1, NUMCHEAT
        if (lower(name) /= ch_name(k)) cycle
        l = min(len(v), ch_len(k))
        if ((k == CH_MUS .or. k == CH_CLEV) .and. l < ch_len(k)) ch_dead(k) = .true.
        ch_seq(k) = v(1:l); ch_len(k) = l
      end do
    end subroutine cheat
  end subroutine apply_deh
end module m_deh
