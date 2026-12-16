//! Nested `block-beta` layout geometry.
//!
//! A composite occupies one cell of its parent grid and lays its children out
//! in a nested grid: the header and padding reserve vertical space, row heights
//! stretch every cell to the tallest sibling, and every nested cell stays
//! inside its container and inside the diagram viewBox.

mod common;

use common::config_for_ast;
use xmermaid_layout::types::{BlockLayout, Bounds};
use xmermaid_layout::compute_layout;
use xmermaid_parser::parse;

fn layout(source: &str) -> xmermaid_layout::types::BlockDiagramLayout {
    let ast = parse(source).expect("source should parse");
    let config = config_for_ast(&ast);
    compute_layout(&ast, &config)
        .block_diagram
        .expect("block layout should be present")
}

fn find<'a>(blocks: &'a [BlockLayout], id: &str) -> &'a BlockLayout {
    blocks
        .iter()
        .find(|block| block.id == id)
        .unwrap_or_else(|| panic!("missing block {id}"))
}

fn overlaps(a: Bounds, b: Bounds) -> bool {
    a.x + a.width > b.x + 0.01
        && b.x + b.width > a.x + 0.01
        && a.y + a.height > b.y + 0.01
        && b.y + b.height > a.y + 0.01
}

fn assert_siblings_do_not_overlap(blocks: &[BlockLayout]) {
    for (index, block) in blocks.iter().enumerate() {
        for other in &blocks[index + 1..] {
            assert!(
                !overlaps(block.bounds, other.bounds),
                "blocks {} and {} overlap: {:?} vs {:?}",
                block.id,
                other.id,
                block.bounds,
                other.bounds
            );
        }
        assert_siblings_do_not_overlap(&block.children);
    }
}

#[test]
fn flat_grid_keeps_the_existing_cell_contract() {
    let layout = layout("block-beta\n  columns 3\n  A B:2");

    assert_eq!(layout.columns, 3);
    assert_eq!(layout.blocks.len(), 2);
    let a = find(&layout.blocks, "A");
    let b = find(&layout.blocks, "B");
    assert_eq!(a.bounds.width, 132.0);
    assert_eq!(b.bounds.width, 132.0 * 2.0 + 20.0);
    assert!(a.bounds.x < b.bounds.x);
    assert!((a.bounds.y - b.bounds.y).abs() < 0.01);
    assert!(a.children.is_empty());
    assert_eq!(a.columns, 0);
}

#[test]
fn composite_children_live_inside_the_container_and_respect_the_header() {
    let layout = layout(concat!(
        "block-beta\n",
        "  columns 2\n",
        "  block:group:2\n",
        "    columns 2\n",
        "    A B\n",
        "  end\n",
        "  C"
    ));

    let group = find(&layout.blocks, "group");
    assert_eq!(group.children.len(), 2);
    assert_eq!(group.columns, 2);
    assert_eq!(group.label, "");
    let a = find(&group.children, "A");
    let b = find(&group.children, "B");
    assert!(a.bounds.y > group.bounds.y);
    assert!(a.bounds.x > group.bounds.x);
    assert!(a.bounds.x + a.bounds.width <= group.bounds.x + group.bounds.width + 0.01);
    assert!(b.bounds.x + b.bounds.width <= group.bounds.x + group.bounds.width + 0.01);
    assert!(a.bounds.y + a.bounds.height <= group.bounds.y + group.bounds.height + 0.01);
    assert!((a.bounds.y - b.bounds.y).abs() < 0.01);
    // The composite spans both root columns, so its children split the inner
    // width evenly.
    assert!((a.bounds.width - b.bounds.width).abs() < 0.01);
    assert!(a.bounds.width < 132.0);

    // The trailing leaf starts below the composite, not beside it.
    let trailing = find(&layout.blocks, "C");
    assert!(trailing.bounds.y >= group.bounds.y + group.bounds.height);
    assert_siblings_do_not_overlap(&layout.blocks);
}

#[test]
fn labeled_composite_reserves_header_space_for_real_line_breaks() {
    let nested = layout(concat!(
        "block-beta\n",
        "  block:group[\"Backend<br/>tier\"]\n",
        "    A\n",
        "  end"
    ));

    let group = find(&nested.blocks, "group");
    let headerless = layout("block-beta\n  block:group\n    A\n  end");
    let bare = find(&headerless.blocks, "group");
    assert!(group.bounds.height > bare.bounds.height);
    assert_eq!(group.label, "Backend\ntier");
    let a = find(&group.children, "A");
    assert!(a.bounds.y > group.bounds.y + 20.0);
}

#[test]
fn composite_height_grows_with_its_nested_rows_and_pushes_later_rows_down() {
    let layout = layout(concat!(
        "block-beta\n",
        "  block:group\n",
        "    columns 1\n",
        "    A\n",
        "    B\n",
        "    C\n",
        "  end\n",
        "  Tail"
    ));

    let group = find(&layout.blocks, "group");
    let tail = find(&layout.blocks, "Tail");
    assert!(group.bounds.height > 72.0);
    assert!(tail.bounds.y >= group.bounds.y + group.bounds.height + 20.0 - 0.01);
    assert_siblings_do_not_overlap(&layout.blocks);
}

