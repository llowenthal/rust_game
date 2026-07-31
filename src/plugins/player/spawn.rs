use avian3d::prelude::*;
use bevy::prelude::*;

use super::components::{Health, Player};

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player,
        Health::new(100.0),
        Mesh3d(meshes.add(Capsule3d::new(0.5, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 0.25, 0.8),
            ..default()
        })),
        Transform::from_xyz(0.0, 15.0, 0.0),
        RigidBody::Dynamic,
        Collider::capsule(0.5, 1.0),
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
        CollidingEntities::default(),
        Name::new("Player"),
    ));
}
