use xmermaid_parser::parse;

fn json(source: &str) -> serde_json::Value {
    serde_json::to_value(parse(source).unwrap()).unwrap()
}

#[test]
fn requirement_paints_safe_direct_styles_and_retains_relationships() {
    let parsed = json("requirementDiagram\nrequirement Need {\n id: 7\n}\nelement Check {\n type: simulation\n}\nCheck - verifies -> Need\nstyle Need fill:#ffa,stroke:#000, color: green\nstyle Check fill:#f9f,stroke:#333, color: blue");
    assert_eq!(parsed["relationships"][0]["from"], "Check");
    assert_eq!(parsed["styles"]["Need"]["fill"], "#ffa");
    assert_eq!(parsed["styles"]["Need"]["color"], "green");
    assert_eq!(parsed["styles"]["Check"]["stroke"], "#333");
}

#[test]
fn default_classes_shorthand_and_direct_overrides_are_fieldwise() {
    let parsed = json("requirementDiagram\nrequirement \"测试 约定\":::important,edge {\n id: 7\n}\nelement Check {\n type: simulation\n}\nelement Plain {\n}\nclass Check important,edge\nclass Check loud\nclassDef default fill:#ffa,stroke:#556\nclassDef important font-weight:bold\nclassDef edge stroke-width:4px\nclassDef loud stroke:#333\nclassDef edge color:#123\nCheck - verifies -> \"测试 约定\"\nstyle Check fill:#f9f,font-weight:normal");
    let s = &parsed["styles"];
    assert_eq!(s["测试 约定"]["font_weight"], "bold");
    assert_eq!(s["测试 约定"]["stroke_width"], "4px");
    assert_eq!(s["测试 约定"]["fill"], "#ffa");
    assert_eq!(s["Check"]["fill"], "#f9f");
    assert_eq!(s["Check"]["font_weight"], "normal");
    assert_eq!(s["Check"]["stroke_width"], "4px");
    assert_eq!(s["Check"]["stroke"], "#333");
    assert_eq!(s["Check"]["color"], "#123");
    assert_eq!(s["Plain"]["fill"], "#ffa");
}

#[test]
fn unused_classes_are_valid_and_leave_the_graph_unchanged() {
    let source = "requirementDiagram\nrequirement Need {\n  id: 7\n}\n";
    assert_eq!(json(source), json(&format!("{source}classDef important fill:#f96,stroke:#333,stroke-width:4px")));
}

#[test]
fn unsupported_or_ambiguous_styles_fail_instead_of_partly_painting() {
    let source = "requirementDiagram\nrequirement Need {\n  id: 7\n}\n";
    for (tail, why) in [
        ("style Need fill:url(about:blank)", "requirement style"),
        ("style Need fill:#999;opacity:0", "requirement style"),
        ("style Need font-size:40px", "Unsupported requirement style"),
        ("style Need font-weight:900px", "requirement style"),
        ("style Unknown fill:#ffa", "Unknown requirement style target"),
        ("class Need missing", "Unknown requirement class"),
    ] {
        let error = parse(&format!("{source}{tail}")).unwrap_err().to_string();
        assert!(error.contains(why), "{tail}: {error}");
    }
}
