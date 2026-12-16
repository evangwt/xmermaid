use crate::{flowchart, types::{Bounds, FlowDirection, LayoutConfig, LayoutResult, LayoutUsecaseAdornment, Point}};
use xmermaid_parser::Label;
use xmermaid_parser::ast::{
    Edge, EdgeMarker, EdgeStyle, FlowDirection as Direction, FlowchartAst, Node, NodeShape,
    Subgraph, UsecaseAst, UsecaseNodeKind, UsecaseRelationKind,
};

pub fn layout(ast: &UsecaseAst, config: &LayoutConfig) -> LayoutResult {
    let mut cfg = config.clone();
    cfg.direction = match ast.direction {
        Direction::TD => FlowDirection::TB,
        Direction::BT => FlowDirection::BT,
        Direction::LR => FlowDirection::LR,
        Direction::RL => FlowDirection::RL,
    };
    let nodes = ast.nodes.iter().map(|n| Node {
        id: n.id.clone(),
        label: Some(match n.adornment.as_ref().and_then(|a| a.stereotype.as_ref()) {
            Some(stereo) => Label::join(&[decorated_stereotype(stereo), n.label.clone()], "\n"),
            None => n.label.clone(),
        }),
        shape: match n.kind {
            UsecaseNodeKind::Actor => NodeShape::UsecaseActor,
            UsecaseNodeKind::Ellipse => NodeShape::UsecaseEllipse,
            UsecaseNodeKind::Rectangle => NodeShape::Rect,
        },
        classes: vec![],
        styles: vec![],
        style: None,
        icon: None,
    }).collect();
    let edges = ast.relationships.iter().map(|r| {
        let dependency = matches!(r.kind, UsecaseRelationKind::Include | UsecaseRelationKind::Extend);
        Edge {
            from: r.from.clone(), to: r.to.clone(), label: r.label.clone(), min_length: r.min_length as usize,
            style: if dependency { EdgeStyle::Dotted } else { EdgeStyle::Line },
            start_marker: r.start_marker,
            end_marker: if dependency { Some(EdgeMarker::UsecaseOpen) } else { r.end_marker },
        }
    }).collect();
    let subgraphs = ast.boundaries.iter().map(|b| Subgraph {
        direction: None,
        title: b.label.clone(), id: Some(b.id.clone()),
        nodes: ast.nodes.iter().filter(|n| n.boundary.as_deref()==Some(b.id.as_str())).map(|n|n.id.clone()).collect(),
        subgraphs: vec![], write_scope: None, icon: None,
    }).collect();
    let mut result = flowchart::layout(&FlowchartAst {
        direction: ast.direction.clone(), nodes, edges, subgraphs, link_styles: vec![],
    }, &cfg);
    separate_boundaries(ast, &mut result, &cfg);
    let adorned: std::collections::HashMap<_, _> = ast.nodes.iter()
        .filter_map(|n| n.adornment.as_ref().map(|a| (n.id.as_str(), (&n.label, a)))).collect();
    for n in &mut result.nodes {
        let Some(&(label, a)) = adorned.get(n.id.as_str()) else { continue; };
        n.label = label.clone();
        n.label_lines = flowchart::wrap_label(label);
        n.usecase = Some(LayoutUsecaseAdornment {
            hollow: a.hollow,
            business: a.business,
            stereotype: a.stereotype.clone(),
            stereotype_lines: a.stereotype.as_ref().map(|s| flowchart::wrap_label(&decorated_stereotype(s)))
                .unwrap_or_default(),
        });
    }
    result
}

fn decorated_stereotype(text: &Label) -> Label {
    Label::join(&[Label::sanitize("«"), text.clone(), Label::sanitize("»")], "")
}

