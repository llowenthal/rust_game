use std::collections::HashMap;

use bevy::prelude::*;

use crate::plugins::AbilityId;

#[derive(Component, Debug, Clone, Default)]
pub struct AbilityCooldowns {
    ready_ticks: HashMap<AbilityId, u64>,
}

impl AbilityCooldowns {
    pub fn is_ready(&self, ability: AbilityId, current_tick: u64) -> bool {
        self.ready_ticks
            .get(&ability)
            .is_none_or(|ready_tick| current_tick >= *ready_tick)
    }

    pub fn start(&mut self, ability: AbilityId, current_tick: u64, duration_ticks: u64) {
        self.ready_ticks
            .insert(ability, current_tick.saturating_add(duration_ticks));
    }

    pub fn ready_tick(&self, ability: AbilityId) -> Option<u64> {
        self.ready_ticks.get(&ability).copied()
    }

    pub fn remaining_ticks(&self, ability: AbilityId, current_tick: u64) -> u64 {
        self.ready_tick(ability)
            .map(|ready_tick| ready_tick.saturating_sub(current_tick))
            .unwrap_or(0)
    }
}
