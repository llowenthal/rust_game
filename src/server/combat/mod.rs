mod abilities;
mod casting;
mod clock;
mod cooldown;
mod damage;
mod death;
mod defense;
mod encounter;
mod engagement;
mod melee;
mod projectile;
mod recovery;
mod threat;

pub(crate) use abilities::{
    PendingOffensiveAbility, QueuedAbility, execute_queued_abilities, handle_player_ability_input,
    resolve_pending_offensive_abilities,
};

pub(crate) use defense::{AttackOutcome, IncomingAttackKind, resolve_physical_attack_outcome};

pub(crate) use melee::resolve_auto_attacks;

pub(crate) use clock::{
    COMBAT_TICK_SECONDS, CombatClock, CombatPhase, CombatTick, CombatTickAccumulator,
    drive_combat_ticks,
};

pub(crate) use recovery::{CombatActionState, CombatRecovery};

pub(crate) use threat::{INITIAL_AGGRO_THREAT, THREAT_TARGET_SWITCH_RATIO, ThreatTable};

pub(crate) use engagement::{EngagementResult, engage_if_hostile, engage_player_with_hostile};

pub(crate) use encounter::{
    COMBAT_EXIT_DELAY_TICKS, CombatEncounter, CombatEncounterRegistry, EncounterId,
};

pub(crate) use damage::{
    CombatDamageResult, DamageResult, apply_combat_damage, apply_damage, apply_damage_threat,
};

pub(crate) use death::{
    cleanup_dead_hostiles, cleanup_dead_players, cleanup_finished_combat_encounters,
};

pub(crate) use cooldown::AbilityCooldowns;

pub(crate) use casting::{
    ActiveCast, CompletedCast, INTERRUPTED_CAST_COOLDOWN_PENALTY_TICKS, complete_finished_casts,
};

pub(crate) use projectile::{PendingSpellImpact, PendingSpellImpacts};
