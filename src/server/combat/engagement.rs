use crate::shared::TargetableId;

use super::{CombatEncounterRegistry, EncounterId, ThreatTable, encounter::EncounterJoinResult};

/// Result of engaging a hostile NPC in combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngagementResult {
    /// A new encounter was created.
    Created(EncounterId),

    /// One actor joined the other's existing encounter.
    Joined(EncounterId),

    /// Both actors were already participating in the same encounter.
    AlreadyEngaged(EncounterId),

    /// The actors belong to separate encounters.
    ///
    /// We do not merge those encounters automatically yet.
    DifferentEncounters {
        player_encounter: EncounterId,
        hostile_encounter: EncounterId,
    },
}

/// Establishes combat between a player and one hostile NPC.
///
/// Encounter membership is handled by the encounter registry, while
/// the NPC's individual threat table receives initial aggro only when
/// this call establishes a new relationship between the two actors.
pub fn engage_player_with_hostile(
    encounters: &mut CombatEncounterRegistry,
    hostile_threat: &mut ThreatTable,
    player: TargetableId,
    hostile: TargetableId,
) -> EngagementResult {
    match encounters.join_player_and_hostile(player, hostile) {
        EncounterJoinResult::Created(encounter_id) => {
            hostile_threat.add_initial_aggro(player);

            EngagementResult::Created(encounter_id)
        }

        EncounterJoinResult::Joined(encounter_id) => {
            hostile_threat.add_initial_aggro(player);

            EngagementResult::Joined(encounter_id)
        }

        EncounterJoinResult::AlreadyTogether(encounter_id) => {
            // add_initial_aggro() is intentionally safe here because
            // it does not overwrite or increase existing threat.
            hostile_threat.add_initial_aggro(player);

            EngagementResult::AlreadyEngaged(encounter_id)
        }

        EncounterJoinResult::DifferentEncounters {
            player_encounter,
            hostile_encounter,
        } => EngagementResult::DifferentEncounters {
            player_encounter,
            hostile_encounter,
        },
    }
}

pub(crate) fn engage_if_hostile(
    encounters: &mut CombatEncounterRegistry,
    hostile_threat: Option<&mut ThreatTable>,
    player: TargetableId,
    target: TargetableId,
) -> Option<EngagementResult> {
    let hostile_threat = hostile_threat?;

    Some(engage_player_with_hostile(
        encounters,
        hostile_threat,
        player,
        target,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::INITIAL_AGGRO_THREAT;
    use super::*;

    #[test]
    fn new_engagement_creates_encounter_and_initial_threat() {
        let mut encounters = CombatEncounterRegistry::default();
        let mut threat = ThreatTable::default();

        let player = TargetableId(1);
        let hostile = TargetableId(100);

        let result = engage_player_with_hostile(&mut encounters, &mut threat, player, hostile);

        let EngagementResult::Created(encounter_id) = result else {
            panic!("expected a new encounter");
        };

        assert_eq!(encounters.encounter_for(player), Some(encounter_id));
        assert_eq!(encounters.encounter_for(hostile), Some(encounter_id));
        assert_eq!(threat.threat_for(player), 1.0);
    }

    #[test]
    fn repeated_engagement_does_not_add_initial_threat_again() {
        let mut encounters = CombatEncounterRegistry::default();
        let mut threat = ThreatTable::default();

        let player = TargetableId(1);
        let hostile = TargetableId(100);

        engage_player_with_hostile(&mut encounters, &mut threat, player, hostile);

        assert_eq!(threat.threat_for(player), 1.0);

        let result = engage_player_with_hostile(&mut encounters, &mut threat, player, hostile);

        assert!(matches!(result, EngagementResult::AlreadyEngaged(_)));

        assert_eq!(threat.threat_for(player), 1.0);
    }

    #[test]
    fn second_player_gets_own_initial_threat_entry() {
        let mut encounters = CombatEncounterRegistry::default();
        let mut threat = ThreatTable::default();

        let first_player = TargetableId(1);
        let second_player = TargetableId(2);
        let hostile = TargetableId(100);

        engage_player_with_hostile(&mut encounters, &mut threat, first_player, hostile);

        let result =
            engage_player_with_hostile(&mut encounters, &mut threat, second_player, hostile);

        assert!(matches!(result, EngagementResult::Joined(_)));

        assert_eq!(threat.threat_for(first_player), 1.0);
        assert_eq!(threat.threat_for(second_player), 1.0);
    }

    #[test]
    fn different_encounters_do_not_generate_cross_encounter_threat() {
        let mut encounters = CombatEncounterRegistry::default();

        let player_one = TargetableId(1);
        let player_two = TargetableId(2);

        let hostile_one = TargetableId(100);
        let hostile_two = TargetableId(101);

        let mut threat_one = ThreatTable::default();
        let mut threat_two = ThreatTable::default();

        engage_player_with_hostile(&mut encounters, &mut threat_one, player_one, hostile_one);

        engage_player_with_hostile(&mut encounters, &mut threat_two, player_two, hostile_two);

        let result =
            engage_player_with_hostile(&mut encounters, &mut threat_two, player_one, hostile_two);

        assert!(matches!(
            result,
            EngagementResult::DifferentEncounters { .. }
        ));

        assert_eq!(threat_two.threat_for(player_one), 0.0);
        assert_eq!(threat_two.threat_for(player_two), 1.0);
    }

    #[test]
    fn engage_if_hostile_engages_target_with_threat_table() {
        let player = TargetableId(1);
        let hostile = TargetableId(2);

        let mut encounters = CombatEncounterRegistry::default();
        let mut threat = ThreatTable::default();

        let result = engage_if_hostile(&mut encounters, Some(&mut threat), player, hostile);

        assert!(result.is_some());
        assert_eq!(threat.threat_for(player), INITIAL_AGGRO_THREAT);

        let encounter_id = encounters
            .encounter_for(player)
            .expect("player should have joined an encounter");

        assert_eq!(encounters.encounter_for(hostile), Some(encounter_id));
    }

    #[test]
    fn engage_if_hostile_ignores_target_without_threat_table() {
        let player = TargetableId(1);
        let target = TargetableId(2);

        let mut encounters = CombatEncounterRegistry::default();

        let result = engage_if_hostile(&mut encounters, None, player, target);

        assert_eq!(result, None);
        assert_eq!(encounters.encounter_for(player), None);
        assert_eq!(encounters.encounter_for(target), None);
    }
}
