use lightyear::prelude::client::input::InputSystems;

mod camera;
mod hud;
mod input;
mod network;

use bevy::prelude::*;

use crate::shared::ProtocolPlugin;

use crate::states::GameState;

use input::{PendingPlayerInput, buffer_player_input, collect_player_input, log_player_input};

use network::{
    add_player_visual, apply_network_transform, log_any_remote_entity, log_client_connection,
    log_client_disconnection, log_controlled_player, log_network_transform,
    log_replicated_player_spawn, prepare_controlled_player_input, start_client,
};

pub use camera::CameraPlugin;
pub use hud::HudPlugin;

pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingPlayerInput>();

        app.add_plugins((ProtocolPlugin, CameraPlugin, HudPlugin));

        app.add_systems(
            Update,
            (
                log_client_connection,
                log_client_disconnection,
                log_any_remote_entity,
                log_replicated_player_spawn,
                log_controlled_player,
                collect_player_input,
                prepare_controlled_player_input,
                add_player_visual,
                apply_network_transform,
                log_network_transform.after(apply_network_transform),
                //log_replicated_player_transform,
                log_player_input.after(collect_player_input),
            ),
        );

        app.add_systems(OnEnter(GameState::Playing), start_client);

        app.add_systems(
            FixedPreUpdate,
            buffer_player_input.in_set(InputSystems::WriteClientInputs),
        );
    }
}
