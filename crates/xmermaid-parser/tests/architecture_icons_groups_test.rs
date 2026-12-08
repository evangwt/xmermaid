//! architecture-beta icons, icon text, optional titles, nested groups,
//! relationship titles and `{group}` modifiers, and the `title` directive.
//!
//! Mermaid's grammar is `group id (icon)? [title]? (in <parent>)`,
//! `service id (icon | "icon text")? [title]? (in <group>)`, and
//! `id ({group})? :port (-- | - title -) :port id ({group})?`. Every part
//! after an id is optional except a relationship's ports. A parent group is
//! declared before the group that names it, so nesting can never form a
//! cycle.

use xmermaid_parser::{parse, DiagramAst};

fn architecture(source: &str) -> xmermaid_parser::ArchitectureAst {
    match parse(source).expect("source should parse") {
        DiagramAst::Architecture(ast) => ast,
        other => panic!("expected architecture, got {other:?}"),
    }
}

fn serialized(source: &str) -> serde_json::Value {
    serde_json::to_value(architecture(source)).expect("architecture AST serializes")
}

#[test]
fn untitled_services_keep_their_icon_and_an_empty_caption() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service db(database)\n",
        "  service api(server)[API]\n",
        "  db:R --> L:api"
    ));

    assert_eq!(ast.services.len(), 2);
    assert_eq!(ast.services[0].id, "db");
    assert_eq!(ast.services[0].icon.as_deref(), Some("database"));
    assert!(ast.services[0].icon_text.is_none());
    assert!(ast.services[0].label.is_empty());
    assert_eq!(ast.services[1].label, "API");
}

#[test]
fn icon_text_is_recorded_next_to_the_absent_icon() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service db \"DB\"[Database]\n",
        "  service api 'api'[API]\n",
        "  db:R --> L:api"
    ));

    assert_eq!(ast.services[0].icon, None);
    assert_eq!(ast.services[0].icon_text.as_ref().map(|text| text.as_str()), Some("DB"));
    assert_eq!(ast.services[0].label, "Database");
    assert_eq!(ast.services[1].icon_text.as_ref().map(|text| text.as_str()), Some("api"));
}

#[test]
fn empty_icon_text_is_absent_rather_than_a_blank_tile() {
    let ast = architecture("architecture-beta\n  service db \"\"[Database]");

    assert_eq!(ast.services[0].icon, None);
    assert!(ast.services[0].icon_text.is_none());
    assert_eq!(ast.services[0].label, "Database");
}

#[test]
fn icon_text_runs_through_the_label_sanitizer() {
    let ast = architecture("architecture-beta\n  service db \"<b>D</b>\"[Database]");

    assert_eq!(ast.services[0].icon_text.as_ref().map(|text| text.as_str()), Some("D"));
}

#[test]
fn quoted_titles_lose_their_outer_quotes_and_unescape_quotes() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service a(server)[\"API (public)\"]\n",
        "  service b(server)['said \"hello\"']\n",
        "  a:R --> L:b"
    ));

    assert_eq!(ast.services[0].label, "API (public)");
    assert_eq!(ast.services[1].label, "said \"hello\"");
}

#[test]
fn a_quoted_title_may_contain_a_closing_bracket() {
    let ast = architecture("architecture-beta\n  service a(server)[\"a]b\"]");

    assert_eq!(ast.services[0].label, "a]b");
    assert_eq!(ast.services[0].group, None);
}

#[test]
fn the_word_in_inside_a_title_is_not_a_group_membership() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  service a(server)[Built in Rust] in g"
    ));

    assert_eq!(ast.services[0].label, "Built in Rust");
    assert_eq!(ast.services[0].group.as_deref(), Some("g"));
}

#[test]
fn groups_nest_by_naming_an_earlier_group() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group outer(cloud)[Outer]\n",
        "  group middle(server)[Middle] in outer\n",
        "  group inner(disk)[Inner] in middle\n",
        "  service a(server)[A] in inner\n",
        "  service b(server)[B] in middle\n",
        "  service c(server)[C] in outer\n",
        "  a:R --> L:c"
    ));

    let group_names: Vec<&str> = ast.groups.iter().map(|group| group.id.as_str()).collect();
    assert_eq!(group_names, ["outer", "middle", "inner"]);
    assert_eq!(ast.groups[0].group, None);
    assert_eq!(ast.groups[1].group.as_deref(), Some("outer"));
    assert_eq!(ast.groups[2].group.as_deref(), Some("middle"));
    assert_eq!(ast.groups[2].icon.as_deref(), Some("disk"));
    assert_eq!(ast.services[0].group.as_deref(), Some("inner"));
    assert_eq!(ast.services[1].group.as_deref(), Some("middle"));
}

