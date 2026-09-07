use bevy::prelude::*;

use crate::server::enemies::ai::ForcedTarget;

use crate::{
    plugins::{Combatant, Health, Player},
    server::combat::{
        CombatActionState, CombatClock, CombatEncounterRegistry, ThreatTable, engage_if_hostile,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

use super::super::AbilityExecutionResult;

const CHALLENGE_FORCED_TARGET_TICKS: u64 = 8;

/// Resolves the Templar's Challenge utility ability.
///
/// Challenge:
/// - requires a living hostile target
/// - establishes an encounter relationship if necessary
/// - raises the Templar's threat to the taunt threshold
/// - consumes the current combat action
/// - does not deal damage
/// - does not begin offensive recovery
pub(crate) fn resolve_challenge(
    challenger_id: &TargetableId,
    challenger_profile: &ActorProfile,
    current_target: &CurrentTarget,
    clock: &CombatClock,
    commands: &mut Commands,
    encounters: &mut CombatEncounterRegistry,
    targets: &mut Query<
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
) -> AbilityExecutionResult {
    let Some(target_id) = current_target.0 else {
        return AbilityExecutionResult::Invalid;
    };

    if target_id == *challenger_id {
        return AbilityExecutionResult::Invalid;
    }

    let Some((
        target_entity,
        _,
        target_profile,
        target_health,
        mut target_current_target,
        target_threat,
    )) = targets
        .iter_mut()
        .find(|(_, id, _, _, _, _)| **id == target_id)
    else {
        return AbilityExecutionResult::Invalid;
    };

    if target_health.is_dead() {
        return AbilityExecutionResult::Invalid;
    }

    let Some(mut threat) = target_threat else {
        // A Combatant without a ThreatTable does not participate
        // in hostile NPC threat.
        return AbilityExecutionResult::Invalid;
    };

    // Establish encounter membership before applying the taunt.
    engage_if_hostile(encounters, Some(&mut threat), *challenger_id, target_id);

    let previous_threat = threat.threat_for(*challenger_id);
    let resulting_threat = threat.taunt_to_highest(*challenger_id);

    target_current_target.0 = Some(*challenger_id);

    commands.entity(target_entity).insert(ForcedTarget::new(
        *challenger_id,
        clock.tick,
        CHALLENGE_FORCED_TARGET_TICKS,
    ));

    info!(
        "CHALLENGE: '{}' challenged '{}' (threat {:.1} -> {:.1}, forced until tick {})",
        challenger_profile.display_name,
        target_profile.display_name,
        previous_threat,
        resulting_threat,
        clock.tick + CHALLENGE_FORCED_TARGET_TICKS,
    );

    AbilityExecutionResult::Activated
}
