use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicalDamageType {
    Stab,
    Slash,
    Crush,
}

#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponHandedness {
    OneHanded,
    TwoHanded,
}

/// Base combat properties belonging to a weapon itself.
///
/// These are distinct from StatBonuses. A sword can therefore have:
///
/// Base damage: 20-30
/// Attack speed: 2.4s
/// Damage type: Slash
///
/// plus item bonuses such as:
///
/// +5 Strength
/// +8 Slash Attack
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq)]
pub struct WeaponStats {
    pub minimum_damage: f32,
    pub maximum_damage: f32,

    pub attack_speed_seconds: f32,

    pub physical_damage_type: PhysicalDamageType,

    pub handedness: WeaponHandedness,
}

/// Intrinsic physical attack used by creatures that do not
/// attack with an equipped player-style weapon.
///
/// Examples:
/// - goblin claws / crude strike
/// - wolf bite
/// - ogre smash
/// - boss natural attacks
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NaturalWeapon {
    pub minimum_damage: f32,
    pub maximum_damage: f32,

    pub attack_speed_seconds: f32,

    pub physical_damage_type: PhysicalDamageType,
}
