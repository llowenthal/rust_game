use std::net::SocketAddr;

use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    text::FontSize,
};

use lightyear::prelude::{Connected, Disconnected};

use crate::{shared::network::SERVER_PORT, states::GameState};

use super::network::start_client;

pub struct ConnectScreenPlugin;

impl Plugin for ConnectScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConnectScreenState>()
            .add_systems(OnEnter(GameState::ConnectScreen), spawn_connect_screen)
            .add_systems(
                Update,
                (
                    handle_connect_screen_input,
                    update_connect_screen_text,
                    handle_connection_success,
                    handle_connection_failure,
                )
                    .run_if(in_state(GameState::ConnectScreen)),
            )
            .add_systems(OnExit(GameState::ConnectScreen), despawn_connect_screen);
    }
}

/// Editable connection-screen data.
#[derive(Resource, Debug)]
struct ConnectScreenState {
    address: String,
    status: String,
    connecting: bool,
}

impl Default for ConnectScreenState {
    fn default() -> Self {
        Self {
            address: format!("127.0.0.1:{SERVER_PORT}"),
            status: "Enter a server address.".to_string(),
            connecting: false,
        }
    }
}

/// Root entity for the connection splash screen.
#[derive(Component)]
struct ConnectScreenRoot;

/// Displays the editable server address.
#[derive(Component)]
struct ServerAddressText;

/// Displays connection status and validation errors.
#[derive(Component)]
struct ConnectionStatusText;

/// Identifies the Connect button.
#[derive(Component)]
struct ConnectButton;

/// Identifies the text inside the Connect button.
#[derive(Component)]
struct ConnectButtonText;

fn spawn_connect_screen(mut commands: Commands, mut state: ResMut<ConnectScreenState>) {
    // Reset the screen whenever it is entered.
    state.status = "Enter a server address.".to_string();
    state.connecting = false;

    commands.spawn((
        ConnectScreenRoot,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),

            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,

            padding: UiRect::all(px(24)),
            row_gap: px(18),

            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.018, 0.025, 0.98)),
        Name::new("Connect Screen"),
        children![
            (
                Text::new("My Rust Game"),
                TextFont {
                    font_size: FontSize::Px(52.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Name::new("Game Title"),
            ),
            (
                Text::new("Connect to Server"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.76, 0.84)),
                Name::new("Connect Screen Subtitle"),
            ),
            (
                Node {
                    width: px(560),
                    padding: UiRect::all(px(24)),
                    border: UiRect::all(px(2)),

                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),

                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.055, 0.065, 0.085, 0.97),),
                BorderColor::all(Color::srgb(0.28, 0.34, 0.46),),
                Name::new("Connection Panel"),
                children![
                    (
                        Text::new("Server address"),
                        TextFont {
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.86, 0.91),),
                        Name::new("Server Address Label"),
                    ),
                    (
                        Node {
                            width: percent(100),
                            min_height: px(48),
                            padding: UiRect::axes(px(14), px(10),),
                            border: UiRect::all(px(2)),

                            display: Display::Flex,
                            align_items: AlignItems::Center,

                            border_radius: BorderRadius::all(px(5)),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.025, 0.03, 0.045),),
                        BorderColor::all(Color::srgb(0.32, 0.48, 0.75),),
                        Name::new("Server Address Input"),
                        children![(
                            ServerAddressText,
                            Text::new(state.address.clone()),
                            TextFont {
                                font_size: FontSize::Px(20.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Name::new("Server Address Text",),
                        ),],
                    ),
                    (
                        ConnectButton,
                        Button,
                        Node {
                            width: percent(100),
                            height: px(48),

                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,

                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(5)),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.10, 0.28, 0.58),),
                        BorderColor::all(Color::srgb(0.28, 0.50, 0.88),),
                        Name::new("Connect Button"),
                        children![(
                            ConnectButtonText,
                            Text::new("Connect"),
                            TextFont {
                                font_size: FontSize::Px(19.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Name::new("Connect Button Text",),
                        ),],
                    ),
                    (
                        ConnectionStatusText,
                        Text::new(state.status.clone()),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.72, 0.80),),
                        Node {
                            min_height: px(24),
                            ..default()
                        },
                        Name::new("Connection Status"),
                    ),
                    (
                        Text::new("Type an IP address and port, then press Enter or Connect.",),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.48, 0.52, 0.60),),
                        Name::new("Connection Help"),
                    ),
                ],
            ),
        ],
    ));
}

