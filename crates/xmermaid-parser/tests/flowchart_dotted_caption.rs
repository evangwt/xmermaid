use xmermaid_parser::{parse, DiagramAst, EdgeMarker, EdgeStyle};

fn parse_chart(code: &str) -> xmermaid_parser::FlowchartAst {
    let DiagramAst::Flowchart(ast) = parse(code).unwrap() else { panic!("expected flowchart") };
    ast
}

#[test]
fn dotted_caption_is_not_a_node_and_preserves_real_return_endpoint() {
    for (source, caption) in [
        ("Auth -. token .-> UI", "token"),
        ("Auth -. \"拒绝 · 重试\" .-> UI", "拒绝 · 重试"),
        ("Auth -. return token .-> UI", "return token"),
        ("Auth -. token .-> UI --> X", "token"),
    ] {
        let ast=parse_chart(&format!("flowchart LR\nUI[Client]\n{source}"));
        let edge=&ast.edges[0];
        assert_eq!((edge.from.as_str(),edge.to.as_str()),("Auth","UI"),"{source}");
        assert_eq!(edge.label.as_deref(),Some(caption),"{source}");
        assert_eq!(edge.style,EdgeStyle::Dotted,"{source}");
        assert_eq!(edge.end_marker,Some(EdgeMarker::Arrow),"{source}");
        assert_eq!(ast.nodes.len(),if source.ends_with("X") {3} else {2}, "{source}");
    }
}

#[test]
fn canonical_dotted_arrows_and_real_intermediate_node_keep_their_semantics() {
    let ast=parse_chart("flowchart LR\nA-.->B-.->C\nE -.->|hello| F");
    assert_eq!(ast.edges.iter().map(|e| (e.from.as_str(),e.to.as_str(),e.label.as_deref())).collect::<Vec<_>>(),
        [("A","B",None),("B","C",None),("E","F",Some("hello"))]);
}

