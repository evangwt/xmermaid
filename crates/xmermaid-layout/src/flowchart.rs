//! Flowchart layout engine using Sugiyama-style layered graph drawing.
//!
//! Algorithm stages:
//! 1. Cycle detection via DFS (back-edges excluded from layering)
//! 2. Longest-path layering (assigns nodes to layers)
//! 3. Layer compaction (renumber layers contiguously from 0)
//! 4. Barycenter crossing minimization (forward + backward passes)
//! 5. Center nodes within layers
//! 6. BT/RL coordinate reversal
//! 7. Normalization (ensure no node extends beyond left/top boundary)

use crate::types::{
    Bounds, Dimensions, FlowDirection, LayoutConfig, LayoutEdge, LayoutIcon, LayoutNode,
    LayoutResult, LayoutSubgraphBox, NodeShape, Point,
};
use xmermaid_parser::ast::{EdgeMarker as ParserEdgeMarker,EdgeStyle as ParserEdgeStyle, FlowchartAst, Icon, NodeShape as ParserNodeShape};
use xmermaid_parser::Label;

mod compound;
mod group_ranks;
mod local_directions;

const GEOMETRY_VERSION: u8 = 2;
const DEFAULT_NODE_FONT_SIZE: f64 = 14.0;
const CARD_CORNER_CUT: f64 = 12.0;
const NODE_LABEL_HORIZONTAL_PADDING: f64 = 28.0;
const NODE_LABEL_VERTICAL_PADDING: f64 = 20.0;
const DEFAULT_EDGE_LABEL_FONT_SIZE: f64 = 12.0;
const EDGE_LABEL_HORIZONTAL_PADDING: f64 = 8.0;
const EDGE_LABEL_VERTICAL_PADDING: f64 = 6.0;
const MAX_LABEL_CHARS_PER_LINE: usize = 48;
const MAX_LABEL_LINES: usize = 8;
const NODE_LABEL_LINE_HEIGHT: f64 = 18.0;
const EDGE_LABEL_LINE_HEIGHT: f64 = 15.0;
/// Side of the square tile drawn for a glyph icon inside a node.
const NODE_ICON_SIZE: f64 = 28.0;
/// Room between an icon tile and the caption under it. It equals half the
/// vertical label padding, so the caption is centered in the space between
/// the tile and the node edge and the renderer can place it midway.
const NODE_ICON_GAP: f64 = NODE_LABEL_VERTICAL_PADDING / 2.0;
const NODE_ICON_TEXT_FONT_SIZE: f64 = 12.0;
const NODE_ICON_TEXT_PADDING: f64 = 8.0;
/// Widest tile a text icon may claim; the renderer shortens the text to fit.
const NODE_ICON_MAX_WIDTH: f64 = 96.0;
/// The renderer draws a cylinder lid this fraction of the node height tall.
const CYLINDER_LID_RATIO: f64 = 0.18;
/// Side of the tile drawn for a glyph icon in a container's title strip.
const SUBGRAPH_ICON_SIZE: f64 = 16.0;
/// Distance between a group box's border and its outermost member, at the
/// sides. The title strip above and the caption band below add to it.
pub(crate) const CONTAINER_PADDING: f64 = 18.0;
const CONTAINER_TITLE_STRIP: f64 = 32.0;

/// Map parser NodeShape to layout NodeShape.
/// Some shapes are simplified for layout purposes.
pub(crate) fn map_shape(parser_shape: &ParserNodeShape) -> NodeShape {
    match parser_shape {
        ParserNodeShape::Rect => NodeShape::Rectangle,
        ParserNodeShape::Rounded => NodeShape::RoundedRect,
        ParserNodeShape::Circle => NodeShape::Circle,
        ParserNodeShape::DoubleCircle => NodeShape::DoubleCircle,
        ParserNodeShape::Diamond => NodeShape::Diamond,
        ParserNodeShape::Hexagon => NodeShape::Hexagon,
        ParserNodeShape::Stadium => NodeShape::Stadium,
        ParserNodeShape::Subroutine => NodeShape::Subroutine,
        ParserNodeShape::Parallelogram => NodeShape::Parallelogram,
        ParserNodeShape::ParallelogramLeft => NodeShape::ParallelogramLeft,
        ParserNodeShape::Trapezoid => NodeShape::Trapezoid,
        ParserNodeShape::TrapezoidTop => NodeShape::TrapezoidTop,
        ParserNodeShape::Asymmetric => NodeShape::Asymmetric,
        ParserNodeShape::LeftNotchedRectangle => NodeShape::LeftNotchedRectangle,
        ParserNodeShape::DataStore => NodeShape::DataStore,
        ParserNodeShape::TextBlock => NodeShape::TextBlock,
        ParserNodeShape::Card => NodeShape::Card,
        ParserNodeShape::LinedProcess => NodeShape::LinedProcess,
        ParserNodeShape::DividedProcess => NodeShape::DividedProcess,
        ParserNodeShape::WindowPane => NodeShape::WindowPane,
        ParserNodeShape::TaggedProcess => NodeShape::TaggedProcess,
        ParserNodeShape::Document => NodeShape::Document,
        ParserNodeShape::LinedDocument => NodeShape::LinedDocument,
        ParserNodeShape::StackedDocument => NodeShape::StackedDocument,
        ParserNodeShape::TaggedDocument => NodeShape::TaggedDocument,
        ParserNodeShape::FlippedTriangle => NodeShape::FlippedTriangle,
        ParserNodeShape::SlopedRectangle => NodeShape::SlopedRectangle,
        ParserNodeShape::StackedProcess => NodeShape::StackedProcess,
        ParserNodeShape::PaperTape => NodeShape::PaperTape,
        ParserNodeShape::SmallStart => NodeShape::SmallStart,
        ParserNodeShape::FramedStop => NodeShape::FramedStop,
        ParserNodeShape::FilledJunction => NodeShape::FilledJunction,
        ParserNodeShape::CrossedSummary => NodeShape::CrossedSummary,
        ParserNodeShape::FlowForkJoin => NodeShape::FlowForkJoin,
        ParserNodeShape::DelayCap => NodeShape::DelayCap,
        ParserNodeShape::DirectStorage => NodeShape::DirectStorage,
        ParserNodeShape::LinedDisk => NodeShape::LinedDisk,
        ParserNodeShape::CurvedDisplay => NodeShape::CurvedDisplay,
        ParserNodeShape::CollateHourglass => NodeShape::CollateHourglass,
        ParserNodeShape::BraceLeft => NodeShape::BraceLeft,
        ParserNodeShape::BraceRight => NodeShape::BraceRight,
        ParserNodeShape::BracePair => NodeShape::BracePair,
        ParserNodeShape::LightningBolt => NodeShape::LightningBolt,
        ParserNodeShape::ExtractTriangle => NodeShape::ExtractTriangle,
        ParserNodeShape::LoopLimit => NodeShape::LoopLimit,
        ParserNodeShape::StoredData => NodeShape::StoredData,
        ParserNodeShape::Cylinder => NodeShape::Cylinder,
        ParserNodeShape::HorizontalCylinder => NodeShape::HorizontalCylinder,
        ParserNodeShape::Bar => NodeShape::Bar,
        ParserNodeShape::UsecaseActor => NodeShape::UsecaseActor,
        ParserNodeShape::UsecaseEllipse => NodeShape::UsecaseEllipse,
    }
}

/// Serialize an AST edge marker for the layout payload.
fn map_edge_marker(marker: &ParserEdgeMarker) -> String {
    match marker {
        ParserEdgeMarker::Arrow => "arrow".to_string(),
        ParserEdgeMarker::Triangle => "triangle".to_string(),
        ParserEdgeMarker::Circle => "circle".to_string(),
        ParserEdgeMarker::Cross => "cross".to_string(),
        ParserEdgeMarker::Diamond => "diamond".to_string(),
        ParserEdgeMarker::CrowZeroOne => "crow_zero_one".to_string(),
        ParserEdgeMarker::CrowOne => "crow_one".to_string(),
        ParserEdgeMarker::CrowMany => "crow_many".to_string(),
        ParserEdgeMarker::CrowOneOrMore => "crow_one_or_more".to_string(),
        ParserEdgeMarker::RequirementContains => "requirement_contains".to_string(),
        ParserEdgeMarker::RequirementArrow => "requirement_arrow".to_string(),
        ParserEdgeMarker::UsecaseOpen => "usecase_open".to_string(),
    }
}

fn map_edge_style(style: &ParserEdgeStyle) -> crate::types::EdgeStyle {
    match style {
        ParserEdgeStyle::Arrow => crate::types::EdgeStyle::Arrow,
        ParserEdgeStyle::Line => crate::types::EdgeStyle::Line,
        ParserEdgeStyle::Dotted => crate::types::EdgeStyle::Dotted,
        ParserEdgeStyle::Thick => crate::types::EdgeStyle::Thick,
        ParserEdgeStyle::Invisible => crate::types::EdgeStyle::Invisible,
    }
}

fn rectangle_boundary_point(center: Point, toward: Point, bounds: Bounds) -> Point {
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;

    if dx == 0.0 && dy == 0.0 {
        return center;
    }

    let mut t_min = f64::MAX;

    if dx > 0.0 {
        t_min = t_min.min((bounds.right() - center.x) / dx);
    } else if dx < 0.0 {
        t_min = t_min.min((bounds.left() - center.x) / dx);
    }

    if dy > 0.0 {
        t_min = t_min.min((bounds.bottom() - center.y) / dy);
    } else if dy < 0.0 {
        t_min = t_min.min((bounds.top() - center.y) / dy);
    }

    if !t_min.is_finite() || t_min < 0.0 {
        return center;
    }

    Point {
        x: center.x + dx * t_min,
        y: center.y + dy * t_min,
    }
}

fn polygon_boundary_point(center: Point, toward: Point, vertices: &[Point]) -> Point {
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    if dx == 0.0 && dy == 0.0 {
        return center;
    }

    let mut t_max = -1.0_f64;
    for index in 0..vertices.len() {
        let start = vertices[index];
        let end = vertices[(index + 1) % vertices.len()];
        let segment_dx = end.x - start.x;
        let segment_dy = end.y - start.y;
        let denominator = dx * segment_dy - dy * segment_dx;
        if denominator.abs() < 1e-10 {
            continue;
        }

        let offset_x = start.x - center.x;
        let offset_y = start.y - center.y;
        let t = (offset_x * segment_dy - offset_y * segment_dx) / denominator;
        let u = (offset_x * dy - offset_y * dx) / denominator;
        if t > 0.0 && (0.0..=1.0).contains(&u) && t > t_max {
            t_max = t;
        }
    }

    if t_max <= 0.0 {
        center
    } else {
        Point {
            x: center.x + dx * t_max,
            y: center.y + dy * t_max,
        }
    }
}

fn circle_boundary_point(center: Point, toward: Point, radius: f64) -> Point {
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length == 0.0 {
        return center;
    }

    Point {
        x: center.x + dx / length * radius,
        y: center.y + dy / length * radius,
    }
}

fn stadium_boundary_point(center: Point, toward: Point, bounds: Bounds) -> Point {
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    if dx == 0.0 && dy == 0.0 {
        return center;
    }

    let radius = bounds.height / 2.0;
    let half_straight_width = (bounds.width / 2.0 - radius).max(0.0);

    if dy != 0.0 {
        let vertical_t = radius / dy.abs();
        if (vertical_t * dx).abs() <= half_straight_width {
            return Point {
                x: center.x + dx * vertical_t,
                y: center.y + dy * vertical_t,
            };
        }
    }

    let cap_center = Point {
        x: center.x + if dx >= 0.0 { half_straight_width } else { -half_straight_width },
        y: center.y,
    };
    let offset_x = center.x - cap_center.x;
    let a = dx * dx + dy * dy;
    let b = 2.0 * offset_x * dx;
    let c = offset_x * offset_x - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return rectangle_boundary_point(center, toward, bounds);
    }
    let sqrt_discriminant = discriminant.sqrt();
    let t1 = (-b - sqrt_discriminant) / (2.0 * a);
    let t2 = (-b + sqrt_discriminant) / (2.0 * a);
    let t = [t1, t2]
        .into_iter()
        .filter(|candidate| *candidate > 0.0)
        .fold(-1.0_f64, f64::max);

    if t <= 0.0 {
        rectangle_boundary_point(center, toward, bounds)
    } else {
        Point {
            x: center.x + dx * t,
            y: center.y + dy * t,
        }
    }
}

