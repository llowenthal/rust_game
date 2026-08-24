//src/server/equipment/inventory.rs
use bevy::prelude::*;

use lightyear::prelude::{MessageReceiver, RemoteId, server::ClientOf};

use crate::{
    plugins::{
         EquipmentSlot, EquipmentState, InventoryItem, InventoryItemKind,
        InventoryState, PlayerOwner, WeaponHandedness,
    },
    shared::{EquipInventoryItemRequest, PlayerClass, PlayerProfile},
};

use super::can_equip_item;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EquipInventoryItemResult {
    Equipped,
    EmptyInventorySlot,
    NotEquipment,
    InvalidForClassOrSlot,
    NotEnoughInventorySpace,
}

/// Equips an equipment item from the player's combined inventory.
///
/// Displaced equipment is returned to the inventory.
///
/// Two-handed main-hand weapons automatically unequip the current
/// off-hand item as part of the same authoritative operation.
pub(crate) fn equip_from_inventory(
    class: PlayerClass,
    inventory: &mut InventoryState,
    equipment: &mut EquipmentState,
    inventory_index: usize,
    destination: EquipmentSlot,
) -> EquipInventoryItemResult {
    let Some(source_item) = inventory.item_at(inventory_index) else {
        return EquipInventoryItemResult::EmptyInventorySlot;
    };

    let InventoryItemKind::Equipment(equipment_item) = &source_item.kind else {
        return EquipInventoryItemResult::NotEquipment;
    };

    if !can_equip_item(class, destination, equipment_item) {
        return EquipInventoryItemResult::InvalidForClassOrSlot;
    }

    let is_two_handed = equipment_item
        .weapon
        .is_some_and(|weapon| weapon.handedness == WeaponHandedness::TwoHanded);

    // -----------------------------------------------------
    // Determine how many items will return to inventory.
    // -----------------------------------------------------

    let displaced_destination = equipment.get(destination).is_some();

    let displaced_off_hand = destination == EquipmentSlot::MainHand
        && is_two_handed
        && equipment.get(EquipmentSlot::OffHand).is_some();

    let items_returning = usize::from(displaced_destination) + usize::from(displaced_off_hand);

    // Taking the source item out of inventory creates one free slot.
    let available_after_source_removal = inventory.free_slots() + 1;

    if available_after_source_removal < items_returning {
        return EquipInventoryItemResult::NotEnoughInventorySpace;
    }

    // -----------------------------------------------------
    // Mutation begins only after all validation succeeds.
    // -----------------------------------------------------

    let Some(source_item) = inventory.take_item(inventory_index) else {
        return EquipInventoryItemResult::EmptyInventorySlot;
    };

    let InventoryItemKind::Equipment(new_equipment) = source_item.kind else {
        return EquipInventoryItemResult::NotEquipment;
    };

    // Two-handed main-hand weapons clear OffHand first.
    if destination == EquipmentSlot::MainHand && is_two_handed {
        if let Some(off_hand) = equipment.unequip(EquipmentSlot::OffHand) {
            inventory
                .add_item(InventoryItem::equipment(off_hand))
                .expect("inventory capacity was validated before equipping");
        }
    }

    // Equip the requested item and return anything that was
    // previously occupying the destination slot.
    if let Some(displaced) = equipment.equip(destination, new_equipment) {
        inventory
            .add_item(InventoryItem::equipment(displaced))
            .expect("inventory capacity was validated before equipping");
    }

    EquipInventoryItemResult::Equipped
}

/// Handles inventory -> equipment requests from clients.
///
/// The client supplies only:
///
/// - combined inventory slot
/// - desired equipment slot
///
/// The authoritative server determines the actual item,
/// class permissions, handedness conflicts, and resulting swaps.
pub(crate) fn handle_equip_inventory_item_requests(
    mut connections: Query<
        (
            Entity,
            &RemoteId,
            &mut MessageReceiver<EquipInventoryItemRequest>,
        ),
        With<ClientOf>,
    >,

    mut players: Query<(
        &PlayerOwner,
        &PlayerProfile,
        &mut InventoryState,
        &mut EquipmentState,
    )>,
) {
    for (connection_entity, remote_id, mut receiver) in &mut connections {
        for request in receiver.receive() {
            let requesting_peer = remote_id.0;

            info!(
                "INVENTORY: received equip request from client {:?}: \
                 inventory_slot={} destination={:?}",
                requesting_peer, request.inventory_index, request.destination,
            );

            let Some((_owner, profile, mut inventory, mut equipment)) = players
                .iter_mut()
                .find(|(owner, _, _, _)| owner.0 == requesting_peer)
            else {
                warn!(
                    "INVENTORY: no player found for client {:?}",
                    requesting_peer,
                );

                continue;
            };

            let result = equip_from_inventory(
                profile.class,
                &mut inventory,
                &mut equipment,
                request.inventory_index,
                request.destination,
            );

            info!(
                "INVENTORY: client {:?} equip result: \
                 inventory_slot={} destination={:?} result={:?}",
                requesting_peer, request.inventory_index, request.destination, result,
            );
        }

        trace!(
            "INVENTORY: processed requests for connection {:?}",
            connection_entity,
        );
    }
}
