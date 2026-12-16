mod common;
use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::parse;

#[test]
fn named_series_keep_each_own_value_and_optional_point_note() {
    let src="xychart\nx-axis [Q1, Q2, Q3, Q4]\ny-axis -100 --> 100\nline \"Mids, USD\" [-25 \"Launch, A]\", 0, 45, 100 \"Target\"]\nbar Sales [-45, 0, 17, 91]";
    let ast=parse(src).unwrap();
    let chart=compute_layout(&ast,&config_for_ast(&ast)).xy_chart.unwrap();
    let p=serde_json::to_value(&chart.series).unwrap();
    let first=&p[0];
    assert_eq!(first["name"],"Mids, USD");
    assert_eq!(first["point_labels"],serde_json::json!(["Launch, A]",null,null,"Target"]));
    assert_eq!(p[1]["name"],"Sales");
    let ratios=[0.375,0.5,0.725,1.0];
    for (point,expected) in chart.series[0].points.iter().zip(ratios) {
        assert!((1.0-(point.y-chart.plot.y)/chart.plot.height-expected).abs()<1e-8);
    }
}
