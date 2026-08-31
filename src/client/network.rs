use std::net::{Ipv4Addr, SocketAddr};

use bevy::prelude::*;

use lightyear::prelude::{
    Authentication, Connect, Connected, Controlled, Disconnected, Interpolated, LinkStart,
    LocalAddr, MessageSender, Remote, RemoteId, ReplicationReceiver, UdpIo,
    client::{Client, NetcodeClient, NetcodeConfig},
    input::native::InputMarker,
};

use crate::{
    client::{camera::LocalPlayer, connect_screen::ClientProfile},
    shared::{
        ActorProfile, NetworkPlayer, NetworkTransform, PlayerClass, PlayerProfile,
        PlayerProfileChannel, PlayerProfileRequest,
        network::{PRIVATE_KEY, PROTOCOL_ID, tick_duration},
        protocol::PlayerInput,
    },
};

/// Stores the visual interpolation state for a replicated player.
///
/// Each newly received authoritative NetworkTransform becomes the next
/// interpolation target.
#[derive(Component, Debug)]
pub struct RemoteTransformInterpolation {
    pub start_translation: Vec3,
    pub target_translation: Vec3,

    pub start_rotation: Quat,
    pub target_rotation: Quat,

    pub elapsed: f32,
    pub duration: f32,
}

/// Duration used to blend between authoritative server updates.
///
/// Two network ticks gives the interpolation a small buffer while
/// avoiding the excessive delay of the previous fixed 100 ms value.
fn interpolation_duration() -> f32 {
    tick_duration().as_secs_f32() * 2.0
}

fn development_client_id() -> u64 {
    std::env::var("CLIENT_ID")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1)
}

/// Creates and starts a Lightyear client connection.
///
/// The server address comes from the connection screen rather than
/// being hard-coded in the shared network configuration.
pub(super) fn start_client(commands: &mut Commands, server_addr: SocketAddr) -> Entity {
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
            Client::default(),
            netcode_client,
            UdpIo::default(),
            LocalAddr(local_addr),
            ReplicationReceiver,
            Name::new("Network Client"),
        ))
        .id();

    // Start the UDP transport.
    commands.trigger(LinkStart {
        entity: client_entity,
    });

    // Begin the Netcode authentication handshake.
    commands.trigger(Connect {
        entity: client_entity,
    });

    info!(
        "Connecting Lightyear client {} to {}",
        client_id, server_addr,
    );

    client_entity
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
        info!(
            "CLIENT DISCONNECTED: entity={entity:?}, \
             reason={reason:?}"
        );
    }
}

/// Logs when the locally owned replicated player receives Lightyear's
/// Controlled marker.
pub(super) fn log_controlled_player(controlled_players: Query<Entity, Added<Controlled>>) {
    for entity in &controlled_players {
        info!(
            "CLIENT: received controlled player \
             entity={entity:?}"
        );
    }
}

/// Adds input routing and the client-only LocalPlayer marker to the
/// replicated player owned by this client.
///
/// InputMarker lets Lightyear buffer and send PlayerInput.
/// LocalPlayer lets camera and UI systems reliably identify this
/// client's player.
pub(super) fn prepare_controlled_player_input(
    controlled_players: Query<Entity, Added<Controlled>>,
    mut commands: Commands,
) {
    for entity in &controlled_players {
        commands
            .entity(entity)
            .insert((InputMarker::<PlayerInput>::default(), LocalPlayer));

        info!(
            "CLIENT: received controlled player {entity:?}; \
             added InputMarker<PlayerInput> and LocalPlayer"
        );
    }
}

/// Confirms that a server player entity has been replicated to this client.
pub(super) fn log_replicated_player_spawn(
    players: Query<
        (Entity, &NetworkPlayer, Has<Controlled>, Has<Interpolated>),
        Added<NetworkPlayer>,
    >,
) {
    for (entity, network_player, is_controlled, is_interpolated) in &players {
        info!(
            "CLIENT: received replicated player \
             entity={entity:?}, owner={:?}, \
             controlled={is_controlled}, \
             interpolated={is_interpolated}",
            network_player.0,
        );
    }
}

/// Logs every entity Lightyear creates through replication.
pub(super) fn log_any_remote_entity(
    remote_entities: Query<
        (
            Entity,
            Has<NetworkPlayer>,
            Has<Controlled>,
            Has<Interpolated>,
            Has<InputMarker<PlayerInput>>,
        ),
        Added<Remote>,
    >,
) {
    for (entity, network_player, controlled, interpolated, input_marker) in &remote_entities {
        info!(
            "CLIENT REMOTE ENTITY: entity={entity:?}, \
             network_player={network_player}, \
             controlled={controlled}, \
             interpolated={interpolated}, \
             input_marker={input_marker}"
        );
    }
}

/// Color comes entirely from the server-authoritative PlayerProfile:
///
/// Tank   = blue
/// Healer = green
/// DPS    = yellow
pub(super) fn add_interpolated_player_visual(
    trigger: On<Add, (NetworkPlayer, Interpolated)>,

    mut commands: Commands,

    players: Query<
        (
            &NetworkPlayer,
            Option<&ActorProfile>,
            Option<&PlayerProfile>,
        ),
        With<Interpolated>,
    >,

    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let entity = trigger.entity;

    let Ok((network_player, actor_profile, player_profile)) = players.get(entity) else {
        return;
    };

    // A profile should normally already exist because the server
    // spawns players with a temporary profile. Gray is simply a
    // safe fallback while replication catches up.
    let color = player_profile
        .map(|profile| player_class_color(profile.class))
        .unwrap_or(Color::srgb(0.40, 0.40, 0.40));

    let display_name = actor_profile
        .map(|profile| profile.display_name.as_str())
        .unwrap_or("Unknown");

    commands.entity(entity).insert((
        Mesh3d(meshes.add(Cuboid::new(0.8, 1.8, 1.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: color,
            ..default()
        })),
        Name::new(format!("{} ({:?})", display_name, network_player.0,)),
    ));

    info!(
        "CLIENT: added interpolated visual \
         entity={entity:?}, player='{}'",
        display_name,
    );
}

