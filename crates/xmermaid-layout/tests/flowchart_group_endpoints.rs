mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, Bounds, Point};
use xmermaid_parser::{parse, DiagramAst};

fn flow_layout(source: &str) -> xmermaid_layout::LayoutResult {
    let ast = parse(source).unwrap_or_else(|e| panic!("{e}\n{source}"));
    compute_layout(&ast, &config_for_ast(&ast))
}

fn border_error(p: Point, b: Bounds) -> f64 {
    let x = p.x.clamp(b.left(), b.right());
    let y = p.y.clamp(b.top(), b.bottom());
    if p.x != x || p.y != y {
        return (p.x - x).hypot(p.y - y);
    }
    [x - b.left(), b.right() - x, y - b.top(), b.bottom() - y]
        .into_iter().fold(f64::INFINITY, f64::min)
}

#[test]
fn compact_spaced_and_tabbed_group_titles_have_one_identity() {
    for dir in ["LR","RL","TB","BT"] {
        let source = |between: &str| format!("flowchart {dir}\nS[入口] -->|进| R -->|出| T[完成]\nsubgraph R{between}[审查框]\nA[中间] --> B[复核]\nend");
        let DiagramAst::Flowchart(compact) = parse(&source("")).unwrap() else { panic!("expected flowchart") };
        assert!(!compact.nodes.iter().any(|n| n.id == "R"), "{dir}: phantom AST node");
        assert_eq!(compact.subgraphs[0].id.as_deref(),Some("R"));
        assert_eq!(compact.subgraphs[0].title.as_str(),"审查框");
        let base = serde_json::to_value(flow_layout(&source(" "))).unwrap();
        for between in ["", "\t", "   "] {
            assert_eq!(serde_json::to_value(flow_layout(&source(between))).unwrap(),base,"{dir}: frame whitespace");
        }
    }
}

#[test]
fn cluster_endpoints_stay_owned_by_the_correct_frame_in_four_directions() {
    for dir in ["LR","RL","TB","BT"] {
        let input = format!("flowchart {dir}\nS[入口] -->|开始| OUT\nINNER -->|组间| NEXT\nNEXT -->|完成| Z[结束]\nsubgraph OUT[父框]\nsubgraph INNER[子框]\nA --> B\nend\nend\nsubgraph NEXT[第二组]\nC --> D\nend");
        let l=flow_layout(&input);
        for (from,to) in [("S","OUT"),("INNER","NEXT"),("NEXT","Z")] {
            let e=l.edges.iter().find(|e|e.from==from&&e.to==to).unwrap();
            for (name,port) in [(from,e.source_boundary),(to,e.target_boundary)] {
                if let Some(g)=l.subgraph_boxes.iter().find(|g|g.id==name) {
                    assert!(l.nodes.iter().any(|n|n.id==name&&n.hidden),"{dir} {name} not hidden");
                    let p=port.unwrap();
                    assert!(border_error(p,g.bounds)<1e-5,"{dir} {name} {p:?} disconnected from {:?}",g.bounds);
                }
            }
        }
        assert_eq!(l.subgraph_boxes.iter().find(|g|g.id=="OUT").unwrap().member_ids,["A","B"]);
        assert_eq!(l.subgraph_boxes.iter().find(|g|g.id=="INNER").unwrap().member_ids,["A","B"]);
        assert_eq!(l.subgraph_boxes.iter().find(|g|g.id=="NEXT").unwrap().member_ids,["C","D"]);
    }
}

#[test]
fn title_text_is_not_the_group_id_and_remains_a_separate_node_name() {
    let diagram = "flowchart LR\nsubgraph R[Review]\nA --> B\nend\nReview[real node] --> R";
    let l=flow_layout(diagram);
    assert_eq!(l.subgraph_boxes[0].id,"R");
    assert!(l.nodes.iter().any(|n|n.id=="Review"&&!n.hidden));
    assert!(l.nodes.iter().any(|n|n.id=="R"&&n.hidden),"named target must be the frame");
    assert!(l.edges.iter().any(|e|e.from=="Review"&&e.to=="R"));
}
