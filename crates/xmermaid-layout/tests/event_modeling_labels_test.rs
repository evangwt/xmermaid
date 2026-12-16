
use xmermaid_layout::{compute_layout, types::LayoutConfig};
use xmermaid_parser::parse;

fn layout(source: &str) -> xmermaid_layout::types::LayoutResult {
    compute_layout(&parse(source).expect("event modeling valid input"), &LayoutConfig::default())
}

// Default Live uses 12px monospace; 7.2 is its nominal ASCII advance.
fn assert_own_label_fits(node: &xmermaid_layout::types::LayoutNode) {
    let width = node.label_lines.iter().map(|s| {
        s.chars().map(|c| if c.is_ascii() || c == '·' { 7.2 } else { 12.0 }).sum::<f64>()
    }).fold(0.0, f64::max);
    assert!(node.bounds.width >= width + 16.0, "{} needs {} for its own label, got {}", node.id,
        width + 16.0, node.bounds.width);
}

#[test]
fn official_long_qualified_names_do_not_spill_out_of_their_nodes() {
    let result = layout("eventmodeling\n\nrf 01 evt Inventory.InventoryChanged\nrf 02 evt External.InventoryChanged");
    assert_eq!(result.nodes.iter().map(|n| n.label.as_str()).collect::<Vec<_>>(), [
        "01 · Inventory.InventoryChanged", "02 · External.InventoryChanged",
    ]);
    assert!(result.edges.is_empty(), "rf must still reset its predecessor");
    let a = &result.nodes[0];
    let b = &result.nodes[1];
    assert_eq!(a.center.y, b.center.y);
    assert_own_label_fits(a); assert_own_label_fits(b);
    assert!(b.bounds.x >= a.bounds.x + a.bounds.width + 38.0);
    let lanes = &result.swimlanes.as_ref().unwrap().lanes;
    assert_eq!(lanes.len(), 3);
    assert!(b.bounds.x + b.bounds.width + 39.0 <= lanes[2].bounds.x + lanes[2].bounds.width);
    assert!(b.bounds.x + b.bounds.width < result.dimensions.width);
}

#[test]
fn width_growth_is_local_and_preserves_timeline_and_lane_membership() {
    let old = layout("eventmodeling\ntf 01 ui Home\ntf 02 cmd Check\ntf 03 evt Confirm\nrf 04 rmo Retry");
    let changed = layout("eventmodeling\ntf 01 ui Home\ntf 02 cmd 确认库存信息并计算跨仓库调拨可用数量\ntf 03 evt Confirm\nrf 04 rmo Retry");
    assert_eq!(old.nodes[0].bounds, changed.nodes[0].bounds);
    assert_eq!(old.nodes[0].bounds.width, 120.0);
    assert_own_label_fits(&changed.nodes[1]);
    assert_eq!(old.nodes[2].bounds.width, changed.nodes[2].bounds.width);
    assert_eq!(old.nodes[3].bounds.width, changed.nodes[3].bounds.width);
    for (a,b) in old.nodes.iter().zip(changed.nodes.iter()) {
        assert_eq!(a.id,b.id);
        assert_eq!(a.center.y,b.center.y);
    }
    let delta=changed.nodes[1].bounds.width - old.nodes[1].bounds.width;
    assert!(delta > 30.0);
    assert_eq!(changed.nodes[2].center.x - old.nodes[2].center.x, delta);
    assert_eq!(changed.nodes[3].center.x - old.nodes[3].center.x, delta);
    assert_eq!(changed.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect::<Vec<_>>(), [
        ("frame-01","frame-02"), ("frame-02","frame-03"),
    ]);
    assert_eq!(changed.dimensions.height, old.dimensions.height);
}

