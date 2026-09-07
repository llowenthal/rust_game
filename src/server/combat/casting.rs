use bevy::prelude::*;

use crate::plugins::AbilityId;

/// Additional cooldown applied to an ability when its cast is interrupted.
///
/// Five combat ticks = 3 seconds with the current 0.6-second combat tick.
pub const INTERRUPTED_CAST_COOLDOWN_PENALTY_TICKS: u64 = 5;

/// Represents an ability that an actor is currently casting.
///
/// This is authoritative server state. A cast remains active until it
/// completes, is interrupted, or is otherwise cancelled.
#[derive(Component, Debug, Clone, Copy)]
pub struct ActiveCast {
    /// Ability currently being cast.
    pub ability: AbilityId,

    /// Combat tick on which the cast began.
    pub started_tick: u64,

    /// Combat tick on which the cast completes.
    pub completes_tick: u64,

    /// Whether abilities such as Rebuke are allowed to interrupt this cast.
    pub interruptible: bool,
}

/// Marks a cast that successfully reached its completion tick.
///
/// Ability-specific systems can use this to resolve the completed cast
/// before the marker is cleaned up.
#[derive(Component, Debug, Clone, Copy)]
pub struct CompletedCast {
    pub ability: AbilityId,
    pub completed_tick: u64,
}

impl ActiveCast {
    pub fn new(
        ability: AbilityId,
        started_tick: u64,
        duration_ticks: u64,
        interruptible: bool,
    ) -> Self {
        Self {
            ability,
            started_tick,
            completes_tick: started_tick.saturating_add(duration_ticks),
            interruptible,
        }
    }

    /// Returns true while this cast is still in progress.
    pub fn is_casting(&self, current_tick: u64) -> bool {
        current_tick < self.completes_tick
    }

    /// Number of combat ticks remaining before the cast completes.
    pub fn remaining_ticks(&self, current_tick: u64) -> u64 {
        self.completes_tick.saturating_sub(current_tick)
    }
}

/// Removes casts that have reached their completion tick.
///
/// The actual effect of a cast should be resolved before this cleanup
/// system runs. For now, this only manages the lifetime of ActiveCast.
pub(crate) fn complete_finished_casts(
    mut commands: Commands,
    clock: Res<super::CombatClock>,
    casts: Query<(Entity, &ActiveCast)>,
) {
    for (entity, active_cast) in &casts {
        if !active_cast.is_casting(clock.tick) {
            info!(
                "CAST: {:?} completed successfully on combat tick {}",
                active_cast.ability, clock.tick,
            );

            commands
                .entity(entity)
                .remove::<ActiveCast>()
                .insert(CompletedCast {
                    ability: active_cast.ability,
                    completed_tick: clock.tick,
                });
        }
    }
}
