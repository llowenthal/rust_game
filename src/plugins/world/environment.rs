use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

//use super::components::Ground;

pub(super) fn spawn_environment(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        //Ground,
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
}
