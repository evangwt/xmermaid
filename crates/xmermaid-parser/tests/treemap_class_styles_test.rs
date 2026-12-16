use xmermaid_parser::{ast::DiagramAst, parse};

#[test]
fn frozen_class_styles_are_resolved_only_on_the_named_treemap_members() {
    for (source, styled, colored) in [
      (include_str!("fixtures/treemap-class-2.mmd"), vec!["Section 1.2","Leaf 2.1"], "red"),
      (include_str!("fixtures/treemap-class-3.mmd"), vec!["B"], "#f96"),
    ] {
        let DiagramAst::Treemap(tree) = parse(source).expect("Mermaid 12.4.1 valid coordinates and styling") else { panic!("not a treemap"); };
        let nodes=serde_json::to_value(tree).unwrap();
        let nodes=nodes["nodes"].as_array().unwrap();
        let ids=nodes.iter().filter(|n| !n["style"].is_null()).map(|n| n["label"].as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(ids,styled);
        for node in nodes.iter().filter(|n|!n["style"].is_null()) {
            assert_eq!(node["style"]["fill"],colored);
            if colored=="red" {
                assert_eq!(node["style"]["color"],"blue");
                assert_eq!(node["style"]["stroke"],"#FFD600");
            } else {
                assert_eq!(node["style"]["stroke"],"#333");
                assert_eq!(node["style"]["stroke_width"],"2px");
            }
        }
    }
}

#[test]
fn quote_boundaries_preserve_colons_and_literal_class_markers() {
    let source="treemap-beta\n\"Store: East\"\n  \"Literal :::text : X\": 3\n  \"Labeled\": 2:::strong\nclassDef strong fill:teal;";
    let DiagramAst::Treemap(tree) = parse(source).expect("literal label must not be treated as CSS") else { panic!("not a treemap"); };
    assert_eq!(tree.nodes[0].label.as_str(),"Store: East");
    assert_eq!(tree.nodes[1].label.as_str(),"Literal :::text : X");
    assert_eq!(tree.nodes[1].value,Some(3.0));
    assert_eq!(tree.nodes[1].parent.as_deref(),Some("Store: East"));
}

#[test]
fn untrusted_css_and_undeclared_styles_are_rejected() {
    for tail in [
      "",
      "classDef strong fill:url(about:blank);",
      "classDef strong filter:blur(2px);",
    ] { assert!(parse(&format!("treemap-beta\n\"Main\"\n   \"A\": 2:::strong\n{tail}")).is_err()); }
}
