//src/server/combat/abilities/player_input.rs
use bevy::prelude::*;

use lightyear::prelude::input::native::ActionState;

use crate::{
    plugins::{AbilityId, AbilityLoadout, Player},
    shared::PlayerInput,
};

use crate::server::combat::CombatClock;

use super::queue::QueuedAbility;

/// Receives active ability requests from player input.
///
/// The request is validated immediately, but gameplay execution
/// occurs on the following authoritative combat tick.
pub(crate) fn handle_player_ability_input(
    clock: Res<CombatClock>,

    mut players: Query<
        (
            &ActionState<PlayerInput>,
            &AbilityLoadout,
            &mut QueuedAbility,
        ),
        With<Player>,
    >,
) {
    for (action_state, loadout, mut queued) in &mut players {
        let Some(ability) = action_state.0.ability else {
            continue;
        };

        info!(
            "SERVER INPUT: received ability {:?} during combat tick {}",
            ability, clock.tick,
        );

        // Never trust the client's action-bar assignment.
        if !loadout.has(ability) {
            warn!(
                "SERVER ABILITY: player requested {:?} \
                 but does not know that ability",
                ability,
            );

            continue;
        }

        // Passive abilities can never be manually activated.
        if matches!(
            ability,
            AbilityId::Block | AbilityId::Dodge | AbilityId::Parry
        ) {
            warn!(
                "SERVER ABILITY: passive ability {:?} \
                 cannot be activated",
                ability,
            );

            continue;
        }

        queued.ability = Some(ability);

        // Anything received during combat tick N executes on N+1.
        queued.execute_tick = clock.tick + 1;

        info!(
            "SERVER ABILITY: queued {:?} for combat tick {}",
            ability, queued.execute_tick,
        );
    }
}
