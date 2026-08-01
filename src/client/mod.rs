use lightyear::prelude::client::input::InputSystems;

mod camera;
mod connect_screen;
mod hud;
mod input;
mod network;

use bevy::prelude::*;

use crate::{shared::ProtocolPlugin, states::GameState};

use connect_screen::ConnectScreenPlugin;

use input::{PendingPlayerInput, buffer_player_input, collect_player_input, log_player_input};

use network::{
    add_interpolated_player_visual, interpolate_player_transforms, log_any_remote_entity,
    log_client_connection, log_client_disconnection, log_controlled_player,
    log_interpolated_player_spawn, log_replicated_player_spawn, prepare_controlled_player_input,
    update_interpolation_targets,
};

pub use camera::CameraPlugin;
pub use hud::HudPlugin;

pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingPlayerInput>();

        app.add_plugins((ProtocolPlugin, ConnectScreenPlugin, CameraPlugin, HudPlugin));

        app.add_systems(
            Update,
            (
                log_client_connection,
                log_client_disconnection,
                log_any_remote_entity,
                log_replicated_player_spawn,
                log_controlled_player,
                // Read keyboard and camera-look state only during gameplay.
                collect_player_input.run_if(in_state(GameState::Playing)),
                // Add InputMarker and LocalPlayer to the player
                // controlled by this client.
                prepare_controlled_player_input,
                // Convert new authoritative transforms into
                // interpolation targets.
                update_interpolation_targets,
                log_player_input
                    .after(collect_player_input)
                    .run_if(in_state(GameState::Playing)),
            ),
        );

        // Apply the final smoothed visual transforms after the
        // normal Update and PostUpdate work has completed.
        app.add_systems(Last, interpolate_player_transforms);

        app.add_observer(log_interpolated_player_spawn);
        app.add_observer(add_interpolated_player_visual);

        // Input is sent only while actively playing.
        app.add_systems(
            FixedPreUpdate,
            buffer_player_input
                .in_set(InputSystems::WriteClientInputs)
                .run_if(in_state(GameState::Playing)),
        );
    }
}
