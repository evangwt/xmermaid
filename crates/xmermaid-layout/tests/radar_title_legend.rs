use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::parse;

const BODY: &str = r#"radar-beta
  axis m["Math"], s["Science"], e["English"]
  axis h["History"], g["Geography"], a["Art"]
  curve a["Alice"]{85, 90, 80, 70, 75, 90}
  curve b["Bob"]{70, 75, 85, 80, 90, 85}
  max 100
  min 0"#;
fn view(source: &str) -> serde_json::Value {
    let layout = compute_layout(&parse(source).unwrap(), &LayoutConfig::default());
    serde_json::to_value(layout.radar.unwrap()).unwrap()
}

#[test]
fn documented_header_sets_visible_title_without_rescaling_points() {
    let dressed = view(&format!("---\ntitle: \"Grades\"\n---\n{BODY}"));
    let plain = view(BODY);
    assert_eq!(dressed["title"], "Grades");
    assert_eq!(dressed["curves"], plain["curves"]);
    assert_eq!(dressed["axes"], plain["axes"]);
    assert_eq!(dressed["max"].as_f64(), Some(100.0));
    assert_eq!(dressed["show_legend"], true);
}

#[test]
fn legend_is_default_on_and_can_be_explicitly_hidden() {
    let off = view(&format!("{BODY}\n  showLegend false"));
    let on = view(&format!("{BODY}\n  showLegend true"));
    assert_eq!(off["show_legend"], false);
    assert_eq!(on["show_legend"], true);
    assert_eq!(off["curves"], on["curves"], "legend must never remap the data");
}

#[test]
fn arbitrary_headers_and_ambiguous_options_are_not_accepted_or_ignored() {
    for source in [
        format!("---\nconfig:\n  radar:\n    axisScaleFactor: 0.25\n---\n{BODY}"),
        format!("---\ntitle: [Grades]\n---\n{BODY}"),
        format!("---\ntitle: \n---\n{BODY}"),
        format!("---\ntitle: Grades\ntitle: Second\n---\n{BODY}"),
        format!("---\ntitle: Grades\n---\n{BODY}\n  title Conflicting"),
        format!("{BODY}\n  showLegend sometimes"),
        format!("{BODY}\n  showLegend true\n  showLegend false"),
    ] { assert!(parse(&source).is_err(), "unexpectedly accepted: {source}"); }
}

