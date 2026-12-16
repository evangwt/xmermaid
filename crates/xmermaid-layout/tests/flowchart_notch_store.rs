mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::{Bounds, Point}};
use xmermaid_parser::parse;

fn outline(b: Bounds, notch: bool) -> Vec<Point> {
    let Bounds {x,y,width:w,height:h}=b;
    if notch {
        vec![Point{x,y},Point{x:x+w,y},Point{x:x+w,y:y+h},Point{x,y:y+h},Point{x:x+(h*0.25).min(w*0.25),y:y+h/2.0}]
    } else {
        vec![Point{x,y},Point{x:x+w,y},Point{x:x+w,y:y+h},Point{x,y:y+h}]
    }
}

fn distance_segment(p: Point, a: Point, b: Point) -> f64 {
    let dx=b.x-a.x; let dy=b.y-a.y;
    let t=(((p.x-a.x)*dx+(p.y-a.y)*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0);
    (p.x-a.x-t*dx).hypot(p.y-a.y-t*dy)
}

#[test]
fn different_native_outlines_and_ports_in_all_directions() {
    for dir in ["LR","RL","TB","BT"] {
        for (shape,expected,notch) in [
            ("odd","LeftNotchedRectangle",true),("datastore","DataStore",false),("data-store","DataStore",false),
        ] {
            let source=format!("flowchart {dir}\nA --> X\nX@{{ shape: {shape}, label: \"验收\" }}\nX --> Z");
            let ast=parse(&source).unwrap_or_else(|e|panic!("{shape}: {e}"));
            let layout=compute_layout(&ast,&config_for_ast(&ast));
            let x=layout.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_eq!(format!("{:?}",x.shape),expected);
            assert_eq!(x.label.as_str(),"验收");
            let vertices=outline(x.bounds,notch);
            assert_ne!(layout.edges[0].source_boundary,layout.edges[0].target_boundary);
            for point in [layout.edges[0].target_boundary.unwrap(),layout.edges[1].source_boundary.unwrap()] {
                let error=(0..vertices.len()).map(|i|distance_segment(point,vertices[i],vertices[(i+1)%vertices.len()])).fold(f64::INFINITY,f64::min);
                assert!(error<1e-5,"{dir} {shape}: point {point:?} not on expected contour: {error}");
            }
        }
    }
}

#[test]
fn direction_neighbors_remain_distinct_and_unknown_still_rejects() {
    let ast=parse("flowchart LR\nA>Old shape] --> B[(Database)]").unwrap();
    let layout=compute_layout(&ast,&config_for_ast(&ast));
    assert_eq!(format!("{:?}",layout.nodes[0].shape),"Asymmetric");
    assert_eq!(format!("{:?}",layout.nodes[1].shape),"Cylinder");
    for unsupported in ["oddish","data-storee","manual-filee"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {unsupported} }}")).unwrap_err().to_string().contains("Unsupported expanded shape name"));
    }
}
