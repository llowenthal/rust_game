use bevy::prelude::*;

use crate::plugins::{AbilityId, MeleeState, Player};

use super::attack::activate_attack;

use crate::server::combat::CombatClock;

/// One authoritative combat action waiting for its execution tick.
///
/// For now a player may have one queued ability at a time.
/// Later this can grow into a more elaborate action queue if needed.
#[derive(Component, Debug, Default)]
pub(crate) struct QueuedAbility {
    pub ability: Option<AbilityId>,
    pub execute_tick: u64,
}

/// Executes abilities whose scheduled combat tick has arrived.
pub(crate) fn execute_queued_abilities(
    clock: Res<CombatClock>,

    mut players: Query<(&mut QueuedAbility, &mut MeleeState), With<Player>>,
) {
    for (mut queued, mut melee_state) in &mut players {
        let Some(ability) = queued.ability else {
            continue;
        };

        if clock.tick < queued.execute_tick {
            continue;
        }

        // Consume before executing so the action cannot execute twice.
        queued.ability = None;

        match ability {
            AbilityId::Attack => {
                activate_attack(&mut melee_state);

                info!(
                    "SERVER ABILITY: executed Attack on combat tick {}, armed={}",
                    clock.tick, melee_state.armed,
                );
            }

            AbilityId::Throw => {
                info!(
                    "SERVER ABILITY: executed Throw request on combat tick {} \
                     but Throw is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::Heal => {
                info!(
                    "SERVER ABILITY: executed Heal request on combat tick {} \
                     but Heal is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::IceBolt => {
                info!(
                    "SERVER ABILITY: executed IceBolt request on combat tick {} \
                     but IceBolt is not implemented yet",
                    clock.tick,
                );
            }

            AbilityId::FireBow => {
                info!(
                    "SERVER ABILITY: executed FireBow request on combat tick {} \
                     but FireBow is not implemented yet",
                    clock.tick,
                );
            }

            // These should already have been rejected when the
            // request was received, but keep the server defensive.
            AbilityId::Block | AbilityId::Dodge | AbilityId::Parry => {
                warn!(
                    "SERVER ABILITY: queued passive ability {:?} cannot be executed",
                    ability,
                );
            }
        }
    }
}
