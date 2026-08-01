use avian3d::prelude::*;
use bevy::prelude::*;

use lightyear::prelude::{
    Connected, ControlledBy, InterpolationTarget, NetworkTarget, RemoteId, Replicate,
    input::native::ActionState, server::ClientOf,
};

use crate::{
    plugins::{Player, PlayerOwner},
    shared::{NetworkPlayer, NetworkTransform, PlayerInput, apply_player_movement},
};

/// Spawns an authoritative physics player when a client connects.
pub(super) fn spawn_player_for_client(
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
            // Serializable authoritative movement state.
            NetworkTransform::from_transform(&initial_transform),
            // Server-authoritative physics.
            RigidBody::Dynamic,
            SleepingDisabled,
            Collider::capsule(0.5, 1.0),
            LinearVelocity::ZERO,
            // Ground detection.
            ShapeCaster::new(
                Collider::sphere(0.4),
                Vec3::new(0.0, -1.0, 0.0),
                Quat::IDENTITY,
                Dir3::NEG_Y,
            )
            .with_max_distance(0.25)
            .with_max_hits(1),
            LockedAxes::new().lock_rotation_x().lock_rotation_z(),
            // Replicate the authoritative entity to every client.
            Replicate::to_clients(NetworkTarget::All),
            // Every client renders an interpolated copy.
            InterpolationTarget::to_clients(NetworkTarget::All),
            // Route this client's PlayerInput to this server entity.
            ControlledBy {
                owner: connection_entity,
                lifetime: Default::default(),
            },
        ))
        .id();

    info!(
        "SERVER: spawned player {player_entity:?} \
         for client {:?} using connection entity \
         {connection_entity:?}",
        remote_id.0,
    );
}

/// Applies authoritative player movement, rotation, and jumping.
pub(super) fn apply_player_input(
    mut players: Query<
        (
            &ActionState<PlayerInput>,
            &mut Rotation,
            &mut LinearVelocity,
            &ShapeHits,
            &PlayerOwner,
        ),
        With<Player>,
    >,
) {
    for (action_state, mut rotation, mut velocity, ground_hits, owner) in &mut players {
        let input = &action_state.0;

        let is_grounded = apply_player_movement(input, &mut rotation, &mut velocity, ground_hits);

        if input.jump && is_grounded {
            info!(
                "SERVER JUMP: owner={:?}, velocity_y={}",
                owner.0, velocity.y,
            );
        }

        trace!(
            "SERVER PHYSICS: owner={:?}, \
             velocity={:?}, grounded={is_grounded}",
            owner.0, *velocity,
        );
    }
}

/// Copies the completed authoritative Bevy Transform into the
/// serializable component replicated to clients.
///
/// This remains separate from apply_player_input because Avian updates
/// Transform during the physics simulation.
pub(super) fn sync_network_transforms(
    mut players: Query<(&Transform, &mut NetworkTransform), With<Player>>,
) {
    for (transform, mut network_transform) in &mut players {
        network_transform.translation = transform.translation.to_array();

        network_transform.rotation = transform.rotation.to_array();
    }
}
