mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn branch_switches_current_head_without_an_explicit_checkout() {
    let ast=parse("gitGraph\ncommit id:\"Base\"\nbranch feature\ncommit id:\"Work\"\ncheckout main\ncommit id:\"Main\"\nmerge feature id:\"Join\"").unwrap();
    let git=match &ast{DiagramAst::GitGraph(g)=>g,_=>panic!()};
    assert_eq!(git.commits[1].branch,"feature");
    assert_eq!(git.commits[1].parents,["Base"]);
    assert_eq!(git.commits[2].parents,["Base"]);
    assert_eq!(git.commits[3].parents,["Main","Work"]);
}

const BASE: &str="gitGraph\ncommit id:\"Base\"\nbranch feat\ncommit id:\"Feature\"\ncheckout main\ncommit id:\"Main\"\nmerge feat id:\"Join\"\nbranch release\ncommit id:\"Destination\"\ncheckout feat\ncommit id:\"Extra\"\ncheckout release\n";

#[test]
fn cherry_pick_mainline_and_source_are_not_mislabeled_as_history() {
    // The merge was made on main, and release now has its own independent head.
    for parent in ["Feature","Main"] {
        let ast=parse(&format!("{BASE}cherry-pick id:\"Join\" parent:\"{parent}\"\ncommit id:\"Next\"")).unwrap();
        let git=match &ast{DiagramAst::GitGraph(g)=>g,_=>panic!()};
        let pick=&git.commits[6];
        assert_eq!(pick.branch,"release");
        assert_eq!(pick.parents,["Destination"]);
        let data=serde_json::to_value(pick).unwrap();
        assert_eq!(data["cherry_pick"]["source"],"Join");
        assert_eq!(data["cherry_pick"]["mainline"],parent);
        let layout=compute_layout(&ast,&config_for_ast(&ast));
        assert!(layout.edges.iter().any(|e|e.from=="Join"&&e.to==pick.id&&e.label.as_deref().unwrap_or_default().contains(parent)));
        assert!(!layout.edges.iter().any(|e|e.from==parent&&e.to==pick.id));
        assert!(layout.edges.iter().any(|e|e.from=="Destination"&&e.to==pick.id));
        assert!(layout.edges.iter().any(|e|e.from==pick.id&&e.to=="Next"));
    }
    for text in ["id:\"Join\"","id:\"Join\" parent:\"Base\"","id:\"Join\" parent:\"Unknown\"","id:\"Join\" parent:\"Feature\" parent:\"Main\""] {
        assert!(parse(&format!("{BASE}cherry-pick {text}")).is_err());
    }
    assert!(parse("gitGraph\ncommit id:\"A\" parent:\"B\"").is_err());
}
