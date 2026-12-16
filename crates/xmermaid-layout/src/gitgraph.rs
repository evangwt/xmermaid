use std::collections::{HashMap, HashSet};

use xmermaid_parser::{
    Label,
    ast::{GitGraphAst, GitGraphOrientation, NodeStyle},
};

use crate::{flowchart, types::*};

/// On logical axes, time always advances right and lanes always run downward.
/// Applying the orientation after routing keeps both endpoint approaches intact.
fn physical(time: f64, lane: f64, orientation: GitGraphOrientation, total_time: f64) -> Point {
    match orientation {
        GitGraphOrientation::TB => Point { x: lane, y: time },
        GitGraphOrientation::BT => Point {
            x: lane,
            y: total_time - time,
        },
        _ => Point { x: time, y: lane },
    }
}

pub(crate) fn layout(graph: &GitGraphAst, config: &LayoutConfig) -> LayoutResult {
    let horizontal = !matches!(
        graph.orientation,
        GitGraphOrientation::TB | GitGraphOrientation::BT
    );
    let padding = config.padding.max(24.0);
    let mut branch_ids = HashMap::new();
    // Use declaration order (not order of first commit); omit lanes with no
    // commits because there is no visible history belonging to those lanes.
    for branch in &graph.branches {
        let next = branch_ids.len();
        branch_ids.entry(branch.as_str()).or_insert(next);
    }

    let mut lane_half = vec![0.0_f64; branch_ids.len()];
    let mut by_id = HashMap::new();
    let mut nodes = Vec::with_capacity(graph.commits.len());
    let mut time = padding;
    let mut labels = Vec::with_capacity(graph.commits.len());
    for (index, commit) in graph.commits.iter().enumerate() {
        by_id.insert(commit.id.as_str(), index);
        let next = branch_ids.len();
        let lane = *branch_ids.entry(&commit.branch).or_insert_with(|| {
            lane_half.push(0.0);
            next
        });
        let text = commit
            .display_label
            .clone()
            .unwrap_or_else(|| Label::sanitize(&format!("{}\n{}", commit.id, commit.branch)));
        let lines = flowchart::wrap_label(&text);
        let (text_w, text_h) = flowchart::label_size(&lines, 15.0, 18.0, 16.0, 14.0);
        // The corners of the text block must fit in the circle, not just in
        // its bounding rectangle.
        let radius = (text_w.hypot(text_h) / 2.0).max(30.0);
        lane_half[lane] = lane_half[lane].max(radius);
        let label = commit
            .cherry_pick
            .as_ref()
            .map(|pick| match &pick.mainline {
                Some(parent) => Label::sanitize(&format!("cherry-pick · parent {parent}")),
                None => Label::sanitize("cherry-pick"),
            });
        let lines_label = label.as_ref().map(|label| flowchart::wrap_label(label));
        let (caption_w, caption_h) = lines_label.as_ref().map_or((0.0, 0.0), |lines| {
            flowchart::label_size(lines, 14.0, 17.0, 16.0, 10.0)
        });
        let before = time;
        if index > 0 {
            let reserve = if horizontal { caption_w } else { caption_h };
            time += config.h_spacing.max(68.0).max(reserve + 30.0);
        }
        nodes.push((lane, time + radius, radius, text, lines, before));
        labels.push((label, lines_label, caption_w));
        time += radius * 2.0;
    }
    let total_time = time + padding;
    let widest_caption = labels
        .iter()
        .map(|(_, _, width)| *width)
        .fold(0.0_f64, f64::max);
    let lane_gap = config.v_spacing.max(74.0).max(if horizontal {
        74.0
    } else {
        widest_caption + 24.0
    });
    let mut cross = padding;
    let lanes = lane_half
        .iter()
        .map(|&radius| {
            // Empty lanes show no commits or captions and consume no space.
            if radius == 0.0 {
                return cross;
            }
            let middle = cross + radius;
            cross += radius * 2.0 + lane_gap;
            middle
        })
        .collect::<Vec<_>>();
    let total_cross = (cross - lane_gap).max(padding) + padding;
    let map = |u, v| physical(u, v, graph.orientation, total_time);
    let positioned = nodes
        .iter()
        .zip(&graph.commits)
        .map(|(&(lane, at, radius, ref label, ref lines, _), commit)| {
            let center = map(at, lanes[lane]);
            LayoutNode {
                id: commit.id.clone(),
                center,
                bounds: Bounds::from_center(center, radius * 2.0, radius * 2.0),
                shape: NodeShape::Circle,
                label: label.clone(),
                label_lines: lines.clone(),
                style: (commit.commit_type.as_deref() == Some("HIGHLIGHT")).then(|| NodeStyle {
                    fill: Some("#fbbf24".to_string()),
                    ..NodeStyle::default()
                }),
                hidden: false,
                icon: None, usecase: None,
            }
        })
        .collect::<Vec<_>>();

    // A fork introduces the first commit on a branch from one existing
    // history head. Merges, provenance, and later history are not forks.
    let mut visited = HashSet::new();
    let mut outgoing_forks: HashMap<(usize, bool), Vec<usize>> = HashMap::new();
    for (to, commit) in graph.commits.iter().enumerate() {
        if !visited.insert(commit.branch.as_str())
            || commit.is_merge
            || commit.cherry_pick.is_some()
        {
            continue;
        }
        let [head] = commit.parents.as_slice() else {
            continue;
        };
        let Some(&from) = by_id.get(head.as_str()) else {
            continue;
        };
        let source = nodes[from].0;
        let target = nodes[to].0;
        if source != target {
            outgoing_forks
                .entry((from, target > source))
                .or_default()
                .push(to);
        }
    }
    let mut fork_slots = HashMap::new();
    for forks in outgoing_forks.values() {
        let count = forks.len() as f64;
        // Targets already arrive in time order. The first branch to turn into
        // its lane needs the outside track so it never cuts through a sibling
        // still traveling to a later commit on an inside track.
        for (i, &to) in forks.iter().rev().enumerate() {
            fork_slots.insert(to, (i as f64 + 1.0) / (count + 1.0));
        }
    }

    let mut edges = Vec::new();
    for (to, commit) in graph.commits.iter().enumerate() {
        let (tl, tu, tr, _, _, previous_right) = nodes[to];
        let tv = lanes[tl];
        // Each cross-lane edge stays outside the source lane before turning
        // in the empty time-column just before its destination.
        for (source, provenance) in commit
            .parents
            .iter()
            .map(|source| (source, false))
            .chain(commit.cherry_pick.iter().map(|pick| (&pick.source, true)))
        {
            let Some(&from) = by_id.get(source.as_str()) else {
                continue;
            };
            let (sl, su, sr, ..) = nodes[from];
            let sv = lanes[sl];
            let mut waypoints = vec![map(su, sv)];
            let mut anchor = None;
            let fork = if !provenance {
                fork_slots.get(&to).copied()
            } else {
                None
            };
            if let Some(slot) = fork {
                let sign = if tv > sv { 1.0 } else { -1.0 };
                let angle = (18.0 + slot * 54.0).to_radians();
                let corridor = sv + sign * (lane_half[sl] + lane_gap * (0.17 + 0.55 * slot));
                let approach = tu - tr - 23.0;
                let leave = (su + sr + 29.0 + 12.0 * slot).min(approach - 8.0);
                let nose = sr + 12.0;
                // Aim radially out of the parent, then reach a clear row
                // gutter early enough not to cross later commits on it.
                waypoints.extend([
                    map(su + nose * angle.cos(), sv + sign * nose * angle.sin()),
                    map(leave, corridor),
                    map(approach, corridor),
                    map(approach, tv),
                ]);
            } else if sl != tl {
                let sign = if tv > sv { 1.0 } else { -1.0 };
                let corridor =
                    sv + sign * (lane_half[sl] + lane_gap * if provenance { 0.55 } else { 0.27 });
                let leave = su + sr + 19.0;
                let approach = tu - tr - 23.0;
                waypoints.extend([
                    map(leave, sv),
                    map(leave, corridor),
                    map(approach, corridor),
                    map(approach, tv),
                ]);
                if provenance {
                    // The caption belongs to its dashed edge before the
                    // convergence stem, not to the destination or other parents.
                    anchor = Some(map((previous_right + tu - tr) / 2.0 - 10.0, corridor));
                }
            }
            waypoints.push(map(tu, tv));
            let (source_boundary, target_boundary, path_end, final_tangent_angle) =
                flowchart::compute_edge_geometry(
                    &waypoints,
                    positioned.get(from),
                    positioned.get(to),
                );
            let (label, label_lines, _) = &labels[to];
            edges.push(LayoutEdge {
                from: source.clone(),
                to: commit.id.clone(),
                waypoints,
                label: if provenance { label.clone() } else { None },
                label_lines: if provenance {
                    label_lines.clone()
                } else {
                    None
                },
                label_position: anchor,
                label_anchor: anchor,
                c4_label_color: None,
                c4_label_offset: None,
                c4_slide_label: false,
                style: if provenance {
                    EdgeStyle::Dotted
                } else {
                    EdgeStyle::Arrow
                },
                stroke_color: None,
                stroke_width: None,
                stroke_dasharray: None,
                start_marker: None,
                end_marker: provenance.then(|| "arrow".to_string()),
                source_boundary,
                target_boundary,
                path_end,
                final_tangent_angle,
                source_group: false,
                target_group: false,
                geometry_version: if fork.is_some() { 3 } else { 1 },
            });
        }
    }

    let (width, height) = if horizontal {
        (total_time, total_cross)
    } else {
        (total_cross, total_time)
    };
    LayoutResult {
        gantt_timeline: None,
        subgraph_boxes: vec![],
        nodes: positioned,
        edges,
        dimensions: Dimensions { width, height },
        pie_slices: vec![],
        pie_title: None,
        pie_show_data: false,
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None,
        treemap: None,
        radar: None,
        packet: None,
        venn: None,
        swimlanes: None,
        sequence: None,
        ishikawa: None,
        wardley: None,
        directory_tree: None, railroad: None, cynefin: None,
        git_graph: Some(GitGraphLayout {
            orientation: graph.orientation,
            branches: {
                let mut labels = vec![Label::default(); branch_ids.len()];
                for (name, index) in &branch_ids { labels[*index] = Label::sanitize(name); }
                labels
            },
            commits: graph.commits.iter().zip(&nodes).map(|(commit, node)| {
                let pick = commit.cherry_pick.as_ref();
                let kind = if pick.is_some() { "cherry" }
                    else if commit.is_merge { "merge" }
                    else if commit.commit_type.as_deref() == Some("HIGHLIGHT") { "highlight" }
                    else { "commit" };
                GitCommitLayout {
                    id: commit.id.clone(), name: Label::sanitize(commit.authored_id()), branch: node.0,
                    tag: commit.tag.as_deref().map(Label::sanitize), kind: kind.to_string(),
                    reverse: commit.commit_type.as_deref() == Some("REVERSE"),
                    copied: pick.map(|p| Label::sanitize(&p.source)),
                    mainline: pick.and_then(|p| p.mainline.as_deref()).map(Label::sanitize),
                }
            }).collect(),
        }),
    }
}
