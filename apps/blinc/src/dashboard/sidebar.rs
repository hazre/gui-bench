//! The dark sidebar: the brand, the nine nav items, and the user block at the bottom. A click on
//! an item makes it the page; the active item is a class the stylesheet paints.

use blinc_app::prelude::*;
use blinc_core::reactive::computed;
use blinc_layout::units::px;

use super::spec;
use super::state::View;

/// The whole column.
pub fn sidebar(view: View) -> Div {
    div()
        .w(spec::SIDEBAR_WIDTH)
        .h_full()
        .flex_col()
        .class("sidebar")
        .child(brand())
        .child(nav(view))
        .child(div().flex_1())
        .child(div().w_full().h(1.0).class("side-rule"))
        .child(user())
}

/// The logo and the app name.
fn brand() -> Div {
    div()
        .w_full()
        .h(80.0)
        .relative()
        .child(
            div()
                .absolute()
                .left(20.0)
                .top(18.0)
                .w(spec::LOGO_SIZE)
                .h(spec::LOGO_SIZE)
                .rounded(spec::LOGO_RADIUS)
                .class("logo"),
        )
        .child(
            div()
                .absolute()
                .left(60.0)
                .top(0.0)
                .h(64.0)
                .items_center()
                .child(
                    text(spec::APP_NAME)
                        .size(spec::TITLE_FONT)
                        .weight(FontWeight::Bold)
                        .class("brand-name"),
                ),
        )
}

/// The nav items, top to bottom.
fn nav(view: View) -> Div {
    let mut column = div()
        .w_full()
        .flex_col()
        .padding_x(px(spec::NAV_X))
        .gap_px(4.0);
    for i in 0..spec::NAV_ITEMS.len() {
        column = column.child(nav_item(view, i));
    }
    column
}

/// One nav item: its icon box, its label, and the unread badge on the messages item.
fn nav_item(view: View, i: usize) -> Div {
    let v = view;
    let mut item = div()
        .w(spec::NAV_WIDTH)
        .h(spec::NAV_HEIGHT)
        .flex_row()
        .items_center()
        .padding_x(px(16.0))
        .gap_px(12.0)
        .class("nav")
        .class_when(
            "nav-active",
            computed(move |g| g.get(v.page).unwrap_or(0) == i),
        )
        .on_click(move |_| v.page.set(i))
        .child(
            div()
                .w(spec::NAV_ICON)
                .h(spec::NAV_ICON)
                .rounded(4.0)
                .class("nav-icon"),
        )
        .child(
            text(spec::NAV_ITEMS[i])
                .size(spec::FONT_SIZE)
                .class("nav-label"),
        )
        .child(div().flex_1());
    if i == spec::BADGE_ITEM {
        item = item.child(
            div()
                .h(20.0)
                .rounded(10.0)
                .padding_x(px(7.0))
                .items_center()
                .justify_center()
                .class("badge")
                .child(
                    text(spec::BADGE_COUNT.to_string())
                        .size(12.0)
                        .weight(FontWeight::Bold)
                        .class("badge-text"),
                ),
        );
    }
    item
}

/// The rule, the avatar and the name of the user at the bottom.
fn user() -> Div {
    div()
        .w_full()
        .h(79.0)
        .flex_row()
        .items_start()
        .padding_x(px(20.0))
        .padding_y(px(19.0))
        .gap_px(12.0)
        .child(
            div()
                .w(spec::USER_AVATAR)
                .h(spec::USER_AVATAR)
                .rounded(spec::USER_AVATAR / 2.0)
                .items_center()
                .justify_center()
                .class("side-avatar")
                .child(
                    text(spec::USER_INITIALS)
                        .size(12.0)
                        .weight(FontWeight::Bold)
                        .class("avatar-text"),
                ),
        )
        .child(
            div()
                .h(spec::USER_AVATAR)
                .flex_col()
                .justify_center()
                .child(
                    text(spec::USER_NAME)
                        .size(spec::FONT_SIZE)
                        .class("side-user-name"),
                )
                .child(text(spec::USER_ROLE).size(12.0).class("side-user-role")),
        )
}
