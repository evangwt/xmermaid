use std::f64::consts::PI;

use crate::types::{
    Dimensions, LayoutConfig, LayoutResult, Point, VennLayout, VennSetLayout, VennUnionLayout,
};
use xmermaid_parser::ast::VennAst;

const SIZE: f64 = 520.0;
const RADIUS: f64 = 142.0;

pub fn layout(venn: &VennAst, config: &LayoutConfig) -> LayoutResult {
    let origin = config.padding;
    let circles = match venn.sets.as_slice() {
        [a, b] => match (a.size, b.size) {
            (Some(a), Some(b)) => {
                let size = venn.unions.first().and_then(|u| u.size).unwrap_or(0.0);
                weighted_circles(a, b, size, origin)
            }
            _ => vec![
                (
                    Point {
                        x: origin + 210.0,
                        y: origin + 280.0,
                    },
                    RADIUS,
                ),
                (
                    Point {
                        x: origin + 310.0,
                        y: origin + 280.0,
                    },
                    RADIUS,
                ),
            ],
        },
        _ => (0..venn.sets.len())
            .map(|index| {
                let angle = -std::f64::consts::FRAC_PI_2
                    + std::f64::consts::TAU * index as f64 / venn.sets.len() as f64;
                (
                    Point {
                        x: origin + 260.0 + 86.0 * angle.cos(),
                        y: origin + 290.0 + 86.0 * angle.sin(),
                    },
                    RADIUS,
                )
            })
            .collect(),
    };
    let sets = venn
        .sets
        .iter()
        .zip(circles.iter())
        .map(|(set, (center, radius))| VennSetLayout {
            id: set.id.clone(),
            label: set.label.clone(),
            center: *center,
            radius: *radius,
            size: set.size,
            notes: set.notes.clone(),
        })
        .collect::<Vec<_>>();
    let unions = venn
        .unions
        .iter()
        .map(|union| {
            let members = union
                .sets
                .iter()
                .filter_map(|id| sets.iter().find(|set| set.id == *id))
                .collect::<Vec<_>>();
            let position = Point {
                x: members.iter().map(|set| set.center.x).sum::<f64>() / members.len() as f64,
                y: members.iter().map(|set| set.center.y).sum::<f64>() / members.len() as f64,
            };
            VennUnionLayout {
                member_ids: union.sets.clone(),
                label: union.label.clone(),
                position,
                size: union.size,
                notes: union.notes.clone(),
            }
        })
        .collect();
    LayoutResult {
        gantt_timeline: None,
        subgraph_boxes: Vec::new(),
        pie_show_data: false,
        nodes: vec![],
        edges: vec![],
        dimensions: Dimensions {
            width: SIZE + config.padding * 2.0,
            height: SIZE + config.padding * 2.0,
        },
        pie_slices: vec![],
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None,
        treemap: None,
        radar: None,
        packet: None,
        venn: Some(VennLayout {
            title: venn.title.clone(),
            sets,
            unions,
        }),
        swimlanes: None,
        sequence: None,
        ishikawa: None,
        wardley: None,
        git_graph: None, directory_tree: None, railroad: None,
        cynefin: None,
        pie_title: None,
    }
}

fn weighted_circles(a: f64, b: f64, overlap: f64, origin: f64) -> Vec<(Point, f64)> {
    let unit = a.max(b);
    let (r, s) = ((a / unit).sqrt(), (b / unit).sqrt());
    let distance = if overlap <= 0.0 {
        r + s + 0.20
    } else if overlap >= a.min(b) {
        // Keep a visible space between the two outlines when one contains the other.
        (r - s).abs() * 0.5
    } else {
        let (mut lo, mut hi) = ((r - s).abs(), r + s);
        let target = PI * overlap / unit;
        for _ in 0..64 {
            let mid = (lo + hi) / 2.0;
            if circle_intersection(r, s, mid) > target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    };
    let left = (-r).min(distance - s);
    let right = r.max(distance + s);
    let scale = (440.0 / (right - left)).min(150.0);
    let x = origin + 260.0 - scale * (left + right) / 2.0;
    let y = origin + 280.0;
    vec![
        (Point { x, y }, scale * r),
        (
            Point {
                x: x + distance * scale,
                y,
            },
            scale * s,
        ),
    ]
}

fn circle_intersection(r: f64, s: f64, distance: f64) -> f64 {
    if distance <= (r - s).abs() {
        return PI * r.min(s).powi(2);
    }
    if distance >= r + s {
        return 0.0;
    }
    let split = (distance.powi(2) + r.powi(2) - s.powi(2)) / (2.0 * distance);
    let angle = |delta: f64, radius: f64| (delta / radius).clamp(-1.0, 1.0).acos();
    let half_chord = (r.powi(2) - split.powi(2)).max(0.0).sqrt();
    r.powi(2) * angle(split, r) + s.powi(2) * angle(distance - split, s) - distance * half_chord
}
