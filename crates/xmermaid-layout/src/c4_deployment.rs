use crate::types::{Bounds, LayoutConfig, LayoutResult, Point};
use std::collections::{HashMap, HashSet};
use xmermaid_parser::ast::{C4Ast, C4Boundary, C4LayoutRows};

const SCOPE_X: f64 = 18.0;
const SCOPE_TOP: f64 = 32.0;
const SCOPE_BOTTOM: f64 = 18.0;

#[derive(Default)]
struct Block {
    width: f64,
    height: f64,
    nodes: Vec<(String, Point)>,
    frames: Vec<(String, Bounds)>,
}

impl Block {
    fn shift(&mut self, dx: f64, dy: f64) {
        for (_, p) in &mut self.nodes { p.x += dx; p.y += dy; }
        for (_, b) in &mut self.frames { b.x += dx; b.y += dy; }
    }
}

fn intersects(a: &Bounds, b: &Bounds) -> bool {
    a.x + 1.0 < b.x + b.width && b.x + 1.0 < a.x + a.width
        && a.y + 1.0 < b.y + b.height && b.y + 1.0 < a.y + a.height
}

fn owned<'a>(boundary: &'a C4Boundary, ids: &mut HashSet<&'a str>) {
    ids.extend(boundary.elements.iter().map(String::as_str));
    for child in &boundary.boundaries { owned(child, ids); }
}

fn conflicts(children: &[C4Boundary], layout: &LayoutResult, old: &HashMap<&str, Bounds>) -> bool {
    for (index, child) in children.iter().enumerate() {
        let Some(bounds) = old.get(child.id.as_str()) else { continue; };
        let mut parts = HashSet::new();
        owned(child, &mut parts);
        if layout.nodes.iter().any(|node| !node.hidden && !parts.contains(node.id.as_str()) && intersects(bounds, &node.bounds))
            || children[index+1..].iter().filter_map(|peer|old.get(peer.id.as_str())).any(|other| intersects(bounds, other))
            || conflicts(&child.boundaries, layout, old)
        { return true; }
    }
    false
}

fn combine(mut parts: Vec<Block>, gap: f64) -> Block {
    let mut result = Block::default();
    let widest = parts.iter().map(|b| b.width).fold(0.0_f64, f64::max);
    let area = parts.iter().map(|b| (b.width + gap) * (b.height + gap)).sum::<f64>();
    let budget = widest.max(1.17 * area.sqrt() - gap);
    let (mut x, mut y, mut row_height) = (0.0_f64, 0.0_f64, 0.0_f64);
    for part in &mut parts {
        if x > 0.0 && x + part.width > budget {
            y += row_height + gap;
            x = 0.0;
            row_height = 0.0;
        }
        part.shift(x, y);
        result.nodes.append(&mut part.nodes);
        result.frames.append(&mut part.frames);
        result.width = result.width.max(x + part.width);
        row_height = row_height.max(part.height);
        x += part.width + gap;
    }
    result.height = y + row_height;
    result
}

fn by_count(mut parts: Vec<Block>, cap: usize, gap: f64) -> Block {
    let (mut x, mut y, mut height) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut block = Block::default();
    for (i, part) in parts.iter_mut().enumerate() {
        if i > 0 && i % cap == 0 {
            y += height + gap;
            x = 0.0;
            height = 0.0;
        }
        part.shift(x, y);
        block.nodes.append(&mut part.nodes);
        block.frames.append(&mut part.frames);
        block.width = block.width.max(x + part.width);
        height = height.max(part.height);
        x += part.width + gap;
    }
    block.height = y + height;
    block
}

fn combine_kinds(leaves: Vec<Block>, groups: Vec<Block>, gap: f64, rows: Option<C4LayoutRows>, prefer_groups: bool) -> Block {
    let Some(rows) = rows else {
        return if prefer_groups {
            combine(groups.into_iter().chain(leaves).collect(), gap)
        } else {
            combine(leaves.into_iter().chain(groups).collect(), gap)
        };
    };
    let mut leaves = by_count(leaves, rows.shapes, gap);
    let mut groups = by_count(groups, rows.boundaries, gap);
    let offset = if leaves.nodes.is_empty() || groups.frames.is_empty() { 0.0 } else { leaves.height + gap };
    groups.shift(0.0, offset);
    leaves.nodes.append(&mut groups.nodes);
    leaves.frames.append(&mut groups.frames);
    leaves.width = leaves.width.max(groups.width);
    leaves.height = leaves.height.max(offset + groups.height);
    leaves
}

