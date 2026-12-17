/// Actions of states, by their label in states.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    None,
    /// `light off`
    LightOff,
    /// `weapon ready`
    WeaponReady,
    /// `lower weapon`
    LowerWeapon,
    /// `raise weapon`
    RaiseWeapon,
    /// `punch`
    Punch,
    /// `refire`
    Refire,
    /// `fire pistol`
    FirePistol,
    /// `light 1`
    Light1,
    /// `fire shotgun`
    FireShotgun,
    /// `light 2`
    Light2,
    /// `fire super shotgun`
    FireSuperShotgun,
    /// `check reload`
    CheckReload,
    /// `open super shotgun`
    OpenSuperShotgun,
    /// `load super shotgun`
    LoadSuperShotgun,
    /// `close super shotgun`
    CloseSuperShotgun,
    /// `fire chaingun`
    FireChaingun,
    /// `gun flash`
    GunFlash,
    /// `fire rocket`
    FireRocket,
    /// `saw`
    Saw,
    /// `fire plasma`
    FirePlasma,
    /// `BFG charge sound`
    BFGChargeSound,
    /// `fire BFG`
    FireBFG,
    /// `BFG rays`
    BFGRays,
    /// `explode`
    Explode,
    /// `pain sound`
    PainSound,
    /// `player death cry`
    PlayerDeathCry,
    /// `become passable`
    BecomePassable,
    /// `gib sound`
    GibSound,
    /// `look for a target`
    LookForATarget,
    /// `chase`
    Chase,
    /// `face target`
    FaceTarget,
    /// `zombieman shot`
    ZombiemanShot,
    /// `death cry`
    DeathCry,
    /// `shotgun guy shot`
    ShotgunGuyShot,
    /// `arch-vile chase`
    ArchVileChase,
    /// `arch-vile start`
    ArchVileStart,
    /// `arch-vile mark`
    ArchVileMark,
    /// `arch-vile blast`
    ArchVileBlast,
    /// `fire starts`
    FireStarts,
    /// `fire follows`
    FireFollows,
    /// `fire follows with crackle`
    FireFollowsWithCrackle,
    /// `homing`
    Homing,
    /// `revenant swing`
    RevenantSwing,
    /// `revenant punch`
    RevenantPunch,
    /// `revenant launch`
    RevenantLaunch,
    /// `mancubus ready`
    MancubusReady,
    /// `mancubus volley 1`
    MancubusVolley1,
    /// `mancubus volley 2`
    MancubusVolley2,
    /// `mancubus volley 3`
    MancubusVolley3,
    /// `last boss`
    LastBoss,
    /// `chaingunner shot`
    ChaingunnerShot,
    /// `chaingunner keeps firing`
    ChaingunnerKeepsFiring,
    /// `imp attack`
    ImpAttack,
    /// `demon bite`
    DemonBite,
    /// `cacodemon attack`
    CacodemonAttack,
    /// `baron attack`
    BaronAttack,
    /// `lost soul charge`
    LostSoulCharge,
    /// `chase with metal step`
    ChaseWithMetalStep,
    /// `mastermind keeps firing`
    MastermindKeepsFiring,
    /// `chase with arachnotron step`
    ChaseWithArachnotronStep,
    /// `arachnotron shot`
    ArachnotronShot,
    /// `chase with hoof step`
    ChaseWithHoofStep,
    /// `cyberdemon rocket`
    CyberdemonRocket,
    /// `pain elemental attack`
    PainElementalAttack,
    /// `pain elemental death`
    PainElementalDeath,
    /// `last Keen`
    LastKeen,
    /// `Icon pain`
    IconPain,
    /// `Icon death explosions`
    IconDeathExplosions,
    /// `Icon ends level`
    IconEndsLevel,
    /// `Icon wakes`
    IconWakes,
    /// `spit cube`
    SpitCube,
    /// `cube flies with sound`
    CubeFliesWithSound,
    /// `cube flies`
    CubeFlies,
    /// `Icon explosion again`
    IconExplosionAgain,
}

