//! Dispatch of state actions (ch06 §12, ch07 §10) — OWNER: agent B.
//! Object states run the monster/object rules; weapon picture states run the weapon rules.
//! An action of the other kind in a state (only possible with a patch) does nothing.
use super::*;
use crate::action::Action as A;

/// The action of a state an object has just entered (ch04 §2 step 3).
pub fn mobj_action(w: &mut World, id: MobjId, action: A) {
    // VARIANT §5: what the host's states do
    if w.mobjs[id].possessor.is_some() && possess::host_action(w, id, action) {
        return;
    }
    match action {
        A::None => {}
        A::LookForATarget => enemy::a_look(w, id),
        A::Chase => enemy::a_chase(w, id),
        A::ChaseWithHoofStep => {
            w.start_sound(Some(id), crate::defs::SFX_HOOF);
            enemy::a_chase(w, id)
        }
        A::ChaseWithMetalStep => {
            w.start_sound(Some(id), crate::defs::SFX_METAL);
            enemy::a_chase(w, id)
        }
        A::ChaseWithArachnotronStep => {
            w.start_sound(Some(id), crate::defs::SFX_BSPWLK);
            enemy::a_chase(w, id)
        }
        A::FaceTarget => enemy::a_face_target(w, id),
        A::ZombiemanShot => enemy::a_pos_attack(w, id),
        A::ShotgunGuyShot => enemy::a_spos_attack(w, id),
        A::ChaingunnerShot => enemy::a_cpos_attack(w, id),
        A::ChaingunnerKeepsFiring => enemy::a_refire(w, id, 40),
        A::MastermindKeepsFiring => enemy::a_refire(w, id, 10),
        A::ImpAttack => enemy::a_troop_attack(w, id),
        A::DemonBite => enemy::a_sarg_attack(w, id),
        A::CacodemonAttack => enemy::a_head_attack(w, id),
        A::BaronAttack => enemy::a_bruis_attack(w, id),
        A::CyberdemonRocket => enemy::a_cyber_attack(w, id),
        A::ArachnotronShot => enemy::a_bspi_attack(w, id),
        A::RevenantSwing => enemy::a_skel_whoosh(w, id),
        A::RevenantPunch => enemy::a_skel_fist(w, id),
        A::RevenantLaunch => enemy::a_skel_missile(w, id),
        A::Homing => enemy::a_tracer(w, id),
        A::MancubusReady => enemy::a_fat_raise(w, id),
        A::MancubusVolley1 => enemy::a_fat_attack(w, id, 1),
        A::MancubusVolley2 => enemy::a_fat_attack(w, id, 2),
        A::MancubusVolley3 => enemy::a_fat_attack(w, id, 3),
        A::ArchVileChase => enemy::a_vile_chase(w, id),
        A::ArchVileStart => w.start_sound(Some(id), crate::defs::SFX_VILATK),
        A::ArchVileMark => enemy::a_vile_target(w, id),
        A::ArchVileBlast => enemy::a_vile_attack(w, id),
        A::FireStarts => {
            w.start_sound(Some(id), crate::defs::SFX_FLAMST);
            enemy::a_fire(w, id)
        }
        A::FireFollows => enemy::a_fire(w, id),
        A::FireFollowsWithCrackle => {
            w.start_sound(Some(id), crate::defs::SFX_FLAME);
            enemy::a_fire(w, id)
        }
        A::LostSoulCharge => enemy::a_skull_attack(w, id),
        A::PainElementalAttack => enemy::a_pain_attack(w, id),
        A::PainElementalDeath => enemy::a_pain_die(w, id),
        A::PainSound => enemy::a_pain(w, id),
        A::BecomePassable => enemy::a_fall(w, id),
        A::DeathCry => enemy::a_scream(w, id),
        A::GibSound => w.start_sound(Some(id), crate::defs::SFX_SLOP),
        A::PlayerDeathCry => enemy::a_player_scream(w, id),
        A::Explode => enemy::a_explode(w, id),
        A::LastBoss => enemy::a_boss_death(w, id),
        A::LastKeen => enemy::a_keen_die(w, id),
        A::IconWakes => enemy::a_brain_awake(w, id),
        A::IconPain => w.start_sound(None, crate::defs::SFX_BOSPN),
        A::IconDeathExplosions => enemy::a_brain_scream(w, id),
        A::IconEndsLevel => w.exit_request = Some(false),
        A::IconExplosionAgain => enemy::a_brain_explode(w, id),
        A::SpitCube => enemy::a_brain_spit(w, id),
        A::CubeFliesWithSound => {
            w.start_sound(Some(id), crate::defs::SFX_BOSCUB);
            enemy::a_spawn_fly(w, id)
        }
        A::CubeFlies => enemy::a_spawn_fly(w, id),
        A::BFGRays => pspr::a_bfg_spray(w, id),
        // weapon actions in an object state: nothing
        _ => {}
    }
}

/// The action of a state a weapon picture has just entered (ch07 §1.1 step 4).
pub fn psp_action(w: &mut World, p: usize, pos: usize, action: A) {
    use pspr::*;
    match action {
        A::WeaponReady => a_weapon_ready(w, p, pos),
        A::LowerWeapon => a_lower(w, p, pos),
        A::RaiseWeapon => a_raise(w, p, pos),
        A::Punch => a_punch(w, p),
        A::Refire => a_refire(w, p),
        A::FirePistol => a_fire_pistol(w, p),
        A::FireShotgun => a_fire_shotgun(w, p),
        A::FireSuperShotgun => a_fire_shotgun2(w, p),
        A::CheckReload => {
            check_ammo(w, p);
        }
        A::OpenSuperShotgun => body_sound(w, p, crate::defs::SFX_DBOPN),
        A::LoadSuperShotgun => body_sound(w, p, crate::defs::SFX_DBLOAD),
        A::CloseSuperShotgun => {
            body_sound(w, p, crate::defs::SFX_DBCLS);
            a_refire(w, p)
        }
        A::FireChaingun => a_fire_cgun(w, p, pos),
        A::GunFlash => a_gun_flash(w, p),
        A::FireRocket => a_fire_missile(w, p),
        A::Saw => a_saw(w, p),
        A::FirePlasma => a_fire_plasma(w, p),
        A::BFGChargeSound => body_sound(w, p, crate::defs::SFX_BFG),
        A::FireBFG => a_fire_bfg(w, p),
        A::LightOff => w.players[p].extralight = 0,
        A::Light1 => w.players[p].extralight = 1,
        A::Light2 => w.players[p].extralight = 2,
        // object actions in a weapon state: nothing
        _ => {}
    }
}
