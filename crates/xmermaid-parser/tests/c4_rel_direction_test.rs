use xmermaid_parser::{parse, ast::DiagramAst};

#[test]
fn c4_backward_declared_endpoints_remain_style_keys_but_arrow_reverses() {
    let source = r#"C4Context
Person(a,"Operator")
System(b,"API")
System(c,"Cache")
Rel_Back(a,b,"reports")
BiRel(b,c,"syncs")
Rel_U(c,a,"follows")
UpdateRelStyle(a,b,$lineColor="red")
"#;
    let DiagramAst::C4(graph) = parse(source).expect("C4 relationship controls") else { panic!("expected C4"); };
    let j=serde_json::to_value(&graph).unwrap();
    assert_eq!(j["relationships"][0]["from"],"a");
    assert_eq!(j["relationships"][0]["to"],"b");
    assert_eq!(j["relationships"][0]["backward"],true);
    assert_eq!(j["relationships"][0]["bidirectional"],false);
    assert_eq!(j["relationships"][0]["appearance"]["line_color"],"red");
    assert_eq!(j["relationships"][1]["bidirectional"],true);
    assert_eq!(j["relationships"][2]["backward"],false);
}

#[test]
fn c4_unknown_rel_keyword_must_not_silently_draw_a_forward_arrow() {
    assert!(parse("C4Context\nPerson(a,\"Operator\")\nSystem(b,\"API\")\nRel_BackwardsTypo(a,b,\"reports\")").is_err());
}
