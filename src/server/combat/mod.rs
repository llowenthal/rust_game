mod abilities;
mod defense;
mod melee;

pub(crate) use abilities::handle_player_ability_input;

pub(crate) use defense::{
    AttackOutcome, IncomingAttackKind, resolve_incoming_attack, resolve_physical_attack_outcome,
};

pub(crate) use melee::{resolve_melee_attacks, tick_melee_cooldowns};
