mod app;
mod combat;
mod diagnostics;
mod enemies;
mod equipment;
mod network;
mod player;
mod profile;
pub(crate) mod target_ids;
mod targeting;
mod world;

use bevy::prelude::*;
use lightyear::prelude::ReplicationMetadata;

use combat::{handle_player_ability_input, resolve_melee_attacks, tick_melee_cooldowns};

use crate::shared::{ProtocolPlugin, network::tick_duration};

use equipment::recalculate_character_stats;

use enemies::ai::update_normal_enemy_ai;

use target_ids::TargetableIdAllocator;

use profile::handle_player_profile_requests;

use diagnostics::{log_server_connections, log_server_disconnections};

use network::{enable_replication_for_client, start_server};

use player::{apply_player_input, spawn_player_for_client, sync_network_transforms};

use targeting::handle_target_requests;

use world::spawn_server_arena;

use enemies::spawn_initial_goblins;

pub use app::run;

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ProtocolPlugin);

        app.init_resource::<TargetableIdAllocator>();

        // Tell Lightyear how often to send replication updates.
        app.insert_resource(ReplicationMetadata::new(tick_duration()));

        app.add_systems(
            Startup,
            (start_server, spawn_server_arena, spawn_initial_goblins),
        );

        app.add_observer(enable_replication_for_client);
        app.add_observer(spawn_player_for_client);

        app.add_systems(
            Update,
            (
                handle_player_profile_requests,
                handle_target_requests,
                log_server_connections,
                log_server_disconnections,
                recalculate_character_stats,
            ),
        );

        app.add_systems(
            FixedUpdate,
            (
                apply_player_input,
                handle_player_ability_input,
                update_normal_enemy_ai,
                tick_melee_cooldowns,
                resolve_melee_attacks
                    .after(handle_player_ability_input)
                    .after(tick_melee_cooldowns),
            ),
        );

        // Copy Avian's completed authoritative Transform into the
        // serializable NetworkTransform sent to clients.
        app.add_systems(PostUpdate, sync_network_transforms);
    }
}
