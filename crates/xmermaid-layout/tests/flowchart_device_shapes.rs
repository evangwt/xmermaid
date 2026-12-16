mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn official_aliases_preserve_distinct_roles_names_and_edges() {
    let kinds: [(&[&str], &str); 4] = [
        (&["delay","half-rounded-rectangle"],"delay_cap"),
        (&["h-cyl","das","horizontal-cylinder"],"direct_storage"),
        (&["lin-cyl","disk","lined-cylinder"],"lined_disk"),
        (&["curv-trap","curved-trapezoid","display"],"curved_display"),
    ];
    for (aliases,kind) in kinds{
        for name in aliases{
            let source=format!("flowchart LR\nA --> X --> B\nX@{{ shape: {name}, label: \"数据<br/>保留\" }}");
            let DiagramAst::Flowchart(ast)=parse(&source).unwrap_or_else(|e|panic!("{name}: {e}")) else {panic!("expected flowchart")};
            let n=ast.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_eq!(serde_json::to_value(&n.shape).unwrap(),kind);
            assert_eq!(n.label.as_deref(),Some("数据\n保留"));
            assert_eq!(ast.edges.iter().map(|e|(e.from.as_str(),e.to.as_str())).collect::<Vec<_>>(),[("A","X"),("X","B")]);
        }
    }
}

#[test]
fn four_axis_terminals_arrive_on_rendered_caps_without_using_an_old_c4_shape() {
    for dir in ["LR","RL","TD","BT"]{
        for shape in ["delay","das","lin-cyl","display"]{
            let src=format!("flowchart {dir}\nA --> X\nX@{{ shape: {shape}, label: \"当前数据<br/>本地磁盘历史快照\" }}\nX --> B");
            let ast=parse(&src).unwrap_or_else(|e|panic!("{dir} {shape}: {e}"));
            let l=compute_layout(&ast,&config_for_ast(&ast));
            let n=l.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_ne!(format!("{:?}",n.shape),"HorizontalCylinder");
            let pts=[l.edges[0].target_boundary.unwrap(),l.edges[1].source_boundary.unwrap()];
            let bounds=n.bounds;
            let envelope=if dir=="LR"||dir=="RL" { [bounds.left(),bounds.right()] }else{[bounds.top(),bounds.bottom()]};
            let mut touch=pts.map(|p| if dir=="LR"||dir=="RL" {p.x}else{p.y});
            touch.sort_by(|a,b|a.total_cmp(b));
            for (actual,expect) in touch.into_iter().zip(envelope){
                assert!((actual-expect).abs()<1e-4,"{dir} {shape} {actual} ≠ {expect}");
            }
        }
    }
}

#[test]
fn nearby_names_do_not_fall_back_to_database_or_allow_external_assets() {
    for shape in ["delayyy","diskk","horizontal-cylinderr","curve-trap"]{
        assert!(parse(&format!("flowchart TD\nA@{{ shape: {shape} }}")).is_err());
    }
    assert!(parse("flowchart LR\nA@{ shape: disk, img: './not-read.svg' }").is_err());
}

