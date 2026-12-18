! INTERFACE module of the playsim (chapters 03 sec. 3, 04-08).
! Implementations are submodules of m_play (p_*.f90), so any area may call any other area.
! Conventions: mobj ids are 1-based (0 none); line/sector/side numbers are 0-based map numbers (-1 none);
! pn = player number 0..3; psp = PS_WEAPON / PS_FLASH; mover arguments are pool indices (doors(i), floors(i)...).
! To add a cross-area procedure: add its interface here with Edit (never rewrite this file; others edit it too).
module m_play
  use iso_fortran_env, only: int32
  use m_defs
  implicit none
  public

  abstract interface
    !> callback for p_blocklinesiterator: return .false. to stop
    logical function line_iter_f(ld)
      import :: int32
      integer(int32), intent(in) :: ld
    end function line_iter_f
    !> callback for p_blockthingsiterator: return .false. to stop
    logical function thing_iter_f(mo)
      import :: int32
      integer(int32), intent(in) :: mo
    end function thing_iter_f
    !> callback for p_pathtraverse: return .false. to stop
    logical function traverser_f(icpt)
      import :: intercept_t
      type(intercept_t), intent(in) :: icpt
    end function traverser_f
  end interface

  ! path traverse flags (05 sec. 7)
  integer(int32), parameter :: PT_ADDLINES = 1, PT_ADDTHINGS = 2, PT_EARLYOUT = 4

  interface

    ! ======================================================================== p_tick.f90 (ch01 sec. 3.1, ch04 sec. 1)
    !> one tic of "the level" (01 sec. 3.1 steps 3-7 / 04 sec. 1.1). The caller (game loop) decides whether the level
    !> runs this tic (pause, menu, variant waiting tics).
    module subroutine p_ticker()
    end subroutine p_ticker

    !> every object and mover takes its turn in order of creation (04 sec. 1.1 step 2, 1.2)
    module subroutine p_runthinkers()
    end subroutine p_runthinkers

    !> 01 sec. 3.1 level steps 1-2: .false. while paused, or menu open in single player (not playback) after the
    !> first tic of the level (viewz mark raw 1). The variant's waiting tics are decided by the game loop.
    module function p_levelruns() result(runs)
      logical :: runs
    end function p_levelruns

    ! ======================================================================== p_setup.f90 (ch03 sec. 3)
    !> level start, 03 sec. 3 steps 1-10 (loads the map via m_data, places things, deathmatch starts, specials)
    module subroutine p_setuplevel(episode, map)
      integer(int32), intent(in) :: episode, map
    end subroutine p_setuplevel

    ! ======================================================================== p_action.f90 (states.json actions)
    !> run the action of a state. For weapon actions (action_is_weapon) pn/psp are used, otherwise mo.
    module subroutine p_callaction(action, mo, pn, psp)
      integer(int32), intent(in) :: action, mo, pn, psp
    end subroutine p_callaction

    ! ======================================================================== p_mobj.f90 (ch04)
    !> 04 sec. 3.1: create an object; z may be ONFLOORZ / ONCEILINGZ. One draw. Returns its id.
    module function p_spawnmobj(x, y, z, type) result(mo)
      integer(int32), intent(in) :: x, y, z, type
      integer(int32) :: mo
    end function p_spawnmobj

    !> 04 sec. 3.2: remove an object
    module subroutine p_removemobj(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_removemobj

    !> 04 sec. 2: enter a state; returns .false. if the object was removed (state 0)
    module function p_setmobjstate(mo, state) result(alive)
      integer(int32), intent(in) :: mo, state
      logical :: alive
    end function p_setmobjstate

    !> 04 sec. 4: an object's turn
    module subroutine p_mobjthinker(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_mobjthinker

    !> 04 sec. 4.1: sideways movement
    module subroutine p_xymovement(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_xymovement

    !> 04 sec. 4.2: vertical movement
    module subroutine p_zmovement(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_zmovement

    !> 04 sec. 8.1: monsters coming back
    module subroutine p_nightmarerespawn(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_nightmarerespawn

    !> 04 sec. 8.2: one item may come back (once per tic)
    module subroutine p_respawnspecials()
    end subroutine p_respawnspecials

    !> 04 sec. 5.2: place one thing of the map
    module subroutine p_spawnmapthing(mt)
      type(mapthing_t), intent(in) :: mt
    end subroutine p_spawnmapthing

    !> 04 sec. 7.1: create a player's body at a start (mt%type 1..4 = player 0..3)
    module subroutine p_spawnplayer(mt)
      type(mapthing_t), intent(in) :: mt
    end subroutine p_spawnplayer

    !> 04 sec. 7.4: starting values of a player who waits to be reborn (G_PlayerReborn)
    module subroutine p_playerreborn(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_playerreborn

    !> 04 sec. 7.2 "testing a start" (G_CheckSpot); during level load the simpler test of 04 sec. 7.3
    module function p_checkspot(pn, mt) result(ok)
      integer(int32), intent(in) :: pn
      type(mapthing_t), intent(in) :: mt
      logical :: ok
    end function p_checkspot

    !> 04 sec. 7.3: body at a random deathmatch start (G_DeathMatchSpawnPlayer)
    module subroutine p_deathmatchspawnplayer(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_deathmatchspawnplayer

    !> 04 sec. 7.2: rebirth in a network game (G_DoReborn, network part)
    module subroutine p_rebornnet(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_rebornnet

    !> 04 sec. 6.3: bullet puff at x, y, z
    module subroutine p_spawnpuff(x, y, z)
      integer(int32), intent(in) :: x, y, z
    end subroutine p_spawnpuff

    !> 04 sec. 6.4: blood
    module subroutine p_spawnblood(x, y, z, damage)
      integer(int32), intent(in) :: x, y, z, damage
    end subroutine p_spawnblood

    !> 04 sec. 6.2: the launch check
    module subroutine p_checkmissilespawn(th)
      integer(int32), intent(in) :: th
    end subroutine p_checkmissilespawn

    !> 04 sec. 6.1: a missile explodes
    module subroutine p_explodemissile(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_explodemissile

    !> 04 sec. 6.2: a monster's missile from source at dest; returns the missile id
    module function p_spawnmissile(source, dest, type) result(th)
      integer(int32), intent(in) :: source, dest, type
      integer(int32) :: th
    end function p_spawnmissile

    !> 04 sec. 6.2: a player's missile
    module subroutine p_spawnplayermissile(source, type)
      integer(int32), intent(in) :: source, type
    end subroutine p_spawnplayermissile

    ! ======================================================================== p_user.f90 (ch04 sec. 9)
    !> 04 sec. 9.2: a player's tic
    module subroutine p_playerthink(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_playerthink

    !> 04 sec. 9.3: push along an angle (adds to the body's momentum)
    module subroutine p_thrust(pn, angle, move)
      integer(int32), intent(in) :: pn, angle, move
    end subroutine p_thrust

    !> 04 sec. 9.4: eye height and bob
    module subroutine p_calcheight(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_calcheight

    !> 04 sec. 9.6: dead player's tic
    module subroutine p_deaththink(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_deaththink

    ! ======================================================================== p_map.f90 (ch05)
    !> 05 sec. 1.1: side of a point for a map line: 0 front, 1 back
    module function p_pointonlineside(x, y, ld) result(side)
      integer(int32), intent(in) :: x, y, ld
      integer(int32) :: side
    end function p_pointonlineside

    !> 05 sec. 1.2: side of a point for a trace
    module function p_pointondivlineside(x, y, dl) result(side)
      integer(int32), intent(in) :: x, y
      type(divline_t), intent(in) :: dl
      integer(int32) :: side
    end function p_pointondivlineside

    !> 05: which side of a line a box is on: 0, 1, or -1 if it crosses
    module function p_boxonlineside(box, ld) result(side)
      integer(int32), intent(in) :: box(0:3), ld
      integer(int32) :: side
    end function p_boxonlineside

    !> divline of a map line
    module subroutine p_makedivline(ld, dl)
      integer(int32), intent(in) :: ld
      type(divline_t), intent(out) :: dl
    end subroutine p_makedivline

    !> 05 sec. 1.4: crossing fraction of v1 along v2 (P_InterceptVector(v2, v1))
    module function p_interceptvector(v2, v1) result(frac)
      type(divline_t), intent(in) :: v2, v1
      integer(int32) :: frac
    end function p_interceptvector

    !> 05 sec. 1.5: sets the last opening (opentop, openbottom, openrange, lowfloor)
    module subroutine p_lineopening(ld)
      integer(int32), intent(in) :: ld
    end subroutine p_lineopening

    !> 05 sec. 2: unlink an object from its sector and block lists
    module subroutine p_unsetthingposition(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_unsetthingposition

    !> 05 sec. 2: link an object at its x, y (sets subsector; links at the front of sector and cell lists)
    module subroutine p_setthingposition(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_setthingposition

    !> 05 sec. 2: visit the lines of cell (x, y) (block coordinates), every line once per validcount
    module function p_blocklinesiterator(x, y, func) result(cont)
      integer(int32), intent(in) :: x, y
      procedure(line_iter_f) :: func
      logical :: cont
    end function p_blocklinesiterator

    !> 05 sec. 2: visit the objects of cell (x, y)
    module function p_blockthingsiterator(x, y, func) result(cont)
      integer(int32), intent(in) :: x, y
      procedure(thing_iter_f) :: func
      logical :: cont
    end function p_blockthingsiterator

    !> 05 sec. 7: trace from (x1,y1) to (x2,y2); flags PT_xxx
    module function p_pathtraverse(x1, y1, x2, y2, flags, trav) result(cont)
      integer(int32), intent(in) :: x1, y1, x2, y2, flags
      procedure(traverser_f) :: trav
      logical :: cont
    end function p_pathtraverse

    !> 05 sec. 3: position check of thing at (x, y)
    module function p_checkposition(thing, x, y) result(ok)
      integer(int32), intent(in) :: thing, x, y
      logical :: ok
    end function p_checkposition

    !> 05 sec. 4: attempted move
    module function p_trymove(thing, x, y) result(ok)
      integer(int32), intent(in) :: thing, x, y
      logical :: ok
    end function p_trymove

    !> 05 sec. 5: teleport placement (kills what stands there)
    module function p_teleportmove(thing, x, y) result(ok)
      integer(int32), intent(in) :: thing, x, y
      logical :: ok
    end function p_teleportmove

    !> 05 sec. 6: sliding along walls
    module subroutine p_slidemove(mo)
      integer(int32), intent(in) :: mo
    end subroutine p_slidemove

    !> 05 sec. 8: aim; returns the slope, sets linetarget and attackrange
    module function p_aimlineattack(t1, angle, distance) result(slope)
      integer(int32), intent(in) :: t1, angle, distance
      integer(int32) :: slope
    end function p_aimlineattack

    !> 05 sec. 9: shot
    module subroutine p_lineattack(t1, angle, distance, slope, damage)
      integer(int32), intent(in) :: t1, angle, distance, slope, damage
    end subroutine p_lineattack

    !> 05 sec. 10: use the line in front of player pn
    module subroutine p_uselines(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_uselines

    !> 05 sec. 11: blast around spot, blamed on source
    module subroutine p_radiusattack(spot, source, damage)
      integer(int32), intent(in) :: spot, source, damage
    end subroutine p_radiusattack

    !> 05 sec. 12: a sector's floor/ceiling moved; returns .true. if something doesn't fit
    module function p_changesector(sector, crunch) result(nofit_)
      integer(int32), intent(in) :: sector
      logical, intent(in) :: crunch
      logical :: nofit_
    end function p_changesector

    ! ======================================================================== p_sight.f90 (ch05 sec. 13)
    !> 05 sec. 13: can t1 see t2?
    module function p_checksight(t1, t2) result(seen)
      integer(int32), intent(in) :: t1, t2
      logical :: seen
    end function p_checksight

    !> 16 sec. 16.5.9: version 1.2 line of sight through the blocks (in p_map.f90; p_checksight calls it after the
    !> reject test). sz = eye height, top/bottom = initial slopes (raw differences).
    module function p_checksight12(t1, t2, sz, top, bottom) result(seen)
      integer(int32), intent(in) :: t1, t2, sz, top, bottom
      logical :: seen
    end function p_checksight12

    ! ======================================================================== p_enemy.f90 (ch06)
    !> 06 sec. 1: a shot is heard
    module subroutine p_noisealert(target, emitter)
      integer(int32), intent(in) :: target, emitter
    end subroutine p_noisealert

    !> 06 sec. 3.1
    module function p_checkmeleerange(actor) result(ok)
      integer(int32), intent(in) :: actor
      logical :: ok
    end function p_checkmeleerange

    !> 06 sec. 3.2
    module function p_checkmissilerange(actor) result(ok)
      integer(int32), intent(in) :: actor
      logical :: ok
    end function p_checkmissilerange

    !> 06 sec. 4.1: take a step in movedir
    module function p_move(actor) result(ok)
      integer(int32), intent(in) :: actor
      logical :: ok
    end function p_move

    !> 06 sec. 4.2
    module function p_trywalk(actor) result(ok)
      integer(int32), intent(in) :: actor
      logical :: ok
    end function p_trywalk

    !> 06 sec. 4.3
    module subroutine p_newchasedir(actor)
      integer(int32), intent(in) :: actor
    end subroutine p_newchasedir

    !> 06 sec. 2.1
    module function p_lookforplayers(actor, allaround) result(found)
      integer(int32), intent(in) :: actor
      logical, intent(in) :: allaround
      logical :: found
    end function p_lookforplayers
    !> 06 sec. 5.1: fast monsters at the start of a new game. Call BEFORE gameskill is set to the new skill
    !> (compares the new `skill` with the old gameskill, and looks at fastparm), as G_InitNew does.
    module subroutine p_applyfastmonsters(skill)
      integer(int32), intent(in) :: skill
    end subroutine p_applyfastmonsters

    ! ---- monster / object actions (06 sec. 12). Called through p_callaction.
    module subroutine a_look_for_a_target(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chase(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chase_with_hoof_step(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chase_with_metal_step(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chase_with_arachnotron_step(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_face_target(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_zombieman_shot(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_shotgun_guy_shot(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chaingunner_shot(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_chaingunner_keeps_firing(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_mastermind_keeps_firing(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_imp_attack(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_demon_bite(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_cacodemon_attack(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_baron_attack(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_cyberdemon_rocket(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_arachnotron_shot(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_revenant_swing(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_revenant_punch(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_revenant_launch(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_homing(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_mancubus_ready(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_mancubus_volley_1(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_mancubus_volley_2(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_mancubus_volley_3(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_arch_vile_chase(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_arch_vile_start(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_arch_vile_mark(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_arch_vile_blast(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_fire_follows(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_fire_follows_with_crackle(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_fire_starts(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_lost_soul_charge(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_pain_elemental_attack(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_pain_elemental_death(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_pain_sound(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_become_passable(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_death_cry(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_gib_sound(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_player_death_cry(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_explode(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_last_boss(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_last_keen(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_icon_wakes(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_icon_pain(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_icon_death_explosions(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_icon_ends_level(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_icon_explosion_again(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_spit_cube(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_cube_flies(mo)
      integer(int32), intent(in) :: mo
    end subroutine
    module subroutine a_cube_flies_with_sound(mo)
      integer(int32), intent(in) :: mo
    end subroutine

    ! ======================================================================== p_weapon.f90 (ch07 sec. 1-3)
    !> 07 sec. 1.1: a weapon/flash picture enters a state
    module subroutine p_setpsprite(pn, position, state)
      integer(int32), intent(in) :: pn, position, state
    end subroutine p_setpsprite

    !> 07 sec. 1.3: player enters a level
    module subroutine p_setuppsprites(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_setuppsprites

    !> 07 sec. 1.2: the pictures' tic
    module subroutine p_movepsprites(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_movepsprites

    !> 07: the weapon goes down (player died)
    module subroutine p_dropweapon(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_dropweapon

    !> 07 sec. 2.1: start raising the next weapon
    module subroutine p_bringupweapon(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_bringupweapon

    !> 07 sec. 2.5: enough ammo? else choose another weapon
    module function p_checkammo(pn) result(ok)
      integer(int32), intent(in) :: pn
      logical :: ok
    end function p_checkammo

    !> 07 sec. 2.4
    module subroutine p_fireweapon(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_fireweapon

    ! ---- weapon picture actions (07 sec. 10), called through p_callaction with (pn, psp)
    module subroutine a_weapon_ready(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_raise_weapon(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_lower_weapon(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_refire(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_check_reload(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_gun_flash(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_light_off(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_light_1(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_light_2(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_punch(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_saw(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_pistol(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_shotgun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_super_shotgun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_chaingun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_open_super_shotgun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_load_super_shotgun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_close_super_shotgun(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_rocket(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_plasma(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_bfg_charge_sound(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    module subroutine a_fire_bfg(pn, psp)
      integer(int32), intent(in) :: pn, psp
    end subroutine
    !> 07 sec. 3.7: an OBJECT action (the BFG shot)
    module subroutine a_bfg_rays(mo)
      integer(int32), intent(in) :: mo
    end subroutine

    ! ======================================================================== p_inter.f90 (ch07 sec. 4-7)
    !> 07 sec. 4.1: num loads (0 = half a load for dropped items is the caller's choice per spec)
    module function p_giveammo(pn, ammo, num) result(ok)
      integer(int32), intent(in) :: pn, ammo, num
      logical :: ok
    end function p_giveammo

    !> 07 sec. 4.2
    module function p_giveweapon(pn, weapon, dropped) result(ok)
      integer(int32), intent(in) :: pn, weapon
      logical, intent(in) :: dropped
      logical :: ok
    end function p_giveweapon

    !> 07 sec. 4.3
    module function p_givebody(pn, num) result(ok)
      integer(int32), intent(in) :: pn, num
      logical :: ok
    end function p_givebody

    !> 07 sec. 4.3
    module function p_givearmor(pn, armortype) result(ok)
      integer(int32), intent(in) :: pn, armortype
      logical :: ok
    end function p_givearmor

    !> 07 sec. 4.3
    module subroutine p_givecard(pn, card)
      integer(int32), intent(in) :: pn, card
    end subroutine p_givecard

    !> 07 sec. 4.3
    module function p_givepower(pn, power) result(ok)
      integer(int32), intent(in) :: pn, power
      logical :: ok
    end function p_givepower

    !> 07 sec. 5: toucher touches item special
    module subroutine p_touchspecialthing(special, toucher)
      integer(int32), intent(in) :: special, toucher
    end subroutine p_touchspecialthing

    !> 07 sec. 7: death
    module subroutine p_killmobj(source, target)
      integer(int32), intent(in) :: source, target
    end subroutine p_killmobj

    !> 07 sec. 6: damage (inflictor = cause, source = attacker; 0 = none)
    module subroutine p_damagemobj(target, inflictor, source, damage)
      integer(int32), intent(in) :: target, inflictor, source, damage
    end subroutine p_damagemobj

    ! ======================================================================== p_spec.f90 (ch08 sec. 0-3, 11, 12)
    !> side number `side` (0/1) of line `line` of sector's line list entry: sides(lines(linebuffer(first+line))%sidenum(side))
    module function getside(currentsector, line, side) result(sd)
      integer(int32), intent(in) :: currentsector, line, side
      integer(int32) :: sd
    end function getside

    !> sector of that side
    module function getsector(currentsector, line, side) result(sec)
      integer(int32), intent(in) :: currentsector, line, side
      integer(int32) :: sec
    end function getsector

    !> is the line-th line of the sector's list two-sided (flag)?
    module function twosided(sector, line) result(yes)
      integer(int32), intent(in) :: sector, line
      logical :: yes
    end function twosided

    !> 08 sec. 0.1: neighbor across a line, -1 if none
    module function getnextsector(ld, sec) result(other)
      integer(int32), intent(in) :: ld, sec
      integer(int32) :: other
    end function getnextsector

    !> 08 sec. 0.2 heights from neighbors
    module function p_findlowestfloorsurrounding(sec) result(h)
      integer(int32), intent(in) :: sec
      integer(int32) :: h
    end function p_findlowestfloorsurrounding
    module function p_findhighestfloorsurrounding(sec) result(h)
      integer(int32), intent(in) :: sec
      integer(int32) :: h
    end function p_findhighestfloorsurrounding
    module function p_findnexthighestfloor(sec, currentheight) result(h)
      integer(int32), intent(in) :: sec, currentheight
      integer(int32) :: h
    end function p_findnexthighestfloor
    module function p_findlowestceilingsurrounding(sec) result(h)
      integer(int32), intent(in) :: sec
      integer(int32) :: h
    end function p_findlowestceilingsurrounding
    module function p_findhighestceilingsurrounding(sec) result(h)
      integer(int32), intent(in) :: sec
      integer(int32) :: h
    end function p_findhighestceilingsurrounding
    !> 08 sec. 0.2 darkest light (max = the sector's own light)
    module function p_findminsurroundinglight(sec, maxlight) result(l)
      integer(int32), intent(in) :: sec, maxlight
      integer(int32) :: l
    end function p_findminsurroundinglight

    !> next sector after `start` whose tag equals the line's tag, -1 if none (08 sec. 0.1 tagged sectors)
    module function p_findsectorfromlinetag(ld, start) result(sec)
      integer(int32), intent(in) :: ld, start
      integer(int32) :: sec
    end function p_findsectorfromlinetag

    !> 08 sec. 1.1: thing crossed line linenum from side
    module subroutine p_crossspecialline(linenum, side, thing)
      integer(int32), intent(in) :: linenum, side, thing
    end subroutine p_crossspecialline

    !> 08 sec. 1.3: thing shot line
    module subroutine p_shootspecialline(thing, ld)
      integer(int32), intent(in) :: thing, ld
    end subroutine p_shootspecialline

    !> 08 sec. 1.2: thing uses line from side; returns .false. if nothing could be used
    module function p_usespecialline(thing, ld, side) result(used)
      integer(int32), intent(in) :: thing, ld, side
      logical :: used
    end function p_usespecialline

    !> 08 sec. 3.2: standing in a special sector
    module subroutine p_playerinspecialsector(pn)
      integer(int32), intent(in) :: pn
    end subroutine p_playerinspecialsector

    !> 08 sec. 11/12 end of tic: level timer, animations, scrolling walls, returning switches (01 sec. 3.1 level step 5)
    module subroutine p_updatespecials()
    end subroutine p_updatespecials

    !> 08 sec. 12: start of a level
    module subroutine p_spawnspecials()
    end subroutine p_spawnspecials

    ! ======================================================================== p_floor.f90 (ch08 sec. 5.1, 6)
    !> 08 sec. 5.1: move a floor (floorOrCeiling 0) or ceiling (1); returns RES_xxx
    module function t_moveplane(sector, speed, dest, crush, floororceiling, direction) result(res)
      integer(int32), intent(in) :: sector, speed, dest, crush, floororceiling, direction
      integer(int32) :: res
    end function t_moveplane

    !> 08 sec. 6.1: a floor's turn
    module subroutine t_movefloor(fl)
      integer(int32), intent(in) :: fl
    end subroutine t_movefloor

    !> 08 sec. 6.2: start floors on the tagged sectors; returns 1 if any started
    module function ev_dofloor(ld, type) result(rtn)
      integer(int32), intent(in) :: ld, type
      integer(int32) :: rtn
    end function ev_dofloor

    !> 08 sec. 6.3: stairs
    module function ev_buildstairs(ld, type) result(rtn)
      integer(int32), intent(in) :: ld, type
      integer(int32) :: rtn
    end function ev_buildstairs

    !> 08 sec. 6.4: donut
    module function ev_donut(ld) result(rtn)
      integer(int32), intent(in) :: ld
      integer(int32) :: rtn
    end function ev_donut

    ! ======================================================================== p_doors.f90 (ch08 sec. 5)
    !> 08 sec. 5.3: a door's turn
    module subroutine t_verticaldoor(door)
      integer(int32), intent(in) :: door
    end subroutine t_verticaldoor

    !> 08 sec. 5.2: tagged door with key check
    module function ev_dolockeddoor(ld, type, thing) result(rtn)
      integer(int32), intent(in) :: ld, type, thing
      integer(int32) :: rtn
    end function ev_dolockeddoor

    !> 08 sec. 5.2: tagged door
    module function ev_dodoor(ld, type) result(rtn)
      integer(int32), intent(in) :: ld, type
      integer(int32) :: rtn
    end function ev_dodoor

    !> 08 sec. 5.4: direct door
    module subroutine ev_verticaldoor(ld, thing)
      integer(int32), intent(in) :: ld, thing
    end subroutine ev_verticaldoor

    !> 08 sec. 5.5
    module subroutine p_spawndoorclosein30(sec)
      integer(int32), intent(in) :: sec
    end subroutine p_spawndoorclosein30

    !> 08 sec. 5.5
    module subroutine p_spawndoorraisein5mins(sec, secnum)
      integer(int32), intent(in) :: sec, secnum
    end subroutine p_spawndoorraisein5mins

    ! ======================================================================== p_ceilng.f90 (ch08 sec. 7)
    !> 08 sec. 7.2: a ceiling's turn (does nothing while paused)
    module subroutine t_moveceiling(c)
      integer(int32), intent(in) :: c
    end subroutine t_moveceiling

    !> 08 sec. 7.1
    module function ev_doceiling(ld, type) result(rtn)
      integer(int32), intent(in) :: ld, type
      integer(int32) :: rtn
    end function ev_doceiling

    !> 08 sec. 7.3
    module subroutine p_addactiveceiling(c)
      integer(int32), intent(in) :: c
    end subroutine p_addactiveceiling
    module subroutine p_removeactiveceiling(c)
      integer(int32), intent(in) :: c
    end subroutine p_removeactiveceiling
    module subroutine p_activateinstasisceiling(ld)
      integer(int32), intent(in) :: ld
    end subroutine p_activateinstasisceiling
    module function ev_ceilingcrushstop(ld) result(rtn)
      integer(int32), intent(in) :: ld
      integer(int32) :: rtn
    end function ev_ceilingcrushstop

    ! ======================================================================== p_plats.f90 (ch08 sec. 8)
    !> 08 sec. 8.2: a lift's turn (does nothing while paused)
    module subroutine t_platraise(p)
      integer(int32), intent(in) :: p
    end subroutine t_platraise

    !> 08 sec. 8.1
    module function ev_doplat(ld, type, amount) result(rtn)
      integer(int32), intent(in) :: ld, type, amount
      integer(int32) :: rtn
    end function ev_doplat

    !> 08 sec. 8.3
    module subroutine p_addactiveplat(p)
      integer(int32), intent(in) :: p
    end subroutine p_addactiveplat
    module subroutine p_removeactiveplat(p)
      integer(int32), intent(in) :: p
    end subroutine p_removeactiveplat
    module subroutine p_activateinstasis(tag)
      integer(int32), intent(in) :: tag
    end subroutine p_activateinstasis
    module subroutine ev_stopplat(ld)
      integer(int32), intent(in) :: ld
    end subroutine ev_stopplat

    ! ======================================================================== p_lights.f90 (ch08 sec. 4)
    module subroutine t_lightflash(i)
      integer(int32), intent(in) :: i
    end subroutine t_lightflash
    module subroutine t_strobeflash(i)
      integer(int32), intent(in) :: i
    end subroutine t_strobeflash
    module subroutine t_glow(i)
      integer(int32), intent(in) :: i
    end subroutine t_glow
    module subroutine t_fireflicker(i)
      integer(int32), intent(in) :: i
    end subroutine t_fireflicker
    !> 08 sec. 4.1
    module subroutine p_spawnlightflash(sec)
      integer(int32), intent(in) :: sec
    end subroutine p_spawnlightflash
    !> 08 sec. 4.2 (fastorslow = dark time, insync)
    module subroutine p_spawnstrobeflash(sec, fastorslow, insync)
      integer(int32), intent(in) :: sec, fastorslow
      logical, intent(in) :: insync
    end subroutine p_spawnstrobeflash
    !> 08 sec. 4.4
    module subroutine p_spawnglowinglight(sec)
      integer(int32), intent(in) :: sec
    end subroutine p_spawnglowinglight
    !> 08 sec. 4.3
    module subroutine p_spawnfireflicker(sec)
      integer(int32), intent(in) :: sec
    end subroutine p_spawnfireflicker
    !> 08 sec. 4.5 line rules
    module subroutine ev_startlightstrobing(ld)
      integer(int32), intent(in) :: ld
    end subroutine ev_startlightstrobing
    module subroutine ev_turntaglightsoff(ld)
      integer(int32), intent(in) :: ld
    end subroutine ev_turntaglightsoff
    module subroutine ev_lightturnon(ld, bright)
      integer(int32), intent(in) :: ld, bright
    end subroutine ev_lightturnon

    ! ======================================================================== p_switch.f90 (ch08 sec. 10)
    !> 08 sec. 10: change the switch texture of the line (useagain: special can be repeated)
    module subroutine p_changeswitchtexture(ld, useagain)
      integer(int32), intent(in) :: ld
      logical, intent(in) :: useagain
    end subroutine p_changeswitchtexture

    !> 08 sec. 10: store a returning switch
    module subroutine p_startbutton(ld, where, texture, time)
      integer(int32), intent(in) :: ld, where, texture, time
    end subroutine p_startbutton

    ! ======================================================================== p_telept.f90 (ch08 sec. 9)
    module function ev_teleport(ld, side, thing) result(rtn)
      integer(int32), intent(in) :: ld, side, thing
      integer(int32) :: rtn
    end function ev_teleport

  end interface

end module m_play
