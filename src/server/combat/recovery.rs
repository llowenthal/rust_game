use bevy::prelude::*;

/// Shared offensive recovery across melee, ranged, and offensive magic.
///
/// Weapon swapping never shortens an already-established recovery.
#[derive(Component, Debug, Default)]
pub(crate) struct CombatRecovery {
    /// First combat tick on which another offensive attack may occur.
    pub offensive_ready_tick: u64,
}

impl CombatRecovery {
    pub fn offensive_ready(&self, current_tick: u64) -> bool {
        current_tick >= self.offensive_ready_tick
    }

    pub fn begin_offensive_recovery(&mut self, current_tick: u64, recovery_ticks: u32) {
        self.offensive_ready_tick = current_tick + u64::from(recovery_ticks);
    }
}

/// Tracks whether this combatant has already performed an action
/// during the current combat tick.
///
/// This prevents things such as:
///
/// Challenge + melee swing on the same tick.
#[derive(Component, Debug, Default)]
pub(crate) struct CombatActionState {
    pub consumed_tick: Option<u64>,
}

impl CombatActionState {
    pub fn available(&self, current_tick: u64) -> bool {
        self.consumed_tick != Some(current_tick)
    }

    pub fn consume(&mut self, current_tick: u64) {
        self.consumed_tick = Some(current_tick);
    }
}
