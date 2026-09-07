//src/server/combat/abilities/queue.rs
use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityRecoveryPolicy, AutoAttackState, CombatActionPolicy, Combatant, Faith,
        Health, Player,
    },
    server::combat::{
        AbilityCooldowns, CombatActionState, CombatClock, CombatEncounterRegistry, CombatRecovery,
        ThreatTable,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::{AbilityExecutionResult, attack::toggle_auto_attack, resolve_challenge};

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
/// and is reserved for resolution during CombatPhase::Afvttacks.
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
/// - Future abilities such as Challenge may consume the combat action,
///   preventing an auto-attack on the same tick.
/// - Utility abilities may bypass offensive recovery but can still
///   consume the current tick's action.
pub(crate) fn execute_queued_abilities(
    mut commands: Commands,
    clock: Res<CombatClock>,

    mut encounters: ResMut<CombatEncounterRegistry>,

    mut players: Query<
        (
            &TargetableId,
            &ActorProfile,
            &CurrentTarget,
            &mut QueuedAbility,
            &mut PendingOffensiveAbility,
            &mut AutoAttackState,
            &Faith,
            &mut CombatRecovery,
            &mut CombatActionState,
            &mut AbilityCooldowns,
        ),
        With<Player>,
    >,

    mut targets: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Health,
            &mut CurrentTarget,
            Option<&mut ThreatTable>,
        ),
        (With<Combatant>, Without<Player>),
    >,
) {
    for (
        player_id,
        player_profile,
        current_target,
        mut queued,
        mut pending_offensive,
        mut auto_attack,
        faith,
        recovery,
        mut action_state,
        mut cooldowns,
    ) in &mut players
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

        if !cooldowns.is_ready(ability, clock.tick) {
            let remaining_ticks = cooldowns.remaining_ticks(ability, clock.tick);

            info!(
                "SERVER ABILITY: rejected {:?} because it is on cooldown \
     (current_tick={}, ready_tick={:?}, {} ticks remaining)",
                ability,
                clock.tick,
                cooldowns.ready_tick(ability),
                remaining_ticks,
            );

            queued.ability = None;
            continue;
        }

        if definition.faith.cost > 0 && !faith.can_spend(definition.faith.cost) {
            warn!(
                "SERVER ABILITY: {:?} requires {} Faith but player has {}/{}",
                ability, definition.faith.cost, faith.current, faith.maximum,
            );

            queued.ability = None;

            continue;
        }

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

            queued.ability = None;

            info!(
                "SERVER ABILITY: {:?} released for attack resolution on combat tick {}",
                ability, clock.tick,
            );

            continue;
        }

        let consumes_action = rules.action_policy == CombatActionPolicy::ConsumesAction;

        match ability {
            AbilityId::AutoAttack => {
                toggle_auto_attack(&mut auto_attack);

                info!(
                    "SERVER ABILITY: executed Auto Attack toggle on combat tick {}, enabled={}",
                    clock.tick, auto_attack.enabled,
                );
            }

            AbilityId::Challenge => {
                let result = resolve_challenge(
                    player_id,
                    player_profile,
                    current_target,
                    &clock,
                    &mut commands,
                    &mut encounters,
                    &mut targets,
                );

                if result == AbilityExecutionResult::Invalid {
                    queued.ability = None;
                    continue;
                }
            }

            AbilityId::Rebuke => {
                info!(
                    "SERVER ABILITY: Rebuke executed on combat tick {} \
             but Rebuke is not implemented yet",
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

            AbilityId::RighteousStrike | AbilityId::Smite | AbilityId::IceBolt => {
                unreachable!("offensive abilities were already released to attack resolution");
            }

            AbilityId::Fireball => {
                unreachable!(
                    "Fireball is an enemy ability and should not enter the player ability queue"
                );
            }

            AbilityId::Block | AbilityId::Dodge | AbilityId::Parry => {
                unreachable!("passive abilities were already rejected above");
            }
        }

        if consumes_action {
            action_state.consume(clock.tick);
        }

        if rules.cooldown_ticks > 0 {
            cooldowns.start(ability, clock.tick, rules.cooldown_ticks);

            info!(
                "SERVER COOLDOWN: started {:?} at tick {}, duration={}, ready_tick={:?}",
                ability,
                clock.tick,
                rules.cooldown_ticks,
                cooldowns.ready_tick(ability),
            );
        }

        queued.ability = None;
    }
}
