//src/server/app.rs
use avian3d::prelude::PhysicsPlugins;

use avian3d::dynamics::solver::islands::{IslandPlugin, IslandSleepingPlugin};

use bevy::{
    asset::{AssetApp, AssetPlugin},
    gltf::GltfPlugin,
    log::LogPlugin,
    mesh::MeshPlugin,
    prelude::*,
    state::app::StatesPlugin,
    world_serialization::WorldSerializationPlugin,
};

use lightyear::prelude::server::ServerPlugins;

use crate::shared::{SharedPlugin, network::tick_duration};

use super::ServerPlugin;

/// Builds and runs the dedicated headless server application.
pub fn run() {
    let mut app = App::new();

    app.add_plugins(MinimalPlugins)
        // Required for loading the arena GLB on the headless server.
        .add_plugins(AssetPlugin::default())
        .add_plugins(WorldSerializationPlugin)
        .add_plugins(MeshPlugin)
        .init_asset::<Image>()
        .add_plugins(GltfPlugin::default())
        .add_plugins(StatesPlugin)
        .add_plugins(LogPlugin::default())
        .add_plugins(
            PhysicsPlugins::default()
                .build()
                .disable::<IslandPlugin>()
                .disable::<IslandSleepingPlugin>(),
        )
        .add_plugins(ServerPlugins {
            tick_duration: tick_duration(),
        })
        .add_plugins(SharedPlugin)
        .add_plugins(ServerPlugin);

    app.run();
}
