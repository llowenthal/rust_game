use std::net::{Ipv4Addr, SocketAddr};

use bevy::prelude::*;

use lightyear::prelude::{
    Authentication, Connect, Connected, Controlled, Disconnected, LinkStart, LocalAddr, Remote,
    RemoteId, ReplicationReceiver, UdpIo,
    client::{Client, NetcodeClient, NetcodeConfig},
    input::native::InputMarker,
};

use crate::shared::{
    NetworkPlayer, NetworkTransform,
    network::{PRIVATE_KEY, PROTOCOL_ID, server_client_addr},
    protocol::PlayerInput,
};

fn development_client_id() -> u64 {
    std::env::var("CLIENT_ID")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1)
}

pub(super) fn start_client(mut commands: Commands) {
    let server_addr = server_client_addr();

    let client_id = development_client_id();

    // Port 0 asks the operating system to choose an available local UDP port.
    let local_addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0));

    let authentication = Authentication::Manual {
        server_addr,
        client_id,
        private_key: PRIVATE_KEY,
        protocol_id: PROTOCOL_ID,
    };

    let netcode_client = NetcodeClient::new(authentication, NetcodeConfig::default())
        .expect("failed to create Lightyear Netcode client");

    let client_entity = commands
        .spawn((
            // Marks this entity as Lightyear's local client.
            Client::default(),
            netcode_client,
            UdpIo::default(),
            LocalAddr(local_addr),
            ReplicationReceiver,
        ))
        .id();

    // Start the underlying UDP socket.
    commands.trigger(LinkStart {
        entity: client_entity,
    });

    // Start the Netcode authentication handshake.
    commands.trigger(Connect {
        entity: client_entity,
    });

    info!(
        "Connecting Lightyear client {} to {}",
        client_id, server_addr,
    );
}

pub(super) fn log_client_connection(
    connected: Query<(Entity, Option<&RemoteId>, Has<Client>), Added<Connected>>,
) {
    for (entity, remote_id, is_client) in &connected {
        info!(
            "CLIENT CONNECTED: entity={entity:?}, \
             remote={remote_id:?}, client_marker={is_client}"
        );
    }
}

pub(super) fn log_client_disconnection(
    disconnected: Query<(Entity, &Disconnected), Added<Disconnected>>,
) {
    for (entity, reason) in &disconnected {
        info!("CLIENT DISCONNECTED: entity={entity:?}, reason={reason:?}");
    }
}

/// Verifies that the server player was replicated to this client
/// and marked as locally controlled.
pub(super) fn log_controlled_player(controlled_players: Query<Entity, Added<Controlled>>) {
    for entity in &controlled_players {
        info!("CLIENT: received controlled player entity={entity:?}");
    }
}

/// Adds Lightyear's input marker to the player controlled by this client.
///
/// Once this marker is present, our buffer_player_input system can write
/// PlayerInput into the player's ActionState.
pub(super) fn prepare_controlled_player_input(
    controlled_players: Query<Entity, Added<Controlled>>,
    mut commands: Commands,
) {
    for entity in &controlled_players {
        commands
            .entity(entity)
            .insert(InputMarker::<PlayerInput>::default());

        info!(
            "CLIENT: received controlled player {entity:?}; \
             added InputMarker<PlayerInput>"
        );
    }
}

/// Confirms that a server player entity has been replicated to this client.
///
/// We deliberately query NetworkPlayer rather than Controlled so we can
/// distinguish basic replication from ownership/control setup.
pub(super) fn log_replicated_player_spawn(
    players: Query<(Entity, &NetworkPlayer, Has<Controlled>), Added<NetworkPlayer>>,
) {
    for (entity, network_player, is_controlled) in &players {
        info!(
            "CLIENT: received replicated player entity={entity:?}, \
             owner={:?}, controlled={is_controlled}",
            network_player.0
        );
    }
}

/// Logs every entity Lightyear creates through replication.
///
/// This does not depend on NetworkPlayer or Controlled, so it tells us
/// whether basic entity replication is occurring at all.
pub(super) fn log_any_remote_entity(
    remote_entities: Query<
        (
            Entity,
            Has<NetworkPlayer>,
            Has<Controlled>,
            Has<InputMarker<PlayerInput>>,
        ),
        Added<Remote>,
    >,
) {
    for (entity, network_player, controlled, input_marker) in &remote_entities {
        info!(
            "CLIENT REMOTE ENTITY: entity={entity:?}, \
             network_player={network_player}, \
             controlled={controlled}, \
             input_marker={input_marker}"
        );
    }
}

/// Copies the authoritative position received from the server into
/// the replicated client's local Bevy Transform.
/// Copies the authoritative position and rotation received from the
/// server into the replicated client's local Bevy Transform.
pub(super) fn apply_network_transform(
    mut commands: Commands,
    mut players: Query<
        (Entity, &NetworkTransform, Option<&mut Transform>),
        Changed<NetworkTransform>,
    >,
) {
    for (entity, network_transform, local_transform) in &mut players {
        let translation = network_transform.translation();
        let rotation = network_transform.rotation();

        if let Some(mut transform) = local_transform {
            transform.translation = translation;
            transform.rotation = rotation;
        } else {
            commands.entity(entity).insert((
                Transform {
                    translation,
                    rotation,
                    ..default()
                },
                GlobalTransform::default(),
            ));
        }
    }
}

/// Temporary diagnostic showing the latest authoritative position
/// received from the server.
pub(super) fn log_network_transform(
    players: Query<(Entity, &NetworkPlayer, &NetworkTransform)>,
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(0.5, TimerMode::Repeating));

    timer.tick(time.delta());

    if !timer.just_finished() {
        return;
    }

    for (entity, player, network_transform) in &players {
        info!(
            "CLIENT AUTHORITATIVE POSITION: entity={entity:?}, \
             owner={:?}, position={:?}",
            player.0,
            network_transform.translation(),
        );
    }
}

/// Adds the local visual components to the replicated player entity.
///
/// The server owns movement and position. The client only adds rendering.
// pub(super) fn add_player_visual(
//     mut commands: Commands,
//     players: Query<Entity, Added<Controlled>>,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<StandardMaterial>>,
// ) {
//     for entity in &players {
//         commands.entity(entity).insert((
//             //Mesh3d(meshes.add(Capsule3d::new(0.5, 1.0))),
//             Mesh3d(meshes.add(Cuboid::new(0.8, 1.8, 1.2))),
//             MeshMaterial3d(materials.add(StandardMaterial {
//                 base_color: Color::srgb(0.1, 0.25, 0.8),
//                 ..default()
//             })),
//             Name::new("Network Player"),
//         ));

//         info!("CLIENT: added visual to controlled player {entity:?}");
//     }
// }
pub(super) fn add_player_visual(
    mut commands: Commands,
    players: Query<
        (
            Entity,
            &NetworkPlayer,
            Has<Controlled>,
        ),
        Added<NetworkPlayer>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, network_player, is_controlled) in &players {
        let color = if is_controlled {
            // Local player.
            Color::srgb(0.1, 0.25, 0.8)
        } else {
            // Remote player.
            Color::srgb(0.8, 0.15, 0.15)
        };

        commands.entity(entity).insert((
            Mesh3d(meshes.add(Cuboid::new(0.8, 1.8, 1.2))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                ..default()
            })),
            Name::new(format!(
                "Network Player {:?}",
                network_player.0
            )),
        ));

        info!(
            "CLIENT: added visual to player {entity:?}, \
             owner={:?}, controlled={is_controlled}",
            network_player.0
        );
    }
}