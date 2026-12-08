//! Architecture icons and nested groups in the delegated flowchart layout.
//!
//! An icon tile is layout-owned geometry: the node grows to hold it, the tile
//! rect travels with the node through every translation, and the caption is
//! centered in the room left under the tile. The numbers asserted here are the
//! layout–renderer contract; `tests/architecture-real-wasm.test.ts` checks the
//! renderer against the same values through the packaged WASM.

mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_layout::types::{Bounds, EdgeStyle, LayoutIcon, LayoutNode, LayoutResult, NodeShape};
use xmermaid_parser::parse;

/// Tile side, the gap under it, and the vertical label padding (10 + 10).
const TILE: f64 = 28.0;
const GAP: f64 = 10.0;
const PAD: f64 = 10.0;
/// One caption line is 14 tall; a node without an icon defaults to 40.
const CAPTION: f64 = 14.0;

fn layout(source: &str) -> LayoutResult {
    let ast = parse(source).expect("source should parse");
    compute_layout(&ast, &config_for_ast(&ast))
}

fn node<'a>(result: &'a LayoutResult, id: &str) -> &'a LayoutNode {
    result
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn icon(node: &LayoutNode) -> &LayoutIcon {
    node.icon.as_ref().unwrap_or_else(|| panic!("node {} has no icon", node.id))
}

fn bounds(item: &LayoutIcon) -> Bounds {
    match item {
        LayoutIcon::Glyph { bounds, .. } | LayoutIcon::Text { bounds, .. } => *bounds,
    }
}

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-6
}

fn contains(outer: Bounds, inner: Bounds) -> bool {
    inner.x >= outer.x - 1e-6
        && inner.y >= outer.y - 1e-6
        && inner.x + inner.width <= outer.x + outer.width + 1e-6
        && inner.y + inner.height <= outer.y + outer.height + 1e-6
}

/// Where the tile must start inside the node: under the label padding and,
/// for a cylinder, under the lid (18% of the node height).
fn expected_tile_top(node: &LayoutNode) -> f64 {
    let lid = if node.shape == NodeShape::Cylinder { node.bounds.height * 0.18 } else { 0.0 };
    node.bounds.y + lid + PAD
}

fn assert_tile_centered_in(node: &LayoutNode) -> Bounds {
    let tile = bounds(icon(node));
    let node_bounds = node.bounds;
    assert!(contains(node_bounds, tile), "{:?} is outside {:?}", tile, node_bounds);
    assert!(
        close(tile.x + tile.width / 2.0, node.center.x),
        "tile is not centered: {:?} in {:?}",
        tile,
        node_bounds
    );
    assert!(
        close(tile.y, expected_tile_top(node)),
        "tile does not start under the padding: {:?} in {:?}",
        tile,
        node_bounds
    );
    // The caption is centered between the tile and the node edge, which is
    // where the renderer paints it.
    let caption_lines = node.label_lines.iter().filter(|line| !line.is_empty()).count();
    if caption_lines > 0 {
        let text_height = CAPTION + (caption_lines - 1) as f64 * 18.0;
        let caption_center = (tile.y + tile.height + node_bounds.y + node_bounds.height) / 2.0;
        assert!(
            close(caption_center, tile.y + tile.height + GAP + text_height / 2.0),
            "caption is not centered under the tile: {:?} ({caption_lines} lines)",
            tile
        );
    }
    tile
}

#[test]
fn an_icon_adds_a_tile_over_the_caption() {
    let result = layout("architecture-beta\n  service api(server)[API]");
    let api = node(&result, "api");

    let tile = assert_tile_centered_in(api);
    assert!(close(tile.width, TILE) && close(tile.height, TILE), "{tile:?}");
    assert!(close(api.bounds.height, PAD + TILE + GAP + CAPTION + PAD), "{:?}", api.bounds);
    // The node never shrinks below the default width for a short caption.
    assert!(close(api.bounds.width, 120.0), "{:?}", api.bounds);
    assert!(matches!(icon(api), LayoutIcon::Glyph { name, .. } if name == "server"));
    assert!(result.subgraph_boxes.is_empty());
}

