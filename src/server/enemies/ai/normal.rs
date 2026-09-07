//src/server/enemies/ai/normal.rs
use avian3d::prelude::{AngularVelocity, LinearVelocity, Rotation};
use bevy::prelude::*;

use crate::{
    plugins::{AutoAttackState, Health, Player},
    server::combat::{
        ActiveCast, CombatClock, CombatEncounterRegistry, ThreatTable, engage_if_hostile,
    },
    shared::{CurrentTarget, TargetableId},
};

use super::components::{EnemyAiState, ForcedTarget, NormalEnemyAi};

pub(crate) fn update_normal_enemy_ai(
    clock: Res<CombatClock>,
    mut encounters: ResMut<CombatEncounterRegistry>,

    mut enemies: Query<(
        &TargetableId,
        &Transform,
        &Health,
        &mut Rotation,
        &mut LinearVelocity,
        &mut AngularVelocity,
        &mut NormalEnemyAi,
        &mut CurrentTarget,
        &mut AutoAttackState,
        &mut ThreatTable,
        Option<&ForcedTarget>,
        Option<&ActiveCast>,
    )>,

    players: Query<(&TargetableId, &Transform, &Health), With<Player>>,
) {
    for (
        enemy_id,
        enemy_transform,
        health,
        mut rotation,
        mut velocity,
        mut angular_velocity,
        mut ai,
        mut current_target,
        mut auto_attack,
        mut threat,
        forced_target,
        active_cast,
    ) in &mut enemies
    {
        if health.is_dead() {
            velocity.0 = Vec3::ZERO;
            angular_velocity.0 = Vec3::ZERO;

            auto_attack.enabled = false;
            current_target.0 = None;

            continue;
        }

        // -------------------------------------------------
        // Select combat target
        // -------------------------------------------------

        let current_target_id = current_target.0.filter(|target_id| {
            players
                .iter()
                .any(|(id, _, health)| *id == *target_id && !health.is_dead())
        });

        let forced_target_id = forced_target
            .filter(|forced| forced.is_active(clock.tick))
            .map(|forced| forced.target)
            .filter(|target_id| player_is_alive(*target_id, &players));

        let selected_target_id = if let Some(forced_id) = forced_target_id {
            Some(forced_id)
        } else if threat.is_empty() {
            let proximity_target = find_nearest_player_id_in_range(
                enemy_transform.translation,
                ai.aggro_radius,
                &players,
            );

            if let Some(player_id) = proximity_target {
                // Proximity aggro is a real combat engagement.
                engage_if_hostile(&mut encounters, Some(&mut threat), player_id, *enemy_id);
            }

            proximity_target
        } else {
            select_threat_target_id(current_target_id, &threat, &players)
        };

        let target_player = selected_target_id.and_then(|selected_id| {
            players
                .iter()
                .find(|(id, _, health)| **id == selected_id && !health.is_dead())
        });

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

        // Casting temporarily takes control of normal movement and
        // auto-attacking. The cast system is responsible for completing
        // or interrupting the active ability.
        if active_cast.is_some() {
            velocity.x = 0.0;
            velocity.z = 0.0;
            auto_attack.enabled = false;

            face_toward(
                enemy_transform.translation,
                target_transform.translation,
                &mut rotation,
            );

            continue;
        }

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

pub(crate) fn cleanup_expired_forced_targets(
    mut commands: Commands,
    clock: Res<CombatClock>,
    forced_targets: Query<(Entity, &ForcedTarget)>,
) {
    for (entity, forced_target) in &forced_targets {
        if !forced_target.is_active(clock.tick) {
            commands.entity(entity).remove::<ForcedTarget>();
        }
    }
}

fn select_threat_target_id(
    current_target: Option<TargetableId>,
    threat: &ThreatTable,
    players: &Query<(&TargetableId, &Transform, &Health), With<Player>>,
) -> Option<TargetableId> {
    if let Some(current_id) = current_target {
        if threat.threat_for(current_id) > 0.0 {
            if let Some((highest_id, _)) = threat.highest_threat_target() {
                if highest_id == current_id || !threat.should_switch_target(current_id, highest_id)
                {
                    return Some(current_id);
                }

                if player_is_alive(highest_id, players) {
                    return Some(highest_id);
                }
            }

            return Some(current_id);
        }
    }

    let (highest_id, _) = threat.highest_threat_target()?;

    player_is_alive(highest_id, players).then_some(highest_id)
}

fn player_is_alive(
    target_id: TargetableId,
    players: &Query<(&TargetableId, &Transform, &Health), With<Player>>,
) -> bool {
    players
        .iter()
        .any(|(id, _, health)| *id == target_id && !health.is_dead())
}

fn find_nearest_player_id_in_range(
    enemy_position: Vec3,
    range: f32,
    players: &Query<(&TargetableId, &Transform, &Health), With<Player>>,
) -> Option<TargetableId> {
    let mut closest = None;
    let mut closest_distance = range;

    for (target_id, transform, health) in players.iter() {
        if health.is_dead() {
            continue;
        }

        let distance = horizontal_distance(enemy_position, transform.translation);

        if distance < closest_distance {
            closest_distance = distance;
            closest = Some(*target_id);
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
