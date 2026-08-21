use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{AttackBonuses, DefenseBonuses, PrimaryStats, SecondaryStats, StatBonuses};

/// Final authoritative character statistics.
///
/// This component is calculated by the server from equipment and,
/// later, class baselines, talents, buffs, and temporary effects.
///
/// Clients should display these values rather than calculating them.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct CharacterStats {
    pub primary: PrimaryStats,

    pub mana_regen_per5: f32,
    pub health_regen_per5: f32,

    pub armor: f32,
    pub block: f32,

    pub melee_damage: f32,
    pub ranged_damage: f32,

    /// 0.05 = +5% magic damage.
    pub magic_damage: f32,

    pub attack: AttackBonuses,
    pub defense: DefenseBonuses,
    pub secondary: SecondaryStats,
}

impl CharacterStats {
    pub fn add_bonuses(&mut self, bonuses: &StatBonuses) {
        self.primary.strength += bonuses.primary.strength;
        self.primary.agility += bonuses.primary.agility;
        self.primary.stamina += bonuses.primary.stamina;
        self.primary.intellect += bonuses.primary.intellect;
        self.primary.spirit += bonuses.primary.spirit;
        self.primary.vitality += bonuses.primary.vitality;

        self.mana_regen_per5 += bonuses.mana_regen_per5;
        self.health_regen_per5 += bonuses.health_regen_per5;

        self.armor += bonuses.armor;
        self.block += bonuses.block;

        self.melee_damage += bonuses.melee_damage;
        self.ranged_damage += bonuses.ranged_damage;
        self.magic_damage += bonuses.magic_damage;

        self.attack.stab += bonuses.attack.stab;
        self.attack.slash += bonuses.attack.slash;
        self.attack.crush += bonuses.attack.crush;
        self.attack.magic += bonuses.attack.magic;
        self.attack.ranged += bonuses.attack.ranged;

        self.defense.stab += bonuses.defense.stab;
        self.defense.slash += bonuses.defense.slash;
        self.defense.crush += bonuses.defense.crush;
        self.defense.magic += bonuses.defense.magic;
        self.defense.ranged += bonuses.defense.ranged;

        self.secondary.critical_strike += bonuses.secondary.critical_strike;

        self.secondary.attack_speed += bonuses.secondary.attack_speed;

        self.secondary.spell_haste += bonuses.secondary.spell_haste;

        self.secondary.movement_speed += bonuses.secondary.movement_speed;

        self.secondary.threat_modifier += bonuses.secondary.threat_modifier;

        self.secondary.healing_done += bonuses.secondary.healing_done;

        self.secondary.healing_received += bonuses.secondary.healing_received;

        self.secondary.dodge += bonuses.secondary.dodge;
        self.secondary.parry += bonuses.secondary.parry;
    }
}
