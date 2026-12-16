//! Layout engine dispatcher.
//!
//! Routes layout computation to the appropriate diagram-specific module
//! based on the `DiagramAst` variant.

use crate::{flowchart, gantt, sequence};
use crate::types::{LayoutConfig, LayoutResult};
use xmermaid_parser::ast::DiagramAst;
use xmermaid_parser::Label;

/// Compute layout for any supported diagram type.
///
/// Dispatches to the appropriate layout module based on the diagram type.
/// Returns a default empty `LayoutResult` for unsupported diagram types.
pub fn compute_layout(ast: &DiagramAst, config: &LayoutConfig) -> LayoutResult {
    match ast {
        DiagramAst::Flowchart(fc) => flowchart::layout_compound(fc, config),
        DiagramAst::Usecase(chart) => crate::usecase::layout(chart, config),
        DiagramAst::Sequence(sequence) => sequence::layout(sequence, config),
        DiagramAst::Class(class) => {
            let class_ast_styles = &class.styles;
            // Notes become note-box nodes dashed-linked to their target
            // class (floating notes attach to the first declared class).
            let note_nodes: Vec<xmermaid_parser::ast::Node> = class
                .notes
                .iter()
                .enumerate()
                .filter_map(|(index, note)| {
                    let target = note
                        .target
                        .clone()
                        .or_else(|| class.classes.first().map(|first| first.id.clone()))?;
                    if !class.classes.iter().any(|class| class.id == target) {
                        return None;
                    }
                    Some(xmermaid_parser::ast::Node {
                        id: format!("class-note-{index}"),
                        label: Some(note.text.clone()),
                        shape: xmermaid_parser::ast::NodeShape::Rect,
                        classes: vec![],
                        styles: vec![],
                        style: Some(xmermaid_parser::ast::NodeStyle {
                            fill: Some("#fff3bf".to_string()),
                            stroke: Some("#e6d47a".to_string()),
                            ..xmermaid_parser::ast::NodeStyle::default()
                        }),
                        icon: None,
                    })
                })
                .collect();
            let note_edges: Vec<xmermaid_parser::ast::Edge> = class
                .notes
                .iter()
                .enumerate()
                .filter_map(|(index, note)| {
                    let target = note
                        .target
                        .clone()
                        .or_else(|| class.classes.first().map(|first| first.id.clone()))?;
                    if !class.classes.iter().any(|class| class.id == target) {
                        return None;
                    }
                    Some(xmermaid_parser::ast::Edge {
                        from: format!("class-note-{index}"),
                        to: target,
                        style: xmermaid_parser::ast::EdgeStyle::Dotted,
                        label: None,
                        min_length: 1,
                        start_marker: None,
                        end_marker: None,
                    })
                })
                .collect();
            let flowchart_ast = xmermaid_parser::ast::FlowchartAst {
                direction: class.direction.clone(),
                nodes: class.classes.iter().map(|class| {
                    let mut label_lines: Vec<Label> = Vec::new();
                    if let Some(annotation) = &class.annotation {
                        label_lines.push(annotation.clone());
                    }
                    label_lines.push(class.label.clone());
                    label_lines.extend(class.members.iter().cloned());
                    let style = class_ast_styles
                        .iter()
                        .find(|assignment| assignment.class == class.id)
                        .map(|assignment| assignment.style.clone());
                    xmermaid_parser::ast::Node {
                        id: class.id.clone(), label: Some(Label::join(&label_lines, "\n")), shape: xmermaid_parser::ast::NodeShape::Rect,
                        classes: vec![], styles: vec![], style, icon: None,
                    }
                }).chain(note_nodes).collect(),
                edges: class.relations.iter().map(|relation| {
                    let (style, start_marker, end_marker) = match relation.kind {
                        xmermaid_parser::ast::ClassRelationKind::Inheritance => (
                            xmermaid_parser::ast::EdgeStyle::Line, None, Some(xmermaid_parser::ast::EdgeMarker::Triangle),
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Composition => (
                            xmermaid_parser::ast::EdgeStyle::Line, Some(xmermaid_parser::ast::EdgeMarker::Diamond), None,
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Aggregation => (
                            xmermaid_parser::ast::EdgeStyle::Line, Some(xmermaid_parser::ast::EdgeMarker::Circle), None,
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Association => (
                            xmermaid_parser::ast::EdgeStyle::Arrow, None, None,
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Link => (
                            xmermaid_parser::ast::EdgeStyle::Line, None, None,
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Dependency => (
                            xmermaid_parser::ast::EdgeStyle::Dotted, None, Some(xmermaid_parser::ast::EdgeMarker::Arrow),
                        ),
                        xmermaid_parser::ast::ClassRelationKind::Realization => (
                            xmermaid_parser::ast::EdgeStyle::Dotted, None, Some(xmermaid_parser::ast::EdgeMarker::Triangle),
                        ),
                    };
                    let mut label_parts: Vec<Label> = Vec::new();
                    if let Some(cardinality) = &relation.from_cardinality {
                        label_parts.push(Label::sanitize(cardinality));
                    }
                    if !relation.label.is_empty() {
                        label_parts.push(relation.label.clone());
                    }
                    if let Some(cardinality) = &relation.to_cardinality {
                        label_parts.push(Label::sanitize(cardinality));
                    }
                    let label = (!label_parts.is_empty()).then(|| Label::join(&label_parts, " "));
                    xmermaid_parser::ast::Edge {
                        from: relation.from.clone(), to: relation.to.clone(), style,
                        label, min_length: 1, start_marker, end_marker,
                    }
                }).chain(note_edges).collect(),
                subgraphs: class
                    .namespaces
                    .iter()
                    .map(|namespace| xmermaid_parser::ast::Subgraph {
                        direction: None,
                        title: Label::sanitize(&namespace.id),
                        id: Some(namespace.id.clone()),
                        nodes: namespace.classes.clone(),
                        subgraphs: vec![],
                        write_scope: None,
                        icon: None,
                    })
                    .collect(),
                link_styles: Vec::new(),
            };
            let mut class_config = config.clone();
            class_config.direction = match class.direction.clone() {
                xmermaid_parser::ast::FlowDirection::TD => crate::types::FlowDirection::TB,
                xmermaid_parser::ast::FlowDirection::BT => crate::types::FlowDirection::BT,
                xmermaid_parser::ast::FlowDirection::LR => crate::types::FlowDirection::LR,
                xmermaid_parser::ast::FlowDirection::RL => crate::types::FlowDirection::RL,
            };
            flowchart::layout_compound(&flowchart_ast, &class_config)
        }
        DiagramAst::State(state) => {
            let has_children = |composite_id: &str| {
                state
                    .states
                    .iter()
                    .any(|child| child.parent.as_deref() == Some(composite_id))
            };
            let parent_of: std::collections::HashMap<&str, &str> = state
                .states
                .iter()
                .filter_map(|item| item.parent.as_deref().map(|parent| (item.id.as_str(), parent)))
                .collect();
            let flowchart_ast = xmermaid_parser::ast::FlowchartAst {
                direction: state.direction.clone(),
                nodes: state
                    .states
                    .iter()
                    .filter(|candidate| !(candidate.composite && has_children(&candidate.id)))
                    .map(|state| {
                        let shape = match state.pseudostate {
                            Some(xmermaid_parser::ast::StatePseudostate::Start) => xmermaid_parser::ast::NodeShape::Circle,
                            Some(xmermaid_parser::ast::StatePseudostate::End) => xmermaid_parser::ast::NodeShape::DoubleCircle,
                            Some(xmermaid_parser::ast::StatePseudostate::Choice) => xmermaid_parser::ast::NodeShape::Diamond,
                            Some(xmermaid_parser::ast::StatePseudostate::Fork) | Some(xmermaid_parser::ast::StatePseudostate::Join) => xmermaid_parser::ast::NodeShape::Bar,
                            None => xmermaid_parser::ast::NodeShape::Rounded,
                        };
                        let label = match state.pseudostate {
                            Some(
                                xmermaid_parser::ast::StatePseudostate::Start
                                | xmermaid_parser::ast::StatePseudostate::End
                                | xmermaid_parser::ast::StatePseudostate::Fork
                                | xmermaid_parser::ast::StatePseudostate::Join,
                            ) => Some(Label::sanitize("")),
                            _ => state.label.clone().or_else(|| Some(Label::sanitize(&state.id))),
                        };
                        xmermaid_parser::ast::Node { id: state.id.clone(), label, shape, classes: vec![], styles: vec![], style: None, icon: None }
                    })
                    .chain(state.notes.iter().map(|note| {
                        xmermaid_parser::ast::Node {
                            id: format!("__note__{}", note.target),
                            label: Some(note.text.clone()),
                            shape: xmermaid_parser::ast::NodeShape::Rounded,
                            classes: vec![],
                            styles: vec![],
                            style: None,
                            icon: None,
                        }
                    }))
                    .collect(),
                edges: state.transitions.iter().map(|transition| xmermaid_parser::ast::Edge {
                    from: transition.from.clone(), to: transition.to.clone(),
                    style: xmermaid_parser::ast::EdgeStyle::Arrow,
                    label: (!transition.label.is_empty()).then(|| transition.label.clone()),
                    min_length: 1, start_marker: None, end_marker: None,
                })
                .chain(state.notes.iter().map(|note| xmermaid_parser::ast::Edge {
                    from: note.target.clone(),
                    to: format!("__note__{}", note.target),
                    style: xmermaid_parser::ast::EdgeStyle::Dotted,
                    label: None, min_length: 1, start_marker: None, end_marker: None,
                }))
                .collect(),
                subgraphs: state
                    .states
                    .iter()
                    .filter(|candidate| candidate.composite && has_children(&candidate.id))
                    .map(|composite| xmermaid_parser::ast::Subgraph {
                        direction: None,
                        title: composite.label.clone().unwrap_or_else(|| Label::sanitize(&composite.id)),
                        id: Some(composite.id.clone()),
                        nodes: state
                            .states
                            .iter()
                            .filter(|child| child.parent.as_deref() == Some(composite.id.as_str()))
                            .map(|child| child.id.clone())
                            .chain(
                                state
                                    .notes
                                    .iter()
                                    .filter(|note| parent_of.get(note.target.as_str()).copied() == Some(composite.id.as_str()))
                                    .map(|note| format!("__note__{}", note.target))
                            )
                            .collect(),
                        subgraphs: vec![],
                        write_scope: None,
                        icon: None,
                    })
                    .collect(),
                link_styles: Vec::new(),
            };
            let mut state_config = config.clone();
            state_config.direction = match state.direction.clone() {
                xmermaid_parser::ast::FlowDirection::TD => crate::types::FlowDirection::TB,
                xmermaid_parser::ast::FlowDirection::BT => crate::types::FlowDirection::BT,
                xmermaid_parser::ast::FlowDirection::LR => crate::types::FlowDirection::LR,
                xmermaid_parser::ast::FlowDirection::RL => crate::types::FlowDirection::RL,
            };
            flowchart::layout_compound_state(&flowchart_ast, &state_config)
        }
        DiagramAst::Er(er) => {
            let crow_marker = |cardinality: &xmermaid_parser::ast::ErCardinality| match cardinality {
                xmermaid_parser::ast::ErCardinality::ZeroOrOne => xmermaid_parser::ast::EdgeMarker::CrowZeroOne,
                xmermaid_parser::ast::ErCardinality::ExactlyOne => xmermaid_parser::ast::EdgeMarker::CrowOne,
                xmermaid_parser::ast::ErCardinality::ZeroOrMore => xmermaid_parser::ast::EdgeMarker::CrowMany,
                xmermaid_parser::ast::ErCardinality::OneOrMore => xmermaid_parser::ast::EdgeMarker::CrowOneOrMore,
            };
            let cardinality = |cardinality: &xmermaid_parser::ast::ErCardinality| match cardinality {
                xmermaid_parser::ast::ErCardinality::ZeroOrOne => "0..1",
                xmermaid_parser::ast::ErCardinality::ExactlyOne => "1",
                xmermaid_parser::ast::ErCardinality::ZeroOrMore => "0..*",
                xmermaid_parser::ast::ErCardinality::OneOrMore => "1..*",
            };
            use xmermaid_parser::ast::FlowDirection;
            let direction = er.direction.clone().unwrap_or(FlowDirection::LR);
            let flowchart_ast = xmermaid_parser::ast::FlowchartAst {
                direction: direction.clone(),
                nodes: er
                    .entities
                    .iter()
                    .map(|entity| {
                        let mut label_lines: Vec<Label> = vec![entity.display_label.as_ref().unwrap_or(&entity.name).clone()];
                        for attribute in &entity.attributes {
                            let mut line = Label::join(&[attribute.kind.clone(), attribute.name.clone()], " ");
                            if !attribute.keys.is_empty() {
                                line = Label::join(&[line, Label::sanitize(&attribute.keys.join(" "))], " ");
                            }
                            if let Some(comment) = &attribute.comment {
                                let quoted = Label::join(&[Label::sanitize("\""), comment.clone(), Label::sanitize("\"")], "");
                                line = Label::join(&[line, quoted], " ");
                            }
                            label_lines.push(line);
                        }
                        xmermaid_parser::ast::Node {
                            id: entity.name.as_str().to_string(),
                            label: Some(Label::join(&label_lines, "\n")),
                            shape: xmermaid_parser::ast::NodeShape::Rect,
                            classes: vec![],
                            styles: vec![],
                            style: None,
                            icon: None,
                        }
                    })
                    .collect(),
                edges: er
                    .relationships
                    .iter()
                    .map(|relationship| {
                        let mut label_parts = vec![Label::sanitize(cardinality(&relationship.from_cardinality))];
                        if !relationship.label.is_empty() {
                            label_parts.push(relationship.label.clone());
                        }
                        label_parts.push(Label::sanitize(cardinality(&relationship.to_cardinality)));
                        xmermaid_parser::ast::Edge {
                            from: relationship.from.as_str().to_string(),
                            to: relationship.to.as_str().to_string(),
                            style: if relationship.non_identifying {
                                xmermaid_parser::ast::EdgeStyle::Dotted
                            } else {
                                xmermaid_parser::ast::EdgeStyle::Line
                            },
                            label: (!relationship.label.is_empty())
                                .then(|| relationship.label.clone()),
                            min_length: 1,
                            start_marker: Some(crow_marker(&relationship.from_cardinality)),
                            end_marker: Some(crow_marker(&relationship.to_cardinality)),
                        }
                    })
                    .collect(),
                subgraphs: vec![], link_styles: Vec::new(),
            };
            let mut er_config = config.clone();
            er_config.direction = match direction {
                FlowDirection::TD => crate::types::FlowDirection::TB,
                FlowDirection::BT => crate::types::FlowDirection::BT,
                FlowDirection::LR => crate::types::FlowDirection::LR,
                FlowDirection::RL => crate::types::FlowDirection::RL,
            };
            flowchart::layout(&flowchart_ast, &er_config)
        }
        DiagramAst::Gantt(gantt_ast) => gantt::layout(gantt_ast, config),
        DiagramAst::Pie(pie_ast) => crate::pie::layout(pie_ast, config),
        DiagramAst::XyChart(chart) => crate::xychart::layout(chart, config),
        DiagramAst::Sankey(chart) => crate::sankey::layout(chart, config),
        DiagramAst::Quadrant(chart) => crate::quadrant::layout(chart, config),
        DiagramAst::Architecture(architecture) => {
            let ast = architecture_flowchart(architecture);
            let mut cfg = config.clone();
            cfg.direction = crate::types::FlowDirection::LR;
            let mut layout = flowchart::layout_compound(&ast, &cfg);
            // The layout keeps one edge per relationship, in order.
            for (edge, relationship) in layout.edges.iter_mut().zip(&architecture.relationships) {
                edge.source_group = relationship.from_group;
                edge.target_group = relationship.to_group;
            }
            layout
        }
        DiagramAst::Block(block) => crate::block::layout(block, config),
        DiagramAst::Kanban(board) => crate::kanban::layout(board, config),
        DiagramAst::Treemap(treemap) => crate::treemap::layout(treemap, config),
        DiagramAst::Radar(radar) => crate::radar::layout(radar, config),
        DiagramAst::Packet(packet) => crate::packet::layout(packet, config),
        DiagramAst::Venn(venn) => crate::venn::layout(venn, config),
        DiagramAst::Swimlanes(swimlanes) => crate::swimlanes::layout(swimlanes, config),
        DiagramAst::Ishikawa(ishikawa) => crate::ishikawa::layout(ishikawa, config),
        DiagramAst::EventModeling(event_modeling) => crate::event_modeling::layout(event_modeling, config),
        DiagramAst::Wardley(wardley) => crate::wardley::layout(wardley, config),
        DiagramAst::Cynefin(cynefin) => crate::cynefin::layout(cynefin, config),
        DiagramAst::Railroad(railroad) => crate::railroad::layout(railroad, config),
        DiagramAst::UserJourney(journey) => crate::journey::layout(journey, config),
        DiagramAst::Timeline(timeline) => {
            let mut subgraphs: Vec<xmermaid_parser::ast::Subgraph> = Vec::new();
            for (index, entry) in timeline.entries.iter().enumerate() {
                if entry.section.is_empty() {
                    continue;
                }
                let node_id = format!("timeline-{}", index);
                if let Some(last) = subgraphs.last_mut() {
                    if last.title.as_str() == entry.section.as_str() {
                        last.nodes.push(node_id);
                        continue;
                    }
                }
                subgraphs.push(xmermaid_parser::ast::Subgraph {
                    id: Some(format!("timeline-section-{}", subgraphs.len())),
                    title: entry.section.clone(),
                    nodes: vec![node_id],
                    direction: None,
                    subgraphs: Vec::new(),
                    write_scope: None,
                    icon: None,
                });
            }
            let has_sections = !subgraphs.is_empty();
            let ast = xmermaid_parser::ast::FlowchartAst {
                direction: xmermaid_parser::ast::FlowDirection::TD,
                nodes: timeline
                    .entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| xmermaid_parser::ast::Node {
                        id: format!("timeline-{}", index),
                        label: Some(Label::join(
                            &[entry.period.clone(), Label::join(&entry.events, " · ")],
                            "\n",
                        )),
                        shape: xmermaid_parser::ast::NodeShape::Rounded,
                        classes: vec![],
                        styles: vec![],
                        style: None,
                        icon: None,
                    })
                    .collect(),
                edges: (1..timeline.entries.len())
                    .map(|index| xmermaid_parser::ast::Edge {
                        from: format!("timeline-{}", index - 1),
                        to: format!("timeline-{}", index),
                        style: xmermaid_parser::ast::EdgeStyle::Arrow,
                        label: None,
                        min_length: 1,
                        start_marker: None,
                        end_marker: None,
                    })
                    .collect(),
                subgraphs,
                link_styles: Vec::new(),
            };
            let mut cfg = config.clone();
            cfg.direction = crate::types::FlowDirection::TB;
            let mut layout = if has_sections {
                flowchart::layout_compound(&ast, &cfg)
            } else {
                flowchart::layout(&ast, &cfg)
            };
            if !timeline.title.is_empty() {
                const TITLE_OFFSET_Y: f64 = 34.0;
                for node in &mut layout.nodes {
                    node.center.y += TITLE_OFFSET_Y;
                    node.bounds.y += TITLE_OFFSET_Y;
                }
                for edge in &mut layout.edges {
                    for pt in &mut edge.waypoints {
                        pt.y += TITLE_OFFSET_Y;
                    }
                    if let Some(pt) = &mut edge.label_position {
                        pt.y += TITLE_OFFSET_Y;
                    }
                    if let Some(pt) = &mut edge.source_boundary {
                        pt.y += TITLE_OFFSET_Y;
                    }
                    if let Some(pt) = &mut edge.target_boundary {
                        pt.y += TITLE_OFFSET_Y;
                    }
                    if let Some(pt) = &mut edge.path_end {
                        pt.y += TITLE_OFFSET_Y;
                    }
                    if let Some(pt) = &mut edge.label_anchor {
                        pt.y += TITLE_OFFSET_Y;
                    }
                }
                for sg in &mut layout.subgraph_boxes {
                    sg.bounds.y += TITLE_OFFSET_Y;
                }
                layout.dimensions.height += TITLE_OFFSET_Y;
                layout.pie_title = Some(timeline.title.clone());
            }
            layout
        }
        DiagramAst::Mindmap(mindmap) => {
            let ast = xmermaid_parser::ast::FlowchartAst { direction: xmermaid_parser::ast::FlowDirection::LR, nodes: mindmap.nodes.iter().map(|node| xmermaid_parser::ast::Node { id: node.id.clone(), label: Some(match &node.icon {
                            Some(icon) => Label::join(&[Label::sanitize(&format!("fa:fa-{}", icon)), node.label.clone()], " "),
                            None => node.label.clone(),
                        }), shape: node.shape.clone(), classes: vec![], styles: vec![], style: None, icon: None }).collect(), edges: mindmap.nodes.iter().filter_map(|node| node.parent.as_ref().map(|parent| xmermaid_parser::ast::Edge { from: parent.clone(), to: node.id.clone(), style: xmermaid_parser::ast::EdgeStyle::Arrow, label: None, min_length: 1, start_marker: None, end_marker: None })).collect(), subgraphs: vec![], link_styles: Vec::new() }; let mut cfg = config.clone(); cfg.direction = crate::types::FlowDirection::LR; flowchart::layout_tree(&ast, &cfg)
        }
        DiagramAst::DirectoryTree(tree) => crate::directory_tree::layout(tree),
        DiagramAst::Treeview(tree) => {
            let ast = xmermaid_parser::ast::FlowchartAst { direction: xmermaid_parser::ast::FlowDirection::LR, nodes: tree.nodes.iter().map(|node| xmermaid_parser::ast::Node { id: node.id.clone(), label: Some(node.label.clone()), shape: xmermaid_parser::ast::NodeShape::Rounded, classes: vec![], styles: vec![], style: None, icon: None }).collect(), edges: tree.nodes.iter().filter_map(|node| node.parent.as_ref().map(|parent| xmermaid_parser::ast::Edge { from: parent.clone(), to: node.id.clone(), style: xmermaid_parser::ast::EdgeStyle::Arrow, label: None, min_length: 1, start_marker: None, end_marker: None })).collect(), subgraphs: vec![], link_styles: Vec::new() }; let mut cfg = config.clone(); cfg.direction = crate::types::FlowDirection::LR; flowchart::layout_tree(&ast, &cfg)
        }
        DiagramAst::Requirement(requirements) => requirement_layout(requirements, config),
        DiagramAst::GitGraph(gitgraph) => crate::gitgraph::layout(gitgraph, config),
        DiagramAst::C4(c4) => {
            fn c4_label(name: &Label, technology: Option<&Label>, description: Option<&Label>, separator: &str) -> Label {
                let mut lines = vec![name.clone()];
                if let Some(technology) = technology {
                    lines.push(Label::join(&[Label::sanitize("["), technology.clone(), Label::sanitize("]")], ""));
                }
                if let Some(description) = description { lines.push(description.clone()); }
                Label::join(&lines, separator)
            }
            fn c4_subgraphs(boundaries: &[xmermaid_parser::ast::C4Boundary]) -> Vec<xmermaid_parser::ast::Subgraph> {
                boundaries
                    .iter()
                    .map(|boundary| xmermaid_parser::ast::Subgraph {
                        direction: None,
                        title: {
                            let heading = c4_label(&boundary.label, boundary.technology.as_ref(), None, " · ");
                            boundary.description.as_ref().map(|desc| Label::join(&[heading.clone(), desc.clone()], "\n")).unwrap_or(heading)
                        },
                        id: Some(boundary.id.clone()),
                        nodes: boundary.elements.clone(),
                        subgraphs: c4_subgraphs(&boundary.boundaries),
                        write_scope: None,
                        icon: None,
                    })
                    .collect()
            }
            let ast = xmermaid_parser::ast::FlowchartAst {
                direction: xmermaid_parser::ast::FlowDirection::LR,
                nodes: c4.elements.iter().map(|element| {
                    let label = c4_label(&element.label, element.technology.as_ref(), element.description.as_ref(), "\n");
                    let shape = if element.kind.starts_with("Person") { xmermaid_parser::ast::NodeShape::Rounded } else if element.kind.contains("Queue") { xmermaid_parser::ast::NodeShape::HorizontalCylinder } else if element.kind.contains("Db") { xmermaid_parser::ast::NodeShape::Cylinder } else if element.kind.ends_with("_Ext") { xmermaid_parser::ast::NodeShape::Hexagon } else { xmermaid_parser::ast::NodeShape::Rect };
                    xmermaid_parser::ast::Node { id: element.id.clone(), label: Some(label), shape, classes: vec![], styles: vec![], style: element.style.clone(), icon: None }
                }).collect(),
                edges: c4.relationships.iter().enumerate().map(|(index, relationship)| xmermaid_parser::ast::Edge {
                    from: relationship.from.clone(), to: relationship.to.clone(),
                    style: if relationship.backward { xmermaid_parser::ast::EdgeStyle::Line } else { xmermaid_parser::ast::EdgeStyle::Arrow },
                    label: {
                        let display = if c4.diagram_kind == "Dynamic" {
                            Label::join(&[Label::sanitize(&format!("{}:", index + 1)), relationship.label.clone()], " ")
                        } else { relationship.label.clone() };
                        Some(c4_label(&display, relationship.technology.as_ref(), relationship.description.as_ref(), "\n"))
                    }, min_length: 1,
                    start_marker: (relationship.bidirectional || relationship.backward).then_some(xmermaid_parser::ast::EdgeMarker::Arrow),
                    end_marker: None,
                }).collect(),
                subgraphs: c4_subgraphs(&c4.boundaries),
                link_styles: Vec::new(),
            };
            let mut cfg = config.clone();
            let mut sources = std::collections::HashSet::new();
            let mut targets = std::collections::HashSet::new();
            let compact_dynamic = c4.diagram_kind == "Dynamic" && c4.relationships.len() >= 3
                && c4.relationships.len() + 1 == c4.elements.len()
                && c4.relationships.iter().all(|r| sources.insert(&r.from) && targets.insert(&r.to))
                && c4.relationships.iter().any(|r| r.appearance.as_ref().is_some_and(|a| a.offset_x.is_some() || a.offset_y.is_some()));
            cfg.direction = if compact_dynamic { crate::types::FlowDirection::TB } else { crate::types::FlowDirection::LR };
            if c4.diagram_kind == "Deployment" && !c4.relationships.is_empty() {
                let typical_label_width = c4
                    .relationships
                    .iter()
                    .filter(|r| r.appearance.as_ref().is_none_or(|a| a.offset_x.is_none() && a.offset_y.is_none()))
                    .flat_map(|r| {
                        [Some(&r.label), r.technology.as_ref(), r.description.as_ref()]
                            .into_iter()
                            .flatten()
                    })
                    .flat_map(|text| text.as_str().lines())
                    .map(|line| line.chars().map(|ch| if ch.is_ascii() { 7.2 } else { 13.0 }).sum::<f64>())
                    .fold(0.0_f64, f64::max);
                cfg.h_spacing = cfg.h_spacing.max((typical_label_width + 32.0).clamp(92.0, 148.0));
            }
            for relationship in &c4.relationships {
                let Some(style) = &relationship.appearance else { continue; };
                let dx = style.offset_x.unwrap_or(0.0);
                let dy = style.offset_y.unwrap_or(0.0);
                if dx == 0.0 && dy == 0.0 { continue; }
                if compact_dynamic {
                    let rows = relationship.label.as_str().lines().count()
                        + relationship.technology.as_ref().map_or(0, |t| t.as_str().lines().count())
                        + relationship.description.as_ref().map_or(0, |t| t.as_str().lines().count());
                    cfg.v_spacing = cfg.v_spacing.max((rows as f64 * 14.0 + 2.0 * dy.abs() + 24.0).min(620.0));
                    continue;
                }
                let width = [&relationship.label, relationship.technology.as_ref().unwrap_or(&relationship.label),
                    relationship.description.as_ref().unwrap_or(&relationship.label)]
                    .into_iter().flat_map(|text| text.as_str().lines())
                    .map(|line| line.chars().map(|ch| if ch.is_ascii() { 8.0 } else { 14.0 }).sum::<f64>())
                    .fold(0.0_f64, f64::max);
                // Protect the authored offset with a real caption corridor; relying
                // on the original 60-unit rank gap can bury the label under nodes.
                cfg.h_spacing = cfg.h_spacing.max((width + 2.0 * dx.abs() + if c4.diagram_kind == "Dynamic" { 60.0 } else { 36.0 }).min(620.0));
            }
            let mut layout = flowchart::layout(&ast, &cfg);
            if !c4.title.is_empty() { layout.pie_title = Some(c4.title.clone()); }
            for changed in c4.relationships.iter().filter_map(|relationship| relationship.appearance.as_ref().map(|appearance| (relationship, appearance))) {
                let (relationship, appearance) = changed;
                if let Some(edge) = layout.edges.iter_mut().find(|edge| edge.from == relationship.from && edge.to == relationship.to) {
                    edge.stroke_color = appearance.line_color.clone();
                    edge.c4_label_color = appearance.text_color.clone();
                    if appearance.offset_x.is_some() || appearance.offset_y.is_some() {
                        edge.c4_slide_label = c4.layout_rows.is_some();
                        edge.c4_label_offset = Some(crate::types::Point {
                            x: appearance.offset_x.unwrap_or(0.0),
                            y: appearance.offset_y.unwrap_or(0.0),
                        });
                    }
                }
            }
            crate::c4_deployment::partition(c4, &mut layout, &cfg);
            layout
        }
        DiagramAst::ZenUml(zenuml) => {
            // ZenUML is a sequence dialect: lower onto the sequence layout so
            // `if` / `else` / `loop` frames render like sequence control
            // blocks. `call` messages stay solid, `return` messages go dashed.
            let events = if zenuml.events.is_empty() {
                (0..zenuml.messages.len())
                    .map(|index| xmermaid_parser::ast::SequenceEvent::Message { message_index: index })
                    .collect()
            } else {
                zenuml.events.clone()
            };
            let ast = xmermaid_parser::ast::SequenceAst {
                participants: zenuml
                    .participants
                    .iter()
                    .map(|id| xmermaid_parser::ast::SequenceParticipant {
                        id: id.clone(),
                        label: Label::sanitize(id),
                        kind: xmermaid_parser::ast::SequenceParticipantKind::Participant,
                    })
                    .collect(),
                messages: zenuml
                    .messages
                    .iter()
                    .map(|message| xmermaid_parser::ast::SequenceMessage {
                        from: message.from.clone(),
                        to: message.to.clone(),
                        label: message.label.clone(),
                        line_style: if message.kind == "return" {
                            xmermaid_parser::ast::SequenceMessageLineStyle::Dashed
                        } else {
                            xmermaid_parser::ast::SequenceMessageLineStyle::Solid
                        },
                        end_marker: xmermaid_parser::ast::SequenceMessageEnd::Arrow,
                        activate_target: false,
                        deactivate_source: false,
                        bidirectional: false,
                    })
                    .collect(),
                events,
                boxes: Vec::new(),
            };
            sequence::layout(&ast, config)
        }
    }
}

fn requirement_layout(ast: &xmermaid_parser::ast::RequirementAst, config: &LayoutConfig) -> LayoutResult {
    use xmermaid_parser::ast::{Edge, EdgeMarker, EdgeStyle, FlowDirection, FlowchartAst, Node, NodeShape};

    let field = |name: &str, value: &Label| Label::join(&[Label::sanitize(name), value.clone()], " ");
    let node = |name: &Label, shape, lines: Vec<Label>| Node {
        id: name.as_str().to_string(),
        label: Some(Label::join(&lines, "\n")),
        shape,
        classes: vec![],
        styles: vec![],
        style: ast.styles.get(name.as_str()).cloned(),
        icon: None,
    };
    let mut nodes = Vec::with_capacity(ast.requirements.len() + ast.elements.len());
    for r in &ast.requirements {
        let kind = match r.kind.as_str() {
            "functionalRequirement" => "Functional requirement",
            "interfaceRequirement" => "Interface requirement",
            "performanceRequirement" => "Performance requirement",
            "physicalRequirement" => "Physical requirement",
            "designConstraint" => "Design constraint",
            _ => "Requirement",
        };
        let mut lines = vec![Label::sanitize(kind), r.name.clone()];
        for (key, value) in [("ID:", &r.id), ("Risk:", &r.risk), ("Verify:", &r.verify_method)] {
            if let Some(value) = value {
                lines.push(field(key, value));
            }
        }
        if let Some(text) = &r.text {
            lines.push(text.clone());
        }
        nodes.push(node(&r.name, NodeShape::Rect, lines));
    }
    for e in &ast.elements {
        let mut lines = vec![Label::sanitize("Element"), e.name.clone()];
        for (key, value) in [("Type:", &e.element_type), ("Doc:", &e.doc_ref)] {
            if let Some(value) = value {
                lines.push(field(key, value));
            }
        }
        nodes.push(node(&e.name, NodeShape::Rounded, lines));
    }

    let direction = ast.direction.clone().unwrap_or(FlowDirection::TD);
    let mut cfg = config.clone();
    cfg.direction = match direction {
        FlowDirection::TD => crate::types::FlowDirection::TB,
        FlowDirection::BT => crate::types::FlowDirection::BT,
        FlowDirection::LR => crate::types::FlowDirection::LR,
        FlowDirection::RL => crate::types::FlowDirection::RL,
    };
    if !ast.relationships.is_empty() {
        let max_label_width = ast
            .relationships
            .iter()
            .map(|r| r.label.as_str().chars().map(|ch| if ch.is_ascii() { 7.5 } else { 13.0 }).sum::<f64>())
            .fold(0.0_f64, f64::max);
        match cfg.direction {
            crate::types::FlowDirection::LR | crate::types::FlowDirection::RL => {
                cfg.h_spacing = cfg.h_spacing.max((max_label_width + 40.0).clamp(108.0, 160.0));
            }
            crate::types::FlowDirection::TB | crate::types::FlowDirection::BT => {
                cfg.v_spacing = cfg.v_spacing.max(72.0);
            }
        }
    }
    let edges = ast.relationships.iter().map(|r| {
        let contains = r.label == "contains";
        Edge {
            from: r.from.clone(),
            to: r.to.clone(),
            style: if contains { EdgeStyle::Line } else { EdgeStyle::Dotted },
            label: Some(r.label.clone()),
            min_length: 1,
            start_marker: contains.then_some(EdgeMarker::RequirementContains),
            end_marker: (!contains).then_some(EdgeMarker::RequirementArrow),
        }
    }).collect();
    flowchart::layout(&FlowchartAst { direction, nodes, edges, subgraphs: vec![], link_styles: vec![] }, &cfg)
}

/// Lower an architecture diagram onto the flowchart graph.
///
/// Services and junctions become nodes, relationships become edges, and each
/// group becomes a container that wraps its own services and junctions plus
/// the containers of its child groups. A group with nothing inside has no
/// content to wrap, so it is lowered as a dashed node instead: that keeps the
/// group visible and keeps relationships to it routable.
fn architecture_flowchart(architecture: &xmermaid_parser::ast::ArchitectureAst) -> xmermaid_parser::ast::FlowchartAst {
    use xmermaid_parser::ast::{Edge, EdgeMarker, EdgeStyle, FlowDirection, Icon, Node, NodeShape, NodeStyle, Subgraph};

    // Does `group_id` directly contain a service, a junction, or a child group?
    let has_children = |group_id: &str| {
        architecture.services.iter().any(|service| service.group.as_deref() == Some(group_id))
            || architecture.junctions.iter().any(|junction| junction.group.as_deref() == Some(group_id))
            || architecture.groups.iter().any(|child| child.group.as_deref() == Some(group_id))
    };
    // The parent of a group is always declared before it, so the recursion
    // cannot loop.
    fn containers(
        architecture: &xmermaid_parser::ast::ArchitectureAst,
        has_children: &impl Fn(&str) -> bool,
        parent: Option<&str>,
    ) -> Vec<Subgraph> {
        architecture
            .groups
            .iter()
            .filter(|group| group.group.as_deref() == parent && has_children(&group.id))
            .map(|group| Subgraph {
                direction: None,
                title: group.label.clone(),
                id: Some(group.id.clone()),
                nodes: architecture
                    .services
                    .iter()
                    .filter(|service| service.group.as_deref() == Some(group.id.as_str()))
                    .map(|service| service.id.clone())
                    .chain(architecture.junctions.iter().filter(|junction| junction.group.as_deref() == Some(group.id.as_str())).map(|junction| junction.id.clone()))
                    // Child groups with nothing inside were lowered to nodes,
                    // so they are ordinary members of this container.
                    .chain(architecture.groups.iter().filter(|child| child.group.as_deref() == Some(group.id.as_str()) && !has_children(&child.id)).map(|child| child.id.clone()))
                    .collect(),
                subgraphs: containers(architecture, has_children, Some(&group.id)),
                write_scope: None,
                icon: group.icon.clone().map(Icon::Glyph),
            })
            .collect()
    }

    let service_nodes = architecture.services.iter().map(|service| {
        let icon = match (&service.icon, &service.icon_text) {
            (Some(name), _) => Some(Icon::Glyph(name.clone())),
            (None, Some(text)) => Some(Icon::Text(text.clone())),
            (None, None) => None,
        };
        // An untitled service keeps an empty caption instead of falling back
        // to the id, which Mermaid does not draw either — unless it has no
        // icon either: a service with nothing to show falls back to its id
        // like any other unlabeled node.
        let has_content = icon.is_some() || !service.label.is_empty();
        Node {
            id: service.id.clone(),
            label: has_content.then(|| service.label.clone()),
            shape: if matches!(service.icon.as_deref(), Some("database" | "disk")) { NodeShape::Cylinder } else { NodeShape::Rounded },
            icon,
            classes: vec![], styles: vec![], style: None,
        }
    });
    let empty_group_nodes = architecture.groups.iter().filter(|group| !has_children(&group.id)).map(|group| {
        let icon = group.icon.clone().map(Icon::Glyph);
        Node {
            id: group.id.clone(),
            label: (icon.is_some() || !group.label.is_empty()).then(|| group.label.clone()),
            shape: NodeShape::Rect,
            icon,
            // Dashed like a container, because it is one with nothing inside.
            style: Some(NodeStyle { stroke_dasharray: Some("6,4".to_string()), ..NodeStyle::default() }),
            classes: vec![], styles: vec![],
        }
    });
    let junction_nodes = architecture.junctions.iter().map(|junction| Node {
        id: junction.id.clone(), label: Some(Label::sanitize("")), shape: NodeShape::Circle, classes: vec![], styles: vec![], style: None, icon: None,
    });

    xmermaid_parser::ast::FlowchartAst {
        direction: FlowDirection::LR,
        nodes: service_nodes.chain(junction_nodes).chain(empty_group_nodes).collect(),
        edges: architecture.relationships.iter().map(|relationship| Edge {
            from: relationship.from.clone(), to: relationship.to.clone(),
            style: if relationship.arrow_at_target { EdgeStyle::Arrow } else { EdgeStyle::Line },
            // `-[title]->` is an ordinary edge label.
            label: (!relationship.title.is_empty()).then(|| relationship.title.clone()),
            min_length: 1,
            start_marker: relationship.arrow_at_source.then_some(EdgeMarker::Arrow),
            end_marker: None,
        }).collect(),
        subgraphs: containers(architecture, &has_children, None),
        link_styles: Vec::new(),
    }
}
