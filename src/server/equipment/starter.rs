//src/server/equipment/starter.rs
use bevy::prelude::*;

use crate::{
    plugins::{
        AttackBonuses, DefenseBonuses, EquipmentItemKind, EquipmentSlot, EquipmentState,
        EquippedItem, ItemId, MELEE_RANGE, PrimaryStats, SecondaryStats, StatBonuses,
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
            maximum_range: MELEE_RANGE,

            // This will eventually become 4 combat ticks:
            // 2.4 / 0.6 = 4.
            attack_speed_seconds: 2.4,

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
                melee: 7.0,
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
                    melee: 3.0,
                    ..default()
                },

                ..default()
            },
        ),
    );

    // let ranged_result = equip_item(
    //     class,
    //     equipment,
    //     EquipmentSlot::MainHand,
    //     EquippedItem::new(
    //         ItemId(3),
    //         "Training Bow",
    //         EquipmentItemKind::Weapon(WeaponKind::Bow),
    //     )
    //     .with_weapon_stats(WeaponStats {
    //         minimum_damage: 9.0,
    //         maximum_damage: 14.0,

    //         // Four combat ticks.
    //         attack_speed_seconds: 2.4,

    //         maximum_range: 30.0,

    //         handedness: WeaponHandedness::TwoHanded,
    //     })
    //     .with_bonuses(StatBonuses {
    //         ranged_damage: 2.0,

    //         attack: AttackBonuses {
    //             ranged: 5.0,
    //             ..default()
    //         },

    //         ..default()
    //     }),
    // );

    info!(
        "SERVER EQUIPMENT: class={}, \
     training sword={:?}, \
     training shield={:?}",
        class.label(),
        sword_result,
        shield_result,
    );
}
