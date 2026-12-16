use std::f64::consts::PI;
use xmermaid_layout::{compute_layout, types::VennLayout, LayoutConfig};
use xmermaid_parser::parse;

fn weighted(source: &str) -> VennLayout {
    let ast = parse(source).expect("legal numeric Venn");
    compute_layout(&ast, &LayoutConfig::default()).venn.unwrap()
}

fn measured_intersection(chart: &VennLayout) -> f64 {
    let (a, b) = (&chart.sets[0], &chart.sets[1]);
    assert!((a.center.y - b.center.y).abs() < 1e-8);
    let lo = (a.center.x - a.radius).max(b.center.x - b.radius);
    let hi = (a.center.x + a.radius).min(b.center.x + b.radius);
    if lo >= hi {
        return 0.0;
    }
    let n = 16_384;
    let dx = (hi - lo) / n as f64;
    (0..n)
        .map(|i| {
            let x = lo + (i as f64 + 0.5) * dx;
            let height = |cx: f64, r: f64| (r * r - (x - cx).powi(2)).max(0.0).sqrt();
            2.0 * height(a.center.x, a.radius).min(height(b.center.x, b.radius)) * dx
        })
        .sum()
}

fn assert_areas(chart: &VennLayout, a: f64, b: f64, overlap: f64) {
    let first = PI * chart.sets[0].radius.powi(2);
    let second = PI * chart.sets[1].radius.powi(2);
    let conversion = first / a;
    assert!((second / conversion - b).abs() < b * 1e-10);
    assert!((measured_intersection(chart) / conversion - overlap).abs() < 1e-5 * a.max(b));
}

#[test]
fn official_weighted_lens_encodes_three_values() {
    let chart = weighted(
        "venn-beta\n  set A[\"Alpha: QA\"]:20\n  set B[\"Beta\"]:12\n  union B,A[\"AB\"]:3",
    );
    assert_eq!(chart.sets[0].label.as_str(), "Alpha: QA");
    assert_eq!(chart.unions[0].member_ids, ["B", "A"]);
    assert_areas(&chart, 20., 12., 3.);
}

#[test]
fn measured_lens_respects_containment_and_zero() {
    for (weights, total) in [
        ((120., 22.), 22.),
        ((22., 120.), 22.),
        ((22., 22.), 22.),
        ((8., 4.), 0.),
    ] {
        let chart = weighted(&format!(
            "venn-beta\n set A:{}\n set B:{}\n union A,B[\"Scope\"]:{total}",
            weights.0, weights.1
        ));
        assert_areas(&chart, weights.0, weights.1, total);
        let (a, b) = (&chart.sets[0], &chart.sets[1]);
        let d = (b.center.x - a.center.x).abs();
        if total == 0. {
            assert!(d > a.radius + b.radius);
        } else {
            assert!(d + a.radius.min(b.radius) <= a.radius.max(b.radius) + 1e-8);
        }
    }
}

#[test]
fn small_lens_and_decimal_size_are_real_numbers() {
    let chart = weighted("venn-beta\n set A:0.9\n set B:1.4\n union A,B[\"Near disjoint\"]:0.0009");
    assert_areas(&chart, 0.9, 1.4, 0.0009);
    let unjoined = weighted("venn-beta\n set A:5\n set B:15");
    assert_areas(&unjoined, 5., 15., 0.);
}

#[test]
fn incomplete_invalid_or_unsupported_weights_fail_closed() {
    for src in [
        "set A:10\nset B\nunion A,B[\"AB\"]:2",
        "set A:10\nset B:3\nunion A,B[\"AB\"]",
        "set A:10\nset B:3\nunion A,B[\"AB\"]:4",
        "set A:10\nset B:3\nunion A,B[\"AB\"]:-1",
        "set A:10\nset B:3\nunion A,A[\"repeat\"]:2",
        "set A:10\nset B:3\nunion A,B[\"AB\"]:2\nunion B,A[\"BA\"]:2",
        "set A:10\nset B:3\nset C:5\nunion A,B,C[\"ABC\"]:2",
        "set A:0\nset B:3",
        "set A:Infinity\nset B:3",
        "set A:1000000\nset B:0.001",
        "set A:two\nset B:3",
    ] {
        assert!(parse(&format!("venn-beta\n{src}")).is_err(), "{src}");
    }
}

#[test]
fn legacy_unweighted_layout_stays_on_its_original_radius_and_positions() {
    let chart = weighted("venn-beta\n set A\n set B\n union A,B[\"Qualitative\"]");
    assert_eq!(chart.sets[0].radius, 142.);
    assert_eq!(chart.sets[1].radius, 142.);
    assert_eq!(
        (chart.sets[0].center.x, chart.sets[1].center.x),
        (250., 350.)
    );
}
