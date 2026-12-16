! Per-tic state hash and JSON state dump (spec chapter 14)
module m_hash
  use m_play
  implicit none
  integer, save :: hunit=-1, dumpunit=-1
  integer, save :: h=0
  logical, save :: dumping=.false., first_item=.true.
  character(len=512), save :: hashname=' '
contains
  subroutine h_new()
    h = int(z'811C9DC5')
  end subroutine
  subroutine h_i32(v)
    integer, intent(in) :: v
    h = ieor(h, iand(v, 255))*16777619
    h = ieor(h, iand(shiftr(v, 8), 255))*16777619
    h = ieor(h, iand(shiftr(v, 16), 255))*16777619
    h = ieor(h, shiftr(v, 24))*16777619
  end subroutine
  subroutine f(name, v)                    ! one named field
    character(len=*), intent(in) :: name
    integer, intent(in) :: v
    call h_i32(v)
    if (dumping) then
      if (.not. first_item) write(dumpunit, '(a)', advance='no') ','
      write(dumpunit, '(a)', advance='no') '"'//name//'":'//trim(itoa(v))
      first_item = .false.
    end if
  end subroutine
  subroutine fa(name, v)                   ! array field
    character(len=*), intent(in) :: name
    integer, intent(in) :: v(:)
    integer :: i
    do i = 1, size(v)
      call h_i32(v(i))
    end do
    if (dumping) then
      if (.not. first_item) write(dumpunit, '(a)', advance='no') ','
      write(dumpunit, '(a)', advance='no') '"'//name//'":['
      do i = 1, size(v)
        if (i > 1) write(dumpunit, '(a)', advance='no') ','
        write(dumpunit, '(a)', advance='no') trim(itoa(v(i)))
      end do
      write(dumpunit, '(a)', advance='no') ']'
      first_item = .false.
    end if
  end subroutine
  subroutine d(s)
    character(len=*), intent(in) :: s
    if (dumping) write(dumpunit, '(a)', advance='no') s
    first_item = .true.
  end subroutine

  integer function idx(p)
    type(mobj_t), pointer, intent(in) :: p
    idx = -1
    if (.not. associated(p)) return
    if (p%func == TH_MOBJ) idx = p%hidx
  end function

  subroutine hash_tic(dump)
    logical, intent(in) :: dump
    type(mobj_t), pointer :: m
    type(player_t), pointer :: p
    type(special_t), pointer :: s
    integer :: n, i, hr, hp, hm, hs, hl, ht
    character(len=200) :: ln
    dumping = dump
    if (dump) open(newunit=dumpunit, file=trim(hashname)//'.'//trim(itoa(gametic))//'.json', access='stream', &
      form='formatted', status='replace')
    n = 0
    m => thinkercap%next
    do while (.not. associated(m, thinkercap))
      if (m%func == TH_MOBJ) then
        m%hidx = n; n = n + 1
      end if
      m => m%next
    end do
    call h_new(); call d('{"R":[{'); call f('prndindex', prndindex); hr = h
    call h_new(); call d('}],'//nl//'"P":[')
    do i = 0, 3
      call d(trim(merge('{ ', ',{', i == 0)))
      call f('playeringame', merge(1, 0, playeringame(i)))
      if (playeringame(i)) then
        p => players(i)
        call f('playerstate', p%playerstate)
        call f('mo', idx(p%mo))
        call f('mo.x', p%mo%x); call f('mo.y', p%mo%y); call f('mo.z', p%mo%z); call f('mo.angle', p%mo%angle)
        call f('mo.momx', p%mo%momx); call f('mo.momy', p%mo%momy); call f('mo.momz', p%mo%momz)
        call f('viewz', p%viewz); call f('viewheight', p%viewheight); call f('deltaviewheight', p%deltaviewheight)
        call f('bob', p%bob); call f('health', p%health); call f('armorpoints', p%armorpoints); call f('armortype', p%armortype)
        call f('readyweapon', p%readyweapon); call f('pendingweapon', p%pendingweapon)
        call fa('ammo', p%ammo); call fa('maxammo', p%maxammo)
        call fa('weaponowned', merge(1, 0, p%weaponowned)); call fa('cards', merge(1, 0, p%cards)); call fa('powers', p%powers)
        call f('backpack', merge(1, 0, p%backpack))
        call f('killcount', p%killcount); call f('itemcount', p%itemcount); call f('secretcount', p%secretcount)
        call f('damagecount', p%damagecount); call f('bonuscount', p%bonuscount); call f('extralight', p%extralight)
        call f('fixedcolormap', p%fixedcolormap); call f('refire', p%refire)
        call f('attackdown', merge(1, 0, p%attackdown)); call f('usedown', merge(1, 0, p%usedown)); call f('cheats', p%cheats)
        call f('attacker', idx(p%attacker))
        call f('psprites[0].state', merge(-1, p%psprites(0)%state, p%psprites(0)%state == 0)); call f('psprites[0].tics', p%psprites(0)%tics)
        call f('psprites[0].sx', p%psprites(0)%sx); call f('psprites[0].sy', p%psprites(0)%sy)
        call f('psprites[1].state', merge(-1, p%psprites(1)%state, p%psprites(1)%state == 0)); call f('psprites[1].tics', p%psprites(1)%tics)
        call f('psprites[1].sx', p%psprites(1)%sx); call f('psprites[1].sy', p%psprites(1)%sy)
      end if
      call d('}')
    end do
    hp = h
    call h_new(); call d('],'//nl//'"M":['); call h_i32(n)
    m => thinkercap%next
    do while (.not. associated(m, thinkercap))
      if (m%func == TH_MOBJ) then
        if (dump) call d(trim(merge('  ', ', ', m%hidx == 0))//nl//'{')
        call f('type', m%type); call f('x', m%x); call f('y', m%y); call f('z', m%z); call f('angle', m%angle)
        call f('momx', m%momx); call f('momy', m%momy); call f('momz', m%momz)
        call f('floorz', m%floorz); call f('ceilingz', m%ceilingz); call f('radius', m%radius); call f('height', m%height)
        call f('health', m%health); call f('state', m%state); call f('tics', m%tics); call f('sprite', m%sprite)
        call f('frame', m%frame); call f('flags', m%flags); call f('movedir', m%movedir); call f('movecount', m%movecount)
        call f('reactiontime', m%reactiontime); call f('threshold', m%threshold); call f('lastlook', m%lastlook)
        call f('target', idx(m%target)); call f('tracer', idx(m%tracer)); call f('player', m%player)
        if (dump) call d('}')
      end if
      m => m%next
    end do
    hm = h
    call h_new(); call d('],'//nl//'"S":[')
    do i = 0, numsectors-1
      if (dump) call d(trim(merge('  ', ', ', i == 0))//nl//'{')
      associate (q => sectors(i))
        call f('floorheight', q%floorheight); call f('ceilingheight', q%ceilingheight); call f('lightlevel', q%lightlevel)
        call f('special', q%special); call f('tag', q%tag); call f('floorpic', q%floorpic); call f('ceilingpic', q%ceilingpic)
        call f('specialdata', merge(1, 0, associated(q%specialdata))); call f('soundtraversed', q%soundtraversed)
        call f('soundtarget', idx(q%soundtarget))
      end associate
      if (dump) call d('}')
    end do
    hs = h
    call h_new(); call d('],'//nl//'"L":[')
    do i = 0, numlines-1
      if (dump) call d(trim(merge('  ', ', ', i == 0))//nl//'{')
      call f('special', lines(i)%special); call f('flags', iand(lines(i)%flags, not(256)))
      if (dump) call d('}')
    end do
    do i = 0, numsides-1
      if (dump) call d(','//nl//'{')
      call f('textureoffset', sides(i)%textureoffset); call f('rowoffset', sides(i)%rowoffset)
      call f('toptexture', sides(i)%toptexture); call f('bottomtexture', sides(i)%bottomtexture)
      call f('midtexture', sides(i)%midtexture)
      if (dump) call d('}')
    end do
    hl = h
    call h_new(); call d('],'//nl//'"T":[')
    m => thinkercap%next
    do while (.not. associated(m, thinkercap))
      if (associated(m%sp) .and. m%func /= TH_REMOVED) then
        s => m%sp
        call d('{')
        call f('kind', s%kind)
        select case (s%kind)
        case (TH_DOOR)
          call f('type', s%type); call f('sector', s%sector); call f('topheight', s%topheight); call f('speed', s%speed)
          call f('direction', s%direction); call f('topwait', s%topwait); call f('topcountdown', s%topcountdown)
        case (TH_FLOOR)
          call f('type', s%type); call f('crush', s%crush); call f('sector', s%sector); call f('direction', s%direction)
          call f('newspecial', s%newspecial); call f('texture', s%texture); call f('floordestheight', s%floordestheight)
          call f('speed', s%speed)
        case (TH_CEILING)
          call f('type', s%type); call f('sector', s%sector); call f('bottomheight', s%bottomheight)
          call f('topheight', s%topheight); call f('speed', s%speed); call f('crush', s%crush); call f('direction', s%direction)
          call f('tag', s%tag); call f('olddirection', s%olddirection)
        case (TH_PLAT)
          call f('sector', s%sector); call f('speed', s%speed); call f('low', s%low); call f('high', s%high)
          call f('wait', s%wait); call f('count', s%count); call f('status', s%status); call f('oldstatus', s%oldstatus)
          call f('crush', s%crush); call f('tag', s%tag); call f('type', s%type)
        case (TH_LIGHTFLASH)
          call f('sector', s%sector); call f('count', s%count); call f('maxlight', s%maxlight); call f('minlight', s%minlight)
          call f('maxtime', s%maxtime); call f('mintime', s%mintime)
        case (TH_STROBE)
          call f('sector', s%sector); call f('count', s%count); call f('minlight', s%minlight); call f('maxlight', s%maxlight)
          call f('darktime', s%darktime); call f('brighttime', s%brighttime)
        case (TH_GLOW)
          call f('sector', s%sector); call f('minlight', s%minlight); call f('maxlight', s%maxlight); call f('direction', s%direction)
        case (TH_FLICKER)
          call f('sector', s%sector); call f('count', s%count); call f('maxlight', s%maxlight); call f('minlight', s%minlight)
        end select
        call d('},'//nl)
      end if
      m => m%next
    end do
    call d('{'); call f('numspechit', numspechit)
    ht = h
    call d('}],'//nl//'"ALL":[{')
    call h_new()
    call f('leveltime', leveltime); call f('gametic', gametic); call f('gameepisode', gameepisode); call f('gamemap', gamemap)
    call h_i32(hr); call h_i32(hp); call h_i32(hm); call h_i32(hs); call h_i32(hl); call h_i32(ht)
    if (dump) then
      call d('}]}'//nl)
      close(dumpunit); dumping = .false.
    end if
    if (hunit == -1) return


    write(ln, '(a,1x,"E",a,"M",a,1x,a," R=",z2.2," P=",z8.8," M=",z8.8," S=",z8.8," L=",z8.8," T=",z8.8," ALL=",z8.8)') &
      trim(itoa(gametic)), trim(itoa(gameepisode)), trim(itoa(gamemap)), trim(itoa(leveltime)), prndindex, hp, hm, hs, hl, ht, h
    call lower_hex(ln)
    write(hunit, '(a)') trim(ln)
  end subroutine

  subroutine lower_hex(s)
    character(len=*), intent(inout) :: s
    integer :: i, e
    logical :: on
    on = .false.
    e = 0
    do i = 1, len_trim(s)
      if (s(i:i) == '=') then
        on = .true.
      else if (s(i:i) == ' ') then
        on = .false.
      else if (on .and. s(i:i) >= 'A' .and. s(i:i) <= 'F') then
        s(i:i) = achar(iachar(s(i:i)) + 32)
      end if
    end do
  end subroutine
end module m_hash
