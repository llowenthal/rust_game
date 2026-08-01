use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraLook>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, orbit_camera);
    }
}

/// Marks the replicated player that belongs to this client.
///
/// This is a client-only component used by camera, HUD, and other
/// local-player systems.
#[derive(Component, Debug, Default)]
pub struct LocalPlayer;

/// Marks the primary gameplay camera.
///
/// The targeting system will use this camera to convert the mouse
/// cursor position into a world-space ray.
#[derive(Component, Debug, Default)]
pub struct MainCamera;

/// Current camera-look values.
///
/// Yaw is sent to the server as the player's intended facing
/// direction. Pitch remains client-only.
#[derive(Resource, Debug)]
pub struct CameraLook {
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for CameraLook {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.4,
        }
    }
}

#[derive(Component)]
struct OrbitCamera {
    distance: f32,
    sensitivity: f32,
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        OrbitCamera {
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
    player_query: Query<&Transform, With<LocalPlayer>>,
    mut camera_query: Query<
        (&mut Transform, &OrbitCamera),
        (With<MainCamera>, Without<LocalPlayer>),
    >,
    mut camera_look: ResMut<CameraLook>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let Ok((mut camera_transform, controller)) = camera_query.single_mut() else {
        return;
    };

    if mouse_buttons.pressed(MouseButton::Right) {
        camera_look.yaw -= mouse_motion.delta.x * controller.sensitivity;

        camera_look.pitch -= mouse_motion.delta.y * controller.sensitivity;

        camera_look.pitch = camera_look.pitch.clamp(-1.4, 1.2);
    }

    let target = player_transform.translation + Vec3::Y;

    let rotation = Quat::from_euler(EulerRot::YXZ, camera_look.yaw, camera_look.pitch, 0.0);

    let camera_offset = rotation * Vec3::new(0.0, 0.0, controller.distance);

    camera_transform.translation = target + camera_offset;

    camera_transform.look_at(target, Vec3::Y);
}
