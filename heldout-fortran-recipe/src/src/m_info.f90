! Mutable copies of the data tables, texts, cheat codes, and the DEHACKED patch (chapter 15).
module m_info
  use iso_fortran_env, only: int8, int32
  use gen_tables
  implicit none
  integer :: st_sprite(0:NUMSTATES-1), st_frame(0:NUMSTATES-1), st_tics(0:NUMSTATES-1), st_action(0:NUMSTATES-1)
  integer :: st_next(0:NUMSTATES-1), st_misc1(0:NUMSTATES-1), st_misc2(0:NUMSTATES-1)
  integer :: mi_doomednum(0:NUMMOBJTYPES-1), mi_spawnstate(0:NUMMOBJTYPES-1), mi_spawnhealth(0:NUMMOBJTYPES-1)
  integer :: mi_seestate(0:NUMMOBJTYPES-1), mi_seesound(0:NUMMOBJTYPES-1), mi_reactiontime(0:NUMMOBJTYPES-1)
  integer :: mi_attacksound(0:NUMMOBJTYPES-1), mi_painstate(0:NUMMOBJTYPES-1), mi_painchance(0:NUMMOBJTYPES-1)
  integer :: mi_painsound(0:NUMMOBJTYPES-1), mi_meleestate(0:NUMMOBJTYPES-1), mi_missilestate(0:NUMMOBJTYPES-1)
  integer :: mi_deathstate(0:NUMMOBJTYPES-1), mi_xdeathstate(0:NUMMOBJTYPES-1), mi_deathsound(0:NUMMOBJTYPES-1)
  integer(int32) :: mi_speed(0:NUMMOBJTYPES-1), mi_radius(0:NUMMOBJTYPES-1), mi_height(0:NUMMOBJTYPES-1)
  integer :: mi_mass(0:NUMMOBJTYPES-1), mi_damage(0:NUMMOBJTYPES-1), mi_activesound(0:NUMMOBJTYPES-1)
  integer(int32) :: mi_flags(0:NUMMOBJTYPES-1)
  integer :: mi_raisestate(0:NUMMOBJTYPES-1)
  integer :: wi_ammo(0:8), wi_upstate(0:8), wi_downstate(0:8), wi_readystate(0:8), wi_atkstate(0:8), wi_flashstate(0:8)

  type :: str_t
    character(len=:), allocatable :: s
  end type
  character(len=40) :: text_key(NUMTEXTS)
  character(len=16) :: text_patch(NUMTEXTS)
  type(str_t) :: text_orig(NUMTEXTS), text_val(NUMTEXTS)

  ! finale backgrounds
  integer, parameter :: NUMBG = 11
  character(len=10), parameter :: BG_NAMES(NUMBG) = [character(len=10) :: 'BGFLATE1', 'BGFLATE2', 'BGFLATE3', &
       'BGFLATE4', 'BGFLAT06', 'BGFLAT11', 'BGFLAT20', 'BGFLAT30', 'BGFLAT15', 'BGFLAT31', 'BGCASTCALL']
  character(len=8) :: bg_value(NUMBG) = [character(len=8) :: 'FLOOR4_8', 'SFLR6_1', 'MFLR8_4', 'MFLR8_3', &
       'SLIME16', 'RROCK14', 'RROCK07', 'RROCK17', 'RROCK13', 'RROCK19', 'BOSSBACK']

  ! cheats
  integer, parameter :: NUMCHEATS = 17
  integer, parameter :: CH_MUS = 1, CH_CHOPPERS = 2, CH_GOD = 3, CH_AMMO = 4, CH_AMMONOKEY = 5, CH_NOCLIP1 = 6, &
       CH_NOCLIP2 = 7, CH_BEHOLDV = 8, CH_BEHOLDS = 9, CH_BEHOLDI = 10, CH_BEHOLDR = 11, CH_BEHOLDA = 12, &
       CH_BEHOLDL = 13, CH_BEHOLD = 14, CH_CLEV = 15, CH_MYPOS = 16, CH_MAP = 17
  character(len=20), parameter :: CHEAT_DEHNAME(NUMCHEATS) = [character(len=20) :: 'change music', 'chainsaw', &
       'god mode', 'ammo & keys', 'ammo', 'no clipping 1', 'no clipping 2', 'invincibility', 'berserk', &
       'invisibility', 'radiation suit', 'auto-map', 'lite-amp goggles', 'behold menu', 'level warp', &
       'player position', 'map cheat']
  character(len=12), parameter :: CHEAT_ORIG(NUMCHEATS) = [character(len=12) :: 'idmus', 'idchoppers', 'iddqd', &
       'idkfa', 'idfa', 'idspispopd', 'idclip', 'idbeholdv', 'idbeholds', 'idbeholdi', 'idbeholdr', 'idbeholda', &
       'idbeholdl', 'idbehold', 'idclev', 'idmypos', 'iddt']
  type(str_t) :: cheat_code(NUMCHEATS)
  logical :: cheat_broken(NUMCHEATS) = .false.
  logical :: nocheats_opt = .false.
