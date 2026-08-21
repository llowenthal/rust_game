use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::StatBonuses;

/// Stat bonuses granted by the player's selected talents.
///
/// This is authoritative server state. The actual talent system can
/// populate this component later.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Default, PartialEq)]
pub struct TalentBonuses(pub StatBonuses);

/// Aggregate bonuses from currently active buffs.
///
/// Later individual buffs can live in their own collection while this
/// component represents the total contribution to character stats.
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Default, PartialEq)]
pub struct BuffBonuses(pub StatBonuses);

/// Short-lived stat modifications.
///
/// Examples:
/// - temporary combat procs
/// - consumables
/// - encounter effects
/// - short-duration ability effects
#[derive(Component, Serialize, Deserialize, Reflect, Debug, Clone, Default, PartialEq)]
pub struct TemporaryBonuses(pub StatBonuses);
