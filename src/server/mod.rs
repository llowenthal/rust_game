//src/server/mod.rs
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

use combat::{
    CombatClock, CombatEncounterRegistry, CombatPhase, CombatTick, CombatTickAccumulator,
    cleanup_dead_hostiles, cleanup_dead_players, cleanup_finished_combat_encounters,
    complete_finished_casts, drive_combat_ticks, execute_queued_abilities,
    handle_player_ability_input, resolve_auto_attacks, resolve_pending_offensive_abilities,
};

use crate::shared::{ProtocolPlugin, network::tick_duration};

use equipment::{handle_equip_inventory_item_requests, recalculate_character_stats};

use enemies::ai::{cleanup_expired_forced_targets, update_normal_enemy_ai};

use target_ids::TargetableIdAllocator;

use profile::handle_player_profile_requests;

use diagnostics::{log_server_connections, log_server_disconnections};

use network::{enable_replication_for_client, start_server};

use player::{apply_player_input, spawn_player_for_client, sync_network_transforms};

use targeting::handle_target_requests;

use world::spawn_server_arena;

use enemies::{choose_goblin_combat_action, resolve_completed_fireballs, spawn_initial_goblins};

pub use app::run;

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ProtocolPlugin);

        app.init_resource::<TargetableIdAllocator>();

        app.init_resource::<CombatClock>();
        app.init_resource::<CombatTickAccumulator>();
        app.init_resource::<CombatEncounterRegistry>();

        app.add_schedule(Schedule::new(CombatTick));

        app.configure_sets(
            CombatTick,
            (
                CombatPhase::Actions,
                CombatPhase::Timers,
                CombatPhase::Attacks,
                CombatPhase::Effects,
                CombatPhase::Cleanup,
            )
                .chain(),
        );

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
                handle_equip_inventory_item_requests,
                log_server_connections,
                log_server_disconnections,
                recalculate_character_stats,
                drive_combat_ticks,
            ),
        );

        app.add_systems(
            FixedUpdate,
            (
                apply_player_input,
                handle_player_ability_input,
                update_normal_enemy_ai,
            ),
        );

        app.add_systems(
            CombatTick,
            (
                execute_queued_abilities.in_set(CombatPhase::Actions),
                choose_goblin_combat_action.in_set(CombatPhase::Actions),
                resolve_pending_offensive_abilities.in_set(CombatPhase::Attacks),
                resolve_auto_attacks.in_set(CombatPhase::Attacks),
                complete_finished_casts.in_set(CombatPhase::Timers),
                ApplyDeferred
                    .after(complete_finished_casts)
                    .before(resolve_completed_fireballs),
                resolve_completed_fireballs.in_set(CombatPhase::Effects),
                cleanup_dead_players.in_set(CombatPhase::Cleanup),
                cleanup_dead_hostiles.in_set(CombatPhase::Cleanup),
                cleanup_expired_forced_targets.in_set(CombatPhase::Cleanup),
                cleanup_finished_combat_encounters
                    .after(cleanup_dead_hostiles)
                    .in_set(CombatPhase::Cleanup),
            ),
        );

        // Copy Avian's completed authoritative Transform into the
        // serializable NetworkTransform sent to clients.
        app.add_systems(PostUpdate, sync_network_transforms);
    }
}
