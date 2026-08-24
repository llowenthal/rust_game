use bevy::prelude::*;

use lightyear::prelude::{MessageSender, client::Client};

use crate::{
    plugins::{EquipmentItemKind, EquipmentSlot, InventoryItemKind, InventoryState},
    shared::{EquipInventoryItemRequest, InventoryChannel},
};

/// Marker for the root inventory window entity.
#[derive(Component)]
pub struct InventoryWindow;

/// Client-side open/closed state for the inventory window.
#[derive(Resource, Debug, Default)]
pub struct InventoryUiState {
    pub open: bool,
}

#[derive(Component, Default)]
pub struct InventoryGrid {
    pub rendered_capacity: usize,
}

#[derive(Component)]
pub struct InventoryBagSlots;

#[derive(Component)]
pub struct InventoryGoldText;

#[derive(Component, Debug, Clone, Copy)]
pub struct InventorySlotButton {
    pub combined_index: usize,
}

/// Toggles the inventory window with the B key.
pub fn toggle_inventory(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut ui_state: ResMut<InventoryUiState>,
) {
    if keyboard.just_pressed(KeyCode::KeyB) {
        ui_state.open = !ui_state.open;
    }
}

/// Spawns or despawns the inventory window to match InventoryUiState.
pub fn update_inventory_window(
    mut commands: Commands,
    ui_state: Res<InventoryUiState>,
    existing: Query<Entity, With<InventoryWindow>>,
) {
    let window_exists = !existing.is_empty();

    if ui_state.open && !window_exists {
        spawn_inventory_window(&mut commands);
    } else if !ui_state.open && window_exists {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_inventory_window(commands: &mut Commands) {
    let root = commands
        .spawn((
            InventoryWindow,
            Node {
                position_type: PositionType::Absolute,

                right: Val::Px(24.0),
                top: Val::Px(80.0),

                width: Val::Px(360.0),

                flex_direction: FlexDirection::Column,

                padding: UiRect::all(Val::Px(12.0)),

                row_gap: Val::Px(10.0),

                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.96)),
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Text::new("Inventory"),
            TextFont {
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ));

        parent.spawn((
            Text::new("Bags"),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ));

        parent.spawn((
            InventoryBagSlots,
            Node {
                width: Val::Percent(100.0),

                display: Display::Flex,
                flex_direction: FlexDirection::Row,

                column_gap: Val::Px(6.0),

                ..default()
            },
        ));

        parent.spawn((
            InventoryGrid::default(),
            Node {
                width: Val::Percent(100.0),

                min_height: Val::Px(240.0),

                display: Display::Grid,

                grid_template_columns: RepeatedGridTrack::flex(5, 1.0),

                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),

                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.04, 0.05, 0.75)),
        ));

        parent.spawn((
            InventoryGoldText,
            Text::new("Gold: --"),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ));
    });
}