contains
  subroutine info_init()
    integer :: i
    st_sprite = DS_SPRITE; st_frame = DS_FRAME; st_tics = DS_TICS; st_action = DS_ACTION
    st_next = DS_NEXT; st_misc1 = DS_MISC1; st_misc2 = DS_MISC2
    mi_doomednum = TH_DOOMEDNUM; mi_spawnstate = TH_SPAWNSTATE; mi_spawnhealth = TH_SPAWNHEALTH
    mi_seestate = TH_SEESTATE; mi_seesound = TH_SEESOUND; mi_reactiontime = TH_REACTIONTIME
    mi_attacksound = TH_ATTACKSOUND; mi_painstate = TH_PAINSTATE; mi_painchance = TH_PAINCHANCE
    mi_painsound = TH_PAINSOUND; mi_meleestate = TH_MELEESTATE; mi_missilestate = TH_MISSILESTATE
    mi_deathstate = TH_DEATHSTATE; mi_xdeathstate = TH_XDEATHSTATE; mi_deathsound = TH_DEATHSOUND
    mi_speed = TH_SPEED; mi_radius = TH_RADIUS; mi_height = TH_HEIGHT; mi_mass = TH_MASS
    mi_damage = TH_DAMAGE; mi_activesound = TH_ACTIVESOUND; mi_flags = TH_FLAGS; mi_raisestate = TH_RAISESTATE
    wi_ammo = WP_AMMO; wi_upstate = WP_UPSTATE; wi_downstate = WP_DOWNSTATE; wi_readystate = WP_READYSTATE
    wi_atkstate = WP_ATKSTATE; wi_flashstate = WP_FLASHSTATE
    call gen_init_texts(text_key, i, text_patch)
    do i = 1, NUMTEXTS
      text_val(i)%s = text_orig(i)%s
    end do
    do i = 1, NUMCHEATS
      cheat_code(i)%s = trim(CHEAT_ORIG(i))
    end do
  end subroutine

  ! text by its key in texts.json
  function txt(key) result(s)
    character(len=*), intent(in) :: key
    character(len=:), allocatable :: s
    integer :: i
    do i = 1, NUMTEXTS
      if (text_key(i) == key) then
        s = text_val(i)%s
        return
      end if
    end do
    s = key
  end function

  integer function text_index(key)
    character(len=*), intent(in) :: key
    integer :: i
    do i = 1, NUMTEXTS
      if (text_key(i) == key) then
        text_index = i
        return
      end if
    end do
    text_index = 0
  end function

  ! ------------------------------------------------------------ DEHACKED
  pure logical function is_space(c)
    character, intent(in) :: c
    is_space = (c == ' ' .or. c == achar(9) .or. c == achar(11) .or. c == achar(12) .or. c == achar(13) .or. c == achar(10))
  end function

  function ltrim_ws(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: i
    i = 1
    do while (i <= len(s))
      if (.not. is_space(s(i:i))) exit
      i = i + 1
    end do
    r = s(i:)
  end function

  function trim_ws(s) result(r)
    character(len=*), intent(in) :: s
    character(len=:), allocatable :: r
    integer :: i, j
    i = 1
    do while (i <= len(s))
      if (.not. is_space(s(i:i))) exit
      i = i + 1
    end do
    j = len(s)
    do while (j >= i)
      if (.not. is_space(s(j:j))) exit
      j = j - 1
    end do
    r = s(i:j)
  end function

  function lowerc(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 65 .and. c <= 90) r(i:i) = achar(c + 32)
    end do
  end function

  integer function deh_int(s)
    character(len=*), intent(in) :: s
    integer :: i, sgn
    integer(8) :: v
    v = 0; sgn = 1; i = 1
    if (len(s) >= 1) then
      if (s(1:1) == '-') then
        sgn = -1; i = 2
      else if (s(1:1) == '+') then
        i = 2
      end if
    end if
    do while (i <= len(s))
      if (s(i:i) < '0' .or. s(i:i) > '9') exit
      v = v * 10 + (iachar(s(i:i)) - 48)
      v = iand(v, 4294967295_8)
      i = i + 1
    end do
    v = v * sgn
    deh_int = int(v, int32)
  end function

  ! count printf-style markers
  subroutine count_markers(s, nsv, nother)
    character(len=*), intent(in) :: s
    integer, intent(out) :: nsv, nother
    integer :: i
    nsv = 0; nother = 0
    i = 1
    do while (i < len(s))
      if (s(i:i) == '%') then
        if (s(i+1:i+1) == 's') then
          nsv = nsv + 1
        else if (s(i+1:i+1) == '%') then
          i = i + 1
        else
          nother = nother + 1
        end if
      end if
      i = i + 1
    end do
  end subroutine

  subroutine deh_set_text(name, value)
    character(len=*), intent(in) :: name, value
    integer :: i, j, nsv, noth
    logical :: found
    do i = 1, NUMBG
      if (name == trim(BG_NAMES(i))) then
        bg_value(i) = value
        return
      end if
    end do
    if (name == 'EMPTYSTRING') return
    if (len(name) >= 16) then
      if (name(1:15) == 'HUSTR_CHATMACRO') return
    end if
    found = .false.
    do i = 1, NUMTEXTS
      if (trim(text_patch(i)) == name .and. len_trim(text_patch(i)) > 0) then
        found = .true.
        if (text_key(i) == 'startup CD-ROM') cycle
        if (text_key(i) == 'ask quicksave' .or. text_key(i) == 'ask quickload') then
          call count_markers(value, nsv, noth)
          if (nsv > 1 .or. noth > 0) cycle
        end if
        ! replace this text and every text with the same original wording
        do j = 1, NUMTEXTS
          if (text_orig(j)%s == text_orig(i)%s) then
            if (text_key(j) == 'startup CD-ROM' .or. text_key(j) == 'empty slot') cycle
            if (text_key(j)(1:min(10,len_trim(text_key(j)))) == 'chat macro') cycle
            text_val(j)%s = value
          end if
        end do
      end if
    end do
  end subroutine

  ! apply a DEHACKED lump; returns quietly on error
  subroutine deh_apply(buf)
    integer(int8), intent(in) :: buf(:)
    character(len=:), allocatable :: text, line, ln2, word, nm, val
    type(str_t), allocatable :: lines(:)
    integer :: nlines, i, p, c, blk, stnum, eq, k, n
    logical :: allow_ext, frame_ok
    integer, parameter :: B_NONE = 0, B_FRAME = 1, B_TEXT = 2, B_CHEAT = 3, B_SKIP = 4
    ! split into lines
    allocate(character(len=size(buf)) :: text)
    n = 0
    do i = 1, size(buf)
      c = iand(int(buf(i)), 255)
      if (c == 0) cycle
      n = n + 1
      text(n:n) = achar(c)
    end do
    text = text(1:n)
    allocate(lines(n/2 + 2))
    nlines = 0
    p = 1
    do while (p <= n)
      i = index(text(p:), achar(10))
      if (i == 0) then
        line = text(p:)
        p = n + 1
      else
        line = text(p:p+i-2)
        p = p + i
      end if
      if (len(line) > 0) then
        if (line(len(line):len(line)) == achar(13)) line = line(1:len(line)-1)
      end if
      nlines = nlines + 1
      if (nlines > size(lines)) call grow(lines)
      lines(nlines)%s = line
    end do
    if (nlines < 1) return
    if (lines(1)%s /= 'Patch File for DeHackEd v3.0' .and. lines(1)%s /= 'Patch File for DeHackEd v2.3') return
    allow_ext = .false.
    blk = B_NONE
    frame_ok = .false.
    stnum = -1
    i = 1
    do while (i < nlines)
      i = i + 1
      line = lines(i)%s
      if (blk == B_TEXT) then
        ! join continued lines
        do while (len(line) > 0)
          if (line(len(line):len(line)) /= '\') exit
          if (i >= nlines) then
            line = line(1:len(line)-1)
            exit
          end if
          i = i + 1
          line = line(1:len(line)-1) // ltrim_ws(lines(i)%s)
        end do
      end if
      ln2 = ltrim_ws(line)
      if (len(ln2) > 0) then
        if (ln2(1:1) == '#') then
          if (index(ln2, '*allow-extended-strings*') > 0) allow_ext = .true.
          cycle
        end if
      end if
      if (len(ln2) == 0) then
        blk = B_NONE
        cycle
      end if
      if (blk /= B_NONE) then
        if (blk == B_SKIP) cycle
        eq = index(ln2, '=')
        if (eq == 0) cycle
        nm = trim_ws(ln2(1:eq-1))
        if (blk == B_TEXT) then
          val = trim_ws(unescape(ln2(eq+1:)))
          call deh_set_text(nm, val)
        else if (blk == B_FRAME) then
          val = trim_ws(ln2(eq+1:))
          if (.not. frame_ok) cycle
          k = deh_int(val)
          if (stnum == NUMSTATES - 1) then
            select case (lowerc(nm))
            case ('duration'); wi_ammo(0) = k
            case ('codep frame'); wi_upstate(0) = k
            case ('next frame'); wi_downstate(0) = k
            case ('unknown 1'); wi_readystate(0) = k
            case ('unknown 2'); wi_atkstate(0) = k
            case default
              return
            end select
          else
            select case (lowerc(nm))
            case ('sprite number'); st_sprite(stnum) = k
            case ('sprite subnumber'); st_frame(stnum) = k
            case ('duration'); st_tics(stnum) = k
            case ('next frame'); st_next(stnum) = k
            case ('unknown 1'); st_misc1(stnum) = k
            case ('unknown 2'); st_misc2(stnum) = k
            end select
          end if
        else if (blk == B_CHEAT) then
          val = trim_ws(ln2(eq+1:))
          if (.not. nocheats_opt) call deh_set_cheat(lowerc(nm), val)
        end if
        cycle
      end if
      ! outside a block: heading?
      k = index(ln2, ' ')
      if (k == 0) then
        word = ln2
      else
        word = ln2(1:k-1)
      end if
      select case (lowerc(word))
      case ('frame')
        blk = B_FRAME
        frame_ok = (word == 'Frame')
        val = trim_ws(ln2(len(word)+1:))
        if (len(val) == 0) then
          frame_ok = .false.
        else
          if (val(1:1) < '0' .or. val(1:1) > '9') frame_ok = .false.
          stnum = deh_int(val)
          if (stnum < 0 .or. stnum > NUMSTATES - 1) frame_ok = .false.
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
    subroutine grow(a)
      type(str_t), allocatable, intent(inout) :: a(:)
      type(str_t), allocatable :: t(:)
      integer :: j
      allocate(t(size(a) * 2))
      do j = 1, size(a)
        call move_alloc(a(j)%s, t(j)%s)
      end do
      call move_alloc(t, a)
    end subroutine
  end subroutine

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
      else
        r = r // s(i:i)
        i = i + 1
      end if
    end do
  end function

  subroutine deh_set_cheat(nm, val)
    character(len=*), intent(in) :: nm, val
    integer :: i, k, olen
    character(len=:), allocatable :: v
    do i = 1, NUMCHEATS
      if (nm == trim(CHEAT_DEHNAME(i))) then
        v = val
        k = index(v, achar(255))
        if (k > 0) v = v(1:k-1)
        olen = len_trim(CHEAT_ORIG(i))
        if (len(v) > olen) v = v(1:olen)
        cheat_code(i)%s = v
        if ((i == CH_MUS .or. i == CH_CLEV) .and. len(v) < olen) cheat_broken(i) = .true.
        return
      end if
    end do
  end subroutine
end module m_info

subroutine settext(i, s)
  use m_info
  integer, intent(in) :: i
  character(len=*), intent(in) :: s
  text_orig(i)%s = s
end subroutine
