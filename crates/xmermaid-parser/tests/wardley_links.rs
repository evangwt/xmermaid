use serde_json::{json, Value};
use xmermaid_parser::parse;

fn links(source: &str) -> Value {
    serde_json::to_value(parse(source).expect("Wardley must parse")).unwrap()["dependencies"].clone()
}

#[test]
fn beta_links_distinguish_basic_dash_and_flow_ports() {
    let source = r#"wardley-beta
component A [0.8,0.15]
component B [0.3,0.85]
A -> B
A --> B
A -.-> B
A +> B
A +< B
A +<> B
B +'backup'> A
"#;
    assert_eq!(links(source), json!([
        {"from":"A","to":"B","kind":"dependency"},
        {"from":"A","to":"B","kind":"dependency"},
        {"from":"A","to":"B","kind":"dashed"},
        {"from":"A","to":"B","kind":"flow"},
        {"from":"A","to":"B","kind":"reverse_flow"},
        {"from":"A","to":"B","kind":"bidirectional_flow"},
        {"from":"B","to":"A","kind":"flow","label":"backup"},
    ]));
}

#[test]
fn beta_links_do_not_split_operators_and_percent_signs_in_quoted_names_or_labels() {
    let source = r#"wardley-beta
component "实时 -> 核对" [0.8,0.15]
component "结果 %% 归档" [0.3,0.85]
"实时 -> 核对" +'复核 %% 留痕 -> 完成'<> "结果 %% 归档" %% comment
"结果 %% 归档" -> "实时 -> 核对"; "确认 +> 记录 %% 保留" %% comment
"#;
    assert_eq!(links(source), json!([
        {"from":"实时 -> 核对","to":"结果 %% 归档","kind":"bidirectional_flow","label":"复核 %% 留痕 -> 完成"},
        {"from":"结果 %% 归档","to":"实时 -> 核对","kind":"dependency","label":"确认 +> 记录 %% 保留"},
    ]));
    assert_eq!(links("wardley\ncomponent A [0.2,0.8]\ncomponent B [0.8,0.3]\nA -> B"),
        json!([{"from":"A","to":"B"}]));
}

#[test]
fn beta_links_reject_missing_ends_unknown_markers_and_duplicate_operator() {
    let prelude = "wardley-beta\ncomponent A [0.9,0.3]\ncomponent B [0.6,0.7]\n";
    for input in ["A +> Missing", "A +> ", "A +'no end> B", "A +>< B", "A +> B -> A",
                  "A -> B; ", "A --> Missing", "A + B", "A +'closed' B"] {
        assert!(parse(&format!("{prelude}{input}")).is_err(), "{input}");
    }
}
