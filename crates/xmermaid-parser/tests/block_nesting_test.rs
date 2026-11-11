//! `block-beta` nested (composite) block parsing.
//!
//! Mermaid composites are `block:id ... end` containers that occupy one cell
//! (optionally spanning columns) in their parent grid and carry their own
//! `columns` declaration for the nested document. Anonymous `block ... end`
//! containers parse too, and are never relationship targets.

use xmermaid_parser::{parse, DiagramAst};

fn block(source: &str) -> xmermaid_parser::BlockAst {
    match parse(source).expect("source should parse") {
        DiagramAst::Block(ast) => ast,
        other => panic!("expected block, got {other:?}"),
    }
}

#[test]
fn parses_named_composite_with_nested_columns_and_span() {
    let ast = block(
        "block-beta\n  columns 2\n  block:group:2\n    columns 2\n    A B\n  end\n  C",
    );

    assert_eq!(ast.columns, 2);
    assert_eq!(ast.blocks.len(), 2);

    let group = &ast.blocks[0];
    assert_eq!(group.id, "group");
    assert_eq!(group.span, 2);
    assert_eq!(group.row, 0);
    assert_eq!(group.column, 0);
    assert_eq!(group.columns, 2);
    assert_eq!(group.children.len(), 2);
    assert_eq!(group.children[0].id, "A");
    assert_eq!(group.children[1].column, 1);

    let leaf = &ast.blocks[1];
    assert_eq!(leaf.id, "C");
    assert_eq!(leaf.row, 1);
    assert!(leaf.children.is_empty());
    assert_eq!(leaf.columns, 0);
}

#[test]
fn parses_composite_label_before_span_and_sanitizes_its_breaks() {
    let ast = block(
        "block-beta\n  block:backend[\"Backend<br/>tier\"]:2\n    A\n  end",
    );

    let backend = &ast.blocks[0];
    assert_eq!(backend.id, "backend");
    assert_eq!(backend.span, 2);
    assert_eq!(backend.label, "Backend\ntier");
    assert_eq!(backend.children.len(), 1);
}

#[test]
fn parses_anonymous_composites_without_relationship_targets() {
    let ast = block("block-beta\n  block\n    D\n  end\n  A[\"Wide\"]");

    assert_eq!(ast.blocks.len(), 2);
    assert_eq!(ast.blocks[0].id, "");
    assert_eq!(ast.blocks[0].label, "");
    assert_eq!(ast.blocks[0].children.len(), 1);
    assert_eq!(ast.blocks[0].children[0].id, "D");
    assert_eq!(ast.blocks[1].id, "A");
}

#[test]
fn supports_deep_nesting_and_cross_level_relationships() {
    let ast = block(concat!(
        "block-beta\n",
        "  columns 2\n",
        "  block:outer:2\n",
        "    columns 1\n",
        "    block:inner\n",
        "      A\n",
        "    end\n",
        "    B\n",
        "  end\n",
        "  C\n",
        "  A --> C\n",
        "  outer --> C",
    ));

    let outer = &ast.blocks[0];
    assert_eq!(outer.id, "outer");
    assert_eq!(outer.children.len(), 2);
    let inner = &outer.children[0];
    assert_eq!(inner.id, "inner");
    assert_eq!(inner.children[0].id, "A");
    assert_eq!(ast.relationships.len(), 2);
    assert_eq!(ast.relationships[0].from, "A");
    assert!(ast.relationships[1].arrow_at_target);
}

#[test]
fn infers_the_grid_width_from_the_widest_row_when_columns_are_omitted() {
    let ast = block("block-beta\n  A B\n  C");

    assert_eq!(ast.columns, 2);
    assert_eq!(ast.blocks[0].column, 0);
    assert_eq!(ast.blocks[1].column, 1);
    assert_eq!(ast.blocks[2].row, 1);
}

#[test]
fn accepts_columns_inside_a_composite_only_before_its_children() {
    let ast = block("block-beta\n  block:g\n    columns 2\n    A B\n  end");
    assert_eq!(ast.blocks[0].columns, 2);

    assert!(parse("block-beta\n  block:g\n    A\n    columns 2\n  end").is_err());
}

#[test]
fn rejects_unbalanced_or_empty_composites() {
    assert!(parse("block-beta").is_err());
    assert!(parse("block-beta\n  columns 2").is_err());
    assert!(parse("block-beta\n  block:g\n    A").is_err());
    assert!(parse("block-beta\n  A\n  end").is_err());
    assert!(parse("block-beta\n  block:g\n  end").is_err());
    assert!(parse("block-beta\n  block:g\n    space\n  end").is_err());
}

#[test]
fn rejects_duplicate_ids_across_nesting_levels() {
    assert!(parse("block-beta\n  block:g\n    A\n  end\n  A").is_err());
    assert!(parse("block-beta\n  block:g\n    block:g\n      A\n    end\n  end").is_err());
}

#[test]
fn rejects_relationships_to_undeclared_nested_ids() {
    assert!(parse("block-beta\n  block:g\n    A\n  end\n  B --> missing").is_err());
    assert!(parse("block-beta\n  block:g\n    A\n  end\n  missing --> g").is_err());
}

#[test]
fn rejects_malformed_composite_headers() {
    for source in [
        "block-beta\n  block:\n    A\n  end",
        "block-beta\n  block:g:0\n    A\n  end",
        "block-beta\n  block:g[Label]\n    A\n  end",
        "block-beta\n  block:g[\"Label\"]junk\n    A\n  end",
        "block-beta\n  block:g extra\n    A\n  end",
        "block-beta\n  block:9g\n    A\n  end",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}

#[test]
fn rejects_rows_wider_than_a_declared_nested_grid() {
    assert!(parse("block-beta\n  block:g\n    columns 1\n    A B\n  end").is_err());
    assert!(parse("block-beta\n  columns 1\n  block:g:2\n    A\n  end").is_err());
}
