use super::super::pins::{
    ACTION, ACTION_EXPORT, APP, APP_STATE, CONFIG, DISPATCH, DOCUMENT, FILE_COMMANDS, INVENTORY,
    ITEM_TYPES, PLATFORM, SECONDARY, SETTINGS, SETTINGS_SERVICE, SETTINGS_TYPES, SHELL,
    SHELL_TYPES, SHELL_UI, SHORTCUTS, STATE, UI_LIB, UPDATE,
};

pub(super) type Link = (&'static str, &'static str, &'static str);

pub(super) const ACTION_LINKS: &[Link] = &[
    (UI_LIB, "crate", "pub mod app_action;"),
    (UI_LIB, "crate", "pub mod app_state;"),
    (
        ACTION_EXPORT,
        "crate::app_action",
        r#"mod app_action_types { include!("app_action_types.rs"); }"#,
    ),
    (
        ACTION_EXPORT,
        "crate::app_action",
        "pub use app_action_types::AppAction;",
    ),
    (
        APP_STATE,
        "crate::app_state",
        "pub use crate::app_action::AppAction;",
    ),
    (
        FILE_COMMANDS,
        "FileCommands",
        "use crate::app_state::AppAction;",
    ),
    (
        FILE_COMMANDS,
        "FileCommands",
        "use super::{CommandGroup, CommandInventoryItem};",
    ),
    (FILE_COMMANDS, "FileCommands", "use crate::i18n::I18nOps;"),
    (
        FILE_COMMANDS,
        "FileCommands",
        "use crate::state::shortcut_context::ShortcutContext;",
    ),
    (INVENTORY, "command_inventory", "pub mod file_commands;"),
    (INVENTORY, "command_inventory", "pub mod types;"),
    (INVENTORY, "command_inventory", "pub use types::*;"),
    (
        ITEM_TYPES,
        "CommandInventoryItem",
        "use crate::app_state::{AppAction, AppState};",
    ),
    (
        DISPATCH,
        "KatanaApp::dispatch_action",
        "use crate::app_state::*;",
    ),
    (
        SECONDARY,
        "KatanaApp::dispatch_secondary",
        "use crate::app_state::*;",
    ),
];
pub(super) const FRAME_LINKS: &[Link] = &[
    (UI_LIB, "crate", "pub mod app;"),
    (UI_LIB, "crate", "pub mod shell;"),
    (UI_LIB, "crate", "pub mod shell_ui;"),
    (UI_LIB, "crate", "pub mod state;"),
    (STATE, "crate::state", "pub mod command_inventory;"),
    (STATE, "crate::state", "pub mod shortcut_context;"),
    (SHELL, "crate::shell", "mod types;"),
    (
        SHELL,
        "crate::shell",
        "pub use types::{KatanaApp, UpdateInstallEvent};",
    ),
    (
        SHELL_TYPES,
        "KatanaApp",
        "use crate::app_state::{AppAction, AppState};",
    ),
    (SHELL_UI, "crate::shell_ui", "mod shell_ui_shortcuts;"),
    (SHELL_UI, "crate::shell_ui", "mod shell_ui_update;"),
    (SHELL_UI, "crate::shell_ui", "mod shortcut_keys;"),
    (
        SHORTCUTS,
        "KatanaApp::handle_shortcuts",
        "use super::shortcut_keys::ShortcutKeyOps;",
    ),
    (
        SHORTCUTS,
        "KatanaApp::handle_shortcuts",
        "use crate::shell::KatanaApp;",
    ),
    (
        SHORTCUTS,
        "KatanaApp::handle_shortcuts",
        "use crate::state::command_inventory::{CommandInventory, CommandInventoryItem};",
    ),
    (
        SHORTCUTS,
        "KatanaApp::handle_shortcuts",
        "use crate::state::shortcut_context::{ShortcutContext, ShortcutContextResolver};",
    ),
    (UPDATE, "KatanaApp::poll_and_prepare", "use crate::app::*;"),
    (
        UPDATE,
        "KatanaApp::poll_and_prepare",
        "use crate::app_state::AppAction;",
    ),
    (APP, "crate::app", "pub mod action;"),
    (APP, "crate::app", "pub mod document;"),
    (APP, "crate::app", "mod document_contract;"),
    (APP, "crate::app", "pub(crate) use action::ActionOps;"),
    (
        APP,
        "crate::app",
        "pub(crate) use document_contract::DocumentOps;",
    ),
    (
        ACTION,
        "ActionOps for KatanaApp",
        "use crate::app_state::*;",
    ),
    (ACTION, "crate::app::action", "mod dispatch;"),
    (ACTION, "crate::app::action", "mod dispatch_secondary;"),
    (
        DOCUMENT,
        "DocumentOps for KatanaApp",
        "pub(crate) use super::document_contract::DocumentOps;",
    ),
];
pub(super) const SETTINGS_LINKS: &[Link] = &[
    (PLATFORM, "katana_platform", "pub mod settings;"),
    (SETTINGS, "katana_platform::settings", "pub mod service;"),
    (SETTINGS, "katana_platform::settings", "pub mod types;"),
    (
        SETTINGS,
        "katana_platform::settings",
        "pub use service::SettingsService;",
    ),
    (SETTINGS, "katana_platform::settings", "pub use types::*;"),
    (
        SETTINGS_TYPES,
        "katana_platform::settings::types",
        "pub mod shortcut;",
    ),
    (
        SETTINGS_TYPES,
        "katana_platform::settings::types",
        "pub mod app;",
    ),
    (
        SETTINGS_TYPES,
        "katana_platform::settings::types",
        "pub use app::*;",
    ),
    (
        SETTINGS_TYPES,
        "katana_platform::settings::types",
        "pub use shortcut::*;",
    ),
    (
        SETTINGS_SERVICE,
        "SettingsService",
        "use super::types::{AppSettings, SettingsLoadOrigin};",
    ),
    (
        CONFIG,
        "ConfigState",
        "use katana_platform::{CacheFacade, SettingsService};",
    ),
];
