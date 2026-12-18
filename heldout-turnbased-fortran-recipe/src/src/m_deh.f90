! Chapter 16 sec. 16.2: game, edition and version of the game file; chapter 15: DEHACKED patches.
module m_deh
  use iso_fortran_env, only: int8, int32, int64
  use m_defs
  use m_wad
  implicit none
  private
  public :: d_check_added_files, d_identify, d_apply_version_patches, deh_apply_text, version_name

  character(len=8), parameter :: version_names(11) = [character(len=8) :: '1.2', '1.5', '1.666', '1.7', '1.8', '1.9', &
                                                      'hacx', 'ultimate', 'final', 'final2', 'chex']

contains

  function version_name(v) result(s)
    integer(int32), intent(in) :: v
    character(len=:), allocatable :: s
    if (v >= 1 .and. v <= 11) then
      s = trim(version_names(v))
    else
      s = '?'
    end if
  end function version_name

  !> 16.2.1 - 16.2.3. Call after the IWAD (and only it) is in the lump list.
  !> gameversion_opt: value of -gameversion ('' if none); pack_opt: value of -pack ('' if none).
  subroutine d_identify(iwadpath, gameversion_opt, pack_opt)
    character(len=*), intent(in) :: iwadpath, gameversion_opt, pack_opt
    character(len=:), allocatable :: base
    integer(int32) :: slash, i, l, m1, e1, b
    character(len=8) :: nm
    logical :: found

    ! 16.2.1 game by file name
    slash = index(iwadpath, '/', back=.true.)
    base = lower(trim(iwadpath(slash+1:)))
    select case (base)
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad')
      gamemission = GAME_DOOM2
    case ('plutonia.wad')
      gamemission = GAME_PLUTONIA
    case ('tnt.wad')
      gamemission = GAME_TNT
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad')
      gamemission = GAME_DOOM
    case ('chex.wad')
      gamemission = GAME_CHEX
    case ('hacx.wad')
      gamemission = GAME_HACX
    case default
      found = .false.
      do l = 0, numlumps - 1
        if (lumpinfo(l)%name == 'MAP01') then
          gamemission = GAME_DOOM2; found = .true.; exit
        else if (lumpinfo(l)%name == 'E1M1') then
          gamemission = GAME_DOOM; found = .true.; exit
        end if
      end do
      if (.not. found) call i_error('Unknown or invalid IWAD file.')
    end select

    ! 16.2.2 edition
    if (gamemission == GAME_DOOM .or. gamemission == GAME_CHEX) then
      e1 = w_checknumforname('E4M1')
      m1 = w_checknumforname('E3M1')
      if (e1 > 0) then
        gamemode = GM_RETAIL
      else if (m1 > 0) then
        gamemode = GM_REGISTERED
      else
        gamemode = GM_SHAREWARE
      end if
    else
      gamemode = GM_COMMERCIAL
      if (len_trim(pack_opt) > 0) then
        select case (lower(trim(pack_opt)))
        case ('doom2')
          gamemission = GAME_DOOM2
        case ('tnt')
          gamemission = GAME_TNT
        case ('plutonia')
          gamemission = GAME_PLUTONIA
        case default
          call i_error('Unknown mission pack name: ' // trim(pack_opt))
        end select
      end if
    end if

    ! 16.2.3 version
    if (len_trim(gameversion_opt) > 0) then
      gameversion = 0
      do i = 1, 11
        if (trim(gameversion_opt) == trim(version_names(i))) gameversion = i
      end do
      if (gameversion == 0) then
        write (0, '(a)') 'Supported game versions:'
        do i = 1, 11
          write (0, '(a)') '  ' // trim(version_names(i))
        end do
        call i_error('Unknown game version ''' // trim(gameversion_opt) // '''')
      end if
    else if (gamemission == GAME_CHEX) then
      gameversion = GV_CHEX
    else if (gamemission == GAME_HACX) then
      gameversion = GV_HACX
    else if (gamemode == GM_SHAREWARE .or. gamemode == GM_REGISTERED .or. gamemission == GAME_DOOM2) then
      gameversion = GV_1_9
      do i = 1, 3
        nm = 'DEMO' // achar(48 + i)
        l = w_checknumforname(nm)
        if (l <= 0) cycle          ! missing, or the very first lump
        if (lumpinfo(l)%size < 1) cycle
        b = rd_u8(w_lump(l), 0)
        select case (b)
        case (0:4)
          gameversion = GV_1_2; exit
        case (106)
          gameversion = GV_1_666; exit
        case (107)
          gameversion = GV_1_7; exit
        case (108)
          gameversion = GV_1_8; exit
        case (109)
          gameversion = GV_1_9; exit
        end select
      end do
    else if (gamemission == GAME_DOOM .and. gamemode == GM_RETAIL) then
      gameversion = GV_ULTIMATE
    else if (gamemission == GAME_TNT .or. gamemission == GAME_PLUTONIA) then
      gameversion = GV_FINAL
    end if

    ! afterwards
    if (gameversion == GV_1_2 .and. deathmatch == 2) deathmatch = 1
    if (gameversion < GV_ULTIMATE .and. gamemode == GM_RETAIL) gamemode = GM_REGISTERED
    if (gameversion < GV_FINAL .and. (gamemission == GAME_TNT .or. gamemission == GAME_PLUTONIA)) gamemission = GAME_DOOM2
  end subroutine d_identify

  !> 16.2.4: patches that belong to the version (unless -nodeh)
  subroutine d_apply_version_patches(iwadpath)
    character(len=*), intent(in) :: iwadpath
    integer(int32) :: l
    if (nodeh) return
    if (w_checknumforname('FREEDOOM') >= 0) then
      l = w_checknumforname('DEHACKED')
      if (l >= 0) call deh_apply_text(w_lump(l))
    end if
    if (gamemission == GAME_HACX) then
      l = w_checknumforname('DEHACKED')
      if (l >= 0) call deh_apply_text(w_lump(l))
    end if
    if (gameversion == GV_CHEX) call apply_file('chex.deh')
    if (gameversion == GV_1_2) call apply_file('doom12.deh')
  contains
    subroutine apply_file(name)
      character(len=*), intent(in) :: name
      integer(int8), allocatable :: buf(:)
      logical :: ok
      integer :: slash
      slash = index(iwadpath, '/', back=.true.)
      call w_read_file(iwadpath(1:slash) // name, buf, ok)
      if (.not. ok) call w_read_file(name, buf, ok)
      if (.not. ok) call i_error('Could not find the patch file ' // name // ' that this version needs')
      call deh_apply_text(buf)
    end subroutine apply_file
  end subroutine d_apply_version_patches

  !> 01 sec. 1.4: refuse added files for shareware, and for a registered file without the registered lumps
  subroutine d_check_added_files()
    character(len=8), parameter :: need(23) = [character(len=8) :: 'E2M1', 'E2M2', 'E2M3', 'E2M4', 'E2M5', 'E2M6', &
        'E2M7', 'E2M8', 'E2M9', 'E3M1', 'E3M3', 'E3M4', 'E3M5', 'E3M6', 'E3M7', 'E3M8', 'E3M9', 'DPHOOF', 'BFGGA0', &
        'HEADA1', 'CYBRA1', 'SPIDA1D1', 'E2M1']
    integer :: i
    if (.not. modifiedgame) return
    if (gamemode == GM_SHAREWARE) call i_error('You cannot -file with the shareware version. Register!')
    if (gamemode == GM_REGISTERED) then
      do i = 1, size(need)
        if (w_checknumforname(need(i)) < 0) call i_error('This is not the registered version.')
      end do
    end if
  end subroutine d_check_added_files

  ! ======================================================================== chapter 15
  !> apply a DEHACKED patch text (bytes)
  subroutine deh_apply_text(buf)
    integer(int8), intent(in) :: buf(:)
    integer, parameter :: B_NONE = 0, B_FRAME = 1, B_TEXT = 2, B_CHEAT = 3, B_SKIP = 4
    integer :: pos, n, blk, framenum, eqp
    logical :: allow_ext, frame_ok, ateof
    character(len=:), allocatable :: line, t, word, rest, nm, val
    n = size(buf)
    pos = 1
    blk = B_NONE
    framenum = -1
    frame_ok = .false.
    allow_ext = .false.

    call next_raw(line, ateof)
    if (ateof) return
    if (line /= 'Patch File for DeHackEd v3.0' .and. line /= 'Patch File for DeHackEd v2.3') then
      write (*, '(a)') 'DEHACKED: wrong first line, patch not read'
      return
    end if

    do
      if (blk == B_TEXT) then
        call next_text_line(line, ateof)
      else
        call next_raw(line, ateof)
      end if
      if (ateof) exit
      t = adjustl_ws(line)
      if (len(t) > 0) then
        if (t(1:1) == '#') then
          if (index(t, '*allow-extended-strings*') > 0) allow_ext = .true.
          cycle
        end if
      end if
      if (len(t) == 0) then
        blk = B_NONE
        cycle
      end if
      if (blk /= B_NONE) then
        eqp = index(t, '=')
        if (eqp == 0) cycle
        nm = trim_ws(t(1:eqp-1))
        val = trim_ws(t(eqp+1:))
        select case (blk)
        case (B_FRAME)
          if (frame_ok) then
            if (.not. frame_line(framenum, nm, val)) then
              write (*, '(a)') 'DEHACKED: error in Frame 966 block, rest of patch ignored'
              return
            end if
          end if
        case (B_TEXT)
          call text_line(nm, val)
        case (B_CHEAT)
          if (.not. nocheats) call cheat_line(nm, val)
        end select
        cycle
      end if
      ! outside a block: heading?
      call split_word(t, word, rest)
      select case (lower(word))
      case ('frame')
        blk = B_FRAME
        frame_ok = .false.
        if (word == 'Frame') then
          call parse_int_word(rest, framenum, frame_ok)
          if (frame_ok) frame_ok = framenum >= 0 .and. framenum <= NUMSTATES - 1
        end if
      case ('[strings]')
        if (allow_ext) blk = B_TEXT
      case ('cheat')
        blk = B_CHEAT
      case ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer')
        blk = B_SKIP
      case default
      end select
    end do

  contains

    !> next raw line (LF ends it, CR before LF and NUL bytes dropped)
    subroutine next_raw(s, eof)
      character(len=:), allocatable, intent(out) :: s
      logical, intent(out) :: eof
      integer :: st, c
      character(len=:), allocatable :: acc
      if (pos > n) then
        eof = .true.
        s = ''
        return
      end if
      eof = .false.
      st = pos
      acc = ''
      do while (pos <= n)
        c = iand(int(buf(pos)), 255)
        pos = pos + 1
        if (c == 10) exit
        if (c == 0) cycle
        acc = acc // achar(c)
      end do
      if (len(acc) > 0) then
        if (acc(len(acc):len(acc)) == achar(13)) acc = acc(1:len(acc)-1)
      end if
      s = acc
    end subroutine next_raw

    !> a line of a text block: backslash rules of 15 sec. 4 (\n, joining, escaping)
    subroutine next_text_line(s, eof)
      character(len=:), allocatable, intent(out) :: s
      logical, intent(out) :: eof
      character(len=:), allocatable :: raw, out
      integer :: i, k
      logical :: e2
      call next_raw(raw, eof)
      if (eof) return
      out = ''
      i = 1
      do
        if (i > len(raw)) exit
        if (raw(i:i) == '\') then
          if (i == len(raw)) then
            ! join the next line, without its leading white space
            call next_raw(raw, e2)
            if (e2) exit
            k = 1
            do while (k <= len(raw))
              if (raw(k:k) /= ' ' .and. raw(k:k) /= achar(9)) exit
              k = k + 1
            end do
            raw = raw(k:)
            i = 1
            cycle
          else if (raw(i+1:i+1) == 'n') then
            out = out // achar(10)
          else
            out = out // raw(i+1:i+1)
          end if
          i = i + 2
        else
          out = out // raw(i:i)
          i = i + 1
        end if
      end do
      s = out
    end subroutine next_text_line

  end subroutine deh_apply_text

  !> 15 sec. 3; returns .false. on the error of state 966
  logical function frame_line(st, nm, val) result(ok)
    integer, intent(in) :: st
    character(len=*), intent(in) :: nm, val
    integer(int32) :: v
    character(len=:), allocatable :: key
    ok = .true.
    v = atoi(val)
    key = lower(nm)
    if (st == NUMSTATES - 1) then
      select case (key)
      case ('duration')
        weaponinfo(WP_FIST)%ammo = v
      case ('codep frame')
        weaponinfo(WP_FIST)%upstate = v
      case ('next frame')
        weaponinfo(WP_FIST)%downstate = v
      case ('unknown 1')
        weaponinfo(WP_FIST)%readystate = v
      case ('unknown 2')
        weaponinfo(WP_FIST)%atkstate = v
      case default
        ok = .false.
      end select
      return
    end if
    select case (key)
    case ('sprite number')
      states(st)%sprite = v
    case ('sprite subnumber')
      states(st)%frame = v
    case ('duration')
      states(st)%tics = v
    case ('next frame')
      states(st)%nextstate = v
    case ('unknown 1')
      states(st)%misc1 = v
    case ('unknown 2')
      states(st)%misc2 = v
    end select
  end function frame_line

  !> 15 sec. 4
  subroutine text_line(nm, val)
    character(len=*), intent(in) :: nm, val
    integer :: i, j
    character(len=:), allocatable :: orig
    select case (nm)
    case ('BGFLATE1'); bgflat_e(1) = val; return
    case ('BGFLATE2'); bgflat_e(2) = val; return
    case ('BGFLATE3'); bgflat_e(3) = val; return
    case ('BGFLATE4'); bgflat_e(4) = val; return
    case ('BGFLAT06'); bgflat06 = val; return
    case ('BGFLAT11'); bgflat11 = val; return
    case ('BGFLAT20'); bgflat20 = val; return
    case ('BGFLAT30'); bgflat30 = val; return
    case ('BGFLAT15'); bgflat15 = val; return
    case ('BGFLAT31'); bgflat31 = val; return
    case ('BGCASTCALL'); bgcastcall = val; return
    case ('EMPTYSTRING', 'D_CDROM')
      return
    end select
    if (len(nm) == 16) then
      if (nm(1:15) == 'HUSTR_CHATMACRO' .and. nm(16:16) >= '0' .and. nm(16:16) <= '9') return
    end if
    if (.not. texts_ready) call init_texts()
    if ((nm == 'QSPROMPT' .or. nm == 'QLPROMPT') .and. .not. placeholders_ok(val)) return
    do i = 1, NUMTEXTS
      if (texts(i)%patch /= nm) cycle
      orig = texts(i)%orig
      do j = 1, NUMTEXTS
        if (texts(j)%orig == orig) texts(j)%text = val
      end do
    end do
  contains
    logical function placeholders_ok(s)
      character(len=*), intent(in) :: s
      integer :: k, cnt
      placeholders_ok = .true.
      cnt = 0
      k = 1
      do while (k < len(s))
        if (s(k:k) == '%') then
          if (s(k+1:k+1) == 's') then
            cnt = cnt + 1
          else
            placeholders_ok = .false.
          end if
          k = k + 2
        else
          k = k + 1
        end if
      end do
      if (cnt > 1) placeholders_ok = .false.
    end function placeholders_ok
  end subroutine text_line

  !> 15 sec. 5
  subroutine cheat_line(nm, val)
    character(len=*), intent(in) :: nm, val
    integer :: i, k, l
    do i = 1, NUMCHEATS
      if (lower(nm) == lower(trim(cheat_dehnames(i)))) then
        l = min(len(val), cheat_origlen(i))
        do k = 1, l
          if (iachar(val(k:k)) == 255) then
            l = k - 1
            exit
          end if
        end do
        cheat_codes(i) = val(1:l)
        cheat_len(i) = l
      end if
    end do
  end subroutine cheat_line

  ! ------------------------------------------------------------------------ string helpers
  pure function lower(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 65 .and. c <= 90) r(i:i) = achar(c + 32)
    end do
  end function lower

  pure logical function is_ws(c)
    character, intent(in) :: c
    is_ws = c == ' ' .or. c == achar(9) .or. c == achar(13) .or. c == achar(11) .or. c == achar(12)
  end function is_ws

  function adjustl_ws(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: i
    i = 1
    do while (i <= len(s))
      if (.not. is_ws(s(i:i))) exit
      i = i + 1
    end do
    r = s(i:)
  end function adjustl_ws

  function trim_ws(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: i, j
    i = 1
    do while (i <= len(s))
      if (.not. is_ws(s(i:i))) exit
      i = i + 1
    end do
    j = len(s)
    do while (j >= i)
      if (.not. is_ws(s(j:j))) exit
      j = j - 1
    end do
    r = s(i:j)
  end function trim_ws

  subroutine split_word(s, w, rest)
    character(len=*), intent(in) :: s
    character(len=:), allocatable, intent(out) :: w, rest
    integer :: i
    i = 1
    do while (i <= len(s))
      if (is_ws(s(i:i))) exit
      i = i + 1
    end do
    w = s(1:i-1)
    rest = adjustl_ws(s(i:))
  end subroutine split_word

  !> optional sign and digits; stops at the first other character; no digits -> 0
  integer(int32) function atoi(s)
    character(len=*), intent(in) :: s
    logical :: ok
    call parse_int_word(s, atoi, ok)
    if (.not. ok) atoi = 0
  end function atoi

  subroutine parse_int_word(s, v, ok)
    character(len=*), intent(in) :: s
    integer(int32), intent(out) :: v
    logical, intent(out) :: ok
    integer :: i
    integer(int64) :: acc
    logical :: neg
    character(len=:), allocatable :: t
    t = adjustl_ws(s)
    i = 1
    neg = .false.
    ok = .false.
    acc = 0
    if (len(t) >= 1) then
      if (t(1:1) == '-' .or. t(1:1) == '+') then
        neg = t(1:1) == '-'
        i = 2
      end if
    end if
    do while (i <= len(t))
      if (t(i:i) < '0' .or. t(i:i) > '9') exit
      acc = acc * 10 + (iachar(t(i:i)) - 48)
      acc = iand(acc, int(z'FFFFFFFF', int64))
      ok = .true.
      i = i + 1
    end do
    if (neg) acc = -acc
    v = wrap32(acc)
  end subroutine parse_int_word

end module m_deh
