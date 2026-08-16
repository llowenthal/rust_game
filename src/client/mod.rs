use lightyear::prelude::client::input::InputSystems;

mod ability_input;
mod camera;
mod connect_screen;
mod enemies;
mod hud;
mod input;
mod network;
mod targeting;

use bevy::prelude::*;

use crate::{shared::ProtocolPlugin, states::GameState};

use connect_screen::ConnectScreenPlugin;

use enemies::EnemyClientPlugin;

use input::{PendingPlayerInput, buffer_player_input, collect_player_input};

use network::{
    add_interpolated_player_visual, interpolate_player_transforms, log_any_remote_entity,
    log_client_connection, log_client_disconnection, log_controlled_player,
    log_interpolated_player_spawn, log_replicated_player_spawn, prepare_controlled_player_input,
    send_player_profile_on_connect, update_interpolation_targets, update_player_profile_visuals,
};

use targeting::select_target_on_click;

pub use camera::CameraPlugin;
pub use hud::HudPlugin;

pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingPlayerInput>();

        app.add_plugins((
            ProtocolPlugin,
            ConnectScreenPlugin,
            CameraPlugin,
            HudPlugin,
            EnemyClientPlugin,
        ));

        app.add_systems(
            Update,
            (
                send_player_profile_on_connect,
                update_player_profile_visuals,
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
                // Convert authoritative transforms into interpolation targets.
                update_interpolation_targets,
                // Convert left-clicks into TargetRequest messages.
                select_target_on_click.run_if(in_state(GameState::Playing)),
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
