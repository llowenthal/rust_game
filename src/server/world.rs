use avian3d::prelude::*;

use bevy::{gltf::GltfAssetLabel, prelude::*};

/// Loads the arena on the authoritative server and generates
/// static trimesh colliders from its mesh hierarchy.
pub(super) fn spawn_server_arena(mut commands: Commands, asset_server: Res<AssetServer>) {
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
        GlobalTransform::default(),
        Name::new("Server Arena Collision"),
    ));

    info!("SERVER: requested arena GLB collision scene");
}
