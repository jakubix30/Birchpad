//! Settings > Preferences..., as in Notepad++: the settings of `settings.toml` by section, each
//! change written to the file at once (keeping its comments) and applied to the open documents.
//! Settings an administrator's policy sets are shown but cannot be changed. What the dialog
//! lists, and how a field's text is read, is `birchpad-preferences`', without a window.

mod languages;
mod plugins;
mod servers;
mod tool_rail;
mod values;

pub use birchpad_preferences::{
    ENTRIES, EXPLORER_MENU, Entry, Kind, PLUGIN_SETTINGS, current_value, display, entry,
    parse_field, sections,
};
pub use languages::language_id;
pub use plugins::plugin_settings;
pub use servers::server_language;
pub use values::{available_here, set};

use std::collections::HashMap;

use anyhow::Result;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::radio::RadioGroup;
use gpui_kit::{App, AppContext as _, Context, Entity, WeakEntity, Window, div, prelude::*, px};
use toml::Value;

use crate::app_state::AppState;
use crate::commands::{CommandRegistry, Register as _};
use crate::theme::{paint, ui};
use crate::workspace::Workspace;

pub fn register_commands(registry: &mut CommandRegistry) {
    registry.workspace("settings.preferences", |_, (), window, cx| {
        open(cx.entity().downgrade(), window, cx);
        Ok(())
    });
}

pub struct Preferences {
    workspace: WeakEntity<Workspace>,
    pub section: usize,
    /// The text fields, by key.
    pub inputs: HashMap<&'static str, Entity<InputState>>,
    /// What went wrong with a setting, by key.
    pub errors: HashMap<&'static str, String>,
    /// Preferences > Language: the language and the tab size to set.
    language_input: Entity<InputState>,
    language_width: Entity<InputState>,
    language_spaces: bool,
    /// Preferences > Language Servers: the language and the command line to set.
    server_language: Entity<InputState>,
    server_command: Entity<InputState>,
    /// Preferences > Plugins: the fields of the plugins' settings, by plugin and key.
    pub plugin_inputs: HashMap<(String, String), Entity<InputState>>,
    /// What went wrong with a plugin's setting, by plugin and key.
    pub plugin_errors: HashMap<(String, String), String>,
}

/// Opens the dialog.
pub fn open(workspace: WeakEntity<Workspace>, window: &mut Window, cx: &mut App) {
    open_at(workspace, None, window, cx);
}

/// Opens the dialog at `section` (`Print`), or at the first one.
pub fn open_at(
    workspace: WeakEntity<Workspace>,
    section: Option<&str>,
    _window: &mut Window,
    cx: &mut App,
) {
    let section_owned = section.map(str::to_owned);
    let options = gpui_kit::WindowOptions {
        window_bounds: Some(gpui_kit::WindowBounds::Windowed(gpui_kit::Bounds::centered(
            None,
            gpui_kit::size(px(720.), px(460.)),
            cx,
        ))),
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some(t!("preferences.preferences").into()),
            ..gpui_kit::TitlebarOptions::default()
        }),
        kind: gpui_kit::WindowKind::Floating,
        window_min_size: Some(gpui_kit::size(px(540.), px(360.))),
        is_resizable: true,
        is_minimizable: false,
        app_id: Some(crate::APP_ID.to_owned()),
        ..gpui_kit::WindowOptions::default()
    };
    let _ = gpui_kit::open_window(options, cx, move |win, cx| {
        crate::workspace::register_aux_window(win.window_handle(), cx);
        let preferences = cx.new(|cx| {
            let mut preferences = Preferences::new(workspace, win, cx);
            if let Some(index) = section_owned
                .as_deref()
                .and_then(|section| sections().iter().position(|known| *known == section))
            {
                preferences.section = index;
            }
            preferences
        });
        #[cfg(feature = "test-support")]
        OPENED.with(|opened| *opened.borrow_mut() = Some(preferences.downgrade()));
        cx.new(|_| PreferencesWindow { preferences })
    });
}

struct PreferencesWindow {
    preferences: Entity<Preferences>,
}

impl Render for PreferencesWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::component::Sizable as _;
        use gpui_kit::component::button::Button;
        let colors = ui();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(paint(colors.background))
            .text_color(paint(colors.text))
            .text_xs()
            .p_2()
            .gap_2()
            .child(div().flex_1().min_h(px(0.)).child(self.preferences.clone()))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .pt_1()
                    .border_t_1()
                    .border_color(paint(colors.border))
                    .child(
                        Button::new("preferences-close")
                            .small()
                            .label(t!("common.close"))
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}

