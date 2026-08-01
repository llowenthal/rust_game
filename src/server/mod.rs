mod app;
mod diagnostics;
mod network;
mod player;
mod world;

use bevy::prelude::*;
use lightyear::prelude::ReplicationMetadata;

use crate::shared::{ProtocolPlugin, network::tick_duration};

use diagnostics::{
    log_replicated_server_players, log_server_connections, log_server_disconnections,
    log_server_player_positions, verify_received_player_input,
};

use network::{enable_replication_for_client, start_server};

use player::{apply_player_input, spawn_player_for_client, sync_network_transforms};

use world::spawn_server_arena;

pub use app::run;

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ProtocolPlugin);

        // Tell Lightyear how often to send replication updates.
        app.insert_resource(ReplicationMetadata::new(tick_duration()));

        app.add_systems(Startup, (start_server, spawn_server_arena));

        app.add_observer(enable_replication_for_client);
        app.add_observer(spawn_player_for_client);

        app.add_systems(
            Update,
            (
                log_server_connections,
                log_replicated_server_players,
                log_server_disconnections,
                log_server_player_positions,
            ),
        );

        app.add_systems(
            FixedUpdate,
            (
                verify_received_player_input,
                apply_player_input.after(verify_received_player_input),
            ),
        );

        // Copy Avian's completed authoritative Transform into the
        // serializable NetworkTransform sent to clients.
        app.add_systems(PostUpdate, sync_network_transforms);
    }
}
