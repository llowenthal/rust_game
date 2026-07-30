use avian3d::prelude::PhysicsPlugins;
use bevy::prelude::*;
use bevy::window::PresentMode;

use crate::plugins::GamePlugins;
use crate::states::GameState;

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
        .add_plugins(PhysicsPlugins::default())
        .init_state::<GameState>()
        .add_plugins(GamePlugins)
        .run();
}