#[cfg(feature = "test-support")]
thread_local! {
    /// The dialog last opened, for tests to drive.
    pub static OPENED: std::cell::RefCell<Option<WeakEntity<Preferences>>> =
        std::cell::RefCell::default();
    /// Whether the Explorer menu entry is enabled in tests.
    #[cfg(windows)]
    pub static EXPLORER_MENU_ADDED: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

fn explorer_menu_added() -> bool {
    #[cfg(all(windows, feature = "test-support"))]
    {
        EXPLORER_MENU_ADDED.get()
    }
    #[cfg(not(all(windows, feature = "test-support")))]
    {
        birchpad_cli::explorer::is_added()
    }
}

fn set_explorer_menu(on: bool) -> std::io::Result<()> {
    #[cfg(all(windows, feature = "test-support"))]
    {
        EXPLORER_MENU_ADDED.set(on);
        Ok(())
    }
    #[cfg(not(all(windows, feature = "test-support")))]
    {
        if on {
            std::env::current_exe().and_then(|exe| birchpad_cli::explorer::add(&exe))
        } else {
            birchpad_cli::explorer::remove()
        }
    }
}

impl Preferences {
    pub fn new(
        workspace: WeakEntity<Workspace>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = AppState::global(cx).settings.clone();
        let mut inputs = HashMap::new();
        for entry in ENTRIES {
            if matches!(
                entry.kind,
                Kind::Bool
                    | Kind::Choice(_)
                    | Kind::LanguageTabs
                    | Kind::LanguageServers
                    | Kind::ExplorerMenu
                    | Kind::PluginSettings
                    | Kind::WorkbenchTools
            ) {
                continue;
            }
            let value = display(current_value(&settings, entry.key).as_ref());
            let input = cx.new(|cx| {
                let input = InputState::new(window, cx).default_value(value);
                if entry.key == "spell.languages" {
                    input.placeholder("en_US, ru_RU")
                } else {
                    input
                }
            });
            let entry = *entry;
            cx.subscribe(&input, move |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.field_changed(entry, cx);
                }
            })
            .detach();
            inputs.insert(entry.key, input);
        }
        Self {
            workspace,
            section: 0,
            inputs,
            errors: HashMap::new(),
            language_input: cx
                .new(|cx| InputState::new(window, cx).placeholder(t!("preferences.language-id"))),
            language_width: cx.new(|cx| InputState::new(window, cx).default_value("4")),
            language_spaces: false,
            server_language: cx
                .new(|cx| InputState::new(window, cx).placeholder(t!("preferences.language-id"))),
            server_command: cx.new(|cx| {
                InputState::new(window, cx).placeholder(t!("preferences.server-command-line"))
            }),
            plugin_inputs: HashMap::new(),
            plugin_errors: HashMap::new(),
        }
    }

    /// Sets `key`, or shows why not.
    pub fn apply(
        &mut self,
        key: &'static str,
        value: Result<Option<Value>>,
        cx: &mut Context<Self>,
    ) {
        match value.and_then(|value| set(key, value, cx)) {
            Ok(()) => {
                self.errors.remove(key);
                if key == "appearance.app-icon" {
                    crate::workspace::apply_app_icon(cx);
                }
                self.workspace
                    .update(cx, |workspace, cx| workspace.refresh_views(cx))
                    .ok();
            }
            Err(error) => {
                self.errors.insert(key, format!("{error:#}"));
            }
        }
        cx.notify();
    }

    /// The text of a field changed.
    pub fn field_changed(&mut self, entry: Entry, cx: &mut Context<Self>) {
        let text = self.inputs[entry.key].read(cx).value().to_string();
        let result = parse_field(entry.kind, &text);
        self.apply(entry.key, result, cx);
    }

    /// Preferences > Files: "Edit with Birchpad" in the Explorer's menu, for this copy.
    pub fn switch_explorer_menu(&mut self, on: bool, cx: &mut Context<Self>) {
        match set_explorer_menu(on) {
            Ok(()) => {
                self.errors.remove(EXPLORER_MENU);
            }
            Err(error) => {
                self.errors.insert(
                    EXPLORER_MENU,
                    t!(
                        "preferences.cannot-change-the-explorer-s-menu",
                        error = error
                    ),
                );
            }
        }
        cx.notify();
    }

    pub fn select_section(&mut self, index: usize, cx: &mut Context<Self>) {
        self.section = index;
        cx.notify();
    }
}

/// A section's, a setting's or a choice's text: `preferences.<text>`.
fn label(text: &str) -> String {
    crate::i18n::get_or(&format!("preferences.{}", crate::i18n::slug(text)), text)
}

