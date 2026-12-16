use xmermaid_layout::{compute_layout, LayoutConfig, LayoutResult};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    compute_layout(&parse(source).unwrap(), &LayoutConfig::default())
}
fn markers(v: &LayoutResult) -> Vec<serde_json::Value> {
    serde_json::to_value(v).unwrap()["gantt_timeline"]["vertical_markers"]
        .as_array()
        .expect("dedicated marker layer")
        .clone()
}
fn x(m: &serde_json::Value) -> f64 {
    m["x"].as_f64().unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}

#[test]
fn official_marker_example_anchors_real_start_and_does_not_consume_rows() {
    let chart = layout("gantt\n dateFormat HH:mm\n axisFormat %H:%M\n Initial vert : vert, v1, 17:30, 2m\n Task A :3m\n Task B :8m\n Final vert : vert, v2, 17:58, 4m");
    let v = markers(&chart);
    assert_eq!(
        v.iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["v1", "v2"]
    );
    let rows = &chart.nodes;
    assert_eq!(
        rows.iter().map(|n| n.label.as_str()).collect::<Vec<_>>(),
        ["Task A", "Task B"]
    );
    let unit = rows[0].bounds.width / 3.0;
    close(rows[0].bounds.x - x(&v[0]), unit * 2.0);
    close(x(&v[1]) - x(&v[0]), unit * 28.0);
    close(rows[1].bounds.width, unit * 8.0);
    close(rows[1].center.y - rows[0].center.y, 48.0);
    assert_eq!(chart.gantt_timeline.as_ref().unwrap().plot.height, 96.0);
}

#[test]
fn a_civil_marker_is_an_end_anchor_for_after_and_start_anchor_for_until() {
    let chart=layout("gantt\n Plan :p, 2024-07-01, until review\n Review mark :vert, review, 2024-07-05, 2d\n Ship :s, after review, 1d");
    let v = markers(&chart);
    let p = &chart.nodes[0].bounds;
    let ship = &chart.nodes[1].bounds;
    close(x(&v[0]), p.x + p.width);
    close(ship.x - x(&v[0]), ship.width * 2.0);
}

#[test]
fn at_same_instant_captions_separate_without_moving_timestamps() {
    let chart=layout("gantt\n dateFormat x\n First checkpoint with a very long label :vert, a, 1700000000000, 0ms\n Second checkpoint with a very long label :vert, b, 1700000000000, 0ms\n Third checkpoint with a very long label :vert, c, 1700000000001, 0ms\n Work :w, 1700000000000, 20ms");
    let v = markers(&chart);
    close(x(&v[0]), x(&v[1]));
    assert!(x(&v[2]) > x(&v[1]));
    assert_ne!(v[0]["label_y"], v[1]["label_y"]);
    assert!(v
        .iter()
        .all(|m| m["label_y"].as_f64().unwrap() > chart.nodes[0].center.y));
    assert_eq!(chart.nodes.len(), 1);
}

#[test]
fn a_marker_only_diagram_has_real_plot_but_no_task_rows() {
    let chart =
        layout("gantt\n dateFormat HH:mm\n First :vert, 09:00, 0m\n Second :vert, 09:30, 0m");
    assert_eq!(markers(&chart).len(), 2);
    assert!(chart.nodes.is_empty());
    assert!(chart.gantt_timeline.unwrap().plot.height > 0.0);
}

#[test]
fn marker_and_milestone_cannot_silently_choose_one_shape() {
    let source = "gantt\n A :vert, milestone, k, 2024-07-01, 0d";
    assert!(parse(source)
        .unwrap_err()
        .to_string()
        .contains("cannot be both"));
}
