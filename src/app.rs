use avian3d::prelude::PhysicsPlugins;

use bevy::{prelude::*, window::PresentMode};

use lightyear::prelude::client::ClientPlugins;

use crate::{
    client::ClientPlugin,
    plugins::GamePlugins,
    shared::{SharedPlugin, network::tick_duration},
    states::GameState,
};

pub fn run() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.12)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "My Rust Game".to_string(),
                resolution: (1280, 720).into(),
                present_mode: PresentMode::AutoVsync,
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        // Keep normal client-side Avian support for world
        // loading and any remaining local physics features.
        //
        // Player movement itself remains authoritative
        // on the dedicated server.
        .add_plugins(PhysicsPlugins::default())
        .init_state::<GameState>()
        .add_plugins((
            ClientPlugins {
                tick_duration: tick_duration(),
            },
            SharedPlugin,
            GamePlugins,
            ClientPlugin,
        ))
        // Request Playing during Startup. Bevy applies the
        // transition after Startup completes, so networking
        // begins after startup systems have run.
        .add_systems(Startup, finish_loading)
        .run();
}

fn finish_loading(mut next_state: ResMut<NextState<GameState>>) {
    info!("Startup complete; entering GameState::Playing");

    next_state.set(GameState::Playing);
}
