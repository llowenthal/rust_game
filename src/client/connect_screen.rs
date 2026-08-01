use std::net::SocketAddr;

use bevy::{
    input_focus::{
        AutoFocus, InputFocus,
        tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin},
    },
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets:: SelectAllOnFocus,
};

use lightyear::prelude::{Connected, Disconnected};

use crate::{shared::network::SERVER_PORT, states::GameState};

use super::network::start_client;

pub struct ConnectScreenPlugin;

impl Plugin for ConnectScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConnectScreenState>()
            .init_resource::<ClientProfile>()
            .add_plugins(TabNavigationPlugin)
            .add_systems(OnEnter(GameState::ConnectScreen), spawn_connect_screen)
            .add_systems(
                Update,
                (
                    handle_class_selection,
                    handle_connect_button,
                    update_text_field_focus,
                    update_connect_screen_status,
                    handle_connection_success,
                    handle_connection_failure,
                )
                    .run_if(in_state(GameState::ConnectScreen)),
            )
            .add_systems(OnExit(GameState::ConnectScreen), despawn_connect_screen);
    }
}

// ---------------------------------------------------------
// Player profile
// ---------------------------------------------------------

/// Class selected by the player before connecting.
///
/// This will later be sent to the authoritative server.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlayerClass {
    Tank,
    Healer,

    #[default]
    Dps,
}

impl PlayerClass {
    fn label(self) -> &'static str {
        match self {
            Self::Tank => "Tank",
            Self::Healer => "Healer",
            Self::Dps => "DPS",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Tank => "T",
            Self::Healer => "+",
            Self::Dps => "D",
        }
    }
}

/// Player information collected on the connection screen.
///
/// This persists after the connection screen disappears so we can
/// later send the username and class to the server.
#[derive(Resource, Debug, Clone)]
pub(crate) struct ClientProfile {
    pub username: String,
    pub class: PlayerClass,
}

impl Default for ClientProfile {
    fn default() -> Self {
        Self {
            username: "Player".to_string(),
            class: PlayerClass::Dps,
        }
    }
}

// ---------------------------------------------------------
// Connect-screen state
// ---------------------------------------------------------

#[derive(Resource, Debug)]
struct ConnectScreenState {
    status: String,
    connecting: bool,
    selected_class: PlayerClass,
}

impl Default for ConnectScreenState {
    fn default() -> Self {
        Self {
            status: "Choose a class and enter your connection information.".to_string(),

            connecting: false,
            selected_class: PlayerClass::Dps,
        }
    }
}

// ---------------------------------------------------------
// UI markers
// ---------------------------------------------------------

#[derive(Component)]
struct ConnectScreenRoot;

#[derive(Component)]
struct UsernameInput;

#[derive(Component)]
struct ServerAddressInput;

/// Marker shared by both editable input fields.
#[derive(Component)]
struct ConnectTextField;

#[derive(Component)]
struct ConnectionStatusText;

#[derive(Component)]
struct ConnectButton;

#[derive(Component)]
struct ConnectButtonText;

#[derive(Component)]
struct ClassButton(PlayerClass);

// ---------------------------------------------------------
// Screen creation
// ---------------------------------------------------------

