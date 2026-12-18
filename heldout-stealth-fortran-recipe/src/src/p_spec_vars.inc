  ! ---- chapter 08 state (included in the declaration part of module play) ----
  ! results of one plane movement (chapter 08 §5.1)
  integer, parameter :: PL_MOVED = 0, PL_BLOCKED = 1, PL_ARRIVED = 2
  ! lists of ceilings and lifts (§7.3, §8.3): mover indices, 0 = free place
  integer, parameter :: MAXCEILINGS = 30, MAXPLATS = 30
  integer :: activeceilings(0:MAXCEILINGS-1) = 0
  integer :: activeplats(0:MAXPLATS-1) = 0
  ! scrolling walls (§11.2): line numbers
  integer, parameter :: MAXLINEANIMS = 66
  integer :: linespeciallist(0:MAXLINEANIMS-1) = -1
  integer :: numlinespecials = 0
  ! switch textures (§10): pairs (off, on) in file order, texture numbers
  integer :: sp_switchlist(0:2*NUMSWITCHES-1) = -1
  integer :: sp_numswitches = 0
  ! animated textures and flats (§11.1)
  integer :: sp_numanims = 0
  logical :: sp_anim_istexture(NUMANIMDEFS) = .false.
  integer :: sp_anim_basepic(NUMANIMDEFS) = 0, sp_anim_picnum(NUMANIMDEFS) = 0
  integer :: sp_anim_numpics(NUMANIMDEFS) = 0, sp_anim_speed(NUMANIMDEFS) = 8
