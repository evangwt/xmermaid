mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout,types::Bounds};
use xmermaid_parser::parse;

#[test]
fn framed_expanded_shapes_have_separate_types_and_still_route_to_outer_bounds() {
    for (aliases, shape) in [
        (&["lin-rect","lined-rectangle","lined-process","lin-proc","shaded-process"][..], "LinedProcess"),
        (&["div-rect","div-proc","divided-rectangle","divided-process"][..], "DividedProcess"),
        (&["win-pane","internal-storage","window-pane"][..], "WindowPane"),
        (&["tag-rect","tagged-rectangle","tag-proc","tagged-process"][..], "TaggedProcess"),
    ] {
        for alias in aliases {
            for dir in ["LR", "RL", "TB", "BT"] {
                let src = format!("flowchart {dir}\nA-->X@{{ shape: {alias}, label: \"长文本<br/>第二行\" }}\nX-->Z");
                let ast = parse(&src).unwrap_or_else(|e| panic!("{dir} {alias}: {e}"));
                let rendered = compute_layout(&ast, &config_for_ast(&ast));
                let x = rendered.nodes.iter().find(|n| n.id=="X").unwrap();
                assert_eq!(format!("{:?}",x.shape),shape);
                assert_eq!(x.label_lines,["长文本","第二行"]);
                let Bounds{x,y,width,height}=x.bounds;
                for p in [rendered.edges[0].target_boundary.unwrap(), rendered.edges[1].source_boundary.unwrap()] {
                    let dx=p.x-x;
                    let dy=p.y-y;
                    assert!(dx>=-1e-5 && dy>=-1e-5 && dx<=width+1e-5 && dy<=height+1e-5);
                    assert!(dx.abs().min(dy.abs()).min((width-dx).abs()).min((height-dy).abs())<1e-5);
                }
            }
        }
    }
}
