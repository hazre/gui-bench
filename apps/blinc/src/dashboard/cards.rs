//! The overview page: the four metric cards, the chart card, and the filter card.

use blinc_app::prelude::*;
use blinc_core::reactive::computed;
use blinc_layout::binding::IntoReactive;
use blinc_layout::units::px;

use super::orders;
use super::spec;

/// The left edge of the content cards, and the top of the second row.
const CARD_X: f32 = spec::SIDEBAR_WIDTH + spec::CONTENT_PADDING;
const ROW2_TOP: f32 = spec::TOPBAR_HEIGHT + spec::CONTENT_PADDING + spec::KPI_HEIGHT + spec::GAP;
/// The left edge of the filter card.
const FILTERS_X: f32 = CARD_X + spec::CHART_WIDTH + spec::GAP;
use super::AppModel;
use super::state::View;

/// The page, top to bottom.
pub fn overview(model: &AppModel) -> Div {
    div()
        .w_full()
        .flex_col()
        .gap_px(spec::GAP)
        .child(kpis(model.view))
        .child(chart_and_filters(model))
        .child(orders::table(model))
}

/// The four metric cards, sharing the width.
fn kpis(view: View) -> Div {
    let mut row = div().w_full().flex_row().gap_px(spec::GAP);
    for k in 0..spec::KPI_COUNT {
        row = row.child(kpi(view, k));
    }
    row
}

/// One metric card: the label, the value, the delta pill, and the sparkline.
fn kpi(view: View, k: usize) -> Div {
    let item = spec::KPIS[k];
    let v = view;
    let value = computed(move |g| spec::kpi_value(k, g.get(v.tick).unwrap_or(0)));
    let mut spark = div()
        .absolute()
        .right(spec::CARD_PADDING)
        .bottom(spec::CARD_PADDING)
        .flex_row()
        .items_end()
        .gap_px(spec::SPARK_STEP - spec::SPARK_BAR_WIDTH);
    for height in item.spark {
        spark = spark.child(
            div()
                .w(spec::SPARK_BAR_WIDTH)
                .h(height)
                .rounded(2.0)
                .class("spark"),
        );
    }
    let (pill_bg, pill_text) = if item.up {
        ("pill-up", "pill-up-text")
    } else {
        ("pill-down", "pill-down-text")
    };
    div()
        .flex_1()
        .h(spec::KPI_HEIGHT)
        .class("card")
        .relative()
        .child(
            div()
                .absolute()
                .left(spec::CARD_PADDING)
                .top(18.0)
                .child(text(item.label.to_owned()).size(13.0).class("muted")),
        )
        .child(
            div().absolute().left(spec::CARD_PADDING).top(40.0).child(
                Text::bound(value.into_reactive())
                    .size(24.0)
                    .weight(FontWeight::Bold)
                    .class("value"),
            ),
        )
        .child(
            div()
                .absolute()
                .left(spec::CARD_PADDING)
                .top(78.0)
                .h(22.0)
                .rounded(11.0)
                .padding_x(px(8.0))
                .items_center()
                .class(pill_bg)
                .child(
                    text(item.delta.to_owned())
                        .size(12.0)
                        .weight(FontWeight::Bold)
                        .class(pill_text),
                ),
        )
        .child(spark)
}

/// The chart card and the filter card beside it.
fn chart_and_filters(model: &AppModel) -> Div {
    div()
        .w_full()
        .flex_row()
        .gap_px(spec::GAP)
        .child(chart(model.view))
        .child(filters(model))
}

/// The revenue chart: the title, the segmented control, and the plot of the selected series.
fn chart(view: View) -> Div {
    let v = view;
    let mut plot = div()
        .absolute()
        .left(spec::PLOT_X - CARD_X)
        .top(spec::PLOT_TOP - ROW2_TOP)
        .w(spec::CHART_SLOT * spec::CHART_BARS as f32)
        .h(spec::PLOT_BOTTOM - spec::PLOT_TOP);
    for y in spec::GRID_LINES {
        plot = plot.child(
            div()
                .absolute()
                .left(0.0)
                .top(y - spec::PLOT_TOP)
                .w(spec::CHART_SLOT * spec::CHART_BARS as f32)
                .h(1.0)
                .class("grid-line"),
        );
    }
    for i in 0..spec::CHART_BARS {
        plot = plot.child(bar_slot(v, i));
    }
    div()
        .flex_1()
        .h(spec::ROW2_HEIGHT)
        .class("card")
        .relative()
        .child(
            div()
                .absolute()
                .left(spec::CARD_PADDING)
                .top(spec::CARD_PADDING)
                .child(
                    text(spec::CHART_TITLE)
                        .size(spec::TITLE_FONT)
                        .weight(FontWeight::Bold)
                        .class("card-title"),
                ),
        )
        .child(segments(v))
        .child(plot)
}