pub fn update_inventory_contents(
    mut commands: Commands,

    inventory_state: Res<InventoryUiState>,

    inventories: Query<Ref<InventoryState>>,

    mut grids: Query<(Entity, &mut InventoryGrid)>,

    bag_slot_containers: Query<Entity, With<InventoryBagSlots>>,

    mut gold_texts: Query<&mut Text, With<InventoryGoldText>>,
) {
    if !inventory_state.open {
        return;
    }

    let Ok(inventory) = inventories.single() else {
        return;
    };

    let Ok((grid_entity, mut grid)) = grids.single_mut() else {
        return;
    };

    let Ok(bag_container) = bag_slot_containers.single() else {
        return;
    };

    let capacity = inventory.capacity();

    // Rebuild when:
    //
    // - the inventory window was just created
    // - bag capacity changed
    // - inventory contents changed
    let should_rebuild = grid.rendered_capacity != capacity || inventory.is_changed();

    if should_rebuild {
        // -------------------------------------------------
        // Combined inventory storage
        // -------------------------------------------------

        commands.entity(grid_entity).despawn_related::<Children>();

        commands.entity(grid_entity).with_children(|parent| {
            for index in 0..capacity {
                let item_name = inventory.item_at(index).map(|item| item.display_name());

                parent
                    .spawn((
                        Button,
                        InventorySlotButton {
                            combined_index: index,
                        },
                        Node {
                            width: Val::Px(48.0),
                            height: Val::Px(48.0),

                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,

                            padding: UiRect::all(Val::Px(3.0)),

                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.10, 0.11, 0.13, 1.0)),
                        Name::new(format!("Inventory Slot {}", index)),
                    ))
                    .with_children(|slot| {
                        if let Some(item_name) = item_name {
                            slot.spawn((
                                Text::new(item_name),
                                TextFont {
                                    font_size: FontSize::Px(10.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        }
                    });
            }
        });

        grid.rendered_capacity = capacity;

        // -------------------------------------------------
        // Equipped expansion bags
        // -------------------------------------------------

        commands.entity(bag_container).despawn_related::<Children>();

        commands.entity(bag_container).with_children(|parent| {
            for bag_index in 0..inventory.bags.len() {
                let bag_name = inventory.bags[bag_index]
                    .as_ref()
                    .map(|bag| bag.item.display_name());

                parent
                    .spawn((
                        Node {
                            width: Val::Px(64.0),
                            height: Val::Px(48.0),

                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,

                            padding: UiRect::all(Val::Px(3.0)),

                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.13, 0.14, 0.17, 1.0)),
                        Name::new(format!("Bag Slot {}", bag_index,)),
                    ))
                    .with_children(|slot| {
                        let text = bag_name.unwrap_or_else(|| format!("Bag {}", bag_index + 1));

                        slot.spawn((
                            Text::new(text),
                            TextFont {
                                font_size: FontSize::Px(10.0),

                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
            }
        });
    }

    // Gold can be cheap to refresh every frame while the
    // inventory is open.
    if let Ok(mut text) = gold_texts.single_mut() {
        **text = format!("Gold: {}", format_gold(inventory.gold),);
    }
}

fn format_gold(gold: u64) -> String {
    if gold >= 1_000_000 {
        let value = gold as f64 / 1_000_000.0;

        if value.fract() == 0.0 {
            format!("{value:.0}m")
        } else {
            format!("{value:.1}m")
        }
    } else if gold >= 100_000 {
        let value = gold as f64 / 1_000.0;

        if value.fract() == 0.0 {
            format!("{value:.0}k")
        } else {
            format!("{value:.1}k")
        }
    } else {
        gold.to_string()
    }
}

pub fn right_click_inventory_item(
    mouse: Res<ButtonInput<MouseButton>>,

    inventory_state: Res<InventoryUiState>,

    inventories: Query<&InventoryState>,

    slots: Query<(&Interaction, &InventorySlotButton)>,

    mut clients: Query<&mut MessageSender<EquipInventoryItemRequest>, With<Client>>,
) {
    if !inventory_state.open {
        return;
    }

    if !mouse.just_pressed(MouseButton::Right) {
        return;
    }

    let Ok(inventory) = inventories.single() else {
        return;
    };

    let Ok(mut sender) = clients.single_mut() else {
        warn!(
            "INVENTORY UI: no active \
         MessageSender<EquipInventoryItemRequest>"
        );

        return;
    };

    for (interaction, slot) in &slots {
        if *interaction != Interaction::Hovered {
            continue;
        }

        let Some(item) = inventory.item_at(slot.combined_index) else {
            continue;
        };

        let destination = match &item.kind {
            InventoryItemKind::Equipment(equipment) => {
                match equipment.kind {
                    EquipmentItemKind::Weapon(_) => EquipmentSlot::MainHand,

                    EquipmentItemKind::Shield => EquipmentSlot::OffHand,

                    // We will map armor/jewelry/trinkets when the
                    // equipment interface is implemented.
                    _ => {
                        continue;
                    }
                }
            }

            InventoryItemKind::Bag(_) => {
                // Bag right-click behavior comes later.
                continue;
            }
        };

        let request = EquipInventoryItemRequest {
            inventory_index: slot.combined_index,
            destination,
        };

        sender.send::<InventoryChannel>(request);

        info!(
            "INVENTORY UI: requested equip from slot {} to {:?}",
            slot.combined_index, destination,
        );
    }
}
