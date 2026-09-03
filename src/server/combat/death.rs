use bevy::prelude::*;

use crate::{
    plugins::{Health, Player},
    shared::TargetableId,
};

use super::{CombatEncounterRegistry, ThreatTable};

pub(crate) fn cleanup_dead_players(
    mut encounters: ResMut<CombatEncounterRegistry>,
    players: Query<(&TargetableId, &Health), With<Player>>,
    mut threat_tables: Query<(&TargetableId, &mut ThreatTable), Without<Player>>,
) {
    for (player_id, health) in &players {
        if !health.is_dead() {
            continue;
        }

        let Some(encounter_id) = encounters.encounter_for(*player_id) else {
            continue;
        };

        let hostile_ids: Vec<TargetableId> = encounters
            .encounter(encounter_id)
            .map(|encounter| encounter.hostiles().collect())
            .unwrap_or_default();

        for (hostile_id, mut threat) in &mut threat_tables {
            if hostile_ids.contains(hostile_id) {
                threat.remove(*player_id);
            }
        }

        encounters.remove_player(*player_id);

        info!(
            "COMBAT DEATH: removed dead player {:?} from encounter {:?}",
            player_id, encounter_id
        );
    }
}
