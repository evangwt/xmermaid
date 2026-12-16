use xmermaid_parser::parse;

#[test]
fn recognizes_official_requirements_and_elements_with_reversed_copy() {
    let ast = parse(include_str!("requirement-official-4.mmd")).unwrap();
    let data = serde_json::to_value(ast).unwrap();
    assert_eq!(data["requirements"].as_array().unwrap().len(), 6);
    assert_eq!(data["requirements"][1]["id"], "1.1");
    assert_eq!(data["requirements"][4]["risk"], "medium");
    assert_eq!(data["requirements"][2]["verify_method"], "demonstration");
    assert_eq!(data["elements"].as_array().unwrap().len(), 3);
    assert_eq!(data["elements"][1]["name"], "test_entity2");
    assert_eq!(data["elements"][1]["element_type"], "word doc");
    assert_eq!(data["elements"][1]["doc_ref"], "reqs/test_entity");
    assert_eq!(data["elements"][2]["element_type"], "test suite");
    assert_eq!(data["elements"][2]["doc_ref"], "github.com/all_the_tests");
    assert_eq!(data["relationships"].as_array().unwrap().len(), 8);
    assert_eq!(data["relationships"][7]["label"], "copies");
    assert_eq!(data["relationships"][7]["from"], "test_entity2");
    assert_eq!(data["relationships"][7]["to"], "test_req");
}

#[test]
fn requirement_direction_and_quoted_names_are_semantic() {
    let source = "requirementDiagram\n\
direction BT\n\
element \"格式 审查\" {\n\
  type: \"test panel\"\n\
}\n\
requirement \"交付 约定\" {\n\
  id: \"验收 7\"\n\
}\n\
\"交付 约定\" <- verifies - \"格式 审查\"";
    let data = serde_json::to_value(parse(source).unwrap()).unwrap();
    assert_eq!(data["direction"], "BT");
    assert_eq!(data["relationships"][0]["from"], "格式 审查");
    assert_eq!(data["relationships"][0]["to"], "交付 约定");
    assert_eq!(data["requirements"][0]["id"], "验收 7");
    assert_eq!(data["elements"][0]["name"], "格式 审查");
}

#[test]
fn requirement_connections_reject_missing_and_ambiguous_endpoints() {
    let header = "requirementDiagram\nrequirement Root {\n  text: root\n}\n";
    for tail in [
        "Root - satisfies -> Missing",
        "Root <- invented - Root",
        "element Root {\n  type: duplicate\n}",
        "element Widget {\n  type: one\n  type: duplicate\n}",
        "direction sideways",
    ] {
        assert!(parse(&format!("{header}{tail}")).is_err(), "{tail}");
    }
}
