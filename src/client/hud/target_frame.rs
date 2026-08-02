use bevy::{prelude::*, text::FontSize};

use crate::{
    client::{
        camera::LocalPlayer,
        hud::components::{
            GameplayHud, TargetFrame, TargetHealthBarFill, TargetHealthText, TargetNameText,
        },
    },
    plugins::Health,
    shared::{ActorProfile, CurrentTarget, TargetableId},
};

pub(super) fn spawn_target_frame(commands: &mut Commands) {
    commands.spawn((
        GameplayHud,
        TargetFrame,
        Node {
            position_type: PositionType::Absolute,

            top: px(20),

            // Player frame:
            // left 20 + width 280 + gap 20
            left: px(320),

            width: px(280),

            padding: UiRect::all(px(10)),

            border: UiRect::all(px(2)),

            // Hidden until a target is confirmed.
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
                Name::new("Target Name",),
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
                Name::new("Target Health Bar Background",),
                children![
                    (
                        TargetHealthBarFill,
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
                        Name::new("Target Health Bar Fill",),
                    ),
                    (
                        TargetHealthText,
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
                        Name::new("Target Health Text",),
                    ),
                ],
            ),
        ],
    ));
}

/// Updates the target HUD from the server-authoritative
/// CurrentTarget component.
pub(super) fn update_target_frame(
    local_player: Query<&CurrentTarget, With<LocalPlayer>>,

    targets: Query<(&TargetableId, &ActorProfile, &Health)>,

    mut frame_query: Query<&mut Node, (With<TargetFrame>, Without<TargetHealthBarFill>)>,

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

    let Some((_, actor_profile, health)) = targets.iter().find(|(id, _, _)| **id == target_id)
    else {
        frame.display = Display::None;
        return;
    };

    frame.display = Display::Flex;

    if let Ok(mut name) = name_query.single_mut() {
        name.0 = actor_profile.display_name.clone();
    }

    if let Ok(mut fill) = fill_query.single_mut() {
        fill.width = percent(health.percentage() * 100.0);
    }

    if let Ok(mut health_text) = health_text_query.single_mut() {
        health_text.0 = format!("{:.0} / {:.0}", health.current, health.maximum,);
    }
}
