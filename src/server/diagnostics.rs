use bevy::prelude::*;

use lightyear::prelude::{
    Connected, ControlledBy, Disconnected, PeerAddr, RemoteId, Replicate, ReplicationSender,
    input::native::ActionState, server::ClientOf,
};

use crate::{
    plugins::{Player, PlayerOwner},
    shared::{NetworkPlayer, PlayerInput},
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

pub(super) fn log_server_player_positions(
    players: Query<(Entity, &Transform, &PlayerOwner), With<Player>>,
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(2.0, TimerMode::Repeating));

    timer.tick(time.delta());

    if !timer.just_finished() {
        return;
    }

    for (entity, transform, owner) in &players {
        info!(
            "SERVER PLAYER: entity={entity:?}, \
             owner={:?}, position={:?}",
            owner.0, transform.translation,
        );
    }
}

/// Verifies that Lightyear is delivering input to the
/// authoritative server player.
pub(super) fn verify_received_player_input(
    players: Query<(Entity, &PlayerOwner, &ActionState<PlayerInput>), With<Player>>,
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(0.5, TimerMode::Repeating));

    timer.tick(time.delta());

    if !timer.just_finished() {
        return;
    }

    for (entity, owner, action_state) in &players {
        info!(
            "SERVER INPUT: entity={entity:?}, \
             owner={:?}, input={:?}",
            owner.0, action_state.0,
        );
    }
}

pub(super) fn log_replicated_server_players(
    players: Query<
        (
            Entity,
            Has<NetworkPlayer>,
            Has<Replicate>,
            Has<ControlledBy>,
        ),
        Added<Replicate>,
    >,
) {
    for (entity, network_player, replicate, controlled_by) in &players {
        info!(
            "SERVER REPLICATE ENTITY: entity={entity:?}, \
             network_player={network_player}, \
             replicate={replicate}, \
             controlled_by={controlled_by}"
        );
    }
}
