use bevy::prelude::*;

use crate::{
    plugins::{AbilityId, AbilityRecoveryPolicy, CombatActionPolicy, MeleeState, Player},
    server::combat::{CombatActionState, CombatClock, CombatRecovery},
};

use super::attack::activate_attack;

/// Most recent player combat intent waiting to execute.
///
/// Only one request is retained. If multiple valid requests arrive
/// during the same combat tick, the newest request replaces the
/// previous one.
///
/// `execute_tick` is the earliest tick on which this intent may act.
#[derive(Component, Debug, Default)]
pub(crate) struct QueuedAbility {
    pub ability: Option<AbilityId>,
    pub execute_tick: u64,
}

/// An offensive ability that has passed queue/recovery checks
/// and is reserved for resolution during CombatPhase::Attacks.
///
/// This keeps input/action scheduling separate from actual attack
/// resolution and damage.
#[derive(Component, Debug, Default)]
pub(crate) struct PendingOffensiveAbility {
    pub ability: Option<AbilityId>,
}

/// Executes abilities whose scheduled combat tick has arrived.
///
/// The queue represents the player's most recent combat intent.
///
/// Important rules:
/// - Attack only toggles auto-attack intent and does NOT consume
///   the actor's combat action for this tick.
/// - Future abilities such as Taunt may consume the combat action,
///   preventing an auto-attack on the same tick.
/// - Utility abilities may bypass offensive recovery but can still
///   consume the current tick's action.
pub(crate) fn execute_queued_abilities(
    clock: Res<CombatClock>,

    mut players: Query<
        (
            &mut QueuedAbility,
            &mut PendingOffensiveAbility,
            &mut MeleeState,
            &mut CombatRecovery,
            &mut CombatActionState,
        ),
        With<Player>,
    >,
) {
    for (mut queued, mut pending_offensive, mut melee_state, recovery, mut action_state) in
        &mut players
    {
        let Some(ability) = queued.ability else {
            continue;
        };

        // This is the earliest tick on which the queued intent
        // is allowed to execute.
        if clock.tick < queued.execute_tick {
            continue;
        }

        let definition = ability.definition();

        let Some(rules) = definition.active_rules else {
            // Passive abilities should never reach the execution queue.
            queued.ability = None;

            warn!(
                "SERVER ABILITY: passive ability {:?} reached execution queue",
                ability,
            );

            continue;
        };

        if rules.recovery_policy == AbilityRecoveryPolicy::Offensive
            && !recovery.offensive_ready(clock.tick)
        {
            // Keep the most recent intent queued.
            //
            // It has reached its earliest execution tick, but the actor
            // is still recovering from a previous offensive action.
            continue;
        }

        // Offensive abilities do not resolve in CombatPhase::Actions.
        //
        // Reserve the current tick and hand the ability to
        // CombatPhase::Attacks instead.
        if rules.recovery_policy == AbilityRecoveryPolicy::Offensive {
            pending_offensive.ability = Some(ability);

            if rules.action_policy == CombatActionPolicy::ConsumesAction {
                action_state.consume(clock.tick);
            }

            queued.ability = None;

            info!(
                "SERVER ABILITY: {:?} released for attack resolution on combat tick {}",
                ability, clock.tick,
            );

            continue;
        }

        let consumes_action = rules.action_policy == CombatActionPolicy::ConsumesAction;

        match ability {
            AbilityId::Attack => {
                activate_attack(&mut melee_state);

                info!(
                    "SERVER ABILITY: executed Attack toggle on combat tick {}, armed={}",
                    clock.tick, melee_state.armed,
                );
            }

            AbilityId::Taunt => {
                info!(
                    "SERVER ABILITY: Taunt executed on combat tick {}",
                    clock.tick,
                );
            }

            AbilityId::Heal => {
                info!(
                    "SERVER ABILITY: Heal executed on combat tick {} \
             but Heal is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::Throw => {
                info!(
                    "SERVER ABILITY: Throw executed on combat tick {} \
             but Throw is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::IceBolt => {
                info!(
                    "SERVER ABILITY: IceBolt executed on combat tick {} \
             but IceBolt is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::FireBow => {
                info!(
                    "SERVER ABILITY: FireBow executed on combat tick {} \
             but FireBow is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::Block | AbilityId::Dodge | AbilityId::Parry => {
                unreachable!("passive abilities were already rejected above");
            }
        }

        if consumes_action {
            action_state.consume(clock.tick);
        }
        queued.ability = None;
    }
}
