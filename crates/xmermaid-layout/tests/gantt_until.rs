use xmermaid_layout::{compute_layout, LayoutConfig, LayoutResult};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    compute_layout(&parse(source).unwrap(), &LayoutConfig::default())
}

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-8, "{left} != {right}");
}

#[test]
fn dates_end_at_the_earliest_referenced_start_not_either_end() {
    let source = "gantt\n apple :a, 2017-07-20, 1w\n banana :crit, b, 2017-07-23, 1d\n cherry :active, c, after b a, 1d\n kiwi :d, 2017-07-20, until c b";
    let result = layout(source);
    let bars = &result.nodes;
    assert_eq!(bars.iter().map(|n|n.id.as_str()).collect::<Vec<_>>(), ["a","b","c","d"]);
    close(bars[3].bounds.x + bars[3].bounds.width, bars[1].bounds.x);
    close(bars[3].bounds.width / bars[1].bounds.width, 3.0);
    close(bars[0].bounds.x + bars[0].bounds.width, bars[2].bounds.x);
}

#[test]
fn finish_dependency_can_read_a_forward_known_start_without_a_false_cycle() {
    let source = "gantt\n A :a, 2024-01-01, until b\n B :b, 2024-01-01, until a\n Carry :c, after a b, 1d";
    let bars = layout(source).nodes;
    assert_eq!(bars.len(), 3);
    close(bars[0].bounds.width, 0.0);
    close(bars[1].bounds.width, 0.0);
    close(bars[0].bounds.x, bars[2].bounds.x);
}

#[test]
fn duration_and_until_keep_distinct_workday_rules_in_an_implicit_chain() {
    let source = "gantt\n excludes weekends\n Prepare :ready, 2024-07-05, 1d\n Hold :until mark\n End :milestone, mark, 2024-07-08, 0d\n Continue :after gantt-task-2, 1d";
    let bars = layout(source).nodes;
    close(bars[0].bounds.x + bars[0].bounds.width, bars[1].bounds.x);
    close(bars[1].bounds.width, 2.0 * bars[0].bounds.width);
    close(bars[1].bounds.x + bars[1].bounds.width, bars[2].center.x);
    close(bars[2].center.x, bars[3].bounds.x);
}

#[test]
fn unix_until_is_a_millisecond_exact_endpoint() {
    let source = "gantt\n dateFormat x\n Hold :a, 1700000000000, until late early\n Early :early, 1700000000003, 5ms\n Late :late, 1700000000004, 6ms\n Next :b, after a, 2ms";
    let bars = layout(source).nodes;
    close(bars[0].bounds.x + bars[0].bounds.width, bars[1].bounds.x);
    close(bars[3].bounds.x, bars[1].bounds.x);
    close(bars[0].bounds.width / bars[3].bounds.width, 1.5);
}

#[test]
fn bad_until_does_not_fall_back_to_today_or_make_a_backwards_bar() {
    let controls = [
        ("gantt\n A :a, 2024-01-01, until", "requires a task ID"),
        ("gantt\n A :a, 2024-01-01, until missing", "Unknown Gantt until dependency: missing"),
        ("gantt\n A :a, 2024-01-01, until b missing\n B :b, 2024-01-02, 1d", "Unknown Gantt until dependency: missing"),
        ("gantt\n A :a, 2024-01-01, until b\n B :b, after a, 1d", "Cyclic Gantt dependencies"),
        ("gantt\n A :a, 2024-01-03, until b\n B :b, 2024-01-02, 1d", "ends before its start"),
        ("gantt\n A :a, 2024-01-01, until a", "references its own start"),
    ];
    for (source, expected) in controls {
        let actual = parse(source).unwrap_err().to_string();
        assert!(actual.contains(expected), "{actual} didn't contain {expected}");
    }
}
