//! The signals the dashboard reads and writes: one per value of the spec, created once per
//! process so they outlive every rebuild of the UI tree.

use blinc_core::reactive::{Signal, signal};

use super::spec;

/// The state that the filter card resets and every part of the page reads.
#[derive(Clone, Copy)]
pub struct View {
    /// The active nav item, an index of `NAV_ITEMS`.
    pub page: Signal<usize>,
    /// The search text.
    pub query: Signal<String>,
    /// `shown[k]` for `Status::ALL[k]`.
    pub shown: [Signal<bool>; 4],
    /// Whether the chart shows the previous period too.
    pub compare: Signal<bool>,
    /// The index of the selected segment in `SEGMENTS`.
    pub series: Signal<usize>,
    /// Whether the orders are sorted by amount.
    pub sorted: Signal<bool>,
    /// Whether the export menu is open.
    pub menu: Signal<bool>,
    /// Whether the live updates run.
    pub live: Signal<bool>,
    /// The live tick, 0 at startup.
    pub tick: Signal<u64>,
    /// A counter that changes when the list has to be built again.
    pub generation: Signal<u64>,
    /// The time carried over between live ticks.
    pub accum: Signal<f32>,
}

impl View {
    /// Creates the signals in their startup state.
    pub fn new() -> Self {
        Self {
            page: signal(0),
            query: signal(String::new()),
            shown: std::array::from_fn(|_| signal(true)),
            compare: signal(false),
            series: signal(0),
            sorted: signal(false),
            menu: signal(false),
            live: signal(false),
            tick: signal(0),
            generation: signal(0),
            accum: signal(0.0),
        }
    }

    /// The page of the active nav item.
    pub fn page(self) -> spec::Page {
        spec::page(self.page.get())
    }

    /// Checks every status, turns compare off, selects the first segment, clears the search and
    /// the sorting.
    pub fn reset(self) {
        for shown in self.shown {
            shown.set(true);
        }
        self.compare.set(false);
        self.series.set(0);
        self.query.set(String::new());
        self.sorted.set(false);
    }

    /// Flips the sorting of the orders and refreshes the indices of the list.
    pub fn toggle_sorted(self, count: usize) {
        let sorted = !self.sorted.get();
        self.sorted.set(sorted);
        self.generation.set(self.generation.get() + 1);
        let _ = count;
    }
}
