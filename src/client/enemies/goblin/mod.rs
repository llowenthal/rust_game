use bevy::prelude::*;

use lightyear::prelude::Interpolated;

use crate::shared::{ActorProfile, EnemyKind, EnemyProfile};

/// Adds the temporary client-side visual for a replicated goblin.
///
/// Movement itself continues to use the generic NetworkTransform
/// interpolation system in client/network.rs.
pub(super) fn add_goblin_visual(
    trigger: On<Add, EnemyProfile>,

    mut commands: Commands,

    enemies: Query<(&EnemyProfile, Option<&ActorProfile>), With<Interpolated>>,

    mut meshes: ResMut<Assets<Mesh>>,

    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let entity = trigger.entity;

    let Ok((enemy_profile, actor_profile)) = enemies.get(entity) else {
        return;
    };

    if enemy_profile.kind != EnemyKind::Goblin {
        return;
    }

    let display_name = actor_profile
        .map(|profile| profile.display_name.as_str())
        .unwrap_or("Goblin");

    commands.entity(entity).insert((
        Mesh3d(meshes.add(Cuboid::new(0.8, 1.8, 1.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            // Temporary goblin green/brown color.
            base_color: Color::srgb(0.30, 0.55, 0.12),

            ..default()
        })),
        Name::new(display_name.to_string()),
    ));

    info!(
        "CLIENT: added goblin visual \
         entity={entity:?}, name='{}'",
        display_name,
    );
}
