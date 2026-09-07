mod attack;
mod melee_attack;
mod offensive;
mod player_input;
mod queue;
mod templar;

pub(crate) use offensive::resolve_pending_offensive_abilities;

pub(crate) use player_input::handle_player_ability_input;

pub(crate) use queue::{PendingOffensiveAbility, QueuedAbility, execute_queued_abilities};

pub(crate) use templar::{resolve_challenge, resolve_righteous_strike, resolve_smite};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AbilityExecutionResult {
    /// The ability could not be activated.
    ///
    /// Examples:
    /// - no target
    /// - dead target
    /// - invalid target type
    ///
    /// No action or cooldown should be consumed.
    Invalid,

    /// The ability was successfully activated.
    ///
    /// The effect itself may still accomplish nothing. For example,
    /// Rebuke can successfully activate against an enemy that is not casting.
    Activated,
}
