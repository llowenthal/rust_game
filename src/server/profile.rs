use bevy::prelude::*;

use lightyear::prelude::{MessageReceiver, RemoteId, server::ClientOf};

use crate::{
    plugins::{EquipmentState, PlayerOwner},
    shared::{ActorProfile, PlayerProfile, PlayerProfileRequest},
};

use super::equipment::equip_starter_items;

/// Receives profile registration requests from connected clients
/// and stores the validated profile on the authoritative server player.
///
/// The client is allowed to propose:
/// - username
/// - class
///
/// The server decides whether those values are accepted.
pub(super) fn handle_player_profile_requests(
    mut connections: Query<
        (
            Entity,
            &RemoteId,
            &mut MessageReceiver<PlayerProfileRequest>,
        ),
        With<ClientOf>,
    >,

    mut players: Query<(
        &PlayerOwner,
        &mut ActorProfile,
        &mut PlayerProfile,
        &mut EquipmentState,
    )>,
) {
    for (connection_entity, remote_id, mut receiver) in &mut connections {
        for request in receiver.receive() {
            let requesting_peer = remote_id.0;

            let Some((_owner, mut actor_profile, mut player_profile, mut equipment)) = players
                .iter_mut()
                .find(|(owner, _, _, _)| owner.0 == requesting_peer)
            else {
                warn!("PROFILE: no player found for client {:?}", requesting_peer,);

                continue;
            };

            let username = sanitize_username(&request.username);

            if username.is_empty() {
                warn!(
                    "PROFILE: client {:?} submitted an empty username",
                    requesting_peer,
                );

                continue;
            }

            actor_profile.display_name = username.clone();
            player_profile.class = request.class;

            // Temporary starter equipment is applied only after the
            // authoritative server has accepted the player's real class.
            equip_starter_items(request.class, &mut equipment);

            info!(
                "PROFILE: registered client {:?} as '{}' ({})",
                requesting_peer,
                username,
                request.class.label(),
            );
        }

        trace!(
            "PROFILE: processed profile requests for connection {:?}",
            connection_entity,
        );
    }
}

/// Applies basic server-side username validation.
///
/// The connect screen currently limits usernames to 24 characters,
/// but the server should enforce its own rules rather than trusting
/// the client.
fn sanitize_username(username: &str) -> String {
    username
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(24)
        .collect()
}
