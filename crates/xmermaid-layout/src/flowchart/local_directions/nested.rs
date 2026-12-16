use super::super::{
    container_bounds, label_size, wrap_label, DEFAULT_EDGE_LABEL_FONT_SIZE,
    EDGE_LABEL_HORIZONTAL_PADDING, EDGE_LABEL_LINE_HEIGHT, EDGE_LABEL_VERTICAL_PADDING,
};
use super::{envelope, member_layout, requested, LocalDirections, MAX_GROUP_NODES};
use crate::types::{Bounds, FlowDirection, LayoutConfig, LayoutResult, Point};
use std::collections::{HashMap, HashSet};
use xmermaid_parser::ast::{FlowchartAst, Subgraph};

const MAX_STAGES: usize = 8;
const FRAME_CLEARANCE: f64 = 26.0;

struct Stage {
    layout: LayoutResult,
    edge_ids: Vec<usize>,
    frame: Bounds,
    offset: Point,
}

pub(super) struct NestedPlan {
    stages: Vec<Stage>,
    frame_edges: Vec<usize>,
    declarations: Vec<String>,
}

impl NestedPlan {
    pub(super) fn install(
        self,
        plan: &mut LocalDirections,
        nodes: &HashMap<&str, usize>,
        centers: &mut [Point],
    ) {
        for stage in self.stages {
            for n in &stage.layout.nodes {
                centers[nodes[n.id.as_str()]] = translate(n.center, stage.offset);
            }
            plan.store_routes(stage.edge_ids, stage.layout);
        }
        plan.applied.extend(self.declarations);
        plan.frame_edges.extend(self.frame_edges);
    }
}

fn translate(point: Point, offset: Point) -> Point {
    Point {
        x: point.x + offset.x,
        y: point.y + offset.y,
    }
}

fn difference(a: Point, b: Point) -> Point {
    Point {
        x: a.x - b.x,
        y: a.y - b.y,
    }
}

fn padded(b: Bounds) -> Bounds {
    container_bounds(b.left(), b.top(), b.right(), b.bottom())
}

