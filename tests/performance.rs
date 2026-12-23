//! Measure real CPU work with a wall clock, independent of the simulated UI clock.
//! Reproduce with cargo test --release --test performance -- --nocapture.
use material_ui::{ListView, Suggestions};
use maui::{
    Context, ScrollStrategy, TestAppContext, UniformListScrollHandle, Window, div, prelude::*, px,
};
use std::{
    cell::Cell,
    hint::black_box,
    rc::Rc,
    time::{Duration, Instant},
};

fn report(metric: &str, mut samples: Vec<Duration>) -> Duration {
    samples.sort_unstable();
    let p95 = samples[samples.len() * 95 / 100];
    println!(
        "{metric}   p50 {:?}   p95 {p95:?}",
        samples[samples.len() / 2]
    );
    p95
}

#[test]
fn search_and_cache_cost() {
    let data = Suggestions::new((0..100_000).map(|i| format!("Row {i}")));
    let start = Instant::now();
    let rows = data.matching("99999", 10);
    println!(
        "First query including normalization   {:?}",
        start.elapsed()
    );
    assert_eq!(rows.source_index(0), Some(99999));
    let mut scans = vec![];
    let mut hits = vec![];
    for _ in 0..21 {
        let start = Instant::now();
        assert_eq!(black_box(data.matching(black_box("99999"), 10)).len(), 1);
        scans.push(start.elapsed());
        let start = Instant::now();
        for _ in 0..1000 {
            assert!(black_box(&rows).is_current(black_box(&data), black_box("99999"), 10));
            black_box(rows.clone());
        }
        hits.push(start.elapsed());
    }
    let scan = report("Full 100k query", scans);
    let hit = report("1,000 cache hits", hits);
    assert!(hit < scan, "cached query scales with row count");
}

struct Bench {
    handle: UniformListScrollHandle,
    count: usize,
    built: Rc<Cell<usize>>,
}
impl Render for Bench {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let built = self.built.clone();
        div().w(px(360.)).h(px(480.)).child(
            ListView::new("list", self.count, move |i, _, _| {
                built.set(built.get() + 1);
                div().h(px(40.)).child(format!("Row {i}"))
            })
            .track(&self.handle),
        )
    }
}
#[maui::test]
fn scroll_frame_cost(cx: &mut TestAppContext) {
    let handle = UniformListScrollHandle::new();
    let built = Rc::new(Cell::new(0));
    let (view, cx) = cx.add_window_view(|_, _| Bench {
        handle: handle.clone(),
        count: 1_000,
        built: built.clone(),
    });
    let mut times = Vec::new();
    for n in [1_000, 100_000] {
        let mut frames = vec![];
        for i in 0..66 {
            built.set(0);
            let start = Instant::now();
            handle.scroll_to_item((i * 3719) % n, ScrollStrategy::Top);
            cx.update(|w, cx| {
                view.update(cx, |v, cx| {
                    v.count = n;
                    cx.notify();
                });
                w.draw(cx).clear(cx);
            });
            let elapsed = start.elapsed();
            assert!(
                built.get() > 0 && built.get() < 96,
                "{} rows built in one frame",
                built.get()
            );
            if i >= 2 {
                frames.push(elapsed);
            }
        }
        times.push(report(&format!("{n} rows, scroll frame"), frames));
    }
    // Relative guard avoids a fixed hardware speed requirement on shared CI.
    assert!(
        times[1] < times[0] * 8 + Duration::from_millis(2),
        "scroll cost grows with the dataset"
    );
}
