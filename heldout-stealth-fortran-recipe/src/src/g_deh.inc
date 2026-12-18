  ! ======================================================================================
  ! Edition and version (chapter 16 §16.2) and the patch inside the game file (chapter 15)
  ! ======================================================================================

  ! gameversion_name: value of -gameversion or ' '
  subroutine D_IdentifyVersion(iwadfile, gameversion_name, pack_name)
    character(len=*), intent(in) :: iwadfile, gameversion_name, pack_name
    character(len=:), allocatable :: base
    integer :: k, l, game, v, i
    character(len=8) :: dn
    character(len=8), parameter :: vnames(11) = [character(len=8) :: '1.2', '1.5', '1.666', '1.7', '1.8', &
         '1.9', 'hacx', 'ultimate', 'final', 'final2', 'chex']
    ! game: 1 Doom, 2 Doom II, 3 TNT, 4 Plutonia, 5 Chex, 6 Hacx
    k = index(iwadfile, '/', back=.true.)
    base = lower(trim(iwadfile(k+1:)))
    select case (base)
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad')
      game = 2
    case ('plutonia.wad')
      game = 4
    case ('tnt.wad')
      game = 3
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad')
      game = 1
    case ('chex.wad')
      game = 5
    case ('hacx.wad')
      game = 6
    case default
      game = 0
      do l = 0, numlumps - 1
        if (lumpname(l) == 'MAP01') then
          game = 2
          exit
        end if
        if (lumpname(l) == 'E1M1') then
          game = 1
          exit
        end if
      end do
      if (game == 0) call I_Error('Unknown or invalid IWAD file.')
    end select
    ! edition
    if (game == 1 .or. game == 5) then
      if (lump_not_first('E4M1')) then
        gamemode = GM_RETAIL
      else if (lump_not_first('E3M1')) then
        gamemode = GM_REGISTERED
      else
        gamemode = GM_SHAREWARE
      end if
    else
      gamemode = GM_COMMERCIAL
      if (len_trim(pack_name) > 0) then
        select case (lower(trim(pack_name)))
        case ('doom2'); game = 2
        case ('tnt'); game = 3
        case ('plutonia'); game = 4
        case default
          call I_Error('Invalid parameter "' // trim(pack_name) // '" for -pack')
        end select
      end if
    end if
    ! version
    if (len_trim(gameversion_name) > 0) then
      gameversion = 0
      do i = 1, 11
        if (trim(vnames(i)) == lower(trim(gameversion_name))) gameversion = i
      end do
      if (gameversion == 0) then
        write(*, '(a)') 'Supported game versions:'
        do i = 1, 11
          write(*, '(a)') '  ' // trim(vnames(i))
        end do
        call I_Error('Unknown game version ''' // trim(gameversion_name) // '''')
      end if
    else if (game == 5) then
      gameversion = 11
    else if (game == 6) then
      gameversion = 7
    else if (game == 1 .and. gamemode == GM_RETAIL) then
      gameversion = GV_ULTIMATE
    else if (game == 3 .or. game == 4) then
      gameversion = 9
    else
      gameversion = GV_19
      outer: do i = 1, 3
        dn = 'DEMO' // achar(48 + i)
        l = W_CheckNumForName(trim(dn))
        if (l <= 0) cycle
        if (lumpsize(l) < 1) cycle
        v = rd8(lumppos(l))
        select case (v)
        case (0:4)
          gameversion = 1
          exit outer
        case (106)
          gameversion = 3
          exit outer
        case (107)
          gameversion = 4
          exit outer
        case (108)
          gameversion = 5
          exit outer
        case (109)
          gameversion = GV_19
          exit outer
        end select
      end do outer
    end if
    if (gameversion == 1 .and. deathmatch == 2) deathmatch = 1
    if (gameversion < GV_ULTIMATE .and. gamemode == GM_RETAIL) gamemode = GM_REGISTERED
    gamemap_has_map01 = .true.
    if (gamemode == GM_COMMERCIAL) gamemap_has_map01 = W_CheckNumForName('MAP01') >= 0
  contains
    logical function lump_not_first(nm)
      character(len=*), intent(in) :: nm
      integer :: j
      lump_not_first = .false.
      do j = 1, numlumps - 1
        if (lumpname(j) == nm) then
          lump_not_first = .true.
          return
        end if
      end do
    end function
  end subroutine

  ! ---- DEHACKED ----
  function strip_ws(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: a, b
    a = 1
    b = len(s)
    do while (a <= b)
      if (.not. is_ws(s(a:a))) exit
      a = a + 1
    end do
    do while (b >= a)
      if (.not. is_ws(s(b:b))) exit
      b = b - 1
    end do
    r = s(a:b)
  end function

  logical function is_ws(c)
    character, intent(in) :: c
    is_ws = c == ' ' .or. c == achar(9) .or. c == achar(10) .or. c == achar(13) .or. c == achar(11) .or. c == achar(12)
  end function

  integer function deh_int(s)
    character(len=*), intent(in) :: s
    integer :: i, sgn
    deh_int = 0
    sgn = 1
    i = 1
    if (len(s) >= 1) then
      if (s(1:1) == '-') then
        sgn = -1; i = 2
      else if (s(1:1) == '+') then
        i = 2
      end if
    end if
    do while (i <= len(s))
      if (s(i:i) < '0' .or. s(i:i) > '9') exit
      deh_int = deh_int * 10 + (iachar(s(i:i)) - 48)
      i = i + 1
    end do
    deh_int = sgn * deh_int
  end function

  ! applies the patch in lump l. nocheats: ignore cheat codes
  subroutine D_ApplyDehacked(l, nocheats)
    integer, intent(in) :: l
    logical, intent(in) :: nocheats
    character(len=:), allocatable :: text, line, raw, nm, val, word
    integer :: pos, n, k, c, blk, frame, sp
    logical :: allow_ext, frame_ok
    integer, parameter :: B_NONE = 0, B_FRAME = 1, B_TEXT = 2, B_CHEAT = 3, B_SKIP = 4
    ! the lump as text without zero bytes
    n = lumpsize(l)
    allocate(character(len=n) :: text)
    k = 0
    do pos = 0, n - 1
      c = rd8(lumppos(l) + pos)
      if (c == 0) cycle
      k = k + 1
      text(k:k) = achar(c)
    end do
    text = text(1:k)
    pos = 1
    call next_line(raw)
    if (raw /= 'Patch File for DeHackEd v3.0' .and. raw /= 'Patch File for DeHackEd v2.3') then
      write(0, '(a)') 'DEHACKED: wrong first line'
      return
    end if
    blk = B_NONE
    allow_ext = .false.
    frame = -1
    frame_ok = .false.
    do while (pos <= len(text))
      call next_line(raw)
      if (blk == B_TEXT) then
        ! joined lines and escapes
        do while (len(raw) > 0)
          if (raw(len(raw):len(raw)) /= '\') exit
          if (pos > len(text)) then
            raw = raw(1:len(raw) - 1)
            exit
          end if
          call next_line(line)
          raw = raw(1:len(raw) - 1) // strip_left(line)
        end do
        raw = unescape(raw)
      end if
      line = strip_left(raw)
      if (len(line) > 0) then
        if (line(1:1) == '#') then
          if (index(line, '*allow-extended-strings*') > 0) allow_ext = .true.
          cycle
        end if
      end if
      if (len(strip_ws(line)) == 0) then
        blk = B_NONE
        cycle
      end if
      if (blk /= B_NONE) then
        k = index(line, '=')
        if (k == 0) cycle
        nm = strip_ws(line(1:k-1))
        val = strip_ws(line(k+1:))
        select case (blk)
        case (B_FRAME)
          if (.not. frame_ok) cycle
          if (frame == 966) then
            select case (lower(nm))
            case ('duration'); wp_ammo(0) = deh_int(val)
            case ('codep frame'); wp_upstate(0) = deh_int(val)
            case ('next frame'); wp_downstate(0) = deh_int(val)
            case ('unknown 1'); wp_readystate(0) = deh_int(val)
            case ('unknown 2'); wp_atkstate(0) = deh_int(val)
            case default
              write(0, '(a)') 'DEHACKED: bad field for frame 966: ' // nm
              return
            end select
          else
            select case (lower(nm))
            case ('sprite number'); st_sprite(frame) = deh_int(val)
            case ('sprite subnumber'); st_frame(frame) = deh_int(val)
            case ('duration'); st_tics(frame) = deh_int(val)
            case ('next frame'); st_next(frame) = deh_int(val)
            case ('unknown 1'); st_misc1(frame) = deh_int(val)
            case ('unknown 2'); st_misc2(frame) = deh_int(val)
            end select
          end if
        case (B_TEXT)
          call deh_text(nm, val)
        case (B_CHEAT)
          if (.not. nocheats) call deh_cheat(lower(nm), val)
        end select
        cycle
      end if
      ! a heading?
      sp = scan(line, ' ' // achar(9))
      if (sp == 0) then
        word = line
      else
        word = line(1:sp-1)
      end if
      select case (lower(word))
      case ('frame')
        blk = B_FRAME
        frame_ok = .false.
        if (word == 'Frame' .and. sp > 0) then
          val = strip_ws(line(sp+1:))
          if (len(val) > 0) then
            if (verify(val(1:1), '0123456789-+') == 0) then
              frame = deh_int(val)
              frame_ok = frame >= 0 .and. frame <= 966
            end if
          end if
        end if
      case ('[strings]')
        if (allow_ext) blk = B_TEXT
      case ('cheat')
        blk = B_CHEAT
      case ('thing', 'weapon', 'ammo', 'misc', 'sound', 'text', 'pointer')
        blk = B_SKIP
      end select
    end do
  contains
    subroutine next_line(out)
      character(len=:), allocatable, intent(out) :: out
      integer :: e
      e = index(text(pos:), achar(10))
      if (e == 0) then
        out = text(pos:)
        pos = len(text) + 1
      else
        out = text(pos:pos + e - 2)
        pos = pos + e
      end if
      if (len(out) > 0) then
        if (out(len(out):len(out)) == achar(13)) out = out(1:len(out) - 1)
      end if
    end subroutine
  end subroutine

  function strip_left(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: a
    a = 1
    do while (a <= len(s))
      if (s(a:a) /= ' ' .and. s(a:a) /= achar(9)) exit
      a = a + 1
    end do
    r = s(a:)
  end function

  function unescape(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: i
    r = ''
    i = 1
    do while (i <= len(s))
      if (s(i:i) == '\' .and. i < len(s)) then
        if (s(i+1:i+1) == 'n') then
          r = r // achar(10)
        else
          r = r // s(i+1:i+1)
        end if
        i = i + 2
      else if (s(i:i) == '\') then
        i = i + 1
      else
        r = r // s(i:i)
        i = i + 1
      end if
    end do
  end function

  subroutine deh_text(nm, val)
    character(len=*), intent(in) :: nm, val
    integer :: k, j, i, nps, nother
    character(len=10), parameter :: bgn(10) = [character(len=10) :: 'BGFLATE1', 'BGFLATE2', 'BGFLATE3', 'BGFLATE4', &
         'BGFLAT06', 'BGFLAT11', 'BGFLAT20', 'BGFLAT30', 'BGFLAT15', 'BGFLAT31']
    do i = 1, 10
      if (nm == trim(bgn(i))) then
        deh_bgflat(i) = val
        return
      end if
    end do
    if (nm == 'BGCASTCALL') then
      deh_bgcastcall = val
      return
    end if
    if (nm == 'EMPTYSTRING') return
    if (len(nm) == 16) then
      if (nm(1:15) == 'HUSTR_CHATMACRO') return
    end if
    do k = 1, NUMTEXTS
      if (trim(txt_patchname(k)) /= nm .or. len_trim(txt_patchname(k)) == 0) cycle
      if (k == TXT_STARTUP_CD_ROM .or. k == TXT_EMPTY_SLOT) return
      if (k >= TXT_CHAT_MACRO_0 .and. k <= TXT_CHAT_MACRO_0 + 9) return
      if (k == TXT_ASK_QUICKSAVE .or. k == TXT_ASK_QUICKLOAD) then
        nps = 0
        nother = 0
        do i = 1, len(val)
          if (val(i:i) == '%') then
            if (i < len(val)) then
              if (val(i+1:i+1) == 's') then
                nps = nps + 1
              else
                nother = nother + 1
              end if
            else
              nother = nother + 1
            end if
          end if
        end do
        if (nps > 1 .or. nother > 0) return
      end if
      do j = 1, NUMTEXTS
        if (j == TXT_STARTUP_CD_ROM .or. j == TXT_EMPTY_SLOT) cycle
        if (j >= TXT_CHAT_MACRO_0 .and. j <= TXT_CHAT_MACRO_0 + 9) cycle
        if (txt_orig(j)%s == txt_orig(k)%s .and. len(txt_orig(j)%s) == len(txt_orig(k)%s)) txt(j)%s = val
      end do
      return
    end do
  end subroutine

  subroutine deh_cheat(nm, val0)
    character(len=*), intent(in) :: nm, val0
    integer :: c, k, n
    character(len=:), allocatable :: val
    select case (nm)
    case ('change music'); c = CH_MUS
    case ('chainsaw'); c = CH_CHOPPERS
    case ('god mode'); c = CH_GOD
    case ('ammo & keys'); c = CH_KFA
    case ('ammo'); c = CH_FA
    case ('no clipping 1'); c = CH_NOCLIP1
    case ('no clipping 2'); c = CH_NOCLIP2
    case ('invincibility'); c = CH_BEHOLDV
    case ('berserk'); c = CH_BEHOLDS
    case ('invisibility'); c = CH_BEHOLDI
    case ('radiation suit'); c = CH_BEHOLDR
    case ('auto-map'); c = CH_BEHOLDA
    case ('lite-amp goggles'); c = CH_BEHOLDL
    case ('behold menu'); c = CH_BEHOLD
    case ('level warp'); c = CH_CLEV
    case ('player position'); c = CH_MYPOS
    case ('map cheat'); c = CH_MAP
    case default
      return
    end select
    val = val0
    k = index(val, achar(255))
    if (k > 0) val = val(1:k-1)
    n = min(len(val), cheat_len(c))
    if ((c == CH_MUS .or. c == CH_CLEV) .and. n < cheat_len(c)) cheat_never(c) = .true.
    cheat_seq(c) = val(1:n)
    cheat_len(c) = n
    cheat_pos(c) = 0
    if (c == CH_MAP) cheat_mapseq = val(1:n)
  end subroutine

  subroutine G_InitCheats()
    cheat_nparam = 0
    cheat_nparam(CH_MUS) = 2
    cheat_nparam(CH_CLEV) = 2
  end subroutine
