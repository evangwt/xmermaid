use serde_json::Value;
use xmermaid_parser::parse;

fn ast(source: &str) -> Value {
    serde_json::to_value(parse(source).expect("native railroad EBNF must parse")).unwrap()
}

#[test]
fn railroad_preserves_choices_and_whitespace_terminals() {
    let doc = ast("railroad-ebnf-beta\ntitle \"Example\"\ngreeting = \"Hello\" \" \" 'World' | \"Hi\" ;");
    assert_eq!(doc["type"], "railroad");
    assert_eq!(doc["title"], "Example");
    let r = &doc["rules"][0];
    assert_eq!(r["name"], "greeting");
    assert_eq!(r["alternatives"].as_array().unwrap().len(), 2);
    assert_eq!(r["alternatives"][0][1]["value"], " ");
    assert_eq!(r["alternatives"][0][2]["value"], "World");
    assert_eq!(r["alternatives"][1][0]["kind"], "terminal");
}

#[test]
fn railroad_preserves_references_without_expanding_them() {
    let doc = ast("railroad-ebnf-beta\n/* literal */ token ::= ';' ;\n(* iso *) root = token , \"=\" , token ;");
    assert_eq!(doc["rules"][0]["alternatives"][0][0]["value"], ";");
    let row = &doc["rules"][1]["alternatives"][0];
    assert_eq!(row[0]["kind"], "reference");
    assert_eq!(row[0]["value"], "token");
    assert_eq!(row[1]["value"], "=");
    assert_eq!(row[2]["value"], "token");
}

#[test]
fn railroad_does_not_ignore_unimplemented_operators_or_bad_rules() {
    for body in ["root = a?? ;","root = [ a | b } ;","root = a | ;","root = , a ;",
                 "root = a,,, b ;","root = a b","root = 'unterminated ;",
                 "root = \"a\" ; root = \"b\" ;","root = a / b ;"] {
        assert!(parse(&format!("railroad-ebnf-beta\n{body}")).is_err(), "{body}");
    }
    for header in ["railroad-peg-beta", "railroad-abnf-beta", "railroad-beta"] {
        assert!(parse(&format!("{header}\nroot = \"a\" ;")).is_err(), "{header}");
    }
}

#[test]
fn railroad_distinguishes_postfix_cardinality_and_quoted_operator_literals() {
    let doc = ast("railroad-ebnf-beta\nnumber = sign? digit+ \"!\"* | \"?\" \"+\" \"*\" ;");
    let alternatives = &doc["rules"][0]["alternatives"];
    assert_eq!(alternatives[0][0]["value"], "sign");
    assert_eq!(alternatives[0][0]["quantifier"], "optional");
    assert_eq!(alternatives[0][1]["value"], "digit");
    assert_eq!(alternatives[0][1]["quantifier"], "one_or_more");
    assert_eq!(alternatives[0][2]["value"], "!");
    assert_eq!(alternatives[0][2]["quantifier"], "zero_or_more");
    for (index, value) in ["?", "+", "*"].iter().enumerate() {
        assert_eq!(alternatives[1][index]["value"], *value);
        assert!(alternatives[1][index].get("quantifier").is_none());
    }
}

#[test]
fn railroad_does_not_guess_malformed_or_nested_quantifiers() {
    for body in ["root = ? a ;", "root = a?? ;", "root = a+* ;",
                 "root = a, ? b ;", "root = (a | b)*? ;", "root = [a} ;",
                 "root = {a)? ;", "root = a - b ;"] {
        assert!(parse(&format!("railroad-ebnf-beta\n{body}")).is_err(), "{body}");
    }
}

#[test]
fn railroad_parenthesized_choice_is_one_repeated_operand() {
    let doc = ast("railroad-ebnf-beta\nidentifier = letter ( letter | digit | \"_\" )* ;");
    let row = &doc["rules"][0]["alternatives"][0];
    assert_eq!(row.as_array().unwrap().len(), 2);
    assert_eq!(row[0]["value"], "letter");
    let group = &row[1];
    assert_eq!(group["kind"], "group");
    assert_eq!(group["quantifier"], "zero_or_more");
    let choices = group["alternatives"].as_array().unwrap();
    assert_eq!(choices.len(),3);
    assert_eq!(choices[0][0]["value"], "letter");
    assert_eq!(choices[1][0]["value"], "digit");
    assert_eq!(choices[2][0]["value"], "_");
    assert!(choices.iter().all(|r| r[0].get("quantifier").is_none()));
}

#[test]
fn railroad_keeps_nested_choice_before_suffix_and_quoted_parentheses() {
    let doc = ast("railroad-ebnf-beta\nexpr = term ((\"+\" | \"-\") term)* | \"(\" expr \")\" ;");
    let branches = &doc["rules"][0]["alternatives"];
    let repeat = &branches[0][1];
    assert_eq!(repeat["alternatives"][0][0]["alternatives"][1][0]["value"],"-");
    assert_eq!(repeat["alternatives"][0][1]["value"],"term");
    assert_eq!(repeat["quantifier"],"zero_or_more");
    assert!(repeat["alternatives"][0][0].get("quantifier").is_none());
    assert_eq!(branches[1][0]["kind"],"terminal");
    assert_eq!(branches[1][0]["value"],"(");
    assert_eq!(branches[1][2]["value"],")");
}

#[test]
fn railroad_rejects_empty_mismatched_and_too_deep_groups_without_unrolling() {
    for body in ["a = ();", "a = (x | );", "a = (x; b = y;", "a = x);",
                 "a = (x | y)??;", "a = (x , );", "a = [ x } ;"] {
        assert!(parse(&format!("railroad-ebnf-beta\n{body}")).is_err(),"{body}");
    }
    let deep=format!("railroad-ebnf-beta\na = {}x{} ;", "(".repeat(30), ")".repeat(30));
    assert!(parse(&deep).is_err(), "depth is bounded");
}

#[test]
fn railroad_iso_delimiters_have_the_same_cardinality_as_explicit_equivalents() {
    let iso = ast("railroad-ebnf-beta\nbag = \"[\" [ item { \",\" , item } ] \"]\" ;\nitem = \"x\";");
    let w3c = ast("railroad-ebnf-beta\nbag = \"[\" ( item ( \",\" item )* )? \"]\" ;\nitem = \"x\";");
    assert_eq!(iso, w3c);
    let lane = &iso["rules"][0]["alternatives"][0];
    assert_eq!(lane[0]["value"], "[");
    assert_eq!(lane[1]["quantifier"], "optional");
    let rest = &lane[1]["alternatives"][0][1];
    assert_eq!(rest["quantifier"], "zero_or_more");
    assert_eq!(rest["alternatives"][0][0]["value"], ",");
    assert_eq!(rest["alternatives"][0][1]["value"], "item");
    assert_eq!(lane[2]["value"], "]");
}

#[test]
fn railroad_rejects_mixed_closers_empty_iso_groups_and_unimplemented_syntax() {
    for body in ["a = [ x } ;", "a = { x ) ;", "a = ( x ] ;", "a = x] ;", "a = { } ;",
                 "a = [ x | ] ;", "a = [ x ;", "a = [ x ]? ;", "a = { x }+ ;",
                 "a = ? prose ? ;", "a = digit - \"0\" ;"] {
        assert!(parse(&format!("railroad-ebnf-beta\n{body}")).is_err(),"{body}");
    }
}
