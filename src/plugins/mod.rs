use bevy::prelude::*;

use camera::CameraPlugin;
use enemy::EnemyPlugin;
use hud::HudPlugin;
use player::PlayerPlugin;
use world::WorldPlugin;

mod camera;
mod enemy;
mod hud;
mod player;
mod world;

pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            WorldPlugin,
            PlayerPlugin,
            EnemyPlugin,
            CameraPlugin,
            HudPlugin,
        ));
    }
}
