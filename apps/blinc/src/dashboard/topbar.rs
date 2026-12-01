//! The white top bar: the page title, the search input, the live switch with its spinner, the
//! export button with its menu, and the avatar. Typing into the search sets the query that
//! filters the orders; a click on the export button opens and closes the menu.

use blinc_app::prelude::*;
use blinc_core::reactive::{Computed, computed};
use blinc_layout::binding::IntoReactive;
use blinc_layout::units::px;
use blinc_layout::widgets::text_input::SharedTextInputState;

use super::spec;
use super::state::View;

/// The bar. The inner height is the spec's 64 px less its 1 px bottom border.
pub fn topbar(view: View, title: &Computed<String>, search: &SharedTextInputState) -> Div {
    let v = view;
    div()
        .w_full()
        .h(spec::TOPBAR_HEIGHT)
        .flex_row()
        .class("topbar")
        .relative()
        .child(
            div()
                .absolute()
                .left(spec::TOPBAR_TITLE_X - spec::SIDEBAR_WIDTH)
                .top(0.0)
                .h(spec::TOPBAR_HEIGHT - 1.0)
                .items_center()
                .child(
                    Text::bound(title.clone().into_reactive())
                        .size(spec::TITLE_FONT + 4.0)
                        .weight(FontWeight::Bold)
                        .class("topbar-title"),
                ),
        )
        .child(
            div()
                .absolute()
                .left(spec::SEARCH_X - spec::SIDEBAR_WIDTH)
                .top(14.0)
                .child(
                    text_input(search)
                        .w(spec::SEARCH_WIDTH)
                        .h(spec::CONTROL_HEIGHT)
                        .text_size(spec::FONT_SIZE)
                        .padding_x(12.0)
                        .class("search")
                        .on_change(move |value| v.query.set(value.to_owned())),
                ),
        )
        .child(
            div()
                .absolute()
                .left(spec::LIVE_X - spec::SIDEBAR_WIDTH)
                .top(spec::LIVE_Y)
                .w(spec::SWITCH_WIDTH)
                .h(spec::SWITCH_HEIGHT)
                .child(super::switch::switch_with(
                        v.live,
                        Some(std::sync::Arc::new(super::live::toggle)),
                    )),
        )
        .child(
            div()
                .w(spec::SPINNER_SIZE)
                .h(spec::SPINNER_SIZE)
                .rounded(spec::SPINNER_RADIUS)
                .class("spinner")
                .class_when(
                    "spinner-on",
                    computed(move |g| g.get(v.live).unwrap_or(false)),
                )
                .absolute()
                .left(spec::SPINNER_X - spec::SIDEBAR_WIDTH)
                .top(20.0),
        )
        .child(export(v))
        .child(
            div()
                .absolute()
                .left(spec::TOPBAR_AVATAR_X - spec::SIDEBAR_WIDTH)
                .top(14.0)
                .w(spec::CONTROL_HEIGHT)
                .h(spec::CONTROL_HEIGHT)
                .rounded(spec::CONTROL_HEIGHT / 2.0)
                .items_center()
                .justify_center()
                .class("avatar")
                .child(
                    text(spec::USER_INITIALS)
                        .size(13.0)
                        .weight(FontWeight::Bold)
                        .class("avatar-text"),
                ),
        )
}

/// The primary button and the menu it opens under itself.
fn export(view: View) -> Div {
    let v = view;
    div()
        .absolute()
        .left(spec::EXPORT_X - spec::SIDEBAR_WIDTH)
        .top(14.0)
        .w(spec::EXPORT_WIDTH)
        .h(spec::CONTROL_HEIGHT)
        .rounded(8.0)
        .items_center()
        .justify_center()
        .class("btn-primary")
        .on_click(move |_| v.menu.set(!v.menu.get()))
        .child(
            text(spec::EXPORT_LABEL)
                .size(spec::FONT_SIZE)
                .weight(FontWeight::Bold)
                .class("btn-primary-text"),
        )
        .child(menu(v))
}

/// The box of items under the button, shown while the menu is open.
fn menu(view: View) -> Div {
    let v = view;
    let mut items = div()
        .w_full()
        .flex_col()
        .p_px(spec::MENU_PADDING)
        .gap_px(0.0);
    for label in spec::MENU_ITEMS {
        items = items.child(
            div()
                .w_full()
                .h(spec::MENU_ITEM_HEIGHT)
                .rounded(6.0)
                .items_center()
                .padding_x(px(12.0))
                .class("menu-item")
                .on_click(move |_| v.menu.set(false))
                .child(text(label).size(spec::FONT_SIZE).class("row-text")),
        );
    }
    div()
        .w(spec::MENU_WIDTH)
        .absolute()
        .left(0.0)
        .top(spec::MENU_Y - 14.0)
        .class("menu")
        .class_when(
            "menu-open",
            computed(move |g| g.get(v.menu).unwrap_or(false)),
        )
        .child(items)
}