/// Keep containers exclusive instead of accepting a coincidental overlap in
/// the generic graph ranker. Reposition a whole group only across the rank
/// direction; the nodes within it keep their relative positions and labels.
fn separate_boundaries(ast: &UsecaseAst, layout: &mut LayoutResult, cfg: &LayoutConfig) {
    if ast.boundaries.is_empty() { return; }
    use std::collections::HashMap;
    let cross_y = matches!(cfg.direction,FlowDirection::LR|FlowDirection::RL);
    let cross = |b: Bounds| if cross_y { (b.y,b.height) } else { (b.x,b.width) };
    let rank = |b: Bounds| if cross_y { (b.x,b.width) } else { (b.y,b.height) };
    #[derive(Clone, Copy)]
    enum Block<'a> { Group(&'a str), Root(&'a str) }
    let rooted=ast.nodes.iter().filter(|node|node.boundary.is_none())
        .map(|node|node.id.as_str()).collect::<std::collections::HashSet<_>>();
    let mut blocks=layout.subgraph_boxes.iter().map(|b|(Block::Group(b.id.as_str()),b.bounds))
        .chain(layout.nodes.iter().filter(|n|rooted.contains(n.id.as_str())).map(|n|(Block::Root(n.id.as_str()),n.bounds)))
        .collect::<Vec<_>>();
    blocks.sort_by(|a,b| cross(a.1).0.total_cmp(&cross(b.1).0));
    let mut occupied=Vec::<Bounds>::new();
    let mut moves=HashMap::<String,f64>::new();
    let mut group_moves=HashMap::<String,f64>::new();
    let gap=18.0;
    for (block,mut bounds) in blocks {
        let (base,len)=cross(bounds);
        let (along,depth)=rank(bounds);
        let mut axis=base;
        loop {
            let available = occupied.iter().filter_map(|ob| {
                let (pos,span)=cross(*ob);
                let (width_pos,width_span)=rank(*ob);
                (along<width_pos+width_span+gap && along+depth+gap>width_pos
                && axis<pos+span+gap && axis+len+gap>pos).then_some(pos+span+gap)
            }).fold(axis,f64::max);
            if available<=axis { break; }
            axis=available;
        }
        let shift=(axis-base).max(0.0);
        if cross_y { bounds.y+=shift; } else { bounds.x+=shift; }
        occupied.push(bounds);
        match block {
            Block::Root(name) => { moves.insert(name.to_string(),shift); }
            Block::Group(name) => {
                group_moves.insert(name.to_string(),shift);
                for n in ast.nodes.iter().filter(|n|n.boundary.as_deref()==Some(name)) {
                    moves.insert(n.id.clone(),shift);
                }
            }
        }
    }
    if !moves.values().any(|s|*s>0.0) { return; }
    let move_point=|point:&mut Point,offset:f64| { if cross_y { point.y+=offset; } else { point.x+=offset; } };
    let move_bounds=|b:&mut Bounds,offset:f64| { if cross_y { b.y+=offset; } else { b.x+=offset; } };
    for b in &mut layout.subgraph_boxes {
        move_bounds(&mut b.bounds,group_moves.get(&b.id).copied().unwrap_or_default());
    }
    let mut nodes=HashMap::new();
    for n in &mut layout.nodes {
        let offset=moves.get(&n.id).copied().unwrap_or_default();
        move_point(&mut n.center,offset);
        move_bounds(&mut n.bounds,offset);
        nodes.insert(n.id.as_str(),&*n);
    }
    for edge in &mut layout.edges {
        let from=moves.get(&edge.from).copied().unwrap_or_default();
        let to=moves.get(&edge.to).copied().unwrap_or_default();
        if (from-to).abs()<0.0001 {
            for point in &mut edge.waypoints { move_point(point,from); }
            for point in [&mut edge.source_boundary,&mut edge.target_boundary,&mut edge.path_end,
                &mut edge.label_position,&mut edge.label_anchor].into_iter().flatten() {
                move_point(point,from);
            }
        } else if let (Some(a),Some(b))=(nodes.get(edge.from.as_str()),nodes.get(edge.to.as_str())) {
            let p=a.center; let q=b.center;
            edge.waypoints=vec![p,q];
            let (source,target,end,tangent)=flowchart::compute_edge_geometry(&edge.waypoints,Some(*a),Some(*b));
            edge.source_boundary=source; edge.target_boundary=target; edge.path_end=end;
            edge.final_tangent_angle=tangent;
            let anchor=Point { x:(p.x+q.x)/2.0,y:(p.y+q.y)/2.0 };
            edge.label_position=Some(anchor); edge.label_anchor=Some(anchor);
        }
    }
    for b in layout.subgraph_boxes.iter().map(|b|b.bounds).chain(layout.nodes.iter().map(|n|n.bounds)) {
        layout.dimensions.width=layout.dimensions.width.max(b.x+b.width+cfg.padding);
        layout.dimensions.height=layout.dimensions.height.max(b.y+b.height+cfg.padding);
    }
}
