! The state check of chapter 14: one line of checksums per tic, and a dump of all values as JSON.
module statehash
  use playsim
  implicit none
  private
  public :: hash_open, hash_tic, hash_close, hashing

  logical, save :: hashing = .false.
  integer, save :: unit = -1, dumptic = -1, du = -1
  character(len=:), allocatable, save :: fname
  integer, save :: h = 0
  logical, save :: dumping = .false., first = .true.
  integer, parameter :: fnv0 = int(z'811C9DC5'), fnvp = int(z'01000193')

contains

  subroutine hash_open(name, dump)
    character(len=*), intent(in) :: name
    integer, intent(in) :: dump
    integer :: ios
    fname = name
    dumptic = dump
    hashing = .true.
    if (len(name) == 0) return
    open (newunit=unit, file=name, status='replace', action='write', access='stream', form='formatted', iostat=ios)
    if (ios /= 0) call fatal('cannot write ' // name)
  end subroutine

  subroutine hash_close()
    if (unit /= -1) close (unit)
    unit = -1
    hashing = .false.
  end subroutine

  pure integer function fnv(h0, v) result(r)
    integer, intent(in) :: h0, v
    r = ieor(h0, iand(v, 255))*fnvp
    r = ieor(r, iand(shiftr(v, 8), 255))*fnvp
    r = ieor(r, iand(shiftr(v, 16), 255))*fnvp
    r = ieor(r, shiftr(v, 24))*fnvp
  end function

  subroutine val(name, v)
    character(len=*), intent(in) :: name
    integer, intent(in) :: v
    h = fnv(h, v)
    if (dumping) then
      if (.not. first) write (du, '(a)', advance='no') ','
      write (du, '(a)', advance='no') '"' // name // '":' // itoa(v)
      first = .false.
    end if
  end subroutine

  subroutine arr(name, v)
    character(len=*), intent(in) :: name
    integer, intent(in) :: v(:)
    integer :: i
    do i = 1, size(v)
      h = fnv(h, v(i))
    end do
    if (dumping) then
      if (.not. first) write (du, '(a)', advance='no') ','
      write (du, '(a)', advance='no') '"' // name // '":['
      do i = 1, size(v)
        if (i > 1) write (du, '(a)', advance='no') ','
        write (du, '(a)', advance='no') itoa(v(i))
      end do
      write (du, '(a)', advance='no') ']'
      first = .false.
    end if
  end subroutine

  subroutine raw(s)
    character(len=*), intent(in) :: s
    if (dumping) write (du, '(a)', advance='no') s
    first = .true.
  end subroutine

  ! Start of the n-th group of a list
  subroutine item(n)
    integer, intent(in) :: n
    if (.not. dumping) return
    if (n > 0) then
      call raw(',' // achar(10) // '{')
    else
      call raw('{')
    end if
  end subroutine

  elemental integer function yes(b)
    logical, intent(in) :: b
    yes = merge(1, 0, b)
  end function

  integer function ref(m)
    type(mobj), pointer, intent(in) :: m
    ref = -1
    if (.not. associated(m)) return
    if (m%removed) return
    ref = m%num
  end function

  ! tic: the game clock before this tic
  subroutine hash_tic(tic)
    integer, intent(in) :: tic
    integer :: hr, hp, hm, hs, hl, ht, ha, i, n, st(0:1)
    type(mobj), pointer :: t
    type(mobj), pointer :: m
    character(len=160) :: line
    character(len=24) :: lev
    dumping = tic == dumptic
    if (dumping) then
      open (newunit=du, file=fname // '.' // itoa(tic) // '.json', status='replace', action='write', access='stream', &
        form='formatted')
      call raw('{"tic":' // itoa(tic) // ',"episode":' // itoa(gameepisode) // ',"map":' // itoa(gamemap) // &
        ',"levelclock":' // itoa(leveltime) // ',"R":' // itoa(playindex))
    end if
    n = 0
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed) then
        t%num = n
        n = n + 1
      end if
      t => t%next
    end do

    hr = fnv(fnv0, playindex)

    h = fnv0
    call raw(',' // achar(10) // '"P":[')
    do i = 0, 3
      call item(i)
      call val('in game', yes(playeringame(i)))
      if (playeringame(i)) then
        associate (p => players(i))
          call val('life', p%life)
          call val('body', ref(p%mo))
          m => p%mo
          if (.not. associated(m)) m => nobody
          call val('x', m%x); call val('y', m%y); call val('z', m%z); call val('angle', m%angle)
          call val('momx', m%momx); call val('momy', m%momy); call val('momz', m%momz)
          call val('eye height in level', p%viewz); call val('eye height', p%viewheight)
          call val('change of eye height', p%deltaviewheight); call val('bob', p%bob)
          call val('health', p%health); call val('armor', p%armorpoints); call val('armor class', p%armortype)
          call val('weapon', p%ready); call val('next weapon', p%pending)
          call arr('ammo', p%ammo); call arr('max ammo', p%maxammo)
          call arr('weapons', yes(p%owned)); call arr('keys', yes(p%cards)); call arr('powers', p%powers)
          call val('backpack', yes(p%backpack))
          call val('kills', p%kills); call val('items', p%items); call val('secrets', p%secrets)
          call val('red flash', p%damagecount); call val('pickup flash', p%bonuscount)
          call val('extra light', p%extralight); call val('fixed light table', p%fixedcolormap)
          call val('refire', p%refire); call val('fire held', yes(p%attackdown)); call val('use held', yes(p%usedown))
          call val('cheats', p%cheats); call val('attacker', ref(p%attacker))
          st = merge(-1, p%psp_state, p%psp_state == 0)
          call arr('weapon picture', [st(0), p%psp_tics(0), p%psp_x(0), p%psp_y(0)])
          call arr('flash picture', [st(1), p%psp_tics(1), p%psp_x(1), p%psp_y(1)])
        end associate
      end if
      call raw('}')
    end do
    hp = h

    h = fnv(fnv0, n)
    call raw('],' // achar(10) // '"M":[')
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed) then
        call item(t%num)
        call val('type', t%typ); call val('x', t%x); call val('y', t%y); call val('z', t%z); call val('angle', t%angle)
        call val('momx', t%momx); call val('momy', t%momy); call val('momz', t%momz)
        call val('floorz', t%floorz); call val('ceilingz', t%ceilingz)
        call val('radius', t%radius); call val('height', t%height); call val('health', t%health)
        call val('state', t%state); call val('tics', t%tics); call val('sprite', t%sprite); call val('picture', t%frame)
        call val('flags', t%flags); call val('movedir', t%movedir); call val('movecount', t%movecount)
        call val('reactiontime', t%reactiontime); call val('loyalty', t%threshold); call val('next player', t%lastlook)
        call val('target', ref(t%target)); call val('tracer', ref(t%tracer)); call val('player', t%player)
        call raw('}')
      end if
      t => t%next
    end do
    hm = h

    h = fnv0
    call raw('],' // achar(10) // '"S":[')
    do i = 0, numsectors - 1
      call item(i)
      associate (s => sectors(i))
        call val('floor', s%floorh); call val('ceiling', s%ceilh); call val('light', s%light)
        call val('special', s%special); call val('tag', s%tag); call val('floor flat', s%floorpic)
        call val('ceiling flat', s%ceilpic); call val('mover', yes(associated(s%mover)))
        call val('noise', s%soundtraversed); call val('heard', ref(s%soundtarget))
      end associate
      call raw('}')
    end do
    hs = h

    h = fnv0
    call raw('],' // achar(10) // '"L":[')
    do i = 0, numlines - 1
      call item(i)
      call val('special', lines(i)%special)
      call val('flags', iand(lines(i)%flags, not(ml_mapped)))
      call raw('}')
    end do
    call raw('],' // achar(10) // '"sides":[')
    do i = 0, numsides - 1
      call item(i)
      call val('xoff', sides(i)%xoff); call val('yoff', sides(i)%yoff); call val('upper', sides(i)%top)
      call val('lower', sides(i)%bottom); call val('middle', sides(i)%mid)
      call raw('}')
    end do
    hl = h

    h = fnv0
    call raw('],' // achar(10) // '"T":[')
    n = 0
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind /= k_mobj .and. .not. t%removed) then
        call item(n)
        n = n + 1
        call val('kind', t%kind)
        select case (t%kind)
        case (k_door)
          call val('type', t%mtype); call val('sector', t%sec); call val('top', t%top); call val('speed', t%speed)
          call val('direction', t%direction); call val('wait', t%wait); call val('remaining wait', t%countdown)
        case (k_floor)
          call val('type', t%mtype); call val('crushing', t%crush); call val('sector', t%sec)
          call val('direction', t%direction); call val('new special', t%newspecial); call val('new flat', t%newflat)
          call val('goal', t%dest); call val('speed', t%speed)
        case (k_ceil)
          call val('type', t%mtype); call val('sector', t%sec); call val('bottom', t%bottom); call val('top', t%top)
          call val('speed', t%speed); call val('crushing', t%crush); call val('direction', t%direction)
          call val('tag', t%tag); call val('old direction', t%olddir)
        case (k_plat)
          call val('sector', t%sec); call val('speed', t%speed); call val('low', t%low); call val('high', t%high)
          call val('wait', t%wait); call val('count', t%cnt); call val('phase', t%status)
          call val('old phase', t%oldstatus); call val('crushing', t%crush); call val('tag', t%tag); call val('type', t%mtype)
        case (k_lightflash)
          call val('sector', t%sec); call val('count', t%cnt); call val('bright', t%maxlight); call val('dark', t%minlight)
          call val('longest bright', t%maxtime); call val('longest dark', t%mintime)
        case (k_strobe)
          call val('sector', t%sec); call val('count', t%cnt); call val('dark', t%minlight); call val('bright', t%maxlight)
          call val('dark time', t%mintime); call val('bright time', t%maxtime)
        case (k_glow)
          call val('sector', t%sec); call val('dark', t%minlight); call val('bright', t%maxlight)
          call val('direction', t%direction)
        case (k_fire)
          call val('sector', t%sec); call val('count', t%cnt); call val('bright', t%maxlight); call val('dark', t%minlight)
        end select
        call raw('}')
      end if
      t => t%next
    end do
    h = fnv(h, numspechit)
    ht = h
    call raw('],' // achar(10) // '"touched lines":' // itoa(numspechit) // '}' // achar(10))
    if (dumping) close (du)
    dumping = .false.

    ha = fnv0
    ha = fnv(ha, leveltime); ha = fnv(ha, tic); ha = fnv(ha, gameepisode); ha = fnv(ha, gamemap)
    ha = fnv(ha, hr); ha = fnv(ha, hp); ha = fnv(ha, hm); ha = fnv(ha, hs); ha = fnv(ha, hl); ha = fnv(ha, ht)
    if (unit == -1) return
    write (lev, '(i0," E",i0,"M",i0," ")') tic, gameepisode, gamemap
    write (line, '(a," ",i0," R=",z2.2," P=",z8.8," M=",z8.8," S=",z8.8," L=",z8.8," T=",z8.8," ALL=",z8.8)') &
      trim(lev), leveltime, playindex, hp, hm, hs, hl, ht, ha
    i = index(line, ' R=')
    write (unit, '(a)') line(1:i) // lowhex(line(i+1:len_trim(line)))
  end subroutine

  ! The digits a to f small, the names of the sections capital
  function lowhex(a) result(s)
    character(len=*), intent(in) :: a
    character(len=len(a)) :: s
    integer :: i
    logical :: v
    v = .false.
    s = a
    do i = 1, len(a)
      if (a(i:i) == '=') v = .true.
      if (a(i:i) == ' ') v = .false.
      if (v) s(i:i) = lower(a(i:i))
    end do
  end function
end module statehash
