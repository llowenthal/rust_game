use bevy::{prelude::*, text::FontSize};

use super::components::GameplayHud;

use crate::{
    client::camera::LocalPlayer,
    client::hud::ability_icons::ability_icon_path,
    plugins::{AbilityId, EquipmentState},
};

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ActionBarSlot {
    pub index: usize,
}

#[derive(Component, Debug, Default, Clone, Copy)]
pub(crate) struct ActionBarSlotAbility {
    pub ability: Option<AbilityId>,
}

/// Text/icon placeholder used to show which ability occupies a slot.
#[derive(Component)]
pub(super) struct ActionBarAbilityText;

#[derive(Component)]
pub(super) struct ActionBarAbilityIcon;

#[derive(Component)]
pub(super) struct ActionBarAbilityIconImage;

pub(super) fn spawn_action_bar(commands: &mut Commands) {
    commands
        .spawn((
            GameplayHud,
            Node {
                position_type: PositionType::Absolute,

                bottom: px(24),
                left: percent(50),

                width: px(590),
                height: px(66),

                margin: UiRect::left(px(-295)),

                padding: UiRect::all(px(6)),

                column_gap: px(5),

                display: Display::Flex,

                flex_direction: FlexDirection::Row,

                justify_content: JustifyContent::Center,

                align_items: AlignItems::Center,

                border: UiRect::all(px(2)),

                border_radius: BorderRadius::all(px(5)),

                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.025, 0.035, 0.92)),
            BorderColor::all(Color::srgb(0.55, 0.42, 0.16)),
            Name::new("Action Bar"),
        ))
        .with_children(|bar| {
            for slot_number in 1..=10 {
                spawn_action_slot(bar, slot_number);
            }
        });
}

fn spawn_action_slot(bar: &mut ChildSpawnerCommands, slot_number: usize) {
    let key_label = if slot_number == 10 {
        "0".to_string()
    } else {
        slot_number.to_string()
    };

    bar.spawn((
        Button,
        ActionBarSlot {
            index: slot_number - 1,
        },
        ActionBarSlotAbility {
            ability: if slot_number == 1 {
                Some(AbilityId::AutoAttack)
            } else {
                None
            },
        },
        Node {
            position_type: PositionType::Relative,

            width: px(52),
            height: px(52),

            border: UiRect::all(px(2)),

            border_radius: BorderRadius::all(px(3)),

            ..default()
        },
        BackgroundColor(Color::srgb(0.08, 0.08, 0.10)),
        BorderColor::all(Color::srgb(0.35, 0.35, 0.40)),
        Name::new(format!("Action Slot {slot_number}")),
    ))
    .with_children(|slot| {
        slot.spawn((
            ActionBarAbilityIcon,
            Node {
                position_type: PositionType::Absolute,

                left: px(4),
                right: px(4),
                top: px(4),
                bottom: px(4),

                border_radius: BorderRadius::all(px(2)),

                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,

                ..default()
            },
            BackgroundColor(Color::srgb(0.14, 0.14, 0.19)),
            Name::new("Action Ability Icon"),
        ));

        slot.spawn((
            ActionBarAbilityText,
            Text::new(if slot_number == 1 { "A" } else { "" }),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),

                margin: UiRect {
                    left: px(-6),
                    top: px(-10),
                    ..default()
                },

                ..default()
            },
            Name::new("Action Ability Text"),
        ));

        slot.spawn((
            Text::new(key_label),
            TextFont {
                font_size: FontSize::Px(13.0),

                ..default()
            },
            TextColor(Color::WHITE),
            Node {
                position_type: PositionType::Absolute,

                right: px(4),
                bottom: px(2),

                ..default()
            },
            Name::new("Action Key Label"),
        ));
    });
}

pub(super) fn update_action_bar_icons(
    mut commands: Commands,

    asset_server: Res<AssetServer>,

    local_player: Query<Option<&EquipmentState>, With<LocalPlayer>>,

    slots: Query<(&ActionBarSlotAbility, &Children)>,

    icon_containers: Query<(), With<ActionBarAbilityIcon>>,

    existing_images: Query<Entity, With<ActionBarAbilityIconImage>>,

    mut ability_texts: Query<&mut Text, With<ActionBarAbilityText>>,
) {
    let equipment = local_player.single().ok().flatten();

    // Clear existing generated icon images.
    for entity in &existing_images {
        commands.entity(entity).despawn();
    }

    for (slot_ability, children) in &slots {
        let Some(ability) = slot_ability.ability else {
            for child in children.iter() {
                if let Ok(mut text) = ability_texts.get_mut(child) {
                    text.0.clear();
                }
            }

            continue;
        };

        let icon_path = ability_icon_path(ability, equipment);

        for child in children.iter() {
            // If this child is the icon container, put the
            // resolved image inside it.
            if icon_containers.get(child).is_ok() {
                if let Some(path) = icon_path {
                    commands.entity(child).with_children(|icon| {
                        icon.spawn((
                            ActionBarAbilityIconImage,
                            ImageNode::new(asset_server.load(path)),
                            Node {
                                width: px(42),
                                height: px(42),

                                ..default()
                            },
                        ));
                    });
                }
            }

            // Update the fallback text.
            if let Ok(mut text) = ability_texts.get_mut(child) {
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
    }
}
