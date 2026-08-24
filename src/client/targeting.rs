//src/client/targeting.rs
use bevy::{prelude::*, window::PrimaryWindow};

use lightyear::prelude::{MessageSender, client::Client};

use crate::{
    client::camera::{LocalPlayer, MainCamera},
    shared::{TargetRequest, TargetableId, TargetingChannel},
};

/// Maximum distance at which something can be selected.
///
/// This is intentionally generous for now. We can later add
/// server-side range validation independently of click selection.
const MAX_TARGET_DISTANCE: f32 = 500.0;

/// Radius around a target's center used for mouse picking.
///
/// Our temporary player mesh is roughly 0.8 x 1.8 x 1.2, so a
/// radius around 1.0 gives a reasonable clickable volume.
const TARGET_SELECTION_RADIUS: f32 = 1.0;

/// Handles left-click target selection.
///
/// The client determines which replicated target was clicked and sends
/// only its stable TargetableId to the authoritative server.
///
/// The server will later validate and apply the requested target.
pub fn select_target_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,

    ui_interactions: Query<&Interaction, With<Button>>,

    window_query: Query<&Window, With<PrimaryWindow>>,

    camera_query: Query<(&Camera, &GlobalTransform), With<MainCamera>>,

    target_query: Query<(&TargetableId, &GlobalTransform), Without<LocalPlayer>>,

    mut sender_query: Query<&mut MessageSender<TargetRequest>, With<Client>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    // Do not perform world-space targeting when the mouse is
    // interacting with clickable UI.
    //
    // For example, clicking the player's health frame should be
    // handled by the HUD self-target system instead of also
    // generating a world-space TargetRequest(None).
    if ui_interactions
        .iter()
        .any(|interaction| matches!(interaction, Interaction::Hovered | Interaction::Pressed))
    {
        return;
    }

    let Ok(window) = window_query.single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let Ok((camera, camera_transform)) = camera_query.single() else {
        return;
    };

    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    let mut closest_target: Option<(TargetableId, f32)> = None;

    for (target_id, target_transform) in &target_query {
        let target_position = target_transform.translation();

        let Some(distance) = ray_sphere_intersection(
            ray.origin,
            ray.direction.as_vec3(),
            target_position,
            TARGET_SELECTION_RADIUS,
        ) else {
            continue;
        };

        if distance > MAX_TARGET_DISTANCE {
            continue;
        }

        match closest_target {
            Some((_, closest_distance)) if distance >= closest_distance => {}

            _ => {
                closest_target = Some((*target_id, distance));
            }
        }
    }

    let requested_target = closest_target.map(|(target_id, _)| target_id);

    let Ok(mut sender) = sender_query.single_mut() else {
        warn!("TARGETING: no active client MessageSender<TargetRequest>");

        return;
    };

    let request = TargetRequest {
        target: requested_target,
    };

    sender.send::<TargetingChannel>(request);

    match requested_target {
        Some(target_id) => {
            info!("TARGETING: requested target {:?}", target_id);
        }

        None => {
            info!("TARGETING: requested target clear");
        }
    }
}

/// Returns the distance from the ray origin to the first intersection
/// with a sphere.
///
/// This gives us a lightweight click volume without requiring
/// client-side physics colliders for every replicated actor.
fn ray_sphere_intersection(
    ray_origin: Vec3,
    ray_direction: Vec3,
    sphere_center: Vec3,
    sphere_radius: f32,
) -> Option<f32> {
    let to_sphere = sphere_center - ray_origin;

    let projected_distance = to_sphere.dot(ray_direction);

    // Sphere is entirely behind the camera.
    if projected_distance < 0.0 {
        return None;
    }

    let closest_point = ray_origin + ray_direction * projected_distance;

    let distance_squared = closest_point.distance_squared(sphere_center);

    let radius_squared = sphere_radius * sphere_radius;

    if distance_squared > radius_squared {
        return None;
    }

    let offset = (radius_squared - distance_squared).sqrt();

    let near_intersection = projected_distance - offset;

    let far_intersection = projected_distance + offset;

    if near_intersection >= 0.0 {
        Some(near_intersection)
    } else if far_intersection >= 0.0 {
        Some(far_intersection)
    } else {
        None
    }
}
