use bevy::prelude::*;

use lightyear::prelude::input::native::{ActionState, InputMarker};

use crate::{client::camera::CameraLook, shared::PlayerInput};

/// The latest movement input collected from the local player.
///
/// This is a temporary staging area. `buffer_player_input` copies
/// the value into Lightyear's ActionState for transmission to the
/// authoritative server.
#[derive(Resource, Debug, Default)]
pub struct PendingPlayerInput(pub PlayerInput);

/// Reads local movement controls each frame and builds PlayerInput.
pub fn collect_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    camera_look: Res<CameraLook>,
    mut pending_input: ResMut<PendingPlayerInput>,
) {
    let mut movement = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        movement.y += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyS) {
        movement.y -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyA) {
        movement.x -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyD) {
        movement.x += 1.0;
    }

    pending_input.0 = PlayerInput {
        movement: movement.normalize_or_zero(),

        jump: keyboard.just_pressed(KeyCode::Space),

        // Toggle persistent melee auto-attack on key 1.
        melee_toggle: keyboard.just_pressed(KeyCode::Digit1),

        // The server uses camera yaw as the player's
        // authoritative facing direction.
        yaw: camera_look.yaw,
    };
}

/// Copies the latest local movement input into Lightyear's
/// ActionState.
///
/// Lightyear buffers and transmits this input to the authoritative
/// server on the networking tick.
pub fn buffer_player_input(
    mut pending_input: ResMut<PendingPlayerInput>,

    mut input_entities: Query<&mut ActionState<PlayerInput>, With<InputMarker<PlayerInput>>>,
) {
    let mut input_was_written = false;

    for mut action_state in &mut input_entities {
        action_state.0 = pending_input.0.clone();

        input_was_written = true;
    }

    // These are one-shot inputs.
    //
    // Once they have been written into Lightyear's input buffer,
    // consume them so another FixedPreUpdate tick cannot resend
    // the same physical key press.
    if input_was_written {
        pending_input.0.jump = false;
        pending_input.0.melee_toggle = false;
    }
}
