use bevy::prelude::*;

use enemy::EnemyPlugin;
use player::PlayerPlugin;
use world::WorldPlugin;

mod enemy;
mod player;
mod world;

pub use player::{Health, Player, PlayerOwner};

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((WorldPlugin, PlayerPlugin, EnemyPlugin));
    }
}