// The SVG paper shape uses the same cubic and offset as this edge port.
const PAPER_WAVE_INSET: f64 = 8.0;
const PAPER_WAVE_RISE: f64 = 10.0;
const PAPER_PAGE_OFFSET: f64 = 7.0;

fn paper_boundary_point(center: Point, toward: Point, bounds: Bounds, stacked: bool) -> Point {
    let outer = rectangle_boundary_point(center, toward, bounds);
    let pages = if stacked { 3 } else { 1 };
    let contains = |point: Point| (0..pages).any(|i| {
        let spread = f64::from(pages - 1) * PAPER_PAGE_OFFSET;
        let x = bounds.x + f64::from(i) * PAPER_PAGE_OFFSET;
        let y = bounds.y + f64::from(pages - 1 - i) * PAPER_PAGE_OFFSET;
        let w = bounds.width - spread;
        let u = (point.x - x) / w;
        let bottom = y + bounds.height - spread - PAPER_WAVE_INSET
            + 3.0 * PAPER_WAVE_RISE * u * (1.0 - u) * (1.0 - 2.0 * u);
        point.x >= x - 1e-7 && point.x <= x + w + 1e-7 && point.y >= y - 1e-7 && point.y <= bottom
    });
    if contains(outer) {
        return outer;
    }
    let at = |t| Point {
        x: center.x + (outer.x - center.x) * t,
        y: center.y + (outer.y - center.y) * t,
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..30 {
        let t = (lo + hi) / 2.0;
        if contains(at(t)) { lo = t; } else { hi = t; }
    }
    at((lo + hi) / 2.0)
}

// Match the two cubic boundaries of the paper tape SVG. Its control
// point X coordinates divide the width into thirds, so t is linear in X.
fn tape_boundary(center: Point, toward: Point, bounds: Bounds) -> Point {
    let outer = rectangle_boundary_point(center, toward, bounds);
    let inside = |p: Point| {
        let u = (p.x - bounds.x) / bounds.width;
        let wave = 30.0 * u * (1.0 - u) * (1.0 - 2.0 * u);
        p.x >= bounds.left() - 1e-7 && p.x <= bounds.right() + 1e-7
            && p.y >= bounds.top() + 7.0 + wave && p.y <= bounds.bottom() - 7.0 + wave
    };
    if inside(outer) { return outer; }
    let at = |t| Point { x: center.x + t * (outer.x - center.x), y: center.y + t * (outer.y - center.y) };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..30 {
        let t = (lo + hi) / 2.0;
        if inside(at(t)) { lo = t; } else { hi = t; }
    }
    at((lo + hi) / 2.0)
}

fn device_cap_radius(side: f64) -> f64 {
    (side / 2.0) / (2.5 + side / 50.0)
}

// Clip the same half-ellipses the SVG paints, including the display's tip.
fn device_boundary(center: Point, toward: Point, bounds: Bounds, shape: NodeShape) -> Point {
    let outer = rectangle_boundary_point(center, toward, bounds);
    let contains = |p: Point| {
        let (w,h)=(bounds.width,bounds.height);
        let (dx,dy)=(p.x-bounds.x-w/2.0,p.y-bounds.y-h/2.0);
        let eps=1e-7;
        if dx.abs()>w/2.0+eps || dy.abs()>h/2.0+eps { return false; }
        match shape {
            NodeShape::DirectStorage => {
                let r=device_cap_radius(h);
                let cap=(dx.abs()-(w/2.0-r)).max(0.0);
                (cap/r).powi(2)+(dy/(h/2.0)).powi(2)<=1.0+eps
            }
            NodeShape::LinedDisk => {
                let r=device_cap_radius(w);
                let cap=(dy.abs()-(h/2.0-r)).max(0.0);
                (cap/r).powi(2)+(dx/(w/2.0)).powi(2)<=1.0+eps
            }
            NodeShape::StoredData => {
                let v = (dy / (h / 2.0)).clamp(-1.0, 1.0);
                let inset = device_cap_radius(h) * (1.0 - v * v).sqrt();
                dx.abs() <= w / 2.0 - inset + eps
            }
            _ => {
                if shape==NodeShape::CurvedDisplay && p.x<bounds.x+dy.abs()/2.0-eps { return false; }
                let r=h/2.0;
                let cap=(p.x-(bounds.right()-r)).max(0.0);
                cap*cap+dy*dy<=r*r+eps
            }
        }
    };
    if contains(outer) { return outer; }
    let at=|t| Point{x:center.x+t*(outer.x-center.x),y:center.y+t*(outer.y-center.y)};
    let (mut lo,mut hi)=(0.0,1.0);
    for _ in 0..30 {
        let t=(lo+hi)/2.0;
        if contains(at(t)) { lo=t; } else { hi=t; }
    }
    at((lo+hi)/2.0)
}

fn boundary_point(center: Point, toward: Point, bounds: Bounds, shape: NodeShape) -> Point {
    let cx = center.x;
    let cy = center.y;
    let x = bounds.x;
    let y = bounds.y;
    let width = bounds.width;
    let height = bounds.height;

    match shape {
        NodeShape::Circle | NodeShape::DoubleCircle | NodeShape::SmallStart | NodeShape::FramedStop
        | NodeShape::FilledJunction | NodeShape::CrossedSummary => circle_boundary_point(center, toward, width.min(height) / 2.0),
        NodeShape::Diamond => polygon_boundary_point(
            center,
            toward,
            &[
                Point { x: cx, y },
                Point { x: x + width, y: cy },
                Point { x: cx, y: y + height },
                Point { x, y: cy },
            ],
        ),
        NodeShape::Hexagon => {
            let offset = width * 0.25;
            polygon_boundary_point(
                center,
                toward,
                &[
                    Point { x: x + offset, y },
                    Point { x: x + width - offset, y },
                    Point { x: x + width, y: cy },
                    Point { x: x + width - offset, y: y + height },
                    Point { x: x + offset, y: y + height },
                    Point { x, y: cy },
                ],
            )
        }
        NodeShape::Parallelogram => {
            let offset = width * 0.15;
            polygon_boundary_point(
                center,
                toward,
                &[
                    Point { x: x + offset, y },
                    Point { x: x + width, y },
                    Point { x: x + width - offset, y: y + height },
                    Point { x, y: y + height },
                ],
            )
        }
        NodeShape::Trapezoid => {
            let offset = width * 0.15;
            polygon_boundary_point(
                center,
                toward,
                &[
                    Point { x: x + offset, y },
                    Point { x: x + width - offset, y },
                    Point { x: x + width, y: y + height },
                    Point { x, y: y + height },
                ],
            )
        }
        NodeShape::ParallelogramLeft | NodeShape::TrapezoidTop => {
            let inset = width * 0.15;
            let top_right = if shape == NodeShape::ParallelogramLeft { x + width - inset } else { x + width };
            let bottom_right = if shape == NodeShape::ParallelogramLeft { x + width } else { x + width - inset };
            polygon_boundary_point(center, toward, &[
                Point { x, y },
                Point { x: top_right, y },
                Point { x: bottom_right, y: y + height },
                Point { x: x + inset, y: y + height },
            ])
        }
        NodeShape::Card => polygon_boundary_point(center, toward, &[
            Point { x: x + CARD_CORNER_CUT, y },
            Point { x: x + width, y },
            Point { x: x + width, y: y + height },
            Point { x, y: y + height },
            Point { x, y: y + CARD_CORNER_CUT },
        ]),
        NodeShape::LeftNotchedRectangle => {
            let inset = (height * 0.25).min(width * 0.25);
            polygon_boundary_point(center, toward, &[
                Point { x, y },
                Point { x: x + width, y },
                Point { x: x + width, y: y + height },
                Point { x, y: y + height },
                Point { x: x + inset, y: cy },
            ])
        }
        NodeShape::Document | NodeShape::LinedDocument | NodeShape::StackedDocument | NodeShape::TaggedDocument => {
            paper_boundary_point(center, toward, bounds, shape == NodeShape::StackedDocument)
        }
        NodeShape::FlippedTriangle => polygon_boundary_point(center, toward, &[
            Point {x,y}, Point {x:x+width,y}, Point {x:cx,y:y+height},
        ]),
        NodeShape::LightningBolt => {
            // First contact from the approaching edge, not the inner zigzag.
            let vertices = [(1., 0.), (0., 0.57), (0.6, 0.57), (0., 1.), (1., 0.43), (0.4, 0.43)]
                .map(|(u, v)| Point { x: x + u * width, y: y + v * height });
            polygon_boundary_point(center, toward, &vertices)
        }
        NodeShape::CollateHourglass => polygon_boundary_point(center, toward, &[
            Point { x, y }, Point { x: x + width, y },
            Point { x, y: y + height }, Point { x: x + width, y: y + height },
        ]),
        NodeShape::ExtractTriangle => polygon_boundary_point(center, toward, &[
            Point { x: cx, y }, Point { x: x + width, y: y + height },
            Point { x, y: y + height },
        ]),
        NodeShape::LoopLimit => {
            let shoulder = y + height * 0.2;
            let inset = width * 0.1;
            polygon_boundary_point(center, toward, &[
                Point { x: x + inset, y }, Point { x: x + width - inset, y },
                Point { x: x + width, y: shoulder }, Point { x: x + width, y: y + height },
                Point { x, y: y + height }, Point { x, y: shoulder },
            ])
        },
        NodeShape::SlopedRectangle => polygon_boundary_point(center, toward, &[
            Point {x,y:y+height*0.2}, Point {x:x+width,y}, Point {x:x+width,y:y+height}, Point {x,y:y+height},
        ]),
        NodeShape::StackedProcess => {
            let (right,bottom,s)=(x+width,y+height,PAPER_PAGE_OFFSET);
            polygon_boundary_point(center, toward, &[
                Point{x:x+2.0*s,y}, Point{x:right,y}, Point{x:right,y:bottom-2.0*s},
                Point{x:right-s,y:bottom-2.0*s}, Point{x:right-s,y:bottom-s}, Point{x:right-2.0*s,y:bottom-s},
                Point{x:right-2.0*s,y:bottom}, Point{x,y:bottom}, Point{x,y:y+2.0*s},
                Point{x:x+s,y:y+2.0*s}, Point{x:x+s,y:y+s}, Point{x:x+2.0*s,y:y+s},
            ])
        }
        NodeShape::PaperTape => tape_boundary(center, toward, bounds),
        NodeShape::DelayCap | NodeShape::DirectStorage | NodeShape::LinedDisk | NodeShape::CurvedDisplay | NodeShape::StoredData => {
            device_boundary(center, toward, bounds, shape)
        }
        NodeShape::Stadium => stadium_boundary_point(center, toward, bounds),
        NodeShape::Cylinder => cylinder_boundary_point(center, toward, bounds),
        NodeShape::HorizontalCylinder => horizontal_cylinder_boundary_point(center, toward, bounds),
        NodeShape::Asymmetric | NodeShape::Subroutine | NodeShape::Bar | NodeShape::FlowForkJoin => rectangle_boundary_point(center, toward, bounds),
        NodeShape::UsecaseEllipse => {
            let dx = toward.x - cx;
            let dy = toward.y - cy;
            let ray_length = (dx / (width / 2.0)).hypot(dy / (height / 2.0));
            if ray_length > 0.0 { Point { x: cx + dx / ray_length, y: cy + dy / ray_length } }
            else { center }
        }
        NodeShape::Rectangle | NodeShape::RoundedRect | NodeShape::UsecaseActor | NodeShape::DataStore
        | NodeShape::TextBlock | NodeShape::LinedProcess | NodeShape::DividedProcess | NodeShape::WindowPane
        | NodeShape::TaggedProcess
        | NodeShape::BraceLeft | NodeShape::BraceRight | NodeShape::BracePair => rectangle_boundary_point(center, toward, bounds),
    }
}

/// Cylinder/database boundary: ellipses cap top and bottom; side hits meet the
/// rectangle body.
fn cylinder_boundary_point(center: Point, toward: Point, bounds: Bounds) -> Point {
    let cap = bounds.height * 0.18;
    let dx = toward.x - center.x;
    let dy = toward.y - center.y;
    if dy.abs() > 0.001 && dy.abs() / dy.hypot(dx) > 0.5 {
        let mut point = rectangle_boundary_point(center, toward, bounds);
        if dy < 0.0 {
            point.y = bounds.y + cap / 2.0;
        } else {
            point.y = bounds.y + bounds.height - cap / 2.0;
        }
        return point;
    }
    rectangle_boundary_point(center, toward, bounds)
}

/// Match the TypeScript queue path: straight top/bottom, elliptical ends.
fn horizontal_cylinder_boundary_point(center: Point, toward: Point, bounds: Bounds) -> Point {
    let outer = rectangle_boundary_point(center, toward, bounds);
    let cap = bounds.width * 0.09;
    if cap <= 0.0 || bounds.height <= 0.0 { return outer; }
    let spine = bounds.width / 2.0 - cap;
    let dx = outer.x - center.x;
    let dy = outer.y - center.y;
    let inside = |t: f64| {
        let x = (dx.abs() * t - spine).max(0.0) / cap;
        let y = dy * t / (bounds.height / 2.0);
        x * x + y * y <= 1.0
    };
    if inside(1.0) { return outer; }
    let (mut near, mut far) = (0.0, 1.0);
    for _ in 0..24 {
        let test = (near + far) / 2.0;
        if inside(test) { near = test; } else { far = test; }
    }
    Point { x: center.x + dx * near, y: center.y + dy * near }
}

fn effective_label(node: &xmermaid_parser::ast::Node) -> Label {
    node.label.clone().unwrap_or_else(|| Label::sanitize(&node.id))
}

pub(crate) fn wrap_label(label: &str) -> Vec<String> {
    if label.is_empty() {
        return vec![String::new()];
    }

    let normalized = label.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = Vec::new();
    for explicit_line in normalized.split('\n') {
        let chars: Vec<char> = explicit_line.chars().collect();
        if chars.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut start = 0;
        while start < chars.len() {
            let remaining = chars.len() - start;
            if remaining <= MAX_LABEL_CHARS_PER_LINE {
                let tail: String = chars[start..].iter().collect();
                lines.push(tail.trim_end().to_string());
                break;
            }
            let hard_end = start + MAX_LABEL_CHARS_PER_LINE;
            let min_break = start + (MAX_LABEL_CHARS_PER_LINE / 2);
            let mut split_at = None;
            // Prefer breaking on whitespace or separator characters in the second half so words stay intact.
            for idx in (min_break..=hard_end).rev() {
                let ch = chars[idx - 1];
                if ch.is_whitespace() {
                    split_at = Some(idx);
                    break;
                }
            }
            if split_at.is_none() {
                for idx in (min_break..=hard_end).rev() {
                    let ch = chars[idx - 1];
                    if matches!(ch, '-' | '/' | '·' | ',' | ';' | ':' | '、' | '，' | '。') {
                        split_at = Some(idx);
                        break;
                    }
                }
            }
            let end = split_at.unwrap_or(hard_end);
            let segment: String = chars[start..end].iter().collect();
            lines.push(segment.trim_end().to_string());
            start = end;
            while start < chars.len() && chars[start].is_whitespace() {
                start += 1;
            }
        }
    }

    if lines.len() <= MAX_LABEL_LINES {
        return lines;
    }

    lines.truncate(MAX_LABEL_LINES);
    let last = lines.last_mut().expect("non-empty labels always produce a line");
    let mut truncated: String = last.chars().take(MAX_LABEL_CHARS_PER_LINE - 1).collect();
    truncated.push('…');
    *last = truncated;
    lines
}

fn is_combining_mark(character: char) -> bool {
    matches!(character as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

fn is_cjk(character: char) -> bool {
    matches!(character as u32,
        0x2E80..=0xA4CF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFE30..=0xFE6F | 0xFF00..=0xFFEF
    )
}

fn is_emoji(character: char) -> bool {
    matches!(character as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF)
}

fn glyph_width(character: char) -> f64 {
    if character.is_whitespace() {
        0.33
    } else if is_emoji(character) {
        1.1
    } else if is_cjk(character) {
        0.86
    } else if matches!(character, 'M' | 'W' | 'm' | 'w' | '@' | '#') {
        0.82
    } else if matches!(character, 'i' | 'l' | 'I' | 'j' | 't' | 'f' | 'r' | '1' | '.' | ',' | ':' | ';' | '!' | '|') {
        0.32
    } else if character.is_ascii_uppercase() {
        0.62
    } else if character.is_ascii_alphanumeric() {
        0.55
    } else {
        0.6
    }
}

fn visible_glyph_width(line: &str) -> f64 {
    let mut width = 0.0;
    let mut joins_previous = false;
    let mut pending_regional_indicator = false;
    let characters: Vec<char> = line.chars().collect();
    let mut index = 0;

    while index < characters.len() {
        if characters[index..].starts_with(&['f', 'a', ':', 'f', 'a', '-']) {
            let mut end = index + 6;
            while end < characters.len()
                && (characters[end].is_ascii_alphanumeric() || characters[end] == '-')
            {
                end += 1;
            }
            if end > index + 6 {
                width += 1.1;
                pending_regional_indicator = false;
                index = end;
                continue;
            }
        }

        let character = characters[index];
        let codepoint = character as u32;
        if is_combining_mark(character) || matches!(codepoint, 0xFE00..=0xFE0F | 0x1F3FB..=0x1F3FF) {
            index += 1;
            continue;
        }
        if character == '\u{200D}' {
            joins_previous = true;
            index += 1;
            continue;
        }

        let is_regional_indicator = matches!(codepoint, 0x1F1E6..=0x1F1FF);
        if joins_previous || (is_regional_indicator && pending_regional_indicator) {
            joins_previous = false;
            pending_regional_indicator = false;
            index += 1;
            continue;
        }

        width += glyph_width(character);
        pending_regional_indicator = is_regional_indicator;
        index += 1;
    }

    width
}

fn monospace_safe_glyph_width(line: &str) -> f64 {
    let mut mono_width = 0.0;
    let mut joins_previous = false;
    let mut pending_regional_indicator = false;
    let characters: Vec<char> = line.chars().collect();
    let mut index = 0;

    while index < characters.len() {
        if characters[index..].starts_with(&['f', 'a', ':', 'f', 'a', '-']) {
            let mut end = index + 6;
            while end < characters.len()
                && (characters[end].is_ascii_alphanumeric() || characters[end] == '-')
            {
                end += 1;
            }
            if end > index + 6 {
                mono_width += 1.1;
                pending_regional_indicator = false;
                index = end;
                continue;
            }
        }

        let character = characters[index];
        let codepoint = character as u32;
        if is_combining_mark(character) || matches!(codepoint, 0xFE00..=0xFE0F | 0x1F3FB..=0x1F3FF) {
            index += 1;
            continue;
        }
        if character == '\u{200D}' {
            joins_previous = true;
            index += 1;
            continue;
        }

        let is_regional_indicator = matches!(codepoint, 0x1F1E6..=0x1F1FF);
        if joins_previous || (is_regional_indicator && pending_regional_indicator) {
            joins_previous = false;
            pending_regional_indicator = false;
            index += 1;
            continue;
        }

        mono_width += if is_emoji(character) {
            1.1
        } else if is_cjk(character) {
            0.86
        } else if character.is_ascii() {
            0.56
        } else {
            glyph_width(character)
        };
        pending_regional_indicator = is_regional_indicator;
        index += 1;
    }

    visible_glyph_width(line).max(mono_width)
}

pub(crate) fn label_size(
    lines: &[String],
    font_size: f64,
    line_height: f64,
    horizontal_padding: f64,
    vertical_padding: f64,
) -> (f64, f64) {
    let max_line_width = lines
        .iter()
        .map(|line| monospace_safe_glyph_width(line))
        .fold(0.0_f64, f64::max);
    let content_height = if lines.is_empty() {
        0.0
    } else {
        font_size + (lines.len().saturating_sub(1) as f64 * line_height)
    };
    (
        max_line_width * font_size + horizontal_padding,
        content_height + vertical_padding,
    )
}

/// What a text icon paints: the longest prefix (plus an ellipsis) that fits
/// the widest tile, or the whole text when it already fits. The AST keeps the
/// full text; the cut is decided here, with the layout's own width estimate,
/// so the renderer never has to second-guess it with a different measure.
/// Whitespace runs count as one space, which is also how the tile paints them.
fn icon_text_display(text: &Label) -> Label {
    text.shortened(|candidate| {
        let single_line = candidate.split_whitespace().collect::<Vec<_>>().join(" ");
        visible_glyph_width(&single_line) * NODE_ICON_TEXT_FONT_SIZE + NODE_ICON_TEXT_PADDING * 2.0
            <= NODE_ICON_MAX_WIDTH
    })
}

/// Width of the tile drawn for a text icon: its text on one line, bounded so
/// a long value cannot stretch its node without limit.
fn icon_text_tile_width(display: &Label) -> f64 {
    let single_line = display.split_whitespace().collect::<Vec<_>>().join(" ");
    (visible_glyph_width(&single_line) * NODE_ICON_TEXT_FONT_SIZE + NODE_ICON_TEXT_PADDING * 2.0)
        .max(NODE_ICON_SIZE)
}

/// The text a `Text` icon paints and the size of the tile it paints it in.
fn text_icon_metrics(text: &Label) -> (Label, f64, f64) {
    let display = icon_text_display(text);
    (display.clone(), icon_text_tile_width(&display), NODE_ICON_SIZE)
}

/// Size of the tile drawn for `icon`.
fn icon_tile_size(icon: &Icon) -> (f64, f64) {
    match icon {
        Icon::Glyph(_) => (NODE_ICON_SIZE, NODE_ICON_SIZE),
        Icon::Text(text) => {
            let (_, width, height) = text_icon_metrics(text);
            (width, height)
        }
    }
}

/// The node's content column: the label, or the icon tile stacked over the
/// caption. Both sizes already include the label padding.
fn node_content_size(label_lines: &[String], icon: Option<&Icon>) -> (f64, f64) {
    let (label_width, label_height) = label_size(
        label_lines,
        DEFAULT_NODE_FONT_SIZE,
        NODE_LABEL_LINE_HEIGHT,
        NODE_LABEL_HORIZONTAL_PADDING,
        NODE_LABEL_VERTICAL_PADDING,
    );
    let Some(icon) = icon else {
        return (label_width, label_height);
    };
    let (tile_width, tile_height) = icon_tile_size(icon);
    // An empty caption (`[""]`) reserves no line under an icon: the tile
    // stands alone, as Mermaid draws an untitled service.
    let captioned = !label_lines.iter().all(|line| line.is_empty());
    let below_tile = if captioned { NODE_ICON_GAP + label_height } else { NODE_LABEL_VERTICAL_PADDING };
    (label_width.max(tile_width + NODE_LABEL_HORIZONTAL_PADDING), tile_height + below_tile)
}

fn node_size(label_lines: &[String], shape: NodeShape, icon: Option<&Icon>, config: &LayoutConfig) -> (f64, f64) {
    match shape {
        NodeShape::SmallStart | NodeShape::FramedStop | NodeShape::FilledJunction => return (14.0, 14.0),
        NodeShape::CrossedSummary => return (60.0, 60.0),
        NodeShape::CollateHourglass => return (30.0, 30.0),
        // The descriptive text belongs to the accessible title, not the glyph.
        NodeShape::LightningBolt => return (36.0, 70.0),
        NodeShape::FlowForkJoin => {
            return if matches!(config.direction, FlowDirection::LR | FlowDirection::RL) { (10.0, 70.0) }
            else { (70.0, 10.0) };
        }
        _ => (),
    }
    // SVG text is measured by the browser, while layout runs in Rust/WASM. A full-em
    // width per Unicode scalar is intentionally conservative so layout owns the
    // viewport contract without relying on browser-only font measurement.
    let (content_width, content_height) = node_content_size(label_lines, icon);
    let mut width = config.node_width.max(content_width);
    let mut height = config.node_height.max(content_height);

    // A cylinder's lid covers the top of the node, so an icon tile needs that
    // room on top of the content column.
    if shape == NodeShape::Cylinder && icon.is_some() {
        height /= 1.0 - CYLINDER_LID_RATIO;
    }

    if shape == NodeShape::HorizontalCylinder { width /= 0.80; }
    if shape == NodeShape::LeftNotchedRectangle { width += (height * 0.25).min(width * 0.25); }
    if shape == NodeShape::Card { width += CARD_CORNER_CUT; }
    if shape == NodeShape::TextBlock { width = content_width; }
    // Reserve the decoration's space in addition to the caption's padding.
    match shape {
        NodeShape::LinedProcess => width += 16.0,
        NodeShape::DividedProcess => height *= 1.2,
        NodeShape::WindowPane => { width += 10.0; height += 10.0; }
        NodeShape::TaggedProcess => width += height * 0.2,
        NodeShape::FlippedTriangle => { width *= 1.85; height *= 2.0; }
        NodeShape::SlopedRectangle => height *= 1.16,
        NodeShape::StackedProcess => { width += 2.0 * PAPER_PAGE_OFFSET; height += 2.0 * PAPER_PAGE_OFFSET; }
        NodeShape::PaperTape => height += 20.0,
        NodeShape::BraceLeft | NodeShape::BraceRight => width += 18.0,
        NodeShape::BracePair => width += 36.0,
        NodeShape::ExtractTriangle => {
            let extent = ((content_width + content_height * 0.5) / 0.75).max(content_height * 2.0).max(64.0);
            return (extent, extent);
        }
        NodeShape::LoopLimit => width *= 1.20,
        NodeShape::StoredData => width += 2.0 * device_cap_radius(height),
        NodeShape::DelayCap => width += height * 0.5,
        NodeShape::CurvedDisplay => width += height * 0.58,
        NodeShape::DirectStorage => width += 3.0 * device_cap_radius(height),
        NodeShape::LinedDisk => height += 3.0 * device_cap_radius(width) + 18.0,
        NodeShape::Document | NodeShape::LinedDocument | NodeShape::StackedDocument | NodeShape::TaggedDocument => {
            height += PAPER_WAVE_INSET + PAPER_WAVE_RISE * 0.3;
            match shape {
                NodeShape::LinedDocument => width += 10.0,
                NodeShape::TaggedDocument => width += 14.0,
                NodeShape::StackedDocument => {
                    width += 2.0 * PAPER_PAGE_OFFSET;
                    height += 2.0 * PAPER_PAGE_OFFSET;
                }
                _ => (),
            }
        }
        _ => (),
    }
    if shape == NodeShape::UsecaseActor { height = (content_height + 44.0).max(78.0); }
    if shape == NodeShape::UsecaseEllipse { width *= 1.20; height *= 1.12; }

    if matches!(shape, NodeShape::Circle | NodeShape::DoubleCircle) {
        let uncaptioned = label_lines.iter().all(|line| line.is_empty()) && icon.is_none();
        if uncaptioned {
            let diameter = if shape == NodeShape::DoubleCircle { 20.0 } else { 16.0 };
            return (diameter, diameter);
        }
        let diameter = width.max(height);
        width = diameter;
        height = diameter;
    }
    if shape == NodeShape::Bar {
        let uncaptioned = label_lines.iter().all(|line| line.is_empty()) && icon.is_none();
        if uncaptioned {
            return if matches!(config.direction, FlowDirection::LR | FlowDirection::RL) {
                (10.0, 70.0)
            } else {
                (70.0, 10.0)
            };
        }
    }

    (width, height)
}

/// Place a node's icon tile inside its bounds: centered horizontally, under
/// the label padding and — for a cylinder — under the lid.
fn layout_icon(icon: &Icon, bounds: Bounds, shape: NodeShape) -> LayoutIcon {
    let (width, height) = icon_tile_size(icon);
    let lid = if shape == NodeShape::Cylinder { bounds.height * CYLINDER_LID_RATIO } else { 0.0 };
    let tile = Bounds {
        x: bounds.x + (bounds.width - width) / 2.0,
        y: bounds.y + lid + NODE_LABEL_VERTICAL_PADDING / 2.0,
        width,
        height,
    };
    match icon {
        Icon::Glyph(name) => LayoutIcon::Glyph { name: name.clone(), bounds: tile },
        Icon::Text(text) => LayoutIcon::Text { text: text_icon_metrics(text).0, bounds: tile },
    }
}

/// Move an icon tile with the node or container it belongs to.
fn shifted_icon(icon: &LayoutIcon, x_shift: f64, y_shift: f64) -> LayoutIcon {
    let bounds = match icon {
        LayoutIcon::Glyph { bounds, .. } | LayoutIcon::Text { bounds, .. } => Bounds {
            x: bounds.x + x_shift,
            y: bounds.y + y_shift,
            width: bounds.width,
            height: bounds.height,
        },
    };
    match icon {
        LayoutIcon::Glyph { name, .. } => LayoutIcon::Glyph { name: name.clone(), bounds },
        LayoutIcon::Text { text, .. } => LayoutIcon::Text { text: text.clone(), bounds },
    }
}

pub(crate) fn compute_edge_geometry(
    waypoints: &[Point],
    from_node: Option<&LayoutNode>,
    to_node: Option<&LayoutNode>,
) -> (Option<Point>, Option<Point>, Option<Point>, Option<f64>) {
    if waypoints.len() < 2 {
        return (None, None, None, None);
    }

    let first = waypoints[0];
    let last = waypoints[waypoints.len() - 1];
    let source_approach = waypoints[1];
    let target_approach = waypoints[waypoints.len() - 2];

    let source_boundary = from_node
        .map(|node| boundary_point(first, source_approach, node.bounds, node.shape));
    let target_boundary = to_node
        .map(|node| boundary_point(last, target_approach, node.bounds, node.shape));
    let angle = Some((last.y - target_approach.y).atan2(last.x - target_approach.x));

    let path_end = target_boundary;

    (source_boundary, target_boundary, path_end, angle)
}

fn translate_layout(nodes: &mut [LayoutNode], edges: &mut [LayoutEdge], x_shift: f64, y_shift: f64) {
    for node in nodes {
        node.center.x += x_shift;
        node.center.y += y_shift;
        node.bounds.x += x_shift;
        node.bounds.y += y_shift;
        if let Some(icon) = &node.icon {
            node.icon = Some(shifted_icon(icon, x_shift, y_shift));
        }
    }
    for edge in edges {
        for waypoint in &mut edge.waypoints {
            waypoint.x += x_shift;
            waypoint.y += y_shift;
        }
        for point in [
            &mut edge.label_position,
            &mut edge.source_boundary,
            &mut edge.target_boundary,
            &mut edge.path_end,
            &mut edge.label_anchor,
        ] {
            if let Some(point) = point {
                point.x += x_shift;
                point.y += y_shift;
            }
        }
    }
}

/// Compute layout for a flowchart diagram.
///
/// Takes a `FlowchartAst` directly (not a `DiagramAst`) and a `LayoutConfig`,
/// and returns a `LayoutResult` with positioned nodes and edges.
pub fn layout(fc: &FlowchartAst, config: &LayoutConfig) -> LayoutResult {
    layout_mode(fc, config, false, false, false)
}

pub(crate) fn layout_compound(fc: &FlowchartAst, config: &LayoutConfig) -> LayoutResult {
    layout_mode(fc, config, false, true, false)
}

pub(crate) fn layout_compound_state(fc: &FlowchartAst, config: &LayoutConfig) -> LayoutResult {
    layout_mode(fc, config, false, true, true)
}

/// Treeview and mindmap are ordered rooted forests. Reordering a parent's
/// children by graph barycenter interleaves unrelated subtrees.
pub(crate) fn layout_tree(fc: &FlowchartAst, config: &LayoutConfig) -> LayoutResult {
    layout_mode(fc, config, true, false, false)
}

fn layout_mode(
    fc: &FlowchartAst,
    config: &LayoutConfig,
    ordered_tree: bool,
    compound: bool,
    skip_cyclic_group_ranks: bool,
) -> LayoutResult {
    let h_spacing = config.h_spacing;
    let v_spacing = config.v_spacing;
    let padding = config.padding;
    let is_horizontal = matches!(config.direction, FlowDirection::LR | FlowDirection::RL);

    if fc.nodes.is_empty() {
        return LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None,
            subgraph_boxes: Vec::new(),
            nodes: vec![],
            edges: vec![],
            pie_slices: vec![],
            xy_chart: None,
            sankey: None,
            quadrant_chart: None,
            block_diagram: None,
            kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
            dimensions: Dimensions {
                width: padding * 2.0,
                height: padding * 2.0,
            },
        };
    }

    let node_count = fc.nodes.len();
    let node_ids: Vec<&str> = fc.nodes.iter().map(|n| n.id.as_str()).collect();
    let node_index: std::collections::HashMap<&str, usize> = node_ids
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, i))
        .collect();
    let node_shapes: Vec<NodeShape> = fc.nodes.iter().map(|node| map_shape(&node.shape)).collect();
    let node_labels: Vec<Label> = fc.nodes.iter().map(effective_label).collect();
    let node_label_lines: Vec<Vec<String>> = node_labels.iter().map(|label| wrap_label(label)).collect();
    let node_sizes: Vec<(f64, f64)> = node_label_lines
        .iter()
        .zip(node_shapes.iter().copied())
        .zip(fc.nodes.iter())
        .map(|((lines, shape), node)| node_size(lines, shape, node.icon.as_ref(), config))
        .collect();

    // Build forward adjacency and compute in-degrees
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    let mut in_degree = vec![0usize; node_count];
    for edge in &fc.edges {
        if let (Some(&from), Some(&to)) =
            (node_index.get(edge.from.as_str()), node_index.get(edge.to.as_str()))
        {
            // Skip self-loops
            if from == to {
                continue;
            }
            adj[from].push(to);
            in_degree[to] += 1;
        }
    }

    // Deduplicate adjacency lists (multiple edges between same pair)
    for list in &mut adj {
        list.sort();
        list.dedup();
    }

    // ── Cycle detection via DFS ──────────────────────────────────────
    // Detect back-edges and mark them for exclusion from layering.
    // DFS states: 0 = unvisited, 1 = in-progress, 2 = done
    let mut dfs_state = vec![0u8; node_count];
    let mut is_back_edge: Vec<(usize, usize, bool)> = Vec::new(); // (from, to, is_back)

    fn dfs_cycle(
        node: usize,
        adj: &[Vec<usize>],
        dfs_state: &mut [u8],
        is_back_edge: &mut Vec<(usize, usize, bool)>,
    ) {
        dfs_state[node] = 1; // in-progress
        for &neighbor in &adj[node] {
            match dfs_state[neighbor] {
                0 => {
                    is_back_edge.push((node, neighbor, false));
                    dfs_cycle(neighbor, adj, dfs_state, is_back_edge);
                }
                1 => {
                    // Back-edge: neighbor is an ancestor in the DFS tree
                    is_back_edge.push((node, neighbor, true));
                }
                _ => {
                    // Cross/forward edge — not a back-edge
                    is_back_edge.push((node, neighbor, false));
                }
            }
        }
        dfs_state[node] = 2; // done
    }

    for i in 0..node_count {
        if dfs_state[i] == 0 {
            dfs_cycle(i, &adj, &mut dfs_state, &mut is_back_edge);
        }
    }

    // Build a set of back-edge pairs for quick lookup
    let back_edge_set: std::collections::HashSet<(usize, usize)> = is_back_edge
        .iter()
        .filter(|(_, _, is_back)| *is_back)
        .map(|(from, to, _)| (*from, *to))
        .collect();

    let mut group_ranks = if compound && is_horizontal {
        group_ranks::GroupRanks::build(fc, &node_index, &adj, skip_cyclic_group_ranks)
    } else {
        group_ranks::GroupRanks::default()
    };

    // ── Longest-path layering (excluding back-edges) ─────────────────
    // Build reverse adjacency excluding back-edges
    let mut rev_adj: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    for edge in &fc.edges {
        if let (Some(&from), Some(&to)) =
            (node_index.get(edge.from.as_str()), node_index.get(edge.to.as_str()))
        {
            if from == to {
                continue;
            }
            // Skip back-edges
            if back_edge_set.contains(&(from, to)) {
                continue;
            }
            rev_adj[to].push(from);
        }
    }

    for &(from, to) in &group_ranks.pairs {
        rev_adj[to].push(from);
    }
    // Deduplicate reverse adjacency
    for list in &mut rev_adj {
        list.sort();
        list.dedup();
    }

    let mut layers = vec![0usize; node_count];
    let mut visited = vec![false; node_count];

    fn assign_layers(
        node: usize,
        rev_adj: &[Vec<usize>],
        layers: &mut [usize],
        visited: &mut [bool],
    ) {
        if visited[node] {
            return;
        }
        visited[node] = true;
        for &prev in &rev_adj[node] {
            assign_layers(prev, rev_adj, layers, visited);
            layers[node] = layers[node].max(layers[prev] + 1);
        }
    }

    for i in 0..node_count {
        assign_layers(i, &rev_adj, &mut layers, &mut visited);
    }

    // ── Rank balancing: renumber layers to be contiguous from 0 ──────
    let mut layer_values: Vec<usize> = layers.iter().copied().collect();
    layer_values.sort();
    layer_values.dedup();
    let layer_remap: std::collections::HashMap<usize, usize> = layer_values
        .iter()
        .enumerate()
        .map(|(i, &v)| (v, i))
        .collect();
    for l in &mut layers {
        *l = *layer_remap.get(l).unwrap_or(l);
    }

    // ── Group nodes by layer ─────────────────────────────────────────
    let max_layer = layers.iter().copied().max().unwrap_or(0);
    let mut layer_groups: Vec<Vec<usize>> = vec![Vec::new(); max_layer + 1];
    for (i, &layer) in layers.iter().enumerate() {
        layer_groups[layer].push(i);
    }

    // ── Crossing minimization: barycenter heuristic ──────────────────
    // Build forward adjacency (excluding back-edges) for the heuristic.
    let mut clean_adj: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    for edge in &fc.edges {
        if let (Some(&from), Some(&to)) =
            (node_index.get(edge.from.as_str()), node_index.get(edge.to.as_str()))
        {
            if from == to {
                continue;
            }
            if back_edge_set.contains(&(from, to)) {
                continue;
            }
            clean_adj[from].push(to);
        }
    }
    for &(from, to) in &group_ranks.pairs {
        clean_adj[from].push(to);
    }
    for list in &mut clean_adj {
        list.sort();
        list.dedup();
    }

    // Reverse adjacency for the heuristic
    let mut clean_rev_adj: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    for edge in &fc.edges {
        if let (Some(&from), Some(&to)) =
            (node_index.get(edge.from.as_str()), node_index.get(edge.to.as_str()))
        {
            if from == to {
                continue;
            }
            if back_edge_set.contains(&(from, to)) {
                continue;
            }
            clean_rev_adj[to].push(from);
        }
    }
    for &(from, to) in &group_ranks.pairs {
        clean_rev_adj[to].push(from);
    }
    for list in &mut clean_rev_adj {
        list.sort();
        list.dedup();
    }

    // Barycenter crossing minimization iterations
    let num_layers = layer_groups.len();
    const CROSSING_MIN_ITERATIONS: usize = 3;

    for _iteration in 0..if ordered_tree { 0 } else { CROSSING_MIN_ITERATIONS } {
        // Forward pass: order layer k by barycenter of neighbors in layer k-1
        for k in 1..num_layers {
            let mut prev_position: std::collections::HashMap<usize, f64> =
                std::collections::HashMap::new();
            for (pos, &node_idx) in layer_groups[k - 1].iter().enumerate() {
                prev_position.insert(node_idx, pos as f64);
            }

            let mut barycenters: Vec<(usize, f64)> = Vec::new();
            for &node_idx in &layer_groups[k] {
                let neighbors_in_prev: Vec<usize> = clean_rev_adj[node_idx]
                    .iter()
                    .filter(|&&n| layers[n] == k - 1)
                    .copied()
                    .collect();

                let bary = if neighbors_in_prev.is_empty() {
                    layer_groups[k]
                        .iter()
                        .position(|&n| n == node_idx)
                        .unwrap_or(0) as f64
                } else {
                    let sum: f64 = neighbors_in_prev
                        .iter()
                        .map(|n| prev_position.get(n).copied().unwrap_or(0.0))
                        .sum();
                    sum / neighbors_in_prev.len() as f64
                };
                barycenters.push((node_idx, bary));
            }

            barycenters.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            layer_groups[k] = barycenters.iter().map(|(idx, _)| *idx).collect();
        }

        // Backward pass: order layer k by barycenter of neighbors in layer k+1
        for k in (0..num_layers.saturating_sub(1)).rev() {
            let mut next_position: std::collections::HashMap<usize, f64> =
                std::collections::HashMap::new();
            for (pos, &node_idx) in layer_groups[k + 1].iter().enumerate() {
                next_position.insert(node_idx, pos as f64);
            }

            let mut barycenters: Vec<(usize, f64)> = Vec::new();
            for &node_idx in &layer_groups[k] {
                let neighbors_in_next: Vec<usize> = clean_adj[node_idx]
                    .iter()
                    .filter(|&&n| layers[n] == k + 1)
                    .copied()
                    .collect();

                let bary = if neighbors_in_next.is_empty() {
                    layer_groups[k]
                        .iter()
                        .position(|&n| n == node_idx)
                        .unwrap_or(0) as f64
                } else {
                    let sum: f64 = neighbors_in_next
                        .iter()
                        .map(|n| next_position.get(n).copied().unwrap_or(0.0))
                        .sum();
                    sum / neighbors_in_next.len() as f64
                };
                barycenters.push((node_idx, bary));
            }

            barycenters.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            layer_groups[k] = barycenters.iter().map(|(idx, _)| *idx).collect();
        }
    }

    // ── Assign positions based on direction ──────────────────────────
    // Temporary storage: node index -> center Point
    let mut centers: Vec<Point> = vec![Point { x: 0.0, y: 0.0 }; node_count];

    // Rank size comes from the largest node in that rank. Nodes are positioned
    // one after another on the cross axis, so variable label-driven sizes never
    // overlap and every rank can still be centered against the widest/tallest one.
    let rank_sizes: Vec<f64> = layer_groups
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|&node_idx| {
                    if is_horizontal {
                        node_sizes[node_idx].0
                    } else {
                        node_sizes[node_idx].1
                    }
                })
                .fold(0.0_f64, f64::max)
        })
        .collect();
    let cross_sizes: Vec<f64> = layer_groups
        .iter()
        .map(|group| {
            if group.is_empty() {
                return 0.0;
            }
            group
                .iter()
                .map(|&node_idx| {
                    if is_horizontal {
                        node_sizes[node_idx].1
                    } else {
                        node_sizes[node_idx].0
                    }
                })
                .sum::<f64>()
                + group.len().saturating_sub(1) as f64
                    * if is_horizontal { v_spacing } else { h_spacing }
        })
        .collect();
    let max_cross_size = cross_sizes.iter().copied().fold(0.0_f64, f64::max);

    let h_gaps = group_ranks.horizontal_gaps(&layers, &rank_sizes, h_spacing);
    let mut rank_cursor = padding;
    for (layer_idx, group) in layer_groups.iter().enumerate() {
        let rank_center = rank_cursor + rank_sizes[layer_idx] / 2.0;
        let mut cross_cursor = padding + (max_cross_size - cross_sizes[layer_idx]) / 2.0;

        for &node_idx in group {
            let (width, height) = node_sizes[node_idx];
            if is_horizontal {
                centers[node_idx] = Point {
                    x: rank_center,
                    y: cross_cursor + height / 2.0,
                };
                cross_cursor += height + v_spacing;
            } else {
                centers[node_idx] = Point {
                    x: cross_cursor + width / 2.0,
                    y: rank_center,
                };
                cross_cursor += width + h_spacing;
            }
        }

        rank_cursor += rank_sizes[layer_idx] + if is_horizontal { h_gaps[layer_idx] } else { v_spacing };
    }

    // Reserve disjoint vertical bands for sibling subtrees. Both passes
    // are iterative, linear, and preserve input order even for deep trees.
    if ordered_tree && is_horizontal {
        let mut spans = vec![0.0; node_count];
        for rank in layer_groups.iter().rev() {
            for &i in rank {
                let children = &clean_adj[i];
                let sum = children.iter().map(|&j| spans[j]).sum::<f64>()
                    + children.len().saturating_sub(1) as f64 * v_spacing;
                spans[i] = sum.max(node_sizes[i].1);
            }
        }
        let mut top = vec![0.0; node_count];
        let mut root_cursor = padding;
        for rank in &layer_groups {
            for &i in rank {
                if clean_rev_adj[i].is_empty() {
                    top[i] = root_cursor;
                    root_cursor += spans[i] + v_spacing;
                }
                centers[i].y = top[i] + spans[i] / 2.0;
                let children = &clean_adj[i];
                let sum = children.iter().map(|&j| spans[j]).sum::<f64>()
                    + children.len().saturating_sub(1) as f64 * v_spacing;
                let mut cursor = centers[i].y - sum / 2.0;
                for &j in children {
                    top[j] = cursor;
                    cursor += spans[j] + v_spacing;
                }
            }
        }
    }

    // ── BT/RL reversal ───────────────────────────────────────────────
    if config.direction == FlowDirection::BT {
        // Reverse y: mirror vertically so source is below target
        let max_y = centers.iter().map(|p| p.y).fold(f64::MIN, f64::max);
        for p in &mut centers {
            p.y = max_y - p.y;
        }
    } else if config.direction == FlowDirection::RL {
        // Reverse x: mirror horizontally so source is right of target
        let max_x = centers.iter().map(|p| p.x).fold(f64::MIN, f64::max);
        for p in &mut centers {
            p.x = max_x - p.x;
        }
    }

    let local_directions = if compound {
        local_directions::LocalDirections::place(fc, config, &node_index, &node_sizes, &mut centers, &back_edge_set)
    } else {
        local_directions::LocalDirections::default()
    };

    if compound {
        group_ranks.edge_ids.extend(local_directions.frame_edges.iter().copied());
        compound::separate_compound_members(&fc.subgraphs, &node_index, &mut centers, &node_sizes, is_horizontal);
    }

    // ── Normalize: ensure no node extends beyond left/top boundary ───
    let min_x = centers
        .iter()
        .enumerate()
        .map(|(index, p)| p.x - node_sizes[index].0 / 2.0)
        .fold(f64::MAX, f64::min);
    let min_y = centers
        .iter()
        .enumerate()
        .map(|(index, p)| p.y - node_sizes[index].1 / 2.0)
        .fold(f64::MAX, f64::min);
    if min_x < padding {
        let shift = padding - min_x;
        for p in &mut centers {
            p.x += shift;
        }
    }
    if min_y < padding {
        let shift = padding - min_y;
        for p in &mut centers {
            p.y += shift;
        }
    }

    // ── Build LayoutNodes ────────────────────────────────────────────
    let nodes: Vec<LayoutNode> = fc
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| LayoutNode {
           hidden: false,
            id: node.id.clone(),
            center: centers[i],
            bounds: Bounds::from_center(centers[i], node_sizes[i].0, node_sizes[i].1),
            shape: node_shapes[i],
            label: node_labels[i].clone(),
            label_lines: node_label_lines[i].clone(),
            style: node.style.clone(),
            usecase: None,
            icon: node.icon.as_ref().map(|icon| layout_icon(
                icon,
                Bounds::from_center(centers[i], node_sizes[i].0, node_sizes[i].1),
                node_shapes[i],
            )),
        })
        .collect();

    // ── Compute bounding extremes before edge routing ─────────────────
    let max_x = centers
        .iter()
        .enumerate()
        .map(|(index, p)| p.x + node_sizes[index].0 / 2.0)
        .fold(0.0_f64, f64::max);
    let max_y = centers
        .iter()
        .enumerate()
        .map(|(index, p)| p.y + node_sizes[index].1 / 2.0)
        .fold(0.0_f64, f64::max);
    let min_y = centers
        .iter()
        .enumerate()
        .map(|(index, p)| p.y - node_sizes[index].1 / 2.0)
        .fold(f64::MAX, f64::min);

    // Route offset for back-edges: beyond the diagram boundary.
    // Only computed/used when back-edges exist.
    let has_back_edges = !back_edge_set.is_empty();
    let route_x = max_x + h_spacing * 0.75;
    let route_y = min_y - v_spacing * 0.75;

    // ── Build LayoutEdges ────────────────────────────────────────────
    let edges: Vec<LayoutEdge> = fc
        .edges
        .iter()
        .enumerate()
        .map(|(index, edge)| {
            let from_idx_opt = node_index.get(edge.from.as_str()).copied();
            let to_idx_opt = node_index.get(edge.to.as_str()).copied();
            let from_center = from_idx_opt.map(|idx| centers[idx]);
            let to_center = to_idx_opt.map(|idx| centers[idx]);

            let waypoints = match (from_center, to_center, from_idx_opt, to_idx_opt) {
                (Some(from), Some(to), Some(from_idx), Some(to_idx)) => {
                    let is_back = back_edge_set.contains(&(from_idx, to_idx));

                    if let Some(local) = local_directions.route(index, from) {
                        local
                    } else if is_back {
                        // Back-edge: route around the side of the diagram
                        if is_horizontal {
                            // LR/RL: route above the diagram, then approach the target
                            // on the horizontal flow axis. This keeps the terminal tangent
                            // horizontal instead of making an arrow enter vertically.
                            let target_width = node_sizes[to_idx].0;
                            let approach_direction = if from.x >= to.x { 1.0 } else { -1.0 };
                            let target_entry = Point {
                                x: to.x + approach_direction * (target_width / 2.0 + h_spacing * 0.35),
                                y: to.y,
                            };
                            vec![
                                from,
                                Point { x: from.x, y: route_y },
                                Point { x: target_entry.x, y: route_y },
                                target_entry,
                                to,
                            ]
                        } else {
                            // TB/BT: route to the right side, then approach the target
                            // on the vertical flow axis. This keeps the terminal tangent
                            // vertical instead of making an arrow lie sideways into a node.
                            let target_height = node_sizes[to_idx].1;
                            let approach_direction = if from.y >= to.y { 1.0 } else { -1.0 };
                            let target_entry = Point {
                                x: to.x,
                                y: to.y + approach_direction * (target_height / 2.0 + v_spacing * 0.35),
                            };
                            vec![
                                from,
                                Point { x: route_x, y: from.y },
                                Point { x: route_x, y: target_entry.y },
                                target_entry,
                                to,
                            ]
                        }
                    } else {
                        let from_layer = layers[from_idx];
                        let to_layer = layers[to_idx];

                        if (to_layer as isize - from_layer as isize).abs() > 1 {
                            // Cross-rank edge: insert midpoint
                            let mid = Point {
                                x: (from.x + to.x) / 2.0,
                                y: (from.y + to.y) / 2.0,
                            };
                            vec![from, mid, to]
                        } else {
                            vec![from, to]
                        }
                    }
                }
                _ => vec![],
            };

            let label_position = if let (Some(from), Some(to)) = (from_center, to_center) {
                if waypoints.len() > 2 {
                    // For back-edges or multi-waypoint edges, place label at the
                    // midpoint of the routing segment (the outer segment)
                    let mid_idx = waypoints.len() / 2;
                    Some(Point {
                        x: (waypoints[mid_idx - 1].x + waypoints[mid_idx].x) / 2.0,
                        y: (waypoints[mid_idx - 1].y + waypoints[mid_idx].y) / 2.0,
                    })
                } else {
                    Some(Point {
                        x: (from.x + to.x) / 2.0,
                        y: (from.y + to.y) / 2.0,
                    })
                }
            } else {
                None
            };

            let style = map_edge_style(&edge.style);
            let label_lines = edge.label.as_deref().map(wrap_label);
            let from_node = from_idx_opt.map(|idx| &nodes[idx]);
            let to_node = to_idx_opt.map(|idx| &nodes[idx]);
            let (source_boundary, target_boundary, path_end, final_tangent_angle) =
                compute_edge_geometry(&waypoints, from_node, to_node);

            LayoutEdge {
                from: edge.from.clone(),
                to: edge.to.clone(),
                waypoints,
                label: edge.label.clone(),
                label_lines,
                label_position,
                style,
                c4_label_color: None, c4_label_offset: None, c4_slide_label: false, stroke_color: None,
                stroke_width: None,
                stroke_dasharray: None,
                start_marker: edge.start_marker.as_ref().map(map_edge_marker),
                end_marker: edge.end_marker.as_ref().map(map_edge_marker),
                source_boundary,
                target_boundary,
                path_end,
                final_tangent_angle,
                label_anchor: label_position,
                source_group: false,
                target_group: false,
                geometry_version: GEOMETRY_VERSION,
            }
        })
        .collect();

    // ── Compute final dimensions ─────────────────────────────────────
    // Expand dimensions and shift coordinates to accommodate back-edge routing.
    // Only applies when back-edges exist; otherwise, dimensions remain unchanged.
    let (mut final_nodes, mut final_edges, mut final_width, mut final_height) = if has_back_edges {
        // For LR/RL, route_y goes above the topmost node. Since coordinates
        // must stay positive, shift everything down if route_y < padding.
        let y_shift = if is_horizontal && route_y < padding {
            padding - route_y
        } else {
            0.0
        };

        let mut shifted_nodes = nodes;
        let mut shifted_edges = edges;

        if y_shift > 0.0 {
            translate_layout(&mut shifted_nodes, &mut shifted_edges, 0.0, y_shift);
        }

        let width = if !is_horizontal {
            // TB/BT: route_x extends to the right
            (max_x + padding).max(route_x + h_spacing * 0.25 + padding)
        } else {
            max_x + padding
        };
        let height = max_y + y_shift + padding;

        (shifted_nodes, shifted_edges, width, height)
    } else {
        let width = max_x + padding;
        let height = max_y + padding;
        (nodes, edges, width, height)
    };

    // Edge labels are rendered by the TypeScript SVG layer, but their bounds are
    // layout-owned so the root viewport must reserve room for them here.
    let mut label_min_x = f64::MAX;
    let mut label_min_y = f64::MAX;
    let mut label_max_x = f64::MIN;
    let mut label_max_y = f64::MIN;
    for edge in &final_edges {
        if let (Some(lines), Some(anchor)) = (edge.label_lines.as_deref(), edge.label_anchor) {
            let (width, height) = label_size(
                lines,
                DEFAULT_EDGE_LABEL_FONT_SIZE,
                EDGE_LABEL_LINE_HEIGHT,
                EDGE_LABEL_HORIZONTAL_PADDING,
                EDGE_LABEL_VERTICAL_PADDING,
            );
            label_min_x = label_min_x.min(anchor.x - width / 2.0);
            label_max_x = label_max_x.max(anchor.x + width / 2.0);
            label_min_y = label_min_y.min(anchor.y - height / 2.0);
            label_max_y = label_max_y.max(anchor.y + height / 2.0);
        }
    }

    if label_min_x.is_finite() {
        let x_shift = (padding - label_min_x).max(0.0);
        let y_shift = (padding - label_min_y).max(0.0);
        if x_shift > 0.0 || y_shift > 0.0 {
            translate_layout(&mut final_nodes, &mut final_edges, x_shift, y_shift);
            final_width += x_shift;
            final_height += y_shift;
        }
        final_width = final_width.max(label_max_x + x_shift + padding);
        final_height = final_height.max(label_max_y + y_shift + padding);
    }

    // ── Subgraph containers ───────────────────────────────────────────
    // Compute container boxes bottom-up from member bounds, fit the canvas,
    // and resolve edges whose endpoints are container ids.
    let mut subgraph_boxes = layout_subgraph_boxes(&fc.subgraphs, &final_nodes);
    for b in &mut subgraph_boxes {
        if local_directions.applied.contains(&b.id) {
            b.unapplied_direction = None;
        } else if local_directions.member_inherited.contains(&b.id) {
            b.member_direction_inherited = b.unapplied_direction.take();
        }
    }
    let container_shift_x = subgraph_boxes.iter().map(|box_item| box_item.bounds.x).fold(f64::MAX, f64::min);
    let container_shift_y = subgraph_boxes.iter().map(|box_item| box_item.bounds.y).fold(f64::MAX, f64::min);
    if container_shift_x.is_finite() && (container_shift_x < padding || container_shift_y < padding) {
        let x_shift = (padding - container_shift_x).max(0.0);
        let y_shift = (padding - container_shift_y).max(0.0);
        translate_layout(&mut final_nodes, &mut final_edges, x_shift, y_shift);
        for box_item in &mut subgraph_boxes {
            box_item.bounds.x += x_shift;
            box_item.bounds.y += y_shift;
            if let Some(icon) = &box_item.icon {
                box_item.icon = Some(shifted_icon(icon, x_shift, y_shift));
            }
        }
        final_width += x_shift;
        final_height += y_shift;
    }
    // A container box reaches past its member nodes (padding and the title
    // strip), so the diagram is sized around the boxes too. Without this the
    // bottom border of a box whose members sit lowest is cut off by the
    // viewport, and every nested level pushes it further out.
    for box_item in &subgraph_boxes {
        final_width = final_width.max(box_item.bounds.x + box_item.bounds.width + padding);
        final_height = final_height.max(box_item.bounds.y + box_item.bounds.height + padding);
    }

    finalize_flowchart_result(subgraph_boxes, final_nodes, final_edges, final_width, final_height, fc, &group_ranks.edge_ids)
}

