mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn official_marker_aliases_keep_roles_and_source_names() {
    let choices: [(&[&str], &str); 5] = [
        (&["sm-circ", "small-circle", "start"], "small_start"),
        (&["fr-circ", "framed-circle", "stop"], "framed_stop"),
        (&["f-circ", "filled-circle", "junction"], "filled_junction"),
        (&["cross-circ", "crossed-circle", "summary"], "crossed_summary"),
        (&["fork", "join"], "flow_fork_join"),
    ];
    for (aliases, name) in choices {
        for alias in aliases {
            let source = format!("flowchart LR\nA --> X\nX@{{ shape: {alias}, label: \"验收<br/>说明\" }}\nX --> Z");
            let DiagramAst::Flowchart(ast) = parse(&source).unwrap_or_else(|e| panic!("{alias}: {e}")) else {
                panic!("not a flowchart");
            };
            let x=ast.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_eq!(serde_json::to_value(&x.shape).unwrap(),name);
            assert_eq!(x.label.as_deref(),Some("验收\n说明"));
            assert_eq!(ast.edges.iter().map(|e|(e.from.as_str(),e.to.as_str())).collect::<Vec<_>>(),[("A","X"),("X","Z")]);
        }
    }
}

#[test]
fn symbols_and_port_geometry_fit_all_axes_without_growing_with_descriptions() {
    for dir in ["LR","RL","TD","BT"] {
        for (alias,d) in [("sm-circ",14.),("fr-circ",14.),("f-circ",14.),("cross-circ",60.),("fork",70.)] {
            let source = format!("flowchart {dir}\nA --> X\nX@{{ shape: {alias}, label: \"一段不能撑大标记或被绘制在交叉线内的文字\" }}\nX --> Z");
            let ast=parse(&source).unwrap_or_else(|e|panic!("{dir} {alias}: {e}"));
            let layout=compute_layout(&ast,&config_for_ast(&ast));
            let x=layout.nodes.iter().find(|n|n.id=="X").unwrap();
            let (w,h)=if alias!="fork" {(d,d)}else if matches!(dir,"LR"|"RL"){(10.,d)}else{(d,10.)};
            assert_eq!((x.bounds.width,x.bounds.height),(w,h),"{dir} {alias}");
            for p in [layout.edges[0].target_boundary.unwrap(),layout.edges[1].source_boundary.unwrap()] {
                if alias=="fork"{
                    assert!(if w<h{((p.x-x.center.x).abs()-w/2.).abs()<1e-6}
                        else{((p.y-x.center.y).abs()-h/2.).abs()<1e-6});
                }else{
                    assert!(((p.x-x.center.x).hypot(p.y-x.center.y)-d/2.).abs()<1e-6);
                }
            }
        }
    }
}

#[test]
fn different_state_pseudostates_are_not_reinterpreted_as_flowchart_symbols() {
    let ast=parse("stateDiagram-v2\n[*] --> A\nstate sync <<fork>>\nA --> sync\nsync --> B\nB --> [*]").unwrap();
    let l=compute_layout(&ast,&config_for_ast(&ast));
    let shapes=l.nodes.iter().map(|n|format!("{:?}",n.shape)).collect::<Vec<_>>();
    for expected in ["Circle","DoubleCircle","Bar"] {
        assert!(shapes.iter().any(|s| s==expected),"{shapes:?}");
    }
    for shape in ["sm-circc","fr-circc","forkk","cross-circle"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {shape} }}")).is_err());
    }
}

