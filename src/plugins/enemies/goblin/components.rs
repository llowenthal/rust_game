use bevy::prelude::*;

/// Marks an enemy as a goblin.
///
/// Goblins still share the generic Enemy and Combatant components.
/// This marker is only for goblin-specific behavior and visuals.
#[derive(Component, Debug, Default)]
pub struct Goblin;
