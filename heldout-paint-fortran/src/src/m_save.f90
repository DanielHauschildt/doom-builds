! Saved games (chapter 12 §4 to §6). The squares and numbers of VARIANT follow the movers, before the last byte.
module m_save
  use m_sim
  use m_ctl
  implicit none
  public
  integer(int8), allocatable :: sb(:)                      ! 0-based
  integer :: sp = 0, sn = 0
contains
  subroutine pb(v)
    integer, intent(in) :: v
    integer(int8), allocatable :: t(:)
    if (sp > ubound(sb, 1)) then; allocate (t(0:2*size(sb)-1)); t(0:size(sb)-1) = sb; call move_alloc(t, sb); end if
    sb(sp) = transfer(v, sb(0)); sp = sp + 1
  end subroutine pb
  subroutine p2(v)
    integer, intent(in) :: v
    call pb(iand(v, 255)); call pb(iand(shiftr(v, 8), 255))
  end subroutine p2
  subroutine p4(v)
    integer, intent(in) :: v
    call p2(v); call p2(shiftr(v, 16))
  end subroutine p4
  subroutine zeros(n)
    integer, intent(in) :: n
    integer :: i
    do i = 1, n; call pb(0); end do
  end subroutine zeros
  subroutine align()
    do while (iand(sp, 3) /= 0); call pb(0); end do
  end subroutine align
  integer function b1(l)
    logical, intent(in) :: l
    b1 = merge(1, 0, l)
  end function b1
  subroutine save_game(file, desc, ok)
    character(len=*), intent(in) :: file, desc
    logical, intent(out) :: ok
    integer :: i, k, p, s, u, ios, n
    character(len=16) :: ver
    if (allocated(sb)) deallocate (sb)
    allocate (sb(0:262143)); sp = 0
    do i = 1, 24; if (i <= len_trim(desc)) then; call pb(iachar(desc(i:i))); else; call pb(0); end if; end do
    ver = 'version '//itoa(vernum())
    do i = 1, 16; if (i <= len_trim(ver)) then; call pb(iachar(ver(i:i))); else; call pb(0); end if; end do
    call pb(gskill); call pb(gepisode); call pb(gmap); do p = 0, 3; call pb(b1(ingame(p))); end do
    call pb(iand(shiftr(leveltime, 16), 255)); call pb(iand(shiftr(leveltime, 8), 255)); call pb(iand(leveltime, 255))
    do p = 0, 3
      if (.not. ingame(p)) cycle
      call align()
      associate (q => pl(p))
        call p4(0); call p4(q%life); call pb(iand(q%cmd%fwd, 255)); call pb(iand(q%cmd%side, 255)); call p2(q%cmd%turn); call p2(q%cmd%cons); call pb(q%cmd%chat); call pb(q%cmd%btn)
        call p4(q%viewz); call p4(q%viewh); call p4(q%dviewh); call p4(q%bob); call p4(q%health); call p4(q%armor); call p4(q%armorcl)
        do k = 0, 5; call p4(q%power(k)); end do
        do k = 0, 5; call p4(b1(q%key(k))); end do
        call p4(b1(q%backpack)); do k = 0, 3; call p4(q%frags(k)); end do
        call p4(q%ready); call p4(q%pend); do k = 0, 8; call p4(b1(q%own(k))); end do
        do k = 0, 3; call p4(q%ammo(k)); end do
        do k = 0, 3; call p4(q%maxammo(k)); end do
        call p4(q%attdown); call p4(q%usedown); call p4(q%cheats); call p4(q%refire); call p4(q%kills); call p4(q%items); call p4(q%secrets)
        call p4(0); call p4(q%dmgcount); call p4(q%bonus); call p4(0); call p4(q%extralight); call p4(q%fixedcm); call p4(p)
        do k = 0, 1; call p4(q%ps(k)%state); call p4(q%ps(k)%tics); call p4(q%ps(k)%sx); call p4(q%ps(k)%sy); end do
        call p4(b1(q%didsecret))
      end associate
    end do
    do i = 0, nsc-1
      associate (c => sc(i))
        call p2(shifta(c%fh, 16)); call p2(shifta(c%ch, 16)); call p2(c%fpic); call p2(c%cpic); call p2(c%light); call p2(c%special); call p2(c%tag)
      end associate
    end do
    do i = 0, nln-1
      call p2(ln(i)%flags); call p2(ln(i)%special); call p2(ln(i)%tag)
      do k = 0, 1
        s = ln(i)%side(k); if (s < 0) cycle
        call p2(shifta(sd(s)%xoff, 16)); call p2(shifta(sd(s)%yoff, 16)); call p2(sd(s)%top); call p2(sd(s)%bot); call p2(sd(s)%mid)
      end do
    end do
    i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then
        if (mo(i)%alive) then
          call pb(1); call align()
          associate (m => mo(i))
            call zeros(12); call p4(m%x); call p4(m%y); call p4(m%z); call zeros(8); call p4(m%angle); call p4(m%sprite); call p4(m%frame); call zeros(20)
            call p4(m%radius); call p4(m%height); call p4(m%momx); call p4(m%momy); call p4(m%momz); call p4(0); call p4(m%typ); call p4(0); call p4(m%tics); call p4(m%state)
            call p4(m%flags); call p4(m%health); call p4(m%movedir); call p4(m%movecount); call p4(0); call p4(m%reaction); call p4(m%threshold); call p4(m%player); call p4(m%lastlook)
            do k = 1, 5; call p2(m%spawn(k)); end do
            call p4(0)
          end associate
        end if
      end if
      i = thnext(i)
    end do
    call pb(0)
    i = thnext(0)
    do while (i /= 0)
      if (i > MAXMO) then
        if (mv(i-MAXMO)%alive) then
          associate (t => mv(i-MAXMO))
            select case (t%kind)
            case (K_CEIL)
              call pb(0); call align(); call zeros(8); call p4(b1(t%dir /= 0)); call p4(t%typ); call p4(t%sec); call p4(t%bottom); call p4(t%top); call p4(t%speed)
              call p4(t%crush); call p4(t%dir); call p4(t%tag); call p4(t%olddir)
            case (K_DOOR)
              call pb(1); call align(); call zeros(8); call p4(1); call p4(t%typ); call p4(t%sec); call p4(t%top); call p4(t%speed); call p4(t%dir); call p4(t%wait); call p4(t%count)
            case (K_FLOOR)
              call pb(2); call align(); call zeros(8); call p4(1); call p4(t%typ); call p4(t%crush); call p4(t%sec); call p4(t%dir); call p4(t%newspec); call p2(t%newflat)
              call p4(t%dest); call p4(t%speed)
            case (K_PLAT)
              if (t%phase /= 3) then
                call pb(3); call align(); call zeros(8); call p4(1); call p4(t%sec); call p4(t%speed); call p4(t%low); call p4(t%high); call p4(t%wait); call p4(t%count)
                call p4(t%phase); call p4(t%oldphase); call p4(t%crush); call p4(t%tag); call p4(t%typ)
              end if
            case (K_FLASH)
              call pb(4); call align(); call zeros(8); call p4(1); call p4(t%sec); call p4(t%count); call p4(t%bright); call p4(t%dark); call p4(t%btime); call p4(t%dtime)
            case (K_STROBE)
              call pb(5); call align(); call zeros(8); call p4(1); call p4(t%sec); call p4(t%count); call p4(t%dark); call p4(t%bright); call p4(t%dtime); call p4(t%btime)
            case (K_GLOW)
              call pb(6); call align(); call zeros(8); call p4(1); call p4(t%sec); call p4(t%dark); call p4(t%bright); call p4(t%dir)
            end select
          end associate
        end if
      end if
      i = thnext(i)
    end do
    call pb(7)
    if (sp > 180224) call fatal('Savegame buffer overrun')
    ! the variant
    call pb(8); call align(); call p4(int(z'50414E54')); call p4(clearcount); call p4(b1(hadmonsters)); call p4(pgw); call p4(pgh)
    do p = 0, 3
      associate (q => pl(p))
        call p4(q%meter); call p4(q%points); call p4(q%protect); call p4(q%covered); call p4(q%giveup); call p4(q%usehold); call p4(b1(q%dive)); call p4(q%square)
      end associate
    end do
    k = 0; n = 0                                           ! runs of equal squares
    do i = 0, pgw*pgh
      s = 99; if (i < pgw*pgh) s = paint(mod(i, pgw), i/pgw)
      if (n > 0 .and. (s /= k .or. n == 65535)) then; call pb(k); call p2(n); n = 0; end if
      k = s; n = n + 1
    end do
    call pb(int(z'1D'))
    open (newunit=u, file=file, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    ok = ios == 0
    if (ok) then; write (u, iostat=ios) sb(0:sp-1); ok = ios == 0; close (u); end if
  end subroutine save_game
  integer function vernum()
    integer, parameter :: t(11) = [109, 109, 106, 107, 108, 109, 109, 109, 109, 109, 109]
    vernum = t(version)
  end function vernum
  ! ------------------------------------------------------------------ loading
  integer function gb()
    if (sp >= sn) call fatal('Bad savegame')
    gb = iand(int(sb(sp)), 255); sp = sp + 1
  end function gb
  integer function g2()
    g2 = gb(); g2 = ior(g2, shiftl(gb(), 8)); if (g2 > 32767) g2 = g2 - 65536
  end function g2
  integer function g4()
    g4 = iand(g2(), 65535); g4 = ior(g4, shiftl(g2(), 16))
  end function g4
  subroutine galign()
    sp = iand(sp + 3, not(3))
  end subroutine galign
  ! reads a file and its head. ok is false if it isn't a saved game of this version
  subroutine load_open(file, ok, skill, ep, map, who, time)
    character(len=*), intent(in) :: file
    logical, intent(out) :: ok, who(0:3)
    integer, intent(out) :: skill, ep, map, time
    integer :: u, ios, i
    character(len=16) :: ver, want
    skill = 0; ep = 1; map = 1; who = .false.; time = 0
    open (newunit=u, file=file, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) call fatal("Couldn't read file "//file)
    inquire (unit=u, size=sn)
    if (allocated(sb)) deallocate (sb)
    allocate (sb(0:max(sn, 64)-1)); sb = 0
    if (sn > 0) read (u, iostat=ios) sb(0:sn-1)
    close (u)
    want = 'version '//itoa(vernum()); ver = ''
    do i = 1, 16; if (sb(23+i) == 0) exit; ver(i:i) = achar(iand(int(sb(23+i)), 127)); end do
    ok = ver == want .and. sn > 50; if (.not. ok) return
    sp = 40; skill = gb(); ep = gb(); map = gb(); do i = 0, 3; who(i) = gb() /= 0; end do
    time = gb()*65536; time = time + gb()*256; time = time + gb()
  end subroutine load_open
  ! the level was started anew: put in the rest of the file
  subroutine load_rest()
    integer :: p, k, i, s, c, n, v, j, t0
    logical :: run, who
    do p = 0, 3
      if (.not. ingame(p)) cycle
      call galign()
      associate (q => pl(p))
        k = g4(); q%life = g4(); q%cmd%fwd = gb(); q%cmd%side = gb(); q%cmd%turn = g2(); q%cmd%cons = g2(); q%cmd%chat = gb(); q%cmd%btn = gb()
        if (q%cmd%fwd > 127) q%cmd%fwd = q%cmd%fwd - 256
        if (q%cmd%side > 127) q%cmd%side = q%cmd%side - 256
        q%viewz = g4(); q%viewh = g4(); q%dviewh = g4(); q%bob = g4(); q%health = g4(); q%armor = g4(); q%armorcl = g4()
        do k = 0, 5; q%power(k) = g4(); end do
        do k = 0, 5; q%key(k) = g4() /= 0; end do
        q%backpack = g4() /= 0; do k = 0, 3; q%frags(k) = g4(); end do
        q%ready = g4(); q%pend = g4(); do k = 0, 8; q%own(k) = g4() /= 0; end do
        do k = 0, 3; q%ammo(k) = g4(); end do
        do k = 0, 3; q%maxammo(k) = g4(); end do
        q%attdown = g4(); q%usedown = g4(); q%cheats = g4(); q%refire = g4(); q%kills = g4(); q%items = g4(); q%secrets = g4()
        k = g4(); q%dmgcount = g4(); q%bonus = g4(); k = g4(); q%extralight = g4(); q%fixedcm = g4(); k = g4()
        do k = 0, 1; q%ps(k)%state = g4(); q%ps(k)%tics = g4(); q%ps(k)%sx = g4(); q%ps(k)%sy = g4(); end do
        who = g4() /= 0; q%didsecret = who
        q%mo = 0; q%attacker = 0; if (allocated(q%msg)) deallocate (q%msg)
      end associate
    end do
    do i = 0, nsc-1
      associate (c1 => sc(i))
        c1%fh = shiftl(g2(), 16); c1%ch = shiftl(g2(), 16); c1%fpic = g2(); c1%cpic = g2(); c1%light = g2(); c1%special = g2(); c1%tag = g2()
        c1%mover = 0; c1%soundtarget = 0
      end associate
    end do
    do i = 0, nln-1
      ln(i)%flags = g2(); ln(i)%special = g2(); ln(i)%tag = g2()
      do k = 0, 1
        s = ln(i)%side(k); if (s < 0) cycle
        sd(s)%xoff = shiftl(g2(), 16); sd(s)%yoff = shiftl(g2(), 16); sd(s)%top = g2(); sd(s)%bot = g2(); sd(s)%mid = g2()
      end do
    end do
    ! the objects of the fresh level go
    i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then; if (mo(i)%alive) call removemobj(i); end if
      i = thnext(i)
    end do
    call stopall()
    do i = 1, nmo; mo(i)%alive = .false.; mo(i)%flags = 0; end do
    nmo = 0; nfreemo = 0; nmv = 0; nfreemv = 0; thnext(0) = 0; thprev(0) = 0; actceil = 0; actplat = 0
    sc(:)%things = 0; blinks = 0; sc(:)%soundtrav = 0
    do
      c = gb(); if (c == 0) exit
      if (c /= 1) call fatal('Unknown tclass '//itoa(c)//' in savegame')
      call galign()
      nmo = nmo + 1; i = nmo; mo(i) = mo(0)
      associate (m => mo(i))
        sp = sp + 12; m%x = g4(); m%y = g4(); m%z = g4(); sp = sp + 8; m%angle = g4(); m%sprite = g4(); m%frame = g4(); sp = sp + 20
        m%radius = g4(); m%height = g4(); m%momx = g4(); m%momy = g4(); m%momz = g4(); k = g4(); m%typ = g4(); k = g4(); m%tics = g4(); m%state = g4()
        m%flags = g4(); m%health = g4(); m%movedir = g4(); m%movecount = g4(); k = g4(); m%reaction = g4(); m%threshold = g4(); m%player = g4(); m%lastlook = g4()
        do k = 1, 5; m%spawn(k) = g2(); end do
        k = g4()
        m%alive = .true.; m%ox = m%x; m%oy = m%y
        if (m%typ < 0 .or. m%typ > ubound(ti_num, 1) .or. m%state < 0 .or. m%state > 966) call fatal('Bad savegame')
      end associate
      call link_mo(i); call th_add(i)
      mo(i)%floorz = sc(mo(i)%sec)%fh; mo(i)%ceilz = sc(mo(i)%sec)%ch
      if (mo(i)%player > 0) pl(mo(i)%player-1)%mo = i
    end do
    do
      c = gb(); if (c == 7) exit
      if (c > 6) call fatal('Unknown tclass '//itoa(c)//' in savegame')
      call galign(); sp = sp + 8; run = g4() /= 0
      select case (c)
      case (0)
        i = newmover(K_CEIL, 0, .false.)
        associate (t => mv(i))
          t%typ = g4(); t%sec = g4(); t%bottom = g4(); t%top = g4(); t%speed = g4(); t%crush = g4(); t%dir = g4(); t%tag = g4(); t%olddir = g4()
        end associate
        call listceil(i)
      case (1)
        i = newmover(K_DOOR, 0, .false.)
        associate (t => mv(i)); t%typ = g4(); t%sec = g4(); t%top = g4(); t%speed = g4(); t%dir = g4(); t%wait = g4(); t%count = g4(); end associate
      case (2)
        i = newmover(K_FLOOR, 0, .false.)
        associate (t => mv(i)); t%typ = g4(); t%crush = g4(); t%sec = g4(); t%dir = g4(); t%newspec = g4(); t%newflat = g2(); t%dest = g4(); t%speed = g4(); end associate
      case (3)
        i = newmover(K_PLAT, 0, .false.)
        associate (t => mv(i))
          t%sec = g4(); t%speed = g4(); t%low = g4(); t%high = g4(); t%wait = g4(); t%count = g4(); t%phase = g4(); t%oldphase = g4(); t%crush = g4(); t%tag = g4(); t%typ = g4()
        end associate
        call listplat(i)
      case (4)
        i = newmover(K_FLASH, 0, .false.)
        associate (t => mv(i)); t%sec = g4(); t%count = g4(); t%bright = g4(); t%dark = g4(); t%btime = g4(); t%dtime = g4(); end associate
      case (5)
        i = newmover(K_STROBE, 0, .false.)
        associate (t => mv(i)); t%sec = g4(); t%count = g4(); t%dark = g4(); t%bright = g4(); t%dtime = g4(); t%btime = g4(); end associate
      case (6)
        i = newmover(K_GLOW, 0, .false.)
        associate (t => mv(i)); t%sec = g4(); t%dark = g4(); t%bright = g4(); t%dir = g4(); end associate
      end select
      if (mv(i)%sec < 0 .or. mv(i)%sec >= nsc) call fatal('Bad savegame')
      if (c <= 3) sc(mv(i)%sec)%mover = i
    end do
    ! the variant
    if (gb() == 8) then
      call galign(); if (g4() /= int(z'50414E54')) call fatal('Bad savegame')
      clearcount = g4(); hadmonsters = g4() /= 0; t0 = g4(); n = g4()
      if (t0 /= pgw .or. n /= pgh) call fatal('Bad savegame')
      do p = 0, 3
        associate (q => pl(p))
          q%meter = g4(); q%points = g4(); q%protect = g4(); q%covered = g4(); q%giveup = g4(); q%usehold = g4(); q%dive = g4() /= 0; q%square = g4()
        end associate
      end do
      i = 0
      do while (i < pgw*pgh)
        v = gb(); n = iand(g2(), 65535)
        do j = i, min(i + n, pgw*pgh)-1; paint(mod(j, pgw), j/pgw) = int(v, int8); end do
        i = i + n; if (n == 0) call fatal('Bad savegame')
      end do
      nyours = count(paint == 1); ntheirs = count(paint == 2); paintserial = paintserial + 1
      if (gb() /= int(z'1D')) call fatal('Bad savegame')
    else
      sp = sp - 1; if (gb() /= int(z'1D')) call fatal('Bad savegame')
    end if
    mapserial = mapserial + 1                              ! nothing is known any more
  end subroutine load_rest
end module m_save