/// Handles keyboard editing and Connect-button interaction.
fn handle_connect_screen_input(
    mut commands: Commands,
    mut keyboard_messages: MessageReader<KeyboardInput>,
    mut buttons: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ConnectButton>),
    >,
    mut state: ResMut<ConnectScreenState>,
) {
    let mut connect_requested = false;

    for input in keyboard_messages.read() {
        if input.state != ButtonState::Pressed {
            continue;
        }

        match &input.logical_key {
            Key::Backspace => {
                if !state.connecting {
                    state.address.pop();
                }
            }

            Key::Enter => {
                connect_requested = true;
            }

            _ => {
                if state.connecting {
                    continue;
                }

                let Some(text) = &input.text else {
                    continue;
                };

                for character in text.chars() {
                    if !character.is_control() && state.address.len() < 128 {
                        state.address.push(character);
                    }
                }
            }
        }
    }

    for (interaction, mut background) in &mut buttons {
        match *interaction {
            Interaction::Pressed => {
                background.0 = Color::srgb(0.06, 0.20, 0.46);

                connect_requested = true;
            }

            Interaction::Hovered => {
                background.0 = Color::srgb(0.14, 0.36, 0.72);
            }

            Interaction::None => {
                background.0 = Color::srgb(0.10, 0.28, 0.58);
            }
        }
    }

    if !connect_requested || state.connecting {
        return;
    }

    let trimmed_address = state.address.trim();

    match trimmed_address.parse::<SocketAddr>() {
        Ok(server_address) => {
            start_client(&mut commands, server_address);

            state.connecting = true;
            state.status = format!("Connecting to {server_address}...");
        }

        Err(error) => {
            state.status = format!("Invalid address: {error}. Example: 127.0.0.1:{SERVER_PORT}");
        }
    }
}

/// Keeps visible UI text synchronized with the resource.
fn update_connect_screen_text(
    state: Res<ConnectScreenState>,
    mut address_text: Query<
        &mut Text,
        (
            With<ServerAddressText>,
            Without<ConnectionStatusText>,
            Without<ConnectButtonText>,
        ),
    >,
    mut status_text: Query<
        &mut Text,
        (
            With<ConnectionStatusText>,
            Without<ServerAddressText>,
            Without<ConnectButtonText>,
        ),
    >,
    mut button_text: Query<
        &mut Text,
        (
            With<ConnectButtonText>,
            Without<ServerAddressText>,
            Without<ConnectionStatusText>,
        ),
    >,
) {
    if !state.is_changed() {
        return;
    }

    if let Ok(mut text) = address_text.single_mut() {
        text.0 = if state.address.is_empty() {
            " ".to_string()
        } else {
            format!("{}|", state.address)
        };
    }

    if let Ok(mut text) = status_text.single_mut() {
        text.0 = state.status.clone();
    }

    if let Ok(mut text) = button_text.single_mut() {
        text.0 = if state.connecting {
            "Connecting...".to_string()
        } else {
            "Connect".to_string()
        };
    }
}

/// Enters gameplay only after Lightyear confirms the connection.
fn handle_connection_success(
    connected_clients: Query<Entity, Added<Connected>>,
    mut state: ResMut<ConnectScreenState>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if connected_clients.is_empty() {
        return;
    }

    state.status = "Connected.".to_string();

    info!("Client connection established; entering GameState::Playing");

    next_state.set(GameState::Playing);
}

/// Displays a failure message and allows another attempt.
fn handle_connection_failure(
    mut commands: Commands,
    disconnected_clients: Query<(Entity, &Disconnected), Added<Disconnected>>,
    mut state: ResMut<ConnectScreenState>,
) {
    for (entity, disconnected) in &disconnected_clients {
        state.connecting = false;

        state.status = match &disconnected.reason {
            Some(reason) => {
                format!("Connection failed: {reason}")
            }

            None => "Connection failed.".to_string(),
        };

        // Remove the failed connection entity before allowing
        // another connection attempt.
        commands.entity(entity).despawn();
    }
}

fn despawn_connect_screen(mut commands: Commands, roots: Query<Entity, With<ConnectScreenRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