fn spawn_connect_screen(
    mut commands: Commands,
    mut state: ResMut<ConnectScreenState>,
    profile: Res<ClientProfile>,
) {
    state.status = "Choose a class and enter your connection information.".to_string();

    state.connecting = false;
    state.selected_class = profile.class;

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
                TextColor(Color::srgb(0.72, 0.76, 0.84,),),
                Name::new("Connect Screen Subtitle",),
            ),
            (
                // Main connection panel.
                Node {
                    width: px(620),

                    padding: UiRect::all(px(24)),

                    border: UiRect::all(px(2)),

                    display: Display::Flex,

                    flex_direction: FlexDirection::Column,

                    row_gap: px(14),

                    border_radius: BorderRadius::all(px(8),),

                    ..default()
                },
                // Enables Tab navigation between
                // username and server address.
                TabGroup::new(0),
                BackgroundColor(Color::srgba(0.055, 0.065, 0.085, 0.97,),),
                BorderColor::all(Color::srgb(0.28, 0.34, 0.46,),),
                Name::new("Connection Panel"),
                children![
                    // -------------------------------------------------
                    // Class selection
                    // -------------------------------------------------
                    (
                        Text::new("Class"),
                        TextFont {
                            font_size: FontSize::Px(17.0,),

                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.86, 0.91,),),
                        Name::new("Class Label",),
                    ),
                    (
                        Node {
                            width: percent(100),

                            display: Display::Flex,

                            flex_direction: FlexDirection::Row,

                            column_gap: px(12),

                            ..default()
                        },
                        Name::new("Class Selection",),
                        children![
                            class_button(PlayerClass::Tank,),
                            class_button(PlayerClass::Healer,),
                            class_button(PlayerClass::Dps,),
                        ],
                    ),
                    // -------------------------------------------------
                    // Username
                    // -------------------------------------------------
                    (
                        Text::new("Username"),
                        TextFont {
                            font_size: FontSize::Px(17.0,),

                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.86, 0.91,),),
                        Name::new("Username Label",),
                    ),
                    (
                        UsernameInput,
                        ConnectTextField,
                        Node {
                            width: percent(100),

                            min_height: px(48),

                            padding: UiRect::axes(px(14), px(10),),

                            border: UiRect::all(px(2),),

                            border_radius: BorderRadius::all(px(5),),

                            ..default()
                        },
                        EditableText {
                            max_characters: Some(24),

                            visible_width: Some(30.0),

                            allow_newlines: false,

                            ..EditableText::new(profile.username.clone(),)
                        },
                        TextLayout::no_wrap(),
                        TextFont {
                            font_size: FontSize::Px(20.0,),

                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextCursorStyle {
                            color: Color::WHITE,

                            selected_text_color: Some(Color::WHITE,),

                            ..default()
                        },
                        // Clicking into the field selects
                        // its current contents.
                        SelectAllOnFocus,
                        // Username is selected initially.
                        AutoFocus,
                        TabIndex(0),
                        BackgroundColor(Color::srgb(0.025, 0.03, 0.045,),),
                        BorderColor::all(Color::srgb(0.32, 0.48, 0.75,),),
                        Name::new("Username Input",),
                    ),
                    // -------------------------------------------------
                    // Server address
                    // -------------------------------------------------
                    (
                        Text::new("Server address",),
                        TextFont {
                            font_size: FontSize::Px(17.0,),

                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.86, 0.91,),),
                        Name::new("Server Address Label",),
                    ),
                    (
                        ServerAddressInput,
                        ConnectTextField,
                        Node {
                            width: percent(100),

                            min_height: px(48),

                            padding: UiRect::axes(px(14), px(10),),

                            border: UiRect::all(px(2),),

                            border_radius: BorderRadius::all(px(5),),

                            ..default()
                        },
                        EditableText {
                            max_characters: Some(128),

                            visible_width: Some(40.0),

                            allow_newlines: false,

                            ..EditableText::new(format!("127.0.0.1:{SERVER_PORT}"),)
                        },
                        TextLayout::no_wrap(),
                        TextFont {
                            font_size: FontSize::Px(20.0,),

                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextCursorStyle {
                            color: Color::WHITE,

                            selected_text_color: Some(Color::WHITE,),

                            ..default()
                        },
                        SelectAllOnFocus,
                        TabIndex(1),
                        BackgroundColor(Color::srgb(0.025, 0.03, 0.045,),),
                        BorderColor::all(Color::srgb(0.32, 0.48, 0.75,),),
                        Name::new("Server Address Input",),
                    ),
                    // -------------------------------------------------
                    // Connect button
                    // -------------------------------------------------
                    (
                        ConnectButton,
                        Button,
                        Node {
                            width: percent(100),

                            height: px(48),

                            display: Display::Flex,

                            justify_content: JustifyContent::Center,

                            align_items: AlignItems::Center,

                            border: UiRect::all(px(2),),

                            border_radius: BorderRadius::all(px(5),),

                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.10, 0.28, 0.58,),),
                        BorderColor::all(Color::srgb(0.28, 0.50, 0.88,),),
                        Name::new("Connect Button",),
                        children![(
                            ConnectButtonText,
                            Text::new("Connect",),
                            TextFont {
                                font_size: FontSize::Px(19.0,),

                                ..default()
                            },
                            TextColor(Color::WHITE,),
                            Name::new("Connect Button Text",),
                        ),],
                    ),
                    // -------------------------------------------------
                    // Status / help
                    // -------------------------------------------------
                    (
                        ConnectionStatusText,
                        Text::new(state.status.clone(),),
                        TextFont {
                            font_size: FontSize::Px(15.0,),

                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.72, 0.80,),),
                        Node {
                            min_height: px(24),

                            ..default()
                        },
                        Name::new("Connection Status",),
                    ),
                    (
                        Text::new("Tab switches fields. Ctrl+A selects all. Ctrl+V pastes.",),
                        TextFont {
                            font_size: FontSize::Px(13.0,),

                            ..default()
                        },
                        TextColor(Color::srgb(0.48, 0.52, 0.60,),),
                        Name::new("Connection Help",),
                    ),
                ],
            ),
        ],
    ));
}

/// Creates one class-selection button.
fn class_button(class: PlayerClass) -> impl Bundle {
    (
        ClassButton(class),
        Button,
        Node {
            flex_grow: 1.0,

            height: px(105),

            padding: UiRect::all(px(8)),

            display: Display::Flex,

            flex_direction: FlexDirection::Column,

            justify_content: JustifyContent::Center,

            align_items: AlignItems::Center,

            row_gap: px(6),

            border: UiRect::all(px(2)),

            border_radius: BorderRadius::all(px(6)),

            ..default()
        },
        BackgroundColor(Color::srgb(0.045, 0.055, 0.075)),
        BorderColor::all(Color::srgb(0.25, 0.30, 0.40)),
        Name::new(format!("{} Class", class.label(),)),
        children![
            (
                Text::new(class.icon(),),
                TextFont {
                    font_size: FontSize::Px(34.0,),

                    ..default()
                },
                TextColor(Color::WHITE,),
                Name::new("Class Icon",),
            ),
            (
                Text::new(class.label(),),
                TextFont {
                    font_size: FontSize::Px(17.0,),

                    ..default()
                },
                TextColor(Color::WHITE,),
                Name::new("Class Name",),
            ),
        ],
    )
}

