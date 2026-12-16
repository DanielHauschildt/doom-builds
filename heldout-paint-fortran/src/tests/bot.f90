! A test player, not part of the game: plays by simple rules and makes recordings. See tests/mkbot.sh.
module m_bot
  use m_sim
  implicit none
  integer :: gx(0:3)=0, gy(0:3)=0, stuck(0:3)=0, lastx(0:3)=0, lasty(0:3)=0, wander(0:3)=0, wdir(0:3)=0, wep(0:3)=1, strafe(0:3)=0, divet(0:3)=0
  integer :: seed=1, giveat=-1, botmode=0               ! 0: fight, 1: go to the exit, 2: idle in the open (gets covered)
contains
  integer function rnd(n)
    integer, intent(in) :: n
    seed = seed*1103515245 + 12345; rnd = mod(iand(shiftr(seed,12),65535), n)
  end function rnd
  logical function pass(x1,y1,x2,y2)                      ! from square middle to square middle
    integer, intent(in) :: x1,y1,x2,y2
    integer :: a,b,k,l,f,t,s
    pass=.true.
    do b=shifta(min(y1,y2),23)-lcy, shifta(max(y1,y2),23)-lcy
     do a=shifta(min(x1,x2),23)-lcx, shifta(max(x1,x2),23)-lcx
      if (a<0.or.b<0.or.a>=lcw.or.b>=lch) cycle
      do k=lcstart(b*lcw+a), lcstart(b*lcw+a+1)-1
        l=lclist(k)
        if (.not. waycross(x1,y1,x2,y2,l)) cycle
        if (ln(l)%bsec<0 .or. iand(ln(l)%flags,1)/=0) then; pass=.false.; return; end if
        s=lineside(x1,y1,l); f=merge(ln(l)%fsec,ln(l)%bsec,s==0); t=merge(ln(l)%bsec,ln(l)%fsec,s==0)
        if (ln(l)%special==1.or.ln(l)%special==31.or.ln(l)%special==117.or.ln(l)%special==118) cycle
        if (sc(t)%fh-sc(f)%fh>24*FU .or. min(sc(t)%ch,sc(f)%ch)-max(sc(t)%fh,sc(f)%fh)<56*FU) then; pass=.false.; return; end if
      end do
     end do
    end do
  end function pass
  subroutine plan(p)                                       ! walks over the squares to the nearest goal, sets gx, gy
    integer, intent(in) :: p
    integer, allocatable :: from(:,:), q(:,:)
    logical, allocatable :: goal(:,:)
    integer :: i,j,h,t,d,ni,nj,m,k
    integer, parameter :: ox(8)=[1,0,-1,0,1,1,-1,-1], oy(8)=[0,1,0,-1,1,-1,1,-1]
    allocate(from(0:pgw-1,0:pgh-1),goal(0:pgw-1,0:pgh-1),q(2,pgw*pgh)); from=-1; goal=.false.
    k=0
    if (botmode==3) then                                   ! bare squares, some way off
      k=1
      do j=0,pgh-1; do i=0,pgw-1
        if (inside(i,j).and.paint(i,j)/=1.and.abs(shiftl(i+pgx,4)-shifta(mo(pl(p)%mo)%x,16))+abs(shiftl(j+pgy,4)-shifta(mo(pl(p)%mo)%y,16))>160) goal(i,j)=.true.
      end do; end do
    else if (botmode/=1) then
    m=thnext(0)
    do while (m/=0)
      if (m<=MAXMO) then
        if (mo(m)%alive .and. ismonster(mo(m)%typ) .and. iand(mo(m)%flags,MF_surrendered)==0) then
          i=shifta(mo(m)%x,20)-pgx; j=shifta(mo(m)%y,20)-pgy
          if (i>=0.and.j>=0.and.i<pgw.and.j<pgh) goal(i,j)=.true.; k=k+1
        end if
      end if
      m=thnext(m)
    end do
    end if
    if (k==0) then
      do m=0,nln-1
        select case(ln(m)%special)
        case(11,51,52,124)
          i=shifta(shifta(ln(m)%x1,1)+shifta(ln(m)%x2,1),20)-pgx; j=shifta(shifta(ln(m)%y1,1)+shifta(ln(m)%y2,1),20)-pgy
          goal(max(0,i-1):min(pgw-1,i+1),max(0,j-1):min(pgh-1,j+1))=.true.
        end select
      end do
    end if
    i=shifta(mo(pl(p)%mo)%x,20)-pgx; j=shifta(mo(pl(p)%mo)%y,20)-pgy
    h=1;t=1;q(:,1)=[i,j];from(i,j)=0
    gx(p)=0;gy(p)=0
    do while(h<=t)
      i=q(1,h);j=q(2,h);h=h+1
      if (goal(i,j).and.h>2) then
        ! back to the 4th square of the way
        k=0
        do
          d=from(i,j); if (d==0) exit
          k=k+1; q(:,pgw*pgh-iand(k,3))=[i,j]; i=i-ox(d); j=j-oy(d)
          if (k>100000) exit
        end do
        k=max(1,min(k,k-3)); i=q(1,pgw*pgh-iand(k,3)); j=q(2,pgw*pgh-iand(k,3))
        gx(p)=shiftl(i+pgx,20)+8*FU; gy(p)=shiftl(j+pgy,20)+8*FU; exit
      end if
      do d=1,8
        ni=i+ox(d);nj=j+oy(d)
        if(ni<1.or.nj<1.or.ni>=pgw-1.or.nj>=pgh-1) cycle
        if(from(ni,nj)>=0) cycle
        if(.not.inside(ni,nj)) cycle
        if(.not.pass(shiftl(i+pgx,20)+8*FU,shiftl(j+pgy,20)+8*FU,shiftl(ni+pgx,20)+8*FU,shiftl(nj+pgy,20)+8*FU)) cycle
        from(ni,nj)=d;t=t+1;q(:,t)=[ni,nj]
      end do
    end do
  end subroutine plan
  subroutine botcmd(p,c)
    integer, intent(in) :: p
    type(cmd_t), intent(inout) :: c
    integer :: m,t,best,d,da,me,i
    c=cmd_t()
    if (gstate/=GS_LEVEL) then; if (mod(gametic,20)==0) c%btn=3; return; end if
    if (pl(p)%life/=0) return
    me=pl(p)%mo
    if (giveat>=0 .and. gametic>=giveat .and. gametic<giveat+75) then; c%btn=2+64; return; end if
    if (botmode==2) then; if (mod(gametic,9)==0) c%fwd=25; c%btn=0; if (mod(gametic,70)<30) c%btn=64; return; end if
    best=0; d=1500*FU; m=thnext(0)
    do while(m/=0)
      if (m<=MAXMO) then
        if (mo(m)%alive .and. (ismonster(mo(m)%typ)) .and. iand(mo(m)%flags,MF_surrendered)==0) then
          t=adist(mo(m)%x-mo(me)%x,mo(m)%y-mo(me)%y)
          if (t<d) then; if (checksight(me,m)) then; best=m;d=t;end if;end if
        end if
      end if
      m=thnext(m)
    end do
    if (abs(mo(me)%x-lastx(p))+abs(mo(me)%y-lasty(p))<2*FU) then; stuck(p)=stuck(p)+1; else; stuck(p)=0; end if
    lastx(p)=mo(me)%x;lasty(p)=mo(me)%y
    if (mod(gametic,merge(1050,210,botmode==3))==p) then
      i=rnd(9); wep(p)=i; if (i==8) wep(p)=2
    end if
    if (pl(p)%meter==100) wep(p)=6
    if (mod(gametic,30)==10+p) c%btn=ior(4,shiftl(wep(p),3))
    if (best/=0 .and. botmode/=1) then
      da=pt2ang(mo(me)%x,mo(me)%y,mo(best)%x,mo(best)%y)-mo(me)%angle
      c%turn=max(-2500,min(2500,shifta(da,16)))
      if (abs(shifta(da,16))<1500) c%btn=ior(c%btn,1)
      if (mod(gametic,40)==0) strafe(p)=40*(rnd(3)-1)
      c%side=strafe(p); if (d>400*FU) c%fwd=50
      if (pl(p)%ammo(0)<20.or.pl(p)%health<45) divet(p)=100
    else
      if (wander(p)>0) then
        wander(p)=wander(p)-1; da=wdir(p)-mo(me)%angle; c%turn=max(-2500,min(2500,shifta(da,16))); c%fwd=50
        if (mod(gametic,8)==0) c%btn=ior(c%btn,2)
      else
        if (mod(gametic,8)==p.or.gx(p)==0) call plan(p)
        if (stuck(p)>25.or.gx(p)==0) then; wander(p)=15+rnd(60); wdir(p)=shiftl(rnd(65536),16); stuck(p)=0; end if
        if (gx(p)/=0) then
          da=pt2ang(mo(me)%x,mo(me)%y,gx(p),gy(p))-mo(me)%angle
          c%turn=max(-5000,min(5000,shifta(da,16)))
          if (abs(shifta(da,16))<6000) c%fwd=50
          if (mod(gametic,8)<4) c%btn=ior(c%btn,2)
          if (mod(gametic,300)<60) c%btn=ior(c%btn,1)
        end if
      end if
      if (mod(gametic,500)<60) divet(p)=max(divet(p),2)
    end if
    if (botmode==3 .and. divet(p)==0) then
      if (mod(gametic,30)<26) c%btn=ior(c%btn,1)
      if (pl(p)%ammo(0)<20) divet(p)=80
    end if
    if (botmode==3.and.divet(p)>0.and.pl(p)%square==1) then; c%fwd=0; c%side=0; end if
    if (divet(p)>0) then
      divet(p)=divet(p)-1; c%btn=ior(c%btn,64)
      if (pl(p)%square/=1) then; if (mod(gametic,3)/=0) c%btn=iand(c%btn,not(64)); end if
      if (clearcount<0) c%btn=iand(c%btn,not(2))
    end if
    if (clearcount>=0 .and. clearcount<900) c%btn=2
  end subroutine botcmd
end module m_bot
