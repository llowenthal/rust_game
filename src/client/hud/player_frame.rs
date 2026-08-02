use bevy::{prelude::*, text::FontSize};

use lightyear::prelude::{MessageSender, client::Client};

use crate::{
    client::{
        camera::LocalPlayer,
        hud::components::{
            GameplayHud, PlayerHealthBarFill, PlayerHealthFrame, PlayerHealthText, PlayerNameText,
        },
    },
    plugins::Health,
    shared::{ActorProfile, PlayerProfile, TargetRequest, TargetableId, TargetingChannel},
};

pub(super) fn spawn_player_frame(commands: &mut Commands) {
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
                PlayerNameText,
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

                    border_radius: BorderRadius::all(px(3),),

                    ..default()
                },
                BackgroundColor(Color::srgb(0.08, 0.015, 0.015,),),
                BorderColor::all(Color::srgb(0.20, 0.20, 0.20,),),
                Name::new("Health Bar Background",),
                children![
                    (
                        PlayerHealthBarFill,
                        Node {
                            position_type: PositionType::Absolute,

                            left: px(0),
                            top: px(0),

                            width: percent(100),

                            height: percent(100),

                            border_radius: BorderRadius::all(px(2),),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.65, 0.04, 0.04,),),
                        Name::new("Health Bar Fill",),
                    ),
                    (
                        PlayerHealthText,
                        Text::new("100 / 100",),
                        TextFont {
                            font_size: FontSize::Px(15.0,),

                            ..default()
                        },
                        TextColor(Color::WHITE,),
                        Node {
                            position_type: PositionType::Absolute,

                            width: percent(100),

                            height: percent(100),

                            justify_content: JustifyContent::Center,

                            align_items: AlignItems::Center,

                            ..default()
                        },
                        Name::new("Health Text",),
                    ),
                ],
            ),
        ],
    ));
}

/// Keeps the local player's HUD frame synchronized with the
/// server-authoritative replicated profile and health.
pub(super) fn update_player_frame(
    player_query: Query<(&ActorProfile, &Health), With<LocalPlayer>>,

    mut name_query: Query<&mut Text, (With<PlayerNameText>, Without<PlayerHealthText>)>,

    mut fill_query: Query<&mut Node, With<PlayerHealthBarFill>>,

    mut health_text_query: Query<&mut Text, (With<PlayerHealthText>, Without<PlayerNameText>)>,
) {
    let Ok((actor_profile, health)) = player_query.single() else {
        return;
    };

    if let Ok(mut name_text) = name_query.single_mut() {
        name_text.0 = actor_profile.display_name.clone();
    }

    if let Ok(mut fill) = fill_query.single_mut() {
        fill.width = percent(health.percentage() * 100.0);
    }

    if let Ok(mut health_text) = health_text_query.single_mut() {
        health_text.0 = format!("{:.0} / {:.0}", health.current, health.maximum,);
    }
}

/// Clicking the local player's HUD frame requests that the
/// authoritative server target the local player.
///
/// World-space clicking still excludes LocalPlayer, so the local
/// character model itself cannot be clicked to self-target.
pub(super) fn target_self_from_health_frame(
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
