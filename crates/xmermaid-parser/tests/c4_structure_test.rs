use xmermaid_parser::{parse, ast::DiagramAst};

#[test]
fn c4_container_technology_and_description_are_not_conflated() {
    let source = r#"C4Component
title Order API structure
System_Ext(portal, "Storefront", "External buyer portal")
Container_Boundary(api, "Order API") {
   Component(flow, "Order controller", "Rust, Axum", "Coordinates intake and reconciliation")
   ContainerDb(db, "Orders", "SQL", "Order rows")
}
Rel(portal, flow, "submits", "HTTPS")
Rel(flow, db, "records", "SQL", "Only after validation")
"#;
    let DiagramAst::C4(chart) = parse(source).expect("standard C4 component positional arguments") else { panic!("C4 expected") };
    assert_eq!(chart.title.as_str(), "Order API structure");
    assert_eq!(chart.elements.iter().map(|x|x.id.as_str()).collect::<Vec<_>>(), ["portal", "flow", "db"]);
    let json=serde_json::to_value(&chart).unwrap();
    assert_eq!(json["elements"][0]["description"], "External buyer portal");
    assert_eq!(json["elements"][1]["technology"], "Rust, Axum");
    assert_eq!(json["elements"][1]["description"], "Coordinates intake and reconciliation");
    assert_eq!(json["elements"][1]["container"], "api");
    assert_eq!(json["relationships"][0]["technology"], "HTTPS");
    assert_eq!(json["relationships"][1]["description"], "Only after validation");
}

#[test]
fn c4_deployment_preserves_nested_runtime_metadata_and_rejects_unclosed_blocks() {
    let source = r#"C4Deployment
title Private test deployment
Deployment_Node(zone, "Region", "Private cloud") {
   Deployment_Node(runtime, "Server", "Linux", "Only service traffic") {
       Container(api, "Orders API", "Rust", "Reads order rows")
   }
}
Container(web, "Browser", "Web")
Rel(web, api, "calls", "HTTPS")
"#;
    let DiagramAst::C4(chart) = parse(source).expect("nested deployment metadata") else { panic!("C4 expected") };
    let json=serde_json::to_value(&chart).unwrap();
    assert_eq!(json["boundaries"][0]["technology"], "Private cloud");
    assert_eq!(json["boundaries"][0]["boundaries"][0]["technology"], "Linux");
    assert_eq!(json["boundaries"][0]["boundaries"][0]["description"], "Only service traffic");
    assert_eq!(chart.boundaries[0].boundaries[0].elements, ["api"]);
    assert!(parse(&source.replacen("\n}\nContainer(web", "\nContainer(web", 1)).is_err());
}

#[test]
fn c4_retains_the_legacy_implicit_nesting_extension() {
    let source = "C4Container\nSystem_Boundary(a, \"Outer\")\nContainer_Boundary(b, \"Inner\")\nDeployment_Node(c, \"Rack\")\nContainer(db, \"Cache\", \"Redis\")";
    let DiagramAst::C4(chart) = parse(source).expect("existing implicit nesting kept") else { panic!("C4 expected") };
    assert_eq!(chart.boundaries[0].boundaries[0].boundaries[0].elements, ["db"]);
    assert!(parse(&format!("{source}\nContainer(b, \"Duplicate\")")).is_err());
}
