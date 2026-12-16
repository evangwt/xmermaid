//! `block-beta` nested (composite) block parsing.
//!
//! Mermaid composites are `block:id ... end` containers that occupy one cell
//! (optionally spanning columns) in their parent grid and carry their own
//! `columns` declaration for the nested document. Anonymous `block ... end`
//! containers parse too, and are never relationship targets.
//!
//! Mermaid's grammar separates statements by whitespace or a newline alike, so
//! a composite may open and close anywhere on a line (`block:g A B end`). The
//! subset keeps one source line as one grid row: a composite takes the slot
//! where it opened, and what follows its `end` on the closing line continues
//! that row.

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
        "block-beta\n  block:g:1x\n    A\n  end",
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

/// `id` → `(row, column, span, children)` for every block of the grid.
fn outline(blocks: &[xmermaid_parser::ast::Block]) -> Vec<(String, usize, usize, usize, Vec<String>)> {
    blocks
        .iter()
        .map(|block| {
            (
                block.id.clone(),
                block.row,
                block.column,
                block.span,
                block.children.iter().map(|child| child.id.clone()).collect(),
            )
        })
        .collect()
}

#[test]
fn an_inline_composite_is_the_same_grid_as_the_multi_line_one() {
    let multi_line = block("block-beta\n  block:g\n    A B\n  end");
    for source in [
        "block-beta\nblock:g A B end",
        "block-beta\nblock:g A\nB end",
        "block-beta\nblock:g\nA B end",
    ] {
        let ast = block(source);
        assert_eq!(outline(&ast.blocks), outline(&multi_line.blocks), "{source}");
        assert_eq!(ast.columns, 1, "{source}");
    }

    let inline = block("block-beta\nblock:g A B end");
    let group = &inline.blocks[0];
    assert_eq!((group.row, group.column, group.span), (0, 0, 1));
    assert_eq!(group.columns, 2);
    assert_eq!((group.children[0].row, group.children[0].column), (0, 0));
    assert_eq!((group.children[1].row, group.children[1].column), (0, 1));
}

#[test]
fn cells_share_a_row_with_an_inline_composite() {
    // Before and after the composite, on the line where it opened.
    let ast = block("block-beta\nA block:g B end C");
    assert_eq!(outline(&ast.blocks), vec![
        ("A".to_string(), 0, 0, 1, vec![]),
        ("g".to_string(), 0, 1, 1, vec!["B".to_string()]),
        ("C".to_string(), 0, 2, 1, vec![]),
    ]);
    assert_eq!(ast.columns, 3);

    // The body on its own lines: the composite keeps the row of its header.
    let ast = block("block-beta\nA block:g[\"Group\"]:2\nB\nend\nC");
    assert_eq!(outline(&ast.blocks), vec![
        ("A".to_string(), 0, 0, 1, vec![]),
        ("g".to_string(), 0, 1, 2, vec!["B".to_string()]),
        ("C".to_string(), 1, 0, 1, vec![]),
    ]);
    assert_eq!(ast.columns, 3);

    // What follows `end` on the closing line joins the composite's row.
    let ast = block("block-beta\nblock:g\nA\nend B\nC");
    assert_eq!(outline(&ast.blocks), vec![
        ("g".to_string(), 0, 0, 1, vec!["A".to_string()]),
        ("B".to_string(), 0, 1, 1, vec![]),
        ("C".to_string(), 1, 0, 1, vec![]),
    ]);
}

#[test]
fn inline_composites_nest() {
    let ast = block("block-beta\nblock:g block:h X end Y end\nZ");

    assert_eq!(outline(&ast.blocks), vec![
        ("g".to_string(), 0, 0, 1, vec!["h".to_string(), "Y".to_string()]),
        ("Z".to_string(), 1, 0, 1, vec![]),
    ]);
    let inner = &ast.blocks[0].children[0];
    assert_eq!((inner.id.as_str(), inner.column, inner.span), ("h", 0, 1));
    assert_eq!(inner.children[0].id, "X");

    // Both closers on one line.
    let ast = block("block-beta\nblock:g\nblock:h A\nend end\nB");
    assert_eq!(outline(&ast.blocks), vec![
        ("g".to_string(), 0, 0, 1, vec!["h".to_string()]),
        ("B".to_string(), 1, 0, 1, vec![]),
    ]);
}