#[test]
fn an_untitled_service_draws_the_tile_alone() {
    let result = layout("architecture-beta\n  service db(server)\n  service api(server)[API]\n  db:R --> L:api");
    let db = node(&result, "db");

    let tile = assert_tile_centered_in(db);
    assert!(close(tile.width, TILE) && close(tile.height, TILE), "{tile:?}");
    // No caption line: the tile plus the label padding is the whole node.
    assert!(close(db.bounds.height, PAD + TILE + PAD), "{:?}", db.bounds);
    assert!(db.label.is_empty());
    assert_eq!(result.edges.len(), 1);
}

#[test]
fn a_cylinder_keeps_its_tile_below_the_lid() {
    let result = layout("architecture-beta\n  service db(database)[DB]\n  service disk(disk)");
    let db = node(&result, "db");

    assert_eq!(db.shape, NodeShape::Cylinder);
    let tile = assert_tile_centered_in(db);
    assert!(close(tile.width, TILE) && close(tile.height, TILE), "{tile:?}");
    // The lid is 18% of the node height, so the content column needs that
    // room on top of what a rounded node holds.
    assert!(
        close(db.bounds.height, (PAD + TILE + GAP + CAPTION + PAD) / 0.82),
        "{:?}",
        db.bounds
    );

    let disk = node(&result, "disk");
    assert_eq!(disk.shape, NodeShape::Cylinder);
    assert_tile_centered_in(disk);
    assert!(close(disk.bounds.height, (PAD + TILE + PAD) / 0.82), "{:?}", disk.bounds);
}

#[test]
fn multi_line_captions_stack_under_the_tile() {
    let result = layout("architecture-beta\n  service api(server)[API<br/>Gateway]");
    let api = node(&result, "api");

    assert_tile_centered_in(api);
    assert_eq!(api.label_lines, ["API", "Gateway"]);
    // The second line adds one 18px line height.
    assert!(
        close(api.bounds.height, PAD + TILE + GAP + CAPTION + 18.0 + PAD),
        "{:?}",
        api.bounds
    );
}

#[test]
fn text_icons_size_their_tile_to_the_text_within_a_bound() {
    let short = layout("architecture-beta\n  service a \"DB\"[A]");
    let short_tile = bounds(icon(node(&short, "a")));
    assert!(matches!(icon(node(&short, "a")), LayoutIcon::Text { text, .. } if text == "DB"));
    assert!(short_tile.width >= TILE && short_tile.width < 96.0, "{short_tile:?}");
    assert!(close(short_tile.height, TILE), "{short_tile:?}");

    let long = layout("architecture-beta\n  service a \"a very long icon text value\"[A]");
    let node = node(&long, "a");
    let LayoutIcon::Text { text, bounds } = icon(node) else {
        panic!("a text icon");
    };
    // The cut is visible: what the tile paints is a prefix plus an ellipsis.
    assert!(text.ends_with('…'), "{text}");
    assert!(text.starts_with("a very long"), "{text}");
    assert!(text.chars().count() < "a very long icon text value".chars().count(), "{text}");
    assert!(bounds.width <= 96.0 + 1e-6 && bounds.width > TILE, "{bounds:?}");
    // The node is wide enough for the widest tile.
    assert!(contains(node.bounds, *bounds), "{bounds:?} in {:?}", node.bounds);
}

#[test]
fn a_line_break_inside_icon_text_counts_as_one_space() {
    let result = layout("architecture-beta\n  service a \"data<br/>base\"[A]");
    let LayoutIcon::Text { text, bounds } = icon(node(&result, "a")) else {
        panic!("a text icon");
    };

    assert_eq!(text, "data\nbase");
    // Nine characters on one line: narrower than the longest tile.
    assert!(bounds.width > TILE && bounds.width < 96.0, "{bounds:?}");
}

