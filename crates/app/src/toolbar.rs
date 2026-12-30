//! The toolbar under the menus, as Notepad++'s: a button for each command of
//! `toolbar.buttons`, with its title as tooltip, pressed while its switch is on (word wrap, a
//! panel, synchronized scrolling...) and disabled when the command is. Small or large icons
//! (`toolbar.size`); hidden with `toolbar.show = false`. The icons are Lucide's (ISC license,
//! `assets/toolbar/LICENSE`); a command without one shows its title.

use std::sync::{Arc, OnceLock};

use birchpad_commands::Invocation;
use birchpad_config::{ToolbarSettings, ToolbarSize};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, Icon, Selectable as _, Sizable as _, Size};
use gpui_kit::{AnyElement, Context, Image, ImageFormat, ImageSource, div, img, prelude::*, px};

use crate::commands::CommandRegistry;
use crate::editor::widgets::{BarColors, Line, bar};
use crate::theme::{paint, ui};
use crate::workspace::Workspace;

/// The icon of each command that has one.
pub const ICONS: &[(&str, &[u8])] = &[
    (
        "file.new",
        include_bytes!("../assets/toolbar/file-plus.svg"),
    ),
    (
        "file.open",
        include_bytes!("../assets/toolbar/folder-open.svg"),
    ),
    ("file.save", include_bytes!("../assets/toolbar/save.svg")),
    (
        "file.save-all",
        include_bytes!("../assets/toolbar/save-all.svg"),
    ),
    ("file.close", include_bytes!("../assets/toolbar/file-x.svg")),
    (
        "file.close-all",
        include_bytes!("../assets/toolbar/copy-x.svg"),
    ),
    (
        "file.print",
        include_bytes!("../assets/toolbar/printer.svg"),
    ),
    ("edit.cut", include_bytes!("../assets/toolbar/scissors.svg")),
    ("edit.copy", include_bytes!("../assets/toolbar/copy.svg")),
    (
        "edit.paste",
        include_bytes!("../assets/toolbar/clipboard-paste.svg"),
    ),
    ("edit.undo", include_bytes!("../assets/toolbar/undo-2.svg")),
    ("edit.redo", include_bytes!("../assets/toolbar/redo-2.svg")),
    (
        "search.find",
        include_bytes!("../assets/toolbar/search.svg"),
    ),
    (
        "search.replace",
        include_bytes!("../assets/toolbar/replace.svg"),
    ),
    (
        "view.zoom-in",
        include_bytes!("../assets/toolbar/zoom-in.svg"),
    ),
    (
        "view.zoom-out",
        include_bytes!("../assets/toolbar/zoom-out.svg"),
    ),
    (
        "view.sync-vertical-scroll",
        include_bytes!("../assets/toolbar/arrow-down-up.svg"),
    ),
    (
        "view.sync-horizontal-scroll",
        include_bytes!("../assets/toolbar/arrow-left-right.svg"),
    ),
    (
        "view.word-wrap",
        include_bytes!("../assets/toolbar/text-wrap.svg"),
    ),
    (
        "view.show-all-characters",
        include_bytes!("../assets/toolbar/pilcrow.svg"),
    ),
    (
        "view.indent-guides",
        include_bytes!("../assets/toolbar/list-indent-increase.svg"),
    ),
    (
        "panel.document-map",
        include_bytes!("../assets/toolbar/map.svg"),
    ),
    (
        "panel.document-list",
        include_bytes!("../assets/toolbar/list.svg"),
    ),
    (
        "panel.function-list",
        include_bytes!("../assets/toolbar/list-tree.svg"),
    ),
    (
        "panel.folder-as-workspace",
        include_bytes!("../assets/toolbar/folder-tree.svg"),
    ),
    (
        "view.monitoring",
        include_bytes!("../assets/toolbar/scan-eye.svg"),
    ),
    (
        "macro.start-recording",
        include_bytes!("../assets/toolbar/circle-dot.svg"),
    ),
    (
        "macro.stop-recording",
        include_bytes!("../assets/toolbar/square.svg"),
    ),
    (
        "macro.playback",
        include_bytes!("../assets/toolbar/play.svg"),
    ),
    (
        "macro.run-multiple",
        include_bytes!("../assets/toolbar/repeat.svg"),
    ),
    ("macro.save", include_bytes!("../assets/toolbar/disc.svg")),
];

