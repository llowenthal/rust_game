use bevy::prelude::*;

use super::abilities::BACK_COMBAT_ARC_DEGREES;

/// Returns true if `other_position` lies inside actor's 90-degree
/// rear combat arc.
///
/// The actor's forward direction is derived from its Transform rotation.
///
/// This check ignores vertical difference because combat facing is
/// evaluated on the horizontal XZ plane.
pub fn is_in_back_arc(actor_transform: &Transform, other_position: Vec3) -> bool {
    let mut to_other = other_position - actor_transform.translation;

    to_other.y = 0.0;

    if to_other.length_squared() <= f32::EPSILON {
        return false;
    }

    let direction_to_other = to_other.normalize();

    // Bevy's conventional forward direction is local -Z.
    let mut forward = actor_transform.forward().as_vec3();

    forward.y = 0.0;

    let forward = forward.normalize_or_zero();

    if forward == Vec3::ZERO {
        return false;
    }

    // Center of the back arc is directly opposite forward.
    let backward = -forward;

    let half_back_arc_radians = (BACK_COMBAT_ARC_DEGREES * 0.5).to_radians();

    let minimum_dot = half_back_arc_radians.cos();

    backward.dot(direction_to_other) >= minimum_dot
}

/// Returns true if the other actor lies anywhere inside the
/// 240-degree usable combat arc.
pub fn is_in_front_combat_arc(actor_transform: &Transform, other_position: Vec3) -> bool {
    !is_in_back_arc(actor_transform, other_position)
}