#[test]
fn groups_may_omit_their_icon_title_or_both() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group bare\n",
        "  group icon_only(cloud)\n",
        "  group title_only[Bare Group]\n",
        "  service a(server)[A] in bare"
    ));

    let group = |id: &str| ast.groups.iter().find(|group| group.id == id).expect("group exists");
    assert_eq!(group("bare").icon, None);
    assert!(group("bare").label.is_empty());
    assert_eq!(group("icon_only").icon.as_deref(), Some("cloud"));
    assert!(group("icon_only").label.is_empty());
    assert_eq!(group("title_only").icon, None);
    assert_eq!(group("title_only").label, "Bare Group");
}

#[test]
fn junctions_and_services_join_a_nested_group_by_its_own_id() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group outer(cloud)[Outer]\n",
        "  group inner(cloud)[Inner] in outer\n",
        "  junction j in inner\n",
        "  service a(server)[A] in inner\n",
        "  a:R --> L:j"
    ));

    assert_eq!(ast.junctions[0].group.as_deref(), Some("inner"));
    assert_eq!(ast.services[0].group.as_deref(), Some("inner"));
}

#[test]
fn identifiers_may_contain_single_hyphens_and_icons_a_set_prefix() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service api-gateway(logos:aws-lambda)[API Gateway]\n",
        "  service db_v2(database)[DB]\n",
        "  api-gateway:R --> L:db_v2\n",
        "  align row api-gateway db_v2"
    ));

    assert_eq!(ast.services[0].id, "api-gateway");
    assert_eq!(ast.services[0].icon.as_deref(), Some("logos:aws-lambda"));
    assert_eq!(ast.relationships[0].from, "api-gateway");
    assert_eq!(ast.relationships[0].to, "db_v2");
    assert_eq!(ast.alignments[0].members, vec!["api-gateway".to_string(), "db_v2".to_string()]);
}

#[test]
fn identifiers_may_start_with_a_digit_as_in_mermaid() {
    let ast = architecture("architecture-beta\n  service 2fa(server)[Second factor]");

    assert_eq!(ast.services[0].id, "2fa");
    assert_eq!(ast.services[0].label, "Second factor");
}

#[test]
fn statements_may_separate_the_keyword_with_a_tab() {
    let ast = architecture("architecture-beta\n  service\tdb(database)[DB]\n  group\tg(cloud)[G]");

    assert_eq!(ast.services[0].id, "db");
    assert_eq!(ast.groups[0].id, "g");
}

#[test]
fn the_json_shape_omits_absent_parts_and_keeps_the_caption() {
    let plain = serialized("architecture-beta\n  service a(server)[A]");
    assert_eq!(plain["services"][0]["icon"], "server");
    assert_eq!(plain["services"][0]["label"], "A");
    assert!(plain["services"][0].get("icon_text").is_none());
    assert!(plain["services"][0].get("group").is_none());

    let text_icon = serialized("architecture-beta\n  service a \"x\"");
    assert!(text_icon["services"][0].get("icon").is_none());
    assert_eq!(text_icon["services"][0]["icon_text"], "x");
    assert_eq!(text_icon["services"][0]["label"], "");

    let nested = serialized(
        "architecture-beta\n  group outer(cloud)[O]\n  group inner(cloud)[I] in outer\n  service a(server)[A] in inner",
    );
    assert!(nested["groups"][0].get("group").is_none());
    assert_eq!(nested["groups"][1]["group"], "outer");
    assert_eq!(nested["services"][0]["group"], "inner");
}

#[test]
fn rejects_declarations_that_break_the_grammar() {
    for source in [
        // Groups take an icon, not icon text.
        "architecture-beta\n  group g(cloud)[G]\n  group h \"x\"[H]",
        // The parent must be declared first.
        "architecture-beta\n  group inner(cloud)[I] in outer\n  group outer(cloud)[O]",
        "architecture-beta\n  group g in g",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B] in a",
        "architecture-beta\n  service a(server)[A]\n  junction j\n  group g(cloud)[G] in j",
        // An id is unique across services, junctions, and groups.
        "architecture-beta\n  group a(cloud)[G]\n  service a(server)[A]",
        "architecture-beta\n  service a(server)[A]\n  group a(cloud)[G]",
        "architecture-beta\n  junction j\n  service j(server)[A]",
        // Malformed parts and trailing text.
        "architecture-beta\n  service a(server[API]",
        "architecture-beta\n  service a(server)[API",
        "architecture-beta\n  service a(server)[API] extra",
        "architecture-beta\n  service a(server)(cloud)[API]",
        "architecture-beta\n  service a(server)[API] in",
        "architecture-beta\n  service a(bad icon)[API]",
        "architecture-beta\n  service a()[API]",
        "architecture-beta\n  service a2-(server)[API]",
        "architecture-beta\n  group g(cloud)[G]\n  junction j in internal",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}

