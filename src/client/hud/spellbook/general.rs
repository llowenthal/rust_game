use bevy::window::PrimaryWindow;
use bevy::{prelude::*, text::FontSize};

use crate::{
    client::camera::LocalPlayer,
    plugins::{AbilityId, AbilityKind, AbilityLoadout, AbilityTab, CombatStats},
};

use crate::client::hud::components::GameplayHud;

const ABILITY_NAME_COLOR: Color = Color::srgb(0.95, 0.72, 0.15);

const ABILITY_SUBTEXT_COLOR: Color = Color::srgb(0.30, 0.22, 0.12);

const ABILITY_DESCRIPTION_COLOR: Color = Color::srgb(0.22, 0.16, 0.09);

const ACTIVE_ICON_BG: Color = Color::srgb(0.16, 0.12, 0.06);

const ACTIVE_ICON_BORDER: Color = Color::srgb(0.82, 0.62, 0.18);

const PASSIVE_ICON_BG: Color = Color::srgb(0.10, 0.095, 0.085);

const PASSIVE_ICON_BORDER: Color = Color::srgb(0.38, 0.34, 0.28);

/// Root container for the General spellbook page.
#[derive(Component)]
pub(super) struct GeneralSpellbookPage;

#[derive(Component)]
pub(super) struct SpellbookAbilityEntry {
    pub ability: AbilityId,
}

#[derive(Component)]
pub(super) struct SpellbookAbilityTooltip;

#[derive(Component)]
pub(super) struct SpellbookTooltipName;

#[derive(Component)]
pub(super) struct SpellbookTooltipBody;

/// Marks an individual ability entry.
///
/// These entities are rebuilt whenever the authoritative
/// AbilityLoadout changes.
#[derive(Component)]
pub(super) struct GeneralAbilityEntry;

/// Creates the empty General page.
///
/// The actual ability entries are populated later from the
/// replicated AbilityLoadout belonging to LocalPlayer.
pub(super) fn spawn_general_page(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        GeneralSpellbookPage,
        Node {
            width: percent(100),
            height: percent(100),

            display: Display::Grid,

            grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0)],

            column_gap: px(24),
            row_gap: px(18),

            padding: UiRect::all(px(18)),

            ..default()
        },
    ));
}

/// Rebuilds the General page from the authoritative
/// replicated AbilityLoadout.
///
/// The client does not decide which abilities the player knows.
/// It only displays the list replicated by the server.
pub(super) fn update_general_page(
    mut commands: Commands,

    local_player: Query<(&AbilityLoadout, Option<&CombatStats>), With<LocalPlayer>>,

    page_query: Query<Entity, With<GeneralSpellbookPage>>,

    existing_entries: Query<Entity, With<SpellbookAbilityEntry>>,

    // Cache what we last rendered.
    //
    // Including the page Entity means reconnecting / recreating
    // the HUD will correctly rebuild the spellbook even if the
    // player's loadout happens to be identical.
    mut last_rendered: Local<Option<(Entity, Vec<AbilityId>, Option<CombatStats>)>>,
) {
    let Ok((loadout, combat_stats)) = local_player.single() else {
        return;
    };

    let Ok(page_entity) = page_query.single() else {
        return;
    };

    let current_abilities = loadout.abilities.clone();

    let current_stats = combat_stats.copied();

    // Do nothing if the authoritative data and page are
    // identical to what is already displayed.
    if let Some((previous_page, previous_abilities, previous_stats)) = last_rendered.as_ref() {
        if *previous_page == page_entity
            && *previous_abilities == current_abilities
            && *previous_stats == current_stats
        {
            return;
        }
    }

    // Remove the old presentation entries.
    for entity in &existing_entries {
        commands.entity(entity).despawn();
    }

    commands.entity(page_entity).with_children(|page| {
        for ability in loadout.abilities_in_tab(AbilityTab::General) {
            spawn_ability_entry(page, ability, combat_stats);
        }
    });

    *last_rendered = Some((page_entity, current_abilities, current_stats));
}

