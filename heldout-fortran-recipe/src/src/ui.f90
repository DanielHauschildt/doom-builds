! Everything drawn besides the 3D view (chapter 10) and the order of the whole picture.
module ui
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use m_sound
  use p_sim
  use g_game
  use v_video
  use r_render
  use am_map
  implicit none

  logical :: ui_ready = .false.
  integer :: hu_font(33:95) = -1
  integer :: font_height = 7
  ! status bar
  integer(int8) :: stbg(0:SCREENWIDTH*SCREENHEIGHT-1) = 0
  integer(int8) :: backscreen(0:SCREENWIDTH*SCREENHEIGHT-1) = 0
  integer :: lu_tallnum(0:9), lu_shortnum(0:9), lu_tallpercent, lu_minus = -1
  integer :: lu_keys(0:5), lu_armsbg, lu_arms(2:7, 0:1), lu_faces(0:41), lu_stbar = -1, lu_stmbarl, lu_stmbarr
  logical :: st_firsttime = .true.
  integer :: st_old_arms(2:7) = -1, st_old_face = -1, st_old_keys(0:2) = -1
  integer :: st_old_armsbg = -1
  logical :: st_was_fullscreen = .false.
  integer :: st_palette = -1
  integer :: shown_palette = 0
  integer :: usegamma = 0
  ! display state
  integer :: wipegamestate = GS_DEMOSCREEN, oldgamestate = -1
  integer :: borderdrawcount = 0
  logical :: menuactivestate = .false., viewactivestate = .false.
  logical :: inhelpscreens = .false., inhelpscreensstate = .false.
  logical :: devparm = .false.
  integer :: laststage = 0
  ! melt
  integer(int8) :: wipe_old(0:SCREENWIDTH*SCREENHEIGHT-1), wipe_new(0:SCREENWIDTH*SCREENHEIGHT-1)
  integer :: melt_y(0:319)
  logical :: realtime_melt = .false.
  ! hooks into the menu (filled in by the menu module, if any)
  procedure(), pointer :: menu_drawer => null()
  ! chat line of the local player
  logical :: chat_on = .false.
  character(len=80) :: chat_line = ' '
  integer :: chat_len = 0
