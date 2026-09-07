use bevy::prelude::*;

use crate::{
    plugins::{Goblin, Health},
    server::{
        combat::{AbilityCooldowns, ActiveCast, CombatClock, CompletedCast, ThreatTable},
        enemies::goblin::try_start_fireball,
    },
    shared::TargetableId,
};

pub(crate) fn choose_goblin_combat_action(
    mut commands: Commands,
    clock: Res<CombatClock>,

    goblins: Query<
        (
            Entity,
            &Health,
            &ThreatTable,
            &AbilityCooldowns,
            Option<&ActiveCast>,
            Option<&CompletedCast>,
        ),
        With<Goblin>,
    >,
) {
    for (entity, health, threat, cooldowns, active_cast, completed_cast) in &goblins {
        if health.is_dead() {
            continue;
        }

        if active_cast.is_some() || completed_cast.is_some() {
            continue;
        }

        if threat.is_empty() {
            continue;
        }

        try_start_fireball(&mut commands, entity, &clock, cooldowns);
    }
}