/// Apply `linkStyle` overrides, synthesize hidden container endpoint nodes for
/// edges that reference subgraph ids, and assemble the final layout result.
fn finalize_flowchart_result(
    subgraph_boxes: Vec<LayoutSubgraphBox>,
    mut final_nodes: Vec<LayoutNode>,
    mut final_edges: Vec<LayoutEdge>,
    mut final_width: f64,
    mut final_height: f64,
    fc: &FlowchartAst,
    ranked_group_edges: &std::collections::HashSet<usize>,
) -> LayoutResult {
    // Hidden nodes for edges whose endpoints are container ids.
    let node_ids: std::collections::HashSet<&str> = final_nodes.iter().map(|node| node.id.as_str()).collect();
    let mut container_bounds: std::collections::HashMap<String, Bounds> = std::collections::HashMap::new();
    for box_item in &subgraph_boxes {
        container_bounds.insert(box_item.id.clone(), box_item.bounds);
    }
    let mut hidden_nodes: Vec<LayoutNode> = Vec::new();
    for edge in &mut final_edges {
        for endpoint in [&mut edge.from, &mut edge.to] {
            if let Some(bounds) = container_bounds.get(endpoint.as_str()) {
                if !node_ids.contains(endpoint.as_str())
                    && !hidden_nodes.iter().any(|node| &node.id == endpoint)
                {
                    hidden_nodes.push(LayoutNode {
                        id: endpoint.clone(),
                        center: Point { x: bounds.x + bounds.width / 2.0, y: bounds.y + bounds.height / 2.0 },
                        bounds: *bounds,
                        shape: NodeShape::Rectangle,
                        label: Label::default(),
                        label_lines: vec![],
                        style: None,
                        hidden: true,
                        icon: None, usecase: None,
                    });
                }
            }
        }
    }
    if !hidden_nodes.is_empty() {
        final_nodes.extend(hidden_nodes);
        // Straight-line geometry for edges touching containers, since the
        // regular router ran before the containers existed as nodes.
        let lookup: std::collections::HashMap<&str, &LayoutNode> =
            final_nodes.iter().map(|node| (node.id.as_str(), node)).collect();
        for (index, edge) in final_edges.iter_mut().enumerate() {
            let from_exists = lookup.contains_key(edge.from.as_str());
            let to_exists = lookup.contains_key(edge.to.as_str());
            let from_is_container = container_bounds.contains_key(&edge.from);
            let to_is_container = container_bounds.contains_key(&edge.to);
            if !(from_is_container || to_is_container) || !from_exists || !to_exists {
                continue;
            }
            let from_node = lookup.get(edge.from.as_str()).copied();
            let to_node = lookup.get(edge.to.as_str()).copied();
            if let (Some(from_node), Some(to_node)) = (from_node, to_node) {
                let waypoints = vec![from_node.center, to_node.center];
                let (source_boundary, target_boundary, path_end, final_tangent_angle) =
                    compute_edge_geometry(&waypoints, Some(from_node), Some(to_node));
                edge.waypoints = waypoints;
                edge.source_boundary = source_boundary;
                edge.target_boundary = target_boundary;
                edge.path_end = path_end;
                edge.final_tangent_angle = final_tangent_angle;
                if ranked_group_edges.contains(&index) {
                    // Frame centers can be deep inside a large group. Put
                    // the caption between the real boundary ports instead.
                    if let (Some(start), Some(end)) = (source_boundary, target_boundary) {
                        edge.label_anchor = Some(Point { x: (start.x + end.x) / 2.0, y: (start.y + end.y) / 2.0 });
                    }
                } else if edge.label_anchor.is_none() {
                    edge.label_anchor = Some(Point {
                        x: (from_node.center.x + to_node.center.x) / 2.0,
                        y: (from_node.center.y + to_node.center.y) / 2.0,
                    });
                }
            }
        }
        final_width = final_width.max(padding_for(&final_nodes));
        final_height = final_height.max(padding_for_height(&final_nodes));
    }

    // linkStyle overrides apply by edge declaration order.
    if !fc.link_styles.is_empty() {
        for (index, edge) in final_edges.iter_mut().enumerate() {
            for link_style in &fc.link_styles {
                if link_style.targets_default || link_style.indices.contains(&index) {
                    if let Some(stroke) = &link_style.style.stroke {
                        edge.stroke_color = Some(stroke.clone());
                    }
                    if let Some(width) = &link_style.style.stroke_width {
                        edge.stroke_width = Some(width.clone());
                    }
                    if let Some(dasharray) = &link_style.style.stroke_dasharray {
                        edge.stroke_dasharray = Some(dasharray.clone());
                    }
                }
            }
        }
    }

    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None,
        subgraph_boxes,
        nodes: final_nodes,
        edges: final_edges,
        pie_slices: vec![],
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
        dimensions: Dimensions {
            width: final_width,
            height: final_height,
        },
    }
}

