use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::plugins::EquippedItem;

pub const BASE_INVENTORY_SLOTS: usize = 20;
pub const BAG_SLOT_COUNT: usize = 4;

/// Defines the storage capacity of a bag item.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BagStats {
    pub slots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquipBagResult {
    Equipped,
    InvalidBagSlot,
    SourceEmpty,
    NotABag,
    DestinationOccupied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventorySlotAddress {
    Backpack(usize),

    Bag { bag_slot: usize, item_slot: usize },
}

/// Broad categories of items that can exist in inventory.
///
/// Equipment wraps the existing EquippedItem type so we do not
/// duplicate weapon/armor/stat data.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub enum InventoryItemKind {
    Equipment(EquippedItem),

    Bag(BagStats),
    // Future:
    // Consumable(...)
    // Material(...)
    // QuestItem(...)
}

/// One concrete item stored in inventory.
///
/// Later we can extend this with stack counts, durability,
/// binding state, vendor value, etc.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub struct InventoryItem {
    pub kind: InventoryItemKind,
}

impl InventoryItem {
    pub fn equipment(item: EquippedItem) -> Self {
        Self {
            kind: InventoryItemKind::Equipment(item),
        }
    }

    pub fn bag(slots: usize) -> Self {
        Self {
            kind: InventoryItemKind::Bag(BagStats { slots }),
        }
    }

    pub fn display_name(&self) -> String {
        match &self.kind {
            InventoryItemKind::Equipment(item) => item.display_name.clone(),

            InventoryItemKind::Bag(stats) => {
                format!("{} Slot Bag", stats.slots)
            }
        }
    }
}

/// A bag currently equipped into one of the player's four
/// expansion-bag slots.
///
/// Its contents remain separate internally even though the client
/// will present all bags as one combined inventory grid.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub struct EquippedBag {
    pub item: InventoryItem,
    pub contents: Vec<Option<InventoryItem>>,
}

impl EquippedBag {
    pub fn new(item: InventoryItem, slots: usize) -> Self {
        Self {
            item,
            contents: vec![None; slots],
        }
    }

    pub fn capacity(&self) -> usize {
        self.contents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.contents.iter().all(Option::is_none)
    }
}

/// Server-authoritative inventory state.
///
/// Storage is intentionally kept in separate physical containers:
///
/// - one fixed 20-slot backpack
/// - four optional expansion bags
///
/// The client will flatten these into one continuous interface.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub struct InventoryState {
    pub backpack: Vec<Option<InventoryItem>>,

    pub bags: [Option<EquippedBag>; BAG_SLOT_COUNT],

    /// Currency is stored as a whole-number value.
    pub gold: u64,
}

impl Default for InventoryState {
    fn default() -> Self {
        Self {
            backpack: vec![None; BASE_INVENTORY_SLOTS],

            bags: std::array::from_fn(|_| None),

            gold: 0,
        }
    }
}

impl InventoryState {
    /// Total number of usable inventory slots across the base
    /// backpack and all equipped expansion bags.
    pub fn capacity(&self) -> usize {
        BASE_INVENTORY_SLOTS
            + self
                .bags
                .iter()
                .flatten()
                .map(EquippedBag::capacity)
                .sum::<usize>()
    }

    /// Number of currently occupied inventory slots.
    pub fn occupied_slots(&self) -> usize {
        let backpack_items = self.backpack.iter().filter(|slot| slot.is_some()).count();

        let bag_items = self
            .bags
            .iter()
            .flatten()
            .flat_map(|bag| bag.contents.iter())
            .filter(|slot| slot.is_some())
            .count();

        backpack_items + bag_items
    }

    /// Number of currently free inventory slots.
    pub fn free_slots(&self) -> usize {
        self.capacity().saturating_sub(self.occupied_slots())
    }

    pub fn equip_bag_from_backpack(
        &mut self,
        backpack_index: usize,
        bag_slot: usize,
    ) -> EquipBagResult {
        if bag_slot >= BAG_SLOT_COUNT {
            return EquipBagResult::InvalidBagSlot;
        }

        if self.bags[bag_slot].is_some() {
            return EquipBagResult::DestinationOccupied;
        }

        let Some(source_slot) = self.backpack.get_mut(backpack_index) else {
            return EquipBagResult::SourceEmpty;
        };

        let Some(item) = source_slot.as_ref() else {
            return EquipBagResult::SourceEmpty;
        };

        let InventoryItemKind::Bag(stats) = &item.kind else {
            return EquipBagResult::NotABag;
        };

        let capacity = stats.slots;

        let item = source_slot.take().expect("bag source was validated above");

        self.bags[bag_slot] = Some(EquippedBag::new(item, capacity));

        EquipBagResult::Equipped
    }

    /// Converts a combined inventory index into its physical
    /// server-side storage location.
    ///
    /// Combined ordering is:
    ///
    /// 0..19
    ///     base backpack
    ///
    /// then each equipped expansion bag in bag-slot order.
    ///
    /// Unequipped bag slots contribute no inventory positions.
    pub fn slot_address(&self, combined_index: usize) -> Option<InventorySlotAddress> {
        if combined_index < self.backpack.len() {
            return Some(InventorySlotAddress::Backpack(combined_index));
        }

        let mut remaining = combined_index - self.backpack.len();

        for (bag_slot, bag) in self.bags.iter().enumerate() {
            let Some(bag) = bag else {
                continue;
            };

            if remaining < bag.contents.len() {
                return Some(InventorySlotAddress::Bag {
                    bag_slot,
                    item_slot: remaining,
                });
            }

            remaining -= bag.contents.len();
        }

        None
    }
    /// Returns the item occupying a combined inventory slot.
    pub fn item_at(&self, combined_index: usize) -> Option<&InventoryItem> {
        match self.slot_address(combined_index)? {
            InventorySlotAddress::Backpack(index) => self.backpack.get(index)?.as_ref(),

            InventorySlotAddress::Bag {
                bag_slot,
                item_slot,
            } => self
                .bags
                .get(bag_slot)?
                .as_ref()?
                .contents
                .get(item_slot)?
                .as_ref(),
        }
    }

    /// Returns mutable access to the physical slot represented by
    /// a combined inventory index.
    pub fn slot_at_mut(&mut self, combined_index: usize) -> Option<&mut Option<InventoryItem>> {
        let address = self.slot_address(combined_index)?;

        match address {
            InventorySlotAddress::Backpack(index) => self.backpack.get_mut(index),

            InventorySlotAddress::Bag {
                bag_slot,
                item_slot,
            } => self
                .bags
                .get_mut(bag_slot)?
                .as_mut()?
                .contents
                .get_mut(item_slot),
        }
    }

    pub fn first_free_slot(&self) -> Option<usize> {
        (0..self.capacity()).find(|&index| self.item_at(index).is_none())
    }

    pub fn add_item(&mut self, item: InventoryItem) -> Result<usize, InventoryItem> {
        let Some(index) = self.first_free_slot() else {
            return Err(item);
        };

        let Some(slot) = self.slot_at_mut(index) else {
            return Err(item);
        };

        *slot = Some(item);

        Ok(index)
    }

    /// Removes and returns the item occupying a combined inventory slot.
    pub fn take_item(&mut self, combined_index: usize) -> Option<InventoryItem> {
        self.slot_at_mut(combined_index)?.take()
    }
}
