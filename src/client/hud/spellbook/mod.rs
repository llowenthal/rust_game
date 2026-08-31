mod components;
mod general;
mod window;

use bevy::prelude::*;

use crate::states::GameState;

use components::{SpellbookCloseButton, SpellbookState, SpellbookTabButton, SpellbookWindow};

use general::{SpellbookPage, spawn_ability_tooltip, update_ability_pages, update_ability_tooltip};

pub(super) struct SpellbookPlugin;

impl Plugin for SpellbookPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpellbookState>();

        app.add_systems(OnEnter(GameState::Playing), spawn_spellbook_ui);

        app.add_systems(
            Update,
            (
                toggle_spellbook,
                close_spellbook,
                switch_spellbook_tab,
                update_ability_pages,
                update_ability_tooltip,
            )
                .run_if(in_state(GameState::Playing)),
        );
    }
}

/// Toggles the spellbook with P.
///
/// This is only a client-side window toggle. It has no effect
/// on authoritative gameplay state.
fn toggle_spellbook(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<SpellbookState>,
    mut windows: Query<&mut Node, With<SpellbookWindow>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyP) {
        return;
    }

    state.open = !state.open;

    let Ok(mut node) = windows.single_mut() else {
        return;
    };

    node.display = if state.open {
        Display::Flex
    } else {
        Display::None
    };
}

fn close_spellbook(
    mut interactions: Query<&Interaction, (Changed<Interaction>, With<SpellbookCloseButton>)>,
    mut state: ResMut<SpellbookState>,
    mut windows: Query<&mut Node, With<SpellbookWindow>>,
) {
    for interaction in &mut interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        state.open = false;

        let Ok(mut node) = windows.single_mut() else {
            return;
        };

        node.display = Display::None;
    }
}

/// Switches between the General and Class Abilities pages.
///
/// SpellbookTab is purely a UI concept. The ClassAbilities page
/// determines which actual class ability category to show elsewhere.
fn switch_spellbook_tab(
    mut interactions: Query<(&Interaction, &SpellbookTabButton), Changed<Interaction>>,
    mut state: ResMut<SpellbookState>,
    mut pages: Query<(&SpellbookPage, &mut Node)>,
) {
    for (interaction, button) in &mut interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        state.selected_tab = button.tab;

        for (page, mut node) in &mut pages {
            node.display = if page.tab == button.tab {
                Display::Grid
            } else {
                Display::None
            };
        }
    }
}

fn spawn_spellbook_ui(mut commands: Commands) {
    window::spawn_spellbook(&mut commands);

    spawn_ability_tooltip(&mut commands);
}