#[test]
fn deep_nesting_stays_inside_parents_and_inside_the_viewbox() {
    let source = concat!(
        "block-beta\n",
        "  columns 2\n",
        "  block:outer:2\n",
        "    columns 1\n",
        "    block:inner\n",
        "      A\n",
        "    end\n",
        "    B\n",
        "  end\n",
        "  C"
    );
    let layout = layout(source);

    fn assert_contained(blocks: &[BlockLayout], parent: Bounds) {
        for block in blocks {
            assert!(block.bounds.x >= parent.x - 0.01);
            assert!(block.bounds.y >= parent.y - 0.01);
            assert!(block.bounds.x + block.bounds.width <= parent.x + parent.width + 0.01);
            assert!(block.bounds.y + block.bounds.height <= parent.y + parent.height + 0.01);
            assert_contained(&block.children, block.bounds);
        }
    }

    let outer = find(&layout.blocks, "outer");
    assert_contained(&layout.blocks, Bounds {
        x: 0.0,
        y: 0.0,
        width: 1_000_000.0,
        height: 1_000_000.0,
    });
    let inner = find(&outer.children, "inner");
    assert_eq!(inner.children[0].id, "A");
    assert_contained(&layout.blocks, Bounds {
        x: 40.0,
        y: 40.0,
        width: (layout.columns as f64 * 152.0) + 80.0,
        height: 100_000.0,
    });
}

#[test]
fn edges_reach_composite_and_nested_cell_centers() {
    let source = concat!(
        "block-beta\n",
        "  columns 2\n",
        "  block:group:2\n",
        "    columns 2\n",
        "    A B\n",
        "  end\n",
        "  C\n",
        "  group --> C\n",
        "  A --> B"
    );
    let ast = parse(source).unwrap();
    let config = config_for_ast(&ast);
    let result = compute_layout(&ast, &config);
    let layout = result.block_diagram.as_ref().unwrap();
    let group = find(&layout.blocks, "group");
    let c = find(&layout.blocks, "C");
    let a = find(&group.children, "A");
    let b = find(&group.children, "B");

    assert_eq!(result.edges.len(), 2);
    let to_c = result.edges.iter().find(|edge| edge.to == "C").unwrap();
    assert!((to_c.waypoints[0].x - group.bounds.center().x).abs() < 0.01);
    assert!((to_c.waypoints[0].y - group.bounds.center().y).abs() < 0.01);
    assert!((to_c.waypoints[1].x - c.bounds.center().x).abs() < 0.01);
    let nested = result.edges.iter().find(|edge| edge.from == "A").unwrap();
    assert!((nested.waypoints[0].x - a.bounds.center().x).abs() < 0.01);
    assert!((nested.waypoints[1].x - b.bounds.center().x).abs() < 0.01);
}

#[test]
fn anonymous_composites_lay_out_without_an_id_target() {
    let layout = layout("block-beta\n  block\n    A\n  end\n  B");
    assert_eq!(layout.blocks.len(), 2);
    assert_eq!(layout.blocks[0].id, "");
    assert_eq!(layout.blocks[0].children.len(), 1);
    assert_siblings_do_not_overlap(&layout.blocks);
}

/// Every block of the tree as `(id, bounds)`, in document order.
fn boxes(blocks: &[BlockLayout]) -> Vec<(String, Bounds)> {
    blocks
        .iter()
        .flat_map(|block| {
            std::iter::once((block.id.clone(), block.bounds)).chain(boxes(&block.children))
        })
        .collect()
}

#[test]
fn inline_composites_lay_out_like_their_multi_line_forms() {
    for (inline, multi_line) in [
        ("block-beta\nblock:g A B end\nC", "block-beta\nblock:g\nA B\nend\nC"),
        ("block-beta\nA block:g B end C", "block-beta\nA block:g\nB\nend C"),
        ("block-beta\nblock:g\nA\nend B\nC", "block-beta\nblock:g\nA\nend B\nC"),
        ("block-beta\nblock:g block:h X end Y end\nZ", "block-beta\nblock:g\nblock:h\nX\nend Y\nend\nZ"),
        ("block-beta\ncolumns auto\nA B\nC", "block-beta\nA B\nC"),
    ] {
        let expected = boxes(&layout(multi_line).blocks);
        assert_eq!(boxes(&layout(inline).blocks), expected, "{inline}");
    }
}

