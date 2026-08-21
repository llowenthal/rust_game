use bevy::{prelude::*, text::FontSize, window::PrimaryWindow};

use crate::{
    client::{
        ability_input::queue_ability, camera::LocalPlayer, hud::ability_icons::ability_icon_path,
        input::PendingPlayerInput,
    },
    plugins::{AbilityId, EquipmentState},
};

use super::action_bar::{ActionBarSlot, ActionBarSlotAbility};

use super::components::GameplayHud;

/// Attached only to active spellbook abilities.
///
/// Passive abilities never receive this component and therefore
/// cannot begin a drag operation.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct DraggableAbility {
    pub ability: AbilityId,
}

/// Floating UI element shown while dragging an ability.
#[derive(Component)]
pub(super) struct AbilityDragGhost;

/// Text inside the floating drag indicator.
#[derive(Component)]
pub(super) struct AbilityDragGhostText;

#[derive(Component)]
pub(super) struct AbilityDragGhostImage;

const DRAG_HOLD_SECONDS: f32 = 0.18;
const DRAG_DISTANCE: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DragSource {
    Spellbook,
    ActionBar(usize),
}

#[derive(Resource, Debug, Default)]
pub(super) enum AbilityDragState {
    #[default]
    Idle,

    Pending {
        ability: AbilityId,
        source: DragSource,
        elapsed: f32,
        start_cursor: Vec2,
    },

    Dragging {
        ability: AbilityId,
        source: DragSource,
    },
}

