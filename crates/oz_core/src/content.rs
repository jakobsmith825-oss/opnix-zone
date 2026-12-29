//! Content definitions and the [`Catalog`] that a game hands to the engine.
//!
//! The engine crates never hard-code a weapon or an enemy. A game
//! builds a `Catalog` and both the simulation and the client read from it.

use crate::{
    arsenal::{AttachmentTable, SLOT_COUNT, WeaponDef, carried_weight},
    model::{BlockModel, Paint},
};

#[derive(Clone, Debug)]
pub struct EnemyDef {
    pub name: &'static str,
    pub hp: f32,
    pub speed: f32,
    /// Hit sphere radius; its centre sits `radius` above the feet.
    pub radius: f32,
    pub damage: f32,
    pub attack_interval: f32,
    pub gibs: Paint,
    pub model: BlockModel,
}

/// Visual flavour of a simulated projectile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotLook {
    Rocket = 0,
    Acid = 1,
    Bolt = 2,
    /// Thrown fragmentation grenade.
    Grenade = 3,
    Knife = 4,
    /// Smoke canister.
    Canister = 5,
    /// A placed proximity mine.
    Mine = 6,
    /// A killstreak attack drone.
    Drone = 7,
    /// The airstrike jet.
    Jet = 8,
    /// The recon UAV: a radar plane circling the map.
    RadarPlane = 9,
    /// A bomb falling from the jet.
    Bomb = 10,
    /// An artillery shell coming down.
    Shell = 11,
    /// A killstreak sentry gun on its tripod.
    Sentry = 12,
    FlashCanister = 13,
}

impl ShotLook {
    pub fn from_index(i: u8) -> Self {
        [ShotLook::Rocket, ShotLook::Acid, ShotLook::Bolt, ShotLook::Grenade, ShotLook::Knife, ShotLook::Canister, ShotLook::Mine, ShotLook::Drone, ShotLook::Jet, ShotLook::RadarPlane, ShotLook::Bomb, ShotLook::Shell, ShotLook::Sentry, ShotLook::FlashCanister][(i as usize).min(13)]
    }

    pub fn paint(self) -> Paint {
        [Paint::Glow, Paint::Green, Paint::Red, Paint::Iron, Paint::Metal, Paint::Concrete, Paint::Red, Paint::Dark, Paint::Dark, Paint::Steel, Paint::Iron, Paint::Iron, Paint::Dark, Paint::Gold][self as usize]
    }

    /// Killstreak aircraft and what they drop: drawn as full models, not a dart.
    pub fn is_air(self) -> bool {
        matches!(self, ShotLook::Drone | ShotLook::Jet | ShotLook::RadarPlane | ShotLook::Bomb | ShotLook::Shell | ShotLook::Sentry)
    }

    /// Size of the projectile's mesh.
    pub fn scale(self) -> [f32; 3] {
        match self {
            ShotLook::Grenade => [0.13, 0.13, 0.15],
            ShotLook::Knife => [0.04, 0.05, 0.32],
            ShotLook::Canister | ShotLook::FlashCanister => [0.1, 0.1, 0.2],
            ShotLook::Mine => [0.22, 0.06, 0.22],
            ShotLook::Drone => [0.7, 0.16, 0.7],
            _ => [0.16, 0.16, 0.34],
        }
    }

    pub fn is_grenade(self) -> bool {
        matches!(self, Self::Grenade | Self::Canister | Self::FlashCanister)
    }
}

/// A passive bonus chosen with a loadout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerkEffect {
    /// Movement speed multiplier.
    Speed(f32),
    /// Extra maximum health.
    Health(f32),
    /// Reload time multiplier.
    Reload(f32),
    /// Spread multiplier.
    Spread(f32),
    /// Kills refill a magazine's worth of reserve ammo.
    Scavenger,
    /// Never shows on enemy radar, even when firing loud.
    Ghost,
    /// Explosive damage multiplier.
    FlakJacket(f32),
    /// Aim-down-sights and swap speed multiplier.
    Handling(f32),
    /// Hip-fire spread multiplier.
    Hipfire(f32),
    /// Footsteps barely carry: other players hear them faintly, bots hardly at all.
    Quiet,
    /// This many extra pieces of gear every life.
    ExtraGear(u8),
    /// Health comes back sooner and faster: the regeneration rate multiplier (the wait shrinks by it too).
    Regen(f32),
    /// Every killstreak needs one kill fewer.
    Hardline,
    /// Enemies on their feet within [`TRACKER_RANGE`] show on your radar (unless they move silently).
    Tracker,
    /// Vaults and ladder climbs this much faster.
    Climber(f32),
    /// Once a life a killing blow puts you down instead: crawl, fight on with your sidearm
    /// while your systems fail, and get back up if a teammate reaches you in time.
    SecondChance,
}

/// How far [`PerkEffect::Tracker`] hears enemies coming.
pub const TRACKER_RANGE: f32 = 30.0;

impl PerkEffect {
    /// Kilograms the perk adds to the load: armour plates are heavy.
    pub fn weight(self) -> f32 {
        match self {
            PerkEffect::Health(hp) => hp * 0.1,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PerkDef {
    pub name: &'static str,
    pub blurb: &'static str,
    pub effect: PerkEffect,
}

/// Throwable or usable equipment chosen with a loadout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GearKind {
    /// Thrown explosive.
    Frag { damage: f32, radius: f32 },
    /// Instant self-heal.
    Stim { heal: f32 },
    /// Thrown canister: a cloud that blocks sight for a while.
    Smoke { radius: f32, seconds: f32 },
    /// Thrown stun: blinds and deafens anyone facing it.
    Flash { radius: f32, seconds: f32 },
    /// Thrown proximity mine: arms, then blows when an enemy comes close.
    Mine { damage: f32, radius: f32 },
    /// Thrown blade: fast, silent, lethal on a direct hit.
    Knife { damage: f32 },
    /// Refills reserves for you and teammates close by.
    Ammo { radius: f32 },
}

impl GearKind {
    /// Thrown gear flies as a projectile; the rest takes effect at once.
    pub fn thrown(&self) -> bool {
        !matches!(self, GearKind::Stim { .. } | GearKind::Ammo { .. })
    }
}

#[derive(Clone, Debug)]
pub struct GearDef {
    pub name: &'static str,
    pub blurb: &'static str,
    pub kind: GearKind,
    /// Uses per life.
    pub count: u8,
    /// Kilograms per item carried.
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub weapons: Vec<WeaponDef>,
    pub attachments: AttachmentTable,
    pub enemies: Vec<EnemyDef>,
    pub perks: Vec<PerkDef>,
    pub gear: Vec<GearDef>,
    /// Horde: the map's wonder weapon (catalog index), built from parts found about the map.
    pub wonder: Option<usize>,
}

impl Catalog {
    /// Kilograms carried: guns (catalog index and fitted parts), the perk's armour and
    /// `gear_count` pieces of gear. Feeds [`crate::arsenal::load_speed`].
    pub fn load(&self, guns: &[(usize, [u8; SLOT_COUNT])], perk: u8, gear: u8, gear_count: u8) -> f32 {
        let guns: f32 = guns.iter().filter_map(|(index, parts)| self.weapons.get(*index).map(|def| carried_weight(def, parts, &self.attachments))).sum();
        let perk = self.perks.get(perk as usize).map_or(0.0, |p| p.effect.weight());
        let gear = self.gear.get(gear as usize).map_or(0.0, |g| g.weight * gear_count as f32);
        guns + perk + gear
    }
}
