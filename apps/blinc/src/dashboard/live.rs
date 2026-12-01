//! The live updates: a tick every 100 ms while the switch is on, which the metric cards follow.
//!
//! The tick callback exists only while live is on, and the switch registers and removes it
//! directly through the scheduler handle. A registered tick callback counts as an active
//! animation in Blinc's scheduler, so one that is always registered keeps the window painting
//! and it never settles. A full rebuild is not an option either: `Signal::set_rebuild` does not
//! run the UI closure again while the Wayland keep-alive is off, and where it did, rebuilding
//! the 33,000 elements of the 3,000-row overview takes seconds.

use std::sync::{Arc, Mutex, OnceLock};

use blinc_animation::{SchedulerHandle, TickCallbackId};
use blinc_app::windowed::WindowedContext;

use super::spec;
use super::state::View;

/// The scheduler, once the app has a window.
static HANDLE: OnceLock<Arc<SchedulerHandle>> = OnceLock::new();
/// The app state, for the tick callback.
static VIEW: OnceLock<View> = OnceLock::new();
/// The registered callback, while live is on.
static TICK: Mutex<Option<TickCallbackId>> = Mutex::new(None);

/// Remembers the scheduler and the state. Runs on every build; only the first one counts.
pub fn init(ctx: &mut WindowedContext, view: View) {
    let _ = HANDLE.set(Arc::new(ctx.animation_handle()));
    let _ = VIEW.set(view);
}

/// Registers the tick callback when live turns on and removes it when live turns off.
pub fn toggle(on: bool) {
    let (Some(handle), Some(view)) = (HANDLE.get(), VIEW.get()) else {
        return;
    };
    let mut slot = TICK.lock().expect("the tick slot");
    if on && slot.is_none() {
        let view = *view;
        if let Some(id) = handle.register_tick_callback(move |dt| advance(view, dt)) {
            *slot = Some(id);
        }
    } else if !on {
        if let Some(id) = slot.take() {
            handle.remove_tick_callback(id);
        }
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
