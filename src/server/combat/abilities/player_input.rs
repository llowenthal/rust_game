use bevy::prelude::*;

use lightyear::prelude::input::native::ActionState;

use crate::{
    plugins::{AbilityId, AbilityLoadout, MeleeState, Player},
    shared::PlayerInput,
};

use super::attack::activate_attack;

/// Handles active ability requests coming from player input.
///
/// The client only requests an AbilityId.
/// The authoritative server validates that the player actually
/// knows the requested ability before executing it.
pub(crate) fn handle_player_ability_input(
    mut players: Query<(&ActionState<PlayerInput>, &AbilityLoadout, &mut MeleeState), With<Player>>,
) {
    for (action_state, loadout, mut melee_state) in &mut players {
        let Some(ability) = action_state.0.ability else {
            continue;
        };

        info!("SERVER INPUT: received ability {:?}", ability);

        // Never trust the client's action-bar assignment.
        // The server owns the authoritative ability loadout.
        if !loadout.has(ability) {
            warn!(
                "SERVER ABILITY: player requested {:?} \
                 but does not know that ability",
                ability,
            );

            continue;
        }

        match ability {
            AbilityId::Attack => {
                activate_attack(&mut melee_state);

                info!("SERVER ABILITY: Attack armed={}", melee_state.armed,);
            }

            AbilityId::Throw => {
                info!(
                    "SERVER ABILITY: Throw requested \
                     but not implemented yet"
                );
            }

            AbilityId::Heal => {
                info!(
                    "SERVER ABILITY: Heal requested \
                     but not implemented yet"
                );
            }

            AbilityId::IceBolt => {
                info!(
                    "SERVER ABILITY: IceBolt requested \
                     but not implemented yet"
                );
            }

            AbilityId::FireBow => {
                info!(
                    "SERVER ABILITY: FireBow requested \
                     but not implemented yet"
                );
            }

            // Passive abilities cannot be activated.
            AbilityId::Block | AbilityId::Dodge | AbilityId::Parry => {
                warn!(
                    "SERVER ABILITY: passive ability {:?} \
                     cannot be activated",
                    ability,
                );
            }
        }
    }
}
