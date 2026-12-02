//! architecture-beta align hints and junctions inside groups.
//!
//! Mermaid's architecture grammar accepts 'align row|column <ids...>' (members
//! may be declared later) and lets a junction live in a group with
//! 'junction <id> in <group>'. Both are parsed here; the alignment hint is
//! recorded for consumers because the delegated layout cannot enforce it.

use xmermaid_parser::{parse, DiagramAst};

fn architecture(source: &str) -> xmermaid_parser::ArchitectureAst {
    match parse(source).expect("source should parse") {
        DiagramAst::Architecture(ast) => ast,
        other => panic!("expected architecture, got {other:?}"),
    }
}

#[test]
fn parses_row_and_column_alignments_with_their_members() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  service a(server)[A]\n",
        "  service b(server)[B]\n",
        "  service c(server)[C]\n",
        "  align row a b\n",
        "  align column c"
    ));

    assert_eq!(ast.alignments.len(), 2);
    assert_eq!(ast.alignments[0].direction, xmermaid_parser::ArchitectureAlignmentDirection::Row);
    assert_eq!(ast.alignments[0].members, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(ast.alignments[1].direction, xmermaid_parser::ArchitectureAlignmentDirection::Column);
    assert_eq!(ast.alignments[1].members, vec!["c".to_string()]);
}

#[test]
fn alignment_members_may_be_declared_after_the_hint() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  align row a b\n",
        "  service a(server)[A]\n",
        "  service b(server)[B]"
    ));

    assert_eq!(ast.alignments[0].members, vec!["a".to_string(), "b".to_string()]);
}

#[test]
fn alignment_accepts_groups_and_junctions_as_members() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  junction j in g\n",
        "  service a(server)[A] in g\n",
        "  align row g j a"
    ));

    assert_eq!(ast.alignments[0].members, vec!["g".to_string(), "j".to_string(), "a".to_string()]);
}

#[test]
fn empty_alignment_member_lists_are_kept_as_empty_hints() {
    let ast = architecture("architecture-beta\n  service a(server)[A]\n  align row");
    assert_eq!(ast.alignments.len(), 1);
    assert!(ast.alignments[0].members.is_empty());
}

#[test]
fn rejects_alignments_with_unknown_directions_or_members() {
    for source in [
        "architecture-beta\n  service a(server)[A]\n  align diagonal a",
        "architecture-beta\n  service a(server)[A]\n  align row missing",
        "architecture-beta\n  service a(server)[A]\n  align row a-",
        "architecture-beta\n  service a(server)[A]\n  align",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}

#[test]
fn parses_junctions_inside_groups() {
    let ast = architecture(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  junction j in g\n",
        "  service a(server)[A] in g\n",
        "  a:R -- L:j"
    ));

    assert_eq!(ast.junctions.len(), 1);
    assert_eq!(ast.junctions[0].id, "j");
    assert_eq!(ast.junctions[0].group.as_deref(), Some("g"));
    assert_eq!(ast.relationships.len(), 1);
}

#[test]
fn junctions_outside_groups_keep_no_group() {
    let ast = architecture("architecture-beta\n  junction j\n  service a(server)[A]\n  a:R -- L:j");
    assert_eq!(ast.junctions[0].group, None);
}

#[test]
fn rejects_junctions_whose_parent_is_undeclared_or_not_a_group() {
    for source in [
        "architecture-beta\n  junction j in missing\n  service a(server)[A]",
        // A service id is not a group: 'in' must name a group.
        "architecture-beta\n  service a(server)[A]\n  junction j in a",
        "architecture-beta\n  group g(cloud)[G]\n  junction j in g\n  junction j in g",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}
