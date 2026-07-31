use avian3d::prelude::*;
use bevy::prelude::*;

use super::components::Player;

const PLAYER_SPEED: f32 = 6.0;

pub(super) fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    camera_query: Query<&Transform, (With<Camera3d>, Without<Player>)>,
    mut player_query: Query<&mut LinearVelocity, With<Player>>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let Ok(mut velocity) = player_query.single_mut() else {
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

    if input == Vec2::ZERO {
        velocity.x = 0.0;
        velocity.z = 0.0;
        return;
    }

    let input = input.normalize();

    let mut forward = camera_transform.forward().as_vec3();
    forward.y = 0.0;

    let mut right = camera_transform.right().as_vec3();
    right.y = 0.0;

    if forward.length_squared() == 0.0 || right.length_squared() == 0.0 {
        return;
    }

    forward = forward.normalize();
    right = right.normalize();

    let movement_direction = forward * input.y + right * input.x;

    if movement_direction.length_squared() == 0.0 {
        return;
    }

    let movement_direction = movement_direction.normalize();

    velocity.x = movement_direction.x * PLAYER_SPEED;
    velocity.z = movement_direction.z * PLAYER_SPEED;
}