#[test]
fn relationships_run_inside_and_between_inline_statements() {
    let ast = block("block-beta\nblock:g A B A --> B end\nA --> B");
    assert_eq!(ast.relationships.len(), 2);
    assert_eq!((ast.relationships[0].from.as_str(), ast.relationships[0].to.as_str()), ("A", "B"));
    assert!(ast.relationships[0].arrow_at_target);

    // A relationship takes three words and no slot of its own; the cell
    // after it is separate and opens the next row.
    let ast = block("block-beta\nA B\nA --> B C");
    assert_eq!(outline(&ast.blocks), vec![
        ("A".to_string(), 0, 0, 1, vec![]),
        ("B".to_string(), 0, 1, 1, vec![]),
        ("C".to_string(), 1, 0, 1, vec![]),
    ]);
    assert_eq!(ast.relationships.len(), 1);
}

#[test]
fn columns_auto_is_the_omitted_declaration() {
    let auto = block("block-beta\ncolumns auto\nA B\nC");
    let omitted = block("block-beta\nA B\nC");
    assert_eq!(outline(&auto.blocks), outline(&omitted.blocks));
    assert_eq!(auto.columns, omitted.columns);

    // A width may share its line with the first row.
    let ast = block("block-beta\ncolumns 3 A B\nC");
    assert_eq!(ast.columns, 3);
    assert_eq!(outline(&ast.blocks), vec![
        ("A".to_string(), 0, 0, 1, vec![]),
        ("B".to_string(), 0, 1, 1, vec![]),
        ("C".to_string(), 1, 0, 1, vec![]),
    ]);
}

#[test]
fn rejects_inline_forms_that_break_the_grid() {
    for source in [
        // `end` needs an open composite, wherever it stands.
        "block-beta\nA end",
        "block-beta\nblock:g A end end",
        // A composite that never closes, or closes with nothing inside.
        "block-beta\nblock:g A",
        "block-beta\nA block:g B",
        "block-beta\nblock:g end\nA",
        // A composite header is one word.
        "block-beta\nblock:\nA end",
        "block-beta\nblock:g[Label] A end",
        // A width comes before the blocks, once.
        "block-beta\nA columns 3",
        "block-beta\ncolumns 2 columns 3\nA",
        "block-beta\ncolumns 0\nA",
        // A row still has to fit the declared width.
        "block-beta\nblock:g columns 2 A B C end",
        // Relationships name declared blocks and do not chain.
        "block-beta\nblock:g A B A --> B --> C end",
        "block-beta\nA B\nA --> missing",
    ] {
        assert!(parse(source).is_err(), "expected a parse error for {source}");
    }
}

#[test]
fn canonical_block_flows_by_width_not_source_lines() {
    let grid = block("block\ncolumns 3\na b:2 c:2\nd e f\ng");
    assert_eq!(grid.columns, 3);
    let positions: Vec<_> = grid.blocks.iter().map(|b| (b.row, b.column, b.span)).collect();
    assert_eq!(positions, vec![(0,0,1),(0,1,2),(1,0,2),(1,2,1),(2,0,1),(2,1,1),(2,2,1)]);
    let auto = block("block\nA\nB\nspace:2\nC");
    assert_eq!(auto.columns, 5);
    assert_eq!((auto.blocks[2].row, auto.blocks[2].column), (0,4));
    assert!(parse("block\ncolumns 2\nA:3").is_err());
    assert!(parse("block\ncolumns 2\nA space:3 B").is_err());
    assert!(parse("block-beta\ncolumns 2\nA B C").is_err());
    assert_eq!(block("block-beta\nA\nB").blocks[1].row, 1);
}

