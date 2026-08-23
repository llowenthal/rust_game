use bevy::prelude::*;

use crate::{
    plugins::{
        AttackBonuses, DefenseBonuses, EquipmentItemKind, EquipmentSlot, EquipmentState,
        EquippedItem, ItemId, PhysicalDamageType, PrimaryStats, SecondaryStats, StatBonuses,
        WeaponHandedness, WeaponKind, WeaponStats,
    },
    shared::PlayerClass,
};

use super::equip_item;

/// Applies temporary starter equipment after the player's actual
/// class has been accepted by the authoritative server.
///
/// Later this can be replaced by saved character equipment or
/// class-specific starter loadouts.
pub(crate) fn equip_starter_items(class: PlayerClass, equipment: &mut EquipmentState) {
    let sword_result = equip_item(
        class,
        equipment,
        EquipmentSlot::MainHand,
        EquippedItem::new(
            ItemId(1),
            "Training Sword",
            EquipmentItemKind::Weapon(WeaponKind::Sword),
        )
        .with_weapon_stats(WeaponStats {
            minimum_damage: 12.0,
            maximum_damage: 18.0,

            // This will eventually become 4 combat ticks:
            // 2.4 / 0.6 = 4.
            attack_speed_seconds: 2.4,

            physical_damage_type: PhysicalDamageType::Slash,

            handedness: WeaponHandedness::OneHanded,
        })
        .with_bonuses(StatBonuses {
            primary: PrimaryStats {
                strength: 5.0,
                spirit: 4.0,
                vitality: 6.0,
                ..default()
            },

            secondary: SecondaryStats {
                parry: 6.0,
                ..default()
            },

            attack: AttackBonuses {
                slash: 7.0,
                ..default()
            },

            melee_damage: 3.0,

            ..default()
        }),
    );

    let shield_result = equip_item(
        class,
        equipment,
        EquipmentSlot::OffHand,
        EquippedItem::new(ItemId(2), "Training Shield", EquipmentItemKind::Shield).with_bonuses(
            StatBonuses {
                armor: 20.0,
                block: 8.0,

                defense: DefenseBonuses {
                    slash: 3.0,
                    crush: 3.0,
                    stab: 3.0,
                    ..default()
                },

                ..default()
            },
        ),
    );

    let thrown_result = equip_item(
        class,
        equipment,
        EquipmentSlot::RangedWeapon,
        EquippedItem::new(
            ItemId(3),
            "Training Throwing Knife",
            EquipmentItemKind::Weapon(WeaponKind::Thrown),
        )
        .with_weapon_stats(WeaponStats {
            minimum_damage: 8.0,
            maximum_damage: 12.0,

            // Four combat ticks for now.
            attack_speed_seconds: 2.4,

            physical_damage_type: PhysicalDamageType::Stab,

            handedness: WeaponHandedness::OneHanded,
        })
        .with_bonuses(StatBonuses {
            ranged_damage: 2.0,

            attack: AttackBonuses {
                ranged: 5.0,
                ..default()
            },

            ..default()
        }),
    );

    info!(
        "SERVER EQUIPMENT: class={}, \
     training sword={:?}, \
     training shield={:?}, \
     training thrown weapon={:?}",
        class.label(),
        sword_result,
        shield_result,
        thrown_result,
    );
}
