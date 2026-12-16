use serde_json::{json, Value};
use xmermaid_parser::parse;

fn ast(source: &str) -> Value {
    serde_json::to_value(parse(source).expect("official Wardley beta note syntax should parse")).unwrap()
}

#[test]
fn beta_notes_keep_their_authored_visibility_evolution_without_moving_the_graph() {
    let base = "wardley-beta\ncomponent API [.60,.70]\ncomponent DB [.40,.50]\nAPI -> DB";
    let source = format!("{base}\nnote \"Critical decision point\" [.65,.55]\nnote \"[值] 50%%; 保留\" [.40,.35] %% tail\nnote \"He said \\\"go\\\"\" [1,0]");
    let control = ast(base);
    let with_notes = ast(&source);
    assert!(control.get("notes").is_none());
    assert_eq!(with_notes["components"], control["components"]);
    assert_eq!(with_notes["dependencies"], control["dependencies"]);
    assert_eq!(with_notes["notes"], json!([
        {"text":"Critical decision point", "x":0.55,"y":0.65},
        {"text":"[值] 50%%; 保留", "x":0.35,"y":0.4},
        {"text":"He said \"go\"", "x":0.0,"y":1.0}
    ]));
}

#[test]
fn rejects_invalid_or_ambiguous_notes_without_reinterpreting_them_as_links() {
    for bad in ["note MissingQuotes [.6,.2]", "note \"\" [.6,.2]", "note \"note\" [.7]",
        "note \"note\" [.7,.4,.3]", "note \"note\" [1.1,.4]", "note \"note\" [.7,-.4]",
        "note \"note\" [NaN,.4]", "note \"note\" [.7,.4] trailing", "note \"not closed [.7,.4]",
        "note \"text\" [.7,.4] -> A", "annotation 1,[.7,.4] \"numbered mode\""] {
        assert!(parse(&format!("wardley-beta\ncomponent A [.6,.2]\n{bad}")).is_err(), "{bad}");
    }
    assert!(parse("wardley\ncomponent A [.6,.2]\nnote \"one\" [.7,.4]").is_err());
}
