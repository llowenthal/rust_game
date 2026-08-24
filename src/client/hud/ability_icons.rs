use crate::plugins::{AbilityId, EquipmentItemKind, EquipmentState, WeaponKind};

/// Returns the client asset path for an ability icon.
///
/// The server remains authoritative over equipped items.
/// The client only maps replicated equipment state to presentation.
pub(crate) fn ability_icon_path(
    ability: AbilityId,
    equipment: Option<&EquipmentState>,
) -> Option<&'static str> {
    match ability {
        AbilityId::AutoAttack => melee_attack_icon_path(equipment),

        _ => None,
    }
}

/// Resolves the Attack icon from the equipped main-hand weapon.
///
/// Unsupported or unequipped weapons return None, allowing the
/// spellbook to fall back to the existing text marker.
fn melee_attack_icon_path(equipment: Option<&EquipmentState>) -> Option<&'static str> {
    let equipment = equipment?;

    let main_hand = equipment.main_hand.as_ref()?;

    let EquipmentItemKind::Weapon(weapon_kind) = main_hand.kind else {
        return None;
    };

    match weapon_kind {
        WeaponKind::Sword => Some("ui/abilities/melee/sword.png"),

        // Future assets can be added here:
        //
        // WeaponKind::Axe =>
        //     Some("ui/abilities/melee/axe.png"),
        //
        // WeaponKind::Mace =>
        //     Some("ui/abilities/melee/mace.png"),
        //
        // WeaponKind::Dagger =>
        //     Some("ui/abilities/melee/dagger.png"),
        _ => None,
    }
}
