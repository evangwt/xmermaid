use xmermaid_layout::{compute_layout, LayoutConfig};

fn layout(source: &str) -> xmermaid_layout::LayoutResult {
    compute_layout(&xmermaid_parser::parse(source).unwrap(), &LayoutConfig::default())
}

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-8, "{left} != {right}");
}

#[test]
fn official_seconds_fixture_does_not_turn_into_same_day_label_boxes() {
    let data = [
        ("A very long task label must not change time scale", 71),
        ("A", 36), ("B", 34), ("D", 9), ("E", 5),
    ];
    let mut source = String::from("gantt\n dateFormat X\n axisFormat %s\n");
    for (label, seconds) in data {
        source.push_str(&format!(" {label} :0, {seconds}\n"));
    }
    let result = layout(&source);
    let bars = &result.nodes;
    let unit = bars[0].bounds.width / 71.0;
    for (node, (_, seconds)) in bars.iter().zip(data) {
        close(node.bounds.x, bars[0].bounds.x);
        close(node.bounds.width, unit * seconds as f64);
    }
    let ticks = &result.gantt_timeline.unwrap().ticks;
    assert!(ticks.len() >= 3);
    close((ticks[1].x - ticks[0].x) / unit, ((ticks[1].day - ticks[0].day) * 86_400.0).round());
}

#[test]
fn modern_millisecond_anchors_keep_one_tick_and_latest_dependency_exact() {
    let source = "gantt\n dateFormat x\n axisFormat %H:%M:%S.%L\n Ship :ship, after early late, 4ms\n Early :early, 1700000000000, 1700000000001\n Late :late, 1700000000002, 1700000000005\n Continues :2ms";
    let result = layout(source);
    let ship = &result.nodes[0].bounds;
    let early = &result.nodes[1].bounds;
    let late = &result.nodes[2].bounds;
    let continues = &result.nodes[3].bounds;
    close(late.x - early.x, 2.0 * early.width);
    close(late.width, 3.0 * early.width);
    close(ship.x, late.x + late.width);
    close(ship.width, 4.0 * early.width);
    close(continues.x, late.x + late.width);
    close(continues.width, 2.0 * early.width);
}

#[test]
fn fractional_negative_seconds_have_the_real_epoch_end() {
    let result = layout("gantt\n dateFormat X\n A :first, -1.002, 0\n B :next, after first, 0.001\n Z :last, 0.001, 0.003");
    let first = &result.nodes[0].bounds;
    let next = &result.nodes[1].bounds;
    let last = &result.nodes[2].bounds;
    close(next.x, first.x + first.width);
    close(first.width / next.width, 1002.0);
    close(last.x, next.x + next.width);
    close(last.width / next.width, 2.0);
}

#[test]
fn absolute_and_dependency_end_times_that_run_backward_error() {
    for invalid in [
        "gantt\n dateFormat X\n Bad :20, 19",
        "gantt\n dateFormat x\n Bad :b, after anchor, 1700000000005\n Good :anchor, 1700000000000, 1700000000020",
    ] {
        let error = xmermaid_parser::parse(invalid).unwrap_err().to_string();
        assert!(error.contains("before its start"), "{error}");
    }
}

#[test]
fn unix_weekend_exclusions_resolve_utc_without_rounding_relative_starts() {
    let result = layout("gantt\n dateFormat X\n excludes weekends\n Fri :fri, 1720223999.998, 2ms\n Mon :mon, after fri, 2ms\n Following :after mon, 3ms");
    let fri = &result.nodes[0].bounds;
    let mon = &result.nodes[1].bounds;
    let after = &result.nodes[2].bounds;
    // End at Saturday UTC midnight, then continue on Monday UTC midnight.
    close(mon.x - fri.x, fri.width * 86_400_000.0 + fri.width);
    close(after.x, mon.x + mon.width);
    close(after.width / mon.width, 1.5);
}

#[test]
fn one_chart_does_not_implicitly_change_between_calendar_and_unix_time() {
    let mixed = "gantt\n Plan :2025-01-01, 1d\n dateFormat X\n Launch :0, 1";
    assert!(xmermaid_parser::parse(mixed).unwrap_err().to_string().contains("mix calendar"));
}

#[test]
fn elapsed_weeks_do_not_add_a_trailing_weekend() {
    let result = layout("gantt\n dateFormat X\n excludes weekends\n Start :s, 1704067200, 10d\n End :e, after s, 1s");
    let whole = &result.nodes[0].bounds;
    let last = &result.nodes[1].bounds;
    // January 1 → January 13, exactly twelve calendar days. The next
    // working task will start two calendar days later, Monday the 15th.
    close(whole.width / last.width, 12.0 * 86_400.0);
    close((last.x - whole.x) / last.width, 14.0 * 86_400.0);
}