/// Spawn one floating icon that follows the mouse during a drag.
pub(super) fn spawn_ability_drag_ghost(commands: &mut Commands) {
    commands
        .spawn((
            GameplayHud,
            AbilityDragGhost,
            Node {
                position_type: PositionType::Absolute,

                left: px(0),
                top: px(0),

                width: px(48),
                height: px(48),

                display: Display::None,

                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,

                border: UiRect::all(px(2)),

                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.10, 0.08, 0.92)),
            BorderColor::all(Color::srgb(0.82, 0.62, 0.18)),
            ZIndex(300),
        ))
        .with_children(|ghost| {
            ghost.spawn((
                AbilityDragGhostText,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/// Begins dragging when an active spellbook entry is pressed.
pub(super) fn begin_ability_interaction(
    entries: Query<(&Interaction, &DraggableAbility), Changed<Interaction>>,

    windows: Query<&Window, With<PrimaryWindow>>,

    mut drag_state: ResMut<AbilityDragState>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor) = window.cursor_position() else {
        return;
    };

    for (interaction, draggable) in &entries {
        if *interaction != Interaction::Pressed {
            continue;
        }

        *drag_state = AbilityDragState::Pending {
            ability: draggable.ability,
            source: DragSource::Spellbook,
            elapsed: 0.0,
            start_cursor: cursor,
        };
    }
}

/// Begins an ability interaction from an occupied action-bar slot.
///
/// This uses the same Pending -> Dragging state machine as spellbook
/// abilities, so a quick click activates while a hold/move begins drag.
pub(super) fn begin_action_bar_interaction(
    slots: Query<(&Interaction, &ActionBarSlot, &ActionBarSlotAbility), Changed<Interaction>>,

    windows: Query<&Window, With<PrimaryWindow>>,

    mut drag_state: ResMut<AbilityDragState>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor) = window.cursor_position() else {
        return;
    };

    for (interaction, slot, slot_ability) in &slots {
        if *interaction != Interaction::Pressed {
            continue;
        }

        let Some(ability) = slot_ability.ability else {
            // Clicking an empty slot does nothing.
            continue;
        };

        *drag_state = AbilityDragState::Pending {
            ability,
            source: DragSource::ActionBar(slot.index),
            elapsed: 0.0,
            start_cursor: cursor,
        };
    }
}

pub(super) fn update_ability_interaction(
    time: Res<Time>,

    mouse: Res<ButtonInput<MouseButton>>,

    windows: Query<&Window, With<PrimaryWindow>>,

    mut drag_state: ResMut<AbilityDragState>,

    mut pending_input: ResMut<PendingPlayerInput>,
) {
    let AbilityDragState::Pending {
        ability,
        source,
        elapsed,
        start_cursor,
    } = &mut *drag_state
    else {
        return;
    };

    let ability = *ability;
    let source = *source;

    // A quick release means "use this ability".
    if mouse.just_released(MouseButton::Left) {
        queue_ability(&mut pending_input, ability);

        *drag_state = AbilityDragState::Idle;

        return;
    }

    *elapsed += time.delta_secs();

    let moved_far_enough = windows
        .single()
        .ok()
        .and_then(Window::cursor_position)
        .is_some_and(|cursor| cursor.distance(*start_cursor) >= DRAG_DISTANCE);

    let held_long_enough = *elapsed >= DRAG_HOLD_SECONDS;

    if moved_far_enough || held_long_enough {
        *drag_state = AbilityDragState::Dragging { ability, source };
    }
}

/// Keeps the floating drag icon underneath the cursor.
pub(super) fn update_ability_drag_ghost(
    mut commands: Commands,

    windows: Query<&Window, With<PrimaryWindow>>,

    asset_server: Res<AssetServer>,

    local_player: Query<Option<&EquipmentState>, With<LocalPlayer>>,

    drag_state: Res<AbilityDragState>,

    mut ghost_query: Query<(Entity, &mut Node), With<AbilityDragGhost>>,

    existing_images: Query<Entity, With<AbilityDragGhostImage>>,

    mut text_query: Query<&mut Text, With<AbilityDragGhostText>>,
) {
    let Ok((ghost_entity, mut ghost)) = ghost_query.single_mut() else {
        return;
    };

    // Remove any image left over from the previous frame.
    for entity in &existing_images {
        commands.entity(entity).despawn();
    }

    let AbilityDragState::Dragging { ability, .. } = *drag_state else {
        ghost.display = Display::None;
        return;
    };

    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor) = window.cursor_position() else {
        ghost.display = Display::None;
        return;
    };

    let equipment = local_player.single().ok().flatten();

    let icon_path = ability_icon_path(ability, equipment);

    ghost.display = Display::Flex;

    // The drag ghost is 48x48, so subtract half of that
    // from the cursor position to center it on the pointer.
    ghost.left = px(cursor.x - 24.0);
    ghost.top = px(cursor.y - 24.0);

    // -----------------------------------------------------
    // Image
    // -----------------------------------------------------

    if let Some(path) = icon_path {
        commands.entity(ghost_entity).with_children(|ghost| {
            ghost.spawn((
                AbilityDragGhostImage,
                ImageNode::new(asset_server.load(path)),
                Node {
                    width: px(42),
                    height: px(42),

                    ..default()
                },
            ));
        });
    }

    // -----------------------------------------------------
    // Text fallback
    // -----------------------------------------------------

    if let Ok(mut text) = text_query.single_mut() {
        text.0 = if icon_path.is_some() {
            String::new()
        } else {
            ability
                .definition()
                .name
                .chars()
                .next()
                .unwrap_or('?')
                .to_string()
        };
    }
}

pub(super) fn finish_ability_drag(
    mouse: Res<ButtonInput<MouseButton>>,

    mut drag_state: ResMut<AbilityDragState>,

    mut slots: Query<(&Interaction, &ActionBarSlot, &mut ActionBarSlotAbility)>,
) {
    if !mouse.just_released(MouseButton::Left) {
        return;
    }

    let AbilityDragState::Dragging { ability, source } = *drag_state else {
        return;
    };

    // First determine which action-bar slot the cursor
    // was released over.
    let target_index = slots.iter().find_map(|(interaction, slot, _)| {
        if matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            Some(slot.index)
        } else {
            None
        }
    });

    let Some(target_index) = target_index else {
        // Dragging from the spellbook to empty space just cancels.
        //
        // Dragging from the action bar to empty space removes the
        // ability from its original slot.
        if let DragSource::ActionBar(source_index) = source {
            for (_, slot, mut slot_ability) in &mut slots {
                if slot.index != source_index {
                    continue;
                }

                slot_ability.ability = None;

                info!("ACTION BAR: cleared slot {}", source_index,);

                break;
            }
        }

        *drag_state = AbilityDragState::Idle;

        return;
    };

    match source {
        // -------------------------------------------------
        // Spellbook -> action bar
        // -------------------------------------------------
        //
        // Spellbook abilities are copied onto the bar.
        DragSource::Spellbook => {
            for (_, slot, mut slot_ability) in &mut slots {
                if slot.index != target_index {
                    continue;
                }

                slot_ability.ability = Some(ability);

                info!("ACTION BAR: copied {:?} to slot {}", ability, target_index,);

                break;
            }
        }

        // -------------------------------------------------
        // Action bar -> action bar
        // -------------------------------------------------
        //
        // Moving onto an occupied slot swaps the abilities.
        DragSource::ActionBar(source_index) => {
            // Dropping back onto the same slot changes nothing.
            if source_index == target_index {
                *drag_state = AbilityDragState::Idle;
                return;
            }

            // Remember whatever was already in the target.
            let mut target_previous_ability = None;

            for (_, slot, mut slot_ability) in &mut slots {
                if slot.index != target_index {
                    continue;
                }

                target_previous_ability = slot_ability.ability;

                slot_ability.ability = Some(ability);

                break;
            }

            // Put the target's previous ability into the source slot.
            //
            // If the target was empty, this clears the source slot,
            // producing a normal move.
            for (_, slot, mut slot_ability) in &mut slots {
                if slot.index != source_index {
                    continue;
                }

                slot_ability.ability = target_previous_ability;

                break;
            }

            info!(
                "ACTION BAR: moved {:?} from slot {} to slot {}",
                ability, source_index, target_index,
            );
        }
    }

    *drag_state = AbilityDragState::Idle;
}
