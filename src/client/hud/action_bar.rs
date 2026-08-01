use bevy::{prelude::*, text::FontSize};

use super::components::GameplayHud;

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
            Node {
                position_type: PositionType::Absolute,

                left: px(4),
                right: px(4),
                top: px(4),
                bottom: px(4),

                border_radius: BorderRadius::all(px(2)),

                ..default()
            },
            BackgroundColor(Color::srgb(0.14, 0.14, 0.19)),
            Name::new("Action Icon Placeholder"),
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
