//! The switch of the spec: a 40x22 track with an 18 px knob, on the right when it is on.
//!
//! Blinc's switch lives in `blinc_cn` (`cn::switch`, 44x24 at the medium size, themed by
//! `CN_STYLES`); the layout crate's `toggle` is a labelled on/off control, not a moving switch.
//! The app builds the spec's 40x22 control from a div, and the runner records the departure.
//!
//! The click handler sits on a transparent overlay above the knob: the knob slides under the
//! pointer while the switch is on, and a handler on the track alone is not enough — with the
//! knob at the pointer the press never reached the track.

use std::sync::Arc;

use blinc_app::prelude::*;
use blinc_core::reactive::{Signal, computed};

/// Work that follows a click on the switch.
pub type After = Arc<dyn Fn(bool) + Send + Sync>;

/// A switch that reads and writes `on`.
pub fn switch(on: Signal<bool>) -> Div {
    switch_with(on, None)
}

/// A switch that reads and writes `on`, then runs `after` with the new value.
pub fn switch_with(on: Signal<bool>, after: Option<After>) -> Div {
    let knob_on = computed(move |g| g.get(on).unwrap_or(false));
    div()
        .w(40.0)
        .h(22.0)
        .rounded(11.0)
        .class("switch")
        .class_when("switch-on", knob_on.clone())
        .child(
            div()
                .w(18.0)
                .h(18.0)
                .rounded(9.0)
                .absolute()
                .top(2.0)
                .left(2.0)
                .class("knob")
                .pointer_events_none()
                .class_when("knob-on", knob_on),
        )
        .child(
            div()
                .absolute()
                .left(0.0)
                .top(0.0)
                .w(40.0)
                .h(22.0)
                .rounded(11.0)
                .on_click(move |_| {
                    let next = !on.get();
                    on.set(next);
                    if let Some(after) = &after {
                        after(next);
                    }
                }),
        )
}
