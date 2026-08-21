use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{ItemEffect, StatBonuses, WeaponStats};

/// Every equipment slot available to a character.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EquipmentSlot {
    Helmet,
    Necklace,
    Shoulders,
    Cape,
    Chest,
    Bracers,
    Gloves,
    Belt,
    Legs,
    Boots,

    Ring1,
    Ring2,

    Trinket1,
    Trinket2,

    RangedWeapon,
    Ammo,

    MainHand,
    OffHand,
}

impl EquipmentSlot {
    pub const ALL: [EquipmentSlot; 18] = [
        EquipmentSlot::Helmet,
        EquipmentSlot::Necklace,
        EquipmentSlot::Shoulders,
        EquipmentSlot::Cape,
        EquipmentSlot::Chest,
        EquipmentSlot::Bracers,
        EquipmentSlot::Gloves,
        EquipmentSlot::Belt,
        EquipmentSlot::Legs,
        EquipmentSlot::Boots,
        EquipmentSlot::Ring1,
        EquipmentSlot::Ring2,
        EquipmentSlot::Trinket1,
        EquipmentSlot::Trinket2,
        EquipmentSlot::RangedWeapon,
        EquipmentSlot::Ammo,
        EquipmentSlot::MainHand,
        EquipmentSlot::OffHand,
    ];
}

/// Weapon categories.
///
/// We don't need every possible weapon immediately, but defining
/// categories now lets combat rules answer questions such as:
///
/// - Can this character parry?
/// - Can this character perform a thrown attack?
/// - Is this a ranged weapon?
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponKind {
    Sword,
    Axe,
    Mace,
    Dagger,
    Staff,
    Polearm,
    FistWeapon,

    Bow,
    Crossbow,
    Gun,
    Wand,

    RangedWeapon,
    Thrown,
}

impl WeaponKind {
    pub fn is_melee(self) -> bool {
        matches!(
            self,
            Self::Sword
                | Self::Axe
                | Self::Mace
                | Self::Dagger
                | Self::Staff
                | Self::Polearm
                | Self::FistWeapon
        )
    }

    pub fn is_ranged(self) -> bool {
        matches!(
            self,
            Self::Bow | Self::Crossbow | Self::Gun | Self::Wand | Self::RangedWeapon | Self::Thrown
        )
    }
}

/// Broad category of an equipped item.
///
/// More detailed item definitions/stats can be added later without
/// changing the equipment-slot architecture.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EquipmentItemKind {
    Armor,
    Jewelry,
    Trinket,

    Weapon(WeaponKind),

    Shield,

    Ammo,
}

/// Stable identifier for an item instance.
///
/// Later this can refer to an actual inventory/database item.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(pub u64);

/// Minimal information about an item occupying an equipment slot.
///
/// Combat only needs to know enough about equipped items to enforce
/// gameplay requirements. Full item stats can be expanded later.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub struct EquippedItem {
    pub id: ItemId,

    pub display_name: String,

    pub kind: EquipmentItemKind,

    /// Numerical bonuses granted while this item is equipped.
    pub bonuses: StatBonuses,

    /// Weapon-specific combat properties.
    ///
    /// Non-weapons leave this as None.
    pub weapon: Option<WeaponStats>,

    /// Passive effects granted by the item.
    ///
    /// Normal items will usually have none.
    /// Legendary or special items may have one or more.
    pub effects: Vec<ItemEffect>,
}

impl EquippedItem {
    pub fn new(id: ItemId, display_name: impl Into<String>, kind: EquipmentItemKind) -> Self {
        Self {
            id,
            display_name: display_name.into(),
            kind,
            bonuses: StatBonuses::default(),
            weapon: None,
            effects: Vec::new(),
        }
    }

    pub fn with_bonuses(mut self, bonuses: StatBonuses) -> Self {
        self.bonuses = bonuses;
        self
    }

    pub fn with_weapon_stats(mut self, weapon: WeaponStats) -> Self {
        self.weapon = Some(weapon);
        self
    }

    pub fn with_effect(mut self, effect: ItemEffect) -> Self {
        self.effects.push(effect);
        self
    }
}

/// Server-authoritative equipment currently worn by a combatant.
///
/// This is distinct from an inventory. An inventory can contain many
/// items, while EquipmentState contains at most one item per slot.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Default, PartialEq)]
pub struct EquipmentState {
    pub helmet: Option<EquippedItem>,
    pub necklace: Option<EquippedItem>,
    pub shoulders: Option<EquippedItem>,
    pub cape: Option<EquippedItem>,
    pub chest: Option<EquippedItem>,
    pub bracers: Option<EquippedItem>,
    pub gloves: Option<EquippedItem>,
    pub belt: Option<EquippedItem>,
    pub legs: Option<EquippedItem>,
    pub boots: Option<EquippedItem>,

    pub ring1: Option<EquippedItem>,
    pub ring2: Option<EquippedItem>,

    pub trinket1: Option<EquippedItem>,
    pub trinket2: Option<EquippedItem>,

    pub ranged_weapon: Option<EquippedItem>,
    pub ammo: Option<EquippedItem>,

    pub main_hand: Option<EquippedItem>,
    pub off_hand: Option<EquippedItem>,
}

