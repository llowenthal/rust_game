use super::world::Ground;
use avian3d::prelude::*;
use bevy::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, move_player);
    }
}

#[derive(Component)]
pub struct Player;

const PLAYER_SPEED: f32 = 5.0;
const JUMP_SPEED: f32 = 7.0;

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub maximum: f32,
}

impl Health {
    pub fn new(maximum: f32) -> Self {
        Self {
            current: maximum,
            maximum,
        }
    }

    pub fn percentage(&self) -> f32 {
        if self.maximum <= 0.0 {
            return 0.0;
        }

        (self.current / self.maximum).clamp(0.0, 1.0)
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player,
        Health::new(100.0),
        RigidBody::Dynamic,
        Collider::capsule(0.5, 2.0),
        CollidingEntities::default(),
        LockedAxes::new().lock_rotation_x().lock_rotation_z(),
        Mesh3d(meshes.add(Capsule3d::new(0.5, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.4, 0.9),
            ..default()
        })),
        Transform::from_xyz(0.0, 15.0, 0.0),
        Name::new("Player"),
    ));
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    camera_query: Query<&Transform, (With<Camera3d>, Without<Player>)>,
    ground_query: Query<(), With<Ground>>,
    mut player_query: Query<(&mut LinearVelocity, &CollidingEntities), With<Player>>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let Ok((mut velocity, colliding_entities)) = player_query.single_mut() else {
        return;
    };

    let mut input = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        input.y += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyS) {
        input.y -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyA) {
        input.x -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyD) {
        input.x += 1.0;
    }

    if input != Vec2::ZERO {
        input = input.normalize();

        let mut forward = camera_transform.forward().as_vec3();
        forward.y = 0.0;
        forward = forward.normalize();

        let mut right = camera_transform.right().as_vec3();
        right.y = 0.0;
        right = right.normalize();

        let movement_direction = (forward * input.y + right * input.x).normalize();

        velocity.x = movement_direction.x * PLAYER_SPEED;
        velocity.z = movement_direction.z * PLAYER_SPEED;
    } else {
        velocity.x = 0.0;
        velocity.z = 0.0;
    }

    // let is_grounded = colliding_entities
    //     .iter()
    //     .any(|entity| ground_query.contains(*entity));

    let is_grounded = !colliding_entities.is_empty();

    if keyboard.just_pressed(KeyCode::Space) && is_grounded {
        velocity.y = JUMP_SPEED;
    }
}
