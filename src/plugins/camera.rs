use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use super::player::Player;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(Update, orbit_camera);
    }
}

#[derive(Component)]
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
    sensitivity: f32,
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        OrbitCamera {
            yaw: 0.0,
            pitch: -0.4,
            distance: 10.0,
            sensitivity: 0.003,
        },
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        Name::new("Main Camera"),
    ));
}

fn orbit_camera(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<(&mut Transform, &mut OrbitCamera), Without<Player>>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let Ok((mut camera_transform, mut controller)) = camera_query.single_mut() else {
        return;
    };

    if mouse_buttons.pressed(MouseButton::Right) {
        controller.yaw -= mouse_motion.delta.x * controller.sensitivity;

        controller.pitch -= mouse_motion.delta.y * controller.sensitivity;

        controller.pitch = controller.pitch.clamp(-1.4, 1.2);
    }

    let target = player_transform.translation + Vec3::Y;
    //let target = Vec3::Y;

    let rotation = Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);

    let camera_offset = rotation * Vec3::new(0.0, 0.0, controller.distance);

    camera_transform.translation = target + camera_offset;
    camera_transform.look_at(target, Vec3::Y);
}
