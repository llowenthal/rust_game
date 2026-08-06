mod defense;
mod melee;

pub(crate) use defense::{AttackOutcome, IncomingAttackKind, resolve_incoming_attack};

pub(crate) use melee::{resolve_melee_attacks, tick_melee_cooldowns};
