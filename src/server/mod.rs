use avian3d::prelude::*;
use bevy::{
    gltf::{GltfAssetLabel, GltfPlugin},
    log::LogPlugin,
    mesh::MeshPlugin,
    prelude::*,
    state::app::StatesPlugin,
    world_serialization::WorldSerializationPlugin,
};

use bevy::asset::{AssetApp, AssetPlugin};

use lightyear::prelude::{
    Connected, ControlledBy, Disconnected, LinkOf, LocalAddr, NetworkTarget, PeerAddr, RemoteId,
    Replicate, ReplicationMetadata, ReplicationSender,
    input::native::ActionState,
    server::{ClientOf, NetcodeConfig, NetcodeServer, Server, ServerPlugins, ServerUdpIo, Start},
};

use crate::plugins::{Player, PlayerOwner};

use crate::shared::{
    NetworkPlayer, NetworkTransform, PlayerInput, ProtocolPlugin, SharedPlugin,
    network::{PRIVATE_KEY, PROTOCOL_ID, server_bind_addr, tick_duration},
};

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ProtocolPlugin);

        // Tell Lightyear how often to send replication updates.
        app.insert_resource(ReplicationMetadata::new(tick_duration()));

        app.add_systems(Startup, (start_server, spawn_server_arena));

        app.add_observer(enable_replication_for_client);

        app.add_observer(spawn_player_for_client);

        app.add_systems(
            Update,
            (
                log_server_connections,
                log_replicated_server_players,
                log_server_disconnections,
                log_server_player_positions,
            ),
        );

        app.add_systems(
            FixedUpdate,
            (
                verify_received_player_input,
                apply_player_input.after(verify_received_player_input),
            ),
        );
    }
}

pub fn run() {
    let mut app = App::new();

    app.add_plugins(MinimalPlugins)
        // Required because Avian's mesh-collider cache reads
        // AssetEvent<Mesh> even on this headless server.
        .add_plugins(AssetPlugin::default())
        .add_plugins(WorldSerializationPlugin)
        .add_plugins(MeshPlugin)
        .init_asset::<Image>()
        .add_plugins(GltfPlugin::default())
        .add_plugins(StatesPlugin)
        .add_plugins(LogPlugin::default())
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(ServerPlugins {
            tick_duration: tick_duration(),
        })
        .add_plugins(SharedPlugin)
        .add_plugins(ServerPlugin);

    app.run();
}

fn start_server(mut commands: Commands) {
    let server_addr = server_bind_addr();

    let netcode_config = NetcodeConfig::default()
        .with_protocol_id(PROTOCOL_ID)
        .with_key(PRIVATE_KEY)
        // TEMPORARY NETWORKING DEBUG CHANGE:
        // This belongs in the NetcodeConfig chain in start_server().
        // The default timeout is 3 seconds; 10 seconds gives us more
        // room while diagnosing connection maintenance.
        .with_client_timeout_secs(10);

    let server_entity = commands
        .spawn((
            Server::default(),
            ServerUdpIo::default(),
            NetcodeServer::new(netcode_config),
            LocalAddr(server_addr),
        ))
        .id();

    // Start the complete Lightyear server lifecycle.
    //
    // Unlike LinkStart, Start initializes the server endpoint and starts
    // its configured transport links and replication infrastructure.
    commands.trigger(Start {
        entity: server_entity,
    });

    info!("Starting Lightyear Netcode server on {server_addr}");
}

fn log_server_connections(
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
             remote={remote_id:?}, \
             address={address:?}, \
             client_of={is_client_of}, \
             replication_sender={has_replication_sender}"
        );
    }
}

fn log_server_disconnections(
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

/// Enables server-to-client replication for a newly created
/// Lightyear connection entity.
fn enable_replication_for_client(trigger: On<Add, LinkOf>, mut commands: Commands) {
    let connection_entity = trigger.entity;

    commands.entity(connection_entity).insert(ReplicationSender);

    info!(
        "SERVER: enabled replication for connection \
         entity={connection_entity:?}"
    );
}

fn spawn_player_for_client(
    trigger: On<Add, Connected>,
    clients: Query<&RemoteId, With<ClientOf>>,
    mut commands: Commands,
) {
    let connection_entity = trigger.entity;

    let Ok(remote_id) = clients.get(connection_entity) else {
        return;
    };

    let initial_transform = Transform::from_xyz(0.0, 15.0, 0.0);

    let player_entity = commands
        .spawn((
            Player,
            NetworkPlayer(remote_id.0),
            PlayerOwner(remote_id.0),
            initial_transform,
            GlobalTransform::default(),
            // Serializable position replicated to the client.
            NetworkTransform::from_transform(&initial_transform),
            // Server-authoritative physics.
            RigidBody::Dynamic,
            Collider::capsule(0.5, 1.0),
            LinearVelocity::ZERO,
            ShapeCaster::new(
                // Small sphere placed near the capsule's feet.
                Collider::sphere(0.4),
                // Local offset from the player's center toward its feet.
                Vec3::new(0.0, -1.0, 0.0),
                Quat::IDENTITY,
                // Cast straight downward.
                Dir3::NEG_Y,
            )
            .with_max_distance(0.25)
            .with_max_hits(1),
            LockedAxes::new().lock_rotation_x().lock_rotation_z(),
            Replicate::to_clients(NetworkTarget::All),
            ControlledBy {
                owner: connection_entity,
                lifetime: Default::default(),
            },
        ))
        .id();

    info!(
        "SERVER: spawned player {player_entity:?} for client {:?} \
         using connection entity {connection_entity:?}",
        remote_id.0
    );
}

fn log_server_player_positions(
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
            owner.0, transform.translation
        );
    }
}