#[test]
fn a_service_may_omit_its_icon_as_mermaid_allows() {
    let titled = architecture("architecture-beta\n  service a[Just a title]\n  service b(server)[B]\n  a:R --> L:b");

    assert_eq!(titled.services[0].icon, None);
    assert!(titled.services[0].icon_text.is_none());
    assert_eq!(titled.services[0].label, "Just a title");

    let bare = architecture("architecture-beta\n  service a\n  service b(server)[B]\n  a:R --> L:b");

    assert_eq!(bare.services[0].id, "a");
    assert_eq!(bare.services[0].icon, None);
    assert!(bare.services[0].icon_text.is_none());
    assert!(bare.services[0].label.is_empty());
}

#[test]
fn relationships_distinguish_the_four_arrow_forms() {
    for (form, at_target, at_source) in [
        ("--", false, false),
        ("-->", true, false),
        // `<--` puts the arrowhead on the left-hand service.
        ("<--", false, true),
        ("<-->", true, true),
    ] {
        let ast = architecture(&format!(
            "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R {form} L:b"
        ));

        assert_eq!(ast.relationships.len(), 1, "{form}");
        assert_eq!(ast.relationships[0].from, "a", "{form}");
        assert_eq!(ast.relationships[0].to, "b", "{form}");
        assert_eq!(ast.relationships[0].arrow_at_target, at_target, "{form}");
        assert_eq!(ast.relationships[0].arrow_at_source, at_source, "{form}");
    }

    // Ports may touch the arrow.
    let ast = architecture("architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R-->L:b");
    assert!(ast.relationships[0].arrow_at_target);
}

#[test]
fn identifiers_may_contain_double_hyphens_as_in_mermaid() {
    // Mermaid's identifier is `[\w]([-\w]*\w)?`, so `--` inside one is legal
    // and must not be mistaken for the arrow of a relationship.
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service api--gw(server)[API]\n",
        "  service db(database)[DB]\n",
        "  api--gw:R --> L:db\n",
        "  db:T --> B:api--gw"
    ));

    assert_eq!(ast.services[0].id, "api--gw");
    assert_eq!(ast.relationships[0].from, "api--gw");
    assert_eq!(ast.relationships[0].to, "db");
    assert_eq!(ast.relationships[1].from, "db");
    assert_eq!(ast.relationships[1].to, "api--gw");
}

#[test]
fn a_title_sits_between_single_dashes_in_every_arrow_form() {
    for (form, at_target, at_source) in [
        ("-[uses]-", false, false),
        ("-[uses]->", true, false),
        // `<-[uses]-` puts the arrowhead on the left-hand service.
        ("<-[uses]-", false, true),
        ("<-[uses]->", true, true),
    ] {
        let ast = architecture(&format!(
            "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R {form} L:b"
        ));

        assert_eq!(ast.relationships.len(), 1, "{form}");
        assert_eq!(ast.relationships[0].title, "uses", "{form}");
        assert_eq!(ast.relationships[0].arrow_at_target, at_target, "{form}");
        assert_eq!(ast.relationships[0].arrow_at_source, at_source, "{form}");
    }

    // A quoted title may hold any text; Mermaid strips the quotes and
    // unescapes `\"` and `\'`.
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service a(server)[A]\n",
        "  service b(server)[B]\n",
        "  a:R -[\"uses HTTP/2 (TLS)\"]-> L:b\n",
        "  a:T <-['said \"hi\"']- B:b\n",
        "  a:B -[ two words ]- T:b"
    ));
    assert_eq!(ast.relationships[0].title, "uses HTTP/2 (TLS)");
    assert_eq!(ast.relationships[1].title, "said \"hi\"");
    assert_eq!(ast.relationships[2].title, "two words");
}

#[test]
fn the_group_modifier_follows_an_identifier_on_either_end() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  service a(server)[A] in g\n",
        "  group h(cloud)[H]\n",
        "  service b(server)[B] in h\n",
        "  a{group}:R --> L:b\n",
        "  a:T --> B:b{group}\n",
        "  a{group}:L <-- R:b{group}"
    ));

    assert!(ast.relationships[0].from_group);
    assert!(!ast.relationships[0].to_group);
    assert!(!ast.relationships[1].from_group);
    assert!(ast.relationships[1].to_group);
    assert!(ast.relationships[2].from_group);
    assert!(ast.relationships[2].to_group);
}

