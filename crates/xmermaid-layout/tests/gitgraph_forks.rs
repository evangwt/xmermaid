mod common;

use common::config_for_ast;
use xmermaid_layout::{Point, compute_layout};
use xmermaid_parser::parse;

const SOURCE: &str = r#"
commit id:"Root"
branch writer
commit id:"Fork"
branch notes
commit id:"Notes"
checkout writer
branch drafts
commit id:"Drafts"
checkout writer
branch media
commit id:"Media"
checkout writer
commit id:"Next"
merge notes id:"Join"
"#;

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

#[test]
fn distinct_branch_starts_do_not_share_the_trunk_exit() {
    for orientation in ["LR:", "TB:", "BT:"] {
        let ast = parse(&format!("gitGraph {orientation}{SOURCE}")).unwrap();
        let layout = compute_layout(&ast, &config_for_ast(&ast));
        let start = layout.nodes.iter().find(|node| node.id == "Fork").unwrap();
        let edges = layout
            .edges
            .iter()
            .filter(|edge| edge.from == "Fork")
            .collect::<Vec<_>>();
        assert_eq!(edges.len(), 4);
        for (i, a) in edges.iter().enumerate() {
            let boundary = a.source_boundary.unwrap();
            assert!((distance(boundary, start.center) - start.bounds.width / 2.0).abs() < 0.01);
            assert_eq!(a.geometry_version, if a.to == "Next" { 1 } else { 3 });
            for b in &edges[..i] {
                assert!(
                    distance(boundary, b.source_boundary.unwrap()) > 4.0,
                    "{orientation}: {} and {}",
                    a.to,
                    b.to
                );
            }
        }
        // Logical lane distance is independent of LR/TB/BT. Earlier siblings
        // turn from an outer track; later ones have not left the inner track.
        let lane = |p: Point| if orientation == "LR:" { p.y } else { p.x };
        let track = |id: &str| (lane(edges.iter().find(|edge| edge.to == id).unwrap().waypoints[2])
            - lane(start.center)).abs();
        assert!(track("Notes") > track("Drafts"));
        assert!(track("Drafts") > track("Media"));
        let merge = layout
            .edges
            .iter()
            .filter(|edge| edge.to == "Join")
            .collect::<Vec<_>>();
        assert_eq!(merge.len(), 2);
        assert_eq!(merge[0].target_boundary, merge[1].target_boundary);
        assert!(merge.iter().all(|edge| edge.geometry_version == 1));
    }
}

#[test]
fn explicit_merge_into_an_empty_branch_is_not_a_fork() {
    let src = "gitGraph\nbranch empty\ncheckout main\ncommit id:\"Anchor\"\ncheckout empty\nmerge main id:\"Attach\"";
    let ast = parse(src).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    assert_eq!(layout.edges.len(), 1);
    assert_eq!(
        (layout.edges[0].from.as_str(), layout.edges[0].to.as_str()),
        ("Anchor", "Attach")
    );
    assert_eq!(layout.edges[0].geometry_version, 1);
}
