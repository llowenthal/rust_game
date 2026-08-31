use bevy::prelude::*;

/// Root entity of the spellbook window.
#[derive(Component)]
pub(super) struct SpellbookWindow;

/// Marks the spellbook close button.
#[derive(Component)]
pub(super) struct SpellbookCloseButton;

/// Marks one of the vertical spellbook tab buttons.
#[derive(Component)]
pub(super) struct SpellbookTabButton {
    pub tab: SpellbookTab,
}

/// Identifies the spellbook's UI categories.
///
/// General contains abilities shared independently of class.
///
/// ClassAbilities is a generic UI slot whose contents are determined
/// by the local player's class. For example, a Templar sees Templar
/// abilities here, while a Cleric will eventually see Cleric abilities.
///
/// The remaining slots are reserved for future spellbook categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum SpellbookTab {
    #[default]
    General,

    ClassAbilities,

    Reserved3,
    Reserved4,
    Reserved5,
    Reserved6,
    Reserved7,
    Reserved8,
}

/// Client-side spellbook UI state.
///
/// This controls presentation only. It does not determine which
/// abilities the authoritative server says the player knows.
#[derive(Resource)]
pub(super) struct SpellbookState {
    pub open: bool,
    pub selected_tab: SpellbookTab,
}

impl Default for SpellbookState {
    fn default() -> Self {
        Self {
            open: false,
            selected_tab: SpellbookTab::General,
        }
    }
}
