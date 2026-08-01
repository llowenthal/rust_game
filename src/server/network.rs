use bevy::prelude::*;

use lightyear::prelude::{
    LinkOf, LocalAddr, ReplicationSender,
    server::{NetcodeConfig, NetcodeServer, Server, ServerUdpIo, Start},
};

use crate::shared::network::{PRIVATE_KEY, PROTOCOL_ID, server_bind_addr};

/// Starts the Lightyear server endpoint and UDP transport.
pub(super) fn start_server(mut commands: Commands) {
    let server_addr = server_bind_addr();

    let netcode_config = NetcodeConfig::default()
        .with_protocol_id(PROTOCOL_ID)
        .with_key(PRIVATE_KEY)
        // Increased temporarily while networking is under development.
        .with_client_timeout_secs(10);

    let server_entity = commands
        .spawn((
            Server::default(),
            ServerUdpIo::default(),
            NetcodeServer::new(netcode_config),
            LocalAddr(server_addr),
        ))
        .id();

    commands.trigger(Start {
        entity: server_entity,
    });

    info!("Starting Lightyear Netcode server on {server_addr}");
}

/// Enables replication for every newly created client connection.
pub(super) fn enable_replication_for_client(trigger: On<Add, LinkOf>, mut commands: Commands) {
    let connection_entity = trigger.entity;

    commands.entity(connection_entity).insert(ReplicationSender);

    info!(
        "SERVER: enabled replication for connection \
         entity={connection_entity:?}"
    );
}
