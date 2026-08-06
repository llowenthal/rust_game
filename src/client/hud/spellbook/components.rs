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

/// Identifies the currently available spellbook categories.
///
/// The UI is designed to support up to eight tabs. Only General
/// is exposed for now. Future class-specific categories can replace
/// the reserved variants as those systems are implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum SpellbookTab {
    #[default]
    General,

    Reserved2,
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
