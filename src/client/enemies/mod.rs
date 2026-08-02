mod goblin;

use bevy::prelude::*;

use goblin::add_goblin_visual;

pub struct EnemyClientPlugin;

impl Plugin for EnemyClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(add_goblin_visual);
    }
}