// ---------------------------------------------------------
// Class selection
// ---------------------------------------------------------

fn handle_class_selection(
    mut buttons: Query<(
        &ClassButton,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,

    mut state: ResMut<ConnectScreenState>,
) {
    let mut newly_selected = None;

    for (class_button, interaction, _, _) in &mut buttons {
        if *interaction == Interaction::Pressed {
            newly_selected = Some(class_button.0);
        }
    }

    if let Some(class) = newly_selected {
        state.selected_class = class;
    }

    for (class_button, interaction, mut background, mut border) in &mut buttons {
        let selected = class_button.0 == state.selected_class;

        if selected {
            background.0 = Color::srgb(0.10, 0.24, 0.48);

            border.set_all(Color::srgb(0.35, 0.65, 1.0));
        } else if *interaction == Interaction::Hovered {
            background.0 = Color::srgb(0.075, 0.10, 0.16);

            border.set_all(Color::srgb(0.35, 0.42, 0.58));
        } else {
            background.0 = Color::srgb(0.045, 0.055, 0.075);

            border.set_all(Color::srgb(0.25, 0.30, 0.40));
        }
    }
}

// ---------------------------------------------------------
// Text-field focus styling
// ---------------------------------------------------------

/// Highlights the complete input field when it has keyboard focus.
///
/// `SelectAllOnFocus` separately handles selecting all text when the
/// field itself receives focus.
fn update_text_field_focus(
    input_focus: Res<InputFocus>,

    mut fields: Query<(Entity, &mut BackgroundColor, &mut BorderColor), With<ConnectTextField>>,
) {
    if !input_focus.is_changed() {
        return;
    }

    let focused = input_focus.get();

    for (entity, mut background, mut border) in &mut fields {
        if focused == Some(entity) {
            background.0 = Color::srgb(0.055, 0.085, 0.14);

            border.set_all(Color::srgb(0.40, 0.70, 1.0));
        } else {
            background.0 = Color::srgb(0.025, 0.03, 0.045);

            border.set_all(Color::srgb(0.32, 0.48, 0.75));
        }
    }
}

// ---------------------------------------------------------
// Connect action
// ---------------------------------------------------------

fn handle_connect_button(
    mut commands: Commands,

    keyboard: Res<ButtonInput<KeyCode>>,

    mut buttons: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ConnectButton>),
    >,

    username_query: Query<&EditableText, With<UsernameInput>>,

    address_query: Query<&EditableText, With<ServerAddressInput>>,

    mut state: ResMut<ConnectScreenState>,

    mut profile: ResMut<ClientProfile>,
) {
    let mut connect_requested = keyboard.just_pressed(KeyCode::Enter);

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

    let Ok(username_input) = username_query.single() else {
        state.status = "Username field is unavailable.".to_string();

        return;
    };

    let Ok(address_input) = address_query.single() else {
        state.status = "Server address field is unavailable.".to_string();

        return;
    };

    let username = editable_text_value(username_input).trim().to_string();

    let address = editable_text_value(address_input).trim().to_string();

    if username.is_empty() {
        state.status = "Username cannot be empty.".to_string();

        return;
    }

    let server_address = match address.parse::<SocketAddr>() {
        Ok(address) => address,

        Err(error) => {
            state.status = format!("Invalid address: {error}. Example: 127.0.0.1:{SERVER_PORT}");

            return;
        }
    };

    // Preserve these values after this screen is gone.
    // They can be included in the networking handshake later.
    profile.username = username.clone();
    profile.class = state.selected_class;

    start_client(&mut commands, server_address);

    state.connecting = true;

    state.status = format!(
        "Connecting as {} ({}) to {}...",
        username,
        state.selected_class.label(),
        server_address,
    );
}

fn editable_text_value(editable_text: &EditableText) -> String {
    let mut value = String::new();

    value.reserve(editable_text.value().into_iter().map(str::len).sum());

    for part in editable_text.value() {
        value.push_str(part);
    }

    value
}

// ---------------------------------------------------------
// Status text
// ---------------------------------------------------------

fn update_connect_screen_status(
    state: Res<ConnectScreenState>,

    mut status_text: Query<&mut Text, (With<ConnectionStatusText>, Without<ConnectButtonText>)>,

    mut button_text: Query<&mut Text, (With<ConnectButtonText>, Without<ConnectionStatusText>)>,
) {
    if !state.is_changed() {
        return;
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

// ---------------------------------------------------------
// Connection result
// ---------------------------------------------------------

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

        commands.entity(entity).despawn();
    }
}

// ---------------------------------------------------------
// Cleanup
// ---------------------------------------------------------

fn despawn_connect_screen(mut commands: Commands, roots: Query<Entity, With<ConnectScreenRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