#[test]
fn nested_groups_nest_their_boxes_outer_first() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  group outer(cloud)[Outer]\n",
        "  group inner(server)[Inner] in outer\n",
        "  service a(server)[A] in inner\n",
        "  service b(server)[B] in outer\n",
        "  a:R --> L:b"
    ));

    let ids: Vec<&str> = result.subgraph_boxes.iter().map(|box_item| box_item.id.as_str()).collect();
    assert_eq!(ids, ["outer", "inner"], "the parent must be drawn before its child");
    let outer = &result.subgraph_boxes[0];
    let inner = &result.subgraph_boxes[1];
    assert_eq!(outer.label, "Outer");
    assert_eq!(inner.label, "Inner");
    assert!(contains(outer.bounds, inner.bounds), "{:?} {:?}", outer.bounds, inner.bounds);
    // The outer title strip stays clear of the inner box.
    assert!(
        inner.bounds.y >= outer.bounds.y + 32.0 - 1e-6,
        "inner box {:?} overlaps the outer title strip {:?}",
        inner.bounds,
        outer.bounds
    );
    assert!(contains(inner.bounds, node(&result, "a").bounds));
    assert!(contains(outer.bounds, node(&result, "b").bounds));
    assert!(!contains(inner.bounds, node(&result, "b").bounds));
    // Every node stays inside the diagram.
    let dimensions = result.dimensions;
    for node in &result.nodes {
        assert!(node.bounds.x >= 0.0 && node.bounds.y >= 0.0, "{:?}", node.bounds);
        assert!(node.bounds.x + node.bounds.width <= dimensions.width + 1e-6);
        assert!(node.bounds.y + node.bounds.height <= dimensions.height + 1e-6);
    }
    for box_item in &result.subgraph_boxes {
        assert!(contains(
            Bounds { x: 0.0, y: 0.0, width: dimensions.width, height: dimensions.height },
            box_item.bounds
        ), "{:?} is outside the diagram {:?}", box_item.bounds, dimensions);
    }
}

#[test]
fn icon_tiles_follow_their_nodes_through_layout_translation() {
    // A group forces the container shift, which moves every node after its
    // icon was placed.
    let result = layout(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  service a(server)[A] in g\n",
        "  service b(server)[B]\n",
        "  a:R --> L:b"
    ));

    for id in ["a", "b"] {
        let tile = assert_tile_centered_in(node(&result, id));
        assert!(close(tile.width, TILE) && close(tile.height, TILE));
    }
}

#[test]
fn an_empty_group_is_laid_out_as_a_dashed_node() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  group ext(cloud)[External]\n",
        "  service a(server)[A]\n",
        "  a:R --> L:ext"
    ));

    let ext = node(&result, "ext");
    assert_eq!(ext.label, "External");
    assert_eq!(ext.shape, NodeShape::Rectangle);
    assert_eq!(ext.style.as_ref().and_then(|style| style.stroke_dasharray.as_deref()), Some("6,4"));
    assert!(matches!(icon(ext), LayoutIcon::Glyph { name, .. } if name == "cloud"));
    assert_tile_centered_in(ext);
    // The relationship is routed to it instead of being dropped.
    assert_eq!(result.edges.len(), 1);
    assert_eq!((result.edges[0].from.as_str(), result.edges[0].to.as_str()), ("a", "ext"));
    assert!(result.subgraph_boxes.is_empty());
}

#[test]
fn an_empty_group_stays_a_member_of_its_parent() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  group outer(cloud)[Outer]\n",
        "  group inner(cloud)[Inner] in outer\n",
        "  service a(server)[A] in outer\n",
        "  a:R --> L:inner"
    ));

    let ids: Vec<&str> = result.subgraph_boxes.iter().map(|box_item| box_item.id.as_str()).collect();
    assert_eq!(ids, ["outer"], "only the group with content is a container");
    assert!(contains(result.subgraph_boxes[0].bounds, node(&result, "inner").bounds));
    assert_eq!(result.edges.len(), 1);
}

