//! The building blocks every screen is made of.
use crate::Action;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

pub(crate) const IDLE: Color = Color::srgb(0.21, 0.2, 0.27);
pub(crate) const CHOSEN: Color = Color::srgb(0.52, 0.4, 0.1);
pub(crate) const GO: Color = Color::srgb(0.17, 0.42, 0.22);
pub(crate) const DANGER: Color = Color::srgb(0.55, 0.14, 0.14);
pub(crate) const PANEL: Color = Color::srgba(0.12, 0.11, 0.16, 0.94);
pub(crate) const EDGE: Color = Color::srgb(0.4, 0.37, 0.48);
pub(crate) const GOLD: Color = Color::srgb(0.95, 0.8, 0.35);
pub(crate) const DIM: Color = Color::srgb(0.72, 0.72, 0.76);
pub(crate) const GOOD: Color = Color::srgb(0.45, 0.9, 0.5);
pub(crate) const BAD: Color = Color::srgb(1., 0.5, 0.45);

#[derive(Component)]
pub(crate) struct Shade(Color);

pub(crate) fn label(parent: &mut ChildSpawnerCommands, value: impl Into<String>, size: f32, color: Color) {
    parent.spawn((Text::new(value), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(color)));
}

pub(crate) fn text(parent: &mut ChildSpawnerCommands, value: impl Into<String>) {
    label(parent, value, 15., Color::WHITE);
}

/// 44px is the smallest comfortable touch target.
fn button_node() -> Node {
    Node { min_height: px(44), padding: px(10).horizontal(), column_gap: px(6), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: px(1).all(), border_radius: BorderRadius::all(px(6)), ..default() }
}

/// A button with any content, filled with `shade` and outlined with `edge`.
pub(crate) fn tile(parent: &mut ChildSpawnerCommands, action: Action, shade: Color, edge: Color, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent.spawn((action, Button, Hovered::default(), Shade(shade), button_node(), BackgroundColor(shade), BorderColor::all(edge))).with_children(fill);
}

pub(crate) fn colored(parent: &mut ChildSpawnerCommands, value: impl Into<String>, action: Action, shade: Color) {
    let value = value.into();
    tile(parent, action, shade, EDGE, |b| text(b, value));
}

pub(crate) fn button(parent: &mut ChildSpawnerCommands, value: impl Into<String>, action: Action, chosen: bool) {
    colored(parent, value, action, if chosen { CHOSEN } else { IDLE });
}

/// A button for an irreversible action: it turns red and asks before acting.
pub(crate) fn guarded(parent: &mut ChildSpawnerCommands, value: &str, action: Action, confirm: Option<Action>) {
    if confirm == Some(action) {
        colored(parent, format!("Confirm: {value}?"), action, DANGER);
    } else {
        button(parent, value, action, false);
    }
}

/// Lightens the button under the pointer.
pub(crate) fn hover(mut buttons: Query<(&Hovered, &Shade, &mut BackgroundColor), Changed<Hovered>>) {
    for (hovered, shade, mut background) in &mut buttons {
        background.0 = if hovered.0 { shade.0.mix(&Color::WHITE, 0.15) } else { shade.0 };
    }
}

pub(crate) fn icon(parent: &mut ChildSpawnerCommands, image: Handle<Image>, size: f32) {
    parent.spawn((ImageNode::new(image), Node { width: px(size), height: px(size), flex_shrink: 0., ..default() }));
}

pub(crate) fn row(parent: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(6), align_items: AlignItems::Center, ..default() })
        .with_children(fill);
}

/// Panels side by side that stack when the window is narrow.
pub(crate) fn columns(parent: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(10), row_gap: px(10), align_items: AlignItems::FlexStart, ..default() })
        .with_children(fill);
}

/// A boxed group of related things, at least `width` wide; 0 just fits its content.
pub(crate) fn panel(parent: &mut ChildSpawnerCommands, width: f32, edge: Color, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    // Inside a column the basis would be a height, so a fitted panel must leave it alone.
    let (basis, grow) = if width > 0. { (px(width), 1.) } else { (Val::Auto, 0.) };
    let node = Node { flex_direction: FlexDirection::Column, flex_basis: basis, flex_grow: grow, max_width: percent(100), row_gap: px(6), padding: px(10).all(), border: px(1).all(), border_radius: BorderRadius::all(px(8)), ..default() };
    parent.spawn((node, BackgroundColor(PANEL), BorderColor::all(edge))).with_children(fill);
}

/// Text that wraps beside the buttons of its row instead of dropping below them.
pub(crate) fn prose(parent: &mut ChildSpawnerCommands, value: impl Into<String>) {
    let node = Node { flex_basis: px(300), flex_grow: 1., ..default() };
    parent.spawn((Text::new(value), TextFont { font_size: FontSize::Px(15.), ..default() }, node));
}

/// Shows one page of a list, with arrows when there is more.
pub(crate) fn paged(parent: &mut ChildSpawnerCommands, page: usize, len: usize, size: usize, mut line: impl FnMut(&mut ChildSpawnerCommands, usize)) {
    let pages = len.div_ceil(size).max(1);
    let page = page.min(pages - 1);
    for i in (page * size..len).take(size) {
        row(parent, |r| line(r, i));
    }
    pager(parent, page, pages);
}

pub(crate) fn pager(parent: &mut ChildSpawnerCommands, page: usize, pages: usize) {
    if pages > 1 {
        row(parent, |r| {
            if page > 0 {
                button(r, "< Previous", Action::Page(page - 1), false);
            }
            text(r, format!("page {}/{pages}", page + 1));
            if page + 1 < pages {
                button(r, "Next >", Action::Page(page + 1), false);
            }
        });
    }
}
