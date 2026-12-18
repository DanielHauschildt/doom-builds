!> Status bar (10 sec. 1), palette (10 sec. 1.5), cheats (01 sec. 9), ui_init
submodule (m_ui) st_stuff
  use m_data
  use m_argv
  use m_play
  use m_sound
  implicit none

  integer(int32), parameter :: ST_Y = 168
  ! graphics
  integer(int32) :: g_tall(0:9) = -1, g_short(0:9) = -1, g_keys(0:5) = -1, g_arms(2:7, 0:1) = -1
  integer(int32) :: g_minus = -1, g_percent = -1, g_starms = -1, g_sbar = -1, g_mbarl = -1, g_mbarr = -1, g_faceback = -1
  integer(int32) :: st_startplayer = 0

  ! face state (10 sec. 1.4)
  integer(int32) :: st_faceindex = 0, st_facecount = 0, st_priority = 0, st_lastattackdown = -1
  integer(int32) :: st_oldhealth = -1, st_randomnumber = 0
  logical :: st_oldweaponsowned(0:NUMWEAPONS-1) = .false.
  integer(int32) :: st_keyboxes(0:2) = -1
  integer(int32) :: st_fragscount = 0
  logical :: st_statusbaron = .true., st_armson = .true.
  ! widget memory (oldinum of the multi icons)
  integer(int32) :: old_arms(0:5) = -1, old_face = -1, old_keys(0:2) = -1
  ! picture bookkeeping
  logical :: st_prevfull = .false.

  ! cheats
  integer(int32) :: cheat_prog(NUMCHEATS) = 0
  integer(int32) :: cheat_param(2, NUMCHEATS) = 0

