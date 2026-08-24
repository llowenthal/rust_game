//src/server/targeting.rs
use bevy::prelude::*;

use lightyear::prelude::{MessageReceiver, RemoteId, server::ClientOf};

use crate::{
    plugins::PlayerOwner,
    shared::{CurrentTarget, TargetRequest, TargetableId},
};

/// Handles client target-selection requests.
///
/// The client only proposes a TargetableId.
/// The server validates that:
/// - the request came from a connected client
/// - the requesting client owns a player
/// - the requested target currently exists
///
/// Only then does the server update CurrentTarget.
pub(super) fn handle_target_requests(
    mut connections: Query<
        (Entity, &RemoteId, &mut MessageReceiver<TargetRequest>),
        With<ClientOf>,
    >,

    mut players: Query<(&PlayerOwner, &mut CurrentTarget)>,

    targets: Query<&TargetableId>,
) {
    for (connection_entity, remote_id, mut receiver) in &mut connections {
        for request in receiver.receive() {
            let requesting_peer = remote_id.0;

            let Some((_owner, mut current_target)) = players
                .iter_mut()
                .find(|(owner, _)| owner.0 == requesting_peer)
            else {
                warn!(
                    "TARGETING: no player found for client {:?}",
                    requesting_peer,
                );

                continue;
            };

            match request.target {
                Some(requested_target) => {
                    let target_exists = targets
                        .iter()
                        .any(|targetable_id| *targetable_id == requested_target);

                    if !target_exists {
                        warn!(
                            "TARGETING: client {:?} requested invalid target {:?}",
                            requesting_peer, requested_target,
                        );

                        continue;
                    }

                    current_target.0 = Some(requested_target);

                    info!(
                        "TARGETING: client {:?} targeted {:?}",
                        requesting_peer, requested_target,
                    );
                }

                None => {
                    current_target.0 = None;

                    info!("TARGETING: client {:?} cleared target", requesting_peer,);
                }
            }
        }

        trace!(
            "TARGETING: processed requests for connection {:?}",
            connection_entity,
        );
    }
}
