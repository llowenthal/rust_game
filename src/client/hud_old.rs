use bevy::{prelude::*, text::FontSize};

use crate::{
    client::camera::LocalPlayer,
    plugins::Health,
    shared::{CurrentTarget, TargetRequest, TargetableId, TargetingChannel},
    states::GameState,
};

use lightyear::prelude::{MessageSender, client::Client};

#[derive(Component)]
struct PlayerHealthFrame;

pub struct HudPlugin;

/// Marks root entities belonging to the gameplay HUD.
#[derive(Component)]
struct GameplayHud;

// ---------------------------------------------------------
// Local player frame
// ---------------------------------------------------------

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct HealthText;

// ---------------------------------------------------------
// Target frame
// ---------------------------------------------------------

#[derive(Component)]
struct TargetFrame;

#[derive(Component)]
struct TargetNameText;

#[derive(Component)]
struct TargetHealthBarFill;

#[derive(Component)]
struct TargetHealthText;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_health_hud,
                    update_target_hud,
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

// ---------------------------------------------------------
// Player health frame
// ---------------------------------------------------------

fn spawn_player_frame(commands: &mut Commands) {
    commands.spawn((
        GameplayHud,
        PlayerHealthFrame,
        Button,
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
            (
                Text::new("Player"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Name::new("Player Name"),
            ),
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
                        BackgroundColor(Color::srgb(0.65, 0.04, 0.04),),
                        Name::new("Health Bar Fill"),
                    ),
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
}

// ---------------------------------------------------------
// Target frame
// ---------------------------------------------------------

fn spawn_target_frame(commands: &mut Commands) {
    commands.spawn((
        GameplayHud,
        TargetFrame,
        // Hidden until the server confirms a target.
        Node {
            position_type: PositionType::Absolute,

            top: px(20),

            // Player frame begins at 20 and is 280 wide.
            // This leaves a 20-pixel gap.
            left: px(320),

            width: px(280),

            padding: UiRect::all(px(10)),
            border: UiRect::all(px(2)),

            display: Display::None,
            flex_direction: FlexDirection::Column,
            row_gap: px(6),

            border_radius: BorderRadius::all(px(5)),

            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.90)),
        BorderColor::all(Color::srgb(0.55, 0.42, 0.16)),
        Name::new("Target Frame"),
        children![
            (
                TargetNameText,
                Text::new("Target"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Name::new("Target Name"),
            ),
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
                Name::new("Target Health Bar Background"),
                children![
                    (
                        TargetHealthBarFill,
                        Node {
                            position_type: PositionType::Absolute,

                            left: px(0),
                            top: px(0),

                            width: percent(100),
                            height: percent(100),

                            border_radius: BorderRadius::all(px(2)),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.65, 0.04, 0.04),),
                        Name::new("Target Health Bar Fill",),
                    ),
                    (
                        TargetHealthText,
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
                        Name::new("Target Health Text"),
                    ),
                ],
            ),
        ],
    ));
}

// ---------------------------------------------------------
// Action bar
// ---------------------------------------------------------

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

// ---------------------------------------------------------
// HUD cleanup
// ---------------------------------------------------------

fn despawn_hud(mut commands: Commands, hud_roots: Query<Entity, With<GameplayHud>>) {
    for entity in &hud_roots {
        commands.entity(entity).despawn();
    }
}

// ---------------------------------------------------------
// Local player health
// ---------------------------------------------------------

fn update_health_hud(
    player_query: Query<&Health, With<LocalPlayer>>,

    mut fill_query: Query<&mut Node, (With<HealthBarFill>, Without<TargetHealthBarFill>)>,

    mut text_query: Query<&mut Text, (With<HealthText>, Without<TargetHealthText>)>,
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

// ---------------------------------------------------------
// Current target
// ---------------------------------------------------------

fn update_target_hud(
    local_player: Query<&CurrentTarget, With<LocalPlayer>>,

    targets: Query<(&TargetableId, &Health)>,

    mut frame_query: Query<&mut Node, With<TargetFrame>>,

    mut name_query: Query<&mut Text, (With<TargetNameText>, Without<TargetHealthText>)>,

    mut fill_query: Query<&mut Node, (With<TargetHealthBarFill>, Without<TargetFrame>)>,

    mut health_text_query: Query<&mut Text, (With<TargetHealthText>, Without<TargetNameText>)>,
) {
    let Ok(mut frame) = frame_query.single_mut() else {
        return;
    };

    let Ok(current_target) = local_player.single() else {
        frame.display = Display::None;
        return;
    };

    let Some(target_id) = current_target.0 else {
        frame.display = Display::None;
        return;
    };

    let Some((_, health)) = targets.iter().find(|(id, _)| **id == target_id) else {
        // The server says we have a target, but that entity
        // is not currently replicated to this client.
        frame.display = Display::None;
        return;
    };

    frame.display = Display::Flex;

    if let Ok(mut name_text) = name_query.single_mut() {
        // For players we currently derive the display name
        // from TargetableId.
        //
        // Later we can replace this with a replicated
        // TargetName/DisplayName component so NPCs can have
        // names like "Goblin" or "Dragon".
        name_text.0 = format!("Player {}", target_id.0);
    }

    if let Ok(mut fill) = fill_query.single_mut() {
        fill.width = percent(health.percentage() * 100.0);
    }

    if let Ok(mut health_text) = health_text_query.single_mut() {
        health_text.0 = format!("{:.0} / {:.0}", health.current, health.maximum,);
    }
}

fn target_self_from_health_frame(
    interactions: Query<&Interaction, (Changed<Interaction>, With<PlayerHealthFrame>)>,

    local_player: Query<&TargetableId, With<LocalPlayer>>,

    mut sender: Query<&mut MessageSender<TargetRequest>, With<Client>>,
) {
    let Ok(local_target_id) = local_player.single() else {
        return;
    };

    let Ok(mut sender) = sender.single_mut() else {
        return;
    };

    for interaction in &interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        sender.send::<TargetingChannel>(TargetRequest {
            target: Some(*local_target_id),
        });

        info!("TARGETING: requested self-target {:?}", local_target_id,);
    }
}
