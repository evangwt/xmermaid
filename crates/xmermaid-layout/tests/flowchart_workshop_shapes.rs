mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::{Bounds, Point}};
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn complete_official_mixed_document_workflow_uses_distinct_shape_types() {
    let source = "flowchart RL\nA@{ shape: manual-file, label: \"File Handling\"}\nB@{ shape: manual-input, label: \"User Input\"}\nC@{ shape: docs, label: \"Multiple Documents\"}\nD@{ shape: procs, label: \"Process Automation\"}\nE@{ shape: paper-tape, label: \"Paper Records\"}";
    let DiagramAst::Flowchart(ast)=parse(source).unwrap_or_else(|e|panic!("{e}")) else { panic!("expected flowchart") };
    assert_eq!(ast.nodes.iter().map(|n| serde_json::to_value(&n.shape).unwrap()).collect::<Vec<_>>(),
        ["flipped_triangle","sloped_rectangle","stacked_document","stacked_process","paper_tape"]);
}

#[test]
fn official_aliases_preserve_forward_declarations_and_text() {
    let groups: [(&[&str], &str); 4] = [
        (&["manual-file","flip-tri","flipped-triangle"],"flipped_triangle"),
        (&["manual-input","sl-rect","sloped-rectangle"],"sloped_rectangle"),
        (&["procs","processes","st-rect","stacked-rectangle"],"stacked_process"),
        (&["paper-tape","flag"],"paper_tape"),
    ];
    for (names,shape) in groups {
        for alias in names {
            let src=format!("flowchart LR\nA --> X --> B\nX@{{ shape: {alias}, label: \"审计<br/>记录\" }}");
            let DiagramAst::Flowchart(ast)=parse(&src).unwrap_or_else(|e|panic!("{alias}: {e}")) else { panic!("expected flowchart") };
            let n=ast.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_eq!(serde_json::to_value(&n.shape).unwrap(),shape, "{alias}");
            assert_eq!(n.label.as_deref(),Some("审计\n记录"), "{alias}");
            assert_eq!(ast.edges.iter().map(|e|(e.from.as_str(),e.to.as_str())).collect::<Vec<_>>(),[("A","X"),("X","B")]);
        }
    }
}

fn polygon_contact(p: Point, b: Bounds, kind: &str) -> bool {
    let u=(p.x-b.left())/b.width;
    let v=(p.y-b.top())/b.height;
    let close=|x:f64,y:f64|(x-y).abs()<1e-4;
    match kind {
        "manual-file" => close(v,0.)||close(v,2.*u)||close(v,2.*(1.-u)),
        "manual-input" => close(v,0.2_f64*(1.-u))||close(v,1.)||close(u,0.)||close(u,1.),
        "procs" => close(v,0.)||close(v,1.)||close(u,0.)||close(u,1.),
        "paper-tape" => close((p.y-b.top()).abs(),7.)||close((p.y-b.bottom()).abs(),7.)||close(u,0.)||close(u,1.),
        _=>false,
    }
}

#[test]
fn outbound_and_inbound_ports_follow_visible_shape_in_four_axes() {
    for dir in ["LR","RL","TD","BT"] {
        for kind in ["manual-file","manual-input","procs","paper-tape"] {
            let src=format!("flowchart {dir}\nA --> X\nX@{{ shape: {kind}, label: \"Paper processing\" }}\nX --> Z");
            let ast=parse(&src).unwrap_or_else(|e|panic!("{dir} {kind}: {e}"));
            let l=compute_layout(&ast,&config_for_ast(&ast));
            let n=l.nodes.iter().find(|n|n.id=="X").unwrap();
            for p in [l.edges[0].target_boundary.unwrap(),l.edges[1].source_boundary.unwrap()] {
                assert!(polygon_contact(p,n.bounds,kind),"{dir} {kind}: port {p:?} off silhouette {:?}",n.bounds);
            }
        }
    }
}

#[test]
fn typos_are_not_shapes_and_external_metadata_is_not_enabled_by_local_shapes() {
    for shape in ["manual-filee","manual-inputt","st-rectangle","paper-tapee"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {shape} }}")).is_err());
    }
    assert!(parse("flowchart LR\nA@{ shape: procs, img: './would-not-load.svg' }").is_err());
}

