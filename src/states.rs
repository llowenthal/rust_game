use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Loading,

    /// Shows the server-address input and Connect button.
    ConnectScreen,

    /// Active gameplay after the client connects successfully.
    Playing,
}
