//src/server/enemies/ai/components.rs
use bevy::prelude::*;

use crate::shared::TargetableId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnemyAiState {
    Patrol,
    Chase,
    ReturnHome,
}

#[derive(Component, Debug)]
pub(crate) struct NormalEnemyAi {
    pub home_position: Vec3,

    /// Distance from home used while casually patrolling.
    pub patrol_radius: f32,

    /// Distance at which a player can initially aggro this enemy.
    pub aggro_radius: f32,

    /// Maximum distance from home before the enemy abandons combat.
    pub leash_radius: f32,

    pub patrol_speed: f32,
    pub chase_speed: f32,

    pub patrol_direction: f32,

    pub state: EnemyAiState,
}

impl NormalEnemyAi {
    pub(crate) fn new(home_position: Vec3, patrol_radius: f32, patrol_speed: f32) -> Self {
        Self {
            home_position,

            patrol_radius,

            // Temporary tuning values.
            aggro_radius: 8.0,
            leash_radius: 20.0,

            patrol_speed,

            chase_speed: 4.0,

            patrol_direction: 1.0,

            state: EnemyAiState::Patrol,
        }
    }
}

pub const CHALLENGE_FORCED_TARGET_TICKS: u64 = 8;

/// Temporarily forces an NPC to target a specific actor.
///
/// While active, normal threat-based target switching is suspended.
/// Once `expires_tick` is reached, normal threat selection resumes.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ForcedTarget {
    pub target: TargetableId,
    pub expires_tick: u64,
}

impl ForcedTarget {
    pub fn new(target: TargetableId, current_tick: u64, duration_ticks: u64) -> Self {
        Self {
            target,
            expires_tick: current_tick.saturating_add(duration_ticks),
        }
    }

    pub fn is_active(&self, current_tick: u64) -> bool {
        current_tick < self.expires_tick
    }
}
