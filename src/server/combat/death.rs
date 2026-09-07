use bevy::prelude::*;

use crate::{
    plugins::{Enemy, Health, Player},
    shared::TargetableId,
};

use super::{ActiveCast, CombatClock, CombatEncounterRegistry, ThreatTable};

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

pub(crate) fn cleanup_dead_hostiles(
    mut commands: Commands,
    clock: Res<CombatClock>,
    mut encounters: ResMut<CombatEncounterRegistry>,
    mut hostiles: Query<(Entity, &TargetableId, &Health, &mut ThreatTable), With<Enemy>>,
) {
    for (entity, hostile_id, health, mut threat) in &mut hostiles {
        if !health.is_dead() {
            continue;
        }

        commands.entity(entity).remove::<ActiveCast>();

        // A hostile without encounter membership has either already
        // been processed or died outside an active encounter.
        let Some(encounter_id) = encounters.encounter_for(*hostile_id) else {
            continue;
        };

        // This hostile no longer has an active threat relationship.
        threat.clear();

        // Removing the final hostile starts the encounter's
        // three-combat-tick exit countdown.
        encounters.remove_hostile(*hostile_id, clock.tick);

        info!(
            "COMBAT DEATH: removed dead hostile {:?} from encounter {:?} on tick {}",
            hostile_id, encounter_id, clock.tick,
        );
    }
}

pub(crate) fn cleanup_finished_combat_encounters(
    clock: Res<CombatClock>,
    mut encounters: ResMut<CombatEncounterRegistry>,
) {
    let finished = encounters.cleanup_finished_encounters(clock.tick);

    for encounter_id in finished {
        info!(
            "COMBAT: encounter {:?} ended on tick {}",
            encounter_id, clock.tick,
        );
    }
}
