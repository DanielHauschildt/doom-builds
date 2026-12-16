! Status bar, messages, automap (chapter 10 §1 to §3, VARIANT §7).
module m_ui
  use m_sim
  use m_draw
  use m_ctl
  use m_deh
  use m_know
  implicit none
  public
  ! status bar
  integer :: facetime = 0, facerank = 0, firecount = -1, oldhealth = -1, lastrnd = 0, oldpalette = -1, shownpal = 0
  character(len=8) :: face = 'STFST00', oldface = ''
  logical :: oldown(0:8) = .false., st_first = .true., haveholes(6) = .false., armsold(6) = .false.
  integer :: oldkey(0:2) = -1
  logical :: emptymade = .false.
  integer :: helpstate = 0                                 ! 2: a help page is shown, 1: it has just gone
  ! messages
  character(len=80) :: hudline = '', chatline = '', titleline = ''
  integer :: hudlen = 0, hudtime = 0, chatlen = 0, titlelen = 0
  logical :: hudon = .false., protected = .false., chaton = .false.
  character(len=:), allocatable :: lastmsg
  character(len=1) :: chatq(0:127) = ' '
  integer :: chathead = 0, chattail = 0, selftalk = 0
  integer :: chatdest(0:3) = 0, inlen(0:3) = 0
  character(len=80) :: inline(0:3) = ''
  character(len=40) :: macros(0:9) = [character(len=40) :: 'No', "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", 'Help!', 'You suck!', &
    'Next time, scumbag...', 'Come here!', "I'll take care of it.", 'Yes']
  ! automap
  integer :: am_scale = 13107, am_inv = 0, am_x = 0, am_y = 0, am_w = 0, am_h = 0, am_min = 0, am_minx = 0, am_miny = 0, am_maxx = 0, am_maxy = 0
  integer :: am_pan(2) = 0, am_zoom = FU, am_ox = MAXINT, am_oy = MAXINT, am_map = -1, am_ep = -1, am_cheat = 0, am_prog = 0
  integer :: am_sx = 0, am_sy = 0, am_sw = 0, am_sh = 0, am_mark(2, 0:9) = -1, am_nmark = 0
  logical :: am_follow = .true., am_grid = .false., am_big = .false., am_marked(0:9) = .false.
  logical :: am_fullbar = .false., am_fed = .false.        ! the bar is to be drawn completely; the cheats are to get a key 0
