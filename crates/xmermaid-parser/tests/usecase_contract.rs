use xmermaid_parser::parse;

fn json(input: &str) -> serde_json::Value {
    serde_json::to_value(parse(input).unwrap()).unwrap()
}

#[test]
fn usecase_preserves_boundaries_actor_ownership_and_direction() {
    let out = json("usecase-beta\ndirection LR\nactor Customer(\"来访者\")\nsystemBoundary \"Visit system\"\n  Checkout(\"Check in\")\n  History[Visit history]\nend\nCustomer --> Checkout");
    assert_eq!(out["type"],"usecase");
    assert_eq!(out["direction"],"LR");
    assert_eq!(out["boundaries"][0]["id"],"Visit_system");
    assert_eq!(out["boundaries"][0]["label"],"Visit system");
    assert_eq!(out["nodes"][0]["label"],"来访者");
    assert_eq!(out["nodes"][0]["kind"],"actor");
    assert_eq!(out["nodes"][1]["boundary"],"Visit_system");
    assert_eq!(out["nodes"][2]["kind"],"rectangle");
    assert_eq!(out["relationships"][0]["from"],"Customer");
    assert_eq!(out["relationships"][0]["to"],"Checkout");
}

#[test]
fn usecase_relationships_keep_labels_owners_and_shape_semantics() {
    let out = json("usecase-beta\nactor Staff\nactor Lead\nReview(\"Review request\")\nSubmit\nConfirm\nSubmit <-- Staff\nLead --|> Staff\nSubmit ..> : include Confirm\nReview ..> : extend Submit\nStaff -- \"include comments\" --> Review\nConfirm o-- Review");
    let edges = out["relationships"].as_array().unwrap();
    assert_eq!(edges[0]["from"],"Staff");
    assert_eq!(edges[0]["to"],"Submit");
    assert_eq!(edges[1]["kind"],"generalization");
    assert_eq!(edges[1]["to"],"Staff");
    assert_eq!(edges[2]["kind"],"include");
    assert_eq!(edges[2]["to"],"Confirm");
    assert_eq!(edges[3]["kind"],"extend");
    assert_eq!(edges[3]["to"],"Submit");
    assert_eq!(edges[4]["kind"],"association");
    assert_eq!(edges[4]["label"],"include comments");
    assert_eq!(edges[5]["start_marker"],"circle");
}

#[test]
fn usecase_allows_forward_references_and_plain_quoted_names() {
    let out = json("usecase-beta\nGuest --> Login\nactor Guest\nLogin(\"Sign in\")\n\"Reset password\"\nLogin ----> \"Reset password\"");
    assert_eq!(out["nodes"][2]["id"],"Reset_password");
    assert_eq!(out["relationships"][1]["to"],"Reset_password");
    assert_eq!(out["relationships"][1]["min_length"],3);
}

#[test]
fn usecase_refuses_wrong_endpoint_types_and_unimplemented_payloads() {
    let header="usecase-beta\nactor Visitor\nRequest\n";
    for tail in [
        "Visitor ..> : include Request",
        "Visitor --|> Request",
        "Visitor --> Absent",
        "Request:::custom",
        "Request(\"Bad second declaration\")",
        "note for Request \"Help\"",
        "json Session@{ \"ok\": true }",
        "systemBoundary Outer\n systemBoundary Inner\n end\nend",
        "systemBoundary Open\n Child",
        "systemBoundary Box\n Visitor --> Request\nend",
    ] {
        assert!(parse(&format!("{header}{tail}")).is_err(), "{tail}");
    }
}
