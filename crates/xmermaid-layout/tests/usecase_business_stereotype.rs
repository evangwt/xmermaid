use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::parse;

const OFFICIAL: &str = "usecase-beta
actor SalesAgent(\"Sales agent\")@{ business: true } <<Employee>>
actor Broker@{ type: hollow, business: true }
Quote(\"Prepare quote\")@{ business: true } <<Core>>
Archive[Archive quote] <<Record>>
SalesAgent --> Quote
Broker --> Quote
Quote --> Archive";

#[test]
fn official_business_metadata_reserves_separate_stereotype_space_without_changing_identity() {
    let ast = parse(OFFICIAL).unwrap_or_else(|e| panic!("{e}"));
    let raw = serde_json::to_value(&ast).unwrap();
    assert_eq!(raw["nodes"][0]["label"], "Sales agent");
    assert_eq!(raw["nodes"][0]["adornment"]["business"], true);
    assert_eq!(raw["nodes"][0]["adornment"]["stereotype"], "Employee");
    assert_eq!(raw["nodes"][1]["adornment"]["hollow"], true);
    assert_eq!(raw["nodes"][2]["adornment"]["stereotype"], "Core");
    assert_eq!(raw["nodes"][3]["adornment"]["stereotype"], "Record");

    let l = compute_layout(&ast,&LayoutConfig::default());
    let j = serde_json::to_value(&l).unwrap();
    let nodes = j["nodes"].as_array().unwrap();
    let n = |id:&str| nodes.iter().find(|n| n["id"] == id).unwrap();
    assert_eq!(n("SalesAgent")["shape"],"UsecaseActor");
    assert_eq!(n("Quote")["shape"],"UsecaseEllipse");
    assert_eq!(n("Archive")["shape"],"Rectangle");
    assert_eq!(n("SalesAgent")["label_lines"], serde_json::json!(["Sales agent"]));
    assert_eq!(n("SalesAgent")["usecase"]["stereotype_lines"], serde_json::json!(["«Employee»"]));
    assert_eq!(n("Broker")["usecase"]["hollow"],true);
    assert_eq!(n("Quote")["usecase"]["business"],true);
    assert!(n("SalesAgent")["bounds"]["height"].as_f64()>n("Broker")["bounds"]["height"].as_f64());
    for (e,(from,to)) in l.edges.iter().zip([("SalesAgent","Quote"),("Broker","Quote"),("Quote","Archive")]) {
        assert_eq!((e.from.as_str(),e.to.as_str()),(from,to));
        let arrow=e.target_boundary.unwrap();
        assert!(arrow.x.is_finite() && arrow.y.is_finite());
    }
    assert_eq!(l.edges.len(),3);
}

#[test]
fn user_case_adornments_keep_scope_and_safe_literal_labels() {
    let ast = parse("usecase-beta\ndirection RL\nactor O(\"值班 (夜间)\")@{ type: hollow } <<负责人>>\nsystemBoundary R[\"工单\"]\n  F(\"发布 (草稿)<br/>发送\")@{ business: true } <<内核>>\nend\nO --> F").unwrap();
    let json = serde_json::to_value(&ast).unwrap();
    assert_eq!(json["nodes"][0]["boundary"],serde_json::Value::Null);
    assert_eq!(json["nodes"][0]["label"],"值班 (夜间)");
    assert_eq!(json["nodes"][1]["boundary"],"R");
    assert_eq!(json["nodes"][1]["label"],"发布 (草稿)\n发送");
    assert_eq!(json["nodes"][1]["adornment"]["stereotype"],"内核");
    assert_eq!(json["relationships"][0]["from"],"O");
    assert_eq!(json["relationships"][0]["to"],"F");
}

#[test]
fn forbidden_metadata_does_not_get_treated_as_normal_actors() {
    for line in [
        "actor A@{ icon: \"https://outside.invalid/user.svg\" }",
        "actor A@{ type: awesome, business: true }",
        "actor A@{ business: false, business: true }",
        "actor A@{ business: enable }",
        "actor A@{ type: holl }",
        "A(\"ellipse\")@{ type: hollow }",
        "A[rectangle]@{ business: true }",
        "actor A <<First>> <<Second>>",
        "actor A <<  >>",
        "systemBoundary A@{ type: package }\nCase\nend",
    ] { assert!(parse(&format!("usecase-beta\n{line}")).is_err(), "{line}"); }
}
