use lightyear::prelude::client::input::InputSystems;

mod camera;
mod hud;
mod input;
mod network;

use bevy::prelude::*;

use crate::{shared::ProtocolPlugin, states::GameState};

use input::{PendingPlayerInput, buffer_player_input, collect_player_input, log_player_input};

use network::{
    add_interpolated_player_visual, interpolate_player_transforms, log_any_remote_entity,
    log_client_connection, log_client_disconnection, log_controlled_player,
    log_interpolated_player_spawn, log_replicated_player_spawn, prepare_controlled_player_input,
    start_client, update_interpolation_targets,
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
                // Read keyboard and camera-look state.
                collect_player_input,
                // Add InputMarker and LocalPlayer to this
                // client's controlled interpolated player.
                prepare_controlled_player_input,
                // Convert newly received authoritative transforms
                // into interpolation targets.
                update_interpolation_targets,
                log_player_input.after(collect_player_input),
            ),
        );

        // Apply the final smoothed visual transform after the
        // normal Update/PostUpdate work has completed.
        app.add_systems(Last, interpolate_player_transforms);

        // Add logging and visuals whenever Lightyear creates an
        // interpolated player entity.
        app.add_observer(log_interpolated_player_spawn);
        app.add_observer(add_interpolated_player_visual);

        // Start networking after the loading state finishes.
        app.add_systems(OnEnter(GameState::Playing), start_client);

        // Write collected input into Lightyear's native input
        // pipeline for transmission to the authoritative server.
        app.add_systems(
            FixedPreUpdate,
            buffer_player_input.in_set(InputSystems::WriteClientInputs),
        );
    }
}
