use crate::{
    plugins::{EquipmentSlot, EquipmentState, EquippedItem, WeaponHandedness},
    shared::PlayerClass,
};

use super::permissions::can_equip_item;

/// Result of an authoritative equipment attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EquipResult {
    Equipped,
    InvalidForClassOrSlot,
    TwoHandedConflict,
}

/// Attempts to equip an item after validating all authoritative rules.
///
/// EquipmentState::equip() remains the low-level storage operation.
/// Gameplay code should prefer this function.
pub(crate) fn equip_item(
    class: PlayerClass,
    equipment: &mut EquipmentState,
    slot: EquipmentSlot,
    item: EquippedItem,
) -> EquipResult {
    if !can_equip_item(class, slot, &item) {
        return EquipResult::InvalidForClassOrSlot;
    }

    // -----------------------------------------------------
    // Main-hand two-handed weapon
    // -----------------------------------------------------

    if slot == EquipmentSlot::MainHand
        && item
            .weapon
            .is_some_and(|weapon| weapon.handedness == WeaponHandedness::TwoHanded)
    {
        // A two-handed main-hand weapon requires the physical
        // off-hand slot to be empty.
        equipment.unequip(EquipmentSlot::OffHand);
    }

    // -----------------------------------------------------
    // Off-hand item
    // -----------------------------------------------------

    if slot == EquipmentSlot::OffHand {
        let main_hand_is_two_handed = equipment
            .main_hand
            .as_ref()
            .and_then(|item| item.weapon)
            .is_some_and(|weapon| weapon.handedness == WeaponHandedness::TwoHanded);

        if main_hand_is_two_handed {
            return EquipResult::TwoHandedConflict;
        }
    }

    // RangedWeapon is deliberately independent of MainHand /
    // OffHand. This permits combinations such as:
    //
    // MainHand: Staff
    // RangedWeapon: Wand

    equipment.equip(slot, item);

    EquipResult::Equipped
}
