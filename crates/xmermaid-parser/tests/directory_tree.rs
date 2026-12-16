use serde_json::{json, Value};
use xmermaid_parser::parse;

fn tree(input: &str) -> Value {
    let parsed = serde_json::to_value(parse(input).expect("official TreeView source")).unwrap();
    assert_eq!(
        parsed["type"], "directorytree",
        "not the legacy crosswise tree"
    );
    parsed
}

fn signature(rows: &Value) -> Vec<Value> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| json!([row["label"], row["parent"], row["directory"]]))
        .collect()
}

#[test]
fn standard_and_heavy_prefixes_have_identical_ownership() {
    let plain = tree("treeView-beta\n├── src/\n│   ├── index.ts\n│   └── utils.ts\n└── README.md");
    let heavy = tree("treeView-beta\n┣━━ src/\n┃   ┣━━ index.ts\n┃   ┗━━ utils.ts\n┗━━ README.md");
    assert_eq!(plain, heavy);
    assert_eq!(
        signature(&plain["rows"]),
        vec![
            json!(["/", null, true]),
            json!(["src", 0, true]),
            json!(["index.ts", 1, false]),
            json!(["utils.ts", 1, false]),
            json!(["README.md", 0, false]),
        ]
    );
}

#[test]
fn indentation_rolls_back_to_correct_ancestor_not_previous_row() {
    let tree = tree("%% leading note\ntreeView-beta\n    \"packages/\"\n        alpha/\n           index.ts\n        beta/\n           index.ts\n    🚀 rocket   notes.md");
    assert_eq!(
        signature(&tree["rows"]),
        vec![
            json!(["/", null, true]),
            json!(["packages", 0, true]),
            json!(["alpha", 1, true]),
            json!(["index.ts", 2, false]),
            json!(["beta", 1, true]),
            json!(["index.ts", 4, false]),
            json!(["🚀 rocket   notes.md", 0, false]),
        ]
    );
}

#[test]
fn descriptions_highlight_and_builtin_icon_switch_belong_to_their_rows() {
    let tree = tree("---\nconfig:\n  treeView:\n    showIcons: true\n---\ntreeView-beta\n    src/\n        'literal ## separator' :::highlight icon(none) ## keep these words\n        index.ts\n    README.md icon(folder)");
    assert_eq!(tree["rows"][1]["icon"], "folder");
    assert_eq!(tree["rows"][2]["label"], "literal ## separator");
    assert_eq!(tree["rows"][2]["highlight"], true);
    assert_eq!(tree["rows"][2]["description"], "keep these words");
    assert_eq!(tree["rows"][2]["icon"], Value::Null);
    assert_eq!(tree["rows"][3]["icon"], "file");
    assert_eq!(tree["rows"][3]["highlight"], false);
    assert_eq!(tree["rows"][4]["icon"], "folder");
}

#[test]
fn ambiguous_or_unimplemented_annotations_never_become_filenames() {
    for input in [
        "treeView-beta\n├── src/\n│   └──",
        "treeView-beta\n├── src/\n    ambiguous.txt",
        "treeView-beta\n  A icon(logos:react)",
        "treeView-beta\n  A :::highlight :::highlight",
        "treeView-beta\n  A ##",
        "---\nconfig:\n  treeView:\n    showIcons: maybe\n---\ntreeView-beta\n A",
        "---\nconfig:\n  treeView:\n    filenameIcons:\n      A: none\n---\ntreeView-beta\n A",
    ] {
        assert!(parse(input).is_err(), "{input}");
    }
}

#[test]
fn legacy_tree_keeps_its_original_ast() {
    let ast = parse("tree\n  Root\n    Child").unwrap();
    assert!(matches!(ast, xmermaid_parser::DiagramAst::Treeview(_)));
}