impl Action {
    pub fn from_label(s: &str) -> Action {
        match s {
            "light off" => Action::LightOff,
            "weapon ready" => Action::WeaponReady,
            "lower weapon" => Action::LowerWeapon,
            "raise weapon" => Action::RaiseWeapon,
            "punch" => Action::Punch,
            "refire" => Action::Refire,
            "fire pistol" => Action::FirePistol,
            "light 1" => Action::Light1,
            "fire shotgun" => Action::FireShotgun,
            "light 2" => Action::Light2,
            "fire super shotgun" => Action::FireSuperShotgun,
            "check reload" => Action::CheckReload,
            "open super shotgun" => Action::OpenSuperShotgun,
            "load super shotgun" => Action::LoadSuperShotgun,
            "close super shotgun" => Action::CloseSuperShotgun,
            "fire chaingun" => Action::FireChaingun,
            "gun flash" => Action::GunFlash,
            "fire rocket" => Action::FireRocket,
            "saw" => Action::Saw,
            "fire plasma" => Action::FirePlasma,
            "BFG charge sound" => Action::BFGChargeSound,
            "fire BFG" => Action::FireBFG,
            "BFG rays" => Action::BFGRays,
            "explode" => Action::Explode,
            "pain sound" => Action::PainSound,
            "player death cry" => Action::PlayerDeathCry,
            "become passable" => Action::BecomePassable,
            "gib sound" => Action::GibSound,
            "look for a target" => Action::LookForATarget,
            "chase" => Action::Chase,
            "face target" => Action::FaceTarget,
            "zombieman shot" => Action::ZombiemanShot,
            "death cry" => Action::DeathCry,
            "shotgun guy shot" => Action::ShotgunGuyShot,
            "arch-vile chase" => Action::ArchVileChase,
            "arch-vile start" => Action::ArchVileStart,
            "arch-vile mark" => Action::ArchVileMark,
            "arch-vile blast" => Action::ArchVileBlast,
            "fire starts" => Action::FireStarts,
            "fire follows" => Action::FireFollows,
            "fire follows with crackle" => Action::FireFollowsWithCrackle,
            "homing" => Action::Homing,
            "revenant swing" => Action::RevenantSwing,
            "revenant punch" => Action::RevenantPunch,
            "revenant launch" => Action::RevenantLaunch,
            "mancubus ready" => Action::MancubusReady,
            "mancubus volley 1" => Action::MancubusVolley1,
            "mancubus volley 2" => Action::MancubusVolley2,
            "mancubus volley 3" => Action::MancubusVolley3,
            "last boss" => Action::LastBoss,
            "chaingunner shot" => Action::ChaingunnerShot,
            "chaingunner keeps firing" => Action::ChaingunnerKeepsFiring,
            "imp attack" => Action::ImpAttack,
            "demon bite" => Action::DemonBite,
            "cacodemon attack" => Action::CacodemonAttack,
            "baron attack" => Action::BaronAttack,
            "lost soul charge" => Action::LostSoulCharge,
            "chase with metal step" => Action::ChaseWithMetalStep,
            "mastermind keeps firing" => Action::MastermindKeepsFiring,
            "chase with arachnotron step" => Action::ChaseWithArachnotronStep,
            "arachnotron shot" => Action::ArachnotronShot,
            "chase with hoof step" => Action::ChaseWithHoofStep,
            "cyberdemon rocket" => Action::CyberdemonRocket,
            "pain elemental attack" => Action::PainElementalAttack,
            "pain elemental death" => Action::PainElementalDeath,
            "last Keen" => Action::LastKeen,
            "Icon pain" => Action::IconPain,
            "Icon death explosions" => Action::IconDeathExplosions,
            "Icon ends level" => Action::IconEndsLevel,
            "Icon wakes" => Action::IconWakes,
            "spit cube" => Action::SpitCube,
            "cube flies with sound" => Action::CubeFliesWithSound,
            "cube flies" => Action::CubeFlies,
            "Icon explosion again" => Action::IconExplosionAgain,
            _ => panic!("unknown action {s}"),
        }
    }
}
