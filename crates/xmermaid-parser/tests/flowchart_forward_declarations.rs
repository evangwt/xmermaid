use xmermaid_parser::{parse, DiagramAst, FlowchartAst, NodeShape};

fn flow(body: &str) -> FlowchartAst {
    let source = format!("flowchart LR\n{body}");
    match parse(&source).unwrap_or_else(|error| panic!("{source}: {error}")) {
        DiagramAst::Flowchart(ast) => ast,
        _ => panic!("expected flowchart"),
    }
}

#[test]
fn shaped_declaration_upgrades_existing_endpoint_without_reordering_it() {
    for (decl, shape) in [
        ("B@{ shape: dbl-circ, label: \"End\" }", NodeShape::DoubleCircle),
        ("B([End])", NodeShape::Stadium),
        ("B[End]", NodeShape::Rect),
    ] {
        let ast = flow(&format!("A --> B\nC --> B\n{decl}\nB --> D"));
        assert_eq!(ast.nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), ["A","B","C","D"]);
        assert_eq!(ast.nodes[1].shape, shape, "{decl}");
        assert_eq!(ast.nodes[1].label.as_deref(), Some("End"), "{decl}");
        assert_eq!(ast.edges.iter().map(|edge| (edge.from.as_str(),edge.to.as_str())).collect::<Vec<_>>(), [("A","B"),("C","B"),("B","D")]);
    }
}

#[test]
fn latest_explicit_shape_and_label_apply_independently() {
    let ast = flow("A --> B{Draft}\nB@{ shape: cyl }\nB --> A");
    assert_eq!(ast.nodes[1].shape, NodeShape::Cylinder);
    assert_eq!(ast.nodes[1].label.as_deref(), Some("Draft"));
    let ast = flow("A --> B{Draft}\nB[Final]\nB --> A");
    assert_eq!(ast.nodes[1].shape, NodeShape::Rect);
    assert_eq!(ast.nodes[1].label.as_deref(), Some("Final"));
}

#[test]
fn late_nested_explicit_labels_preserve_style_classes_and_membership() {
    let ast = flow("Entry --> Check\nstyle Check fill:#ddd\nsubgraph phase[Phase]\n Check@{ shape: subproc, label: \"审核通过\" }:::review\n Check --> Done\nend\nclassDef review stroke:#123");
    let check = ast.nodes.iter().find(|node| node.id=="Check").unwrap();
    assert_eq!(check.shape, NodeShape::Subroutine);
    assert_eq!(check.label.as_deref(), Some("审核通过"));
    assert_eq!(check.style.as_ref().unwrap().fill.as_deref(),Some("#ddd"));
    assert_eq!(check.style.as_ref().unwrap().stroke.as_deref(),Some("#123"));
    assert_eq!(ast.subgraphs[0].nodes,["Check","Done"]);
}

#[test]
fn node_style_target_validation_is_not_relaxed() {
    assert!(parse("flowchart LR\nstyle Pending fill:#ddd\nPending[Later]").unwrap_err().to_string()
        .contains("Unknown flowchart style node"));
}
