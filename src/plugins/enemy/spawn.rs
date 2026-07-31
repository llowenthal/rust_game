use avian3d::prelude::*;
use bevy::prelude::*;

// use super::components::{Enemy, EnemyHealth};

pub(super) fn spawn_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        // Enemy,
        // EnemyHealth::new(100.0),
        Mesh3d(meshes.add(Capsule3d::new(0.5, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.8, 0.1, 0.1),
            ..default()
        })),
        Transform::from_xyz(6.0, 3.0, 15.0),
        RigidBody::Dynamic,
        Collider::capsule(0.5, 1.0),
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
        CollidingEntities::default(),
        Name::new("Enemy"),
    ));
}
