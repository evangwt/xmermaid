use xmermaid_parser::{parse, DiagramAst, ErCardinality};

fn read(s: &str) -> xmermaid_parser::ErAst {
    let DiagramAst::Er(ast) = parse(s).unwrap() else { panic!("not ER") };
    ast
}

#[test]
fn standalone_unicode_entity_has_a_box_without_an_invented_edge() {
    let ast = read("erDiagram\n    \"This ❤ Unicode\"\n    WAREHOUSE");
    assert_eq!(ast.entities.len(),2);
    assert_eq!(ast.entities[0].name,"This ❤ Unicode");
    assert_eq!(ast.entities[1].name,"WAREHOUSE");
    assert!(ast.relationships.is_empty());
}

#[test]
fn quoted_entities_have_one_identity_in_declarations_attributes_and_edges() {
    let ast=read(r#"erDiagram
    direction LR
    "资产 : head--east {主库}"
    "资产 : head--east {主库}" { string assetId PK "db ref" }
    "资产 : head--east {主库}" ||--o{ "外部票据 .. 西" : stores: approved
    "外部票据 .. 西" }o..|| "资产 : head--east {主库}" : refers to"#);
    assert_eq!(ast.entities.len(),2);
    assert_eq!(ast.entities[0].name,"资产 : head--east {主库}");
    assert_eq!(ast.entities[0].attributes.len(),1);
    assert_eq!(ast.entities[0].attributes[0].name,"assetId");
    assert_eq!(ast.entities[1].name,"外部票据 .. 西");
    let [forward,reverse]=ast.relationships.as_slice() else {panic!("both relationships required")};
    assert_eq!(forward.from,ast.entities[0].name);
    assert_eq!(forward.to,ast.entities[1].name);
    assert_eq!(forward.label,"stores: approved");
    assert_eq!(forward.from_cardinality,ErCardinality::ExactlyOne);
    assert_eq!(forward.to_cardinality,ErCardinality::ZeroOrMore);
    assert!(!forward.non_identifying);
    assert_eq!(reverse.from,forward.to);
    assert_eq!(reverse.to,forward.from);
    assert_eq!(reverse.from_cardinality,ErCardinality::ZeroOrMore);
    assert_eq!(reverse.to_cardinality,ErCardinality::ExactlyOne);
    assert!(reverse.non_identifying);
}

#[test]
fn unsupported_or_malformed_names_do_not_silently_create_entities() {
    for raw in [
        "\"only opening quote",
        "\"\"",
        "\"valid\"garbage",
        "\"not <b>an identity</b>\"",
        "\"This **is** _Markdown_\"",
        "two words",
        "subgraph",
        "end",
    ] {
        assert!(parse(&format!("erDiagram\n    {raw}")).is_err(), "{raw}");
    }
}



#[test]
fn official_aliases_keep_stable_ids_and_table_contents() {
    let ast=read(r#"erDiagram
        p ||--o| a : has
        p[Person] {
            string firstName
            string lastName
        }
        a["Customer Account"] {
            string email
        }
        a"#);
    assert_eq!(ast.entities.len(),2);
    assert_eq!(ast.entities[0].name,"p");
    assert_eq!(ast.entities[1].name,"a");
    assert_eq!(ast.entities[0].attributes.len(),2);
    assert_eq!(ast.entities[1].attributes[0].name,"email");
    let json=serde_json::to_value(&ast).unwrap();
    assert_eq!(json["entities"][0]["display_label"],"Person");
    assert_eq!(json["entities"][1]["display_label"],"Customer Account");
    assert_eq!(ast.relationships[0].from,"p");
    assert_eq!(ast.relationships[0].to,"a");
    assert_eq!(ast.relationships[0].to_cardinality,ErCardinality::ZeroOrOne);
}

#[test]
fn attribute_comment_has_exactly_one_pair_of_delimiters_in_display() {
    let ast=read(r#"erDiagram
        A {
          string id PK "two   words"
          string code "single"
        }"#);
    assert_eq!(ast.entities[0].attributes[0].comment.as_deref(),Some("two   words"));
    assert_eq!(ast.entities[0].attributes[1].comment.as_deref(),Some("single"));
}

#[test]
fn quoted_relationship_labels_lose_only_their_syntax_delimiters() {
    let ast = read(r#"erDiagram
        "Customer Account" ||--o{ "Order Item" : "submits"
        "Order Item" ||--o{ "Invoice Record" : "contains: item"
        "Invoice Record" ||--|| "Customer Account" : billed by"#);
    assert_eq!(ast.relationships[0].label, "submits");
    assert_eq!(ast.relationships[1].label, "contains: item");
    assert_eq!(ast.relationships[2].label, "billed by");
}

#[test]
fn malformed_alias_does_not_change_id_or_consume_other_entities() {
    for text in [
        "erDiagram\n  A[Missing",
        "erDiagram\n  A[\"\"]",
        "erDiagram\n  A[Label]\n  A[Different]",
        "erDiagram\n  A {\n    string id \"unclosed\n  }",
    ] { assert!(parse(text).is_err(),"{text}"); }
}



#[test]
fn quoted_attribute_names_are_not_confused_with_following_comments() {
    let ast=read(r#"erDiagram
        A {
          string "full name"
          string "author name" PK "long comment"
          string `mail box` FK
        }"#);
    let attrs=&ast.entities[0].attributes;
    assert_eq!(attrs[0].name,"full name");
    assert!(attrs[0].comment.is_none());
    assert_eq!(attrs[1].name,"author name");
    assert_eq!(attrs[1].keys,["PK"]);
    assert_eq!(attrs[1].comment.as_deref(),Some("long comment"));
    assert_eq!(attrs[2].name,"mail box");
    assert_eq!(attrs[2].keys,["FK"]);
}