fn leaf(id: &str, nodes: &HashMap<&str, Bounds>) -> Option<Block> {
    let b = nodes.get(id)?;
    Some(Block { width: b.width, height: b.height,
        nodes: vec![(id.to_owned(), Point { x: 0.0, y: 0.0 })], frames: Vec::new() })
}

fn scope(boundary: &C4Boundary, nodes: &HashMap<&str, Bounds>, headers: &HashMap<&str, f64>, gap: f64, rows: Option<C4LayoutRows>) -> Option<Block> {
    let leaves: Vec<_> = boundary.elements.iter().filter_map(|id| leaf(id, nodes)).collect();
    let groups: Vec<_> = boundary.boundaries.iter().filter_map(|child| scope(child, nodes, headers, gap, rows)).collect();
    if leaves.is_empty() && groups.is_empty() { return None; }
    let mut wired = combine_kinds(leaves, groups, gap, rows, false);
    let w = (wired.width + 2.0*SCOPE_X).max(*headers.get(boundary.id.as_str()).unwrap_or(&0.0));
    wired.shift(SCOPE_X.max((w-wired.width)/2.0), SCOPE_TOP);
    wired.width = w;
    wired.height += SCOPE_TOP + SCOPE_BOTTOM;
    wired.frames.push((boundary.id.clone(), Bounds { x:0.0, y:0.0, width:wired.width, height:wired.height }));
    Some(wired)
}

/// Layout members inside each deployment partition before routing. Previous C4
/// layout used external hulls over already-interleaved ranks; that let a scope
/// claim unrelated devices. Preserve clean layouts and all authored endpoints.
pub(crate) fn partition(c4: &C4Ast, layout: &mut LayoutResult, cfg: &LayoutConfig) {
    let rows = c4.layout_rows;
    if rows.is_none() && (!matches!(c4.diagram_kind.as_str(), "Deployment" | "Container") || c4.boundaries.is_empty()) { return; }
    let old = layout.subgraph_boxes.iter().map(|b|(b.id.as_str(),b.bounds)).collect::<HashMap<_,_>>();
    if rows.is_none() && !conflicts(&c4.boundaries, layout, &old) { return; }
    let member_boxes = layout.nodes.iter().filter(|node| !node.hidden).map(|n|(n.id.as_str(),n.bounds)).collect::<HashMap<_,_>>();
    if layout.edges.iter().any(|e| !member_boxes.contains_key(e.from.as_str()) || !member_boxes.contains_key(e.to.as_str()))
        || layout.subgraph_boxes.iter().any(|frame| frame.icon.is_some())
    { return; }
    let header_widths = layout.subgraph_boxes.iter().map(|item| (
        item.id.as_str(), item.label.as_str().lines().map(|s| s.chars().count()).max().unwrap_or(0) as f64 * 7.4+28.0
    )).collect::<HashMap<_,_>>();
    let mut inside = HashSet::new();
    for boundary in &c4.boundaries { owned(boundary, &mut inside); }
    let gap = cfg.v_spacing.max(85.0);
    let groups = c4.boundaries.iter().filter_map(|b| scope(b, &member_boxes, &header_widths, gap, rows)).collect();
    let leaves = c4.elements.iter().filter(|e| !inside.contains(e.id.as_str())).filter_map(|e| leaf(&e.id, &member_boxes)).collect();
    let mut page = combine_kinds(leaves, groups, gap, rows, true);
    if page.nodes.len() != member_boxes.len() || page.frames.len() != old.len() { return; }
    page.shift(cfg.padding,cfg.padding);
    let origins = page.nodes.into_iter().collect::<HashMap<_,_>>();
    let frames = page.frames.into_iter().collect::<HashMap<_,_>>();
    for node in &mut layout.nodes {
        if let Some(p) = origins.get(&node.id) {
            node.bounds.x = p.x; node.bounds.y = p.y;
            node.center = Point { x:p.x+node.bounds.width/2.0, y:p.y+node.bounds.height/2.0 };
        }
    }
    for scope in &mut layout.subgraph_boxes {
        if let Some(b) = frames.get(&scope.id) { scope.bounds = *b; }
    }
    let centers=layout.nodes.iter().map(|n|(n.id.as_str(),n.center)).collect::<HashMap<_,_>>();
    for edge in &mut layout.edges {
        edge.waypoints = vec![centers[edge.from.as_str()],centers[edge.to.as_str()]];
        edge.source_boundary=None; edge.target_boundary=None;
        edge.path_end=None; edge.final_tangent_angle=None;
        edge.label_anchor=None; edge.label_position=None;
        edge.geometry_version=2;
    }
    layout.dimensions.width = page.width + cfg.padding * 2.0;
    layout.dimensions.height = page.height + cfg.padding * 2.0;
}