/// Verifies that Lightyear is delivering client input to the
/// authoritative server-side player entity.
fn verify_received_player_input(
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
            "SERVER INPUT: entity={entity:?}, owner={:?}, input={:?}",
            owner.0, action_state.0,
        );
    }
}

fn log_replicated_server_players(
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

const SERVER_PLAYER_SPEED: f32 = 6.0;
const SERVER_JUMP_SPEED: f32 = 7.0;

// fn apply_player_input(
//     mut players: Query<
//         (
//             &ActionState<PlayerInput>,
//             &mut Transform,
//             &mut LinearVelocity,
//             &mut NetworkTransform,
//             &CollidingEntities,
//             &PlayerOwner,
//         ),
//         With<Player>,
//     >,
// ) {
//     for (
//         action_state,
//         mut transform,
//         mut velocity,
//         mut network_transform,
//         colliding_entities,
//         owner,
//     ) in &mut players
//     {
//         let input = &action_state.0;

//         let yaw_rotation = Quat::from_rotation_y(input.yaw);
//         transform.rotation = yaw_rotation;

//         let local_movement = Vec3::new(input.movement.x, 0.0, -input.movement.y);

//         let movement_direction = yaw_rotation * local_movement;

//         if movement_direction == Vec3::ZERO {
//             velocity.x = 0.0;
//             velocity.z = 0.0;
//         } else {
//             let movement_direction = movement_direction.normalize_or_zero();

//             velocity.x = movement_direction.x * SERVER_PLAYER_SPEED;

//             velocity.z = movement_direction.z * SERVER_PLAYER_SPEED;
//         }

//         // Temporary grounded check:
//         // This works while the floor is the only collider the player
//         // can touch. Later, replace it with a downward shape cast.
//         let is_grounded = !colliding_entities.is_empty();

//         // The server authoritatively decides whether the jump is valid.
//         if input.jump && is_grounded {
//             velocity.y = SERVER_JUMP_SPEED;

//             info!(
//                 "SERVER JUMP: owner={:?}, velocity_y={}",
//                 owner.0, velocity.y,
//             );
//         }

//         // Avian updates Transform from LinearVelocity and gravity.
//         // Copy the latest authoritative Transform into the replicated
//         // network component.
//         network_transform.translation = transform.translation.to_array();

//         network_transform.rotation = transform.rotation.to_array();

//         trace!(
//             "SERVER PHYSICS: owner={:?}, position={:?}, \
//              velocity={:?}, grounded={is_grounded}",
//             owner.0, transform.translation, *velocity,
//         );
//     }
// }

fn spawn_server_arena(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/ko-pvp-stage_003.glb")),
        ),
        // The server owns collision for the arena.
        RigidBody::Static,
        // Generate trimesh colliders for mesh descendants after
        // the GLB scene has finished loading.
        ColliderConstructorHierarchy::new(ColliderConstructor::TrimeshFromMesh),
        // Must match the client environment transform exactly.
        Transform {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(50.0),
        },
        GlobalTransform::default(),
        Name::new("Server Arena Collision"),
    ));

    info!("SERVER: requested arena GLB collision scene");
}

fn apply_player_input(
    mut players: Query<
        (
            &ActionState<PlayerInput>,
            &mut Transform,
            &mut LinearVelocity,
            &mut NetworkTransform,
            &ShapeHits,
            &PlayerOwner,
        ),
        With<Player>,
    >,
) {
    for (action_state, mut transform, mut velocity, mut network_transform, ground_hits, owner) in
        &mut players
    {
        let input = &action_state.0;

        let yaw_rotation = Quat::from_rotation_y(input.yaw);
        transform.rotation = yaw_rotation;

        let local_movement = Vec3::new(input.movement.x, 0.0, -input.movement.y);

        let movement_direction = yaw_rotation * local_movement;

        if movement_direction == Vec3::ZERO {
            velocity.x = 0.0;
            velocity.z = 0.0;
        } else {
            let movement_direction = movement_direction.normalize_or_zero();

            velocity.x = movement_direction.x * SERVER_PLAYER_SPEED;

            velocity.z = movement_direction.z * SERVER_PLAYER_SPEED;
        }

        // The downward shape cast only checks directly below the player.
        let is_grounded = !ground_hits.is_empty();

        if input.jump && is_grounded {
            velocity.y = SERVER_JUMP_SPEED;

            info!(
                "SERVER JUMP: owner={:?}, velocity_y={}",
                owner.0, velocity.y,
            );
        }

        network_transform.translation = transform.translation.to_array();

        network_transform.rotation = transform.rotation.to_array();

        trace!(
            "SERVER PHYSICS: owner={:?}, position={:?}, \
             velocity={:?}, grounded={is_grounded}",
            owner.0, transform.translation, *velocity,
        );
    }
}
