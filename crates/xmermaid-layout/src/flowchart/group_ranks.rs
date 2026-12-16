use super::{
    label_size, wrap_label, CONTAINER_PADDING, DEFAULT_EDGE_LABEL_FONT_SIZE,
    EDGE_LABEL_HORIZONTAL_PADDING, EDGE_LABEL_LINE_HEIGHT, EDGE_LABEL_VERTICAL_PADDING,
};
use std::collections::{HashMap, HashSet};
use xmermaid_parser::ast::{FlowchartAst, Subgraph};

const MAX_NODES: usize = 256;
const MAX_PAIRS: usize = 2048;
const ROUTE_CLEARANCE: f64 = 26.0;

#[derive(Default)]
pub(super) struct GroupRanks {
    pub pairs: Vec<(usize, usize)>,
    pub edge_ids: HashSet<usize>,
    spans: Vec<Span>,
}

struct Scope {
    members: Vec<usize>,
    padding: f64,
}

struct Span {
    from: Scope,
    to: Scope,
    gap: f64,
}

fn root_scope<'a>(
    scope: &'a Subgraph,
    nodes: &HashMap<&'a str, usize>,
    ids: &mut HashSet<&'a str>,
    owners: &mut HashSet<usize>,
) -> Option<Scope> {
    let id = scope.id.as_deref().unwrap_or(scope.title.as_str());
    if nodes.contains_key(id) || !ids.insert(id) {
        return None;
    }
    let mut members = Vec::new();
    for name in &scope.nodes {
        if let Some(&index) = nodes.get(name.as_str()) {
            if !owners.insert(index) {
                return None;
            }
            members.push(index);
        }
    }
    let mut padding: f64 = 0.0;
    for child in &scope.subgraphs {
        let child = root_scope(child, nodes, ids, owners)?;
        if !child.members.is_empty() {
            padding = padding.max(child.padding);
            members.extend(child.members);
        }
    }
    Some(Scope {
        members,
        padding: padding + CONTAINER_PADDING,
    })
}

fn endpoint(
    id: &str,
    roots: &HashMap<&str, Scope>,
    nodes: &HashMap<&str, usize>,
    owners: &HashSet<usize>,
) -> Option<Scope> {
    if let Some(root) = roots.get(id) {
        return (!root.members.is_empty()).then(|| Scope {
            members: root.members.clone(),
            padding: root.padding,
        });
    }
    let index = *nodes.get(id)?;
    // A direct member-to-frame link is not a root-stage dependency.
    (!owners.contains(&index)).then(|| Scope {
        members: vec![index],
        padding: 0.0,
    })
}

fn reaches(edges: &[Vec<usize>], from: usize, to: usize) -> bool {
    let mut visited = vec![false; edges.len()];
    let mut stack = vec![from];
    while let Some(index) = stack.pop() {
        if index == to {
            return true;
        }
        if !std::mem::replace(&mut visited[index], true) {
            stack.extend(edges[index].iter().copied());
        }
    }
    false
}

impl GroupRanks {
    /// Project root frame endpoints onto membership bounds for ranking only.
    /// This must not create rendered links or change real-edge cycle decisions.
    pub fn build(
        fc: &FlowchartAst,
        nodes: &HashMap<&str, usize>,
        actual: &[Vec<usize>],
        skip_cyclic_edges: bool,
    ) -> Self {
        if fc.subgraphs.is_empty()
            || nodes.len() > MAX_NODES
            || fc.edges.len() > MAX_PAIRS
            || !fc
                .edges
                .iter()
                .any(|e| !nodes.contains_key(e.from.as_str()) || !nodes.contains_key(e.to.as_str()))
        {
            return Self::default();
        }

        let mut ids = HashSet::new();
        let mut owners = HashSet::new();
        let mut roots = HashMap::new();
        for subgraph in &fc.subgraphs {
            let Some(scope) = root_scope(subgraph, nodes, &mut ids, &mut owners) else {
                return Self::default();
            };
            roots.insert(
                subgraph.id.as_deref().unwrap_or(subgraph.title.as_str()),
                scope,
            );
        }

        let mut plan = Self::default();
        let mut pairs = HashSet::new();
        let mut joint = actual.to_vec();
        for (index, edge) in fc.edges.iter().enumerate() {
            if !(roots.contains_key(edge.from.as_str()) || roots.contains_key(edge.to.as_str())) {
                continue;
            }
            let (Some(from), Some(to)) = (
                endpoint(&edge.from, &roots, nodes, &owners),
                endpoint(&edge.to, &roots, nodes, &owners),
            ) else {
                continue;
            };
            if from.members.iter().any(|id| to.members.contains(id)) {
                return Self::default();
            }
            if skip_cyclic_edges {
                let creates_cycle = from.members.iter().any(|&a| {
                    to.members.iter().any(|&b| reaches(&joint, b, a))
                });
                if creates_cycle {
                    continue;
                }
            }
            for &a in &from.members {
                for &b in &to.members {
                    pairs.insert((a, b));
                    if skip_cyclic_edges {
                        joint[a].push(b);
                    }
                    if pairs.len() > MAX_PAIRS {
                        return Self::default();
                    }
                }
            }
            let width = edge.label.as_deref().map(wrap_label).map_or(0.0, |lines| {
                label_size(
                    &lines,
                    DEFAULT_EDGE_LABEL_FONT_SIZE,
                    EDGE_LABEL_LINE_HEIGHT,
                    EDGE_LABEL_HORIZONTAL_PADDING,
                    EDGE_LABEL_VERTICAL_PADDING,
                )
                .0
            });
            plan.edge_ids.insert(index);
            plan.spans.push(Span {
                from,
                to,
                gap: width + ROUTE_CLEARANCE,
            });
        }
        plan.pairs = pairs.into_iter().collect();
        plan.pairs.sort_unstable();
        if !skip_cyclic_edges && !plan.pairs.is_empty() {
            for &(a, b) in &plan.pairs {
                joint[a].push(b);
            }
            // If an authored return path closes a projected edge, keep the
            // previous layout rather than forcing incompatible rank order.
            if plan.pairs.iter().any(|&(a, b)| reaches(&joint, b, a)) {
                return Self::default();
            }
        }

        plan
    }

    pub fn horizontal_gaps(&self, layers: &[usize], sizes: &[f64], base: f64) -> Vec<f64> {
        let mut gaps = vec![base; sizes.len()];
        for span in &self.spans {
            let last = span.from.members.iter().map(|&i| layers[i]).max().unwrap();
            let first = span.to.members.iter().map(|&i| layers[i]).min().unwrap();
            if last >= first {
                continue;
            }
            let interior: f64 =
                sizes[last + 1..first].iter().sum::<f64>() + (first - last - 1) as f64 * base;
            let gap = span.gap + span.from.padding + span.to.padding - interior;
            gaps[last] = gaps[last].max(gap);
        }
        gaps
    }
}
