use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Identifies server-executable item effects.
///
/// The description shown to the client is presentation.
/// Gameplay systems always act on this ID.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemEffectId {
    ExtraAttackOnHit,
}

/// Determines whether multiple copies of the same effect may apply.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemEffectStacking {
    /// Only one copy may be active.
    Unique,

    /// Multiple equipped sources may stack.
    Stackable,

    /// Only the strongest copy should apply.
    HighestOnly,
}

/// Server-authoritative passive effect attached to an item.
#[derive(Serialize, Deserialize, Reflect, Debug, Clone, PartialEq)]
pub struct ItemEffect {
    pub id: ItemEffectId,

    /// Normalized probability.
    ///
    /// 0.01 = 1%
    pub chance: f32,

    pub stacking: ItemEffectStacking,

    /// Client-facing explanatory text.
    ///
    /// The server does NOT interpret this string as gameplay logic.
    pub description: String,
}
