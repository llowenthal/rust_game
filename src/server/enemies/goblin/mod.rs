use avian3d::prelude::*;
use bevy::prelude::*;

use lightyear::prelude::{InterpolationTarget, NetworkTarget, Replicate};

use crate::{
    plugins::{Combatant, Enemy, Goblin, Health},
    shared::{
        ActorProfile, CurrentTarget, EnemyKind, EnemyProfile, NetworkTransform, TargetableId,
    },
};

/// Temporary fixed ID for our first goblin.
///
/// Later we should replace this with a server-side allocator so
/// every enemy receives a unique TargetableId automatically.
const GOBLIN_TARGETABLE_ID: u64 = 10_001;

/// Spawns the first authoritative goblin.
///
/// The server owns:
/// - health
/// - physics
/// - targeting state
/// - position
///
/// Clients only receive and render the replicated entity.
pub(crate) fn spawn_goblin(mut commands: Commands) {
    let initial_transform = Transform::from_xyz(6.0, 3.0, 15.0);

    let goblin_entity = commands
        .spawn((
            Combatant,
            Enemy,
            Goblin,
            ActorProfile {
                display_name: "Goblin".to_string(),
            },
            EnemyProfile {
                kind: EnemyKind::Goblin,
            },
            TargetableId(GOBLIN_TARGETABLE_ID),
            CurrentTarget::default(),
            Health::new(100.0),
            initial_transform,
            GlobalTransform::default(),
            NetworkTransform::from_transform(&initial_transform),
            Name::new("Goblin"),
        ))
        .id();

    // -----------------------------------------------------
    // Server-authoritative physics
    // -----------------------------------------------------

    commands.entity(goblin_entity).insert((
        RigidBody::Dynamic,
        SleepingDisabled,
        Collider::capsule(0.5, 1.0),
        LinearVelocity::ZERO,
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
    ));

    // -----------------------------------------------------
    // Networking
    // -----------------------------------------------------

    commands.entity(goblin_entity).insert((
        Replicate::to_clients(NetworkTarget::All),
        InterpolationTarget::to_clients(NetworkTarget::All),
    ));

    info!(
        "SERVER: spawned goblin \
         entity={goblin_entity:?}, \
         targetable_id={GOBLIN_TARGETABLE_ID}"
    );
}
