mod action_bar;
mod components;
mod player_frame;
mod spellbook;
mod target_frame;

use bevy::prelude::*;

use crate::states::GameState;

use spellbook::SpellbookPlugin;

use action_bar::spawn_action_bar;

use components::GameplayHud;

use player_frame::{spawn_player_frame, target_self_from_health_frame, update_player_frame};

use target_frame::{spawn_target_frame, update_target_frame};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SpellbookPlugin);

        app.add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_player_frame,
                    update_target_frame,
                    target_self_from_health_frame,
                )
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), despawn_hud);
    }
}

fn spawn_hud(mut commands: Commands) {
    spawn_player_frame(&mut commands);
    spawn_target_frame(&mut commands);
    spawn_action_bar(&mut commands);
}

fn despawn_hud(mut commands: Commands, hud_roots: Query<Entity, With<GameplayHud>>) {
    for entity in &hud_roots {
        commands.entity(entity).despawn();
    }
}
