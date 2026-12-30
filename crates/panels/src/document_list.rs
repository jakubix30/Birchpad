//! Document List, as Notepad++'s (View > Document List): the open documents with their names
//! and paths. A click shows a document, a middle click closes it (asking about unsaved changes
//! as File > Close does), and a click on a column's heading sorts by it, in reverse on a second
//! click and back to the order of the tabs on a third. Modified documents are marked with `*`;
//! documents of the second view, in split view, with `(2)`.

use gpui_kit::{
    App, Context, Entity, FocusHandle, Focusable, FontWeight, MouseButton, SharedString, Window,
    div, prelude::*, px,
};
use std::rc::Rc;

use crate::Host;
use birchpad_editor::EditorView;

/// The columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Name,
    Ext,
    Path,
}

/// One open document's row.
#[derive(Clone)]
pub struct Entry {
    pub view: Entity<EditorView>,
    pub name: String,
    /// The full path; empty for an untitled document.
    pub path: String,
    pub modified: bool,
    pub second_view: bool,
    pub active: bool,
}

impl Entry {
    /// Split the file name into stem and `.ext` like Notepad++'s Document List.
    pub fn stem_and_ext(&self) -> (String, String) {
        let (stem, ext) = match self.name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
                (stem.to_owned(), format!(".{ext}"))
            }
            _ => (self.name.clone(), String::new()),
        };
        let suffix = format!(
            "{}{}",
            if self.modified { " *" } else { "" },
            if self.second_view { " (2)" } else { "" }
        );
        (format!("{stem}{suffix}"), ext)
    }

    /// The row as text: for tests, and the order of the name column.
    pub fn label(&self) -> String {
        format!(
            "{}{}{}",
            self.name,
            if self.modified { " *" } else { "" },
            if self.second_view { " (2)" } else { "" }
        )
    }
}

pub struct DocumentList {
    host: Rc<dyn Host>,
    /// The column sorted by, and whether in reverse; none for the order of the tabs.
    pub sort: Option<(Column, bool)>,
    ext_width: f32,
    path_width: f32,
    /// Active column resize drag: (column to the right of the divider, start X, start width).
    resizing: Option<(Column, f32, f32)>,
    focus_handle: FocusHandle,
}

impl Focusable for DocumentList {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl DocumentList {
    pub fn new(host: Rc<dyn Host>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            host,
            sort: None,
            ext_width: 46.,
            path_width: 64.,
            resizing: None,
            focus_handle: cx.focus_handle(),
        }
    }

    /// The rows, in the order shown.
    pub fn entries(&self, cx: &App) -> Vec<Entry> {
        let active = self.host.active_view(cx);
        let mut entries: Vec<Entry> = self
            .host
            .views(cx)
            .into_iter()
            .map(|(view, second_view)| {
                let buffer = view.read(cx).buffer.read(cx);
                Entry {
                    name: buffer.display_name(),
                    path: buffer
                        .path()
                        .map(|path| path.display().to_string())
                        .unwrap_or_default(),
                    modified: buffer.is_modified(),
                    second_view,
                    active: active.as_ref() == Some(&view),
                    view,
                }
            })
            .collect();
        if let Some((column, reverse)) = self.sort {
            let key = |entry: &Entry| match column {
                Column::Name => entry.name.to_lowercase(),
                Column::Ext => entry.stem_and_ext().1.to_lowercase(),
                Column::Path => entry.path.to_lowercase(),
            };
            // Stable: equal keys keep the order of the tabs.
            entries.sort_by(|a, b| {
                let order = key(a).cmp(&key(b));
                if reverse { order.reverse() } else { order }
            });
        }
        entries
    }

    /// A click on a column's heading: by it, in reverse, then the order of the tabs.
    pub fn sort_by(&mut self, column: Column, cx: &mut Context<Self>) {
        self.sort = match self.sort {
            Some((sorted, false)) if sorted == column => Some((column, true)),
            Some((sorted, true)) if sorted == column => None,
            _ => Some((column, false)),
        };
        cx.notify();
    }

    fn heading(
        &self,
        column: Column,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let arrow = match self.sort {
            Some((sorted, false)) if sorted == column => " ▲",
            Some((sorted, true)) if sorted == column => " ▼",
            _ => "",
        };
        let col_width = match column {
            Column::Ext => self.ext_width,
            Column::Path => self.path_width,
            Column::Name => 0.,
        };
        let handle = (column != Column::Path).then(|| {
            let resize_col = if column == Column::Name {
                Column::Ext
            } else {
                Column::Path
            };
            div()
                .id((
                    "document-list-resize",
                    if column == Column::Name {
                        0usize
                    } else {
                        1usize
                    },
                ))
                .absolute()
                .top_0()
                .right(px(-2.))
                .w(px(5.))
                .h_full()
                .cursor_col_resize()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &gpui_kit::MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        let start_w = if resize_col == Column::Ext {
                            this.ext_width
                        } else {
                            this.path_width
                        };
                        let x: f32 = event.position.x.into();
                        this.resizing = Some((resize_col, x, start_w));
                    }),
                )
        });
        div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .h_full()
            .map(|el| match column {
                Column::Name => el.flex_1().min_w(px(40.)),
                Column::Ext | Column::Path => el.w(px(col_width)).flex_none(),
            })
            .when(column != Column::Path, |el| {
                el.border_r_1().border_color(gpui_kit::rgb(0x4d4d4d))
            })
            .child(
                div()
                    .id(label)
                    .debug_selector(move || format!("document-list-heading-{label}"))
                    .flex_1()
                    .min_w(px(0.))
                    .px_1()
                    .text_xs()
                    .font_weight(FontWeight::NORMAL)
                    .truncate()
                    .cursor_pointer()
                    .child(format!(
                        "{}{arrow}",
                        birchpad_i18n::get_or(
                            &format!("panels.document-list.{}", birchpad_i18n::slug(label)),
                            label
                        )
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(column, cx))),
            )
            .children(handle)
    }
}

