use super::layout_mode;
use crate::types::{Bounds, FlowDirection, LayoutConfig, LayoutResult, Point};
use std::collections::{HashMap, HashSet};
use xmermaid_parser::ast::{FlowchartAst, Subgraph, SubgraphDirection};

mod nested;

const MAX_DIAGRAM_NODES: usize = 256;
const MAX_GROUP_NODES: usize = 48;

#[derive(Default)]
pub(super) struct LocalDirections {
    pub applied: HashSet<String>,
    pub member_inherited: HashSet<String>,
    pub frame_edges: HashSet<usize>,
    routes: HashMap<usize, LocalRoute>,
}

struct LocalRoute {
    origin: Point,
    waypoints: Vec<Point>,
}

fn requested(direction: SubgraphDirection) -> FlowDirection {
    match direction {
        SubgraphDirection::TD | SubgraphDirection::TB => FlowDirection::TB,
        SubgraphDirection::BT => FlowDirection::BT,
        SubgraphDirection::LR => FlowDirection::LR,
        SubgraphDirection::RL => FlowDirection::RL,
    }
}

fn count_scopes<'a>(
    scopes: &'a [Subgraph],
    names: &mut HashMap<&'a str, usize>,
    claims: &mut HashMap<&'a str, usize>,
) {
    for scope in scopes {
        let id = scope.id.as_deref().unwrap_or(scope.title.as_str());
        *names.entry(id).or_default() += 1;
        for member in &scope.nodes {
            *claims.entry(member.as_str()).or_default() += 1;
        }
        count_scopes(&scope.subgraphs, names, claims);
    }
}

fn envelope(boxes: impl Iterator<Item = Bounds>) -> Option<Bounds> {
    let (mut l, mut t, mut r, mut b) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for bounds in boxes {
        l = l.min(bounds.left());
        t = t.min(bounds.top());
        r = r.max(bounds.right());
        b = b.max(bounds.bottom());
    }
    [l, t, r, b].iter().all(|n| n.is_finite()).then(|| Bounds {
        x: l,
        y: t,
        width: r - l,
        height: b - t,
    })
}

impl LocalDirections {
    /// Apply a leaf group's direction without taking over the outer ranks.
    /// A real member-to-outside edge joins the outer graph instead.
    pub fn place(
        fc: &FlowchartAst,
        config: &LayoutConfig,
        nodes: &HashMap<&str, usize>,
        sizes: &[(f64, f64)],
        centers: &mut [Point],
        back_edges: &HashSet<(usize, usize)>,
    ) -> Self {
        let mut plan = Self::default();
        if fc.nodes.len() > MAX_DIAGRAM_NODES
            || fc.edges.len() > MAX_DIAGRAM_NODES * 8
            || !matches!(config.direction, FlowDirection::LR | FlowDirection::RL)
            || !fc.subgraphs.iter().any(|s| s.direction.is_some())
        {
            return plan;
        }

        let mut names = HashMap::new();
        let mut claims = HashMap::new();
        count_scopes(&fc.subgraphs, &mut names, &mut claims);
        for scope in &fc.subgraphs {
            let (Some(id), Some(dir)) = (scope.id.as_deref(), scope.direction) else {
                continue;
            };
            if names.get(id) != Some(&1) || nodes.contains_key(id) {
                continue;
            }
            if !scope.subgraphs.is_empty() {
                if let Some(nested) = nested::arrange(
                    fc,
                    scope,
                    requested(dir),
                    config,
                    nodes,
                    sizes,
                    centers,
                    &names,
                    &claims,
                    back_edges,
                ) {
                    nested.install(&mut plan, nodes, centers);
                }
                continue;
            }
            if scope.nodes.len() < 2
                || scope.nodes.len() > MAX_GROUP_NODES
                || scope
                    .nodes
                    .iter()
                    .any(|n| claims.get(n.as_str()) != Some(&1) || !nodes.contains_key(n.as_str()))
            {
                continue;
            }
            let direction = requested(dir);
            let owned: HashSet<&str> = scope.nodes.iter().map(String::as_str).collect();
            let mut all_edges = Vec::new();
            let mut touches_member = false;
            for (index, edge) in fc.edges.iter().enumerate() {
                match (
                    owned.contains(edge.from.as_str()),
                    owned.contains(edge.to.as_str()),
                ) {
                    (true, true) => all_edges.push(index),
                    (true, false) | (false, true) => touches_member = true,
                    _ => (),
                }
            }
            if touches_member {
                if direction != config.direction {
                    plan.member_inherited.insert(id.to_string());
                } else {
                    plan.applied.insert(id.to_string());
                }
                continue;
            }
            if all_edges.is_empty()
                || all_edges.iter().any(|&i| {
                    let e = &fc.edges[i];
                    e.from == e.to
                        || back_edges.contains(&(nodes[e.from.as_str()], nodes[e.to.as_str()]))
                })
            {
                continue;
            }
            if direction == config.direction {
                plan.applied.insert(id.to_string());
                continue;
            }

            let mut members: Vec<usize> = owned.iter().map(|&n| nodes[n]).collect();
            members.sort_unstable();
            let local = member_layout(fc, config, direction, &members, &all_edges);
            let old_outer = envelope(
                members
                    .iter()
                    .map(|&i| Bounds::from_center(centers[i], sizes[i].0, sizes[i].1)),
            );
            let new_outer = envelope(local.nodes.iter().map(|n| n.bounds));
            let (Some(old_outer), Some(new_outer)) = (old_outer, new_outer) else {
                continue;
            };
            // Leave wider arrangements pending rather than encroaching on a
            // neighboring outer rank. Cross-axis space is packed below.
            if new_outer.width > old_outer.width + 1e-6 {
                continue;
            }
            let old_center = old_outer.center();
            let new_center = new_outer.center();
            for n in &local.nodes {
                centers[nodes[n.id.as_str()]] = Point {
                    x: n.center.x + old_center.x - new_center.x,
                    y: n.center.y + old_center.y - new_center.y,
                };
            }
            plan.store_routes(all_edges, local);
            plan.applied.insert(id.to_string());
        }
        plan
    }

    fn store_routes(&mut self, edge_ids: Vec<usize>, local: LayoutResult) {
        let local_centers: HashMap<&str, Point> = local
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n.center))
            .collect();
        for (index, edge) in edge_ids.into_iter().zip(local.edges) {
            self.routes.insert(
                index,
                LocalRoute {
                    origin: local_centers[edge.from.as_str()],
                    waypoints: edge.waypoints,
                },
            );
        }
    }

    pub fn route(&self, index: usize, placed_source: Point) -> Option<Vec<Point>> {
        let route = self.routes.get(&index)?;
        let dx = placed_source.x - route.origin.x;
        let dy = placed_source.y - route.origin.y;
        Some(
            route
                .waypoints
                .iter()
                .map(|p| Point {
                    x: p.x + dx,
                    y: p.y + dy,
                })
                .collect(),
        )
    }
}

fn member_layout(
    fc: &FlowchartAst,
    config: &LayoutConfig,
    direction: FlowDirection,
    members: &[usize],
    edge_ids: &[usize],
) -> LayoutResult {
    let ast = FlowchartAst {
        direction: fc.direction.clone(),
        nodes: members.iter().map(|&i| fc.nodes[i].clone()).collect(),
        edges: edge_ids.iter().map(|&i| fc.edges[i].clone()).collect(),
        subgraphs: Vec::new(),
        link_styles: Vec::new(),
    };
    let local = LayoutConfig {
        direction,
        ..config.clone()
    };
    layout_mode(&ast, &local, false, false, false)
}
