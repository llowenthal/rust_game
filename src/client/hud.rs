use bevy::{prelude::*, text::FontSize};

use crate::{
    plugins::{Health, Player},
    states::GameState,
};

pub struct HudPlugin;

/// Marks the root entities belonging to the gameplay HUD.
///
/// All HUD roots are despawned when leaving GameState::Playing.
#[derive(Component)]
struct GameplayHud;

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct HealthText;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(
                Update,
                (test_health_keys, update_health_hud).run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), despawn_hud);
    }
}

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        GameplayHud,
        // Outer player frame.
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            left: px(20),

            width: px(280),
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(2)),

            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(6),

            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.90)),
        BorderColor::all(Color::srgb(0.55, 0.42, 0.16)),
        Name::new("Player Health Frame"),
        children![
            // Player name.
            (
                Text::new("Player"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Name::new("Player Name"),
            ),
            // Health bar background.
            (
                Node {
                    width: percent(100),
                    height: px(26),

                    border: UiRect::all(px(2)),

                    border_radius: BorderRadius::all(px(3)),

                    ..default()
                },
                BackgroundColor(Color::srgb(0.08, 0.015, 0.015),),
                BorderColor::all(Color::srgb(0.20, 0.20, 0.20),),
                Name::new("Health Bar Background"),
                children![
                    // Red health fill.
                    (
                        HealthBarFill,
                        Node {
                            position_type: PositionType::Absolute,

                            left: px(0),
                            top: px(0),

                            width: percent(100),
                            height: percent(100),

                            border_radius: BorderRadius::all(px(2)),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.65, 0.04, 0.04,),),
                        Name::new("Health Bar Fill"),
                    ),
                    // Health value shown over the fill.
                    (
                        HealthText,
                        Text::new("100 / 100"),
                        TextFont {
                            font_size: FontSize::Px(15.0),

                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            position_type: PositionType::Absolute,

                            width: percent(100),
                            height: percent(100),

                            justify_content: JustifyContent::Center,

                            align_items: AlignItems::Center,

                            ..default()
                        },
                        Name::new("Health Text"),
                    ),
                ],
            ),
        ],
    ));

    spawn_action_bar(&mut commands);
}

fn spawn_action_bar(commands: &mut Commands) {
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
        // Temporary placeholder icon.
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

        // Keyboard shortcut label.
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

/// Removes every gameplay HUD root.
///
/// Despawning recursively also removes all child UI entities.
fn despawn_hud(mut commands: Commands, hud_roots: Query<Entity, With<GameplayHud>>) {
    for entity in &hud_roots {
        commands.entity(entity).despawn();
    }
}

// Temporary health-bar testing controls.
fn test_health_keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<&mut Health, With<Player>>,
) {
    let Ok(mut health) = player_query.single_mut() else {
        return;
    };

    if keyboard.just_pressed(KeyCode::KeyH) {
        health.current = (health.current - 10.0).max(0.0);
    }

    if keyboard.just_pressed(KeyCode::KeyJ) {
        health.current = (health.current + 10.0).min(health.maximum);
    }
}

fn update_health_hud(
    player_query: Query<&Health, With<Player>>,

    mut fill_query: Query<&mut Node, (With<HealthBarFill>, Without<HealthText>)>,

    mut text_query: Query<&mut Text, (With<HealthText>, Without<HealthBarFill>)>,
) {
    let Ok(health) = player_query.single() else {
        return;
    };

    let Ok(mut fill_node) = fill_query.single_mut() else {
        return;
    };

    fill_node.width = percent(health.percentage() * 100.0);

    let Ok(mut health_text) = text_query.single_mut() else {
        return;
    };

    health_text.0 = format!("{:.0} / {:.0}", health.current, health.maximum,);
}