impl Render for Preferences {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = ui();
        let sections = sections();
        let state = AppState::global(cx);
        let settings = state.settings.clone();
        let workbench = crate::workbench::enabled(cx);
        let locked_keys: Vec<&str> = ENTRIES
            .iter()
            .map(|entry| entry.key)
            .filter(|key| state.is_locked(key))
            .collect();
        let section = sections[self.section.min(sections.len() - 1)];
        let mut language_tabs = (section == "Language")
            .then(|| self.render_language_tabs(locked_keys.contains(&"languages"), cx));
        let mut language_servers = (section == "Language Servers")
            .then(|| self.render_language_servers(locked_keys.contains(&servers::SERVERS), cx));
        let mut plugin_settings = (section == "Plugins").then(|| {
            self.make_plugin_inputs(window, cx);
            self.render_plugin_settings(cx)
        });
        let list = sections.iter().enumerate().map(|(index, name)| {
            div()
                .id(("preferences-section", index))
                .debug_selector(move || format!("preferences-section-{index}"))
                .px_2()
                .py(px(2.))
                .text_xs()
                .cursor_pointer()
                .when(index == self.section, |row| {
                    row.bg(gpui_kit::rgb(0x0078d7))
                        .text_color(gpui_kit::rgb(0xffffff))
                })
                .when(index != self.section, |row| {
                    row.hover(|row| row.bg(paint(colors.hovered)))
                })
                .child(label(name))
                .on_click(cx.listener(move |this, _, _, cx| this.select_section(index, cx)))
        });
        let rows = ENTRIES
            .iter()
            .filter(|entry| entry.section == section)
            .enumerate()
            .map(|(index, entry)| {
                let key = entry.key;
                let locked = locked_keys.contains(&key);
                let value = current_value(&settings, key);
                let control = match entry.kind {
                    Kind::Bool => {
                        let checked = value.as_ref().and_then(Value::as_bool).unwrap_or(false);
                        Checkbox::new(("preferences-check", index))
                            .debug_selector(move || format!("preferences-{key}"))
                            .label(label(entry.label))
                            .checked(checked)
                            .disabled(locked || !available_here(key))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply(key, Ok(Some(Value::Boolean(!checked))), cx);
                            }))
                            .into_any_element()
                    }
                    Kind::Choice(choices) => {
                        let current = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                        let selected = choices.iter().position(|(value, _)| *value == current);
                        let id = ("preferences-choice", index);
                        let radio = if window.viewport_size().width < px(660.) {
                            RadioGroup::vertical(id)
                        } else {
                            RadioGroup::horizontal(id)
                        };
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .child(div().w(px(200.)).child(label(entry.label)))
                            .child(
                                div()
                                    .debug_selector(move || format!("preferences-{key}"))
                                    .child(
                                        radio
                                            .children(choices.iter().map(|(_, text)| label(text)))
                                            .selected_index(selected)
                                            .disabled(locked)
                                            .on_click(cx.listener(
                                                move |this, index: &usize, _, cx| {
                                                    let value =
                                                        Value::String(choices[*index].0.to_owned());
                                                    this.apply(key, Ok(Some(value)), cx);
                                                },
                                            )),
                                    ),
                            )
                            .into_any_element()
                    }
                    Kind::ExplorerMenu => {
                        let added = explorer_menu_added();
                        Checkbox::new(("preferences-check", index))
                            .debug_selector(move || format!("preferences-{key}"))
                            .label(label(entry.label))
                            .checked(added)
                            .disabled(!cfg!(windows))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.switch_explorer_menu(!added, cx);
                            }))
                            .into_any_element()
                    }
                    Kind::LanguageTabs => language_tabs
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                    Kind::LanguageServers => language_servers
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                    Kind::WorkbenchTools => self.render_workbench_tools(
                        &settings.appearance.workbench_tools,
                        locked,
                        cx,
                    ),
                    Kind::PluginSettings => plugin_settings
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                    Kind::Number { .. } | Kind::Numbers { .. } | Kind::Text => div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(div().w(px(200.)).max_w_full().child(label(entry.label)))
                        .child(
                            div()
                                .w(px(200.))
                                .max_w_full()
                                .debug_selector(move || format!("preferences-{key}"))
                                .child(Input::new(&self.inputs[key]).disabled(locked)),
                        )
                        .into_any_element(),
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(control)
                    .when(key == "spell.languages", |row| {
                        row.child(
                            div()
                                .debug_selector(|| "preferences-spell-languages-help".to_owned())
                                .text_sm()
                                .text_color(paint(colors.muted))
                                .child(t!("preferences.languages-checked-together-help")),
                        )
                    })
                    .when(locked, |row| {
                        row.child(
                            div()
                                .text_sm()
                                .text_color(paint(colors.muted))
                                .child(t!("preferences.set-by-your-administrator")),
                        )
                    })
                    .children(self.errors.get(key).map(|error| {
                        div()
                            .text_sm()
                            .text_color(paint(colors.error))
                            .child(error.clone())
                    }))
            });
        div()
            .flex()
            .flex_row()
            .gap_3()
            .size_full()
            .min_h(px(0.))
            .text_xs()
            .child(
                div()
                    .id("preferences-sections")
                    .flex_none()
                    .w(px(155.))
                    .h_full()
                    .overflow_y_scroll()
                    .bg(paint(colors.surface))
                    .border_1()
                    .border_color(paint(colors.border))
                    .when(workbench, |rail| rail.rounded(px(8.)).p_1())
                    .children(list),
            )
            .child(
                div()
                    .id("preferences-rows")
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_2()
                    .overflow_y_scroll()
                    .when(workbench, |rows| {
                        rows.rounded(px(8.))
                            .border_1()
                            .border_color(paint(colors.border))
                            .p_3()
                    })
                    .children(rows),
            )
    }
}