/// Notepad++ dark fluent toolbar icons (converted from `.ico` to `.png`).
const NPP_ICONS: &[(&str, &[u8])] = &[
    (
        "file.new",
        include_bytes!("../assets/toolbar/npp/new_off.png"),
    ),
    (
        "file.open",
        include_bytes!("../assets/toolbar/npp/open_off.png"),
    ),
    (
        "file.save",
        include_bytes!("../assets/toolbar/npp/save_off.png"),
    ),
    (
        "file.save-all",
        include_bytes!("../assets/toolbar/npp/saveall_off.png"),
    ),
    (
        "file.close",
        include_bytes!("../assets/toolbar/npp/close_off.png"),
    ),
    (
        "file.close-all",
        include_bytes!("../assets/toolbar/npp/closeall_off.png"),
    ),
    (
        "file.print",
        include_bytes!("../assets/toolbar/npp/print_off.png"),
    ),
    (
        "edit.cut",
        include_bytes!("../assets/toolbar/npp/cut_off.png"),
    ),
    (
        "edit.copy",
        include_bytes!("../assets/toolbar/npp/copy_off.png"),
    ),
    (
        "edit.paste",
        include_bytes!("../assets/toolbar/npp/paste_off.png"),
    ),
    (
        "edit.undo",
        include_bytes!("../assets/toolbar/npp/undo_off.png"),
    ),
    (
        "edit.redo",
        include_bytes!("../assets/toolbar/npp/redo_off.png"),
    ),
    (
        "search.find",
        include_bytes!("../assets/toolbar/npp/find_off.png"),
    ),
    (
        "search.replace",
        include_bytes!("../assets/toolbar/npp/findrep_off.png"),
    ),
    (
        "view.zoom-in",
        include_bytes!("../assets/toolbar/npp/zoomIn_off.png"),
    ),
    (
        "view.zoom-out",
        include_bytes!("../assets/toolbar/npp/zoomOut_off.png"),
    ),
    (
        "view.sync-vertical-scroll",
        include_bytes!("../assets/toolbar/npp/syncV_off.png"),
    ),
    (
        "view.sync-horizontal-scroll",
        include_bytes!("../assets/toolbar/npp/syncH_off.png"),
    ),
    (
        "view.word-wrap",
        include_bytes!("../assets/toolbar/npp/wrap_off.png"),
    ),
    (
        "view.show-all-characters",
        include_bytes!("../assets/toolbar/npp/allChars_off.png"),
    ),
    (
        "view.indent-guides",
        include_bytes!("../assets/toolbar/npp/indentGuide_off.png"),
    ),
    (
        "panel.document-map",
        include_bytes!("../assets/toolbar/npp/docMap_off.png"),
    ),
    (
        "panel.document-list",
        include_bytes!("../assets/toolbar/npp/docList_off.png"),
    ),
    (
        "panel.function-list",
        include_bytes!("../assets/toolbar/npp/funcList_off.png"),
    ),
    (
        "panel.folder-as-workspace",
        include_bytes!("../assets/toolbar/npp/fileBrowser_off.png"),
    ),
    (
        "view.monitoring",
        include_bytes!("../assets/toolbar/npp/monitoring_off.png"),
    ),
    (
        "macro.start-recording",
        include_bytes!("../assets/toolbar/npp/startrecord_off.png"),
    ),
    (
        "macro.stop-recording",
        include_bytes!("../assets/toolbar/npp/stoprecord_off.png"),
    ),
    (
        "macro.playback",
        include_bytes!("../assets/toolbar/npp/playrecord_off.png"),
    ),
    (
        "macro.run-multiple",
        include_bytes!("../assets/toolbar/npp/playrecord_m_off.png"),
    ),
    (
        "macro.save",
        include_bytes!("../assets/toolbar/npp/saverecord_off.png"),
    ),
    (
        "view.terminal",
        include_bytes!("../assets/toolbar/npp/terminal_off.png"),
    ),
    (
        "panel.clipboard-history",
        include_bytes!("../assets/toolbar/npp/clipboardHistory_off.png"),
    ),
    (
        "panel.character-panel",
        include_bytes!("../assets/toolbar/npp/charPanel_off.png"),
    ),
];

/// Cached decoded Notepad++ PNG icons so they are allocated once.
pub(crate) fn npp_icon(command: &str) -> Option<Arc<Image>> {
    static CACHE: OnceLock<Vec<(&'static str, Arc<Image>)>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        NPP_ICONS
            .iter()
            .map(|(id, bytes)| (*id, Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))))
            .collect()
    });
    cache
        .iter()
        .find(|(id, _)| *id == command)
        .map(|(_, image)| image.clone())
}

/// The icon of `command`, if it has one.
pub fn icon(command: &str) -> Option<&'static [u8]> {
    ICONS
        .iter()
        .find(|(id, _)| *id == command)
        .map(|(_, svg)| *svg)
}

