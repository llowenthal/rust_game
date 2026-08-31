//src/client/hud/spellbook/general.rs
use bevy::window::PrimaryWindow;
use bevy::{prelude::*, text::FontSize};

use crate::{
    client::camera::LocalPlayer,
    plugins::{AbilityId, AbilityKind, AbilityLoadout, AbilityTab, CharacterStats, EquipmentState},
    shared::PlayerProfile,
};

use super::components::SpellbookTab;

use crate::client::hud::ability_drag::DraggableAbility;

use crate::client::hud::components::GameplayHud;

use crate::client::hud::ability_icons::ability_icon_path;

const ABILITY_NAME_COLOR: Color = Color::srgb(0.95, 0.72, 0.15);

const ACTIVE_ICON_BG: Color = Color::srgb(0.16, 0.12, 0.06);

const ACTIVE_ICON_BORDER: Color = Color::srgb(0.82, 0.62, 0.18);

const PASSIVE_ICON_BG: Color = Color::srgb(0.10, 0.095, 0.085);

const PASSIVE_ICON_BORDER: Color = Color::srgb(0.38, 0.34, 0.28);

#[derive(Component)]
pub(super) struct SpellbookPage {
    pub tab: SpellbookTab,
}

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
pub(super) struct SpellbookAbilityRow;

/// Creates an empty spellbook page.
///
/// The actual abilities are populated later from the authoritative
/// AbilityLoadout belonging to LocalPlayer.
pub(super) fn spawn_ability_page(parent: &mut ChildSpawnerCommands, tab: SpellbookTab) {
    parent.spawn((
        SpellbookPage { tab },
        Node {
            width: percent(100),
            height: percent(100),

            display: if tab == SpellbookTab::General {
                Display::Grid
            } else {
                Display::None
            },

            grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::flex(1.0)],

            column_gap: px(24),
            row_gap: px(18),

            padding: UiRect::all(px(18)),

            ..default()
        },
    ));
}

/// Rebuilds all spellbook pages from the authoritative replicated
/// AbilityLoadout.
///
/// General abilities appear on the General page.
///
/// The Class Abilities page dynamically displays the ability category
/// belonging to the player's current class.
pub(super) fn update_ability_pages(
    mut commands: Commands,

    local_player: Query<
        (
            &AbilityLoadout,
            &PlayerProfile,
            Option<&CharacterStats>,
            Option<&EquipmentState>,
        ),
        With<LocalPlayer>,
    >,

    asset_server: Res<AssetServer>,

    page_query: Query<(Entity, &SpellbookPage)>,

    existing_entries: Query<Entity, With<SpellbookAbilityRow>>,

    // Cache what we last rendered so the spellbook is only rebuilt
    // when relevant replicated data changes.
    mut last_rendered: Local<
        Option<(
            Vec<AbilityId>,
            AbilityTab,
            Option<CharacterStats>,
            Option<EquipmentState>,
        )>,
    >,
) {
    let Ok((loadout, player_profile, character_stats, equipment)) = local_player.single() else {
        return;
    };

    let current_abilities = loadout.abilities.clone();
    let current_class_tab = player_profile.class.ability_tab();
    let current_stats = character_stats.copied();
    let current_equipment = equipment.cloned();

    if let Some((previous_abilities, previous_class_tab, previous_stats, previous_equipment)) =
        last_rendered.as_ref()
    {
        if *previous_abilities == current_abilities
            && *previous_class_tab == current_class_tab
            && *previous_stats == current_stats
            && *previous_equipment == current_equipment
        {
            return;
        }
    }

    // Remove the old presentation entries from every page.
    for entity in &existing_entries {
        commands.entity(entity).despawn();
    }

    // Populate each page according to its UI role.
    for (page_entity, spellbook_page) in &page_query {
        let ability_tab = match spellbook_page.tab {
            SpellbookTab::General => AbilityTab::General,

            SpellbookTab::ClassAbilities => player_profile.class.ability_tab(),

            // Reserved UI tabs currently have no abilities.
            _ => continue,
        };

        commands.entity(page_entity).with_children(|page| {
            for ability in loadout.abilities_in_tab(ability_tab) {
                spawn_ability_entry(page, ability, character_stats, equipment, &asset_server);
            }
        });
    }

    *last_rendered = Some((
        current_abilities,
        current_class_tab,
        current_stats,
        current_equipment,
    ));
}

fn spawn_ability_entry(
    parent: &mut ChildSpawnerCommands,
    ability: AbilityId,
    character_stats: Option<&CharacterStats>,
    equipment: Option<&EquipmentState>,
    asset_server: &AssetServer,
) {
    let definition = ability.definition();

    let (icon_background, icon_border) = match definition.kind {
        AbilityKind::Active => (ACTIVE_ICON_BG, ACTIVE_ICON_BORDER),

        AbilityKind::Passive => (PASSIVE_ICON_BG, PASSIVE_ICON_BORDER),
    };

    // -----------------------------------------------------
    // Ability row
    // -----------------------------------------------------
    //
    // The row itself is NOT interactive.
    //
    // Only the icon receives Button / SpellbookAbilityEntry,
    // so hovering or dragging the text does nothing.
    parent
        .spawn((
            SpellbookAbilityRow,
            Node {
                min_height: px(64),

                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),

                ..default()
            },
        ))
        .with_children(|entry| {
            // -------------------------------------------------
            // Interactive ability icon
            // -------------------------------------------------

            let mut icon = entry.spawn((
                Button,
                SpellbookAbilityEntry { ability },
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
            ));

            // Only active abilities may be dragged.
            if definition.kind == AbilityKind::Active {
                icon.insert(DraggableAbility { ability });
            }

            icon.with_children(|icon| {
                if let Some(icon_path) = ability_icon_path(ability, equipment) {
                    icon.spawn((
                        ImageNode::new(asset_server.load(icon_path)),
                        Node {
                            width: px(42),
                            height: px(42),

                            ..default()
                        },
                    ));

                    return;
                }

                // Fallback when no specific icon exists.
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

            // -------------------------------------------------
            // Ability name
            // -------------------------------------------------
            //
            // This is display-only. It does not respond to
            // hover, click, or drag.
            entry.spawn((
                Text::new(definition.name),
                TextFont {
                    font_size: FontSize::Px(19.0),
                    ..default()
                },
                TextColor(ABILITY_NAME_COLOR),
            ));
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

    local_player: Query<Option<&CharacterStats>, With<LocalPlayer>>,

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

    let character_stats = local_player.single().ok().flatten();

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
            if let Some(stats) = character_stats {
                lines.push(format!("Block Rating: {:.0}", stats.block,));
            }
        }

        AbilityId::Dodge => {
            if let Some(stats) = character_stats {
                lines.push(format!("Dodge Rating: {:.0}", stats.secondary.dodge,));
            }
        }

        AbilityId::Parry => {
            if let Some(stats) = character_stats {
                lines.push(format!("Parry Rating: {:.0}", stats.secondary.parry,));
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
