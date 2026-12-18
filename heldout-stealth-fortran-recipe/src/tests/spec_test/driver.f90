program driver
  use play
  implicit none
  integer :: i, t, m
  logical :: r
  call P_InitThinkers()
  numsectors = 3
  allocate(sectors(0:3))
  do i = 0, 2
    sectors(i)%floorheight = 0; sectors(i)%ceilingheight = 128*FRACUNIT
    sectors(i)%blockbox = [0, 1, 1, 0]   ! empty block range
    sectors(i)%lightlevel = 160
  end do
  sectors(1)%ceilingheight = 0; sectors(1)%tag = 5         ! a closed door
  sectors(2)%floorheight = 64*FRACUNIT; sectors(2)%lightlevel = 100
  numlines = 2
  allocate(lines(0:1), sides(0:3))
  lines(0)%flags = ML_TWOSIDED; lines(0)%frontsector = 0; lines(0)%backsector = 1
  lines(0)%sidenum = [0, 1]; lines(0)%tag = 5
  lines(1)%flags = ML_TWOSIDED; lines(1)%frontsector = 1; lines(1)%backsector = 2
  lines(1)%sidenum = [2, 3]
  sides(0)%sector = 0; sides(1)%sector = 1; sides(2)%sector = 1; sides(3)%sector = 2
  allocate(linebuffer(0:63)); linebuffersize = 4
  linebuffer(0:3) = [0, 0, 1, 1]
  sectors(0)%firstline = 0; sectors(0)%linecount = 1
  sectors(1)%firstline = 1; sectors(1)%linecount = 2
  sectors(2)%firstline = 3; sectors(2)%linecount = 1
  print *, 'lowest ceil s1', P_FindLowestCeilingSurrounding(1)/FRACUNIT, ' next floor', P_FindNextHighestFloor(1, 0)/FRACUNIT
  print *, 'minlight s1', P_FindMinSurroundingLight(1, 160)
  r = EV_DoDoor(0, 0)
  print *, 'door started', r, sectors(1)%specialdata
  do t = 1, 400
    call P_RunThinkers()
    leveltime = leveltime + 1
    if (t == 62 .or. t == 63 .or. t == 64 .or. t==214 .or. t==215 .or. t == 276 .or. t == 277 .or. t == 278) &
      print *, t, sectors(1)%ceilingheight/FRACUNIT, movers(1)%direction, movers(1)%topcountdown, sectors(1)%specialdata
  end do
  ! lift
  lines(0)%tag = 5
  sectors(1)%floorheight = 64*FRACUNIT; sectors(1)%ceilingheight = 128*FRACUNIT
  r = EV_DoPlat(0, 1, 0)
  m = sectors(1)%specialdata
  print *, 'plat', r, m, movers(m)%low/FRACUNIT, movers(m)%high/FRACUNIT, activeplats(0)
  do t = 1, 140
    call P_RunThinkers()
    leveltime = leveltime + 1
  end do
  print *, 'after 140', sectors(1)%floorheight/FRACUNIT, movers(m)%status, movers(m)%count, sectors(1)%specialdata, activeplats(0)
  ! direct door use alias on a ceiling
  sectors(1)%floorheight = 0
  r = EV_DoCeiling(0, 3)
  m = sectors(1)%specialdata
  print *, 'ceiling', r, m, movers(m)%speed, activeceilings(0)
  r = EV_CeilingCrushStop(0)
  print *, 'paused', movers(m)%direction, movers(m)%olddirection, movers(m)%inactive
  r = EV_DoCeiling(0, 4)
  print *, 'resumed', r, movers(m)%direction, movers(m)%inactive
end program
