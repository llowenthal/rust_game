use avian3d::prelude::*;
use bevy::prelude::*;

use super::components::Player;

const JUMP_SPEED: f32 = 7.0;

pub(super) fn jump_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut LinearVelocity, &CollidingEntities), With<Player>>,
) {
    let Ok((mut velocity, colliding_entities)) = player_query.single_mut() else {
        return;
    };

    let is_grounded = !colliding_entities.is_empty();

    if keyboard.just_pressed(KeyCode::Space) && is_grounded {
        velocity.y = JUMP_SPEED;
    }
}