/// Confirms that Lightyear created an interpolated player copy.
pub(super) fn log_interpolated_player_spawn(
    trigger: On<Add, Interpolated>,
    players: Query<&NetworkPlayer>,
) {
    let entity = trigger.entity;

    let Ok(player) = players.get(entity) else {
        return;
    };

    info!(
        "CLIENT: interpolated player spawned: \
         entity={entity:?}, owner={:?}",
        player.0,
    );
}

/// Converts each newly received authoritative NetworkTransform into
/// a new visual interpolation target.
pub(super) fn update_interpolation_targets(
    mut commands: Commands,
    mut players: Query<
        (
            Entity,
            &NetworkTransform,
            Option<&Transform>,
            Option<&mut RemoteTransformInterpolation>,
        ),
        (With<Interpolated>, Changed<NetworkTransform>),
    >,
) {
    let duration = interpolation_duration();

    for (entity, network_transform, current_transform, interpolation) in &mut players {
        let target_translation = network_transform.translation();

        let target_rotation = network_transform.rotation();

        if let Some(transform) = current_transform {
            if let Some(mut interpolation) = interpolation {
                interpolation.start_translation = transform.translation;

                interpolation.target_translation = target_translation;

                interpolation.start_rotation = transform.rotation;

                interpolation.target_rotation = target_rotation;

                interpolation.elapsed = 0.0;
                interpolation.duration = duration;
            } else {
                commands
                    .entity(entity)
                    .insert(RemoteTransformInterpolation {
                        start_translation: transform.translation,

                        target_translation,

                        start_rotation: transform.rotation,

                        target_rotation,

                        elapsed: 0.0,
                        duration,
                    });
            }
        } else {
            // First authoritative transform received.
            commands.entity(entity).insert((
                Transform {
                    translation: target_translation,
                    rotation: target_rotation,
                    ..default()
                },
                GlobalTransform::default(),
                RemoteTransformInterpolation {
                    start_translation: target_translation,

                    target_translation,

                    start_rotation: target_rotation,

                    target_rotation,

                    elapsed: 0.0,
                    duration,
                },
            ));
        }
    }
}

/// Smoothly moves interpolated players toward the latest
/// authoritative server transform.
pub(super) fn interpolate_player_transforms(
    time: Res<Time>,
    mut players: Query<(&mut Transform, &mut RemoteTransformInterpolation), With<Interpolated>>,
) {
    for (mut transform, mut interpolation) in &mut players {
        interpolation.elapsed += time.delta_secs();

        let fraction = if interpolation.duration > 0.0 {
            (interpolation.elapsed / interpolation.duration).clamp(0.0, 1.0)
        } else {
            1.0
        };

        transform.translation = interpolation
            .start_translation
            .lerp(interpolation.target_translation, fraction);

        transform.rotation = interpolation
            .start_rotation
            .slerp(interpolation.target_rotation, fraction);
    }
}

/// Sends the username and class selected on the connect screen
/// to the authoritative server once the connection succeeds.
///
/// The server validates this request and stores the resulting
/// PlayerProfile on the authoritative player entity.
pub(super) fn send_player_profile_on_connect(
    profile: Res<ClientProfile>,

    mut clients: Query<&mut MessageSender<PlayerProfileRequest>, (With<Client>, Added<Connected>)>,
) {
    for mut sender in &mut clients {
        let request = PlayerProfileRequest {
            username: profile.username.clone(),
            class: profile.class,
        };

        sender.send::<PlayerProfileChannel>(request);

        info!(
            "PROFILE: submitted username='{}', class={}",
            profile.username,
            profile.class.label(),
        );
    }
}

fn player_class_color(class: PlayerClass) -> Color {
    match class {
        PlayerClass::Templar => Color::srgb(0.85, 0.75, 0.25),

        // Placeholder colors for future classes.
        PlayerClass::Theurgist => Color::srgb(0.45, 0.60, 0.95),
        PlayerClass::Cleric => Color::srgb(0.95, 0.95, 0.85),
        PlayerClass::Inquisitor => Color::srgb(0.65, 0.25, 0.25),
        PlayerClass::Prophet => Color::srgb(0.55, 0.80, 0.65),
        PlayerClass::Exorcist => Color::srgb(0.55, 0.40, 0.70),
        PlayerClass::Pilgrim => Color::srgb(0.65, 0.55, 0.40),
    }
}

/// Updates an existing player's visual whenever the server changes
/// its authoritative PlayerProfile.
///
/// This handles the transition from the temporary spawn profile to
/// the username/class submitted by the client.
pub(super) fn update_player_profile_visuals(
    players: Query<
        (&PlayerProfile, &MeshMaterial3d<StandardMaterial>),
        (With<Interpolated>, Changed<PlayerProfile>),
    >,

    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (profile, material_handle) in &players {
        let Some(mut material) = materials.get_mut(&material_handle.0) else {
            continue;
        };

        material.base_color = player_class_color(profile.class);

        info!(
            "CLIENT: updated player visual: class={}",
            profile.class.label(),
        );
    }
}
