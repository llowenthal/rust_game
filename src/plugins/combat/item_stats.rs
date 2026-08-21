use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Primary attributes granted by equipment.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct PrimaryStats {
    pub strength: f32,
    pub agility: f32,
    pub stamina: f32,
    pub intellect: f32,
    pub spirit: f32,
    pub vitality: f32,
}

/// Offensive attack ratings.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct AttackBonuses {
    pub stab: f32,
    pub slash: f32,
    pub crush: f32,
    pub magic: f32,
    pub ranged: f32,
}

/// Defensive combat ratings.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct DefenseBonuses {
    pub stab: f32,
    pub slash: f32,
    pub crush: f32,
    pub magic: f32,
    pub ranged: f32,
}

/// Secondary combat modifiers.
///
/// Percentage values are stored as normalized values:
///
/// 0.05 = 5%
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct SecondaryStats {
    pub critical_strike: f32,

    /// Physical weapon attack-speed modifier.
    pub attack_speed: f32,

    /// Spell-casting speed modifier.
    pub spell_haste: f32,

    /// Rating used when selecting a successful dodge reaction.
    pub dodge: f32,

    /// Rating used when selecting a successful parry reaction.
    pub parry: f32,

    pub movement_speed: f32,
    pub threat_modifier: f32,
    pub healing_done: f32,
    pub healing_received: f32,
}

/// Complete set of numerical bonuses that an equipped item may provide.
///
/// Most items will leave many of these values at zero.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct StatBonuses {
    pub primary: PrimaryStats,

    /// Direct regeneration bonuses.
    ///
    /// Spirit and Vitality may also contribute to these when
    /// CharacterStats are calculated.
    pub mana_regen_per5: f32,
    pub health_regen_per5: f32,

    pub armor: f32,
    pub block: f32,

    /// Flat physical damage added to melee attacks.
    pub melee_damage: f32,

    /// Flat physical damage added to ranged attacks.
    pub ranged_damage: f32,

    /// Multiplicative magic-damage modifier.
    ///
    /// 0.05 = +5% magic damage.
    pub magic_damage: f32,

    pub attack: AttackBonuses,
    pub defense: DefenseBonuses,
    pub secondary: SecondaryStats,
}

impl StatBonuses {
    pub fn add_assign(&mut self, other: &StatBonuses) {
        self.primary.strength += other.primary.strength;
        self.primary.agility += other.primary.agility;
        self.primary.stamina += other.primary.stamina;
        self.primary.intellect += other.primary.intellect;
        self.primary.spirit += other.primary.spirit;
        self.primary.vitality += other.primary.vitality;

        self.mana_regen_per5 += other.mana_regen_per5;
        self.health_regen_per5 += other.health_regen_per5;

        self.armor += other.armor;
        self.block += other.block;

        self.melee_damage += other.melee_damage;
        self.ranged_damage += other.ranged_damage;
        self.magic_damage += other.magic_damage;

        self.attack.stab += other.attack.stab;
        self.attack.slash += other.attack.slash;
        self.attack.crush += other.attack.crush;
        self.attack.magic += other.attack.magic;
        self.attack.ranged += other.attack.ranged;

        self.defense.stab += other.defense.stab;
        self.defense.slash += other.defense.slash;
        self.defense.crush += other.defense.crush;
        self.defense.magic += other.defense.magic;
        self.defense.ranged += other.defense.ranged;

        self.secondary.critical_strike += other.secondary.critical_strike;

        self.secondary.attack_speed += other.secondary.attack_speed;

        self.secondary.spell_haste += other.secondary.spell_haste;

        self.secondary.movement_speed += other.secondary.movement_speed;

        self.secondary.threat_modifier += other.secondary.threat_modifier;

        self.secondary.healing_done += other.secondary.healing_done;

        self.secondary.healing_received += other.secondary.healing_received;

        self.secondary.dodge += other.secondary.dodge;
        self.secondary.parry += other.secondary.parry;
    }
}