#[test]
fn cells_around_an_inline_composite_do_not_overlap_and_stay_inside() {
    let ast = parse("block-beta\ncolumns 3\nA block:g[\"Group\"]:2\nB\nend\nD E F\nD --> A").expect("source should parse");
    let result = compute_layout(&ast, &common::config_for_ast(&ast));
    let tree = boxes(&result.block_diagram.as_ref().unwrap().blocks);
    let ids: Vec<&str> = tree.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["A", "g", "B", "D", "E", "F"]);

    for (index, (id, bounds)) in tree.iter().enumerate() {
        assert!(bounds.x >= 0.0 && bounds.y >= 0.0, "{id}: {bounds:?}");
        assert!(
            bounds.x + bounds.width <= result.dimensions.width,
            "{id} runs past the right edge: {bounds:?} of {:?}",
            result.dimensions
        );
        assert!(
            bounds.y + bounds.height <= result.dimensions.height,
            "{id} runs past the bottom edge: {bounds:?} of {:?}",
            result.dimensions
        );
        // Only a composite contains another block: B sits inside g.
        for (other, other_bounds) in tree.iter().take(index) {
            let nested = other == "g" && id == "B";
            assert!(nested || !overlaps(*bounds, *other_bounds), "{id} overlaps {other}");
        }
    }
    // The composite spans two of the three columns, so A and the composite
    // fill the first row and B lives inside the composite.
    let (_, a) = &tree[0];
    let (_, group) = &tree[1];
    let (_, b) = &tree[2];
    assert!(group.width > a.width * 1.9);
    assert!(b.x > group.x && b.x + b.width < group.x + group.width);
}

#[test]
fn nested_cells_keep_a_minimum_width_and_the_grid_makes_room() {
    // Three cells in a composite that occupies one column cannot fit the
    // default cell: every cell of the grid widens so that none of the nested
    // ones is narrower than the nested minimum, and the frame holds them.
    let three = layout("block-beta\nblock:g\nA B C\nend\nD");
    let group = find(&three.blocks, "g");
    let d = find(&three.blocks, "D");
    assert!((d.bounds.width - group.bounds.width).abs() < 0.01);
    assert!(d.bounds.width > 132.0);
    for child in &group.children {
        assert!(child.bounds.width >= 44.0 - 0.01, "{}: {:?}", child.id, child.bounds);
        assert!(child.bounds.x >= group.bounds.x);
        assert!(child.bounds.x + child.bounds.width <= group.bounds.x + group.bounds.width + 0.01);
    }

    // A composite nested in a one-column composite takes the room its own
    // child needs: it stays inside its parent, beside its siblings, and its
    // child stays inside it.
    let deep = layout("block-beta\nblock:h\nX\nblock:i\nY\nend\nZ\nend");
    let h = find(&deep.blocks, "h");
    let i = find(&h.children, "i");
    let y = find(&i.children, "Y");
    assert!(i.bounds.x + i.bounds.width <= h.bounds.x + h.bounds.width + 0.01);
    assert!(y.bounds.x >= i.bounds.x);
    assert!(y.bounds.x + y.bounds.width <= i.bounds.x + i.bounds.width + 0.01);
    assert_siblings_do_not_overlap(&deep.blocks);

    // Two cells in one column still fill the default cell exactly.
    let two = layout("block-beta\nblock:g\nA B\nend\nC");
    assert!((find(&two.blocks, "C").bounds.width - 132.0).abs() < 1e-9);
    assert!((find(&find(&two.blocks, "g").children, "A").bounds.width - 44.0).abs() < 1e-9);
}

// A valid plain rectangle keeps its full default-size caption inside the cell.
#[test]
fn long_plain_captions_fit_inside_nested_cells_without_touching_edges() {
    let source = concat!(
        "block\n",
        "  columns 3\n",
        "  In[\"Submit long intake request\"]\n",
        "  block:west:2\n",
        "    columns 2\n",
        "    Review[\"Review purchase order\"] Route[\"Route to dispatch\"]\n",
        "    Review --> Route\n",
        "  end\n",
        "  Store[\"Store receipt\"]\n",
        "  In --> Review\n",
        "  Route --> Store\n"
    );
    let ast = parse(source).expect("valid nested Block source");
    let result = compute_layout(&ast, &config_for_ast(&ast));
    let grid = result.block_diagram.as_ref().expect("Block grid");
    let input = find(&grid.blocks, "In");
    let west = find(&grid.blocks, "west");
    let review = find(&west.children, "Review");
    let route = find(&west.children, "Route");

    // Default Live monospace text measured in Chromium; require 12px
    // inset each side before letting text compete with the edge gutter.
    for (block, rendered) in [(input, 184.30), (review, 148.86), (route, 120.50)] {
        assert!(
            block.bounds.width >= rendered + 24.0,
            "{}: grid width {} cannot contain {}px of text plus inset",
            block.id, block.bounds.width, rendered
        );
    }
    assert_siblings_do_not_overlap(&grid.blocks);
    assert!(review.bounds.x > west.bounds.x);
    assert!(route.bounds.right() < west.bounds.right());
    let actual: Vec<_> = result.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect();
    assert_eq!(actual, [("Review", "Route"), ("In", "Review"), ("Route", "Store")]);
}
