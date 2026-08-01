use bevy::prelude::*;

use lightyear::prelude::{
    Connected, Disconnected, PeerAddr, RemoteId, ReplicationSender, server::ClientOf,
};

pub(super) fn log_server_connections(
    connected: Query<
        (
            Entity,
            Option<&RemoteId>,
            Option<&PeerAddr>,
            Has<ClientOf>,
            Has<ReplicationSender>,
        ),
        Added<Connected>,
    >,
) {
    for (entity, remote_id, address, is_client_of, has_replication_sender) in &connected {
        info!(
            "SERVER: client connected: entity={entity:?}, \
             remote={remote_id:?}, address={address:?}, \
             client_of={is_client_of}, \
             replication_sender={has_replication_sender}"
        );
    }
}

pub(super) fn log_server_disconnections(
    disconnected: Query<
        (Entity, &Disconnected, Option<&RemoteId>, Option<&PeerAddr>),
        Added<Disconnected>,
    >,
) {
    for (entity, reason, remote_id, peer_addr) in &disconnected {
        info!(
            "SERVER: client disconnected: entity={entity:?}, \
             remote={remote_id:?}, address={peer_addr:?}, \
             reason={reason:?}"
        );
    }
}
