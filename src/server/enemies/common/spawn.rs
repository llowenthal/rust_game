use avian3d::prelude::*;
use bevy::prelude::*;

use lightyear::prelude::{InterpolationTarget, NetworkTarget, Replicate};

use crate::{
    plugins::{Combatant, Enemy, Health},
    server::{combat::ThreatTable, target_ids::TargetableIdAllocator},
    shared::{ActorProfile, CurrentTarget, EnemyKind, EnemyProfile, NetworkTransform},
};

/// Generic configuration for a normal server-authoritative enemy.
///
/// Individual enemy types provide these values while this module
/// handles shared combat, physics, targeting, and networking setup.
pub(crate) struct EnemySpawnConfig {
    pub display_name: String,
    pub kind: EnemyKind,

    pub maximum_health: f32,

    pub position: Vec3,

    pub collider_radius: f32,
    pub collider_height: f32,
}

/// Creates the shared base entity used by normal enemies.
///
/// Enemy-specific modules should call this and then add their own
/// marker components, AI settings, abilities, etc.
pub(crate) fn spawn_enemy(
    commands: &mut Commands,
    target_ids: &mut TargetableIdAllocator,
    config: EnemySpawnConfig,
) -> Entity {
    let targetable_id = target_ids.allocate();

    let initial_transform = Transform::from_translation(config.position);

    let enemy_entity = commands
        .spawn((
            // Shared gameplay identity.
            Combatant,
            Enemy,
            // Generic actor information.
            ActorProfile {
                display_name: config.display_name.clone(),
            },
            EnemyProfile { kind: config.kind },
            // Shared targeting/combat state.
            targetable_id,
            CurrentTarget::default(),
            Health::new(config.maximum_health),
            ThreatTable::default(),
            // Authoritative transform state.
            initial_transform,
            GlobalTransform::default(),
            NetworkTransform::from_transform(&initial_transform),
            Name::new(config.display_name.clone()),
        ))
        .id();

    // -----------------------------------------------------
    // Physics
    // -----------------------------------------------------

    commands.entity(enemy_entity).insert((
        RigidBody::Dynamic,
        SleepingDisabled,
        Collider::capsule(config.collider_radius, config.collider_height),
        LinearVelocity::ZERO,
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
    ));

    // -----------------------------------------------------
    // Networking
    // -----------------------------------------------------

    commands.entity(enemy_entity).insert((
        Replicate::to_clients(NetworkTarget::All),
        InterpolationTarget::to_clients(NetworkTarget::All),
    ));

    info!(
        "SERVER: spawned enemy \
         entity={enemy_entity:?}, \
         name='{}', \
         kind={:?}, \
         targetable_id={:?}, \
         position={:?}",
        config.display_name, config.kind, targetable_id, config.position,
    );

    enemy_entity
}
