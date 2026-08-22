mod abilities;
mod clock;
mod defense;
mod melee;

pub(crate) use abilities::{QueuedAbility, execute_queued_abilities, handle_player_ability_input};

pub(crate) use defense::{AttackOutcome, IncomingAttackKind, resolve_physical_attack_outcome};

pub(crate) use melee::{resolve_melee_attacks, tick_melee_cooldowns};

pub(crate) use clock::{
    COMBAT_TICK_SECONDS, CombatClock, CombatPhase, CombatTick, CombatTickAccumulator,
    drive_combat_ticks,
};
