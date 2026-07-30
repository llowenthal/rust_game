use avian3d::prelude::*;
use bevy::prelude::*;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_enemy);
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct EnemyHealth {
    pub current: f32,
    pub maximum: f32,
}

impl EnemyHealth {
    pub fn new(maximum: f32) -> Self {
        Self {
            current: maximum,
            maximum,
        }
    }
}

fn spawn_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Enemy,
        EnemyHealth::new(100.0),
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
