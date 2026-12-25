#!/bin/bash
# Builds the test player in $1 (default /tmp/bot) from a copy of the sources.
D=${1:-/tmp/bot}; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p "$D"; cp -p "$H"/src/*.f90 "$H"/src/*.inc "$H"/src/Makefile "$H"/tests/bot.f90 "$D"/; cd "$D" || exit 1
sed -i 's/if (p == lplayer) then; q = c; else if (.not. demoplay) then; q = cmd_t(); end if/if (.not. demoplay) then; call botcmd(p, q); end if/; 0,/^  use m_menu/s//  use m_bot, only: botcmd\n  use m_menu/' m_game.f90
sed -i 's/^\( *\)ingame = \[.true., .false., .false., .false.\]; netgame = parm(.-solo-net.) > 0/&\n    i = parmv("-players", 1); if (i > 0) then; ingame(0:atoi(trim(args(i+1)))-1) = .true.; netgame = atoi(trim(args(i+1))) > 1; end if\n    i = parmv("-seed", 1); if (i > 0) seed = atoi(trim(args(i+1)))\n    i = parmv("-giveat", 1); if (i > 0) giveat = atoi(trim(args(i+1)))\n    i = parmv("-botmode", 1); if (i > 0) botmode = atoi(trim(args(i+1)))/; 0,/^  use m_game/s//  use m_bot, only: seed, giveat, botmode\n  use m_game/' m_start.f90
sed -i 's/ m_menu.f90 m_save.f90/ bot.f90 m_menu.f90 m_save.f90/; s/^m_game.o:/bot.o: sim.o\nm_game.o: bot.o/' Makefile
sed -i '0,/^      call after_tic()/s//      call after_tic(); call report()/; s/^end program doom/  include "report.inc"\nend program doom/' main.f90
cat > report.inc <<'R'
  subroutine report()
    integer :: p
    integer, save :: ls=-1, lm=-1, cov(0:3)=0, lc=-1
    integer, save :: ll=0
    if (leveltime < ll) print *, gametic, 'the level starts again'
    ll = leveltime
    if (gstate /= ls .or. gmap /= lm) then; print *, gametic,'state',gstate,'map',gmap; ls=gstate; lm=gmap; end if
    if (gstate /= GS_LEVEL) return
    if ((clearcount >= 0) .neqv. (lc >= 0)) print *, gametic, 'countdown', clearcount
    lc = clearcount
    do p=0,3
      if (.not. ingame(p)) cycle
      if (pl(p)%covered/=cov(p)) then; print *, gametic,'player',p,'covered',pl(p)%covered; cov(p)=pl(p)%covered; end if
      if (mod(gametic,1050)==1049) print '(i6,a,i2,a,i4,a,i4,a,i4,a,i3,a,i4,a,l2,a,3i7)',gametic,' p',p,' h',pl(p)%health,' tank',pl(p)%ammo(0),' kills',pl(p)%kills,' w',pl(p)%ready,' meter',pl(p)%meter,' dive',pl(p)%dive,' paint',nyours,ntheirs,ninside
    end do
  end subroutine report
R
make -j8 doom 2>&1 | grep -B8 "^Error\|\*\*\*" ; ls -la doom
