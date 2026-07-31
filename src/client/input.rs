// src/client/input.rs

use bevy::prelude::*;

use lightyear::prelude::input::native::{ActionState, InputMarker};

use crate::shared::PlayerInput;

use crate::client::camera::CameraLook;

/// The latest input collected from the local player.
///
/// This is only a temporary staging area. A later system will
/// read this resource and send it to Lightyear.
#[derive(Resource, Debug, Default)]
pub struct PendingPlayerInput(pub PlayerInput);

/// Read the keyboard each frame and build a PlayerInput.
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

        // Send the camera's horizontal direction to the server.
        yaw: camera_look.yaw,
    };
}

/// Temporary debugging system.
///
/// Prints the collected input every half-second so we can verify
/// that keyboard input is being collected correctly.
pub fn log_player_input(
    input: Res<PendingPlayerInput>,
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(0.5, TimerMode::Repeating));

    timer.tick(time.delta());

    if timer.just_finished() {
        info!("Collected player input: {:?}", input.0);
    }
}

/// Copies the most recently collected keyboard input into Lightyear's
/// ActionState component.
///
/// Lightyear buffers this value for the current fixed-network tick and
/// handles transmitting it to the server.
pub fn buffer_player_input(
    pending_input: Res<PendingPlayerInput>,
    mut input_entities: Query<&mut ActionState<PlayerInput>, With<InputMarker<PlayerInput>>>,
) {
    for mut action_state in &mut input_entities {
        action_state.0 = pending_input.0.clone();
    }
}
