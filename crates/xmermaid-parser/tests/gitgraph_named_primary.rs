use serde_json::Value;
use xmermaid_parser::parse;

fn ast(source: &str) -> Value {
    serde_json::to_value(parse(source).expect("a custom active root and its descendants should resolve")).unwrap()
}

#[test]
fn named_root_controls_real_heads_while_plain_graphs_keep_main() {
    let source = "---\nconfig:\n  theme: base\n  gitGraph:\n    mainBranchName: Trunk\n---\n  gitGraph TB:\ncommit id:Root\nbranch change\ncommit id:Working\ncheckout Trunk\ncommit id:Stable\nmerge change id:Join type:REVERSE";
    let map = ast(source);
    assert_eq!(map["branches"], serde_json::json!(["Trunk", "change"]));
    assert_eq!(map["orientation"], "TB");
    assert_eq!(map["commits"][0]["branch"], "Trunk");
    assert_eq!(map["commits"][1]["parents"], serde_json::json!(["Root"]));
    assert_eq!(map["commits"][3]["parents"], serde_json::json!(["Stable", "Working"]));
    assert_eq!(map["commits"][3]["commit_type"], "REVERSE");
    assert_eq!(ast("gitGraph\ncommit id:Default")["branches"], serde_json::json!(["main"]));
}

#[test]
fn duplicate_primary_configuration_must_not_pick_arbitrarily() {
    let input = "---\nconfig:\n  gitGraph:\n    mainBranchName: First\n    mainBranchName: Second\n---\ngitGraph\ncommit id:Init";
    assert!(parse(input).is_err());
}

#[test]
fn explicit_names_on_distinct_lanes_are_distinct_history_not_an_overwrite() {
    let source = "gitGraph\ncommit id:Root\nbranch left\ncommit id:Boston\ncheckout main\ncommit id:Boston\nmerge left id:Join\ncommit id:xmermaid-history-3";
    let map = ast(source);
    let truth = map["commits"].as_array().unwrap();
    assert_eq!(truth[1]["id"], "Boston");
    assert_eq!(truth[2]["display_id"], "Boston");
    assert_ne!(truth[2]["id"], truth[1]["id"]);
    assert_ne!(truth[2]["id"], truth[4]["id"]);
    assert_eq!(truth[1]["parents"], serde_json::json!(["Root"]));
    assert_eq!(truth[2]["parents"], serde_json::json!(["Root"]));
    assert_eq!(truth[3]["parents"], serde_json::json!([truth[2]["id"], "Boston"]));
    assert!(parse("gitGraph\ncommit id:Boston\ncommit id:Boston").is_err());
    assert!(parse(&format!("{source}\nbranch third\ncommit id:Leaf\ncherry-pick id:Boston")).unwrap_err().to_string().contains("Ambiguous"));
    assert!(parse(&format!("{source}\nbranch third\ncommit id:Leaf\ncherry-pick id:Join parent:Boston")).unwrap_err().to_string().contains("ambiguous"));
}

#[test]
fn unrelated_yaml_branch_setting_cannot_rename_root() {
    let map = ast("---\nconfig:\n  other:\n    gitGraph:\n      mainBranchName: Wrong\n  gitGraph:\n    themeStuff:\n      mainBranchName: StillWrong\n---\ngitGraph\ncommit id:Initial");
    assert_eq!(map["branches"], serde_json::json!(["main"]));
}