/// What the toolbar shows: a button for a command, or a separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Button(String),
    Separator,
}

/// The items of `settings.buttons` that can show: commands the catalog knows, separators not
/// at either end nor two in a row.
pub fn items(settings: &ToolbarSettings) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    for entry in &settings.buttons {
        let entry = entry.trim();
        if entry == "|" {
            if matches!(items.last(), Some(Item::Button(_))) {
                items.push(Item::Separator);
            }
        } else if birchpad_commands::find(entry).is_some() {
            items.push(Item::Button(entry.to_owned()));
        }
    }
    if items.last() == Some(&Item::Separator) {
        items.pop();
    }
    items
}

impl Workspace {
    /// The toolbar, or nothing when it is hidden or has no buttons.
    pub fn render_toolbar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let settings = crate::app_state::AppState::global(cx)
            .settings
            .toolbar
            .clone();
        if !settings.show {
            return None;
        }
        let items = items(&settings);
        if items.is_empty() {
            return None;
        }
        let large = settings.size == ToolbarSize::Large;
        let use_npp = crate::theme::current()
            .name
            .eq_ignore_ascii_case(birchpad_theme::NOTEPADPP);
        let registry = cx.global::<CommandRegistry>();
        let enabled: Vec<bool> = items
            .iter()
            .map(|item| match item {
                Item::Button(id) => !self.log_blocks(id, cx) && registry.is_enabled(id, cx),
                Item::Separator => true,
            })
            .collect();
        let buttons = items
            .into_iter()
            .zip(enabled)
            .enumerate()
            .map(|(index, (item, enabled))| match item {
                Item::Separator => div()
                    .mx(px(if use_npp { 2. } else { 4. }))
                    .w(px(1.))
                    .h(px(if large { 20. } else { 14. }))
                    .bg(paint(ui().border))
                    .into_any_element(),
                Item::Button(id) => {
                    let title = crate::menus::command_title(&id);
                    let pressed = self.toolbar_checked.contains(&id);
                    let selector = format!("toolbar-{id}");
                    if use_npp && let Some(image) = npp_icon(&id) {
                        let size = px(if large { 22. } else { 17. });
                        let box_size = px(if large { 26. } else { 22. });
                        return div()
                            .id(("toolbar", index))
                            .debug_selector(move || selector.clone())
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(box_size)
                            .h(box_size)
                            .border_1()
                            .when(pressed, |el| {
                                el.bg(paint(ui().selected))
                                    .border_color(paint(ui().border))
                            })
                            .when(!pressed, |el| el.border_color(gpui_kit::transparent_black()))
                            .when(enabled, |el| {
                                el.hover(|style| {
                                    style
                                        .bg(paint(ui().hovered))
                                        .border_color(paint(ui().border))
                                })
                                .cursor_pointer()
                            })
                            .when(!enabled, |el| el.opacity(0.4))
                            .tooltip(move |window, cx| {
                                let title = title.clone();
                                gpui_kit::component::tooltip::Tooltip::new(title).build(window, cx)
                            })
                            .child(img(ImageSource::Image(image)).w(size).h(size))
                            .when(enabled, |el| {
                                el.on_click(cx.listener(move |this, _, window, cx| {
                                    this.run(&Invocation::new(&id), window, cx);
                                }))
                            })
                            .into_any_element();
                    }
                    let button = Button::new(("toolbar", index))
                        .ghost()
                        .with_size(if large { Size::Medium } else { Size::Small })
                        .selected(pressed)
                        .disabled(!enabled)
                        .tooltip(title.clone())
                        .debug_selector(move || selector.clone());
                    let button = match icon(&id) {
                        Some(svg) => button.icon(Icon::default().data(svg)),
                        None => button.label(title),
                    };
                    button
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.run(&Invocation::new(&id), window, cx);
                        }))
                        .into_any_element()
                }
            });
        Some(
            bar(
                if use_npp {
                    BarColors {
                        background: ui().background,
                        text: ui().text,
                        border: ui().border,
                    }
                } else {
                    BarColors::surface()
                },
                Line::Under,
            )
            .id("toolbar")
            .debug_selector(|| "toolbar".into())
            .flex_wrap()
            .gap(px(if use_npp { 1. } else { 2. }))
            .px(px(if use_npp { 2. } else { 4. }))
            .py(px(if use_npp { 1. } else { 2. }))
            .when(crate::workbench::enabled(cx), |bar| bar.px_2())
            .children(buttons)
            .into_any_element(),
        )
    }
}
