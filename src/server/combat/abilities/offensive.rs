use bevy::prelude::*;

use crate::{
    plugins::{AbilityId, Player},
    server::combat::{CombatClock, PendingOffensiveAbility},
};

/// Resolves offensive abilities that were released from the
/// action queue during CombatPhase::Actions.
///
/// Individual offensive abilities can add their actual resolution
/// logic here or move into dedicated modules as they are implemented.
pub(crate) fn resolve_pending_offensive_abilities(
    clock: Res<CombatClock>,

    mut players: Query<
        &mut PendingOffensiveAbility,
        With<Player>,
    >,
) {
    for mut pending in &mut players {
        let Some(ability) = pending.ability.take() else {
            continue;
        };

        match ability {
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