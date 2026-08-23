mod abilities;
mod clock;
mod defense;
mod melee;
mod recovery;

pub(crate) use abilities::{
    PendingOffensiveAbility, QueuedAbility, execute_queued_abilities, handle_player_ability_input,
    resolve_pending_offensive_abilities,
};

pub(crate) use defense::{AttackOutcome, IncomingAttackKind, resolve_physical_attack_outcome};

pub(crate) use melee::resolve_melee_attacks;

pub(crate) use clock::{
    COMBAT_TICK_SECONDS, CombatClock, CombatPhase, CombatTick, CombatTickAccumulator,
    drive_combat_ticks,
};

pub(crate) use recovery::{CombatActionState, CombatRecovery};
