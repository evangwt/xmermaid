use serde_json::Value;
use xmermaid_parser::parse;

fn parse_json(source: &str) -> Value {
    serde_json::to_value(parse(source).unwrap_or_else(|error| panic!("{error}: {source}"))).unwrap()
}

#[test]
fn an_explicit_local_direction_stays_with_its_own_group_and_keeps_all_five_spellings() {
    for dir in ["TB", "TD", "BT", "LR", "RL"] {
        let value = parse_json(&format!(
            "flowchart LR\nS --> R\nsubgraph R[审核]\n direction {dir}\n  A --> B\nend\nsubgraph Z[无局部方向]\n C --> D\nend"
        ));
        assert_eq!(value["direction"], "LR");
        assert_eq!(value["subgraphs"][0]["id"], "R");
        assert_eq!(value["subgraphs"][0]["direction"], dir);
        assert_eq!(
            value["subgraphs"][0]["nodes"],
            serde_json::json!(["A", "B"])
        );
        assert_eq!(value["subgraphs"][1]["id"], "Z");
        assert!(value["subgraphs"][1].get("direction").is_none());
    }
}

#[test]
fn nested_and_sibling_directions_do_not_leak_and_latest_directive_wins() {
    let value = parse_json(
        "flowchart BT\nsubgraph OUT[同名]\n direction RL\n subgraph I[同名]\n direction TB; direction TD\n A --> B\nend\n direction LR\nC --> D\nend\nsubgraph Z[同名]\n %% direction LR\n E[direction RL] --> F\nend",
    );
    assert_eq!(value["subgraphs"][0]["direction"], "LR");
    assert_eq!(value["subgraphs"][0]["subgraphs"][0]["direction"], "TD");
    assert_eq!(value["direction"], "BT");
    assert!(value["subgraphs"][1].get("direction").is_none());
    assert_eq!(
        value["subgraphs"][0]["write_scope"]["direct"],
        serde_json::json!([1])
    );
}

#[test]
fn an_accepted_compact_native_direction_is_retained_and_a_malformed_directive_is_rejected() {
    let value = parse_json("flowchart LR\nsubgraph R[审核] TB\nA --> B\nend");
    assert_eq!(value["subgraphs"][0]["direction"], "TB");
    assert!(parse("flowchart LR\nsubgraph R[审核]\n direction SIDEWAYS\nA --> B\nend").is_err());
    assert!(parse("flowchart LR\nsubgraph R[审核]\n direction\nA --> B\nend").is_err());
}
