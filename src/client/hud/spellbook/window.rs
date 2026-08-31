//src/client/hud/spellbook/window.rs
use bevy::{prelude::*, text::FontSize};

use super::{
    components::{SpellbookCloseButton, SpellbookTab, SpellbookTabButton, SpellbookWindow},
    general::spawn_ability_page,
};

use crate::client::hud::components::GameplayHud;

const FRAME_COLOR: Color = Color::srgb(0.08, 0.075, 0.065);
const FRAME_INNER_COLOR: Color = Color::srgb(0.18, 0.16, 0.13);

const PARCHMENT_COLOR: Color = Color::srgb(0.68, 0.49, 0.25);

const GOLD_COLOR: Color = Color::srgb(0.95, 0.72, 0.15);

/// Creates the spellbook.
///
/// The window starts hidden and is toggled by the spellbook systems.
pub(super) fn spawn_spellbook(commands: &mut Commands) {
    commands
        .spawn((
            GameplayHud,
            SpellbookWindow,
            Node {
                position_type: PositionType::Absolute,

                // Place the spellbook near the right side of the game window.
                right: px(30),
                top: percent(50),

                // About 30% narrower than the previous 620 px width.
                width: px(435),
                height: px(440),

                // Vertically center the spellbook.
                margin: UiRect {
                    top: px(-310),
                    ..default()
                },

                display: Display::None,

                flex_direction: FlexDirection::Column,

                border: UiRect::all(px(4)),
                padding: UiRect::all(px(5)),

                ..default()
            },
            BackgroundColor(FRAME_COLOR),
            BorderColor::all(Color::srgb(0.42, 0.38, 0.30)),
            ZIndex(100),
        ))
        .with_children(|window| {
            // ---------------------------------------------
            // Title bar
            // ---------------------------------------------

            window
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(42),

                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,

                        border: UiRect::bottom(px(2)),

                        ..default()
                    },
                    BackgroundColor(FRAME_INNER_COLOR),
                    BorderColor::all(Color::srgb(0.42, 0.38, 0.30)),
                ))
                .with_children(|title_bar| {
                    title_bar.spawn((
                        Text::new("Spellbook"),
                        TextFont {
                            font_size: FontSize::Px(23.0),
                            ..default()
                        },
                        TextColor(GOLD_COLOR),
                    ));

                    title_bar
                        .spawn((
                            Button,
                            SpellbookCloseButton,
                            Node {
                                position_type: PositionType::Absolute,

                                right: px(5),
                                top: px(5),

                                width: px(30),
                                height: px(30),

                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,

                                border: UiRect::all(px(2)),

                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.35, 0.04, 0.03)),
                            BorderColor::all(GOLD_COLOR),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new("X"),
                                TextFont {
                                    font_size: FontSize::Px(19.0),
                                    ..default()
                                },
                                TextColor(GOLD_COLOR),
                            ));
                        });
                });

            // ---------------------------------------------
            // Book body
            // ---------------------------------------------

            window
                .spawn(Node {
                    width: percent(100),
                    flex_grow: 1.0,

                    flex_direction: FlexDirection::Row,

                    ..default()
                })
                .with_children(|body| {
                    // Parchment page.
                    body.spawn((
                        Node {
                            flex_grow: 1.0,
                            height: percent(100),

                            border: UiRect::all(px(3)),

                            overflow: Overflow::clip(),

                            ..default()
                        },
                        BackgroundColor(PARCHMENT_COLOR),
                        BorderColor::all(Color::srgb(0.32, 0.21, 0.10)),
                    ))
                    .with_children(|page| {
                        spawn_ability_page(page, SpellbookTab::General);
                        spawn_ability_page(page, SpellbookTab::ClassAbilities);
                    });

                    // -------------------------------------
                    // Right-side tabs
                    // -------------------------------------

                    body.spawn(Node {
                        width: px(62),
                        height: percent(100),

                        padding: UiRect::new(px(6), px(0), px(12), px(0)),

                        flex_direction: FlexDirection::Column,

                        row_gap: px(8),

                        ..default()
                    })
                    .with_children(|tabs| {
                        spawn_general_tab(tabs);
                        spawn_class_abilities_tab(tabs);
                    });
                });
        });
}

pub(super) fn spawn_spellbook_system(mut commands: Commands) {
    spawn_spellbook(&mut commands);
}

fn spawn_general_tab(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Button,
            SpellbookTabButton {
                tab: SpellbookTab::General,
            },
            Node {
                width: px(54),
                height: px(54),

                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,

                border: UiRect::all(px(3)),

                ..default()
            },
            BackgroundColor(Color::srgb(0.18, 0.16, 0.12)),
            BorderColor::all(GOLD_COLOR),
        ))
        .with_children(|tab| {
            // Temporary General-tab icon.
            tab.spawn((
                Text::new("G"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(GOLD_COLOR),
            ));
        });
}

fn spawn_class_abilities_tab(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Button,
            SpellbookTabButton {
                tab: SpellbookTab::ClassAbilities,
            },
            Node {
                width: px(54),
                height: px(54),

                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,

                border: UiRect::all(px(3)),

                ..default()
            },
            BackgroundColor(Color::srgb(0.18, 0.16, 0.12)),
            BorderColor::all(GOLD_COLOR),
        ))
        .with_children(|tab| {
            // Temporary class-abilities tab icon.
            tab.spawn((
                Text::new("C"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(GOLD_COLOR),
            ));
        });
}