contains

  ! ====================================================================== init
  module procedure ui_init
    integer(int32) :: i
    character(len=16) :: nm
    do i = 0, HU_FONTSIZE - 1
      write (nm, '(a,i3.3)') 'STCFN', HU_FONTSTART + i
      hu_fontlump(i) = ui_lumpcheck(trim(nm))
      if (hu_fontlump(i) < 0) hu_fontlump(i) = -1
    end do
    ! a missing font graphic is a fatal error when it is drawn; the height comes from '!'
    if (hu_fontlump(0) >= 0) hu_fontheight = v_patch_height(hu_fontlump(0))
    do i = 0, 9
      g_tall(i) = ui_lump('STTNUM' // ui_i1(i))
      g_short(i) = ui_lump('STYSNUM' // ui_i1(i))
    end do
    do i = 0, 5
      g_keys(i) = ui_lump('STKEYS' // ui_i1(i))
    end do
    do i = 2, 7
      g_arms(i, 0) = ui_lump('STGNUM' // ui_i1(i))
      g_arms(i, 1) = ui_lump('STYSNUM' // ui_i1(i))
    end do
    g_minus = ui_lumpcheck('STTMINUS')
    g_percent = ui_lump('STTPRCNT')
    g_starms = ui_lump('STARMS')
    g_sbar = ui_lumpcheck('STBAR')
    if (g_sbar < 0) then
      g_mbarl = ui_lump('STMBARL')
      g_mbarr = ui_lump('STMBARR')
    end if
    st_startplayer = consoleplayer
    g_faceback = ui_lumpcheck('STFB' // ui_i1(st_startplayer))
    playerspawn_hook => ui_playerspawned
    if (.not. allocated(savedir)) then
      savedir = m_arg_after('-savedir')
      if (len(savedir) > 0) then
        if (savedir(len(savedir):len(savedir)) /= '/') savedir = savedir // '/'
      end if
    end if
    call m_init()
  end procedure ui_init

  subroutine ui_playerspawned()
    call st_start()
    call hu_start()
  end subroutine ui_playerspawned

  ! ====================================================================== status bar
  module procedure st_start
    integer(int32) :: i
    ! ST_initData / ST_createWidgets
    st_firsttime = .true.
    st_statusbaron = .true.
    st_faceindex = 0
    st_oldhealth = -1
    cur_palette = 0
    st_palette = -1
    st_keyboxes = -1
    old_arms = -1; old_face = -1; old_keys = -1
    do i = 0, NUMWEAPONS - 1
      st_oldweaponsowned(i) = players(consoleplayer)%weaponowned(i)
    end do
  end procedure st_start

  integer(int32) function pain_level() result(p)
    integer(int32) :: h
    h = min(players(consoleplayer)%health, 100)
    p = ((100 - h) * 5) / 101
  end function pain_level

  function face_name(idx) result(nm)
    integer(int32), intent(in) :: idx
    character(len=8) :: nm
    integer(int32) :: p, k
    if (idx == 40) then
      nm = 'STFGOD0'
    else if (idx == 41) then
      nm = 'STFDEAD0'
    else
      p = idx / 8; k = mod(idx, 8)
      select case (k)
      case (0, 1, 2); nm = 'STFST' // ui_i1(p) // ui_i1(k)
      case (3); nm = 'STFTR' // ui_i1(p) // '0'
      case (4); nm = 'STFTL' // ui_i1(p) // '0'
      case (5); nm = 'STFOUCH' // ui_i1(p)
      case (6); nm = 'STFEVL' // ui_i1(p)
      case default; nm = 'STFKILL' // ui_i1(p)
      end select
    end if
  end function face_name

  module procedure st_ticker
    integer(int32) :: i, pain, mo, am, diffang, badang
    logical :: doevilgrin, turnright
    type(player_t), pointer :: pl
    pl => players(consoleplayer)
    ! one display draw first (10 sec. 1.4)
    st_randomnumber = m_random()
    ! ---- keys, frags (new values once per tic)
    do i = 0, 2
      st_keyboxes(i) = -1
      if (pl%cards(i)) st_keyboxes(i) = i
      if (pl%cards(i + 3)) st_keyboxes(i) = i + 3
    end do
    st_fragscount = 0
    do i = 0, MAXPLAYERS - 1
      if (i /= consoleplayer) then
        st_fragscount = st_fragscount + pl%frags(i)
      else
        st_fragscount = st_fragscount - pl%frags(i)
      end if
    end do
    ! ---- face
    pain = pain_level() * 8
    if (st_priority < 10) then
      if (pl%health == 0) then
        st_priority = 9
        st_faceindex = 41
        st_facecount = 1
      end if
    end if
    if (st_priority < 9) then
      if (pl%bonuscount /= 0) then
        doevilgrin = .false.
        do i = 0, NUMWEAPONS - 1
          if (st_oldweaponsowned(i) .neqv. pl%weaponowned(i)) then
            doevilgrin = .true.
            st_oldweaponsowned(i) = pl%weaponowned(i)
          end if
        end do
        if (doevilgrin) then
          st_priority = 8
          st_facecount = 70
          st_faceindex = pain + 6
        end if
      end if
    end if
    if (st_priority < 8) then
      mo = pl%mo
      if (pl%damagecount /= 0 .and. pl%attacker /= 0 .and. pl%attacker /= mo .and. mo /= 0) then
        st_priority = 7
        if (pl%health - st_oldhealth > 20) then
          st_facecount = 35
          st_faceindex = pain + 5
        else
          am = pl%attacker
          badang = point_to_angle(mobjs(mo)%x, mobjs(mo)%y, mobjs(am)%x, mobjs(am)%y)
          if (ugt(badang, mobjs(mo)%angle)) then
            diffang = badang - mobjs(mo)%angle
            turnright = ugt(diffang, ANG180)
          else
            diffang = mobjs(mo)%angle - badang
            turnright = ule(diffang, ANG180)
          end if
          st_facecount = 35
          if (ult(diffang, ANG45)) then
            st_faceindex = pain + 7
          else if (turnright) then
            st_faceindex = pain + 3
          else
            st_faceindex = pain + 4
          end if
        end if
      end if
    end if
    if (st_priority < 7) then
      if (pl%damagecount /= 0) then
        if (pl%health - st_oldhealth > 20) then
          st_priority = 7
          st_facecount = 35
          st_faceindex = pain + 5
        else
          st_priority = 6
          st_facecount = 35
          st_faceindex = pain + 7
        end if
      end if
    end if
    if (st_priority < 6) then
      if (pl%attackdown) then
        if (st_lastattackdown == -1) then
          st_lastattackdown = 70
        else
          st_lastattackdown = st_lastattackdown - 1
          if (st_lastattackdown == 0) then
            st_priority = 5
            st_faceindex = pain + 7
            st_facecount = 1
            st_lastattackdown = 1
          end if
        end if
      else
        st_lastattackdown = -1
      end if
    end if
    if (st_priority < 5) then
      if (iand(pl%cheats, CF_GODMODE) /= 0 .or. pl%powers(PW_INVULNERABILITY) /= 0) then
        st_priority = 4
        st_faceindex = 40
        st_facecount = 1
      end if
    end if
    if (st_facecount == 0) then
      st_priority = 0
      st_faceindex = pain + mod(st_randomnumber, 3)
      st_facecount = 17
    end if
    st_facecount = st_facecount - 1
    st_oldhealth = pl%health
  end procedure st_ticker

  ! ---------------------------------------------------------------------- drawing
  subroutine restore_field(x, y, w, h)
    integer(int32), intent(in) :: x, y, w, h
    call v_copyrect(x, y - ST_Y, 4, w, h, x, y, 0)
  end subroutine restore_field

  !> a number (STlib_drawNum): xr = column right of the last digit
  subroutine draw_num(xr, y, digits, num, glyph, refresh)
    integer(int32), intent(in) :: xr, y, digits, num
    integer(int32), intent(in) :: glyph(0:9)
    logical, intent(in) :: refresh
    integer(int32) :: w, h, x, n, d
    logical :: neg
    if (.not. st_statusbaron) return
    w = v_patch_width(glyph(0)); h = v_patch_height(glyph(0))
    n = num
    neg = n < 0
    if (neg) then
      if (digits == 2 .and. n < -9) n = -9
      if (digits == 3 .and. n < -99) n = -99
      n = -n
    end if
    call restore_field(xr - digits * w, y, w * digits, h)
    if (num == 1994) return
    x = xr
    if (n == 0) call v_drawpatch(x - w, y, 0, glyph(0))
    d = digits
    do while (n /= 0 .and. d > 0)
      d = d - 1
      x = x - w
      call v_drawpatch(x, y, 0, glyph(mod(n, 10)))
      n = n / 10
    end do
    if (neg .and. g_minus >= 0) call v_drawpatch(x - 8, y, 0, g_minus)
  end subroutine draw_num

  subroutine draw_percent(x, y, num, refresh)
    integer(int32), intent(in) :: x, y, num
    logical, intent(in) :: refresh
    if (refresh .and. st_statusbaron) call v_drawpatch(x, y, 0, g_percent)
    call draw_num(x, y, 3, num, g_tall, refresh)
  end subroutine draw_percent

  !> multi icon (STlib_updateMultIcon); lump < 0 or inum -1 draws nothing
  subroutine draw_multi(x, y, newlump, newinum, oldinum, oldlump, refresh, on)
    integer(int32), intent(in) :: x, y, newlump, newinum, oldlump
    integer(int32), intent(inout) :: oldinum
    logical, intent(in) :: refresh, on
    integer(int32) :: xx, yy
    if (.not. on) return
    if (newinum == -1) return
    if (oldinum /= newinum .or. refresh) then
      if (oldinum /= -1) then
        xx = x - v_patch_leftoffset(oldlump)
        yy = y - v_patch_topoffset(oldlump)
        call restore_field(xx, yy, v_patch_width(oldlump), v_patch_height(oldlump))
      end if
      call v_drawpatch(x, y, 0, newlump)
      oldinum = newinum
    end if
  end subroutine draw_multi

  integer(int32) function glyph_arms(i, owned) result(l)
    integer(int32), intent(in) :: i
    logical, intent(in) :: owned
    l = g_arms(i + 2, merge(1, 0, owned))
  end function glyph_arms

  subroutine draw_widgets(refresh)
    logical, intent(in) :: refresh
    type(player_t), pointer :: pl
    integer(int32), parameter :: ammoy(0:3) = [173, 179, 191, 185]
    integer(int32) :: i, ready, oldl, ow
    character(len=8) :: nm
    pl => players(consoleplayer)
    ! ready ammo
    if (weaponinfo(pl%readyweapon)%ammo == 5) then
      ready = 1994
    else
      ready = pl%ammo(weaponinfo(pl%readyweapon)%ammo)
    end if
    call draw_num(44, 171, 3, ready, g_tall, refresh)
    do i = 0, 3
      call draw_num(288, ammoy(i), 3, pl%ammo(i), g_short, refresh)
      call draw_num(314, ammoy(i), 3, pl%maxammo(i), g_short, refresh)
    end do
    call draw_percent(90, 171, pl%health, refresh)
    call draw_percent(221, 171, pl%armorpoints, refresh)
    ! arms background (binary icon): drawn on refresh only if the arms are shown, else field restored
    if (refresh .and. st_statusbaron) then
      if (st_armson) then
        call v_drawpatch(104, 168, 0, g_starms)
      else
        call restore_field(104 - v_patch_leftoffset(g_starms), 168 - v_patch_topoffset(g_starms), &
                           v_patch_width(g_starms), v_patch_height(g_starms))
      end if
    end if
    ! weapon numbers
    do i = 0, 5
      ow = merge(1, 0, pl%weaponowned(i + 1))
      oldl = -1
      if (old_arms(i) /= -1) oldl = g_arms(i + 2, old_arms(i))
      call draw_multi(111 + mod(i, 3) * 12, 172 + (i / 3) * 10, g_arms(i + 2, ow), ow, old_arms(i), oldl, refresh, st_armson)
    end do
    ! face
    oldl = -1
    if (old_face /= -1) oldl = ui_lump(face_name(old_face))
    if (st_statusbaron) then
      call draw_multi(143, 168, ui_lump(face_name(st_faceindex)), st_faceindex, old_face, oldl, refresh, .true.)
    end if
    ! keys
    do i = 0, 2
      oldl = -1
      if (old_keys(i) /= -1) oldl = g_keys(old_keys(i))
      if (st_keyboxes(i) /= -1) then
        call draw_multi(239, 171 + 10 * i, g_keys(st_keyboxes(i)), st_keyboxes(i), old_keys(i), oldl, refresh, st_statusbaron)
      end if
    end do
    ! frags
    if (deathmatch /= 0) call draw_num(138, 171, 2, st_fragscount, g_tall, refresh)
  end subroutine draw_widgets

  subroutine do_palette()
    type(player_t), pointer :: pl
    integer(int32) :: cnt, bzc, pal
    pl => players(consoleplayer)
    cnt = pl%damagecount
    if (pl%powers(PW_STRENGTH) /= 0) then
      bzc = 12 - shifta(pl%powers(PW_STRENGTH), 6)
      if (bzc > cnt) cnt = bzc
    end if
    if (cnt /= 0) then
      pal = shifta(cnt + 7, 3)
      if (pal >= 8) pal = 7
      pal = pal + 1
    else if (pl%bonuscount /= 0) then
      pal = shifta(pl%bonuscount + 7, 3)
      if (pal >= 4) pal = 3
      pal = pal + 9
    else if (pl%powers(PW_IRONFEET) > 128 .or. iand(pl%powers(PW_IRONFEET), 8) /= 0) then
      pal = 13
    else
      pal = 0
    end if
    if (pal /= st_palette) then
      st_palette = pal
      cur_palette = pal
    end if
  end subroutine do_palette

  module procedure st_drawer
    logical :: fullscreen
    fullscreen = (screenblocks >= 11)
    st_statusbaron = (.not. fullscreen) .or. automapactive
    if (refresh) st_firsttime = .true.
    if (mn_inhelpstate .and. .not. mn_inhelpscreens) st_firsttime = .true.
    if (st_prevfull .and. .not. fullscreen) st_firsttime = .true.
    st_prevfull = fullscreen
    call do_palette()
    if (st_firsttime) then
      st_firsttime = .false.
      if (st_statusbaron) then
        if (g_sbar >= 0) then
          call v_drawpatch(0, 0, 4, g_sbar)
        else
          call v_drawpatch(0, 0, 4, g_mbarl)
          call v_drawpatch(104, 0, 4, g_mbarr)
        end if
        if (netgame .and. g_faceback >= 0) call v_drawpatch(143, 0, 4, g_faceback)
        call v_copyrect(0, 0, 4, 320, 32, 0, ST_Y, 0)
      end if
      st_armson = st_statusbaron .and. deathmatch == 0
      call draw_widgets(.true.)
    else
      st_armson = st_statusbaron .and. deathmatch == 0
      call draw_widgets(.false.)
    end if
  end procedure st_drawer

  ! ====================================================================== cheats (01 sec. 9)
  !> feeds a key to cheat i; .true. when it is complete
  logical function cheat_feed(i, key) result(done)
    integer(int32), intent(in) :: i, key
    integer(int32) :: p, n, np
    n = cheat_len(i)
    np = 0
    if (i == CHT_MUS .or. i == CHT_CLEV) np = 2
    p = cheat_prog(i)
    done = .false.
    if (p < n) then
      if (key == iachar(cheat_codes(i)(p+1:p+1))) then
        p = p + 1
      else
        p = 0
      end if
    else
      cheat_param(p - n + 1, i) = key
      p = p + 1
    end if
    if (p >= n + np) then
      done = .true.
      p = 0
    end if
    cheat_prog(i) = p
  end function cheat_feed

  subroutine pmsg(id)
    integer(int32), intent(in) :: id
    players(consoleplayer)%message = get_text(id)
  end subroutine pmsg

  subroutine do_cheat(i)
    integer(int32), intent(in) :: i
    type(player_t), pointer :: pl
    integer(int32) :: k, a, b, musnum, n, epsd, map
    logical :: ok
    pl => players(consoleplayer)
    select case (i)
    case (CHT_GOD)
      pl%cheats = ieor(pl%cheats, CF_GODMODE)
      if (iand(pl%cheats, CF_GODMODE) /= 0) then
        if (pl%mo /= 0) mobjs(pl%mo)%health = 100
        pl%health = 100
        call pmsg(TXT_CHEAT_GOD_MODE_ON)
      else
        call pmsg(TXT_CHEAT_GOD_MODE_OFF)
      end if
    case (CHT_AMMONOKEY, CHT_AMMO)
      pl%armorpoints = 200
      pl%armortype = 2
      pl%weaponowned = .true.
      pl%ammo = pl%maxammo
      if (i == CHT_AMMO) then
        pl%cards = .true.
        call pmsg(TXT_CHEAT_WEAPONS_AND_KEYS)
      else
        call pmsg(TXT_CHEAT_WEAPONS)
      end if
    case (CHT_NOCLIP, CHT_COMMERCIAL_NOCLIP)
      pl%cheats = ieor(pl%cheats, CF_NOCLIP)
      if (iand(pl%cheats, CF_NOCLIP) /= 0) then
        call pmsg(TXT_CHEAT_NO_CLIPPING_ON)
      else
        call pmsg(TXT_CHEAT_NO_CLIPPING_OFF)
      end if
    case (CHT_POWERUP_V, CHT_POWERUP_S, CHT_POWERUP_I, CHT_POWERUP_R, CHT_POWERUP_A, CHT_POWERUP_L)
      k = i - CHT_POWERUP_V
      if (pl%powers(k) == 0) then
        ok = p_givepower(consoleplayer, k)
      else if (k /= PW_STRENGTH) then
        pl%powers(k) = 1
      else
        pl%powers(k) = 0
      end if
      call pmsg(TXT_CHEAT_POWER_UP_TOGGLED)
    case (CHT_BEHOLD)
      call pmsg(TXT_CHEAT_POWER_UP_LIST)
    case (CHT_CHOPPERS)
      pl%weaponowned(WP_CHAINSAW) = .true.
      pl%powers(PW_INVULNERABILITY) = 1
      call pmsg(TXT_CHEAT_CHAINSAW)
    case (CHT_MYPOS)
      if (pl%mo /= 0) then
        players(consoleplayer)%message = 'ang=0x' // ui_hex(mobjs(pl%mo)%angle) // ';x,y=(0x' // &
                                         ui_hex(mobjs(pl%mo)%x) // ',0x' // ui_hex(mobjs(pl%mo)%y) // ')'
      end if
    case (CHT_MUS)
      call pmsg(TXT_CHEAT_MUSIC)
      a = cheat_param(1, CHT_MUS) - iachar('0')
      b = cheat_param(2, CHT_MUS) - iachar('0')
      if (gamemode == GM_COMMERCIAL .or. gameversion < GV_ULTIMATE) then
        n = 10 * a + b
        if (n > 35) then
          call pmsg(TXT_CHEAT_NO_SUCH_MUSIC)
          return
        end if
        musnum = MUS_RUNNIN + n - 1
      else
        n = 9 * (a - 1) + (b - 1)
        if (n > 31) then
          call pmsg(TXT_CHEAT_NO_SUCH_MUSIC)
          return
        end if
        musnum = MUS_E1M1 + n
      end if
      if (musnum <= 0 .or. musnum >= NUMMUSIC) call i_error('S_ChangeMusic: Bad music number ' // itoa(musnum))
      call s_changemusic(musnum, .true.)
    case (CHT_CLEV)
      a = cheat_param(1, CHT_CLEV) - iachar('0')
      b = cheat_param(2, CHT_CLEV) - iachar('0')
      if (gamemode == GM_COMMERCIAL) then
        epsd = 1
        map = 10 * a + b
        if (map < 1 .or. map > 40) return
      else
        epsd = a
        map = b
        if (epsd < 1 .or. epsd > 4) return
        if (epsd == 4 .and. gameversion < GV_ULTIMATE) return
        if (map < 1 .or. map > 9) return
      end if
      call pmsg(TXT_CHEAT_CHANGING_LEVEL)
      d_skill = gameskill
      d_episode = epsd
      d_map = map
      gameaction = GA_NEWGAME
    end select
  end subroutine do_cheat

  !> every key going down in a level (and code 0 when the automap closes): 01 sec. 9
  module procedure st_feedcheats
    integer(int32) :: i, k1
    if (netgame) return
    if (gameskill /= SK_NIGHTMARE) then
      ! group 1: first only (iddqd, idfa, idkfa, idmus, noclip)
      do i = 1, 5
        select case (i)
        case (1); k1 = CHT_GOD
        case (2); k1 = CHT_AMMONOKEY
        case (3); k1 = CHT_AMMO
        case (4); k1 = CHT_MUS
        case default
          if (gamemode == GM_COMMERCIAL) then
            k1 = CHT_COMMERCIAL_NOCLIP
          else
            k1 = CHT_NOCLIP
          end if
        end select
        if (cheat_feed(k1, key)) then
          call do_cheat(k1)
          exit
        end if
      end do
      ! group 2: all six
      do i = CHT_POWERUP_V, CHT_POWERUP_L
        if (cheat_feed(i, key)) call do_cheat(i)
      end do
      ! group 3: first only
      do i = 1, 3
        select case (i)
        case (1); k1 = CHT_BEHOLD
        case (2); k1 = CHT_CHOPPERS
        case default; k1 = CHT_MYPOS
        end select
        if (cheat_feed(k1, key)) then
          call do_cheat(k1)
          exit
        end if
      end do
    end if
    if (cheat_feed(CHT_CLEV, key)) call do_cheat(CHT_CLEV)
  end procedure st_feedcheats

  module procedure cheat_check
    done = cheat_feed(idx, key)
  end procedure cheat_check

  module procedure st_responder
    eaten = .false.
    if (ev%type /= EV_KEYDOWN) return
    call st_feedcheats(ev%data1)
  end procedure st_responder

end submodule st_stuff