/// The three segments of the chart, the selected one painted white.
fn segments(view: View) -> Div {
    let v = view;
    let mut track = div()
        .absolute()
        .right(spec::CARD_PADDING)
        .top(16.0)
        .h(32.0)
        .rounded(8.0)
        .p_px(2.0)
        .flex_row()
        .class("segment-track");
    for (i, label) in spec::SEGMENTS.iter().enumerate() {
        track = track.child(
            div()
                .w(spec::SEGMENT_WIDTH)
                .h(spec::SEGMENT_HEIGHT)
                .rounded(6.0)
                .items_center()
                .justify_center()
                .class("segment")
                .class_when(
                    "segment-on",
                    computed(move |g| g.get(v.series).unwrap_or(0) == i),
                )
                .on_click(move |_| v.series.set(i))
                .child(
                    text(*label)
                        .size(13.0)
                        .weight(FontWeight::Bold)
                        .class("segment-text"),
                ),
        );
    }
    track
}

/// One slot of the plot: the previous period behind the current bar while compare is on.
fn bar_slot(view: View, i: usize) -> Div {
    let v = view;
    let wide = computed(move |g| spec::bar_height(g.get(v.series).unwrap_or(0), i));
    let narrow = computed(move |g| spec::bar_height(g.get(v.series).unwrap_or(0), i));
    let previous = computed(move |g| spec::previous_height(g.get(v.series).unwrap_or(0), i));
    let compare = computed(move |g| g.get(v.compare).unwrap_or(false));
    let plain = computed(move |g| !g.get(v.compare).unwrap_or(false));
    div()
        .absolute()
        .left(i as f32 * spec::CHART_SLOT)
        .bottom(0.0)
        .w(spec::CHART_SLOT)
        .h(spec::PLOT_BOTTOM - spec::PLOT_TOP)
        .child(
            div()
                .absolute()
                .left(3.0)
                .bottom(0.0)
                .w(8.0)
                .h(previous)
                .class("bar-prev")
                .class_when("bar-hidden", plain),
        )
        .child(
            div()
                .absolute()
                .left(4.0)
                .bottom(0.0)
                .w(17.0)
                .h(wide)
                .class("bar")
                .class_when("bar-hidden", compare.clone()),
        )
        .child(
            div()
                .absolute()
                .left(13.0)
                .bottom(0.0)
                .w(8.0)
                .h(narrow)
                .class("bar")
                .class_when(
                    "bar-hidden",
                    computed(move |g| g.get(v.compare).unwrap_or(false)),
                ),
        )
}

/// The filter card: the status checkboxes, the compare switch, and the buttons.
fn filters(model: &AppModel) -> Div {
    let v = model.view;
    let mut checks = div()
        .absolute()
        .left(spec::CARD_PADDING - 8.0)
        .top(spec::CHECK_TOP - ROW2_TOP)
        .flex_col();
    for k in 0..spec::Status::ALL.len() {
        checks = checks.child(
            div().h(32.0).flex_row().items_center().child(
                checkbox_labeled(v.shown[k], spec::Status::ALL[k].label())
                    .checkbox_size(spec::CHECK_SIZE)
                    .gap(2.5)
                    .label_font_size(spec::FONT_SIZE)
                    .class("filter-check"),
            ),
        );
    }
    let search = model.search.clone();
    div()
        .w(spec::FILTERS_WIDTH)
        .h(spec::ROW2_HEIGHT)
        .class("card")
        .relative()
        .child(
            div()
                .absolute()
                .left(spec::CARD_PADDING)
                .top(spec::CARD_PADDING)
                .child(
                    text(spec::FILTERS_TITLE)
                        .size(spec::TITLE_FONT)
                        .weight(FontWeight::Bold)
                        .class("card-title"),
                ),
        )
        .child(checks)
        .child(
            div()
                .absolute()
                .left(spec::CARD_PADDING)
                .right(spec::CARD_PADDING)
                .top(spec::COMPARE_Y - ROW2_TOP)
                .h(28.0)
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text(spec::COMPARE_LABEL)
                        .size(spec::FONT_SIZE)
                        .class("row-text"),
                )
                .child(super::switch::switch(v.compare).class("switch")),
        )
        .child(
            div()
                .absolute()
                .left(spec::RESET_X - FILTERS_X)
                .top(spec::BUTTONS_Y - ROW2_TOP)
                .flex_row()
                .gap_px(12.0)
                .child(
                    div()
                        .w(spec::BUTTON_WIDTH)
                        .h(spec::CONTROL_HEIGHT)
                        .rounded(8.0)
                        .items_center()
                        .justify_center()
                        .class("btn-secondary")
                        .on_click(move |_| {
                            if let Ok(mut data) = search.lock() {
                                data.value.clear();
                                data.cursor = 0;
                            }
                            v.reset();
                            v.page.set_rebuild(v.page.get());
                        })
                        .child(
                            text(spec::RESET_LABEL)
                                .size(spec::FONT_SIZE)
                                .weight(FontWeight::Bold)
                                .class("btn-secondary-text"),
                        ),
                )
                .child(
                    div()
                        .w(spec::BUTTON_WIDTH)
                        .h(spec::CONTROL_HEIGHT)
                        .rounded(8.0)
                        .items_center()
                        .justify_center()
                        .class("btn-primary")
                        .child(
                            text(spec::APPLY_LABEL)
                                .size(spec::FONT_SIZE)
                                .weight(FontWeight::Bold)
                                .class("btn-primary-text"),
                        ),
                ),
        )
}
