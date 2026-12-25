! The state check (chapter 14, VARIANT §8).
module m_hash
  use m_world
  implicit none
  public
  integer, parameter :: P1 = 16777619, P4 = P1*P1*P1*P1
  integer :: h = 0, hunit = 0, junit = 0
  logical :: dumping = .false., comma = .false.
contains
  subroutine v(name, x)
    character(len=*), intent(in) :: name
    integer, intent(in) :: x
    if (x >= 0 .and. x < 256) then
      h = ieor(h, x)*P4
    else
      h = ieor(h, iand(x, 255))*P1; h = ieor(h, iand(shiftr(x, 8), 255))*P1
      h = ieor(h, iand(shiftr(x, 16), 255))*P1; h = ieor(h, iand(shiftr(x, 24), 255))*P1
    end if
    if (dumping) then
      if (comma) write (junit, '(",")', advance='no')
      write (junit, '(a,i0)', advance='no') '"'//name//'":', x; comma = .true.
    end if
  end subroutine v
  subroutine start(name)
    character(len=*), intent(in) :: name
    h = int(z'811C9DC5')
    if (dumping) then; write (junit, '(a)', advance='no') '"'//name//'":'; comma = .false.; end if
  end subroutine start
  subroutine j(s)                                          ! punctuation of the JSON file
    character(len=*), intent(in) :: s
    if (.not. dumping) return
    if (s(1:1) == '{' .or. s(1:1) == '[') then; if (comma) write (junit, '(",")'); comma = .false.; else; comma = .true.; end if
    write (junit, '(a)', advance='no') s
  end subroutine j
  pure integer function onum(t)
    integer, intent(in) :: t
    onum = -1
    if (t <= 0 .or. t > MAXMO) return
    if (mo(t)%alive) onum = mo(t)%id
  end function onum
  pure integer function b(l)
    logical, intent(in) :: l
    b = merge(1, 0, l)
  end function b
  subroutine write_hash(dumpfile)
    character(len=*), intent(in) :: dumpfile               ! empty: none
    integer :: i, n, p, k, c(7), all, x, y
    character(len=8) :: kn
    dumping = len(dumpfile) > 0; comma = .false.
    if (dumping) open (newunit=junit, file=dumpfile, status='replace', action='write', recl=2000000000)
    n = 0; i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then; if (mo(i)%alive) then; mo(i)%id = n; n = n + 1; end if; end if
      i = thnext(i)
    end do
    call j('{')
    call start('R'); call j('{'); call v('position', prnd); c(1) = h; call j('}')
    if (dumping) write (junit, '(",")')
    call start('P'); call j('[')
    do p = 0, 3
      call j('{'); call v('in game', b(ingame(p)))
      if (ingame(p)) then
        associate (q => pl(p), m => mo(pl(p)%mo))
          call v('life', q%life); call v('body', onum(q%mo)); call v('x', m%x); call v('y', m%y); call v('z', m%z); call v('angle', m%angle)
          call v('momx', m%momx); call v('momy', m%momy); call v('momz', m%momz)
          call v('viewz', q%viewz); call v('viewheight', q%viewh); call v('deltaviewheight', q%dviewh); call v('bob', q%bob)
          call v('health', q%health); call v('armor', q%armor); call v('armorclass', q%armorcl); call v('ready', q%ready); call v('pending', q%pend)
          do k = 0, 3; call v('ammo'//achar(48+k), q%ammo(k)); end do
          do k = 0, 3; call v('maxammo'//achar(48+k), q%maxammo(k)); end do
          do k = 0, 8; call v('weapon'//achar(48+k), b(q%own(k))); end do
          do k = 0, 5; call v('key'//achar(48+k), b(q%key(k))); end do
          do k = 0, 5; call v('power'//achar(48+k), q%power(k)); end do
          call v('backpack', b(q%backpack)); call v('kills', q%kills); call v('items', q%items); call v('secrets', q%secrets)
          call v('red', q%dmgcount); call v('pickup', q%bonus); call v('extralight', q%extralight); call v('fixedlight', q%fixedcm)
          call v('refire', q%refire); call v('attackdown', q%attdown); call v('usedown', q%usedown); call v('cheats', q%cheats)
          call v('attacker', onum(q%attacker))
          do k = 0, 1
            call v('ps'//achar(48+k)//' state', merge(-1, q%ps(k)%state, q%ps(k)%state == 0)); call v('ps'//achar(48+k)//' tics', q%ps(k)%tics)
            call v('ps'//achar(48+k)//' x', q%ps(k)%sx); call v('ps'//achar(48+k)//' y', q%ps(k)%sy)
          end do
        end associate
      end if
      call j('}')
    end do
    c(2) = h; call j(']')
    if (dumping) write (junit, '(",")')
    call start('M'); call j('['); call j('{'); call v('count', n); call j('}')
    i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then
        if (mo(i)%alive) then
          call j('{')
          associate (m => mo(i))
            call v('type', m%typ); call v('x', m%x); call v('y', m%y); call v('z', m%z); call v('angle', m%angle)
            call v('momx', m%momx); call v('momy', m%momy); call v('momz', m%momz); call v('floorz', m%floorz); call v('ceilingz', m%ceilz)
            call v('radius', m%radius); call v('height', m%height); call v('health', m%health); call v('state', m%state); call v('tics', m%tics)
            call v('sprite', m%sprite); call v('frame', m%frame); call v('flags', m%flags); call v('movedir', m%movedir); call v('movecount', m%movecount)
            call v('reaction', m%reaction); call v('threshold', m%threshold); call v('lastlook', m%lastlook)
            call v('target', onum(m%target)); call v('tracer', onum(m%tracer)); call v('player', m%player - 1)
          end associate
          call j('}')
        end if
      end if
      i = thnext(i)
    end do
    c(3) = h; call j(']')
    if (dumping) write (junit, '(",")')
    call start('S'); call j('[')
    do i = 0, nsc-1
      call j('{')
      associate (s => sc(i))
        call v('floor', s%fh); call v('ceiling', s%ch); call v('light', s%light); call v('special', s%special); call v('tag', s%tag)
        call v('floorflat', s%fpic); call v('ceilingflat', s%cpic); call v('mover', merge(1, 0, s%mover /= 0)); call v('noise', s%soundtrav)
        call v('heard', onum(s%soundtarget))
      end associate
      call j('}')
    end do
    c(4) = h; call j(']')
    if (dumping) write (junit, '(",")')
    call start('L'); call j('[')
    do i = 0, nln-1; call j('{'); call v('special', ln(i)%special); call v('flags', iand(ln(i)%flags, not(256))); call j('}'); end do
    do i = 0, nsd-1
      call j('{'); call v('x', sd(i)%xoff); call v('y', sd(i)%yoff); call v('upper', sd(i)%top); call v('lower', sd(i)%bot); call v('middle', sd(i)%mid); call j('}')
    end do
    c(5) = h; call j(']')
    if (dumping) write (junit, '(",")')
    call start('T'); call j('[')
    i = thnext(0)
    do while (i /= 0)
      if (i > MAXMO) then
        if (mv(i-MAXMO)%alive) then
          call j('{')
          associate (t => mv(i-MAXMO))
            call v('kind', t%kind)
            select case (t%kind)
            case (K_DOOR)
              call v('type', t%typ); call v('sector', t%sec); call v('top', t%top); call v('speed', t%speed); call v('direction', t%dir)
              call v('wait', t%wait); call v('remaining', t%count)
            case (K_FLOOR)
              call v('type', t%typ); call v('crushing', t%crush); call v('sector', t%sec); call v('direction', t%dir); call v('newspecial', t%newspec)
              call v('newflat', t%newflat); call v('goal', t%dest); call v('speed', t%speed)
            case (K_CEIL)
              call v('type', t%typ); call v('sector', t%sec); call v('bottom', t%bottom); call v('top', t%top); call v('speed', t%speed)
              call v('crushing', t%crush); call v('direction', t%dir); call v('tag', t%tag); call v('olddirection', t%olddir)
            case (K_PLAT)
              call v('sector', t%sec); call v('speed', t%speed); call v('low', t%low); call v('high', t%high); call v('wait', t%wait); call v('count', t%count)
              call v('phase', t%phase); call v('oldphase', t%oldphase); call v('crushing', t%crush); call v('tag', t%tag); call v('type', t%typ)
            case (K_FLASH)
              call v('sector', t%sec); call v('count', t%count); call v('bright', t%bright); call v('dark', t%dark); call v('brighttime', t%btime); call v('darktime', t%dtime)
            case (K_STROBE)
              call v('sector', t%sec); call v('count', t%count); call v('dark', t%dark); call v('bright', t%bright); call v('darktime', t%dtime); call v('brighttime', t%btime)
            case (K_GLOW)
              call v('sector', t%sec); call v('dark', t%dark); call v('bright', t%bright); call v('direction', t%dir)
            case (K_FIRE)
              call v('sector', t%sec); call v('count', t%count); call v('bright', t%bright); call v('dark', t%dark)
            end select
          end associate
          call j('}')
        end if
      end if
      i = thnext(i)
    end do
    call j('{'); call v('touched lines', numspec); call j('}')
    c(6) = h; call j(']')
    if (dumping) write (junit, '(",")')
    call start('K'); call j('['); call j('{')
    call v('inside', ninside); call v('yours', nyours); call v('theirs', ntheirs); call v('countdown', clearcount); call j('}')
    do p = 0, 3
      if (.not. ingame(p)) cycle
      call j('{')
      associate (q => pl(p))
        call v('meter', q%meter); call v('points', q%points); call v('dives', b(q%dive)); call v('protection', q%protect); call v('covered', q%covered)
        call v('giveup', q%giveup); call v('usehold', q%usehold)
      end associate
      call j('}')
    end do
    do y = 0, pgh-1
      if (dumping) then
        call j('{')
        do x = 0, pgw-1; write (kn, '(i0)') x; call v(trim(kn), int(paint(x, y))); end do
        call j('}')
      else
        do x = 0, pgw-1; h = ieor(h, int(paint(x, y)))*P4; end do
      end if
    end do
    c(7) = h; call j(']')
    if (dumping) then; write (junit, '("}")'); close (junit); dumping = .false.; end if
    if (hunit == 0) return
    h = int(z'811C9DC5')
    call v('', leveltime); call v('', gametic); call v('', gepisode); call v('', gmap)
    do i = 1, 7; call v('', c(i)); end do
    all = h
    write (hunit, '(i0," E",i0,"M",i0," ",i0," R=",a," P=",a," M=",a," S=",a," L=",a," T=",a," K=",a," ALL=",a)') gametic, gepisode, gmap, leveltime, &
      hx(prnd, 2), hx(c(2), 8), hx(c(3), 8), hx(c(4), 8), hx(c(5), 8), hx(c(6), 8), hx(c(7), 8), hx(all, 8)
  end subroutine write_hash
  function hx(x, n) result(r)
    integer, intent(in) :: x, n
    character(len=n) :: r
    integer :: i
    character(len=16), parameter :: d = '0123456789abcdef'
    do i = 1, n
      r(n-i+1:n-i+1) = d(iand(shiftr(x, 4*(i-1)), 15)+1:iand(shiftr(x, 4*(i-1)), 15)+1)
    end do
  end function hx
end module m_hash
