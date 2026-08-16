use bevy::prelude::*;

use crate::{plugins::AbilityId, shared::PlayerInput};

use super::input::PendingPlayerInput;

/// Queue a one-shot ability activation.
///
/// Multiple UI systems may request abilities. The newest request
/// simply replaces any earlier request during the current frame.
///
/// The request is consumed by buffer_player_input().
pub(crate) fn queue_ability(pending_input: &mut ResMut<PendingPlayerInput>, ability: AbilityId) {
    info!("CLIENT ABILITY: queued {:?}", ability);

    pending_input.0.ability = Some(ability);
}
