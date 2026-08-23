use bevy::prelude::*;

use crate::{
    plugins::{AbilityId, AbilityLoadout, Goblin, MeleeState, NaturalWeapon, PhysicalDamageType},
    server::{
        enemies::{
            ai::NormalEnemyAi,
            common::{EnemySpawnConfig, spawn_enemy},
        },
        target_ids::TargetableIdAllocator,
    },
    shared::EnemyKind,
};

use crate::server::combat::{CombatActionState, CombatRecovery};

/// Spawns one authoritative goblin.
///
/// Goblin-specific code only provides its own profile/stats.
/// Shared enemy construction is handled by spawn_enemy().
pub(crate) fn spawn_goblin(
    commands: &mut Commands,
    target_ids: &mut TargetableIdAllocator,
    position: Vec3,
) -> Entity {
    let entity = spawn_enemy(
        commands,
        target_ids,
        EnemySpawnConfig {
            display_name: "Goblin".to_string(),

            kind: EnemyKind::Goblin,

            maximum_health: 100.0,

            position,

            collider_radius: 0.5,
            collider_height: 1.0,
        },
    );

    // Goblin-specific identity.
    commands.entity(entity).insert((
        Goblin,
        AbilityLoadout::new([AbilityId::Attack]),
        MeleeState::default(),
        CombatRecovery::default(),
        CombatActionState::default(),
        NaturalWeapon {
            minimum_damage: 6.0,
            maximum_damage: 10.0,

            // Four future 0.6-second combat ticks.
            attack_speed_seconds: 2.4,

            physical_damage_type: PhysicalDamageType::Slash,
        },
        NormalEnemyAi::new(position, 3.0, 2.0),
    ));

    entity
}

/// Temporary startup population.
///
/// Later this can be replaced by spawn tables, zones,
/// encounters, respawns, etc.
pub(crate) fn spawn_initial_goblins(
    mut commands: Commands,
    mut target_ids: ResMut<TargetableIdAllocator>,
) {
    let spawn_positions = [
        Vec3::new(6.0, 3.0, 15.0),
        Vec3::new(10.0, 3.0, 15.0),
        Vec3::new(14.0, 3.0, 15.0),
    ];

    for position in spawn_positions {
        spawn_goblin(&mut commands, &mut target_ids, position);
    }
}
