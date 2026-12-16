use xmermaid_parser::{ast::DiagramAst, parse};

fn relationship(statement: &str) -> serde_json::Value {
    let DiagramAst::Er(chart) = parse(&format!("erDiagram\n{statement}")).unwrap() else {
        panic!("non-ER parse");
    };
    assert_eq!(chart.relationships.len(), 1);
    serde_json::to_value(&chart.relationships[0]).unwrap()
}

#[test]
fn er_documented_aliases_match_their_symbolic_end_on_either_side() {
    for (alias, left, right) in [
        ("one or zero", "|o", "o|"), ("zero or one", "|o", "o|"),
        ("one or more", "}|", "|{"), ("one or many", "}|", "|{"),
        ("many(1)", "}|", "|{"), ("1+", "}|", "|{"),
        ("zero or more", "}o", "o{"), ("zero or many", "}o", "o{"),
        ("many(0)", "}o", "o{"), ("0+", "}o", "o{"),
        ("only one", "||", "||"), ("1", "||", "||"),
    ] {
        assert_eq!(
            relationship(&format!("SHIP-TO {alias} optionally to 0+ CART : stores")),
            relationship(&format!("SHIP-TO {left}..o{{ CART : stores")),
            "left spelling {alias}"
        );
        assert_eq!(
            relationship(&format!("SHIP-TO 1 to {alias} CART : stores")),
            relationship(&format!("SHIP-TO ||--{right} CART : stores")),
            "right spelling {alias}"
        );
    }
    assert_eq!(
        relationship("direction 1 to 0+ CART : starts"),
        relationship("direction ||--o{ CART : starts")
    );
}

#[test]
fn er_aliases_reject_unknown_or_extra_tokens() {
    for line in [
        "DEPOT exactly two to 0+ CART : owner",
        "DEPOT many(2) optionally to 0+ CART : owner",
        "DEPOT 1 to 0+ CART extra : owner",
        "DEPOT 1 maybe to 0+ CART : owner",
    ] {
        assert!(parse(&format!("erDiagram\n{line}")).is_err(), "{line}");
    }
}
