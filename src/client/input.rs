use bevy::prelude::*;

use lightyear::prelude::input::native::{ActionState, InputMarker};

use crate::{
    client::{
        camera::CameraLook,
        hud::action_bar::{ActionBarSlot, ActionBarSlotAbility},
    },
    shared::PlayerInput,
};

/// The latest movement input collected from the local player.
///
/// This is a temporary staging area. `buffer_player_input` copies
/// the value into Lightyear's ActionState for transmission to the
/// authoritative server.
#[derive(Resource, Debug, Default)]
pub struct PendingPlayerInput(pub PlayerInput);

use super::ability_input::queue_ability;

/// Reads local movement controls each frame and builds PlayerInput.
pub fn collect_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    camera_look: Res<CameraLook>,

    action_bar: Query<(&ActionBarSlot, &ActionBarSlotAbility)>,

    mut pending_input: ResMut<PendingPlayerInput>,
) {
    let mut movement = Vec2::ZERO;

    let pressed_slot = pressed_action_bar_slot(&keyboard);

    let ability = pressed_slot.and_then(|pressed_index| {
        action_bar
            .iter()
            .find(|(slot, _)| slot.index == pressed_index)
            .and_then(|(_, assignment)| assignment.ability)
    });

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

    // Continuous input can be updated every render frame.
    pending_input.0.movement = movement.normalize_or_zero();
    pending_input.0.yaw = camera_look.yaw;

    // One-shot inputs are latched until FixedPreUpdate successfully
    // writes them into Lightyear's input buffer.
    if keyboard.just_pressed(KeyCode::Space) {
        pending_input.0.jump = true;
    }

    if let Some(ability) = ability {
        queue_ability(&mut pending_input, ability);
    }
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
        if let Some(ability) = pending_input.0.ability {
            info!("CLIENT BUFFER: sending ability {:?}", ability);
        }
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
        pending_input.0.ability = None;
    }
}

fn pressed_action_bar_slot(keyboard: &ButtonInput<KeyCode>) -> Option<usize> {
    if keyboard.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if keyboard.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else if keyboard.just_pressed(KeyCode::Digit5) {
        Some(4)
    } else if keyboard.just_pressed(KeyCode::Digit6) {
        Some(5)
    } else if keyboard.just_pressed(KeyCode::Digit7) {
        Some(6)
    } else if keyboard.just_pressed(KeyCode::Digit8) {
        Some(7)
    } else if keyboard.just_pressed(KeyCode::Digit9) {
        Some(8)
    } else if keyboard.just_pressed(KeyCode::Digit0) {
        Some(9)
    } else {
        None
    }
}
