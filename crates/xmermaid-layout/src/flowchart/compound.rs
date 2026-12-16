use super::container_bounds;
use crate::types::{Bounds, Point};
use std::collections::{HashMap, HashSet};
use xmermaid_parser::ast::Subgraph;

const SCOPE_GAP: f64 = 18.0;

struct ScopeUnit {
    bounds: Bounds,
    members: Vec<usize>,
    framed: bool,
}

impl ScopeUnit {
    fn leaf(i: usize, centers: &[Point], sizes: &[(f64, f64)]) -> Self {
        let (w, h) = sizes[i];
        Self { bounds: Bounds::from_center(centers[i], w, h), members: vec![i], framed: false }
    }
}

/// Resolve ownership first. A node claimed by sibling frames has no unique
/// position to correct; leave the old coordinates unmodified in that case.
fn make_scope(
    graph: &Subgraph,
    index: &HashMap<&str, usize>,
    claimed: &mut HashSet<usize>,
    centers: &mut [Point],
    sizes: &[(f64, f64)],
    horizontal: bool,
) -> Result<Option<ScopeUnit>, ()> {
    let mut units = Vec::new();
    for n in &graph.nodes {
        let Some(&i) = index.get(n.as_str()) else { continue };
        if !claimed.insert(i) { return Err(()); }
        units.push(ScopeUnit::leaf(i, centers, sizes));
    }
    for child in &graph.subgraphs {
        if let Some(unit) = make_scope(child, index, claimed, centers, sizes, horizontal)? {
            units.push(unit);
        }
    }
    if units.is_empty() { return Ok(None); }
    pack_siblings(&mut units, centers, horizontal);
    let l = units.iter().map(|u| u.bounds.left()).fold(f64::INFINITY, f64::min);
    let r = units.iter().map(|u| u.bounds.right()).fold(f64::NEG_INFINITY, f64::max);
    let t = units.iter().map(|u| u.bounds.top()).fold(f64::INFINITY, f64::min);
    let b = units.iter().map(|u| u.bounds.bottom()).fold(f64::NEG_INFINITY, f64::max);
    Ok(Some(ScopeUnit {
        bounds: container_bounds(l, t, r, b),
        members: units.into_iter().flat_map(|u| u.members).collect(),
        framed: true,
    }))
}

fn cross_span(b: Bounds, horizontal: bool) -> (f64, f64) {
    if horizontal { (b.top(), b.bottom()) } else { (b.left(), b.right()) }
}

fn overlaps(a: (f64, f64), b: (f64, f64)) -> bool {
    a.0 < b.1 - 1e-6 && b.0 < a.1 - 1e-6
}

fn pack_siblings(units: &mut [ScopeUnit], centers: &mut [Point], horizontal: bool) {
    if !units.iter().any(|u| u.framed) { return; }
    units.sort_by(|a, b| {
        let a = cross_span(a.bounds, horizontal);
        let b = cross_span(b.bounds, horizontal);
        (a.0 + a.1).total_cmp(&(b.0 + b.1))
    });
    for i in 0..units.len() {
        let (placed, remaining) = units.split_at_mut(i);
        let unit = &mut remaining[0];
        let main = cross_span(unit.bounds, !horizontal);
        let span = cross_span(unit.bounds, horizontal);
        let mut conflicting = false;
        let mut intervals = Vec::new();
        for prior in placed {
            if !overlaps(main, cross_span(prior.bounds, !horizontal)) { continue; }
            let occ = cross_span(prior.bounds, horizontal);
            conflicting |= overlaps(span, occ);
            let gap = if prior.framed || unit.framed { SCOPE_GAP } else { 12.0 };
            intervals.push((occ.0 - span.1 - gap, occ.1 - span.0 + gap));
        }
        // Only repair actual overlap. Once shifted, skip all other occupied
        // intervals on this rank rather than creating a new node collision.
        if !conflicting { continue; }
        intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut shift = 0.0;
        for (start, end) in intervals {
            if start < shift && shift < end { shift = end; }
        }
        if horizontal { unit.bounds.y += shift; } else { unit.bounds.x += shift; }
        for &j in &unit.members {
            if horizontal { centers[j].y += shift; } else { centers[j].x += shift; }
        }
    }
}

pub(super) fn separate_compound_members(
    graphs: &[Subgraph],
    index: &HashMap<&str, usize>,
    centers: &mut [Point],
    sizes: &[(f64, f64)],
    horizontal: bool,
) {
    if graphs.is_empty() { return; }
    let mut shifted = centers.to_vec();
    let mut claimed = HashSet::new();
    let mut units = Vec::new();
    for g in graphs {
        match make_scope(g, index, &mut claimed, &mut shifted, sizes, horizontal) {
            Ok(Some(unit)) => units.push(unit),
            Ok(None) => (),
            Err(()) => return,
        }
    }
    for i in 0..centers.len() {
        if !claimed.contains(&i) {
            units.push(ScopeUnit::leaf(i, &shifted, sizes));
        }
    }
    pack_siblings(&mut units, &mut shifted, horizontal);
    centers.copy_from_slice(&shifted);
}

