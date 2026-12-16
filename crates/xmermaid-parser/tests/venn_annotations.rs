use serde_json::{json, Value};
use xmermaid_parser::parse;

fn venn(body: &str) -> Value {
    let input = format!("venn-beta\n{body}");
    serde_json::to_value(parse(&input).unwrap()).unwrap()
}

#[test]
fn official_notes_remain_children_of_their_exact_regions() {
    let data = venn(
        r#"  set A["Frontend"]
    text A1["React"]
    text A2["Design Systems"]
  set B["Backend"]
    text B1["API"]
  union A,B["Shared"]
    text AB1["OpenAPI"]"#,
    );
    assert_eq!(
        data["sets"][0]["notes"],
        json!([
            {"id":"A1","label":"React"},{"id":"A2","label":"Design Systems"}
        ])
    );
    assert_eq!(data["sets"][1]["notes"], json!([{"id":"B1","label":"API"}]));
    assert_eq!(data["unions"][0]["sets"], json!(["A", "B"]));
    assert_eq!(
        data["unions"][0]["notes"],
        json!([{"id":"AB1","label":"OpenAPI"}])
    );
}

#[test]
fn annotation_keeps_text_safety_and_does_not_change_numeric_area() {
    let data = venn("set A:20\n  text Note[\"inputs:<br/>简体 UTF-8 \"]\nset B:12\nunion A,B[\"AB\"]:3\n  text Match[\"Read only\"]");
    assert_eq!(data["sets"][0]["size"].as_f64(), Some(20.0));
    assert_eq!(data["sets"][1]["size"].as_f64(), Some(12.0));
    assert_eq!(data["unions"][0]["size"].as_f64(), Some(3.0));
    assert_eq!(data["sets"][0]["notes"][0]["label"], "inputs:\n简体 UTF-8");
    assert_eq!(data["unions"][0]["notes"][0]["id"], "Match");
}

#[test]
fn ambiguous_notes_do_not_silently_change_owner_or_sizes() {
    for body in [
        "  text Orphan[\"orphan\"]\nset A\nset B",
        "set A\ntext Orphan[\"wrong indentation\"]\nset B",
        "set A\n  text A[\"shadows set name\"]\nset B",
        "set A\n  text N[\"before set N\"]\nset N",
        "set A\n  text N[\"first\"]\nset B\n  text N[\"repeat\"]",
        "set A\n  text N[\"not an area\"]:42\nset B",
        "set A\n  text N[\"\"]\nset B",
        "set A\n  text N\nset B",
    ] {
        assert!(parse(&format!("venn-beta\n{body}")).is_err(), "{body}");
    }
}

#[test]
fn unannotated_regions_do_not_emit_a_new_payload() {
    let data = venn("set A\nset B\nunion A,B[\"AB\"]");
    assert!(data["sets"][0].get("notes").is_none());
    assert!(data["unions"][0].get("notes").is_none());
}
