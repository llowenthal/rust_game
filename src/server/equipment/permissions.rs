//src/server/equipment/permissions.rs
use crate::{
    plugins::{EquipmentItemKind, EquipmentSlot, EquippedItem, WeaponKind},
    shared::PlayerClass,
};

/// Returns whether a player class is permitted to equip a
/// particular weapon type.
///
/// This is authoritative server-side gameplay validation.
pub(crate) fn can_equip_weapon(class: PlayerClass, weapon: WeaponKind) -> bool {
    match class {
        PlayerClass::Tank => {
            matches!(
                weapon,
                WeaponKind::Sword
                    | WeaponKind::Axe
                    | WeaponKind::Mace
                    | WeaponKind::Polearm
                    | WeaponKind::FistWeapon
                    | WeaponKind::Crossbow
                    | WeaponKind::Gun
            )
        }

        PlayerClass::Healer => {
            matches!(
                weapon,
                WeaponKind::Mace
                    | WeaponKind::Dagger
                    | WeaponKind::Staff
                    | WeaponKind::FistWeapon
                    | WeaponKind::Wand
            )
        }

        PlayerClass::Dps => {
            matches!(
                weapon,
                WeaponKind::Sword
                    | WeaponKind::Axe
                    | WeaponKind::Mace
                    | WeaponKind::Dagger
                    | WeaponKind::Polearm
                    | WeaponKind::FistWeapon
                    | WeaponKind::Bow
                    | WeaponKind::Crossbow
                    | WeaponKind::Gun
            )
        }
    }
}

/// Returns whether an item may legally occupy the requested
/// equipment slot for the given class.
///
/// This checks:
/// - class weapon permissions
/// - slot compatibility
/// - shield permissions
/// - ammo placement
///
/// More advanced rules such as two-handed/off-hand conflicts
/// will be added in the authoritative equip operation.
pub(crate) fn can_equip_item(class: PlayerClass, slot: EquipmentSlot, item: &EquippedItem) -> bool {
    match item.kind {
        // -------------------------------------------------
        // Weapons
        // -------------------------------------------------
        EquipmentItemKind::Weapon(weapon) => {
            if !can_equip_weapon(class, weapon) {
                return false;
            }

            match slot {
                EquipmentSlot::MainHand => true,

                EquipmentSlot::OffHand => {
                    // We will tighten this later with handedness and
                    // dual-wield rules in the authoritative equip operation.
                    true
                }

                _ => false,
            }
        }

        // -------------------------------------------------
        // Shield
        // -------------------------------------------------
        EquipmentItemKind::Shield => {
            if slot != EquipmentSlot::OffHand {
                return false;
            }

            matches!(class, PlayerClass::Tank | PlayerClass::Healer)
        }

        // -------------------------------------------------
        // Ammo
        // -------------------------------------------------
        EquipmentItemKind::Ammo => slot == EquipmentSlot::Ammo,

        // -------------------------------------------------
        // Armor
        // -------------------------------------------------
        EquipmentItemKind::Armor => {
            matches!(
                slot,
                EquipmentSlot::Helmet
                    | EquipmentSlot::Shoulders
                    | EquipmentSlot::Cape
                    | EquipmentSlot::Chest
                    | EquipmentSlot::Bracers
                    | EquipmentSlot::Gloves
                    | EquipmentSlot::Belt
                    | EquipmentSlot::Legs
                    | EquipmentSlot::Boots
            )
        }

        // -------------------------------------------------
        // Jewelry
        // -------------------------------------------------
        EquipmentItemKind::Jewelry => {
            matches!(
                slot,
                EquipmentSlot::Necklace | EquipmentSlot::Ring1 | EquipmentSlot::Ring2
            )
        }

        // -------------------------------------------------
        // Trinkets
        // -------------------------------------------------
        EquipmentItemKind::Trinket => {
            matches!(slot, EquipmentSlot::Trinket1 | EquipmentSlot::Trinket2)
        }
    }
}