impl EquipmentState {
    pub fn get(&self, slot: EquipmentSlot) -> Option<&EquippedItem> {
        match slot {
            EquipmentSlot::Helmet => self.helmet.as_ref(),
            EquipmentSlot::Necklace => self.necklace.as_ref(),
            EquipmentSlot::Shoulders => self.shoulders.as_ref(),
            EquipmentSlot::Cape => self.cape.as_ref(),
            EquipmentSlot::Chest => self.chest.as_ref(),
            EquipmentSlot::Bracers => self.bracers.as_ref(),
            EquipmentSlot::Gloves => self.gloves.as_ref(),
            EquipmentSlot::Belt => self.belt.as_ref(),
            EquipmentSlot::Legs => self.legs.as_ref(),
            EquipmentSlot::Boots => self.boots.as_ref(),

            EquipmentSlot::Ring1 => self.ring1.as_ref(),
            EquipmentSlot::Ring2 => self.ring2.as_ref(),

            EquipmentSlot::Trinket1 => self.trinket1.as_ref(),
            EquipmentSlot::Trinket2 => self.trinket2.as_ref(),

            EquipmentSlot::RangedWeapon => self.ranged_weapon.as_ref(),
            EquipmentSlot::Ammo => self.ammo.as_ref(),

            EquipmentSlot::MainHand => self.main_hand.as_ref(),
            EquipmentSlot::OffHand => self.off_hand.as_ref(),
        }
    }

    pub fn equip(&mut self, slot: EquipmentSlot, item: EquippedItem) -> Option<EquippedItem> {
        let destination = match slot {
            EquipmentSlot::Helmet => &mut self.helmet,
            EquipmentSlot::Necklace => &mut self.necklace,
            EquipmentSlot::Shoulders => &mut self.shoulders,
            EquipmentSlot::Cape => &mut self.cape,
            EquipmentSlot::Chest => &mut self.chest,
            EquipmentSlot::Bracers => &mut self.bracers,
            EquipmentSlot::Gloves => &mut self.gloves,
            EquipmentSlot::Belt => &mut self.belt,
            EquipmentSlot::Legs => &mut self.legs,
            EquipmentSlot::Boots => &mut self.boots,

            EquipmentSlot::Ring1 => &mut self.ring1,
            EquipmentSlot::Ring2 => &mut self.ring2,

            EquipmentSlot::Trinket1 => &mut self.trinket1,
            EquipmentSlot::Trinket2 => &mut self.trinket2,

            EquipmentSlot::RangedWeapon => &mut self.ranged_weapon,
            EquipmentSlot::Ammo => &mut self.ammo,

            EquipmentSlot::MainHand => &mut self.main_hand,
            EquipmentSlot::OffHand => &mut self.off_hand,
        };

        destination.replace(item)
    }

    pub fn unequip(&mut self, slot: EquipmentSlot) -> Option<EquippedItem> {
        let destination = match slot {
            EquipmentSlot::Helmet => &mut self.helmet,
            EquipmentSlot::Necklace => &mut self.necklace,
            EquipmentSlot::Shoulders => &mut self.shoulders,
            EquipmentSlot::Cape => &mut self.cape,
            EquipmentSlot::Chest => &mut self.chest,
            EquipmentSlot::Bracers => &mut self.bracers,
            EquipmentSlot::Gloves => &mut self.gloves,
            EquipmentSlot::Belt => &mut self.belt,
            EquipmentSlot::Legs => &mut self.legs,
            EquipmentSlot::Boots => &mut self.boots,

            EquipmentSlot::Ring1 => &mut self.ring1,
            EquipmentSlot::Ring2 => &mut self.ring2,

            EquipmentSlot::Trinket1 => &mut self.trinket1,
            EquipmentSlot::Trinket2 => &mut self.trinket2,

            EquipmentSlot::RangedWeapon => &mut self.ranged_weapon,
            EquipmentSlot::Ammo => &mut self.ammo,

            EquipmentSlot::MainHand => &mut self.main_hand,
            EquipmentSlot::OffHand => &mut self.off_hand,
        };

        destination.take()
    }

    /// Block requires an equipped shield.
    pub fn has_shield(&self) -> bool {
        matches!(
            self.off_hand.as_ref().map(|item| item.kind),
            Some(EquipmentItemKind::Shield)
        )
    }

    /// Parry requires at least one equipped melee weapon.
    pub fn has_melee_weapon(&self) -> bool {
        self.main_hand
            .as_ref()
            .into_iter()
            .chain(self.off_hand.as_ref())
            .any(|item| {
                matches!(
                    item.kind,
                    EquipmentItemKind::Weapon(kind)
                        if kind.is_melee()
                )
            })
    }

    /// Throw requires a weapon in the dedicated Thrown slot.
    pub fn has_ranged_weapon(&self) -> bool {
        matches!(
            self.ranged_weapon.as_ref().map(|item| item.kind),
            Some(EquipmentItemKind::Weapon(kind)) if kind.is_ranged()
        )
    }

    pub fn has_thrown_weapon(&self) -> bool {
        matches!(
            self.ranged_weapon.as_ref().map(|item| item.kind),
            Some(EquipmentItemKind::Weapon(WeaponKind::Thrown))
        )
    }

    pub fn has_ammo(&self) -> bool {
        matches!(
            self.ammo.as_ref().map(|item| item.kind),
            Some(EquipmentItemKind::Ammo)
        )
    }
}
