//! `<br>` label fidelity across every diagram family.
//!
//! AI models write `<br/>` inside labels of every diagram family. The parser
//! contract is uniform: `sanitize_label_text` converts the tag into a real
//! line break and strips any other markup, so no literal `<br` can reach the
//! rendered text and the label keeps its intended multi-line shape. This suite
//! pins that contract for the families the ai-syntax-scan corpus flags.

use xmermaid_parser::{parse, DiagramAst};

fn parse_as(source: &str) -> DiagramAst {
    parse(source).expect("source should parse")
}

/// Asserts the family label carries a line break and no literal markup.
fn assert_broken_line(label: &str) {
    assert!(
        label.contains('\n'),
        "label {label:?} should contain a real line break"
    );
    assert!(
        !label.contains('<'),
        "label {label:?} leaked literal markup"
    );
    assert!(label.contains("BRPROBE"), "label {label:?} lost its text");
}

#[test]
fn swimlane_node_labels_break_lines() {
    let DiagramAst::Swimlanes(ast) =
        parse_as("swimlane-beta LR\n  subgraph You\n    a[Report<br/>BRPROBE]\n  end")
    else {
        panic!("expected swimlanes");
    };
    assert_broken_line(ast.nodes[0].label.as_deref().unwrap());
}

#[test]
fn gantt_task_title_and_section_labels_break_lines() {
    let DiagramAst::Gantt(ast) =
        parse_as("gantt\n  title Plan<br/>BRPROBE\n  section Sec<br/>BRPROBE\n  Task<br/>BRPROBE :done, 2024-01-01, 30d")
    else {
        panic!("expected gantt");
    };
    assert_broken_line(&ast.title);
    assert_broken_line(&ast.tasks[0].section);
    assert_broken_line(&ast.tasks[0].label);
}

#[test]
fn pie_slice_and_title_labels_break_lines() {
    let DiagramAst::Pie(ast) = parse_as("pie\n  title T<br/>BRPROBE\n  \"a<br/>BRPROBE\" : 1")
    else {
        panic!("expected pie");
    };
    assert_broken_line(&ast.title);
    assert_broken_line(&ast.slices[0].label);
}

#[test]
fn quadrant_point_labels_break_lines() {
    let DiagramAst::Quadrant(ast) = parse_as("quadrantChart\n  A<br/>BRPROBE: [0.3, 0.6]")
    else {
        panic!("expected quadrant");
    };
    assert_broken_line(&ast.points[0].label);
}

#[test]
fn sankey_node_names_break_lines() {
    let DiagramAst::Sankey(ast) = parse_as("sankey-beta\nA<br/>BRPROBE,B,10") else {
        panic!("expected sankey");
    };
    assert_broken_line(ast.nodes.iter().find(|n| n.contains("BRPROBE")).unwrap());
}

#[test]
fn xychart_title_breaks_lines() {
    let DiagramAst::XyChart(ast) = parse_as(
        "xychart-beta\n  title \"T<br/>BRPROBE\"\n  x-axis [a, b]\n  y-axis 0 --> 10\n  bar [1, 2]",
    ) else {
        panic!("expected xychart");
    };
    assert_broken_line(&ast.title);
}

#[test]
fn block_labels_break_lines() {
    let DiagramAst::Block(ast) = parse_as("block-beta\n  columns 2\n  A[\"Label<br/>BRPROBE\"] B")
    else {
        panic!("expected block");
    };
    assert_broken_line(&ast.blocks.iter().find(|b| b.label.contains("BRPROBE")).unwrap().label);
}

#[test]
fn packet_field_labels_break_lines() {
    let DiagramAst::Packet(ast) = parse_as("packet\n  0-7: \"A<br/>BRPROBE\"") else {
        panic!("expected packet");
    };
    assert_broken_line(&ast.fields[0].label);
}

#[test]
fn kanban_task_labels_break_lines() {
    let DiagramAst::Kanban(ast) = parse_as("kanban\n  done[A]\n    t1[Task<br/>BRPROBE]") else {
        panic!("expected kanban");
    };
    let task = ast
        .columns
        .iter()
        .flat_map(|column| &column.tasks)
        .find(|task| task.label.contains("BRPROBE"))
        .unwrap();
    assert_broken_line(&task.label);
}

#[test]
fn radar_axis_labels_break_lines() {
    let DiagramAst::Radar(ast) = parse_as(
        "radar-beta\n  axis a[\"A<br/>BRPROBE\"], b[\"B\"], c[\"C\"]\n  curve x{1, 2, 3}\n  min 0\n  max 5",
    ) else {
        panic!("expected radar");
    };
    assert_broken_line(&ast.axes[0].label);
}

