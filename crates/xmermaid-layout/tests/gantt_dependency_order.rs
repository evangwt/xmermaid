use xmermaid_layout::{compute_layout, LayoutConfig};

#[test]
fn valid_forward_references_follow_the_latest_finish_without_reordering_rows() {
    let source = "gantt\n Ship :ship, after later earlier, 1d\n Early :earlier, 2024-01-01, 2d\n Late :later, 2024-01-04, 2d";
    let layout = compute_layout(&xmermaid_parser::parse(source).unwrap(), &LayoutConfig::default());
    assert_eq!(layout.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["ship", "earlier", "later"]);
    let ship = &layout.nodes[0].bounds;
    let late = &layout.nodes[2].bounds;
    assert!((ship.x - late.x - late.width).abs() < 1e-8);
}

#[test]
fn a_long_forward_dependency_chain_does_not_require_recursive_layout() {
    let mut source = String::from("gantt\n");
    for i in 0..1400 { source.push_str(&format!("  Task {i} :t{i}, after t{}, 1d\n", i+1)); }
    source.push_str("  First :t1400, 2024-01-01, 1d\n");
    let layout = compute_layout(&xmermaid_parser::parse(&source).unwrap(), &LayoutConfig::default());
    assert_eq!(layout.nodes.len(), 1401);
    for pair in layout.nodes.windows(2) {
        assert!((pair[0].bounds.x - pair[1].bounds.x - pair[1].bounds.width).abs() < 1e-8);
    }
}

#[test]
fn hand_built_legacy_ast_does_not_get_a_visible_fake_date() {
    let mut ast = xmermaid_parser::parse("gantt\n Ready :2024-02-29, 1d").unwrap();
    if let xmermaid_parser::DiagramAst::Gantt(plan) = &mut ast {
        plan.tasks[0].start = xmermaid_parser::GanttStart::Date { date: "2024-02-30".into() };
    }
    let layout = compute_layout(&ast, &LayoutConfig::default());
    assert!(layout.nodes.is_empty());
    assert!(layout.gantt_timeline.is_none());
}
