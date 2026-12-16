use xmermaid_layout::{compute_layout, LayoutConfig, LayoutResult};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    compute_layout(&parse(source).unwrap(), &LayoutConfig::default())
}
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-8, "{x} != {y}");
}

#[test]
fn documented_clock_gantt_draws_milestones_at_midpoints_but_chains_from_ends() {
    let source = "gantt\n dateFormat HH:mm\n axisFormat %H:%M\n Initial milestone : milestone, m1, 17:49, 2m\n Task A : 10m\n Task B : 5m\n Final milestone :milestone, m2, 18:08, 4m";
    let chart = layout(source);
    let rows = &chart.nodes;
    let one_minute = rows[1].bounds.width / 10.0;
    let a = rows[1].bounds.x;
    near(a - rows[0].center.x, one_minute);
    near(rows[2].bounds.x - a, 10.0 * one_minute);
    near(rows[2].bounds.width, 5.0 * one_minute);
    near(rows[3].center.x - a, 19.0 * one_minute);
    let axis = chart.gantt_timeline.unwrap();
    assert_eq!(axis.axis_format, "%H:%M");
    assert!(axis.ticks.len() >= 3);
    assert!(axis.ticks.iter().all(|tick| (0.0..1.0).contains(&tick.day)));
}

#[test]
fn explicit_clock_end_and_implicit_end_keep_minute_geometry() {
    let result =
        layout("gantt\n dateFormat HH:mm\n A :a, 07:55, 08:00\n B :08:04\n C :c, after a, 500ms");
    let a = &result.nodes[0].bounds;
    let b = &result.nodes[1].bounds;
    let c = &result.nodes[2].bounds;
    near(a.x + a.width, b.x);
    near(c.x, b.x);
    near(b.width / a.width, 0.8);
    near(c.width / (a.width / 300.0), 0.5);
    assert_eq!(result.gantt_timeline.unwrap().axis_format, "%H:%M");
}

#[test]
fn earliest_clock_until_anchor_is_an_exact_start() {
    let chart=layout("gantt\n dateFormat HH:mm\n A :a, 07:05, until late early\n Late :late, 07:10, 1m\n Early :early, 07:08, 10m\n B :after a, 1m");
    let r = &chart.nodes;
    near(r[0].bounds.x + r[0].bounds.width, r[2].bounds.x);
    near(r[3].bounds.x, r[2].bounds.x);
    near(r[0].bounds.width / r[3].bounds.width, 3.0);
}

#[test]
fn clock_hints_never_guess_invalid_times_or_crossing_days() {
    let controls = [
        (
            "gantt\n dateFormat HH:mm\n A :24:00, 1m",
            "Invalid Gantt task start time",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :17:60, 1m",
            "Invalid Gantt task start time",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :7:03, 1m",
            "Invalid Gantt task start time",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :22:00, 06:00",
            "ends before its start",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :23:59, 2m",
            "must stay within one day",
        ),
        (
            "gantt\n dateFormat HH:mm\n excludes weekends\n A :07:59, 1m",
            "calendar dates are required",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :07:59, 1m\n dateFormat X\n B :0, 10",
            "cannot mix",
        ),
        (
            "gantt\n dateFormat HH:mm\n A :10m",
            "first Gantt task needs an explicit",
        ),
    ];
    for (src, wanted) in controls {
        let err = parse(src).unwrap_err().to_string();
        assert!(err.contains(wanted), "{err} missing {wanted}");
    }
}

#[test]
fn vertical_marker_does_not_take_a_clock_task_row() {
    let source = "gantt\n dateFormat HH:mm\n Marker :vert, 17:30, 2m\n Actual task :09:00, 1m";
    let result = layout(source);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].label.as_str(), "Actual task");
    assert_eq!(result.gantt_timeline.unwrap().vertical_markers.len(), 1);
}