#[test]
fn event_modeling_entity_labels_break_lines() {
    let DiagramAst::EventModeling(ast) = parse_as("eventmodeling\n  tf 01 ui A<br/>BRPROBE") else {
        panic!("expected event modeling");
    };
    assert_broken_line(&ast.frames.iter().find(|f| f.entity.contains("BRPROBE")).unwrap().entity);
}

#[test]
fn treemap_leaf_labels_break_lines() {
    let DiagramAst::Treemap(ast) = parse_as("treemap-beta\n\"Root\"\n  \"Child<br/>BRPROBE\": 10")
    else {
        panic!("expected treemap");
    };
    assert_broken_line(&ast.nodes.iter().find(|n| n.label.contains("BRPROBE")).unwrap().label);
}

#[test]
fn venn_set_names_break_lines() {
    let DiagramAst::Venn(ast) = parse_as("venn-beta\n  set A<br/>BRPROBE\n  set B") else {
        panic!("expected venn");
    };
    assert_broken_line(&ast.sets.iter().find(|s| s.label.contains("BRPROBE")).unwrap().label);
}

#[test]
fn venn_bare_set_id_derives_from_the_first_sanitized_line() {
    // The id is what `union` references; it must agree with the name the
    // chart displays instead of keeping the raw `<br/>` markup.
    let DiagramAst::Venn(ast) = parse_as("venn-beta\n  set A<br/>B\n  set C\n  union A,C") else {
        panic!("expected venn");
    };
    let set = ast.sets.iter().find(|s| s.label.contains('\n')).unwrap();
    assert_eq!(set.id, "A");
    assert_eq!(set.label, "A\nB");
    assert_eq!(ast.unions.len(), 1);
}

#[test]
fn quadrant_rejects_a_label_that_is_only_markup() {
    // `<br/>` sanitizes to an empty string; such a point is rejected instead
    // of rendering as an invisible, empty-labelled dot.
    let error = parse("quadrantChart\n  <br/>: [0.3, 0.6]").unwrap_err();
    assert!(error.to_string().contains("Invalid quadrant point"), "{error}");
}

#[test]
fn ishikawa_effect_and_cause_labels_break_lines() {
    let DiagramAst::Ishikawa(ast) =
        parse_as("ishikawa-beta\n  Effect<br/>BRPROBE\n  Category\n    Cause") else {
        panic!("expected ishikawa");
    };
    assert_broken_line(&ast.effect);
    assert_eq!(ast.causes[0].label, "Category");
}

#[test]
fn wardley_title_breaks_lines() {
    let DiagramAst::Wardley(ast) =
        parse_as("wardley-beta\ntitle Map<br/>BRPROBE\nanchor A [0.9, 0.8]") else {
        panic!("expected wardley");
    };
    assert_broken_line(&ast.title);
}

#[test]
fn cynefin_item_labels_break_lines() {
    let DiagramAst::Cynefin(ast) = parse_as("cynefin-beta\n  clear\n  \"a<br/>BRPROBE\"") else {
        panic!("expected cynefin");
    };
    let clear = ast.domains.iter().find(|domain| domain.id == "clear").unwrap();
    let item = clear.items.iter().find(|item| item.contains("BRPROBE")).unwrap();
    assert_broken_line(item);
}

/// Class notes parse into `ClassAst::notes` with sanitized text and validated
/// targets; they used to be accepted and silently skipped.
#[test]
fn class_notes_parse_in_every_form() {
    let source = [
        "classDiagram",
        "  class Animal",
        "  note for Animal \"Animals are living\"", 
        "  note left of Animal \"left hint\"",
        "  note right of Animal \"right hint\"",
        "  note \"floating\"",
        "  note for Animal unquoted text",
        "  class Duck",
        "  Animal <|-- Duck",
    ].join("\n");
    let DiagramAst::Class(ast) = parse_as(&source) else { panic!("expected class") };
    assert_eq!(ast.notes.len(), 5);
    assert_eq!(ast.notes[0].target.as_deref(), Some("Animal"));
    assert_eq!(ast.notes[0].text, "Animals are living");
    assert_eq!(ast.notes[1].text, "left hint");
    assert_eq!(ast.notes[2].text, "right hint");
    assert_eq!(ast.notes[3].target, None);
    assert_eq!(ast.notes[3].text, "floating");
    assert_eq!(ast.notes[4].text, "unquoted text");
}

#[test]
fn class_note_text_gets_line_breaks_and_markup_stripped() {
    let DiagramAst::Class(ast) = parse_as(
        "classDiagram\n  class A\n  note for A \"one<br/>two <b>bold</b>\"",
    ) else { panic!("expected class") };
    assert_eq!(ast.notes[0].text, "one\ntwo bold");
}