#[test]
fn group_icons_sit_at_the_start_of_the_title_strip() {
    let result = layout("architecture-beta\n  group g(cloud)[G]\n  service a(server)[A] in g");

    let box_item = &result.subgraph_boxes[0];
    let LayoutIcon::Glyph { name, bounds } = box_item.icon.as_ref().expect("group icon") else {
        panic!("a group icon is a glyph");
    };
    assert_eq!(name, "cloud");
    assert!(close(bounds.x, box_item.bounds.x + 8.0), "{bounds:?}");
    assert!(close(bounds.y, box_item.bounds.y + 8.0), "{bounds:?}");
    assert!(close(bounds.width, 16.0) && close(bounds.height, 16.0), "{bounds:?}");
    assert!(contains(box_item.bounds, *bounds));
    // The strip is 32 tall: the icon ends above the first member.
    assert!(bounds.y + bounds.height <= box_item.bounds.y + 32.0);
}

#[test]
fn a_service_without_an_icon_is_a_plain_labeled_node() {
    let result = layout("architecture-beta\n  service a[Just a title]\n  service b\n  a:R --> L:b");

    let a = node(&result, "a");
    assert!(a.icon.is_none());
    assert_eq!(a.label, "Just a title");
    assert_eq!(a.label_lines, ["Just a title"]);
    // No tile to hold: the default node height.
    assert!(close(a.bounds.height, 40.0), "{:?}", a.bounds);

    let b = node(&result, "b");
    assert!(b.icon.is_none());
    // With no icon and no title there is nothing to show: the id is the
    // caption, as for any other unlabeled node.
    assert_eq!(b.label, "b");
    assert_eq!(result.edges.len(), 1);
}

#[test]
fn container_boxes_stay_inside_the_diagram_at_every_nesting_depth() {
    for source in [
        // A single group: its bottom border used to sit 10px below the viewport.
        "architecture-beta\n  group g(cloud)[G]\n  service a(server)[A] in g",
        concat!(
            "architecture-beta\n",
            "  group outer(cloud)[Outer]\n",
            "  group middle(server)[Middle] in outer\n",
            "  group inner(disk)[Inner] in middle\n",
            "  service a(server)[A] in inner\n",
            "  service b(server)[B]\n",
            "  a:R --> L:b\n",
            "  a:T --> B:outer"
        ),
        // Flowchart subgraphs share the same container geometry.
        "flowchart LR\n  subgraph one [One]\n    a\n  end\n  b\n  a --> b",
    ] {
        let result = layout(source);
        let dimensions = Bounds { x: 0.0, y: 0.0, width: result.dimensions.width, height: result.dimensions.height };
        assert!(!result.subgraph_boxes.is_empty(), "no containers for {source}");
        for box_item in &result.subgraph_boxes {
            assert!(
                contains(dimensions, box_item.bounds),
                "container {} at {:?} is outside the diagram {:?} for {source}",
                box_item.id,
                box_item.bounds,
                dimensions
            );
            // The box clears the canvas padding on every side, like a node does.
            assert!(box_item.bounds.x >= 40.0 - 1e-6, "{:?}", box_item.bounds);
            assert!(box_item.bounds.y >= 40.0 - 1e-6, "{:?}", box_item.bounds);
            assert!(box_item.bounds.x + box_item.bounds.width <= dimensions.width - 40.0 + 1e-6, "{:?}", box_item.bounds);
            assert!(box_item.bounds.y + box_item.bounds.height <= dimensions.height - 40.0 + 1e-6, "{:?}", box_item.bounds);
            if let Some(icon) = &box_item.icon {
                assert!(contains(box_item.bounds, bounds(icon)));
            }
        }
    }
}

#[test]
fn nested_containers_wrap_their_children_and_stay_disjoint_from_outsiders() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  group outer(cloud)[Outer]\n",
        "  group inner(server)[Inner] in outer\n",
        "  service a(server)[A] in inner\n",
        "  service b(server)[B]\n",
        "  a:R --> L:b"
    ));

    let outer = result.subgraph_boxes.iter().find(|box_item| box_item.id == "outer").expect("outer");
    let inner = result.subgraph_boxes.iter().find(|box_item| box_item.id == "inner").expect("inner");
    assert!(contains(outer.bounds, inner.bounds));
    assert!(contains(inner.bounds, node(&result, "a").bounds));
    // The outsider is not wrapped by either container.
    assert!(!contains(inner.bounds, node(&result, "b").bounds));
}

