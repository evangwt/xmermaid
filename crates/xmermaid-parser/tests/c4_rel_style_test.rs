use xmermaid_parser::{parse, ast::DiagramAst};

#[test]
fn frozen_dynamic_fixture_attributes_styles_without_swapping_relationships() {
    let source = include_str!("fixtures/c4-dynamic-mermaid1241.mmd");
    let DiagramAst::C4(chart) = parse(source.trim_start()).expect("C4 Dynamic authored relational style") else {
        panic!("expected C4");
    };
    let j=serde_json::to_value(&chart).unwrap();
    assert_eq!(chart.relationships.iter().map(|r|(r.from.as_str(),r.to.as_str())).collect::<Vec<_>>(), [("c1","c2"),("c2","c3"),("c3","c4")]);
    assert_eq!(j["relationships"][0]["appearance"]["text_color"],"red");
    assert_eq!(j["relationships"][0]["appearance"]["offset_y"],-40.0);
    assert_eq!(j["relationships"][1]["appearance"]["offset_x"],-40.0);
    assert_eq!(j["relationships"][1]["appearance"]["offset_y"],60.0);
    assert_eq!(j["relationships"][2]["appearance"]["offset_x"],10.0);
}

#[test]
fn optional_positional_appearance_can_be_applied_to_a_uniquely_identified_pair() {
    let source = r##"C4Context
Person(a, "Staff")
System(b, "Store")
System(c, "Billing")
Rel(a, b, "opens")
Rel(a, c, "pays")
UpdateRelStyle(a, b, "red", "#336699", "24", "-16")
"##;
    let DiagramAst::C4(chart) = parse(source).expect("positional style") else { panic!("expected C4"); };
    let j=serde_json::to_value(&chart).unwrap();
    assert_eq!(j["relationships"][0]["appearance"]["line_color"], "#336699");
    assert_eq!(j["relationships"][0]["appearance"]["offset_x"], 24.0);
    assert_eq!(j["relationships"][1]["appearance"], serde_json::Value::Null);
}

#[test]
fn wrong_pairs_duplicate_ownership_and_unsafe_or_nonfinite_value_do_not_become_success() {
    let start = "C4Context\nPerson(a, \"Staff\")\nSystem(b, \"Store\")\nRel(a, b, \"owns\")\n";
    for line in [
        "UpdateRelStyle(b, a, $offsetX=\"3\")",
        "Rel(a, b, \"manages\")\nUpdateRelStyle(a, b, $offsetX=\"3\")",
        "UpdateRelStyle(a, b, $offsetX=\"NaN\")",
        "UpdateRelStyle(a, b, $textColor=\"url(bad)\")",
        "UpdateRelStyle(a, b, $link=\"https://example.invalid\")",
    ] {
        assert!(parse(&format!("{start}{line}")).is_err(), "incorrect style: {line}");
    }
}
