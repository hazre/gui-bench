//! The orders card: the header with the column titles, and one row per order of the table.

use blinc_app::prelude::*;
use blinc_core::reactive::computed;
use blinc_layout::units::px;

use super::AppModel;
use super::spec;
use super::state::View;

/// The orders card of the overview.
pub fn table(model: &AppModel) -> Div {
    let view = model.view;
    div()
        .w_full()
        .class("card")
        .flex_col()
        .child(header(view))
        .child(div().w_full().flex_col().for_each(
            model.orders.clone(),
            |o: &spec::Order| o.number,
            |o: spec::Order| row(&o),
        ))
}

/// The header of the table: the column titles, the amount one clickable when sorting.
pub fn header(view: View) -> Div {
    let v = view;
    div()
        .w_full()
        .h(spec::TABLE_HEADER_HEIGHT)
        .flex_row()
        .class("header")
        .relative()
        .child(head_cell(spec::COLUMNS[0], spec::COL_ORDER))
        .child(head_cell(spec::COLUMNS[1], spec::COL_CUSTOMER))
        .child(head_cell(spec::COLUMNS[2], spec::COL_STATUS))
        .child(head_cell(spec::COLUMNS[3], spec::COL_PROGRESS))
        .child(
            div()
                .absolute()
                .right(24.0)
                .top(0.0)
                .h(spec::TABLE_HEADER_HEIGHT)
                .items_center()
                .child(
                    text(spec::COLUMNS[spec::SORT_COLUMN])
                        .size(12.0)
                        .weight(FontWeight::Bold)
                        .color(computed(move |g| {
                            if g.get(v.sorted).unwrap_or(false) {
                                Color::from_hex(spec::PRIMARY)
                            } else {
                                Color::from_hex(spec::MUTED)
                            }
                        })),
                ),
        )
        .child(
            div()
                .absolute()
                .left(spec::SORT_X)
                .top(0.0)
                .w(spec::SORT_WIDTH)
                .h(spec::TABLE_HEADER_HEIGHT)
                .on_click(move |_| v.sorted.set(!v.sorted.get())),
        )
}

/// One column title at `left`.
fn head_cell(label: &'static str, left: f32) -> Div {
    div()
        .absolute()
        .left(left)
        .top(0.0)
        .h(spec::TABLE_HEADER_HEIGHT)
        .items_center()
        .child(
            text(label)
                .size(12.0)
                .weight(FontWeight::Bold)
                .class("header-text"),
        )
}

/// One order row.
pub fn row(order: &spec::Order) -> Div {
    let (pill_bg, pill_fg) = order.status.colors();
    div()
        .w_full()
        .h(spec::ORDER_ROW_HEIGHT)
        .flex_row()
        .items_center()
        .class("row")
        .relative()
        .child(cell(
            spec::COL_ORDER,
            text(order.number_text()).size(14.0).class("row-muted"),
        ))
        .child(
            div()
                .absolute()
                .left(spec::COL_CUSTOMER)
                .top(0.0)
                .bottom(0.0)
                .flex_row()
                .items_center()
                .gap_px(12.0)
                .child(
                    div()
                        .w(spec::AVATAR)
                        .h(spec::AVATAR)
                        .rounded(spec::AVATAR / 2.0)
                        .items_center()
                        .justify_center()
                        .bg(Color::from_hex(order.avatar))
                        .child(
                            text(order.initials.clone())
                                .size(11.0)
                                .weight(FontWeight::Bold)
                                .class("white"),
                        ),
                )
                .child(text(order.customer.clone()).size(14.0).class("row-text")),
        )
        .child(cell(
            spec::COL_STATUS,
            div()
                .h(22.0)
                .rounded(11.0)
                .padding_x(px(10.0))
                .items_center()
                .bg(Color::from_hex(pill_bg))
                .child(
                    text(order.status.label())
                        .size(12.0)
                        .weight(FontWeight::Bold)
                        .color(Color::from_hex(pill_fg)),
                ),
        ))
        .child(cell(
            spec::COL_PROGRESS,
            div()
                .w(spec::PROGRESS_WIDTH)
                .h(spec::PROGRESS_HEIGHT)
                .rounded(3.0)
                .class("track")
                .child(
                    div()
                        .w(spec::PROGRESS_WIDTH * order.progress as f32 / 100.0)
                        .h(spec::PROGRESS_HEIGHT)
                        .rounded(3.0)
                        .class("fill"),
                ),
        ))
        .child(
            div()
                .absolute()
                .right(24.0)
                .top(0.0)
                .bottom(0.0)
                .items_center()
                .child(
                    text(order.amount())
                        .size(14.0)
                        .weight(FontWeight::Bold)
                        .class("row-strong"),
                ),
        )
}

/// A cell at `left` that spans the height of the row and centers its child vertically.
fn cell(left: f32, child: impl ElementBuilder + 'static) -> Div {
    div()
        .absolute()
        .left(left)
        .top(0.0)
        .bottom(0.0)
        .items_center()
        .child(child)
}