fn padding_for(nodes: &[LayoutNode]) -> f64 {
    nodes.iter().map(|node| node.bounds.x + node.bounds.width).fold(0.0_f64, f64::max) + 40.0
}

fn padding_for_height(nodes: &[LayoutNode]) -> f64 {
    nodes.iter().map(|node| node.bounds.y + node.bounds.height).fold(0.0_f64, f64::max) + 40.0
}

fn container_bounds(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Bounds {
    Bounds {
        x: min_x - CONTAINER_PADDING,
        y: min_y - CONTAINER_TITLE_STRIP,
        width: (max_x - min_x) + CONTAINER_PADDING * 2.0,
        height: (max_y - min_y) + CONTAINER_PADDING * 2.0 + CONTAINER_TITLE_STRIP,
    }
}

/// Compute subgraph container boxes bottom-up from member node bounds.
fn layout_subgraph_boxes(
    subgraphs: &[xmermaid_parser::ast::Subgraph],
    nodes: &[LayoutNode],
) -> Vec<LayoutSubgraphBox> {
    const TITLE_ICON_INSET: f64 = 8.0;

    let mut boxes = Vec::new();
    for subgraph in subgraphs {
        let child_boxes = layout_subgraph_boxes(&subgraph.subgraphs, nodes);
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;
        for node in nodes {
            if node.hidden || !subgraph.nodes.contains(&node.id) {
                continue;
            }
            min_x = min_x.min(node.bounds.x);
            min_y = min_y.min(node.bounds.y);
            max_x = max_x.max(node.bounds.x + node.bounds.width);
            max_y = max_y.max(node.bounds.y + node.bounds.height);
        }
        for child in &child_boxes {
            min_x = min_x.min(child.bounds.x);
            min_y = min_y.min(child.bounds.y);
            max_x = max_x.max(child.bounds.x + child.bounds.width);
            max_y = max_y.max(child.bounds.y + child.bounds.height);
        }
        // MAX and MIN are finite sentinels. An empty group has no frame:
        // subtracting its sentinels produces -Infinity in exported SVG.
        if min_x <= max_x && min_y <= max_y {
            let bounds = container_bounds(min_x, min_y, max_x, max_y);
            let (x, y) = (bounds.x, bounds.y);
            // A glyph icon sits at the start of the title strip; the renderer
            // starts the title text after it.
            let icon = match subgraph.icon.as_ref() {
                Some(Icon::Glyph(name)) => Some(LayoutIcon::Glyph {
                    name: name.clone(),
                    bounds: Bounds {
                        x: x + TITLE_ICON_INSET,
                        y: y + TITLE_ICON_INSET,
                        width: SUBGRAPH_ICON_SIZE,
                        height: SUBGRAPH_ICON_SIZE,
                    },
                }),
                _ => None,
            };
            let mut member_ids = subgraph.nodes.clone();
            member_ids.extend(child_boxes.iter().flat_map(|child| child.member_ids.iter().cloned()));
            member_ids.sort_unstable();
            member_ids.dedup();
            boxes.push(LayoutSubgraphBox {
                id: subgraph.id.clone().unwrap_or_else(|| subgraph.title.as_str().to_string()),
                label: subgraph.title.clone(),
                bounds,
                member_ids,
                unapplied_direction: subgraph.direction,
                member_direction_inherited: None,
                icon,
            });
        }
        boxes.extend(child_boxes);
    }
    boxes
}

#[cfg(test)]
mod tests {
    use super::*;
    use xmermaid_parser::parse;

    fn layout_from_dsl(dsl: &str) -> LayoutResult {
        let ast = parse(dsl).unwrap();
        match &ast {
            xmermaid_parser::ast::DiagramAst::Flowchart(fc) => {
                let mut config = LayoutConfig::default();
                config.direction = match fc.direction {
                    xmermaid_parser::ast::FlowDirection::TD => FlowDirection::TB,
                    xmermaid_parser::ast::FlowDirection::BT => FlowDirection::BT,
                    xmermaid_parser::ast::FlowDirection::LR => FlowDirection::LR,
                    xmermaid_parser::ast::FlowDirection::RL => FlowDirection::RL,
                };
                layout(fc, &config)
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_single_node() {
        let result = layout_from_dsl("graph TD\n  A");
        assert_eq!(result.nodes.len(), 1);
        assert_eq!(result.nodes[0].id, "A");
        // Bare node IDs are user-visible labels when no explicit label is supplied.
        assert_eq!(result.nodes[0].label, "A");
        assert!(result.dimensions.width > 0.0);
        assert!(result.dimensions.height > 0.0);
    }

    #[test]
    fn test_circle_edge_geometry_ends_on_the_circle() {
        let result = layout_from_dsl("graph LR\n  A[Start] --> B((Circle))");
        let circle = result.nodes.iter().find(|node| node.id == "B").unwrap();
        let edge = result.edges.first().unwrap();
        let target = edge.target_boundary.unwrap();

        assert_eq!(circle.shape, NodeShape::Circle);
        assert!(
            (target.x - (circle.center.x - circle.bounds.width.min(circle.bounds.height) / 2.0)).abs()
                < f64::EPSILON,
            "arrow tip must meet the rendered circle boundary",
        );
        assert!((target.y - circle.center.y).abs() < f64::EPSILON);
    }

    #[test]
    fn test_long_node_labels_expand_their_bounds_and_viewport() {
        let label = "A label long enough to exceed the default node width without clipping";
        let result = layout_from_dsl(&format!("graph TD\n  A[{label}]"));
        let node = result.nodes.first().unwrap();

        assert!(node.bounds.width > LayoutConfig::default().node_width);
        assert!(node.bounds.right() + LayoutConfig::default().padding <= result.dimensions.width);
    }

    #[test]
    fn test_explicit_label_line_breaks_are_preserved() {
        let result = layout_from_dsl("graph TD\n  A[First\r\nSecond]");
        let node = result.nodes.first().unwrap();

        assert_eq!(node.label_lines, vec!["First", "Second"]);
        assert!(node.bounds.height > LayoutConfig::default().node_height);
    }

    #[test]
    fn test_zwj_emoji_label_uses_one_visible_glyph_width_per_emoji() {
        let result = layout_from_dsl("graph TD\n  A[👩‍💻👩‍💻👩‍💻👩‍💻]");
        let node = result.nodes.first().unwrap();

        assert_eq!(node.bounds.width, LayoutConfig::default().node_width);
    }

    #[test]
    fn test_extreme_node_labels_have_bounded_layout_dimensions() {
        let label = "W".repeat(50_000);
        let result = layout_from_dsl(&format!("graph TD\n  A[{label}]"));
        let node = result.nodes.first().unwrap();

        assert!(node.bounds.width <= 1_000.0);
        assert!(node.bounds.height <= 1_000.0);
        assert!(result.dimensions.width <= 1_200.0);
        assert!(result.dimensions.height <= 1_200.0);
    }

    #[test]
    fn test_long_edge_labels_stay_inside_the_layout_viewport() {
        let label = "wide edge label ".repeat(20);
        let result = layout_from_dsl(&format!("graph TD\n  A -->|{label}| B"));
        let edge = result.edges.first().unwrap();
        let anchor = edge.label_anchor.unwrap();
        let rendered_line = &edge.label_lines.as_ref().unwrap()[0];
        let estimated_width = visible_glyph_width(rendered_line) * 12.0 + 8.0;

        assert!(anchor.x - estimated_width / 2.0 >= LayoutConfig::default().padding);
        assert!(anchor.x + estimated_width / 2.0 <= result.dimensions.width - LayoutConfig::default().padding);
    }

    #[test]
    fn test_two_nodes_vertical() {
        let result = layout_from_dsl("graph TD\n  A-->B");
        assert_eq!(result.nodes.len(), 2);
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = result.nodes.iter().find(|n| n.id == "B").unwrap();
        assert!(a.center.y < b.center.y, "A should be above B in TD");
    }

    #[test]
    fn test_two_nodes_horizontal() {
        let result = layout_from_dsl("graph LR\n  A-->B");
        assert_eq!(result.nodes.len(), 2);
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = result.nodes.iter().find(|n| n.id == "B").unwrap();
        assert!(a.center.x < b.center.x, "A should be left of B in LR");
    }

    #[test]
    fn test_diamond_topology() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  A-->C\n  B-->D\n  C-->D");
        assert_eq!(result.nodes.len(), 4);
        assert_eq!(result.edges.len(), 4);
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let d = result.nodes.iter().find(|n| n.id == "D").unwrap();
        assert!(a.center.y < d.center.y, "A should be above D");
    }

    #[test]
    fn test_self_loop_excluded() {
        let result = layout_from_dsl("graph TD\n  A-->A\n  A-->B");
        assert_eq!(result.nodes.len(), 2);
        // Self-loop edge should still be in edges
        assert_eq!(result.edges.len(), 2);
    }

    #[test]
    fn test_node_bounds_contain_center() {
        let result = layout_from_dsl("graph TD\n  A[Hello]-->B[World]");
        for node in &result.nodes {
            assert!(node.bounds.x <= node.center.x);
            assert!(node.bounds.y <= node.center.y);
            assert!(node.center.x <= node.bounds.x + node.bounds.width);
            assert!(node.center.y <= node.bounds.y + node.bounds.height);
        }
    }

    #[test]
    fn test_no_negative_coordinates() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C\n  C-->D");
        for node in &result.nodes {
            assert!(node.center.x > 0.0, "Node {} has negative x", node.id);
            assert!(node.center.y > 0.0, "Node {} has negative y", node.id);
        }
    }

    #[test]
    fn test_dimensions_encompass_all_nodes() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C");
        for node in &result.nodes {
            assert!(
                node.center.x + node.bounds.width / 2.0 <= result.dimensions.width,
                "Node {} right edge exceeds width",
                node.id
            );
            assert!(
                node.center.y + node.bounds.height / 2.0 <= result.dimensions.height,
                "Node {} bottom edge exceeds height",
                node.id
            );
        }
    }

    #[test]
    fn test_edge_waypoints() {
        let result = layout_from_dsl("graph TD\n  A-->B");
        assert_eq!(result.edges.len(), 1);
        let edge = &result.edges[0];
        assert_eq!(edge.from, "A");
        assert_eq!(edge.to, "B");
        assert!(edge.waypoints.len() >= 2);
    }

    #[test]
    fn test_custom_config() {
        let ast = parse("graph TD\n  A-->B").unwrap();
        let fc = match &ast {
            xmermaid_parser::ast::DiagramAst::Flowchart(fc) => fc,
            _ => panic!("Expected Flowchart"),
        };
        let config = LayoutConfig {
            node_width: 200.0,
            node_height: 80.0,
            h_spacing: 120.0,
            v_spacing: 140.0,
            padding: 30.0,
            direction: FlowDirection::TB,
        };

        let result = layout(fc, &config);
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = result.nodes.iter().find(|n| n.id == "B").unwrap();

        assert_eq!(a.bounds.width, 200.0);
        assert_eq!(a.bounds.height, 80.0);
        assert_eq!(b.center.y - a.center.y, 220.0);
    }

    #[test]
    fn test_same_rank_uniform_spacing() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  A-->C\n  A-->D");
        let mut children: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.id == "B" || n.id == "C" || n.id == "D")
            .collect();
        children.sort_by(|a, b| a.center.x.partial_cmp(&b.center.x).unwrap());

        assert_eq!(children.len(), 3);
        assert_eq!(children[0].center.y, children[1].center.y);
        assert_eq!(children[1].center.y, children[2].center.y);

        let first_gap = children[1].center.x - children[0].center.x;
        let second_gap = children[2].center.x - children[1].center.x;
        assert_eq!(first_gap, second_gap);
    }

    #[test]
    fn test_cross_rank_edge_has_midpoint() {
        let result = layout_from_dsl("graph TD\n  A-->B-->C\n  A-->C");
        // A-->C is a cross-rank edge (skips B's layer)
        let ac_edge = result.edges.iter().find(|e| e.from == "A" && e.to == "C").unwrap();
        assert_eq!(ac_edge.waypoints.len(), 3, "Cross-rank edge should have midpoint");
    }

    #[test]
    fn test_shape_mapping() {
        let result = layout_from_dsl("graph TD\n  A[rect] B(rounded) C((circle))");
        assert_eq!(result.nodes[0].shape, NodeShape::Rectangle);
        assert_eq!(result.nodes[1].shape, NodeShape::RoundedRect);
        assert_eq!(result.nodes[2].shape, NodeShape::Circle);
    }

    #[test]
    fn test_empty_flowchart() {
        let result = layout_from_dsl("graph TD");
        assert_eq!(result.nodes.len(), 0);
        assert_eq!(result.edges.len(), 0);
    }

    #[test]
    fn test_bt_direction() {
        let result = layout_from_dsl("graph BT\n  A-->B");
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = result.nodes.iter().find(|n| n.id == "B").unwrap();
        assert!(a.center.y > b.center.y, "A should be below B in BT");
    }

    #[test]
    fn test_rl_direction() {
        let result = layout_from_dsl("graph RL\n  A-->B");
        let a = result.nodes.iter().find(|n| n.id == "A").unwrap();
        let b = result.nodes.iter().find(|n| n.id == "B").unwrap();
        assert!(a.center.x > b.center.x, "A should be right of B in RL");
    }

    #[test]
    fn test_back_edge_routes_around_right_side_tb() {
        // A-->B-->C-->A creates a back-edge from C to A
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C\n  C-->A");
        let back_edge = result.edges.iter().find(|e| e.from == "C" && e.to == "A").unwrap();
        // Back-edge keeps its outer routing points and ends with a vertical target entry.
        assert_eq!(back_edge.waypoints.len(), 5, "Back-edge should have an axis-aligned target entry");

        let from = back_edge.waypoints[0];
        let wp1 = back_edge.waypoints[1];
        let wp2 = back_edge.waypoints[2];
        let entry = back_edge.waypoints[3];
        let to = back_edge.waypoints[4];

        // The routing waypoints should be to the right of all nodes
        let max_node_x = result.nodes.iter().map(|n| n.center.x).fold(f64::MIN, f64::max);
        assert!(wp1.x > max_node_x, "Route waypoint x should be beyond rightmost node");
        assert!(wp2.x > max_node_x, "Route waypoint x should be beyond rightmost node");

        // The target entry keeps the final segment vertical.
        assert_eq!(wp1.y, from.y, "First route point should be at from.y");
        assert_eq!(entry.x, to.x, "Target entry should share the target axis");
        assert_ne!(entry.y, to.y, "Target entry should sit outside the target node");
    }

    #[test]
    fn test_vertical_back_edge_enters_the_target_on_the_flow_axis() {
        for (direction, approaches_from_below) in [("TD", true), ("BT", false)] {
            let result = layout_from_dsl(&format!("graph {direction}\n  A-->B\n  B-->C\n  C-->A"));
            let back_edge = result.edges.iter().find(|edge| edge.from == "C" && edge.to == "A").unwrap();
            let target = result.nodes.iter().find(|node| node.id == "A").unwrap();
            let approach = back_edge.waypoints[back_edge.waypoints.len() - 2];
            let endpoint = back_edge.waypoints[back_edge.waypoints.len() - 1];

            assert_eq!(endpoint, target.center);
            assert_eq!(approach.x, target.center.x, "back-edge should enter a vertical chart on the target axis");
            assert_eq!(approaches_from_below, approach.y > endpoint.y, "{direction} should enter from the side where the route arrives");
            assert!(back_edge.final_tangent_angle.unwrap().cos().abs() < 1e-10, "terminal tangent should be vertical");
        }
    }

    #[test]
    fn test_back_edge_routes_above_lr() {
        // A-->B-->C-->A creates a back-edge from C to A
        let result = layout_from_dsl("graph LR\n  A-->B\n  B-->C\n  C-->A");
        let back_edge = result.edges.iter().find(|e| e.from == "C" && e.to == "A").unwrap();
        assert_eq!(back_edge.waypoints.len(), 5, "Back-edge should have an axis-aligned target entry");

        let from = back_edge.waypoints[0];
        let wp1 = back_edge.waypoints[1];
        let wp2 = back_edge.waypoints[2];
        let entry = back_edge.waypoints[3];
        let to = back_edge.waypoints[4];

        // The routing waypoints should be above all nodes
        let min_node_y = result.nodes.iter().map(|n| n.center.y).fold(f64::MAX, f64::min);
        assert!(wp1.y < min_node_y, "Route waypoint y should be above topmost node");
        assert!(wp2.y < min_node_y, "Route waypoint y should be above topmost node");

        // The outer routing waypoint preserves the source axis, while the final
        // entry preserves the target axis for a horizontal terminal tangent.
        assert_eq!(wp1.x, from.x, "First route point should be at from.x");
        assert_eq!(entry.y, to.y, "Target entry should share the target axis");
        assert_ne!(entry.x, to.x, "Target entry should sit outside the target node");
    }

    #[test]
    fn test_horizontal_back_edge_enters_the_target_on_the_flow_axis() {
        for (direction, approaches_from_right) in [("LR", true), ("RL", false)] {
            let result = layout_from_dsl(&format!("graph {direction}\n  A-->B\n  B-->C\n  C-->A"));
            let back_edge = result.edges.iter().find(|edge| edge.from == "C" && edge.to == "A").unwrap();
            let target = result.nodes.iter().find(|node| node.id == "A").unwrap();
            let approach = back_edge.waypoints[back_edge.waypoints.len() - 2];
            let endpoint = back_edge.waypoints[back_edge.waypoints.len() - 1];

            assert_eq!(back_edge.waypoints.len(), 5, "back-edge should include an axis-aligned target entry");
            assert_eq!(endpoint, target.center);
            assert_eq!(approach.y, target.center.y, "back-edge should enter a horizontal chart on the target axis");
            assert_eq!(approaches_from_right, approach.x > endpoint.x, "{direction} should enter from the side where the route arrives");
            assert!(back_edge.final_tangent_angle.unwrap().sin().abs() < 1e-10, "terminal tangent should be horizontal");
        }
    }

    #[test]
    fn test_forward_edge_not_routed_as_back_edge() {
        // A-->B is a normal forward edge, should have 2 waypoints
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C\n  C-->A");
        let forward_edge = result.edges.iter().find(|e| e.from == "A" && e.to == "B").unwrap();
        assert!(forward_edge.waypoints.len() <= 3, "Forward edge should not be routed as back-edge");
    }

    #[test]
    fn test_back_edge_dimensions_expand_tb() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C\n  C-->A");
        // All waypoints should fit within the diagram dimensions
        for edge in &result.edges {
            for wp in &edge.waypoints {
                assert!(
                    wp.x <= result.dimensions.width,
                    "Waypoint x={} exceeds width={}",
                    wp.x,
                    result.dimensions.width
                );
            }
        }
    }

    #[test]
    fn test_back_edge_no_negative_coordinates() {
        let result = layout_from_dsl("graph TD\n  A-->B\n  B-->C\n  C-->A");
        for edge in &result.edges {
            for wp in &edge.waypoints {
                assert!(wp.x > 0.0, "Waypoint has negative x");
                assert!(wp.y > 0.0, "Waypoint has negative y");
            }
        }
    }
}