contains

  subroutine ui_init()
    integer :: i
    character(len=8) :: nm
    do i = 33, 95
      write(nm, '(a,i3.3)') 'STCFN', i
      hu_font(i) = check_num_for_name(nm)
      if (hu_font(i) >= 0) call cache_lump(hu_font(i))
    end do
    if (hu_font(33) >= 0) font_height = pic_height(hu_font(33))
    do i = 0, 9
      lu_tallnum(i) = plump('STTNUM' // achar(48 + i))
      lu_shortnum(i) = plump('STYSNUM' // achar(48 + i))
    end do
    lu_tallpercent = plump('STTPRCNT')
    lu_minus = check_num_for_name('STTMINUS')
    if (lu_minus >= 0) call cache_lump(lu_minus)
    do i = 0, 5
      lu_keys(i) = plump('STKEYS' // achar(48 + i))
    end do
    lu_armsbg = plump('STARMS')
    do i = 2, 7
      lu_arms(i, 0) = plump('STGNUM' // achar(48 + i))
      lu_arms(i, 1) = lu_shortnum(i)
    end do
    call load_faces()
    lu_stbar = check_num_for_name('STBAR')
    if (lu_stbar >= 0) then
      call cache_lump(lu_stbar)
    else
      lu_stmbarl = plump('STMBARL')
      lu_stmbarr = plump('STMBARR')
    end if
    ui_ready = .true.
  end subroutine

  integer function plump(name)
    character(len=*), intent(in) :: name
    plump = get_num_for_name(name)
    call cache_lump(plump)
  end function

  ! picture lump that may be missing (-1)
  integer function olump(name)
    character(len=*), intent(in) :: name
    olump = check_num_for_name(name)
    if (olump >= 0) call cache_lump(olump)
  end function

  subroutine load_faces()
    integer :: p, j, k
    k = 0
    do p = 0, 4
      do j = 0, 2
        lu_faces(k) = plump('STFST' // achar(48 + p) // achar(48 + j)); k = k + 1
      end do
      lu_faces(k) = plump('STFTR' // achar(48 + p) // '0'); k = k + 1
      lu_faces(k) = plump('STFTL' // achar(48 + p) // '0'); k = k + 1
      lu_faces(k) = plump('STFOUCH' // achar(48 + p)); k = k + 1
      lu_faces(k) = plump('STFEVL' // achar(48 + p)); k = k + 1
      lu_faces(k) = plump('STFKILL' // achar(48 + p)); k = k + 1
    end do
    lu_faces(40) = plump('STFGOD0')
    lu_faces(41) = plump('STFDEAD0')
  end subroutine

  ! draw a picture by name (cached)
  subroutine dp(x, y, name)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: name
    call v_draw_patch(x, y, plump(name))
  end subroutine

  subroutine dpl(x, y, l)
    integer, intent(in) :: x, y, l
    call cache_lump(l)
    call v_draw_patch(x, y, l)
  end subroutine

  ! ------------------------------------------------------------------ font (section 0.3)
  integer function text_width(s)
    character(len=*), intent(in) :: s
    integer :: i, c
    text_width = 0
    do i = 1, len(s)
      c = iachar(upper_c(s(i:i)))
      if (c >= 33 .and. c <= 95) then
        if (hu_font(c) >= 0) then
          text_width = text_width + pic_width(hu_font(c))
          cycle
        end if
      end if
      text_width = text_width + 4
    end do
  end function

  character function upper_c(ch)
    character, intent(in) :: ch
    upper_c = ch
    if (ch >= 'a' .and. ch <= 'z') upper_c = achar(iachar(ch) - 32)
  end function

  ! a text line of section 2.1; returns x after the text
  integer function draw_line(x0, y, s, cursor)
    integer, intent(in) :: x0, y
    character(len=*), intent(in) :: s
    logical, intent(in) :: cursor
    integer :: i, c, w, x
    x = x0
    do i = 1, min(len(s), 80)
      c = iachar(upper_c(s(i:i)))
      if (c >= 33 .and. c <= 95 .and. hu_font(min(max(c, 33), 95)) >= 0) then
        w = pic_width(hu_font(c))
        if (x + w > SCREENWIDTH) exit
        call v_draw_patch(x, y, hu_font(c))
        x = x + w
      else
        x = x + 4
        if (x >= SCREENWIDTH) exit
      end if
    end do
    if (cursor) then
      if (x + pic_width(hu_font(95)) <= SCREENWIDTH) call v_draw_patch(x, y, hu_font(95))
    end if
    draw_line = x
  end function

  ! ------------------------------------------------------------------ status bar (section 1)
  subroutine st_copy_rect(x, y, w, h)
    integer, intent(in) :: x, y, w, h
    integer :: r, a
    do r = max(y, 0), min(y + h, SCREENHEIGHT) - 1
      a = r * SCREENWIDTH
      screen(a + max(x, 0):a + min(x + w, SCREENWIDTH) - 1) = stbg(a + max(x, 0):a + min(x + w, SCREENWIDTH) - 1)
    end do
  end subroutine

  subroutine st_num(x, y, num0, digits, font)
    integer, intent(in) :: x, y, num0, digits
    integer, intent(in) :: font(0:9)
    integer :: num, w, h, xx, nd
    logical :: neg
    num = num0
    w = pic_width(font(0)); h = pic_height(font(0))
    neg = num < 0
    if (neg) then
      if (digits == 2 .and. num < -9) then
        num = -9
      else if (digits == 3 .and. num < -99) then
        num = -99
      end if
      num = -num
    end if
    call st_copy_rect(x - digits * w, y, w * digits, h)
    if (num == 1994) return
    xx = x
    if (num == 0) call v_draw_patch(xx - w, y, font(0))
    nd = digits
    do while (num /= 0 .and. nd > 0)
      xx = xx - w
      call v_draw_patch(xx, y, font(mod(num, 10)))
      num = num / 10
      nd = nd - 1
    end do
    if (neg .and. lu_minus >= 0) call v_draw_patch(xx - 8, y, lu_minus)
  end subroutine

  subroutine st_multicon(x, y, newi, oldi, lumps, refresh)
    integer, intent(in) :: x, y, newi
    integer, intent(inout) :: oldi
    integer, intent(in) :: lumps(0:)
    logical, intent(in) :: refresh
    integer :: l
    if ((oldi /= newi .or. refresh) .and. newi /= -1) then
      if (oldi /= -1) then
        l = lumps(oldi)
        call st_copy_rect(x - pic_left(l), y - pic_top(l), pic_width(l), pic_height(l))
      end if
      call v_draw_patch(x, y, lumps(newi))
      oldi = newi
    end if
  end subroutine

  integer function face_index()
    integer :: base
    select case (face_kind)
    case (FACE_GOD)
      face_index = 40
      return
    case (FACE_DEAD)
      face_index = 41
      return
    end select
    base = face_pain * 8
    select case (face_kind)
    case (FACE_STRAIGHT); face_index = base + face_num
    case (FACE_TURNA); face_index = base + 3
    case (FACE_TURNB); face_index = base + 4
    case (FACE_OUCH); face_index = base + 5
    case (FACE_GRIN); face_index = base + 6
    case default; face_index = base + 7
    end select
  end function

  subroutine st_refresh_background()
    integer :: l
    if (lu_stbar >= 0) then
      call v_draw_patch_buf(stbg, 0, 168, lu_stbar, .false.)
    else
      call v_draw_patch_buf(stbg, 0, 168, lu_stmbarl, .false.)
      call v_draw_patch_buf(stbg, 104, 168, lu_stmbarr, .false.)
    end if
    if (netgame) then
      l = plump('STFB' // achar(48 + startup_consoleplayer))
      call v_draw_patch_buf(stbg, 143, 168, l, .false.)
    end if
    screen(168 * SCREENWIDTH:) = stbg(168 * SCREENWIDTH:)
  end subroutine

  subroutine st_drawer(fullscreen, refresh0)
    logical, intent(in) :: fullscreen, refresh0
    logical :: baron, refresh
    integer :: p, i, ammo, keyv, armsv, fr
    integer, parameter :: AMMOY(0:3) = [173, 179, 191, 185]
    integer, parameter :: ARMX(2:7) = [111, 123, 135, 111, 123, 135], ARMY(2:7) = [172, 172, 172, 182, 182, 182]
    p = consoleplayer
    if (st_fullredraw) then
      ! the local body was created: widgets start anew
      st_fullredraw = .false.
      st_firsttime = .true.
      st_old_arms = -1; st_old_face = -1; st_old_keys = -1; st_old_armsbg = -1
      st_palette = -1
      call set_palette(0)
    end if
    baron = .not. fullscreen .or. automapactive
    st_firsttime = st_firsttime .or. refresh0
    call st_palette_stuff()
    refresh = st_firsttime
    if (st_firsttime) then
      st_firsttime = .false.
      if (baron) call st_refresh_background()
    end if
    if (.not. baron) return
    ! ready ammo
    if (wi_ammo(players(p)%readyweapon) == AM_NOAMMO) then
      ammo = 1994
    else
      ammo = players(p)%ammo(wi_ammo(players(p)%readyweapon))
    end if
    call st_num(44, 171, ammo, 3, lu_tallnum)
    do i = 0, 3
      call st_num(288, AMMOY(i), players(p)%ammo(i), 3, lu_shortnum)
      call st_num(314, AMMOY(i), players(p)%maxammo(i), 3, lu_shortnum)
    end do
    if (refresh) call v_draw_patch(90, 171, lu_tallpercent)
    call st_num(90, 171, players(p)%health, 3, lu_tallnum)
    if (refresh) call v_draw_patch(221, 171, lu_tallpercent)
    call st_num(221, 171, players(p)%armorpoints, 3, lu_tallnum)
    ! arms panel
    armsv = merge(1, 0, deathmatch == 0)
    if (armsv /= st_old_armsbg .or. refresh) then
      if (armsv == 1) then
        call v_draw_patch(104, 168, lu_armsbg)
      else
        call st_copy_rect(104 - pic_left(lu_armsbg), 168 - pic_top(lu_armsbg), pic_width(lu_armsbg), &
          pic_height(lu_armsbg))
      end if
      st_old_armsbg = armsv
    end if
    if (deathmatch == 0) then
      do i = 2, 7
        call st_multicon(ARMX(i), ARMY(i), merge(1, 0, players(p)%weaponowned(i - 1)), st_old_arms(i), &
          lu_arms(i, :), refresh)
      end do
    end if
    call st_multicon(143, 168, face_index(), st_old_face, lu_faces, refresh)
    do i = 0, 2
      keyv = -1
      if (players(p)%cards(i + 1)) keyv = i
      if (players(p)%cards(i + 4)) keyv = i + 3
      call st_multicon(239, 171 + 10 * i, keyv, st_old_keys(i), lu_keys, refresh)
    end do
    if (deathmatch /= 0) then
      fr = 0
      do i = 0, 3
        if (i /= p) fr = fr + players(p)%frags(i)
      end do
      fr = fr - players(p)%frags(p)
      call st_num(138, 171, fr, 2, lu_tallnum)
    end if
  end subroutine

  subroutine st_palette_stuff()
    integer :: p, cnt, bzc, pal
    p = consoleplayer
    cnt = players(p)%damagecount
    if (players(p)%powers(PW_STRENGTH) /= 0) then
      bzc = 12 - shifta(players(p)%powers(PW_STRENGTH), 6)
      if (bzc > cnt) cnt = bzc
    end if
    if (cnt /= 0) then
      pal = shifta(cnt + 7, 3)
      if (pal >= 8) pal = 7
      pal = pal + 1
    else if (players(p)%bonuscount /= 0) then
      pal = shifta(players(p)%bonuscount + 7, 3)
      if (pal >= 4) pal = 3
      pal = pal + 9
    else if (players(p)%powers(PW_IRONFEET) > 4 * 32 .or. iand(players(p)%powers(PW_IRONFEET), 8) /= 0) then
      pal = 13
    else
      pal = 0
    end if
    if (pal /= st_palette) then
      st_palette = pal
      call set_palette(pal)
    end if
  end subroutine

  subroutine set_palette(n)
    integer, intent(in) :: n
    shown_palette = n
  end subroutine

  ! 32-bit pixels 0x00RRGGBB of the screen through palette and gamma (chapter 09 section 1.3)
  subroutine screen_to_rgb(out)
    integer(int32), intent(out) :: out(0:SCREENWIDTH*SCREENHEIGHT-1)
    integer(int32) :: lut(0:255)
    integer :: i, r, g, b, base
    base = shown_palette * 768
    do i = 0, 255
      r = GAMMA_DATA(usegamma * 256 + iand(int(playpal(base + 3 * i)), 255) + 1)
      g = GAMMA_DATA(usegamma * 256 + iand(int(playpal(base + 3 * i + 1)), 255) + 1)
      b = GAMMA_DATA(usegamma * 256 + iand(int(playpal(base + 3 * i + 2)), 255) + 1)
      r = iand(r, 252); g = iand(g, 252); b = iand(b, 252)
      lut(i) = ior(ior(shiftl(r, 16), shiftl(g, 8)), b)
    end do
    do i = 0, SCREENWIDTH * SCREENHEIGHT - 1
      out(i) = lut(iand(int(screen(i)), 255))
    end do
  end subroutine

  ! ------------------------------------------------------------------ messages (section 2)
  subroutine hu_erase()
    integer :: y
    if (automapactive .or. viewwindowx == 0) return
    do y = 0, font_height
      call erase_row(y)
    end do
    if (chat_on) then
      do y = font_height + 1, 2 * font_height + 1
        call erase_row(y)
      end do
    end if
  contains
    subroutine erase_row(yy)
      integer, intent(in) :: yy
      integer :: o
      o = yy * SCREENWIDTH
      if (yy < viewwindowy .or. yy >= viewwindowy + vheight) then
        screen(o:o + SCREENWIDTH - 1) = backscreen(o:o + SCREENWIDTH - 1)
      else
        screen(o:o + viewwindowx - 1) = backscreen(o:o + viewwindowx - 1)
        o = o + viewwindowx + viewwidth
        screen(o:o + viewwindowx - 1) = backscreen(o:o + viewwindowx - 1)
      end if
    end subroutine
  end subroutine

  subroutine hu_drawer()
    integer :: x
    if (hu_on .and. allocated(hu_text)) x = draw_line(0, 0, hu_text, .false.)
    if (chat_on) x = draw_line(0, font_height + 1, chat_line(1:chat_len), .true.)
    if (automapactive) x = draw_line(0, 167 - font_height, map_title(), .false.)
  end subroutine

  function map_title() result(s)
    character(len=:), allocatable :: s
    character(len=16) :: k
    if (gamemode == ED_COMMERCIAL) then
      if (gamemap >= 33) then
        s = ''
        return
      end if
      write(k, '(a,i2.2)') 'title MAP', gamemap
    else
      if (gameepisode == 5) then
        s = txt('title episode 5')
        return
      end if
      write(k, '(a,i0,a,i0)') 'title E', gameepisode, 'M', gamemap
    end if
    s = txt(trim(k))
  end function

  ! ------------------------------------------------------------------ view border (chapter 09 section 14.1)
  subroutine fill_back_screen()
    integer :: fl, x, y, l, t, r, b
    if (scaledviewwidth == SCREENWIDTH) return
    if (gamemode == ED_COMMERCIAL) then
      fl = get_num_for_name('GRNROCK')
    else
      fl = get_num_for_name('FLOOR7_2')
    end if
    call cache_lump(fl)
    do y = 0, 167
      do x = 0, SCREENWIDTH - 1
        backscreen(y * SCREENWIDTH + x) = int(lbyte(fl, iand(y, 63) * 64 + iand(x, 63)), int8)
      end do
    end do
    l = viewwindowx; r = viewwindowx + scaledviewwidth - 1
    t = viewwindowy; b = viewwindowy + vheight - 1
    do x = l, r, 8
      call v_draw_patch_buf(backscreen, x, t - 8, plump('BRDR_T'), .false.)
      call v_draw_patch_buf(backscreen, x, b + 1, plump('BRDR_B'), .false.)
    end do
    do y = t, b, 8
      call v_draw_patch_buf(backscreen, l - 8, y, plump('BRDR_L'), .false.)
      call v_draw_patch_buf(backscreen, r + 1, y, plump('BRDR_R'), .false.)
    end do
    call v_draw_patch_buf(backscreen, l - 8, t - 8, plump('BRDR_TL'), .false.)
    call v_draw_patch_buf(backscreen, r + 1, t - 8, plump('BRDR_TR'), .false.)
    call v_draw_patch_buf(backscreen, l - 8, b + 1, plump('BRDR_BL'), .false.)
    call v_draw_patch_buf(backscreen, r + 1, b + 1, plump('BRDR_BR'), .false.)
  end subroutine

  subroutine draw_view_border()
    integer :: top, side, ofs, i
    if (scaledviewwidth == SCREENWIDTH) return
    top = (168 - vheight) / 2
    side = (SCREENWIDTH - scaledviewwidth) / 2
    screen(0:top * SCREENWIDTH + side - 1) = backscreen(0:top * SCREENWIDTH + side - 1)
    ofs = (vheight + top) * SCREENWIDTH - side
    screen(ofs:ofs + top * SCREENWIDTH + side - 1) = backscreen(ofs:ofs + top * SCREENWIDTH + side - 1)
    ofs = top * SCREENWIDTH + SCREENWIDTH - side
    do i = 1, vheight - 1
      screen(ofs:ofs + 2 * side - 1) = backscreen(ofs:ofs + 2 * side - 1)
      ofs = ofs + SCREENWIDTH
    end do
  end subroutine

  ! ------------------------------------------------------------------ intermission drawing (sections 5.3 to 5.7)
  integer function wi_num(x0, y, n0, digits0)
    integer, intent(in) :: x0, y, n0, digits0
    integer :: fw, n, digits, t, x
    logical :: neg
    fw = pic_width(plump('WINUM0'))
    n = n0; digits = digits0; x = x0
    if (digits < 0) then
      if (n == 0) then
        digits = 1
      else
        digits = 0
        t = n
        do while (t /= 0)
          t = t / 10
          digits = digits + 1
        end do
      end if
    end if
    neg = n < 0
    if (neg) n = -n
    if (n == 1994) then
      wi_num = 0
      return
    end if
    do while (digits > 0)
      digits = digits - 1
      x = x - fw
      call dp(x, y, 'WINUM' // achar(48 + mod(n, 10)))
      n = n / 10
    end do
    if (neg .and. check_num_for_name('WIMINUS') >= 0) then
      x = x - 8
      call dp(x, y, 'WIMINUS')
    end if
    wi_num = x
  end function

  subroutine wi_percent(x, y, p)
    integer, intent(in) :: x, y, p
    integer :: d
    if (p < 0) return
    call dp(x, y, 'WIPCNT')
    d = wi_num(x, y, p, -1)
  end subroutine

  subroutine wi_time(x0, y, t)
    integer, intent(in) :: x0, y, t
    integer :: x, dv, n
    if (t < 0) return
    x = x0
    if (t <= 61 * 59) then
      dv = 1
      do
        n = mod(t / dv, 60)
        x = wi_num(x, y, n, 2) - pic_width(plump('WICOLON'))
        dv = dv * 60
        if (dv == 60 .or. t / dv /= 0) call dp(x, y, 'WICOLON')
        if (t / dv == 0) exit
      end do
    else
      call dp(x - pic_width(plump('WISUCKS')), y, 'WISUCKS')
    end if
  end subroutine

  integer function lname_lump(m)
    integer, intent(in) :: m
    character(len=8) :: nm
    if (gamemode == ED_COMMERCIAL) then
      write(nm, '(a,i2.2)') 'CWILV', m
    else
      write(nm, '(a,i1,i1)') 'WILV', wm_epsd, m
    end if
    lname_lump = plump(trim(nm))
  end function

  subroutine wi_draw_lf()
    integer :: y, l
    y = 2
    if (gamemode /= ED_COMMERCIAL .or. wm_last < 32) then
      l = lname_lump(wm_last)
      call v_draw_patch((SCREENWIDTH - pic_width(l)) / 2, y, l)
      y = y + (5 * pic_height(l)) / 4
    else if (wm_last > 32) then
      call fatal('WI_drawLF: bad map')
    end if
    l = plump('WIF')
    call v_draw_patch((SCREENWIDTH - pic_width(l)) / 2, y, l)
  end subroutine

  subroutine wi_draw_el()
    integer :: y, l
    if (gamemode == ED_COMMERCIAL .and. wm_next == 30) return
    y = 2
    l = plump('WIENTER')
    call v_draw_patch((SCREENWIDTH - pic_width(l)) / 2, y, l)
    l = lname_lump(wm_next)
    y = y + (5 * pic_height(l)) / 4
    call v_draw_patch((SCREENWIDTH - pic_width(l)) / 2, y, l)
  end subroutine

  subroutine wi_background()
    character(len=8) :: nm
    integer :: i, l
    integer, parameter :: AX1(0:9) = [224, 184, 112, 72, 88, 64, 192, 136, 80, 64]
    integer, parameter :: AY1(0:9) = [104, 160, 136, 112, 96, 48, 40, 16, 16, 24]
    integer, parameter :: AX3(0:5) = [104, 40, 160, 104, 120, 40], AY3(0:5) = [168, 136, 96, 80, 32, 0]
    if (gamemode == ED_COMMERCIAL .or. (gamemode == ED_RETAIL .and. wm_epsd >= 3)) then
      call dp(0, 0, 'INTERPIC')
    else
      write(nm, '(a,i1)') 'WIMAP', wm_epsd
      call dp(0, 0, trim(nm))
    end if
    if (gamemode == ED_COMMERCIAL .or. wm_epsd > 2) return
    do i = 0, WA_COUNT(wm_epsd + 1) - 1
      if (wa_ctr(i) < 0) cycle
      if (wm_epsd == 1 .and. i == 8) then
        write(nm, '(a,i1,i2.2,i2.2)') 'WIA', wm_epsd, 4, wa_ctr(i)
      else
        write(nm, '(a,i1,i2.2,i2.2)') 'WIA', wm_epsd, i, wa_ctr(i)
      end if
      l = plump(nm)
      select case (wm_epsd)
      case (0); call v_draw_patch(AX1(i), AY1(i), l)
      case (1)
        if (i == 7) then
          call v_draw_patch(192, 144, l)
        else
          call v_draw_patch(128, 136, l)
        end if
      case (2); call v_draw_patch(AX3(i), AY3(i), l)
      end select
    end do
  end subroutine

  subroutine wi_drawer()
    select case (wi_state)
    case (WI_STATCOUNT)
      if (deathmatch /= 0) then
        call wi_draw_dm()
      else if (netgame) then
        call wi_draw_net()
      else
        call wi_draw_sp()
      end if
    case (WI_SHOWNEXTLOC)
      call wi_draw_next_loc()
    case default
      snl_pointeron = .true.
      call wi_draw_next_loc()
    end select
  end subroutine

  subroutine wi_draw_sp()
    integer :: lh
    lh = (3 * pic_height(plump('WINUM0'))) / 2
    call wi_background()
    call wi_draw_lf()
    call dp(50, 50, 'WIOSTK')
    call wi_percent(270, 50, cnt_kills(0))
    call dp(50, 50 + lh, 'WIOSTI')
    call wi_percent(270, 50 + lh, cnt_items(0))
    call dp(50, 50 + 2 * lh, 'WISCRT2')
    call wi_percent(270, 50 + 2 * lh, cnt_secret(0))
    call dp(16, 168, 'WITIME')
    call wi_time(144, 168, cnt_time)
    if (wm_epsd < 3) then
      call dp(176, 168, 'WIPAR')
      call wi_time(304, 168, cnt_par)
    end if
  end subroutine

  subroutine wi_draw_net()
    integer :: sx, pw, y, x, i, l, d, items
    call wi_background()
    call wi_draw_lf()
    pw = pic_width(plump('WIPCNT'))
    sx = 32 + pic_width(plump('STFST01')) / 2
    if (dofrags == 0) sx = sx + 32
    call v_draw_patch(sx + 64 - pic_width(plump('WIOSTK')), 50, plump('WIOSTK'))
    items = olump('WIOBJ')
    if (items < 0) items = plump('WIOSTI')
    call v_draw_patch(sx + 128 - pic_width(items), 50, items)
    call v_draw_patch(sx + 192 - pic_width(plump('WIOSTS')), 50, plump('WIOSTS'))
    if (dofrags /= 0) call v_draw_patch(sx + 256 - pic_width(plump('WIFRGS')), 50, plump('WIFRGS'))
    y = 50 + pic_height(plump('WIOSTK'))
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      x = sx
      l = plump('STPB' // achar(48 + i))
      call v_draw_patch(x - pic_width(l), y, l)
      if (i == wm_pnum) call v_draw_patch(x - pic_width(l), y, plump('STFST01'))
      x = x + 64
      call wi_percent(x - pw, y + 10, cnt_kills(i))
      x = x + 64
      call wi_percent(x - pw, y + 10, cnt_items(i))
      x = x + 64
      call wi_percent(x - pw, y + 10, cnt_secret(i))
      x = x + 64
      if (dofrags /= 0) d = wi_num(x, y + 10, cnt_frags(i), -1)
      y = y + 33
    end do
  end subroutine

  subroutine wi_draw_dm()
    integer :: x, y, i, j, l, w, d
    call wi_background()
    call wi_draw_lf()
    l = plump('WIMSTT')
    call v_draw_patch(269 - pic_width(l) / 2, 45, l)
    call dp(10, 100, 'WIKILRS')
    call dp(5, 50, 'WIVCTMS')
    x = 82; y = 68
    do i = 0, 3
      if (playeringame(i)) then
        l = plump('STPB' // achar(48 + i))
        call v_draw_patch(x - pic_width(l) / 2, 35, l)
        call v_draw_patch(42 - pic_width(l) / 2, y, l)
        if (i == wm_pnum) then
          call v_draw_patch(x - pic_width(l) / 2, 35, plump('STFDEAD0'))
          call v_draw_patch(42 - pic_width(l) / 2, y, plump('STFST01'))
        end if
      end if
      x = x + 40; y = y + 33
    end do
    y = 78
    w = pic_width(plump('WINUM0'))
    do i = 0, 3
      x = 82
      if (playeringame(i)) then
        do j = 0, 3
          if (playeringame(j)) d = wi_num(x + w, y, dm_frags(j, i), 2)
          x = x + 40
        end do
        d = wi_num(269 + w, y, dm_totals(i), 2)
      end if
      y = y + 33
    end do
  end subroutine

  subroutine wi_draw_next_loc()
    integer :: last, i
    integer, parameter :: NX(0:8, 0:2) = reshape([185, 148, 69, 209, 116, 166, 71, 135, 71, &
         254, 97, 188, 128, 214, 133, 208, 148, 235, 156, 48, 174, 265, 130, 279, 198, 140, 281], [9, 3])
    integer, parameter :: NY(0:8, 0:2) = reshape([164, 143, 122, 102, 89, 55, 56, 29, 24, &
         25, 50, 64, 78, 92, 130, 136, 140, 158, 168, 154, 95, 75, 48, 23, 48, 25, 136], [9, 3])
    call wi_background()
    if (gamemode /= ED_COMMERCIAL) then
      if (wm_epsd > 2) then
        call wi_draw_el()
        return
      end if
      if (wm_last == 8) then
        last = wm_next - 1
      else
        last = wm_last
      end if
      do i = 0, last
        call on_node(i, plump('WISPLAT'), -1)
      end do
      if (wm_didsecret) call on_node(8, plump('WISPLAT'), -1)
      if (snl_pointeron) call on_node(wm_next, plump('WIURH0'), plump('WIURH1'))
    end if
    if (gamemode /= ED_COMMERCIAL .or. wm_next /= 30) call wi_draw_el()
  contains
    subroutine on_node(n, c0, c1)
      integer, intent(in) :: n, c0, c1
      integer :: k, c, lf, tp
      do k = 0, 1
        c = merge(c0, c1, k == 0)
        if (c < 0) return
        lf = NX(n, wm_epsd) - pic_left(c)
        tp = NY(n, wm_epsd) - pic_top(c)
        if (lf >= 0 .and. lf + pic_width(c) < SCREENWIDTH .and. tp >= 0 .and. tp + pic_height(c) < SCREENHEIGHT) then
          call v_draw_patch(NX(n, wm_epsd), NY(n, wm_epsd), c)
          return
        end if
      end do
    end subroutine
  end subroutine

  ! ------------------------------------------------------------------ finale drawing (section 6)
  subroutine f_drawer()
    integer :: l
    if (finalestage == 2) then
      call f_cast_drawer()
      return
    end if
    if (finalestage == 0) then
      call f_text_write()
      return
    end if
    select case (gameepisode)
    case (1)
      if (gameversion >= GV_ULTIMATE) then
        call dp(0, 0, 'CREDIT')
      else
        call dp(0, 0, 'HELP2')
      end if
    case (2)
      call dp(0, 0, 'VICTORY2')
    case (3)
      call f_bunny_scroll()
    case (4)
      call dp(0, 0, 'ENDPIC')
    end select
    l = 0
  end subroutine

  subroutine f_text_write()
    integer :: fl, x, y, cnt, i, c, w, cx, cy
    fl = get_num_for_name(finaleflat)
    call cache_lump(fl)
    do y = 0, SCREENHEIGHT - 1
      do x = 0, SCREENWIDTH - 1
        screen(y * SCREENWIDTH + x) = int(lbyte(fl, iand(y, 63) * 64 + iand(x, 63)), int8)
      end do
    end do
    cx = 10; cy = 10
    cnt = (finalecount - 10) / 3
    if (cnt < 0) cnt = 0
    do i = 1, len(finaletext)
      if (cnt == 0) exit
      cnt = cnt - 1
      if (finaletext(i:i) == achar(10)) then
        cx = 10
        cy = cy + 11
        cycle
      end if
      c = iachar(upper_c(finaletext(i:i)))
      if (c < 33 .or. c > 95) then
        cx = cx + 4
        cycle
      end if
      w = pic_width(hu_font(c))
      if (cx + w > SCREENWIDTH) exit
      call v_draw_patch(cx, cy, hu_font(c))
      cx = cx + w
    end do
  end subroutine

  subroutine f_bunny_scroll()
    integer :: scrolled, x, p1, p2, stage
    character(len=8) :: nm
    p1 = plump('PFUB2'); p2 = plump('PFUB1')
    scrolled = 320 - (finalecount - 230) / 2
    if (scrolled > 320) scrolled = 320
    if (scrolled < 0) scrolled = 0
    do x = 0, SCREENWIDTH - 1
      if (x + scrolled < 320) then
        call patch_col(x, p1, x + scrolled)
      else
        call patch_col(x, p2, x + scrolled - 320)
      end if
    end do
    if (finalecount < 1130) return
    if (finalecount < 1180) then
      call dp(108, 68, 'END0')
      laststage = 0
      return
    end if
    stage = (finalecount - 1180) / 5
    if (stage > 6) stage = 6
    if (stage > laststage) then
      call s_start_sound(0, SFX_PISTOL)
      laststage = stage
    end if
    write(nm, '(a,i1)') 'END', stage
    call dp(108, 68, trim(nm))
  end subroutine

  subroutine patch_col(x, l, col)
    integer, intent(in) :: x, l, col
    integer :: ofs, top, n, i
    if (col < 0 .or. col >= pic_width(l)) return
    ofs = llong(l, 8 + 4 * col)
    do
      top = lbyte(l, ofs)
      if (top == 255) exit
      n = lbyte(l, ofs + 1)
      do i = 0, n - 1
        if (top + i < SCREENHEIGHT) screen((top + i) * SCREENWIDTH + x) = int(lbyte(l, ofs + 3 + i), int8)
      end do
      ofs = ofs + n + 4
      if (ofs >= size(lcache(l)%d)) exit
    end do
  end subroutine

  subroutine f_cast_drawer()
    integer :: bg, x, sprite, frame, l
    character(len=:), allocatable :: name
    bg = get_num_for_name(trim(bg_value(11)))
    call dpl(0, 0, bg)
    name = txt(trim(cast_key(castnum)))
    x = 160 - text_width(name) / 2
    x = draw_line(x, 180, name, .false.)
    sprite = st_sprite(caststate)
    frame = iand(st_frame(caststate), 32767)
    if (frame >= spr_numframes(sprite)) return
    l = spr_lump(0, frame, sprite)
    call cache_lump(l)
    if (spr_flip(0, frame, sprite)) then
      call v_draw_patch_flipped(160, 170, l)
    else
      call v_draw_patch(160, 170, l)
    end if
  end subroutine

  ! ------------------------------------------------------------------ melt (section 7)
  subroutine melt_init()
    integer :: i, r, prev
    integer :: tmp(0:319)
    tmp(0) = -mod(m_random(), 16)
    do i = 1, 319
      r = mod(m_random(), 3) - 1
      tmp(i) = tmp(i - 1) + r
      if (tmp(i) > 0) then
        tmp(i) = 0
      else if (tmp(i) == -16) then
        tmp(i) = -15
      end if
    end do
    prev = 0
    melt_y(0:159) = tmp(0:159)
  end subroutine

  ! one step; returns true if any strip changed
  logical function melt_step()
    integer :: i, dy
    melt_step = .false.
    do i = 0, 159
      if (melt_y(i) < 0) then
        melt_y(i) = melt_y(i) + 1
        melt_step = .true.
      else if (melt_y(i) < 200) then
        if (melt_y(i) < 16) then
          dy = melt_y(i) + 1
        else
          dy = 8
        end if
        if (melt_y(i) + dy >= 200) dy = 200 - melt_y(i)
        melt_y(i) = melt_y(i) + dy
        melt_step = .true.
      end if
    end do
  end function

  subroutine melt_compose()
    integer :: i, x, y, v
    do i = 0, 159
      v = max(melt_y(i), 0)
      do x = 2 * i, 2 * i + 1
        do y = 0, v - 1
          screen(y * SCREENWIDTH + x) = wipe_new(y * SCREENWIDTH + x)
        end do
        do y = v, SCREENHEIGHT - 1
          screen(y * SCREENWIDTH + x) = wipe_old((y - v) * SCREENWIDTH + x)
        end do
      end do
    end do
  end subroutine

  ! -devparm: dots in row 199 for the tics since the last picture (chapter 09 section 1.3)
  subroutine dev_dots()
    integer(int64), save :: lasttic = -1
    integer(int64) :: t
    integer :: n, i
    t = now_tics()
    if (lasttic < 0) lasttic = t
    n = int(min(t - lasttic, 20_int64))
    lasttic = t
    do i = 0, 19
      if (i < n) then
        screen(199 * SCREENWIDTH + 4 * i) = int(-1, int8)
      else
        screen(199 * SCREENWIDTH + 4 * i) = 0
      end if
    end do
  end subroutine

  ! ------------------------------------------------------------------ the whole picture (section 0.4)
  subroutine display()
    logical :: wipe, redrawsbar, fullscreen_now, changed
    integer :: y
    integer(int64) :: t0, t1
    external :: platform_present, platform_wait
    if (.not. ui_ready) call ui_init()
    redrawsbar = .false.
    if (wipe_request) then
      wipe_request = .false.
      wipegamestate = -1
    end if
    if (setsizeneeded) then
      call r_execute_set_view_size()
      oldgamestate = -1
      borderdrawcount = 3
    end if
    wipe = gamestate /= wipegamestate
    if (wipe) wipe_old = screen
    if (gamestate == GS_LEVEL .and. gametic /= 0) call hu_erase()
    select case (gamestate)
    case (GS_LEVEL)
      if (gametic /= 0) then
        fullscreen_now = vheight == SCREENHEIGHT
        if (wipe .or. (.not. fullscreen_now .and. st_was_fullscreen)) redrawsbar = .true.
        if (inhelpscreensstate .and. .not. inhelpscreens) redrawsbar = .true.
        if (automapactive) call am_drawer()
        if (am_st_refresh) then
          am_st_refresh = .false.
          redrawsbar = .true.
        end if
        call st_drawer(fullscreen_now, redrawsbar)
        st_was_fullscreen = fullscreen_now
      end if
    case (GS_INTERMISSION)
      call wi_drawer()
    case (GS_FINALE)
      call f_drawer()
    case (GS_DEMOSCREEN)
      call dp(0, 0, trim(pagename))
    end select
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. gametic /= 0) call r_render_player_view(displayplayer)
    if (gamestate == GS_LEVEL .and. gametic /= 0) call hu_drawer()
    if (gamestate /= oldgamestate .and. gamestate /= GS_LEVEL) then
      call set_palette(0)
      st_palette = -1
    end if
    if (gamestate == GS_LEVEL .and. oldgamestate /= GS_LEVEL) then
      viewactivestate = .false.
      call fill_back_screen()
    end if
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. scaledviewwidth /= SCREENWIDTH) then
      if (menuactive .or. menuactivestate .or. .not. viewactivestate) borderdrawcount = 3
      if (borderdrawcount /= 0) then
        call draw_view_border()
        borderdrawcount = borderdrawcount - 1
      end if
    end if
    menuactivestate = menuactive
    viewactivestate = viewactive
    inhelpscreensstate = inhelpscreens
    oldgamestate = gamestate
    wipegamestate = gamestate
    if (paused) then
      if (automapactive) then
        y = 4
      else
        y = viewwindowy + 4
      end if
      call dp(viewwindowx + (scaledviewwidth - 68) / 2, y, 'M_PAUSE')
    end if
    if (associated(menu_drawer)) call menu_drawer()
    if (devparm) call dev_dots()
    if (.not. wipe) then
      call platform_present()
      return
    end if
    ! melt
    wipe_new = screen
    screen = wipe_old
    call melt_init()
    if (.not. realtime_melt) then
      screen = wipe_new
      call platform_present()
      return
    end if
    t0 = now_tics() - 1
    do
      do
        t1 = now_tics()
        if (t1 > t0) exit
        call platform_wait()
      end do
      changed = .false.
      do while (t0 < t1)
        if (melt_step()) changed = .true.
        t0 = t0 + 1
      end do
      call melt_compose()
      if (associated(menu_drawer)) call menu_drawer()
      call platform_present()
      if (.not. changed) exit
    end do
    screen = wipe_new
  end subroutine
  logical function has_opt(o)
    character(len=*), intent(in) :: o
    integer :: i
    character(len=64) :: a
    has_opt = .false.
    do i = 1, command_argument_count()
      call get_command_argument(i, a)
      if (upper(trim(a)) == o) has_opt = .true.
    end do
  end function

  logical function devparm_opt()
    integer :: i, n
    character(len=64) :: a
    devparm_opt = .false.
    n = command_argument_count()
    do i = 1, n
      call get_command_argument(i, a)
      if (upper(trim(a)) == '-DEVPARM') devparm_opt = .true.
    end do
  end function
end module ui

subroutine d_display()
  use ui
  call display()
end subroutine

! developer mode, F1: the picture as DOOMnn.ppm, the first free number from 00 to 99
subroutine take_screenshot()
  use ui
  integer(int32) :: rgb(0:63999)
  integer(int8) :: b(0:3*64000-1)
  integer :: i, u, n
  logical :: ex
  character(len=12) :: fn
  do n = 0, 99
    write(fn, '(a,i2.2,a)') 'DOOM', n, '.ppm'
    inquire(file=fn, exist=ex)
    if (.not. ex) exit
  end do
  if (n > 99) call fatal('M_ScreenShot: Couldn''t create a PPM')
  call screen_to_rgb(rgb)
  do i = 0, 63999
    b(3*i) = int(iand(shiftr(rgb(i), 16), 255), int8)
    b(3*i+1) = int(iand(shiftr(rgb(i), 8), 255), int8)
    b(3*i+2) = int(iand(rgb(i), 255), int8)
  end do
  open(newunit=u, file=fn, access='stream', form='unformatted', status='replace')
  write(u) 'P6' // achar(10) // '320 200' // achar(10) // '255' // achar(10), b
  close(u)
end subroutine

subroutine video_startup(pwad)
  use ui
  logical, intent(in) :: pwad
  call v_init()
  call r_init_data(pwad)
  devparm = devparm_opt()
  if (has_opt('-LEFT')) viewangleoffset = ANG90
  if (has_opt('-RIGHT')) viewangleoffset = ANG270
  call ui_init()
end subroutine
