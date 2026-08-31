//src/server/combat/abilities/offensive.rs
use bevy::prelude::*;

use crate::{
    plugins::{
        AbilityId, AbilityLoadout, CharacterStats, Combatant, Enemy, EquipmentState, Faith, Health,
        Player,
    },
    server::combat::{
        CombatActionState, CombatClock, CombatEncounterRegistry, CombatRecovery,
        PendingOffensiveAbility, ThreatTable,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::righteous_strike::resolve_righteous_strike;

use super::smite::resolve_smite;

/// Resolves offensive abilities that were released from the
/// action queue during CombatPhase::Actions.
pub(crate) fn resolve_pending_offensive_abilities(
    clock: Res<CombatClock>,
    mut encounters: ResMut<CombatEncounterRegistry>,

    mut players: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &CurrentTarget,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            &mut Faith,
            &mut CombatRecovery,
            &mut CombatActionState,
            &mut PendingOffensiveAbility,
        ),
        With<Player>,
    >,

    mut targets: Query<
        (
            Entity,
            &TargetableId,
            &ActorProfile,
            &Transform,
            &mut Health,
            Option<&AbilityLoadout>,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
            Option<&Enemy>,
            Option<&mut ThreatTable>,
        ),
        With<Combatant>,
    >,
) {
    for (
        player_entity,
        player_id,
        player_profile,
        player_transform,
        current_target,
        character_stats,
        equipment,
        mut faith,
        mut recovery,
        mut action_state,
        mut pending,
    ) in &mut players
    {
        let Some(ability) = pending.ability.take() else {
            continue;
        };

        match ability {
            AbilityId::RighteousStrike => {
                resolve_righteous_strike(
                    player_entity,
                    player_id,
                    player_profile,
                    player_transform,
                    current_target,
                    character_stats,
                    equipment,
                    &mut faith,
                    &mut recovery,
                    &mut action_state,
                    &clock,
                    &mut encounters,
                    &mut targets,
                );
            }

            AbilityId::Smite => {
                resolve_smite(
                    player_entity,
                    player_profile,
                    player_transform,
                    current_target,
                    character_stats,
                    equipment,
                    &mut faith,
                    &mut recovery,
                    &mut action_state,
                    &clock,
                    &mut targets,
                );
            }

            AbilityId::IceBolt => {
                info!(
                    "SERVER OFFENSIVE: IceBolt reached attack resolution \
                     on combat tick {} but is not implemented yet",
                    clock.tick,
                );
            }

            _ => {
                warn!(
                    "SERVER OFFENSIVE: unexpected ability {:?} \
                     reached offensive resolution",
                    ability,
                );
            }
        }
    }
}
