use bevy::prelude::*;

use crate::{plugins::AbilityId, shared::TargetableId};

/// A successful attack roll whose projectile has been launched but
/// has not yet reached its target.
#[derive(Debug, Clone, Copy)]
pub struct PendingSpellImpact {
    pub target: TargetableId,
    pub damage: f32,
}

/// Projectiles created by one successfully completed spell cast.
///
/// The attack roll has already been resolved. Damage is applied when
/// `impact_tick` is reached.
#[derive(Component, Debug)]
pub struct PendingSpellImpacts {
    pub ability: AbilityId,
    pub impact_tick: u64,
    pub impacts: Vec<PendingSpellImpact>,
}
