
use xmermaid_layout::{compute_layout, types::LayoutConfig};
use xmermaid_parser::parse;

#[test]
fn journey_keeps_declared_title_section_score_and_actors_per_step() {
    let ast=parse("journey\n  title My working day\n  section Go to work\n    Make tea: 5: Me\n    Go upstairs: 3: Me\n    Do work: 1: Me, Cat\n  section Go home\n    Go downstairs: 5: Me\n    Sit down: 5: Me").unwrap();
    let result=compute_layout(&ast,&LayoutConfig::default());
    assert_eq!(result.pie_title.as_deref(),Some("My working day"));
    assert_eq!(result.nodes.len(),5);
    assert!(result.nodes[2].label.contains("Go to work"));
    assert!(result.nodes[2].label.contains("Do work"));
    assert!(result.nodes[2].label.contains("1/5"));
    assert!(result.nodes[2].label.contains("Me, Cat"));
    assert!(!result.nodes[0].label.contains("Cat"));
    assert_eq!(result.edges.iter().map(|e| (e.from.as_str(),e.to.as_str())).collect::<Vec<_>>(), [
        ("journey-0","journey-1"),("journey-1","journey-2"),("journey-2","journey-3"),("journey-3","journey-4"),
    ]);
}

#[test]
fn long_journey_wraps_without_crossing_unrelated_tasks_or_deleting_actor_labels() {
    let s="journey\n  title Online grocery shopping\n  section Discover\n    Browse catalog: 4: Shopper\n    Search for items: 3: Shopper\n    Compare prices: 4: Shopper, Market\n  section Purchase\n    Add to cart: 5: Shopper\n    Apply coupons: 2: Shopper, Market\n    Pay securely: 3: Shopper, Bank\n    Confirm order: 5: Shopper, Market, Bank\n  section Delivery\n    Track parcel: 4: Shopper, Courier\n    Receive goods: 5: Shopper, Courier\n  section Aftercare\n    Rate order: 3: Shopper\n    Request refund: 1: Shopper, Support\n    Get refund approved: 4: Support";
    let result=compute_layout(&parse(s).unwrap(),&LayoutConfig::default());
    assert_eq!(result.nodes.len(),12);
    assert_eq!(result.edges.len(),11);
    assert!(result.dimensions.width <= 440.0 && result.dimensions.height < 940.0, "{:?}",result.dimensions);
    assert!(result.nodes[11].label.contains("Support"));
    let max_x=result.nodes.iter().map(|x|x.bounds.x+x.bounds.width).fold(0.0,f64::max);
    assert!(max_x <= result.dimensions.width);
    for (index,edge) in result.edges.iter().enumerate() {
        let src=&result.nodes[index];
        let dst=&result.nodes[index+1];
        assert_eq!(edge.from,src.id);assert_eq!(edge.to,dst.id);
        assert!(src.center.x==dst.center.x || src.center.y==dst.center.y);
    }
}