fn spawn_ability_entry(
    parent: &mut ChildSpawnerCommands,
    ability: AbilityId,
    combat_stats: Option<&CombatStats>,
) {
    let definition = ability.definition();

    let (icon_background, icon_border) = match definition.kind {
        AbilityKind::Active => (ACTIVE_ICON_BG, ACTIVE_ICON_BORDER),

        AbilityKind::Passive => (PASSIVE_ICON_BG, PASSIVE_ICON_BORDER),
    };

    let stat_text =
        match ability {
            AbilityId::Block => combat_stats
                .map(|stats| format!("{:.2}% chance to block", stats.block_percentage(),)),

            AbilityId::Dodge => combat_stats
                .map(|stats| format!("{:.2}% chance to dodge", stats.dodge_percentage(),)),

            AbilityId::Parry => combat_stats
                .map(|stats| format!("{:.2}% chance to parry", stats.parry_percentage(),)),

            _ => None,
        };

    parent
        .spawn((
            Button,
            SpellbookAbilityEntry { ability },
            Node {
                min_height: px(82),

                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),

                ..default()
            },
        ))
        .with_children(|entry| {
            // Temporary ability icon.
            //
            // Real artwork can replace this later.
            entry
                .spawn((
                    Node {
                        width: px(48),
                        height: px(48),

                        border: UiRect::all(px(2)),
                        flex_shrink: 0.0,

                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,

                        ..default()
                    },
                    BackgroundColor(icon_background),
                    BorderColor::all(icon_border),
                ))
                .with_children(|icon| {
                    let marker = match definition.kind {
                        AbilityKind::Active => "A",
                        AbilityKind::Passive => "P",
                    };

                    icon.spawn((
                        Text::new(marker),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(match definition.kind {
                            AbilityKind::Active => ACTIVE_ICON_BORDER,

                            AbilityKind::Passive => PASSIVE_ICON_BORDER,
                        }),
                    ));
                });

            entry
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|text| {
                    // Ability name.
                    text.spawn((
                        Text::new(definition.name),
                        TextFont {
                            font_size: FontSize::Px(19.0),
                            ..default()
                        },
                        TextColor(ABILITY_NAME_COLOR),
                    ));

                    // Static metadata such as:
                    //
                    // Requires shield
                    // Requires Melee Weapon
                    // Attack every 2.4 seconds
                    // 8-30 yd range...
                    if !definition.subtext.is_empty() {
                        text.spawn((
                            Text::new(definition.subtext),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(ABILITY_SUBTEXT_COLOR),
                        ));
                    }

                    // Server-authoritative calculated value.
                    //
                    // Block / Dodge / Parry percentages come from the
                    // replicated CombatStats component.
                    if let Some(stat_text) = stat_text {
                        text.spawn((
                            Text::new(stat_text),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(ABILITY_SUBTEXT_COLOR),
                        ));
                    }

                    // Longer ability description.
                    if !definition.description.is_empty() {
                        text.spawn((
                            Text::new(definition.description),
                            TextFont {
                                font_size: FontSize::Px(11.0),
                                ..default()
                            },
                            TextColor(ABILITY_DESCRIPTION_COLOR),
                        ));
                    }
                });
        });
}

pub(super) fn spawn_ability_tooltip(commands: &mut Commands) {
    commands
        .spawn((
            GameplayHud,
            SpellbookAbilityTooltip,
            Node {
                position_type: PositionType::Absolute,

                left: px(0),
                top: px(0),

                width: px(280),

                display: Display::None,

                flex_direction: FlexDirection::Column,
                row_gap: px(5),

                padding: UiRect::all(px(10)),
                border: UiRect::all(px(2)),

                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.025, 0.03, 0.97)),
            BorderColor::all(Color::srgb(0.65, 0.52, 0.22)),
            ZIndex(200),
        ))
        .with_children(|tooltip| {
            tooltip.spawn((
                SpellbookTooltipName,
                Text::new("Ability"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.72, 0.15)),
            ));

            tooltip.spawn((
                SpellbookTooltipBody,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

pub(super) fn update_ability_tooltip(
    windows: Query<&Window, With<PrimaryWindow>>,

    ability_entries: Query<(&Interaction, &SpellbookAbilityEntry)>,

    local_player: Query<Option<&CombatStats>, With<LocalPlayer>>,

    mut tooltip_query: Query<&mut Node, With<SpellbookAbilityTooltip>>,

    mut name_query: Query<&mut Text, (With<SpellbookTooltipName>, Without<SpellbookTooltipBody>)>,

    mut body_query: Query<&mut Text, (With<SpellbookTooltipBody>, Without<SpellbookTooltipName>)>,
) {
    let Ok(mut tooltip) = tooltip_query.single_mut() else {
        return;
    };

    let hovered_ability = ability_entries.iter().find_map(|(interaction, entry)| {
        if *interaction == Interaction::Hovered {
            Some(entry.ability)
        } else {
            None
        }
    });

    let Some(ability) = hovered_ability else {
        tooltip.display = Display::None;
        return;
    };

    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor) = window.cursor_position() else {
        tooltip.display = Display::None;
        return;
    };

    let definition = ability.definition();

    let combat_stats = local_player.single().ok().flatten();

    tooltip.display = Display::Flex;

    // Slight offset prevents the tooltip itself from sitting
    // directly underneath the mouse pointer.
    tooltip.left = px(cursor.x + 18.0);

    tooltip.top = px(cursor.y + 18.0);

    if let Ok(mut name) = name_query.single_mut() {
        name.0 = definition.name.to_string();
    }

    let mut lines = Vec::<String>::new();

    if !definition.subtext.is_empty() {
        lines.push(definition.subtext.to_string());
    }

    match ability {
        AbilityId::Block => {
            if let Some(stats) = combat_stats {
                lines.push(format!("{:.2}% chance to block", stats.block_percentage(),));
            }
        }

        AbilityId::Dodge => {
            if let Some(stats) = combat_stats {
                lines.push(format!("{:.2}% chance to dodge", stats.dodge_percentage(),));
            }
        }

        AbilityId::Parry => {
            if let Some(stats) = combat_stats {
                lines.push(format!("{:.2}% chance to parry", stats.parry_percentage(),));
            }
        }

        _ => {}
    }

    if !definition.description.is_empty() {
        if !lines.is_empty() {
            lines.push(String::new());
        }

        lines.push(definition.description.to_string());
    }

    if let Ok(mut body) = body_query.single_mut() {
        body.0 = lines.join("\n");
    }
}
