//! The switch of the spec: a 40x22 track with an 18 px knob, on the right when it is on.
//!
//! Blinc's switch lives in `blinc_cn` (`cn::switch`, 44x24 at the medium size, themed by
//! `CN_STYLES`); the layout crate's `toggle` is a labelled on/off control, not a moving switch.
//! The app builds the spec's 40x22 control from a div, and the runner records the departure.

use blinc_app::prelude::*;
use blinc_core::reactive::{Signal, computed};

/// A switch that reads and writes `on`.
pub fn switch(on: Signal<bool>) -> Div {
    switch_with(on, false)
}

/// A switch whose click also builds the UI again, for a value the page structure reads.
pub fn switch_rebuild(on: Signal<bool>) -> Div {
    switch_with(on, true)
}

/// A switch that reads and writes `on`, rebuilding the UI on a click when `rebuild` is set.
fn switch_with(on: Signal<bool>, rebuild: bool) -> Div {
    div()
        .w(40.0)
        .h(22.0)
        .rounded(11.0)
        .class("switch")
        .class_when("switch-on", computed(move |g| g.get(on).unwrap_or(false)))
        .on_click(move |_| {
            if rebuild {
                on.set_rebuild(!on.get());
            } else {
                on.set(!on.get());
            }
        })
        .child(
            div()
                .w(18.0)
                .h(18.0)
                .rounded(9.0)
                .absolute()
                .top(2.0)
                .left(2.0)
                .class("knob")
                .class_when("knob-on", computed(move |g| g.get(on).unwrap_or(false))),
        )
}
