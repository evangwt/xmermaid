use xmermaid_parser::{parse, DiagramAst, NodeShape};

fn chart(source: &str) -> xmermaid_parser::FlowchartAst {
    match parse(source).unwrap_or_else(|error| panic!("{source}: {error}")) {
        DiagramAst::Flowchart(ast) => ast,
        _ => panic!("expected flowchart"),
    }
}

#[test]
fn documented_aliases_keep_exact_native_shapes_and_edges() {
    use NodeShape::*;
    for (names, shape) in [
        (&["fr-rect", "subprocess", "subproc", "framed-rectangle", "subroutine"][..], Subroutine),
        (&["cyl", "db", "database", "cylinder"], Cylinder),
        (&["lean-r", "lean-right", "in-out", "parallelogram"], Parallelogram),
        (&["trap-b", "trapezoid-bottom", "priority", "trapezoid"], Trapezoid),
        (&["dbl-circ", "double-circle", "dbl-circle"], DoubleCircle),
    ] {
        for alias in names {
            let source = format!("flowchart LR\n  A@{{ shape: {alias}, label: \"June · 复核\" }}:::review\n  A -->|confirm| B\n  classDef review fill:#f2f4fa");
            let ast = chart(&source);
            assert_eq!(ast.nodes[0].shape, shape, "{alias}");
            assert_eq!(ast.nodes[0].label.as_deref(), Some("June · 复核"));
            assert_eq!(ast.nodes[0].style.as_ref().unwrap().fill.as_deref(), Some("#f2f4fa"));
            assert_eq!((ast.edges[0].from.as_str(), ast.edges[0].to.as_str(), ast.edges[0].label.as_deref()), ("A", "B", Some("confirm")));
        }
    }
}

#[test]
fn nearby_non_equivalent_and_typos_are_not_approximated() {
    for shape in ["double-circ", "trap-topper", "lean-letter", "oddish", "data-storee", "sm-circc", "fr-circc"] {
        let error = parse(&format!("flowchart LR\nA@{{ shape: {shape} }}")).unwrap_err();
        assert!(error.to_string().contains(&format!("Unsupported expanded shape name: {shape}")));
    }
    let error = parse("flowchart LR\nA@{ shape: subproc, art: rectangle }").unwrap_err();
    assert!(error.to_string().contains("Unsupported expanded shape"));
}
