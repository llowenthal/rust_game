mod ability_drag;
mod ability_icons;
mod components;
mod inventory;
mod player_frame;
mod spellbook;
mod target_frame;

use bevy::prelude::*;

use crate::states::GameState;

use spellbook::SpellbookPlugin;

pub(crate) mod action_bar;

use action_bar::{spawn_action_bar, update_action_bar_icons};

use ability_drag::{
    AbilityDragState, begin_ability_interaction, begin_action_bar_interaction, finish_ability_drag,
    spawn_ability_drag_ghost, update_ability_drag_ghost, update_ability_interaction,
};

use components::GameplayHud;

use player_frame::{spawn_player_frame, target_self_from_health_frame, update_player_frame};

use target_frame::{spawn_target_frame, update_target_frame};

use inventory::{
    InventoryUiState, right_click_inventory_item, toggle_inventory, update_inventory_contents,
    update_inventory_window,
};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SpellbookPlugin);

        app.init_resource::<InventoryUiState>();

        app.add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_player_frame,
                    update_target_frame,
                    target_self_from_health_frame,
                    begin_ability_interaction,
                    begin_action_bar_interaction,
                    update_ability_interaction,
                    update_ability_drag_ghost,
                    finish_ability_drag,
                    update_action_bar_icons,
                )
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), despawn_hud);

        app.add_systems(
            Update,
            (
                toggle_inventory,
                update_inventory_window,
                update_inventory_contents,
                right_click_inventory_item,
            )
                .chain(),
        );

        app.init_resource::<AbilityDragState>();
    }
}

fn spawn_hud(mut commands: Commands) {
    spawn_player_frame(&mut commands);
    spawn_target_frame(&mut commands);
    spawn_action_bar(&mut commands);
    spawn_ability_drag_ghost(&mut commands);
}

fn despawn_hud(mut commands: Commands, hud_roots: Query<Entity, With<GameplayHud>>) {
    for entity in &hud_roots {
        commands.entity(entity).despawn();
    }
}
