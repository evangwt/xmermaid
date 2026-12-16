use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::parse;

const EXAMPLE: &str = r#"---
config:
  quadrantChart:
    chartWidth: 400
    chartHeight: 400
  themeVariables:
    quadrant1TextFill: "ff0000"
---
quadrantChart
  x-axis Urgent --> Not Urgent
  y-axis Not Important --> "Important ❤"
  quadrant-1 Plan
  quadrant-2 Do
  quadrant-3 Delegate
  quadrant-4 Delete"#;

#[test]
fn official_quadrant_frontmatter_survives_into_real_layout() {
    let layout = compute_layout(&parse(EXAMPLE).unwrap(), &LayoutConfig::default());
    assert_eq!(layout.dimensions.width, 400.0);
    assert_eq!(layout.dimensions.height, 400.0);
    let chart = serde_json::to_value(layout.quadrant_chart.unwrap()).unwrap();
    assert_eq!(chart["quadrant_text_fills"][0], "#ff0000");
    assert_eq!(chart["quadrant_text_fills"][1], serde_json::Value::Null);
    assert_eq!(chart["y_axis"][1], "Important ❤");
}

#[test]
fn non_square_frontmatter_sizes_and_points_share_one_plot() {
    let source = EXAMPLE.replace("chartWidth: 400", "chartWidth: 680")
        .replace("chartHeight: 400", "chartHeight: 380")
        .replace("quadrant1TextFill: \"ff0000\"", "quadrant2TextFill: '#0F0'\n    quadrant4TextFill: BLUE")
        + "\n Corner: [0, 1]\n Fraction: [0.25, 0.4]";
    let layout = compute_layout(&parse(&source).unwrap(), &LayoutConfig::default());
    assert_eq!((layout.dimensions.width, layout.dimensions.height), (680.0,380.0));
    let chart = layout.quadrant_chart.unwrap();
    assert!(chart.plot.width > chart.plot.height);
    assert_eq!((chart.points[0].center.x, chart.points[0].center.y), (chart.plot.x, chart.plot.y));
    assert!(((chart.points[1].center.x - chart.plot.x) / chart.plot.width - 0.25).abs()<1e-10);
    assert!(((chart.points[1].center.y - chart.plot.y) / chart.plot.height - 0.6).abs()<1e-10);
    let json=serde_json::to_value(chart).unwrap();
    assert_eq!(json["quadrant_text_fills"][1], "#00ff00");
    assert_eq!(json["quadrant_text_fills"][3], "#0000ff");
}

#[test]
fn no_silent_quadrant_frontmatter_outside_the_allowlist() {
    for source in [
        EXAMPLE.replace("chartWidth: 400", "chartWidth: 249"),
        EXAMPLE.replace("chartWidth: 400", "chartWidth: 400.5"),
        EXAMPLE.replace("chartHeight: 400", "chartHeight: 4096"),
        EXAMPLE.replace("chartWidth: 400", "chartWidth: 400\n    chartWidth: 380"),
        EXAMPLE.replace("chartHeight: 400", " chartHeight: 400"),
        EXAMPLE.replace("chartWidth: 400", "chartWidth: [400]"),
        EXAMPLE.replace("chartWidth: 400", "pointRadius: 7"),
        EXAMPLE.replace("quadrant1TextFill", "quadrant5TextFill"),
        EXAMPLE.replace("quadrant1TextFill", "quadrant1Fill"),
        EXAMPLE.replace("\"ff0000\"", "\"rgb(255,0,0)\""),
        EXAMPLE.replace("\"ff0000\"", "\"url(invalid-design-resource)\""),
        EXAMPLE.replace("\"ff0000\"", "\"transparent\""),
        EXAMPLE.replace("  themeVariables:\n    quadrant1TextFill: \"ff0000\"", "  themeVariables:"),
    ] {
        assert!(parse(&source).is_err(), "invalid configuration was ignored: {source}");
    }
}