#[test]
fn canonical_block_wraps_each_composite_in_its_own_grid() {
    let outer = block("block\ncolumns 3\nA:3\nblock:top:2\ncolumns 2\nB C D E\nend\nF\nG:3");
    let group = &outer.blocks[1];
    assert_eq!((group.row, group.column, group.span), (1,0,2));
    assert_eq!((group.children[3].row, group.children[3].column), (1,1));
    assert_eq!((outer.blocks[2].row, outer.blocks[2].column), (1,2));
    assert_eq!((outer.blocks[3].row, outer.blocks[3].column), (2,0));
    assert!(parse("block\ncolumns 1\nblock:tooWide:2 H end").is_err());
}

#[test]
fn block_caption_punctuation_is_not_a_span_or_relationship() {
    let grid = block("block\nA[\"A: I am a wide one\"] B[\"B: wait -- retry\"]:2\nA --> B");
    assert_eq!(grid.blocks[0].label.as_str(), "A: I am a wide one");
    assert_eq!(grid.blocks[1].label.as_str(), "B: wait -- retry");
    assert_eq!(grid.blocks[1].span, 2);
    assert_eq!(grid.relationships.len(), 1);
    assert!(parse("block\nA[\"A: label\"]:0").is_err());
    assert!(parse("block\nA[\"A: label\"]:-2").is_err());
}

#[test]
fn canonical_caption_delimiters_survive_nested_grids_spans_and_links() {
    use xmermaid_parser::ast::NodeShape::*;
    let ast = block(r#"block
        columns 2
        block:group:2
          columns 2
          r("Start -- sync") s(["Continue"])
          sub[["Worker: 2"]] db[("DB")]
          c(("A [tag]")) dc((("Done")))
          d{"Valid?"} h{{"Stage"}}:2
        end
        d --> dc
    "#);
    let cells = &ast.blocks[0].children;
    assert_eq!(cells.len(), 8);
    for (cell, shape) in cells.iter().zip([
        Rounded, Stadium, Subroutine, Cylinder, Circle, DoubleCircle, Diamond, Hexagon,
    ]) {
        assert_eq!(cell.shape, Some(shape));
    }
    assert_eq!(cells[0].label.as_str(), "Start -- sync");
    assert_eq!(cells[2].label.as_str(), "Worker: 2");
    assert_eq!(cells[4].label.as_str(), "A [tag]");
    assert_eq!((cells[7].row, cells[7].column, cells[7].span), (4, 0, 2));
    assert_eq!(ast.relationships.len(), 1);
    assert_eq!(ast.relationships[0].from, "d");
    assert_eq!(ast.relationships[0].to, "dc");
    assert!(ast.relationships[0].arrow_at_target);
}

#[test]
fn canonical_block_carries_quoted_text_on_its_declared_arrow() {
    let ast = block(concat!(
        "block\ncolumns 3\nA space B\n",
        "A-- \"退回后核对原单\" -->B\n",
        "B -- \"反向：文本里的 --> 不是箭头\" --> A\n",
        "A--\"退回后核对原单\"-->B\n",
        "A --> B",
    ));
    let edges = serde_json::to_value(&ast.relationships).unwrap();
    assert_eq!(edges, serde_json::json!([
        {"from":"A","to":"B","arrow_at_target":true,"label":"退回后核对原单"},
        {"from":"B","to":"A","arrow_at_target":true,"label":"反向：文本里的 --> 不是箭头"},
        {"from":"A","to":"B","arrow_at_target":true,"label":"退回后核对原单"},
        {"from":"A","to":"B","arrow_at_target":true},
    ]));
}

#[test]
fn canonical_block_rejects_bad_or_undeclared_labeled_edges() {
    for source in [
        "block\nA B\nA -- \"未关闭 -->B",
        "block\nA B\nA -- \"\" -->B",
        "block\nA B\nA -- \"只有空格之外才是标签\" -- B",
        "block\nA B\nA -- \"误目标\" -->C",
        "block\nA B\nA -- \"链式\" -->B --> A",
        "block-beta\nA B\nA-- \"无需改变旧语法\" -->B",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}
