//src/plugins/enemies/components.rs
use bevy::prelude::*;

/// Marks a gameplay entity as an enemy.
///
/// Specific enemy types such as Goblin, Skeleton, etc. will add
/// their own marker components alongside this one.
#[derive(Component, Debug, Default)]
pub struct Enemy;