#[test]
fn whitespace_may_separate_the_tokens_of_a_relationship() {
    // The Mermaid lexer hides whitespace between tokens; `--` is one token.
    let ast = architecture(
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a {group} : R  -- >  L : b {group}",
    );

    assert_eq!(ast.relationships[0].from, "a");
    assert_eq!(ast.relationships[0].to, "b");
    assert!(ast.relationships[0].arrow_at_target);
    assert!(ast.relationships[0].from_group);
    assert!(ast.relationships[0].to_group);
}

#[test]
fn the_title_directive_is_metadata_and_the_last_declaration_wins() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service a(server)[A]\n",
        "  title My system\n",
        "  title \"The <b>final</b> one\""
    ));

    assert_eq!(ast.title, "The final one");

    // A bare `title` clears it, as an empty title does in Mermaid.
    let bare = architecture("architecture-beta\n  title\n  service a(server)[A]");
    assert!(bare.title.is_empty());

    // A relationship may still start with an id spelled `title`.
    let titled = architecture(concat!(
        "architecture-beta\n",
        "  service title(server)[T]\n",
        "  service b(server)[B]\n",
        "  title:R --> L:b"
    ));
    assert!(titled.title.is_empty());
    assert_eq!(titled.relationships[0].from, "title");
}

#[test]
fn rejects_relationships_that_break_the_grammar() {
    for source in [
        // Both ports are mandatory, and uppercase.
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a --> L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:r --> L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> b",
        // A title goes between single dashes, inside brackets.
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R - uses - L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R -[]-> L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R -[uses: HTTP/2]-> L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R -[uses]-> L:b extra",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R -[uses]x> L:b",
        // A dash cannot end an identifier.
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a--:R --> L:b",
        "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a-:R --> L:b",
        // `{group}` follows the identifier, not the port.
        "architecture-beta\n  group g(cloud)[G]\n  service a(server)[A] in g\n  service b(server)[B]\n  a:R{group} --> L:b",
        // A relationship to an undeclared identifier is refused.
        "architecture-beta\n  service a(server)[A]\n  a:R --> L:missing",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}

#[test]
fn the_json_shape_omits_an_absent_title_and_the_group_modifiers() {
    let plain = serialized("architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> L:b");
    assert!(plain.get("title").is_none());
    let relationship = &plain["relationships"][0];
    assert!(relationship.get("title").is_none());
    assert!(relationship.get("from_group").is_none());
    assert!(relationship.get("to_group").is_none());

    let full = serialized(
        "architecture-beta\n  title My system\n  service a(server)[A]\n  service b(server)[B]\n  a{group}:R -[uses]-> L:b{group}",
    );
    assert_eq!(full["title"], "My system");
    assert_eq!(full["relationships"][0]["title"], "uses");
    assert_eq!(full["relationships"][0]["from_group"], true);
    assert_eq!(full["relationships"][0]["to_group"], true);
}

#[test]
fn shortened_keeps_text_that_fits_and_marks_every_cut_with_an_ellipsis() {
    use xmermaid_parser::Label;

    let fits_four = |text: &str| text.chars().count() <= 4;
    assert_eq!(Label::sanitize("abc").shortened(fits_four), "abc");
    // The ellipsis is part of the budget: three characters plus `…`.
    assert_eq!(Label::sanitize("abcdef").shortened(fits_four), "abc…");
    assert_eq!(Label::sanitize("abcd").shortened(fits_four), "abcd");
    // A budget too small for any character still shows the ellipsis.
    assert_eq!(Label::sanitize("abcdef").shortened(|_| false), "…");
    assert_eq!(Label::default().shortened(|_| false), "…");
}

#[test]
fn error_messages_name_what_went_wrong() {
    let parent = parse("architecture-beta\n  service a(server)[A]\n  service b(server)[B] in a")
        .expect_err("a service is not a group");
    assert!(
        parent.to_string().contains("is not a group"),
        "unexpected message: {parent}"
    );

    let earlier = parse("architecture-beta\n  group inner(cloud)[I] in outer")
        .expect_err("the parent is declared later");
    assert!(
        earlier.to_string().contains("is not declared before use"),
        "unexpected message: {earlier}"
    );

    let trailing = parse("architecture-beta\n  service a(server)[API] extra")
        .expect_err("nothing may follow the declaration");
    assert!(
        trailing.to_string().contains("Unexpected text after the architecture service"),
        "unexpected message: {trailing}"
    );
}
