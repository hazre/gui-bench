//! The live updates: a tick every 100 ms while the switch is on, which the metric cards follow.
//!
//! The tick callback exists only while live is on. A registered tick callback counts as an
//! active animation in Blinc's scheduler, so one that is always registered keeps the window
//! painting at vsync and the window never settles — the measurements that wait for a still
//! window (the click into the search, the scroll back to the top) would time out.

use std::sync::Mutex;

use blinc_animation::TickCallbackId;
use blinc_app::windowed::WindowedContext;

use super::spec;
use super::state::View;

/// The registered callback, while live is on.
static TICK: Mutex<Option<TickCallbackId>> = Mutex::new(None);

/// Registers the tick callback when live turns on and removes it when live turns off.
pub fn sync(ctx: &mut WindowedContext, view: View) {
    let want = view.live.get();
    let mut slot = TICK.lock().expect("the tick slot");
    match (want, *slot) {
        (true, None) => {
            let id = ctx
                .animation_handle()
                .register_tick_callback(move |dt| advance(view, dt));
            *slot = id;
        }
        (false, Some(id)) => {
            ctx.animation_handle().remove_tick_callback(id);
            *slot = None;
        }
        _ => {}
    }
}

/// Advances the live tick by `dt` seconds, one tick per interval.
fn advance(view: View, dt: f32) {
    let interval = spec::LIVE_INTERVAL_MS as f32 / 1000.0;
    let mut acc = view.accum.get() + dt;
    let mut ticked = false;
    while acc >= interval {
        acc -= interval;
        ticked = true;
    }
    view.accum.set(acc);
    if ticked {
        view.tick.set(view.tick.get() + 1);
    }
}