contains
  ! ------------------------------------------------------------------ status bar
  subroutine st_start()                                    ! the local player's body was created
    st_first = .true.; face = 'STFST00'; oldface = ''; oldhealth = -1; oldown = pl(lplayer)%own; oldpalette = -1; shownpal = 0
    haveholes = .false.; oldkey = -1
  end subroutine st_start
  subroutine st_tick()
    integer :: r, p, an, d
    logical :: grin, r1
    character(len=1) :: c
    r = m_rnd()
    associate (q => pl(lplayer))
      p = (100 - min(100, q%health))*5/101; c = achar(48 + p)
      if (facerank < 10 .and. q%health == 0) then; facerank = 9; face = 'STFDEAD0'; facetime = 1; end if
      if (facerank < 9 .and. q%bonus /= 0) then
        grin = any(oldown .neqv. q%own); oldown = q%own
        if (grin) then; facerank = 8; facetime = 70; face = 'STFEVL'//c; end if
      end if
      if (facerank < 8 .and. q%dmgcount /= 0 .and. q%attacker /= 0 .and. q%attacker /= q%mo) then
        facerank = 7; facetime = 35
        if (q%health - oldhealth > 20) then
          face = 'STFOUCH'//c
        else
          an = pt2ang(mo(q%mo)%x, mo(q%mo)%y, mo(q%attacker)%x, mo(q%attacker)%y)
          if (ugt(an, mo(q%mo)%angle)) then; d = an - mo(q%mo)%angle; r1 = ugt(d, ANG180)
          else; d = mo(q%mo)%angle - an; r1 = .not. ugt(d, ANG180); end if
          if (ult(d, ANG45)) then; face = 'STFKILL'//c
          else if (r1) then; face = 'STFTR'//c//'0'
          else; face = 'STFTL'//c//'0'; end if
        end if
      end if
      if (facerank < 7 .and. q%dmgcount /= 0) then
        if (q%health - oldhealth > 20) then; facerank = 7; face = 'STFOUCH'//c; else; facerank = 6; face = 'STFKILL'//c; end if
        facetime = 35
      end if
      if (facerank < 6) then
        if (q%attdown /= 0) then
          if (firecount == -1) then
            firecount = 70
          else
            firecount = firecount - 1
            if (firecount == 0) then; facerank = 5; facetime = 1; face = 'STFKILL'//c; firecount = 1; end if
          end if
        else
          firecount = -1
        end if
      end if
      if (facerank < 5 .and. (iand(q%cheats, 2) /= 0 .or. q%power(0) /= 0)) then; facerank = 4; facetime = 1; face = 'STFGOD0'; end if
      if (facetime == 0) then; face = 'STFST'//c//achar(48 + mod(r, 3)); facetime = 17; facerank = 0; end if
      facetime = facetime - 1
      oldhealth = q%health
    end associate
  end subroutine st_tick
  integer function st_palette()
    integer :: c
    associate (q => pl(lplayer))
      c = q%dmgcount
      if (q%power(1) /= 0) c = max(c, 12 - shifta(q%power(1), 6))
      if (c /= 0) then; st_palette = min(7, shifta(c + 7, 3)) + 1
      else if (q%bonus /= 0) then; st_palette = min(3, shifta(q%bonus + 7, 3)) + 9
      else if (q%power(3) > 128 .or. iand(q%power(3), 8) /= 0) then; st_palette = 13
      else; st_palette = 0; end if
    end associate
  end function st_palette
  subroutine st_setpalette()
    integer :: p
    p = st_palette(); if (p /= oldpalette) then; oldpalette = p; shownpal = p; end if
  end subroutine st_setpalette
  subroutine makeempty()
    integer(int16) :: t(0:319, 0:199)
    t = 0
    if (findlump('STBAR') >= 0) then
      call patchto(t, 200, 0, 168, getpicn('STBAR'))
    else
      call patchto(t, 200, 0, 168, getpicn('STMBARL')); call patchto(t, 200, 104, 168, getpicn('STMBARR'))
    end if
    if (netgame) call patchto(t, 200, 143, 168, getpicn('STFB0'))
    sbar = t(:, 168:199)
  end subroutine makeempty
  subroutine field(x0, y0, w, h)                           ! back from the empty bar
    integer, intent(in) :: x0, y0, w, h
    integer :: a, b, c, d
    a = max(0, x0); b = min(319, x0 + w - 1); c = max(168, y0); d = min(199, y0 + h - 1)
    if (a <= b .and. c <= d) scr(a:b, c:d) = sbar(a:b, c-168:d-168)
  end subroutine field
  subroutine num(x0, y, n0, digits, big)
    integer, intent(in) :: x0, y, n0, digits
    logical, intent(in) :: big
    type(pic_t), pointer :: p
    integer :: x, n, d
    character(len=7) :: b
    b = merge('STTNUM ', 'STYSNUM', big)
    p => getpicn(trim(b)//'0')
    call field(x0 - digits*p%w, y, digits*p%w, p%h)
    if (n0 == 1994) return
    n = n0; if (n < 0) n = min(-n, merge(9, 99, digits == 2))
    x = x0; d = digits
    if (n == 0) call patch(x - p%w, y, trim(b)//'0')
    do while (n /= 0 .and. d > 0)
      x = x - p%w; call patch(x, y, trim(b)//achar(48 + mod(n, 10))); n = n/10; d = d - 1
    end do
    if (n0 < 0 .and. findlump('STTMINUS') >= 0) call patch(x - 8, y, 'STTMINUS')
  end subroutine num
  subroutine st_draw(refresh)
    logical, intent(in) :: refresh
    logical :: full
    integer :: i, f, k
    type(pic_t), pointer :: p
    character(len=8) :: nm
    full = refresh .or. st_first; st_first = .false.
    associate (q => pl(lplayer))
      if (full) then
        if (.not. emptymade .or. netgame) call makeempty()
        emptymade = .true.
        scr(:, 168:199) = sbar
      end if
      call num(44, 171, q%ammo(0), 3, .true.)              ! the tank stands where the ammo was
      do i = 0, 3
        k = i; if (i == 2) k = 3; if (i == 3) k = 2
        call num(288, 173 + 6*i, q%ammo(k), 3, .false.); call num(314, 173 + 6*i, q%maxammo(k), 3, .false.)
      end do
      if (full) call patch(90, 171, 'STTPRCNT')
      call num(90, 171, q%health, 3, .true.)
      if (full) call patch(221, 171, 'STTPRCNT')
      call num(221, 171, q%armor, 3, .true.)
      if (deathmatch == 0) then
        if (full) call patch(104, 168, 'STARMS')
        do i = 1, 6
          if (full .or. (armsold(i) .neqv. hasarm(i))) then
            if (haveholes(i)) then
              p => getpicn(armpic(i, armsold(i)))
              call field(111 + mod(i-1, 3)*12 - p%lo, 172 + ((i-1)/3)*10 - p%to, p%w, p%h)
            end if
            call patch(111 + mod(i-1, 3)*12, 172 + ((i-1)/3)*10, armpic(i, hasarm(i)))
            armsold(i) = hasarm(i); haveholes(i) = .true.
          end if
        end do
      end if
      if (full .or. face /= oldface) then
        if (oldface /= '') then; p => getpicn(oldface); call field(143 - p%lo, 168 - p%to, p%w, p%h); end if
        call patch(143, 168, face); oldface = face
      end if
      do i = 0, 2
        k = -1; if (q%key(i)) k = i; if (q%key(i+3)) k = i + 3
        if (k < 0) cycle
        if (full .or. k /= oldkey(i)) then
          if (oldkey(i) >= 0) then
            write (nm, '("STKEYS",i1)') oldkey(i); p => getpicn(nm); call field(239 - p%lo, 171 + 10*i - p%to, p%w, p%h)
          end if
          write (nm, '("STKEYS",i1)') k; call patch(239, 171 + 10*i, nm); oldkey(i) = k
        end if
      end do
      if (deathmatch /= 0) then
        f = 0; do i = 0, 3; if (i /= lplayer) then; f = f + q%frags(i); else; f = f - q%frags(i); end if; end do
        call num(138, 171, f, 2, .true.)
      end if
    end associate
  contains
    logical function hasarm(n)
      integer, intent(in) :: n
      hasarm = pl(lplayer)%own(n)
    end function hasarm
    function armpic(n, on) result(r)
      integer, intent(in) :: n
      logical, intent(in) :: on
      character(len=8) :: r
      r = merge('STYSNUM', 'STGNUM ', on); r = trim(r)//achar(49 + n)
    end function armpic
  end subroutine st_draw
  ! ------------------------------------------------------------------ messages
  subroutine hud_start()
    character(len=:), allocatable :: k, t
    hudon = .false.; hudlen = 0; protected = .false.; cleanmessage = .false.; chaton = .false.; chatlen = 0; inlen = 0
    if (edition == ED_DOOM2) then
      k = 'title MAP'; if (game == G_PLUT) k = 'title Plutonia MAP'; if (game == G_TNT) k = 'title TNT MAP'
      if (gmap > 32) then; t = ''; else; t = text(k//achar(48 + gmap/10)//achar(48 + mod(gmap, 10))); end if
    else if (gepisode >= 1 .and. gepisode <= 4) then
      t = text('title E'//achar(48 + gepisode)//'M'//achar(48 + gmap))
    else
      t = text('title episode 5')
    end if
    titlelen = min(80, len(t)); titleline = t
  end subroutine hud_start
  subroutine hud_show(s, prot)
    character(len=*), intent(in) :: s
    logical, intent(in) :: prot
    hudline = s; hudlen = min(80, len(s)); hudon = .true.; hudtime = 140; protected = prot
  end subroutine hud_show
  subroutine hud_tick()
    integer :: p, c
    character(len=1) :: ch1
    if (hudtime > 0) then; hudtime = hudtime - 1; if (hudtime == 0) then; hudon = .false.; protected = .false.; end if; end if
    associate (q => pl(lplayer))
      if (showmsg /= 0 .or. cleanmessage) then
        if (allocated(q%msg)) then
          if (.not. protected .or. cleanmessage) then
            call hud_show(q%msg, cleanmessage); lastmsg = q%msg; deallocate (q%msg); cleanmessage = .false.
          end if
        end if
      end if
    end associate
    if (.not. netgame) return
    do p = 0, 3
      if (.not. ingame(p) .or. p == lplayer) cycle
      c = iand(pl(p)%cmd%chat, 255); if (c == 0) cycle
      pl(p)%cmd%chat = 0; ch1 = achar(iand(c, 127))
      if (c >= 1 .and. c <= 5) then
        chatdest(p) = c
      else if (c == 13) then
        if (inlen(p) > 0 .and. (chatdest(p) == 5 .or. chatdest(p) == lplayer + 1)) then
          call hud_show(text('chat player '//achar(48 + p))//inline(p)(1:inlen(p)), .true.)
          call snd_none(merge(SFX_radio, SFX_tink, edition == ED_DOOM2))
        end if
        inlen(p) = 0
      else
        call addchar(inline(p), inlen(p), ch1)
      end if
    end do
  end subroutine hud_tick
  subroutine addchar(l, n, c0)
    character(len=80), intent(inout) :: l
    integer, intent(inout) :: n
    character(len=1), intent(in) :: c0
    character(len=1) :: c
    c = upper(c0)
    if (iachar(c) == 8 .or. iachar(c) == 127) then; n = max(0, n - 1); return; end if
    if (iachar(c) < 32 .or. iachar(c) > 95 .or. n >= 80) return
    n = n + 1; l(n:n) = c
  end subroutine addchar
  subroutine hudtext(y, s, cursor)
    integer, intent(in) :: y
    character(len=*), intent(in) :: s
    logical, intent(in) :: cursor
    integer :: i, x
    type(pic_t), pointer :: p
    x = 0
    do i = 1, len(s)
      p => fontpic(s(i:i))
      if (associated(p)) then
        if (x + p%w > 320) exit
        call patchto(scr, 200, x, y, p); x = x + p%w
      else
        x = x + 4; if (x >= 320) exit
      end if
    end do
    if (cursor) then; p => fontpic('_'); if (x + p%w <= 320) call patchto(scr, 200, x, y, p); end if
  end subroutine hudtext
  subroutine hud_draw()
    if (hudon) call hudtext(0, hudline(1:hudlen), .false.)
    if (chaton) call hudtext(fonth + 1, chatline(1:chatlen), .true.)
    if (automap) call hudtext(167 - fonth, titleline(1:titlelen), .false.)
  end subroutine hud_draw
  subroutine painttexts()                                  ! VARIANT §7: on the screen, §1
    integer :: y, d
    character(len=16) :: t
    y = 0; d = fonth + 1
    write (t, '("PAINT ",i0,"%")') share(); call right(y, trim(t))
    write (t, '("LEFT ",i0)') monsters_left(); call right(y + d, trim(t))
    write (t, '("STORM ",i0)') pl(lplayer)%meter; call right(y + 2*d, trim(t))
    if (clearcount >= 0) then
      call mid(40, 'ALL CLEAR'); call mid(40 + d + 2, 'HOLD USE TO LEAVE')
    end if
  contains
    subroutine right(yy, s)
      integer, intent(in) :: yy
      character(len=*), intent(in) :: s
      call print(318 - textw(s), yy, s)
    end subroutine right
    subroutine mid(yy, s)
      integer, intent(in) :: yy
      character(len=*), intent(in) :: s
      call print(160 - textw(s)/2, yy, s)
    end subroutine mid
  end subroutine painttexts
  ! chat: keys. ch is the character of the key or achar(0)
  logical function hud_key(c, enter, shift, alt)
    character(len=1), intent(in) :: c
    logical, intent(in) :: enter, shift, alt
    integer :: i, n
    character(len=1) :: d
    character(len=4), parameter :: who = 'gibr'
    hud_key = .false.
    if (.not. chaton) then
      if (enter) then
        if (allocated(lastmsg)) call hud_show(lastmsg, .false.)
        hud_key = .true.; return
      end if
      if (.not. netgame) return
      if (c == 't') then
        hud_key = .true.; chaton = .true.; chatlen = 0; call queue(achar(5)); return
      end if
      n = count(ingame); if (n <= 2) return
      i = index(who, c) - 1; if (i < 0 .or. c == achar(0)) return
      if (i == lplayer) then
        selftalk = selftalk + 1
        n = 5; if (selftalk < 32) n = 4; if (selftalk < 9) n = 3; if (selftalk < 6) n = 2; if (selftalk < 3) n = 1
        call setmsg(lplayer, text('chat to yourself '//achar(48 + n)))
      else if (ingame(i)) then
        hud_key = .true.; chaton = .true.; chatlen = 0; call queue(achar(5))
      end if
      return
    end if
    if (alt) then
      i = iachar(c) - 48; if (i < 0 .or. i > 9) return
      call queue(achar(13)); do n = 1, len_trim(macros(i)); call queue(macros(i)(n:n)); end do; call queue(achar(13))
      chaton = .false.; call setmsg(lplayer, trim(macros(i))); hud_key = .true.; return
    end if
    if (enter) then
      chaton = .false.; call queue(achar(13)); if (chatlen > 0) call setmsg(lplayer, chatline(1:chatlen)); hud_key = .true.; return
    end if
    d = c
    if (shift) then
      i = index("',-./\1234567890;=`", c)
      if (i > 0 .and. c /= achar(0)) d = '"<_>?!!@#$%^&*():+'''(i:i)
    end if
    d = upper(d)
    if (iachar(d) == 8 .or. (iachar(d) >= 32 .and. iachar(d) <= 95)) then
      call addchar(chatline, chatlen, d); call queue(d); hud_key = .true.
    end if
  end function hud_key
  subroutine queue(c)
    character(len=1), intent(in) :: c
    if (iand(chathead + 1, 127) == chattail) then; call setmsg(lplayer, text('chat unsent')); return; end if
    chatq(chathead) = c; chathead = iand(chathead + 1, 127)
  end subroutine queue
  integer function unqueue()
    unqueue = 0
    if (chathead /= chattail) then; unqueue = iachar(chatq(chattail)); chattail = iand(chattail + 1, 127); end if
  end function unqueue
  ! ------------------------------------------------------------------ automap
  integer function m2f(a)                                  ! pixels of a distance
    integer, intent(in) :: a
    m2f = shifta(fmul(a, am_scale), 16)
  end function m2f
  integer function f2m(a)                                  ! units of a number of pixels
    integer, intent(in) :: a
    f2m = fmul(shiftl(a, 16), am_inv)
  end function f2m
  subroutine am_rescale()
    am_x = am_x + am_w/2; am_y = am_y + am_h/2
    am_inv = fdiv(FU, am_scale); am_w = f2m(320); am_h = f2m(168)
    am_x = am_x - am_w/2; am_y = am_y - am_h/2
  end subroutine am_rescale
  integer function am_body()
    integer :: p
    p = lplayer
    if (.not. ingame(p)) then
      do p = 0, 3; if (ingame(p)) exit; end do
      p = min(p, 3)
    end if
    am_body = pl(p)%mo
  end function am_body
  subroutine am_open()
    integer :: i, b
    if (automap) return
    automap = .true.; viewactive = .false.
    if (am_map /= gmap .or. am_ep /= gepisode) then
      am_map = gmap; am_ep = gepisode; am_marked = .false.; am_nmark = 0
      am_minx = MAXINT; am_miny = MAXINT; am_maxx = -MAXINT; am_maxy = -MAXINT
      do i = 0, nvx-1
        if (vx(i) < am_minx) then; am_minx = vx(i); else if (vx(i) > am_maxx) then; am_maxx = vx(i); end if
        if (vy(i) < am_miny) then; am_miny = vy(i); else if (vy(i) > am_maxy) then; am_maxy = vy(i); end if
      end do
      am_min = min(fdiv(320*FU, am_maxx - am_minx), fdiv(168*FU, am_maxy - am_miny))
      am_scale = fdiv(am_min, 45875); if (am_scale > 344064) am_scale = am_min
    end if
    am_inv = fdiv(FU, am_scale)
    am_pan = 0; am_zoom = FU; am_ox = MAXINT
    am_w = f2m(320); am_h = f2m(168); b = am_body()
    am_x = mo(b)%x - am_w/2; am_y = mo(b)%y - am_h/2
    call am_limit()
    am_sx = am_x; am_sy = am_y; am_sw = am_w; am_sh = am_h
    st_first = .true.
  end subroutine am_open
  subroutine am_limit()
    if (am_x + am_w/2 > am_maxx) then; am_x = am_maxx - am_w/2; else if (am_x + am_w/2 < am_minx) then; am_x = am_minx - am_w/2; end if
    if (am_y + am_h/2 > am_maxy) then; am_y = am_maxy - am_h/2; else if (am_y + am_h/2 < am_miny) then; am_y = am_miny - am_h/2; end if
  end subroutine am_limit
  subroutine am_close()
    if (automap) then; automap = .false.; am_fed = .true.; end if
  end subroutine am_close
  logical function am_key(k, c, down)                      ! k: the scan code
    integer, intent(in) :: k
    character(len=1), intent(in) :: c
    logical, intent(in) :: down
    integer :: b
    am_key = .false.
    if (.not. automap) then
      if (down .and. k == 15) then; call am_open(); am_key = .true.; end if
      return
    end if
    if (.not. down) then
      select case (k)
      case (77, 75); if (.not. am_follow) am_pan(1) = 0
      case (72, 80); if (.not. am_follow) am_pan(2) = 0
      case (12, 13); am_zoom = FU
      end select
      return
    end if
    am_key = .true.
    select case (k)
    case (77); if (.not. am_follow) then; am_pan(1) = f2m(4); else; am_key = .false.; end if
    case (75); if (.not. am_follow) then; am_pan(1) = -f2m(4); else; am_key = .false.; end if
    case (72); if (.not. am_follow) then; am_pan(2) = f2m(4); else; am_key = .false.; end if
    case (80); if (.not. am_follow) then; am_pan(2) = -f2m(4); else; am_key = .false.; end if
    case (12); am_zoom = 64250
    case (13); am_zoom = 66846
    case (15); am_big = .false.; viewactive = .true.; call am_close()
    case (11)
      am_big = .not. am_big
      if (am_big) then
        am_sx = am_x; am_sy = am_y; am_sw = am_w; am_sh = am_h
        am_scale = am_min; call am_rescale()
      else
        am_w = am_sw; am_h = am_sh
        if (am_follow) then; b = am_body(); am_x = mo(b)%x - am_w/2; am_y = mo(b)%y - am_h/2; else; am_x = am_sx; am_y = am_sy; end if
        am_scale = fdiv(320*FU, am_w); am_inv = fdiv(FU, am_scale)
      end if
    case default
      select case (c)
      case ('f'); am_follow = .not. am_follow; am_ox = MAXINT
        if (am_follow) then; call setmsg(lplayer, text('follow mode on')); else; call setmsg(lplayer, text('follow mode off')); end if
      case ('g'); am_grid = .not. am_grid
        if (am_grid) then; call setmsg(lplayer, text('grid on')); else; call setmsg(lplayer, text('grid off')); end if
      case ('m'); call setmsg(lplayer, text('marked spot')//' '//achar(48 + am_nmark))
        am_mark(:, am_nmark) = [am_x + am_w/2, am_y + am_h/2]; am_marked(am_nmark) = .true.; am_nmark = mod(am_nmark + 1, 10)
      case ('c'); am_marked = .false.; am_nmark = 0; call setmsg(lplayer, text('marks cleared'))
      case default; am_key = .false.
      end select
    end select
    if (deathmatch == 0 .and. map_len > 0) then
      if (c == map_seq(am_prog+1:am_prog+1)) then
        am_prog = am_prog + 1
        if (am_prog == map_len) then; am_prog = 0; am_cheat = mod(am_cheat + 1, 3); am_key = .false.; end if
      else
        am_prog = 0
      end if
    end if
  end function am_key
  subroutine am_tick()
    integer :: b
    if (.not. automap) return
    b = am_body()
    if (am_follow) then
      if (am_ox /= mo(b)%x .or. am_oy /= mo(b)%y) then
        am_x = f2m(m2f(mo(b)%x)) - am_w/2; am_y = f2m(m2f(mo(b)%y)) - am_h/2
        am_ox = mo(b)%x; am_oy = mo(b)%y
      end if
    end if
    if (am_zoom /= FU) then
      am_scale = fmul(am_scale, am_zoom)
      if (am_scale < am_min) am_scale = am_min
      if (am_scale > 344064) am_scale = 344064
      call am_rescale()
    end if
    if (any(am_pan /= 0)) then
      am_follow = .false.; am_ox = MAXINT
      am_x = am_x + am_pan(1); am_y = am_y + am_pan(2); call am_limit()
    end if
  end subroutine am_tick
  subroutine am_draw()
    integer :: i, x, y, c, s, e, p, t, b, k, sq
    integer, parameter :: arrow(4, 7) = reshape([-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, 1198372, 0, 599186, -299593, -1048576, 0, -1348168, 299593, &
      -1048576, 0, -1348168, -299593, -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593], [4, 7])
    integer, parameter :: carrow(4, 16) = reshape([-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, 1198372, 0, 599186, -199728, -1048576, 0, -1348168, 199728, &
      -1048576, 0, -1348168, -199728, -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728, -599186, 0, -599186, -199728, &
      -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593, -199728, 0, -199728, -199728, -199728, -199728, 0, -199728, &
      0, -199728, 0, 299593, 199728, 299593, 199728, -171196, 199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196], [4, 16])
    integer, parameter :: thing(4, 3) = reshape([-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, -524288, 734000, -524288, -734000], [4, 3])
    scr(:, 0:167) = 0
    ! the paint that the player knows
    do y = 0, 167
      sq = shifta(am_y + fmul(shiftl(168 - y, 16) - 32768, am_inv), 20) - pgy
      if (sq < 0 .or. sq >= pgh) cycle
      do x = 0, 319
        i = shifta(am_x + fmul(shiftl(x, 16) + 32768, am_inv), 20) - pgx
        if (i < 0 .or. i >= pgw) cycle
        if (paint(i, sq) == 0) cycle
        if (knownsquare(lplayer, i, sq) .or. am_cheat /= 0) scr(x, y) = merge(217_int16, 201_int16, paint(i, sq) == 1)
      end do
    end do
    if (am_grid) then
      s = am_x; t = mod(s - bmox, 128*FU); if (t /= 0) s = s + 128*FU - t
      e = am_x + am_w
      do while (s < e); call mline(s, am_y, s, am_y + am_h, 104); s = s + 128*FU; end do
      s = am_y; t = mod(s - bmoy, 128*FU); if (t /= 0) s = s + 128*FU - t
      e = am_y + am_h
      do while (s < e); call mline(am_x, s, am_x + am_w, s, 104); s = s + 128*FU; end do
    end if
    do i = 0, nln-1
      associate (l => ln(i))
        if (am_cheat == 0) then
          if (iand(l%flags, 128) /= 0) cycle
          if (iand(l%flags, 256) == 0) then
            if (pl(lplayer)%power(4) /= 0) call mline(l%x1, l%y1, l%x2, l%y2, 99)
            cycle
          end if
        end if
        if (l%bsec < 0) then; c = 176
        else if (l%special == 39) then; c = 184
        else if (iand(l%flags, 32) /= 0) then; c = 176
        else if (sc(l%fsec)%fh /= sc(l%bsec)%fh) then; c = 64
        else if (sc(l%fsec)%ch /= sc(l%bsec)%ch) then; c = 231
        else if (am_cheat /= 0) then; c = 96
        else; cycle; end if
        call mline(l%x1, l%y1, l%x2, l%y2, c)
      end associate
    end do
    if (.not. netgame) then
      b = am_body()
      if (am_cheat /= 0) then
        do i = 1, 16; call shape(carrow(:, i), b, 209); end do
      else
        do i = 1, 7; call shape(arrow(:, i), b, 209); end do
      end if
    else
      do p = 0, 3
        if (deathmatch /= 0 .and. .not. singledemo .and. p /= lplayer) cycle
        if (.not. ingame(p) .or. pl(p)%mo == 0) cycle
        select case (p); case (0); c = 112; case (1); c = 96; case (2); c = 64; case default; c = 176; end select
        if (pl(p)%power(2) /= 0) c = 246
        do i = 1, 7; call shape(arrow(:, i), pl(p)%mo, c); end do
      end do
    end if
    if (am_cheat == 2) then
      do k = 0, nsc-1
        t = sc(k)%things
        do while (t /= 0)
          do i = 1, 3; call shape(thing(:, i), t, 112); end do
          t = mo(t)%snext
        end do
      end do
    end if
    scr(160, 84) = 96
    do i = 0, 9
      if (.not. am_marked(i)) cycle
      x = m2f(am_mark(1, i) - am_x); y = 168 - m2f(am_mark(2, i) - am_y)
      if (x >= 0 .and. x <= 315 .and. y >= 0 .and. y <= 162) call patch(x, y, 'AMMNUM'//achar(48 + i))
    end do
  contains
    subroutine shape(q, m, col)
      integer, intent(in) :: q(4), m, col
      integer :: r(4), an
      r = q; an = mo(m)%angle
      if (an /= 0) then
        r(1) = fmul(q(1), fcos(an)) - fmul(q(2), fsin(an)); r(2) = fmul(q(1), fsin(an)) + fmul(q(2), fcos(an))
        r(3) = fmul(q(3), fcos(an)) - fmul(q(4), fsin(an)); r(4) = fmul(q(3), fsin(an)) + fmul(q(4), fcos(an))
      end if
      call mline(r(1) + mo(m)%x, r(2) + mo(m)%y, r(3) + mo(m)%x, r(4) + mo(m)%y, col)
    end subroutine shape
    pure integer function code(fx, fy)
      integer, intent(in) :: fx, fy
      code = 0
      if (fy < 0) then; code = 8; else if (fy >= 168) then; code = 4; end if
      if (fx < 0) then; code = code + 1; else if (fx >= 320) then; code = code + 2; end if
    end function code
    subroutine mline(ax, ay, bx, by, col)
      integer, intent(in) :: ax, ay, bx, by, col
      integer :: x1, y1, x2, y2, o1, o2, o, tx, ty, dx, dy, a1, b1, sx, sy, d
      if (ay > am_y + am_h .and. by > am_y + am_h) return
      if (ay < am_y .and. by < am_y) return
      if (ax < am_x .and. bx < am_x) return
      if (ax > am_x + am_w .and. bx > am_x + am_w) return
      x1 = m2f(ax - am_x); y1 = 168 - m2f(ay - am_y); x2 = m2f(bx - am_x); y2 = 168 - m2f(by - am_y)
      o1 = code(x1, y1); o2 = code(x2, y2); if (iand(o1, o2) /= 0) return
      do while (ior(o1, o2) /= 0)
        o = merge(o1, o2, o1 /= 0)
        if (iand(o, 8) /= 0) then; tx = x1 + (x2 - x1)*y1/(y1 - y2); ty = 0
        else if (iand(o, 4) /= 0) then; tx = x1 + (x2 - x1)*(y1 - 168)/(y1 - y2); ty = 167
        else if (iand(o, 2) /= 0) then; ty = y1 + (y2 - y1)*(319 - x1)/(x2 - x1); tx = 319
        else; ty = y1 + (y2 - y1)*(-x1)/(x2 - x1); tx = 0; end if
        if (o1 /= 0) then; x1 = tx; y1 = ty; o1 = code(x1, y1); else; x2 = tx; y2 = ty; o2 = code(x2, y2); end if
        if (iand(o1, o2) /= 0) return
      end do
      dx = x2 - x1; dy = y2 - y1; a1 = 2*abs(dx); b1 = 2*abs(dy); sx = merge(-1, 1, dx < 0); sy = merge(-1, 1, dy < 0)
      if (a1 > b1) then
        d = b1 - a1/2
        do
          scr(x1, y1) = int(col, int16); if (x1 == x2) return
          if (d >= 0) then; y1 = y1 + sy; d = d - a1; end if
          x1 = x1 + sx; d = d + b1
        end do
      else
        d = a1 - b1/2
        do
          scr(x1, y1) = int(col, int16); if (y1 == y2) return
          if (d >= 0) then; x1 = x1 + sx; d = d - b1; end if
          y1 = y1 + sy; d = d + a1
        end do
      end if
    end subroutine mline
  end subroutine am_draw
end module m_ui
