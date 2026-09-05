use bevy::prelude::*;

use crate::{
    plugins::{Combatant, Health, Player},
    server::combat::{
        CombatActionState, CombatClock, CombatEncounterRegistry, ThreatTable, engage_if_hostile,
    },
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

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
    action_state: &mut CombatActionState,
    clock: &CombatClock,
    encounters: &mut CombatEncounterRegistry,
    targets: &mut Query<
        (
            &TargetableId,
            &ActorProfile,
            &Health,
            &mut CurrentTarget,
            Option<&mut ThreatTable>,
        ),
        (With<Combatant>, Without<Player>),
    >,
) {
    let Some(target_id) = current_target.0 else {
        return;
    };

    if target_id == *challenger_id {
        return;
    }

    let Some((_, target_profile, target_health, mut target_current_target, target_threat)) =
        targets
            .iter_mut()
            .find(|(id, _, _, _, _)| **id == target_id)
    else {
        return;
    };

    if target_health.is_dead() {
        return;
    }

    let Some(mut threat) = target_threat else {
        // A Combatant without a ThreatTable does not participate
        // in hostile NPC threat.
        return;
    };

    // Establish encounter membership before applying the taunt.
    engage_if_hostile(encounters, Some(&mut threat), *challenger_id, target_id);

    let previous_threat = threat.threat_for(*challenger_id);
    let resulting_threat = threat.taunt_to_highest(*challenger_id);

    target_current_target.0 = Some(*challenger_id);

    action_state.consume(clock.tick);

    info!(
        "CHALLENGE: '{}' challenged '{}' (threat {:.1} -> {:.1})",
        challenger_profile.display_name,
        target_profile.display_name,
        previous_threat,
        resulting_threat,
    );
}
