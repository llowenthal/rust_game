use avian3d::prelude::{LinearVelocity, Rotation};
use bevy::prelude::*;

use crate::{
    plugins::{AutoAttackState, Health, Player},
    shared::{CurrentTarget, TargetableId},
};

use super::components::{EnemyAiState, NormalEnemyAi};

pub(crate) fn update_normal_enemy_ai(
    mut enemies: Query<(
        &Transform,
        &mut Rotation,
        &mut LinearVelocity,
        &mut NormalEnemyAi,
        &mut CurrentTarget,
        &mut AutoAttackState,
    )>,

    players: Query<(&TargetableId, &Transform, &Health), With<Player>>,
) {
    for (
        enemy_transform,
        mut rotation,
        mut velocity,
        mut ai,
        mut current_target,
        mut auto_attack,
    ) in &mut enemies
    {
        // -------------------------------------------------
        // Validate existing target
        // -------------------------------------------------

        let current_player = current_target.0.and_then(|target_id| {
            players
                .iter()
                .find(|(id, _, health)| **id == target_id && !health.is_dead())
        });

        // -------------------------------------------------
        // Acquire a target if we don't already have one
        // -------------------------------------------------

        let target_player = if let Some(player) = current_player {
            Some(player)
        } else {
            find_nearest_player_in_range(enemy_transform.translation, ai.aggro_radius, &players)
        };

        // -------------------------------------------------
        // No target: patrol / return home
        // -------------------------------------------------

        let Some((target_id, target_transform, _target_health)) = target_player else {
            current_target.0 = None;
            auto_attack.enabled = false;

            match ai.state {
                EnemyAiState::ReturnHome => {
                    let distance_from_home =
                        horizontal_distance(enemy_transform.translation, ai.home_position);

                    if distance_from_home <= 0.5 {
                        // We have returned home.
                        // Resume normal patrol behavior.
                        ai.state = EnemyAiState::Patrol;

                        velocity.x = 0.0;
                        velocity.z = 0.0;
                    } else {
                        move_toward(
                            enemy_transform.translation,
                            ai.home_position,
                            ai.chase_speed,
                            &mut velocity,
                            &mut rotation,
                        );
                    }
                }

                EnemyAiState::Patrol => {
                    patrol(enemy_transform, &mut velocity, &mut rotation, &mut ai);
                }

                EnemyAiState::Chase => {
                    // We previously had a target but no longer do.
                    // Return home before resuming patrol.
                    ai.state = EnemyAiState::ReturnHome;

                    move_toward(
                        enemy_transform.translation,
                        ai.home_position,
                        ai.chase_speed,
                        &mut velocity,
                        &mut rotation,
                    );
                }
            }

            continue;
        };

        // -------------------------------------------------
        // Leash check
        // -------------------------------------------------

        let distance_from_home = horizontal_distance(enemy_transform.translation, ai.home_position);

        if distance_from_home > ai.leash_radius {
            current_target.0 = None;
            auto_attack.enabled = false;

            ai.state = EnemyAiState::ReturnHome;

            move_toward(
                enemy_transform.translation,
                ai.home_position,
                ai.chase_speed,
                &mut velocity,
                &mut rotation,
            );

            continue;
        }

        // Keep authoritative target.
        current_target.0 = Some(*target_id);

        ai.state = EnemyAiState::Chase;

        // Always face the aggro target, even when standing
        // still inside melee range.
        face_toward(
            enemy_transform.translation,
            target_transform.translation,
            &mut rotation,
        );

        let distance_to_target =
            horizontal_distance(enemy_transform.translation, target_transform.translation);

        // -------------------------------------------------
        // Melee range
        // -------------------------------------------------

        const DESIRED_MELEE_DISTANCE: f32 = 2.0;

        if distance_to_target <= DESIRED_MELEE_DISTANCE {
            // Stop horizontal movement.
            velocity.x = 0.0;
            velocity.z = 0.0;

            // Let the shared melee system do the damage.
            auto_attack.enabled = true;

            continue;
        }

        // -------------------------------------------------
        // Chase target
        // -------------------------------------------------

        auto_attack.enabled = false;

        move_toward(
            enemy_transform.translation,
            target_transform.translation,
            ai.chase_speed,
            &mut velocity,
            &mut rotation,
        );
    }
}

fn find_nearest_player_in_range<'a>(
    enemy_position: Vec3,
    range: f32,
    players: &'a Query<(&TargetableId, &Transform, &Health), With<Player>>,
) -> Option<(&'a TargetableId, &'a Transform, &'a Health)> {
    let mut closest = None;
    let mut closest_distance = range;

    for (target_id, transform, health) in players.iter() {
        if health.is_dead() {
            continue;
        }

        let distance = horizontal_distance(enemy_position, transform.translation);

        if distance < closest_distance {
            closest_distance = distance;

            closest = Some((target_id, transform, health));
        }
    }

    closest
}

fn move_toward(
    from: Vec3,
    to: Vec3,
    speed: f32,
    velocity: &mut LinearVelocity,
    rotation: &mut Rotation,
) {
    let mut direction = to - from;

    // Movement/facing stays horizontal.
    direction.y = 0.0;

    let direction = direction.normalize_or_zero();

    velocity.x = direction.x * speed;
    velocity.z = direction.z * speed;

    face_direction(direction, rotation);
}

fn patrol(
    transform: &Transform,
    velocity: &mut LinearVelocity,
    rotation: &mut Rotation,
    ai: &mut NormalEnemyAi,
) {
    let displacement = transform.translation.x - ai.home_position.x;

    if displacement >= ai.patrol_radius {
        ai.patrol_direction = -1.0;
    } else if displacement <= -ai.patrol_radius {
        ai.patrol_direction = 1.0;
    }

    velocity.x = ai.patrol_speed * ai.patrol_direction;

    face_direction(Vec3::new(velocity.x, 0.0, velocity.z), rotation);

    velocity.z = 0.0;
}

fn horizontal_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// Faces an actor toward a world-space point while keeping
/// rotation constrained to the horizontal Y axis.
fn face_toward(from: Vec3, to: Vec3, rotation: &mut Rotation) {
    let mut direction = to - from;
    direction.y = 0.0;

    face_direction(direction.normalize_or_zero(), rotation);
}

/// Faces an actor along a horizontal direction.
///
/// Bevy's forward direction is -Z, so the yaw calculation
/// converts that forward axis into the requested direction.
fn face_direction(direction: Vec3, rotation: &mut Rotation) {
    if direction.length_squared() <= f32::EPSILON {
        return;
    }

    let yaw = (-direction.x).atan2(-direction.z);

    rotation.0 = Quat::from_rotation_y(yaw);
}
