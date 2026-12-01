//! The app scenario (`apps/shared/dashboard.rs`): a sidebar with the nav, a top bar with the
//! search, the live switch and the export menu, and one scroll container with the page of the
//! active nav item: the overview (the metric cards, the chart and filter cards, and a table of
//! `count` orders), the messages feed, or an empty page. The values are signals and the looks
//! are a stylesheet, the way the Blinc book teaches both.

#![allow(dead_code)]

mod cards;
mod list;
mod live;
mod messages;
mod orders;
mod sidebar;
#[path = "../../../shared/dashboard.rs"]
pub mod spec;
mod state;
mod switch;
mod topbar;

use std::sync::Arc;

use blinc_app::prelude::*;
use blinc_app::windowed::WindowedContext;
use blinc_core::reactive::{Computed, computed, signal};
use blinc_layout::widgets::text_input::SharedTextInputState;

pub use state::View;

/// The look of both scenarios.
pub const STYLE: &str = include_str!("dashboard.css");

/// The state of the app scenario.
#[derive(Clone)]
pub struct AppModel {
    pub view: View,
    pub count: usize,
    /// The orders that pass the filters, in the order the table shows them.
    pub orders: Computed<Vec<spec::Order>>,
    pub title: Computed<String>,
    /// The data of the search input, shared with its widget.
    pub search: SharedTextInputState,
}

/// The state of the list scenario.
#[derive(Clone)]
pub struct ListModel {
    pub view: View,
    pub count: usize,
    /// The row indices of the list, by amount when sorted.
    pub indices: Signal<Arc<Vec<u32>>>,
    pub title: Computed<String>,
}

impl AppModel {
    /// Creates the signals and the derived values in their startup state.
    pub fn new(count: usize) -> Self {
        let view = View::new();
        Self {
            view,
            count,
            orders: orders_of(view, count),
            title: title_of(view),
            search: blinc_layout::widgets::text_input::text_input_data_with_placeholder(
                spec::SEARCH_PLACEHOLDER,
            ),
        }
    }
}

impl ListModel {
    /// Creates the signals and the row indices in their startup state.
    pub fn new(count: usize) -> Self {
        let view = View::new();
        Self {
            view,
            count,
            indices: signal(Arc::new(spec::list_order(count, false))),
            title: title_of(view),
        }
    }

    /// Flips the sorting of the list, refreshes its indices and builds the rows again.
    pub fn toggle_sorted(&self) {
        let sorted = !self.view.sorted.get();
        self.view.sorted.set(sorted);
        self.indices
            .set(Arc::new(spec::list_order(self.count, sorted)));
        self.view.generation.set(self.view.generation.get() + 1);
    }
}

/// The title of the top bar: the name of the active nav item.
fn title_of(view: View) -> Computed<String> {
    computed(move |g| {
        let page = g.get(view.page).unwrap_or(0);
        spec::NAV_ITEMS[page.min(spec::NAV_ITEMS.len() - 1)].to_string()
    })
}

/// The orders that pass the status filter and the search, sorted when the title asks for it.
fn orders_of(view: View, count: usize) -> Computed<Vec<spec::Order>> {
    computed(move |g| {
        let shown = [
            g.get(view.shown[0]).unwrap_or(true),
            g.get(view.shown[1]).unwrap_or(true),
            g.get(view.shown[2]).unwrap_or(true),
            g.get(view.shown[3]).unwrap_or(true),
        ];
        let query = g.get(view.query).unwrap_or_default();
        let sorted = g.get(view.sorted).unwrap_or(false);
        let rows: Vec<spec::Order> = (0..count)
            .map(spec::order)
            .filter(|o| spec::visible(o, &shown, &query))
            .collect();
        spec::arranged(rows, sorted)
    })
}

/// Runs the app scenario: the sidebar beside the top bar and the page of the active nav item.
pub fn app(ctx: &mut WindowedContext, model: &AppModel) -> impl ElementBuilder + use<> {
    if ctx.rebuild_count == 0 {
        ctx.add_css(STYLE);
    }
    live::sync(ctx, model.view);
    let view = model.view;
    div()
        .w(ctx.width)
        .h(ctx.height)
        .flex_row()
        .class("page")
        .child(sidebar::sidebar(view))
        .child(
            div()
                .flex_1()
                .h_full()
                .flex_col()
                .child(topbar::topbar(view, &model.title, &model.search))
                .child(app_content(model)),
        )
}

/// The scroll container of the content with the page of the active nav item.
///
/// The page is a one-item region keyed by the nav item: a click on the nav swaps that child and
/// leaves the rest of the tree alone. A full rebuild (`Signal::set_rebuild`) does not reach the
/// closure again under `BLINC_KEEP_ALIVE=0`, so the region is what makes the switch work.
fn app_content(model: &AppModel) -> impl ElementBuilder + use<> {
    let view = model.view;
    let model = model.clone();
    scroll()
        .w_full()
        .h_full()
        .bg(Color::from_hex(spec::PAGE_BG))
        .child(
            div()
                .w_full()
                .p_px(spec::CONTENT_PADDING)
                .flex_col()
                .gap_px(spec::GAP)
                .for_each(
                    computed(move |g| vec![g.get(view.page).unwrap_or(0)]),
                    |page: &usize| *page,
                    move |page: usize| page_of(&model, page),
                ),
        )
}

/// The page of nav item `page`.
fn page_of(model: &AppModel, page: usize) -> Div {
    match spec::page(page) {
        spec::Page::Overview => cards::overview(model),
        spec::Page::Messages => messages::feed(model.count),
        spec::Page::Empty => empty(),
    }
}

/// The page of the nav items without content.
fn empty() -> Div {
    div()
        .w_full()
        .h(48.0)
        .items_center()
        .justify_center()
        .child(text(spec::EMPTY_LABEL).size(14.0).class("muted"))
}

/// Runs the list scenario: the header of the orders and the virtual list under it.
pub fn list_view(ctx: &mut WindowedContext, model: &ListModel) -> impl ElementBuilder + use<> {
    if ctx.rebuild_count == 0 {
        ctx.add_css(STYLE);
    }
    let view = model.view;
    let model = model.clone();
    div()
        .w(ctx.width)
        .h(ctx.height)
        .flex_col()
        .class("page")
        .child(list::header(&model))
        .child(div().w_full().flex_1().for_each(
            computed(move |g| vec![g.get(view.generation).unwrap_or(0)]),
            |generation: &u64| *generation,
            move |_| list::rows(model.indices.get(), model.count),
        ))
}
