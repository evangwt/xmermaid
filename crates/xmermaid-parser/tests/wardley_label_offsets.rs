use serde_json::{json, Value};
use xmermaid_parser::parse;

fn ast(source: &str) -> Value {
    serde_json::to_value(parse(source).expect("Wardley beta with a documented offset should parse")).unwrap()
}

#[test]
fn authored_offsets_are_pixels_not_normalized_wardley_positions() {
    let source = r#"wardley-beta
title "Signed label offsets"
component API [0.60, 0.70]
component Database [0.40, 0.85] label [-50, 10]
component "排期 [草案]" [0.55,0.35] label [75.5, -36.25] %% comment
component Zero [0.10,0.12] label [0,0]
API -> Database
Database +> "排期 [草案]"
"#;
    let map = ast(source);
    assert_eq!(map["components"][0]["x"], 0.70);
    assert!(map["components"][0].get("label_offset").is_none());
    assert_eq!(map["components"][1]["x"], 0.85);
    assert_eq!(map["components"][1]["y"], 0.40);
    assert_eq!(map["components"][1]["label_offset"], json!({"x":-50.0,"y":10.0}));
    assert_eq!(map["components"][2]["id"], "排期 [草案]");
    assert_eq!(map["components"][2]["label_offset"], json!({"x":75.5,"y":-36.25}));
    assert_eq!(map["components"][3]["label_offset"], json!({"x":0.0,"y":0.0}));
    assert_eq!(map["dependencies"][1]["to"], "排期 [草案]");
}

#[test]
fn invalid_offset_does_not_fall_back_to_moving_the_point_or_typing_an_unparsed_suffix() {
    for tail in ["label [NaN,0]", "label [0, inf]", "label [0]", "label [1, 2, 3]",
                 "label [20000,0]", "label [5,6] (build)", "label [-3,8", "label [5,6] label [7,8]"] {
        let source = format!("wardley-beta\ncomponent A [0.6,0.2] {tail}");
        assert!(parse(&source).is_err(), "{source}");
    }
}
