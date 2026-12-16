use xmermaid_parser::{parse,ast::DiagramAst};

#[test]
fn pinned_entire_container_sample_preserves_tags_without_changing_meaning() {
    let source=include_str!("fixtures/c4-container-mermaid1241.mmd");
    let DiagramAst::C4(layout)=parse(source.trim()).expect("valid pinned C4Container tags") else {panic!("expected C4");};
    let json=serde_json::to_value(layout).unwrap();
    let elements=json["elements"].as_array().unwrap();
    let email=elements.iter().find(|e|e["id"]=="email_system").unwrap();
    let customer=elements.iter().find(|e|e["id"]=="customer").unwrap();
    assert_eq!(email["tags"],"v1.0");
    assert_eq!(customer["tags"],"v1.0");
    assert_eq!(email["description"],"The internal Microsoft Exchange system");
    assert_eq!(customer["description"],"A customer of the bank, with personal bank accounts");
}

#[test]
fn quoted_taglike_text_stays_literal_and_other_named_actions_are_rejected() {
    let DiagramAst::C4(layout)=parse("C4Context\nSystem(test,\"System\",\"$tags=literal\")").unwrap() else {panic!("expected C4");};
    let e=serde_json::to_value(&layout.elements[0]).unwrap();
    assert!(e["tags"].is_null());assert_eq!(e["description"],"$tags=literal");
    assert!(parse("C4Context\nSystem(test,\"System\",$tags=\"a\",$tags=\"b\")").is_err());
    assert!(parse("C4Context\nSystem(test,\"System\",$link=\"https://example.invalid/page\")").is_err());
}

#[test]
fn c4_known_shape_tags_are_not_misreported_as_inert_metadata() {
    for tag in ["database", "v1.0, queue", "PeRsOn"] {
        let s=format!("C4Container\nSystem(a,\"Store\",$tags=\"{tag}\")");
        assert!(parse(&s).unwrap_err().to_string().contains("shape-selection tags"));
    }
}
