use avian3d::prelude::*;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub struct WorldPlugin;

#[derive(Component)]
pub struct Ground;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_world);
    }
}

fn setup_world(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Floor
    // commands.spawn((
    //     Ground,
    //     RigidBody::Static,
    //     Collider::cuboid(20.0, 0.1, 20.0),
    //     Mesh3d(meshes.add(Plane3d::default().mesh().size(20.0, 20.0))),
    //     MeshMaterial3d(materials.add(StandardMaterial {
    //         base_color: Color::srgb(0.25, 0.35, 0.25),
    //         ..default()
    //     })),
    //     Transform::default(),
    //     Name::new("Floor"),
    // ));

    // Environment
    commands.spawn((
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/ko-pvp-stage_003.glb")),
        ),
        RigidBody::Static,
        ColliderConstructorHierarchy::new(ColliderConstructor::TrimeshFromMesh),
        Transform {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(50.0),
        },
        Name::new("Environment"),
    ));

    // Light
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -std::f32::consts::FRAC_PI_4,
            -std::f32::consts::FRAC_PI_4,
            0.0,
        )),
        Name::new("Sun"),
    ));
}
