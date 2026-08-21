use bevy::prelude::*;

use crate::{
    plugins::{
        BuffBonuses, CharacterStats, EquipmentSlot, EquipmentState, StatBonuses, TalentBonuses,
        TemporaryBonuses,
    },
    shared::{PlayerClass, PlayerProfile},
};

const MANA_REGEN_PER_SPIRIT: f32 = 0.5;
const HEALTH_REGEN_PER_VITALITY: f32 = 0.5;

/// Recalculates authoritative character stats from all currently
/// equipped items.
///
/// This intentionally recalculates from scratch rather than applying
/// incremental deltas. That keeps equipment swaps predictable and
/// avoids stat drift.
pub(crate) fn calculate_character_stats(
    class: PlayerClass,
    equipment: &EquipmentState,
    talents: &TalentBonuses,
    buffs: &BuffBonuses,
    temporary: &TemporaryBonuses,
) -> CharacterStats {
    let mut stats = CharacterStats::default();

    // -----------------------------------------------------
    // Class baseline
    // -----------------------------------------------------

    let class_bonuses = class_base_stats(class);

    stats.add_bonuses(&class_bonuses);

    // -----------------------------------------------------
    // Equipment
    // -----------------------------------------------------

    for slot in EquipmentSlot::ALL {
        let Some(item) = equipment.get(slot) else {
            continue;
        };

        stats.add_bonuses(&item.bonuses);
    }

    // -----------------------------------------------------
    // Talents
    // -----------------------------------------------------

    stats.add_bonuses(&talents.0);

    // -----------------------------------------------------
    // Buffs
    // -----------------------------------------------------

    stats.add_bonuses(&buffs.0);

    // -----------------------------------------------------
    // Temporary effects
    // -----------------------------------------------------

    stats.add_bonuses(&temporary.0);

    // -----------------------------------------------------
    // Derived stats
    // -----------------------------------------------------
    //
    // Do these LAST so Spirit/Vitality from every source are
    // included in the final regeneration calculation.

    stats.mana_regen_per5 += stats.primary.spirit * MANA_REGEN_PER_SPIRIT;

    stats.health_regen_per5 += stats.primary.vitality * HEALTH_REGEN_PER_VITALITY;

    stats
}

pub(crate) fn recalculate_character_stats(
    mut players: Query<
        (
            &PlayerProfile,
            &EquipmentState,
            &TalentBonuses,
            &BuffBonuses,
            &TemporaryBonuses,
            &mut CharacterStats,
        ),
        Or<(
            Changed<PlayerProfile>,
            Changed<EquipmentState>,
            Changed<TalentBonuses>,
            Changed<BuffBonuses>,
            Changed<TemporaryBonuses>,
        )>,
    >,
) {
    for (profile, equipment, talents, buffs, temporary, mut character_stats) in &mut players {
        *character_stats =
            calculate_character_stats(profile.class, equipment, talents, buffs, temporary);

        info!(
            "CHARACTER STATS: \
                 strength={} \
                 agility={} \
                 stamina={} \
                 intellect={} \
                 spirit={} \
                 vitality={} \
                 armor={} \
                 block={} \
                 melee_damage={} \
                 ranged_damage={} \
                 magic_damage={} \
                 stab_attack={} \
                 slash_attack={} \
                 crush_attack={} \
                 magic_attack={} \
                 ranged_attack={} \
                 stab_defense={} \
                 slash_defense={} \
                 crush_defense={} \
                 magic_defense={} \
                 ranged_defense={} \
                 mana_regen_per5={} \
                 health_regen_per5={}",
            character_stats.primary.strength,
            character_stats.primary.agility,
            character_stats.primary.stamina,
            character_stats.primary.intellect,
            character_stats.primary.spirit,
            character_stats.primary.vitality,
            character_stats.armor,
            character_stats.block,
            character_stats.melee_damage,
            character_stats.ranged_damage,
            character_stats.magic_damage,
            character_stats.attack.stab,
            character_stats.attack.slash,
            character_stats.attack.crush,
            character_stats.attack.magic,
            character_stats.attack.ranged,
            character_stats.defense.stab,
            character_stats.defense.slash,
            character_stats.defense.crush,
            character_stats.defense.magic,
            character_stats.defense.ranged,
            character_stats.mana_regen_per5,
            character_stats.health_regen_per5,
        );
    }
}

fn class_base_stats(class: PlayerClass) -> StatBonuses {
    match class {
        // Keep class numerical baselines at zero for now.
        //
        // This game is intentionally gear-driven. Classes currently
        // define abilities and equipment permissions rather than
        // providing substantial inherent stats.
        PlayerClass::Tank | PlayerClass::Healer | PlayerClass::Dps => StatBonuses::default(),
    }
}