#[test]
fn the_icon_json_shape_names_its_kind() {
    let result = layout("architecture-beta\n  service a \"DB\"[A]\n  service b(server)[B]\n  a:R --> L:b");
    let json = serde_json::to_value(&result.nodes).unwrap();

    assert_eq!(json[0]["icon"]["kind"], "text");
    assert_eq!(json[0]["icon"]["text"], "DB");
    assert!(json[0]["icon"]["bounds"].is_object());
    assert_eq!(json[1]["icon"]["kind"], "glyph");
    assert_eq!(json[1]["icon"]["name"], "server");

    let plain = layout("flowchart LR\n  A --> B");
    let json = serde_json::to_value(&plain.nodes).unwrap();
    assert!(json[0].get("icon").is_none(), "nodes without an icon do not serialize one");
}

#[test]
fn a_relationship_title_becomes_the_edge_label() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  service a(server)[A]\n",
        "  service b(server)[B]\n",
        "  a:R -[uses]-> L:b\n",
        "  a:T -[\"two words\"]- B:b"
    ));

    let titled = &result.edges[0];
    assert_eq!(titled.label.as_deref(), Some("uses"));
    assert_eq!(titled.label_lines.as_deref(), Some(&["uses".to_string()][..]));
    // The title does not change the arrow it is written in.
    assert_eq!(titled.style, EdgeStyle::Arrow);
    assert!(titled.start_marker.is_none());
    let untitled_arrow = &result.edges[1];
    assert_eq!(untitled_arrow.label.as_deref(), Some("two words"));
    assert_eq!(untitled_arrow.style, EdgeStyle::Line);

    // The label is placed between the two services, inside the viewport.
    for edge in &result.edges {
        let anchor = edge.label_anchor.expect("labeled edges have an anchor");
        assert!(anchor.x >= 0.0 && anchor.x <= result.dimensions.width, "{anchor:?}");
        assert!(anchor.y >= 0.0 && anchor.y <= result.dimensions.height, "{anchor:?}");
    }

    let plain = layout("architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> L:b");
    assert!(plain.edges[0].label.is_none());
    assert!(plain.edges[0].label_lines.is_none());
}

#[test]
fn the_group_modifier_flags_the_ends_of_its_relationship() {
    let result = layout(concat!(
        "architecture-beta\n",
        "  group g(cloud)[G]\n",
        "  group h(cloud)[H]\n",
        "  service a(server)[A] in g\n",
        "  service b(server)[B] in h\n",
        "  a{group}:R --> L:b\n",
        "  a:T --> B:b{group}\n",
        "  a{group}:L <-- R:b{group}\n",
        "  a:B -- T:b"
    ));

    let flags: Vec<(bool, bool)> = result
        .edges
        .iter()
        .map(|edge| (edge.source_group, edge.target_group))
        .collect();
    assert_eq!(
        flags,
        vec![(true, false), (false, true), (true, true), (false, false)]
    );

    // The JSON shape only carries a flag where the modifier was written.
    let json = serde_json::to_value(&result.edges).unwrap();
    assert_eq!(json[0]["source_group"], true);
    assert!(json[0].get("target_group").is_none());
    assert!(json[3].get("source_group").is_none());
    assert!(json[3].get("target_group").is_none());
}

#[test]
fn the_title_directive_leaves_the_geometry_untouched() {
    let geometry = |source: &str| {
        let result = layout(source);
        (
            result.dimensions,
            result
                .nodes
                .iter()
                .map(|node| (node.id.clone(), node.center))
                .collect::<Vec<_>>(),
        )
    };

    let plain = "architecture-beta\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> L:b";
    let titled = "architecture-beta\n  title My system\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> L:b";
    let acc = "architecture-beta\n  accTitle: My system\n  accDescr: Longer text\n  service a(server)[A]\n  service b(server)[B]\n  a:R --> L:b";

    assert_eq!(geometry(plain), geometry(titled));
    assert_eq!(geometry(plain), geometry(acc));
}
