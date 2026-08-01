use avian3d::prelude::{LinearVelocity, Rotation, ShapeHits};
use bevy::prelude::*;

use super::PlayerInput;

pub const PLAYER_SPEED: f32 = 6.0;
pub const JUMP_SPEED: f32 = 7.0;

/// Applies player intent to shared Avian physics state.
///
/// Both the authoritative server and predicted client run this exact code.
pub fn apply_player_movement(
    input: &PlayerInput,
    rotation: &mut Rotation,
    velocity: &mut LinearVelocity,
    ground_hits: &ShapeHits,
) -> bool {
    let yaw_rotation = Quat::from_rotation_y(input.yaw);

    // Update the Avian component that Lightyear actually predicts.
    rotation.0 = yaw_rotation;

    let local_movement = Vec3::new(input.movement.x, 0.0, -input.movement.y);

    let movement_direction = yaw_rotation * local_movement;

    if movement_direction == Vec3::ZERO {
        velocity.x = 0.0;
        velocity.z = 0.0;
    } else {
        let movement_direction = movement_direction.normalize_or_zero();

        velocity.x = movement_direction.x * PLAYER_SPEED;
        velocity.z = movement_direction.z * PLAYER_SPEED;
    }

    let is_grounded = !ground_hits.is_empty();

    if input.jump && is_grounded {
        velocity.y = JUMP_SPEED;
    }

    is_grounded
}
