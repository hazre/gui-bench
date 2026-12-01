//! The list scenario: the header of the orders over the full width, and the framework's virtual
//! list under it with one row per order index.

use std::sync::Arc;

use blinc_app::prelude::*;
use blinc_core::reactive::computed;
use blinc_layout::widgets::virtual_list::virtual_list;

use super::ListModel;
use super::orders;
use super::spec;

/// The header of the list, without the card corners of the app.
pub fn header(model: &ListModel) -> Div {
    let m = model.clone();
    let width = spec::WINDOW.0 - 24.0 - spec::SORT_WIDTH;
    div()
        .w_full()
        .h(spec::TABLE_HEADER_HEIGHT)
        .flex_row()
        .flex_shrink_0()
        .class("header-list")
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
                            if g.get(m.view.sorted).unwrap_or(false) {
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
                .left(width)
                .top(0.0)
                .w(spec::SORT_WIDTH)
                .h(spec::TABLE_HEADER_HEIGHT)
                .on_click(move |_| m.toggle_sorted()),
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

/// The virtual list that fills the rest of the window.
pub fn rows(indices: Arc<Vec<u32>>, count: usize) -> impl ElementBuilder {
    virtual_list(count, move |i| {
        let index = *indices.get(i).unwrap_or(&0) as usize;
        orders::row(&spec::order(index))
    })
    .w_full()
    .h_full()
    .estimated_item_height(spec::ORDER_ROW_HEIGHT)
    .into_div()
}