impl Render for DocumentList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries(cx);
        let ext_width = self.ext_width;
        let path_width = self.path_width;
        let is_npp = birchpad_widgets::theme::current()
            .name
            .eq_ignore_ascii_case("Notepad++");
        let ui = birchpad_widgets::theme::ui();
        let col_border = if is_npp {
            gpui_kit::rgb(0x4d4d4d)
        } else {
            birchpad_widgets::theme::paint(ui.border)
        };
        let header_bg = if is_npp {
            gpui_kit::rgb(0x202020)
        } else {
            birchpad_widgets::theme::paint(ui.surface)
        };
        let body_bg = if is_npp {
            gpui_kit::rgb(0x3f3f3f)
        } else {
            birchpad_widgets::theme::paint(ui.background)
        };
        let active_bg = if is_npp {
            gpui_kit::rgb(0x282828)
        } else {
            birchpad_widgets::theme::paint(ui.selected)
        };
        let active_border = if is_npp {
            gpui_kit::rgb(0x4d4d4d)
        } else {
            birchpad_widgets::theme::paint(ui.border)
        };
        let hover_bg = if is_npp {
            gpui_kit::rgb(0x2d4960)
        } else {
            birchpad_widgets::theme::paint(ui.hovered)
        };
        let hover_border = if is_npp {
            gpui_kit::rgb(0x4f789a)
        } else {
            birchpad_widgets::theme::paint(ui.border)
        };
        let rows = entries.into_iter().enumerate().map(|(index, entry)| {
            let host = self.host.clone();
            let shown = entry.view.clone();
            let closed = entry.view.clone();
            let closing = self.host.clone();
            let (stem, ext) = entry.stem_and_ext();
            let name: SharedString = stem.into();
            let ext: SharedString = ext.into();
            div()
                .id(("document-list-row", index))
                .debug_selector(move || format!("document-list-{index}"))
                .flex()
                .flex_row()
                .h(px(19.))
                .items_center()
                .text_xs()
                .whitespace_nowrap()
                .overflow_hidden()
                .cursor_pointer()
                .border_1()
                .when(entry.active, |row| {
                    row.bg(active_bg).border_color(active_border)
                })
                .when(!entry.active, |row| {
                    row.border_color(gpui_kit::transparent_black())
                })
                .hover(move |s| s.bg(hover_bg).border_color(hover_border))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(40.))
                        .h_full()
                        .flex()
                        .items_center()
                        .px_1()
                        .overflow_hidden()
                        .border_r_1()
                        .border_color(col_border)
                        .when(entry.modified, |name| {
                            name.text_color(birchpad_widgets::theme::paint(
                                birchpad_widgets::theme::ui().modified,
                            ))
                        })
                        .child(div().w_full().truncate().child(name)),
                )
                .child(
                    div()
                        .w(px(ext_width))
                        .flex_none()
                        .h_full()
                        .flex()
                        .items_center()
                        .px_1()
                        .overflow_hidden()
                        .border_r_1()
                        .border_color(col_border)
                        .text_color(birchpad_widgets::theme::paint(
                            birchpad_widgets::theme::ui().muted,
                        ))
                        .child(div().w_full().truncate().child(ext)),
                )
                .child(
                    div()
                        .w(px(path_width))
                        .flex_none()
                        .h_full()
                        .flex()
                        .items_center()
                        .px_1()
                        .overflow_hidden()
                        .text_color(birchpad_widgets::theme::paint(
                            birchpad_widgets::theme::ui().muted,
                        ))
                        .child(div().w_full().truncate().child(entry.path.clone())),
                )
                .on_click(move |_, window, cx| {
                    host.activate(&shown, window, cx);
                    let focus = shown.read(cx).focus_handle.clone();
                    window.focus(&focus, cx);
                })
                .on_mouse_up(MouseButton::Middle, move |_, window, cx| {
                    closing.close(&closed, window, cx);
                })
        });
        div()
            .id("document-list")
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .flex_col()
            .bg(body_bg)
            .on_mouse_move(cx.listener(|this, event: &gpui_kit::MouseMoveEvent, _, cx| {
                if let Some((col, start_x, start_w)) = this.resizing {
                    let x: f32 = event.position.x.into();
                    let delta = start_x - x;
                    let new_w = (start_w + delta).clamp(28., 400.);
                    match col {
                        Column::Ext => this.ext_width = new_w,
                        Column::Path => this.path_width = new_w,
                        Column::Name => {}
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.resizing.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.resizing.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_none()
                    .h(px(20.))
                    .items_center()
                    .bg(header_bg)
                    .border_b_1()
                    .border_color(birchpad_widgets::theme::paint(ui.border))
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .border_x_1()
                            .border_color(header_bg)
                            .child(self.heading(Column::Name, "Name", cx))
                            .child(self.heading(Column::Ext, "Ext.", cx))
                            .child(self.heading(Column::Path, "Path", cx)),
                    ),
            )
            .child(
                div()
                    .id("document-list-rows")
                    .flex_1()
                    .overflow_y_scroll()
                    .children(rows),
            )
    }
}
