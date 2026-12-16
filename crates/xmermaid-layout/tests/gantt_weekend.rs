use xmermaid_layout::{compute_layout, LayoutConfig, LayoutResult};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    compute_layout(&parse(source).unwrap(), &LayoutConfig::default())
}

fn close(a: f64, b: f64) {
    assert!((a-b).abs()<1e-8, "{a} != {b}");
}

#[test]
fn friday_saturday_are_excluded_and_sunday_is_a_working_day() {
    let source = "gantt\n excludes weekends\n weekend friday\n Prep :p, 2024-07-04, 1d\n Run :r, after p, 2d";
    let r = layout(source);
    let prep = &r.nodes[0].bounds;
    let run = &r.nodes[1].bounds;
    close((run.x-prep.x)/prep.width, 3.0);
    close(run.width/prep.width, 2.0);
    for config in ["", "\n weekend saturday"] {
        let r = layout(&source.replace("\n weekend friday", config));
        close(r.nodes[1].bounds.x-r.nodes[0].bounds.x, r.nodes[0].bounds.width);
        close(r.nodes[1].bounds.width/r.nodes[0].bounds.width, 4.0);
    }
}

#[test]
fn fixed_deadline_stays_on_its_weekend_and_weekend_order_is_global() {
    let source = "gantt\n Carry :a, 2024-07-04, until deadline\n Marker :milestone, deadline, 2024-07-05, 0d\n Continue :b, after a, 1d\n weekend friday\n excludes weekends";
    let r = layout(source);
    let a = &r.nodes[0].bounds;
    let b = &r.nodes[2].bounds;
    let marker = r.nodes[1].center.x;
    close(a.x+a.width, marker);
    close(b.x-a.x, 3.0*a.width);
}

#[test]
fn selecting_weekend_explicitly_does_not_activate_exclusions_or_double_count() {
    let base = "gantt\n weekend friday\n A :a, 2024-07-05, 1d\n B :b, after a, 1d";
    let r = layout(base);
    close(r.nodes[1].bounds.x-r.nodes[0].bounds.x,r.nodes[0].bounds.width);
    close(r.nodes[1].bounds.width,r.nodes[0].bounds.width);
    let r = layout(&base.replace("weekend friday","weekend friday\n excludes weekends, friday, saturday, sunday"));
    let a = &r.nodes[0].bounds;
    let b = &r.nodes[1].bounds;
    close(a.width,b.width*4.0);
    close(b.x,a.x+a.width);
}

#[test]
fn unix_weekend_boundary_does_not_round_subsecond_duration() {
    let source = "gantt\n dateFormat X\n excludes weekends\n weekend friday\n Before :a, 1720137599.998, 2ms\n After :b, after a, 3ms";
    let r = layout(source);
    let a = &r.nodes[0].bounds;
    let b = &r.nodes[1].bounds;
    close(b.width/a.width,1.5);
    close((b.x-a.x)/(172_800_002.0*a.width/2.0),1.0);
}

#[test]
fn invalid_weekend_values_and_zero_working_days_are_not_silently_accepted() {
    let task = "A :2024-07-04, 1d";
    for directive in ["weekend", "weekend sunday", "weekend friday extra"] {
        let err = parse(&format!("gantt\n {directive}\n {task}")).unwrap_err().to_string();
        assert!(err.contains("weekend must be friday or saturday"), "{err}");
    }
    let all = format!("gantt\n weekend friday\n excludes weekends, sunday, monday, tuesday, wednesday, thursday\n {task}");
    assert!(parse(&all).unwrap_err().to_string().contains("no working weekdays"));
}