#[test]
fn class_note_unknown_target_fails_closed() {
    let error = parse("classDiagram\n  class A\n  note for Missing \"text\"").unwrap_err();
    assert!(error.to_string().contains("declared class"), "{error}");
}

#[test]
fn class_note_empty_text_fails_closed() {
    let error = parse("classDiagram\n  class A\n  note for A \"<br/>\"").unwrap_err();
    assert!(error.to_string().contains("non-empty"), "{error}");
}

/// Sankey `config:` blocks and YAML fences are accepted; `showValues` flows
/// into the AST. Unknown keys are ignored here (the TS analyzer warns).
#[test]
fn sankey_config_blocks_parse_showvalues() {
    let DiagramAst::Sankey(ast) = parse_as("sankey-beta\nconfig:\n  showValues: true\nA,B,10") else {
        panic!("expected sankey");
    };
    assert!(ast.show_values);
}

#[test]
fn sankey_yaml_fence_parses_and_defaults_to_false() {
    let DiagramAst::Sankey(ast) = parse_as("sankey-beta\n---\nconfig:\n  showValues: true\n---\nA,B,10") else {
        panic!("expected sankey");
    };
    assert!(ast.show_values);
    let DiagramAst::Sankey(plain) = parse_as("sankey-beta\nA,B,10") else {
        panic!("expected sankey");
    };
    assert!(!plain.show_values);
}

#[test]
fn sankey_config_unknown_keys_are_ignored_without_failing() {
    let DiagramAst::Sankey(ast) = parse_as("sankey-beta\nconfig:\n  showValues: true\n  nodeWidth: 20\nA,B,10") else {
        panic!("expected sankey");
    };
    assert!(ast.show_values);
    assert_eq!(ast.links.len(), 1);
}

/// Wardley `evolve` directives parse with the target coordinate and optional
/// label; unknown components fail closed.
#[test]
fn wardley_evolve_parses_coordinate_and_optional_label() {
    let DiagramAst::Wardley(ast) = parse_as("wardley-beta\ncomponent A [0.3, 0.5]\nevolve A 0.8 [Evolved A]") else {
        panic!("expected wardley");
    };
    assert_eq!(ast.evolutions.len(), 1);
    assert_eq!(ast.evolutions[0].component, "A");
    assert_eq!(ast.evolutions[0].x, 0.8);
    assert_eq!(ast.evolutions[0].label.as_deref(), Some("Evolved A"));
    let bare = parse_as("wardley-beta\ncomponent A [0.3, 0.5]\nevolve A 0.9");
    let DiagramAst::Wardley(plain) = bare else { panic!("expected wardley") };
    assert_eq!(plain.evolutions[0].label, None);
}

#[test]
fn wardley_evolve_rejects_unknown_component_and_out_of_range_target() {
    let unknown = parse("wardley-beta\ncomponent A [0.3, 0.5]\nevolve Ghost 0.8").unwrap_err();
    assert!(unknown.to_string().contains("declared component"), "{unknown}");
    let out_of_range = parse("wardley-beta\ncomponent A [0.3, 0.5]\nevolve A 1.4").unwrap_err();
    assert!(out_of_range.to_string().contains("between 0 and 1"), "{out_of_range}");
}

/// Kanban `@{ assigned: ... }` / `@{ priority: ... }` combine into a card
/// subtitle; unknown keys are ignored here (the TS analyzer warns).
#[test]
fn kanban_metadata_combines_assigned_and_priority_into_subtitle() {
    let DiagramAst::Kanban(ast) = parse_as("kanban\n  todo[T]\n    t1[Ship it]@{ ticket: X-1, assigned: bob, priority: high }") else {
        panic!("expected kanban");
    };
    let task = &ast.columns[0].tasks[0];
    assert_eq!(task.ticket.as_deref(), Some("X-1"));
    assert_eq!(task.subtitle.as_deref(), Some("@bob \u{b7} !high"));
    let DiagramAst::Kanban(no_meta) = parse_as("kanban\n  todo[T]\n    t1[Bare]") else {
        panic!("expected kanban");
    };
    assert_eq!(no_meta.columns[0].tasks[0].subtitle, None);
}

#[test]
fn kanban_unknown_metadata_keys_do_not_fail() {
    let DiagramAst::Kanban(ast) = parse_as("kanban\n  todo[T]\n    t1[X]@{ due: 2026-01-01 }") else {
        panic!("expected kanban");
    };
    assert_eq!(ast.columns[0].tasks[0].subtitle, None);
}
