! Chapter 03 sec. 3: level start. (Step 3, stopping sounds and choosing the music, has no effect on the game state
! and is done by the caller -- the game loop -- right before p_setuplevel; the order of results is the same.)
submodule (m_play) p_setup
  use m_wad, only: w_getnumforname
  use m_data, only: d_loadmap, map_lumpname
  implicit none
contains

  module procedure p_setuplevel
    integer(int32) :: i, lumpnum, cutoff
    logical :: has
    ! 1. totals
    totalkills = 0; totalitems = 0; totalsecret = 0
    wminfo%maxfrags = 0
    wminfo%partime = 180
    do i = 0, MAXPLAYERS - 1
      players(i)%killcount = 0
      players(i)%secretcount = 0
      players(i)%itemcount = 0
    end do
    ! 2. mark: no tic of this level has run yet
    players(consoleplayer)%viewz = 1
    ! 4. all objects and movers of the previous level are gone
    call pools_reset()
    activeceilings = 0
    activeplats = 0
    ! 5. find the map; level clock 0
    lumpnum = w_getnumforname(map_lumpname(episode, map))
    leveltime = 0
    ! 6. load the map
    call d_loadmap(lumpnum)
    call pools_reserve(nummapthings + 4096)
    bodyqueslot = 0
    numdeathmatchstarts = 0
    ! 7. things, in the order of the lump (04 sec. 5.1: outside Doom II some numbers end the placing)
    cutoff = nummapthings
    do i = 0, nummapthings - 1
      if (gamemode /= GM_COMMERCIAL) then
        select case (mapthings(i)%type)
        case (64, 65, 66, 67, 68, 69, 71, 84, 88, 89)
          cutoff = i
          exit
        end select
      end if
      call p_spawnmapthing(mapthings(i))
    end do
    if (deathmatch == 0) then
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        has = any(mapthings(0:cutoff-1)%type == i + 1)
        if (.not. has) call i_error('P_SetupLevel: missing player ' // itoa(i + 1) // ' start')
      end do
    end if
    ! 8. deathmatch bodies
    if (deathmatch /= 0) then
      do i = 0, MAXPLAYERS - 1
        if (playeringame(i)) then
          players(i)%mo = 0
          call p_deathmatchspawnplayer(i)
        end if
      end do
    end if
    ! 9. items to come back
    iquehead = 0
    iquetail = 0
    ! 10. specials
    call p_spawnspecials()
  end procedure p_setuplevel

end submodule p_setup