/// Lay out each leaf natively, then place its real padded frame on the
/// parent's axis. Only a simple frame-to-frame stage chain is eligible:
/// a straight connector must never go through an intermediate panel.
#[allow(clippy::too_many_arguments)]
pub(super) fn arrange(
    fc: &FlowchartAst,
    scope: &Subgraph,
    direction: FlowDirection,
    config: &LayoutConfig,
    nodes: &HashMap<&str, usize>,
    sizes: &[(f64, f64)],
    centers: &[Point],
    names: &HashMap<&str, usize>,
    claims: &HashMap<&str, usize>,
    back_edges: &HashSet<(usize, usize)>,
) -> Option<NestedPlan> {
    let child_count = scope.subgraphs.len();
    if !(2..=MAX_STAGES).contains(&child_count) {
        return None;
    }
    let mut declarations = vec![scope.id.as_ref()?.clone()];
    let mut child_ids = HashMap::new();
    let mut owner = HashMap::new();
    for (k, child) in scope.subgraphs.iter().enumerate() {
        let id = child.id.as_deref()?;
        if names.get(id) != Some(&1)
            || nodes.contains_key(id)
            || !child.subgraphs.is_empty()
            || child.nodes.len() < 2
        {
            return None;
        }
        child_ids.insert(id, k);
        if child.direction.is_some() {
            declarations.push(id.to_string());
        }
        for n in &child.nodes {
            if claims.get(n.as_str()) != Some(&1)
                || !nodes.contains_key(n.as_str())
                || owner.insert(n.as_str(), k).is_some()
            {
                return None;
            }
        }
    }
    // The parser also records aliases referenced by statements inside
    // the box; direct child frame IDs are not additional visible nodes.
    if scope
        .nodes
        .iter()
        .any(|id| !child_ids.contains_key(id.as_str()))
    {
        return None;
    }
    if owner.len() > MAX_GROUP_NODES {
        return None;
    }

    let mut incoming = vec![false; child_count];
    let mut outgoing = vec![None; child_count];
    let mut internal_edges = vec![Vec::new(); child_count];
    for (index, e) in fc.edges.iter().enumerate() {
        let a = e.from.as_str();
        let b = e.to.as_str();
        match (owner.get(a), owner.get(b)) {
            (Some(&x), Some(&y)) if x == y => {
                if a == b || back_edges.contains(&(nodes[a], nodes[b])) {
                    return None;
                }
                internal_edges[x].push(index);
                continue;
            }
            (None, None) => (),
            // A member link that crosses a real boundary must never be
            // interpreted as a link between frames.
            _ => return None,
        }
        match (child_ids.get(a), child_ids.get(b)) {
            (Some(&x), Some(&y)) if x != y && outgoing[x].is_none() && !incoming[y] => {
                outgoing[x] = Some((y, index));
                incoming[y] = true;
            }
            (None, None) => (),
            _ => return None,
        }
    }
    let head = incoming.iter().position(|&has_input| !has_input)?;
    let mut chain = Vec::new();
    let mut frame_edges = Vec::new();
    let mut cursor = head;
    loop {
        chain.push(cursor);
        if chain.len() > child_count {
            return None;
        }
        let Some((next, edge)) = outgoing[cursor] else {
            break;
        };
        frame_edges.push(edge);
        cursor = next;
    }
    if chain.len() != child_count {
        return None;
    }

    let mut old_frames = Vec::new();
    let mut stages = Vec::new();
    for (child, edge_ids) in scope.subgraphs.iter().zip(internal_edges) {
        if edge_ids.is_empty() {
            return None;
        }
        let mut members: Vec<_> = child.nodes.iter().map(|n| nodes[n.as_str()]).collect();
        members.sort_unstable();
        let leaf_direction = child.direction.map(requested).unwrap_or(direction);
        let layout = member_layout(fc, config, leaf_direction, &members, &edge_ids);
        old_frames.push(padded(envelope(
            members
                .iter()
                .map(|&i| Bounds::from_center(centers[i], sizes[i].0, sizes[i].1)),
        )?));
        let frame = padded(envelope(layout.nodes.iter().map(|n| n.bounds))?);
        stages.push(Stage {
            layout,
            frame,
            edge_ids,
            offset: Point { x: 0.0, y: 0.0 },
        });
    }
    let horizontal = matches!(direction, FlowDirection::LR | FlowDirection::RL);
    let sign = if matches!(direction, FlowDirection::BT | FlowDirection::RL) {
        -1.0
    } else {
        1.0
    };
    let spacing = if horizontal {
        config.h_spacing
    } else {
        config.v_spacing
    };
    let mut flow = 0.0;
    let mut new_frames = Vec::new();
    for k in chain {
        let stage = &mut stages[k];
        let extent = if horizontal {
            stage.frame.width
        } else {
            stage.frame.height
        };
        let along = sign * (flow + extent / 2.0);
        let pos = if horizontal {
            Point { x: along, y: 0.0 }
        } else {
            Point { x: 0.0, y: along }
        };
        stage.offset = difference(pos, stage.frame.center());
        new_frames.push(Bounds::from_center(
            pos,
            stage.frame.width,
            stage.frame.height,
        ));

        if let Some((_, edge)) = outgoing[k] {
            let (w, h) =
                fc.edges[edge]
                    .label
                    .as_deref()
                    .map(wrap_label)
                    .map_or((0.0, 0.0), |lines| {
                        label_size(
                            &lines,
                            DEFAULT_EDGE_LABEL_FONT_SIZE,
                            EDGE_LABEL_LINE_HEIGHT,
                            EDGE_LABEL_HORIZONTAL_PADDING,
                            EDGE_LABEL_VERTICAL_PADDING,
                        )
                    });
            let label_extent = if horizontal { w } else { h };
            flow += extent + spacing.max(FRAME_CLEARANCE + label_extent);
        }
    }

    let old = envelope(old_frames.into_iter())?;
    let new = envelope(new_frames.into_iter())?;
    // The global layout has only reserved the old horizontal footprint.
    // Taller scopes can be repacked safely on the global cross-axis.
    if new.width > old.width + 1e-6 {
        return None;
    }
    let shift = difference(old.center(), new.center());
    for stage in &mut stages {
        stage.offset = translate(stage.offset, shift);
    }
    Some(NestedPlan {
        stages,
        frame_edges,
        declarations,
    })
}
