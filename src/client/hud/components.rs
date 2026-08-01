use bevy::prelude::*;

/// Marks root-level gameplay HUD entities.
///
/// Every root carrying this component is removed when leaving
/// GameState::Playing.
#[derive(Component)]
pub(super) struct GameplayHud;

// ---------------------------------------------------------
// Local player frame
// ---------------------------------------------------------

#[derive(Component)]
pub(super) struct PlayerHealthFrame;

#[derive(Component)]
pub(super) struct PlayerHealthBarFill;

#[derive(Component)]
pub(super) struct PlayerHealthText;

// ---------------------------------------------------------
// Target frame
// ---------------------------------------------------------

#[derive(Component)]
pub(super) struct TargetFrame;

#[derive(Component)]
pub(super) struct TargetNameText;

#[derive(Component)]
pub(super) struct TargetHealthBarFill;

#[derive(Component)]
pub(super) struct TargetHealthText;

#[derive(Component)]
pub(super) struct PlayerNameText;
