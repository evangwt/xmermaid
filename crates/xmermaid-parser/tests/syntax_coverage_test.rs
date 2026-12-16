use xmermaid_parser::{parse, DiagramAst, EdgeMarker, EdgeStyle, FlowDirection, NodeShape, SequenceEvent};

/// Helper: parse input and return the FlowchartAst (panics on error or non-flowchart).
fn fc(input: &str) -> xmermaid_parser::FlowchartAst {
    match parse(input).unwrap() {
        DiagramAst::Flowchart(fc) => fc,
        other => panic!("expected Flowchart, got {:?}", other),
    }
}

/// Helper: find a node by ID in the flowchart.
fn find_node<'a>(
    fc: &'a xmermaid_parser::FlowchartAst,
    id: &str,
) -> Option<&'a xmermaid_parser::Node> {
    fc.nodes.iter().find(|n| n.id == id)
}

// ============================================================
//  1. GRAPH TYPE DECLARATION
// ============================================================

#[test]
fn test_graph_keyword() {
    let ast = parse("graph TD\n  A-->B").unwrap();
    assert!(matches!(ast, DiagramAst::Flowchart(_)));
}

#[test]
fn test_flowchart_keyword() {
    let ast = parse("flowchart TD\n  A-->B").unwrap();
    assert!(matches!(ast, DiagramAst::Flowchart(_)));
}

#[test]
fn test_graph_and_flowchart_produce_same_ast() {
    let g1 = parse("graph TD\n  A-->B").unwrap();
    let g2 = parse("flowchart TD\n  A-->B").unwrap();
    let json1 = serde_json::to_string(&g1).unwrap();
    let json2 = serde_json::to_string(&g2).unwrap();
    assert_eq!(json1, json2);
}

// ============================================================
//  2. DIRECTION SPECIFIERS
// ============================================================

#[test]
fn test_direction_td() {
    let fc = fc("graph TD\n  A-->B");
    assert_eq!(fc.direction, FlowDirection::TD);
}

#[test]
fn test_direction_tb() {
    let fc = fc("graph TB\n  A-->B");
    assert_eq!(fc.direction, FlowDirection::TD); // TB aliases to TD
}

#[test]
fn test_direction_bt() {
    let fc = fc("graph BT\n  A-->B");
    assert_eq!(fc.direction, FlowDirection::BT);
}

#[test]
fn test_direction_lr() {
    let fc = fc("graph LR\n  A-->B");
    assert_eq!(fc.direction, FlowDirection::LR);
}

#[test]
fn test_direction_rl() {
    let fc = fc("graph RL\n  A-->B");
    assert_eq!(fc.direction, FlowDirection::RL);
}

// ============================================================
//  3. NODE SHAPES — Classic bracket syntax
// ============================================================

#[test]
fn test_shape_rect_bracket() {
    let fc = fc("graph TD\n  A[Rectangle]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Rectangle"));
}

#[test]
fn test_shape_rounded_paren() {
    let fc = fc("graph TD\n  A(Rounded)");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rounded);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Rounded"));
}

#[test]
fn test_shape_circle_double_paren() {
    let fc = fc("graph TD\n  A((Circle))");
    assert_eq!(fc.nodes[0].shape, NodeShape::Circle);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Circle"));
}

#[test]
fn test_shape_implicit_rect_no_brackets() {
    let fc = fc("graph TD\n  A");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_empty_rect_label() {
    let fc = fc("graph TD\n  A[]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_empty_rounded_label() {
    let fc = fc("graph TD\n  A()");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rounded);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_circle_with_spaces() {
    let fc = fc("graph TD\n  A((My Circle Node))");
    assert_eq!(fc.nodes[0].shape, NodeShape::Circle);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("My Circle Node"));
}

// ─── Newly supported shapes ────────────────────────────────────

#[test]
fn test_shape_diamond() {
    let fc = fc("graph TD\n  A{Diamond}");
    assert_eq!(fc.nodes[0].shape, NodeShape::Diamond);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Diamond"));
}

#[test]
fn test_shape_diamond_empty_label() {
    let fc = fc("graph TD\n  A{}");
    assert_eq!(fc.nodes[0].shape, NodeShape::Diamond);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_hexagon() {
    let fc = fc("graph TD\n  A{{Hexagon}}");
    assert_eq!(fc.nodes[0].shape, NodeShape::Hexagon);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Hexagon"));
}

#[test]
fn test_shape_hexagon_empty_label() {
    let fc = fc("graph TD\n  A{{}}");
    assert_eq!(fc.nodes[0].shape, NodeShape::Hexagon);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_double_circle() {
    let fc = fc("graph TD\n  A(((Double Circle)))");
    assert_eq!(fc.nodes[0].shape, NodeShape::DoubleCircle);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Double Circle"));
}

#[test]
fn test_shape_double_circle_empty_label() {
    let fc = fc("graph TD\n  A((()))");
    assert_eq!(fc.nodes[0].shape, NodeShape::DoubleCircle);
    assert_eq!(fc.nodes[0].label, None);
}

#[test]
fn test_shape_asymmetric() {
    let fc = fc("graph TD\n  A>Asymmetric]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Asymmetric);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Asymmetric"));
}

#[test]
fn test_shape_parallelogram() {
    let fc = fc("graph TD\n  A[/Parallelogram/]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Parallelogram);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Parallelogram"));
}

#[test]
fn test_shape_trapezoid() {
    let fc = fc("graph TD\n  A[\\Trapezoid\\]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Trapezoid);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Trapezoid"));
}

#[test]
fn test_shape_subroutine() {
    let fc = fc("graph TD\n  A[[Subroutine]]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Subroutine);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Subroutine"));
}

#[test]
fn test_diamond_in_decision_tree() {
    let fc = fc("graph TD\n  A[Start]-->B{Decision}\n  B-->C[Yes]\n  B-->D[No]");
    let b = find_node(&fc, "B").unwrap();
    assert_eq!(b.shape, NodeShape::Diamond);
    assert_eq!(b.label.as_deref(), Some("Decision"));
    let a = find_node(&fc, "A").unwrap();
    assert_eq!(a.shape, NodeShape::Rect);
}

// ─── All shapes in one diagram ─────────────────────────────────

#[test]
fn test_all_supported_shapes_in_diagram() {
    let fc = fc("graph TD\n  A[Rect]-->B(Rounded)-->C((Circle))-->D{Diamond}-->E{{Hexagon}}-->F(((DoubleCircle)))-->G>Asymmetric]-->H[/Parallelogram/]-->I[\\Trapezoid\\]-->J[[Subroutine]]");
    assert_eq!(fc.nodes.len(), 10);
    assert_eq!(find_node(&fc, "A").unwrap().shape, NodeShape::Rect);
    assert_eq!(find_node(&fc, "B").unwrap().shape, NodeShape::Rounded);
    assert_eq!(find_node(&fc, "C").unwrap().shape, NodeShape::Circle);
    assert_eq!(find_node(&fc, "D").unwrap().shape, NodeShape::Diamond);
    assert_eq!(find_node(&fc, "E").unwrap().shape, NodeShape::Hexagon);
    assert_eq!(find_node(&fc, "F").unwrap().shape, NodeShape::DoubleCircle);
    assert_eq!(find_node(&fc, "G").unwrap().shape, NodeShape::Asymmetric);
    assert_eq!(find_node(&fc, "H").unwrap().shape, NodeShape::Parallelogram);
    assert_eq!(find_node(&fc, "I").unwrap().shape, NodeShape::Trapezoid);
    assert_eq!(find_node(&fc, "J").unwrap().shape, NodeShape::Subroutine);
}

// ─── Falsification: unsupported shapes ─────────────────────────

#[test]
fn test_stadium_shape_is_supported() {
    let fc = fc("graph TD\n  A([Stadium])");
    let node = find_node(&fc, "A").unwrap();
    assert_eq!(node.shape, NodeShape::Stadium, "([text]) parses as Stadium");
    assert_eq!(node.label.as_deref(), Some("Stadium"));
}

#[test]
fn test_cylinder_shape_is_supported() {
    let fc = fc("graph TD\n  A[(Database)]");
    let node = find_node(&fc, "A").unwrap();
    assert_eq!(node.shape, NodeShape::Cylinder, "[(text)] parses as Cylinder");
    assert_eq!(node.label.as_deref(), Some("Database"));
}

#[test]
fn test_falsify_expanded_shape_syntax_unsupported() {
    // Expanded shape syntax (@{ shape: ... }) is not yet supported.
    // The @ token is Unknown and is skipped; the node gets default Rect shape.
    let result = parse("graph TD\n  A@{ shape: cloud }");
    if let Ok(DiagramAst::Flowchart(fc)) = result {
        let node = find_node(&fc, "A");
        if let Some(n) = node {
            assert_eq!(
                n.shape,
                NodeShape::Rect,
                "expanded shape syntax should not change the node shape"
            );
        }
    }
    // If it errors, that's also acceptable
}

// ============================================================
//  4. EDGE/LINK TYPES
// ============================================================

#[test]
fn test_edge_arrow() {
    let fc = fc("graph TD\n  A-->B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Arrow);
}

#[test]
fn test_edge_line() {
    let fc = fc("graph TD\n  A---B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Line);
}

#[test]
fn test_edge_dotted() {
    let fc = fc("graph TD\n  A-.-B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Dotted);
}

#[test]
fn test_edge_dotted_with_arrow() {
    let fc = fc("graph TD\n  A-.->B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Dotted);
}

#[test]
fn test_edge_thick() {
    let fc = fc("graph TD\n  A==>B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Thick);
}

#[test]
fn test_edge_thick_line() {
    let fc = fc("graph TD\n  A===B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Thick, "=== is a thick line edge");
}

#[test]
fn test_edge_invisible() {
    let fc = fc("graph TD\n  A~~~B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Invisible);
}

// ─── Extended link length ────────────────────────────────────────

#[test]
fn test_edge_extended_arrow() {
    let fc = fc("graph TD\n  A--->B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Arrow);
}

#[test]
fn test_edge_extended_line() {
    let fc = fc("graph TD\n  A----B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Line);
    assert_eq!(fc.edges[0].min_length, 3, "extra dashes request more spacing");
}

#[test]
fn test_edge_extended_thick() {
    let fc = fc("graph TD\n  A===>B");
    assert_eq!(fc.edges[0].style, EdgeStyle::Thick);
    assert_eq!(fc.edges[0].min_length, 2, "===> has one more segment than ==>");
}

// ─── Edge labels (now supported) ───────────────────────────────

#[test]
fn test_edge_label_with_pipe() {
    let fc = fc("graph TD\n  A-->|my label|B");
    assert_eq!(fc.edges.len(), 1);
    assert_eq!(fc.edges[0].label.as_deref(), Some("my label"));
}

#[test]
fn test_multiple_edge_labels() {
    let fc = fc("graph TD\n  A-->|first|B-->|second|C");
    assert_eq!(fc.edges.len(), 2);
    assert_eq!(fc.edges[0].label.as_deref(), Some("first"));
    assert_eq!(fc.edges[1].label.as_deref(), Some("second"));
}

#[test]
fn test_edge_without_label_is_none() {
    // Edges without explicit pipe-delimited labels have label: None.
    let fc = fc("graph TD\n  A-->B");
    assert_eq!(fc.edges.len(), 1);
    assert_eq!(fc.edges[0].label, None);
}

#[test]
fn test_mixed_labeled_and_unlabeled_edges() {
    let fc = fc("graph TD\n  A-->|labeled|B-->C");
    assert_eq!(fc.edges.len(), 2);
    assert_eq!(fc.edges[0].label.as_deref(), Some("labeled"));
    assert_eq!(fc.edges[1].label, None);
}

// ─── Falsification: unsupported edge types ───────────────────────

#[test]
fn test_bidirectional_arrow_is_supported() {
    let fc = fc("graph TD\n  A<-->B");
    assert_eq!(fc.edges.len(), 1);
    assert_eq!(fc.edges[0].from, "A");
    assert_eq!(fc.edges[0].to, "B");
    assert!(fc.edges[0].start_marker.is_some(), "bidirectional edges mark the start");
    assert!(fc.edges[0].end_marker.is_some(), "bidirectional edges mark the end");
}

#[test]
fn test_circle_edge_is_supported() {
    let fc = fc("graph TD\n  A--oB");
    assert_eq!(fc.edges[0].to, "B");
    assert_eq!(fc.edges[0].end_marker, Some(EdgeMarker::Circle));
}

#[test]
fn test_cross_edge_is_supported() {
    let fc = fc("graph TD\n  A--xB");
    assert_eq!(fc.edges[0].to, "B");
    assert_eq!(fc.edges[0].end_marker, Some(EdgeMarker::Cross));
}

#[test]
fn test_inline_edge_label_is_supported() {
    let base = fc("graph TD\n  A-- text -->B");
    assert_eq!(base.edges.len(), 1, "inline labels attach to a single edge");
    assert_eq!(base.edges[0].label.as_deref(), Some("text"));
    assert_eq!(base.edges[0].from, "A");
    assert_eq!(base.edges[0].to, "B");
    let quoted = fc("graph TD\n  A -- \"yes ok\" --> B");
    assert_eq!(quoted.edges[0].label.as_deref(), Some("yes ok"));
    assert_eq!(quoted.nodes.len(), 2, "quoted label words stay a label, not a node");
}

#[test]
fn test_edge_id_syntax_is_accepted_and_ignored() {
    // Edge ID syntax (`e1@-->`) parses cleanly; the id carries no render
    // semantics in static output, so the edge is A-->B with no spurious node.
    for source in ["graph TD\n  A e1@-->B", "graph TD\n  A e1@--> B", "graph TD\n  A e2@-- label --> B"] {
        let result = parse(source);
        let Ok(DiagramAst::Flowchart(fc)) = result else {
            panic!("edge ID source should parse: {}", source);
        };
        assert_eq!(fc.edges.len(), 1, "single edge for: {}", source);
        assert_eq!(fc.edges[0].from, "A");
        assert_eq!(fc.edges[0].to, "B");
        assert_eq!(fc.nodes.len(), 2, "no spurious node for: {}", source);
    }
    let labeled = fc("graph TD\n  A e2@-- label --> B");
    assert_eq!(labeled.edges[0].label.as_deref(), Some("label"));
}

// ============================================================
//  5. EDGE CHAINING
// ============================================================

#[test]
fn test_chain_two_edges() {
    let fc = fc("graph TD\n  A-->B-->C");
    assert_eq!(fc.nodes.len(), 3);
    assert_eq!(fc.edges.len(), 2);
    assert_eq!(fc.edges[0].from, "A");
    assert_eq!(fc.edges[0].to, "B");
    assert_eq!(fc.edges[1].from, "B");
    assert_eq!(fc.edges[1].to, "C");
}

#[test]
fn test_chain_four_edges() {
    let fc = fc("graph TD\n  A-->B-->C-->D-->E");
    assert_eq!(fc.nodes.len(), 5);
    assert_eq!(fc.edges.len(), 4);
}

#[test]
fn test_chain_mixed_styles() {
    let fc = fc("graph TD\n  A-->B---C-.->D==>E");
    assert_eq!(fc.edges.len(), 4);
    assert_eq!(fc.edges[0].style, EdgeStyle::Arrow);
    assert_eq!(fc.edges[1].style, EdgeStyle::Line);
    assert_eq!(fc.edges[2].style, EdgeStyle::Dotted);
    assert_eq!(fc.edges[3].style, EdgeStyle::Thick);
}

#[test]
fn test_chain_with_labels() {
    let fc = fc("graph TD\n  A[Start]-->B[Mid]-->C[End]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Start"));
    assert_eq!(fc.nodes[1].label.as_deref(), Some("Mid"));
    assert_eq!(fc.nodes[2].label.as_deref(), Some("End"));
}

#[test]
fn test_chain_with_shapes() {
    let fc = fc("graph TD\n  A[Rect]-->B(Rounded)-->C((Circle))");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
    assert_eq!(fc.nodes[1].shape, NodeShape::Rounded);
    assert_eq!(fc.nodes[2].shape, NodeShape::Circle);
}

// ─── & operator (now supported) ────────────────────────────────

#[test]
fn test_ampersand_operator() {
    let fc = fc("graph TD\n  A-->B&C");
    // & creates additional nodes on the same line
    assert!(fc.nodes.iter().any(|n| n.id == "A"));
    assert!(fc.nodes.iter().any(|n| n.id == "B"));
    assert!(fc.nodes.iter().any(|n| n.id == "C"));
}

#[test]
fn test_ampersand_chain() {
    let fc = fc("graph TD\n  A-->B&C&D");
    assert!(fc.nodes.iter().any(|n| n.id == "A"));
    assert!(fc.nodes.iter().any(|n| n.id == "B"));
    assert!(fc.nodes.iter().any(|n| n.id == "C"));
    assert!(fc.nodes.iter().any(|n| n.id == "D"));
}

// ============================================================
//  6. NODE ID RULES
// ============================================================

#[test]
fn test_node_id_single_char() {
    let fc = fc("graph TD\n  A-->B");
    assert_eq!(fc.nodes[0].id, "A");
    assert_eq!(fc.nodes[1].id, "B");
}

#[test]
fn test_node_id_alphanumeric() {
    let fc = fc("graph TD\n  Node1-->Node2");
    assert_eq!(fc.nodes[0].id, "Node1");
    assert_eq!(fc.nodes[1].id, "Node2");
}

#[test]
fn test_node_id_with_underscore() {
    let fc = fc("graph TD\n  my_node-->your_node");
    assert_eq!(fc.nodes[0].id, "my_node");
}

#[test]
fn test_node_id_camelcase() {
    let fc = fc("graph TD\n  startNode-->endNode");
    assert_eq!(fc.nodes[0].id, "startNode");
}

#[test]
fn test_node_id_numeric() {
    let fc = fc("graph TD\n  n1-->n2-->n3");
    assert_eq!(fc.nodes.len(), 3);
}

#[test]
fn test_node_display_id_as_label() {
    // No explicit label — id is used as display text
    let fc = fc("graph TD\n  ProcessA-->ProcessB");
    assert_eq!(fc.nodes[0].label, None);
    // Renderer should use id as fallback
    assert_eq!(fc.nodes[0].id, "ProcessA");
}

// ─── Falsification: reserved words and unsupported IDs ─────────

#[test]
fn test_falsify_end_as_node_id() {
    // "end" is a reserved word in Mermaid for subgraph termination.
    // In the current lexer, "end" is a Keyword, not a NodeId.
    // This means it cannot be used as a node ID, which is correct behavior.
    let result = parse("graph TD\n  end-->B");
    // The parser sees Keyword("end") in the flowchart body and skips it.
    // This is the correct behavior for a reserved word.
    assert!(
        result.is_ok(),
        "'end' is correctly treated as a keyword, not a node ID"
    );
}

#[test]
fn test_hyphenated_node_id_is_supported() {
    match parse("graph TD\n  my-node-->B") {
        Ok(DiagramAst::Flowchart(fc)) => {
            assert!(fc.nodes.iter().any(|n| n.id == "my-node"));
            assert_eq!(fc.edges[0].from, "my-node");
            assert_eq!(fc.edges[0].to, "B");
        }
        _ => panic!("Expected Flowchart AST"),
    }
}

// ============================================================
//  7. LABEL TEXT RULES
// ============================================================

#[test]
fn test_label_with_spaces() {
    let fc = fc("graph TD\n  A[Hello World]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Hello World"));
}

#[test]
fn test_label_with_colon() {
    let fc = fc("graph TD\n  A[Status: Active]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Status: Active"));
}

#[test]
fn test_label_with_equals() {
    let fc = fc("graph TD\n  A[x=1]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("x=1"));
}

#[test]
fn test_label_with_numbers() {
    let fc = fc("graph TD\n  A[Step 123]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Step 123"));
}

#[test]
fn test_label_trimmed() {
    let fc = fc("graph TD\n  A[  padded  ]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("padded"));
}

// ─── Falsification: special label syntax ─────────────────────────

#[test]
fn test_falsify_unicode_quotes_in_label() {
    // A["Unicode"] — surrounding quote delimiters are stripped in InLabel state
    let fc = fc("graph TD\n  A[\"Unicode\"]");
    // The " delimiters are stripped; inner text is preserved literally
    assert_eq!(fc.nodes[0].label.as_ref().unwrap(), "Unicode");
}

#[test]
fn test_markdown_string_labels_are_sanitized_to_text() {
    // A["`**Bold**`"] — markdown strings are sanitized to their plain text:
    // the fence and emphasis markers are dropped, the words remain.
    let fc = fc("graph TD\n  A[\"`**Bold**`\"]");
    let label = fc.nodes[0].label.as_ref().unwrap();
    assert_eq!(label, "Bold");
}

#[test]
fn test_entity_codes_are_decoded() {
    let first = fc("graph TD\n  A[#35;]");
    assert_eq!(first.nodes[0].label.as_deref(), Some("#"));
    let second = fc("graph TD\n  A[heart #9829;]");
    assert_eq!(second.nodes[0].label.as_deref(), Some("heart \u{2665}"));
}

#[test]
fn test_html_labels_are_sanitized_to_text() {
    // <br> variants become line breaks; markup tags are stripped; escaped
    // entities stay literal text.
    let br = fc("graph TD\n  A[\"Line one<br/>Line two\"]");
    assert_eq!(br.nodes[0].label.as_deref(), Some("Line one\nLine two"));
    let br_variants = fc("graph TD\n  A[\"a<br>b<br />c<BR>d\"]");
    assert_eq!(br_variants.nodes[0].label.as_deref(), Some("a\nb\nc\nd"));
    let bold = fc("graph TD\n  A[\"<b>Bold</b> title\"]");
    assert_eq!(bold.nodes[0].label.as_deref(), Some("Bold title"));
    let span = fc("graph TD\n  A[\"<span style=\\\"color:red\\\">red</span>\"]");
    assert_eq!(span.nodes[0].label.as_deref(), Some("red"));
    let escaped = fc("graph TD\n  A[\"use &lt;b&gt; carefully\"]");
    assert_eq!(escaped.nodes[0].label.as_deref(), Some("use <b> carefully"));
    let stray = fc("graph TD\n  A[\"a < b and c > d\"]");
    assert_eq!(stray.nodes[0].label.as_deref(), Some("a < b and c > d"));
    let edge = fc("graph TD\n  A -->|\"yes<br/>ok\"| B");
    assert_eq!(edge.edges[0].label.as_deref(), Some("yes\nok"));
}

/// Batch 1 of the `<br/>` label-fidelity fix: the labels of these 12 families
/// all flow through `flowchart::layout`, whose `wrap_label` already splits on
/// `\n`. They previously never reached `sanitize_label_text`, so a raw `<br/>`
/// was painted verbatim. Each family must now turn `<br/>` into a real break.
#[test]
fn test_br_line_breaks_across_flowchart_layout_families() {
    fn br_ok(label: &str, needle: &str, ctx: &str) {
        assert!(label.contains(needle), "{ctx}: expected {needle:?} in {label:?}");
        assert!(!label.contains("<br"), "{ctx}: raw <br must not survive in {label:?}");
    }

    match parse("classDiagram\n  class A\n  A --> B : \"rel<br/>X\"").unwrap() {
        DiagramAst::Class(ast) => br_ok(&ast.relations[0].label, "rel\nX", "class"),
        other => panic!("class: {other:?}"),
    }
    match parse("stateDiagram-v2\n  state \"desc<br/>X\" as s1\n  s1 --> s2").unwrap() {
        DiagramAst::State(ast) => {
            let s1 = ast.states.iter().find(|state| state.id == "s1").expect("state s1");
            br_ok(s1.label.as_deref().unwrap_or_default(), "desc\nX", "state");
        }
        other => panic!("state: {other:?}"),
    }
    match parse("erDiagram\n  A ||--o{ B : has<br/>X").unwrap() {
        DiagramAst::Er(ast) => br_ok(&ast.relationships[0].label, "has\nX", "er"),
        other => panic!("er: {other:?}"),
    }
    match parse("architecture-beta\n  service a(server)[A<br/>X]\n  service b(database)[B]\n  a:R --> L:b").unwrap() {
        DiagramAst::Architecture(ast) => br_ok(&ast.services[0].label, "A\nX", "architecture"),
        other => panic!("architecture: {other:?}"),
    }
    match parse("journey\n  section S\n    Task<br/>X: 5: Actor").unwrap() {
        DiagramAst::UserJourney(ast) => br_ok(&ast.tasks[0].label, "Task\nX", "user-journey"),
        other => panic!("user-journey: {other:?}"),
    }
    match parse("timeline\n  2020 : Event<br/>X").unwrap() {
        DiagramAst::Timeline(ast) => br_ok(&ast.entries[0].events[0], "Event\nX", "timeline"),
        other => panic!("timeline: {other:?}"),
    }
    match parse("mindmap\n  root((M))\n    A[Square<br/>X]").unwrap() {
        DiagramAst::Mindmap(ast) => br_ok(&ast.nodes[1].label, "Square\nX", "mindmap"),
        other => panic!("mindmap: {other:?}"),
    }
    match parse("tree\n  Root\n    Child<br/>X").unwrap() {
        DiagramAst::Treeview(ast) => br_ok(&ast.nodes[1].label, "Child\nX", "treeview"),
        other => panic!("treeview: {other:?}"),
    }
    match parse("requirementDiagram\n  requirement R {\n    id: 1\n    text: hi<br/>X\n  }").unwrap() {
        DiagramAst::Requirement(ast) => {
            br_ok(ast.requirements[0].text.as_deref().unwrap_or_default(), "hi\nX", "requirement");
        }
        other => panic!("requirement: {other:?}"),
    }
    match parse("gitGraph\n  commit id: \"v1<br/>X\"").unwrap() {
        DiagramAst::GitGraph(ast) => {
            assert_eq!(ast.commits[0].id, "v1<br/>X", "gitgraph id must stay raw for identity");
            br_ok(ast.commits[0].display_label.as_deref().unwrap_or_default(), "v1\nX", "gitgraph");
        }
        other => panic!("gitgraph: {other:?}"),
    }
    match parse("C4Context\n  Person(u, \"User<br/>X\")\n  System(s, \"Sys\")\n  Rel(u, s, \"uses\")").unwrap() {
        DiagramAst::C4(ast) => br_ok(&ast.elements[0].label, "User\nX", "c4"),
        other => panic!("c4: {other:?}"),
    }
    match parse("zenuml\n  A->B: hello<br/>X").unwrap() {
        DiagramAst::ZenUml(ast) => br_ok(&ast.messages[0].label, "hello\nX", "zenuml"),
        other => panic!("zenuml: {other:?}"),
    }
}

/// Security invariants for the batch-1 label channel: an entity-escaped
/// `&lt;br/&gt;` stays literal text (never a line break), and active markup
/// such as `<script>` / `<img onerror>` is stripped to inert text.
#[test]
fn test_html_label_security_invariants_across_families() {
    match parse("classDiagram\n  class A\n  A --> B : \"a &lt;br/&gt; b\"").unwrap() {
        DiagramAst::Class(ast) => {
            let label = &ast.relations[0].label;
            assert!(label.contains("<br/>"), "class escaped entity must stay literal: {label:?}");
            assert!(!label.contains('\n'), "class escaped entity must not become a break: {label:?}");
        }
        other => panic!("class: {other:?}"),
    }
    match parse("erDiagram\n  A ||--o{ B : a &lt;br/&gt; b").unwrap() {
        DiagramAst::Er(ast) => {
            let label = &ast.relationships[0].label;
            assert!(label.contains("<br/>"), "er escaped entity must stay literal: {label:?}");
            assert!(!label.contains('\n'), "er escaped entity must not become a break: {label:?}");
        }
        other => panic!("er: {other:?}"),
    }
    match parse("C4Context\n  Person(u, \"a &lt;br/&gt; b\")\n  System(s, \"Sys\")\n  Rel(u, s, \"uses\")").unwrap() {
        DiagramAst::C4(ast) => {
            let label = &ast.elements[0].label;
            assert!(label.contains("<br/>"), "c4 escaped entity must stay literal: {label:?}");
            assert!(!label.contains('\n'), "c4 escaped entity must not become a break: {label:?}");
        }
        other => panic!("c4: {other:?}"),
    }
    match parse("classDiagram\n  class A\n  A --> B : \"<script>alert(1)</script>\"").unwrap() {
        DiagramAst::Class(ast) => {
            let label = &ast.relations[0].label;
            assert!(!label.contains("<script"), "class <script> must be stripped: {label:?}");
        }
        other => panic!("class: {other:?}"),
    }
    match parse("zenuml\n  A->B: <img src=x onerror=alert(1)>").unwrap() {
        DiagramAst::ZenUml(ast) => {
            let label = &ast.messages[0].label;
            assert!(!label.contains("<img"), "zenuml <img> must be stripped: {label:?}");
            assert!(!label.contains("onerror"), "zenuml onerror text must be stripped: {label:?}");
        }
        other => panic!("zenuml: {other:?}"),
    }
}

/// The gitgraph display label is normalized, but `id` stays raw, so identity
/// lookups (here cherry-pick) still match the original text.
#[test]
fn test_gitgraph_cherry_pick_matches_raw_id() {
    let source = "gitGraph\n  commit id: \"a<br/>b\"\n  branch feat\n  checkout feat\n  cherry-pick id: \"a<br/>b\"";
    let ast = match parse(source).unwrap() {
        DiagramAst::GitGraph(gitgraph) => gitgraph,
        other => panic!("gitgraph: {other:?}"),
    };
    assert_eq!(ast.commits[0].id, "a<br/>b", "raw id preserved for identity");
    assert_eq!(ast.commits[0].display_label.as_deref(), Some("a\nb\nmain"), "display label normalized");
    assert_eq!(ast.commits.len(), 2, "cherry-pick resolved the raw id and added a commit");
}

#[test]
fn test_flowchart_style_statements_accept_common_cosmetic_properties() {
    // font-size, text-align, etc. are accepted (value-validated) and ignored.
    let styled = fc(
        "graph TD\n  A --> B\n  classDef green fill:#9f6,stroke:#333,font-size:14px\n  class A green",
    );
    assert_eq!(styled.nodes.len(), 2);
    let inline = fc("graph TD\n  A --> B\n  style A fill:#f9f,stroke:#333,text-align:center,font-weight:bold");
    assert_eq!(inline.nodes.len(), 2);
    // Values that could smuggle non-style shapes still fail closed.
    let bad = parse("graph TD\n  A --> B\n  classDef green fill:#9f6,font-family:expression(alert(1))");
    assert!(bad.is_err(), "unsafe font-family value must fail");
}

#[test]
fn test_falsify_fontawesome_in_label_unsupported() {
    // A[fa:fa-car Text] — fa: parsed as regular label text
    let fc = fc("graph TD\n  A[fa:fa-car Text]");
    assert_eq!(fc.nodes[0].label.as_deref(), Some("fa:fa-car Text"));
}

// ============================================================
//  8. SUBGRAPH SYNTAX (now supported)
// ============================================================

#[test]
fn test_basic_subgraph() {
    let fc = fc("graph TD\n  subgraph sg\n    A-->B\n  end");
    assert_eq!(fc.subgraphs.len(), 1);
    assert_eq!(fc.subgraphs[0].title, "sg");
    // Nodes defined inside the subgraph exist in the top-level node list
    assert!(fc.nodes.iter().any(|n| n.id == "A"));
    assert!(fc.nodes.iter().any(|n| n.id == "B"));
}

#[test]
fn test_subgraph_with_title() {
    let fc = fc("graph TD\n  subgraph myId [My Title]\n    A-->B\n  end");
    assert_eq!(fc.subgraphs.len(), 1);
    // When bracketed title is provided, it should be used as the title
    assert_eq!(fc.subgraphs[0].title, "My Title");
}

#[test]
fn test_subgraph_with_direction() {
    let fc = fc("graph TD\n  subgraph S1\n    direction LR\n    A-->B\n  end");
    assert_eq!(fc.subgraphs.len(), 1);
    assert_eq!(fc.subgraphs[0].title, "S1");
    // "direction" keyword should be consumed, not create a spurious node
    assert!(
        !fc.nodes.iter().any(|n| n.id == "direction"),
        "direction keyword inside subgraph should not create a node"
    );
}

#[test]
fn test_nested_subgraph() {
    let fc = fc("graph TD\n  subgraph outer\n    subgraph inner\n      A-->B\n    end\n  end");
    assert_eq!(fc.subgraphs.len(), 1);
    assert_eq!(fc.subgraphs[0].title, "outer");
    assert_eq!(fc.subgraphs[0].subgraphs.len(), 1);
    assert_eq!(fc.subgraphs[0].subgraphs[0].title, "inner");
}

#[test]
fn test_falsify_edge_to_subgraph_unsupported() {
    // Edges pointing to a subgraph ID are not properly supported — the
    // subgraph is not recognized as a compound edge target.
    let fc = fc("flowchart TD\n  A-->sub1\n  subgraph sub1\n    B-->C\n  end");
    // The subgraph exists
    assert_eq!(fc.subgraphs.len(), 1);
    assert_eq!(fc.subgraphs[0].title, "sub1");
    // An edge to "sub1" may exist as a regular node reference,
    // but there is no semantic edge-to-subgraph support.
    let _ = fc; // acknowledge the parse succeeds without special semantics
}

// ============================================================
//  9. STYLE AND CLASSDEF SYNTAX
// ============================================================

#[test]
fn test_classdef_is_applied_after_class_assignment() {
    let fc = fc("graph TD\n  A-->B\n  classDef myClass fill:#f9f\n  class A myClass");
    assert_eq!(fc.nodes.len(), 2);
    assert_eq!(fc.edges.len(), 1);
    assert_eq!(find_node(&fc, "A").unwrap().style.as_ref().unwrap().fill.as_deref(), Some("#f9f"));
}

#[test]
fn test_style_statement_is_parsed_but_skipped() {
    let fc = fc("graph TD\n  A-->B\n  style A fill:#f9f,stroke:#333");
    assert_eq!(fc.nodes.len(), 2);
    assert_eq!(fc.edges.len(), 1);
    // Style info is not applied to nodes
    let a = find_node(&fc, "A").unwrap();
    assert!(a.styles.is_empty());
}

#[test]
fn test_inline_class_assignment_is_supported() {
    match parse("graph TD\n  A:::myClass-->B\n  classDef myClass fill:#ff0000") {
        Ok(DiagramAst::Flowchart(fc)) => {
            assert_eq!(fc.edges.len(), 1);
            assert_eq!(fc.edges[0].from, "A");
            let node = fc.nodes.iter().find(|n| n.id == "A").unwrap();
            assert_eq!(node.classes, vec!["myClass".to_string()]);
            assert_eq!(node.style.as_ref().and_then(|s| s.fill.as_deref()), Some("#ff0000"));
        }
        _ => panic!("Expected Flowchart AST"),
    }
}

#[test]
fn test_link_style_statement_is_supported() {
    match parse("graph TD\n  A-->B\n  linkStyle 0 stroke:#ff3000, stroke-width:3px") {
        Ok(DiagramAst::Flowchart(fc)) => {
            assert_eq!(fc.nodes.len(), 2, "linkStyle must not create spurious nodes");
            assert_eq!(fc.link_styles.len(), 1);
            let link_style = &fc.link_styles[0];
            assert_eq!(link_style.indices, vec![0]);
            assert_eq!(link_style.style.stroke.as_deref(), Some("#ff3000"));
            assert_eq!(link_style.style.stroke_width.as_deref(), Some("3px"));
        }
        _ => panic!("Expected Flowchart AST"),
    }
}

// ============================================================
//  10. CLICK SYNTAX (parsed but skipped)
// ============================================================

#[test]
fn test_click_callback_is_parsed_but_skipped() {
    let fc = fc("graph TD\n  A-->B\n  click A callback");
    assert_eq!(fc.nodes.len(), 2);
    assert_eq!(fc.edges.len(), 1);
}

#[test]
fn test_click_url_is_parsed_but_skipped() {
    let fc = fc("graph TD\n  A-->B\n  click A \"https://example.com\"");
    assert_eq!(fc.nodes.len(), 2);
    assert_eq!(fc.edges.len(), 1);
}

// ============================================================
//  11. COMMENTS (now supported)
// ============================================================

#[test]
fn test_comments_are_ignored() {
    let fc = fc("graph TD\n  %% This is a comment\n  A-->B");
    assert_eq!(fc.nodes.len(), 2);
    assert_eq!(fc.edges.len(), 1);
}

#[test]
fn test_multiple_comments() {
    let fc = fc("graph TD\n  %% Comment 1\n  A-->B\n  %% Comment 2\n  B-->C");
    assert_eq!(fc.nodes.len(), 3);
    assert_eq!(fc.edges.len(), 2);
}

// ============================================================
//  12. SEMICOLONS AS STATEMENT SEPARATORS (now supported)
// ============================================================

#[test]
fn test_semicolon_separator() {
    let fc = fc("graph TD\n  A-->B; B-->C");
    assert_eq!(fc.nodes.len(), 3);
    assert_eq!(fc.edges.len(), 2);
}

#[test]
fn test_multiple_semicolons() {
    let fc = fc("graph TD\n  A-->B; B-->C; C-->D");
    assert_eq!(fc.nodes.len(), 4);
    assert_eq!(fc.edges.len(), 3);
}

// ============================================================
//  13. MULTI-LINE / BLANK LINES
// ============================================================

#[test]
fn test_multiline_statements() {
    let fc = fc("graph TD\n  A-->B\n  B-->C\n  C-->D");
    assert_eq!(fc.nodes.len(), 4);
    assert_eq!(fc.edges.len(), 3);
}

#[test]
fn test_extra_blank_lines() {
    let fc = fc("graph TD\n\n  A-->B\n\n\n  B-->C\n");
    assert_eq!(fc.nodes.len(), 3);
    assert_eq!(fc.edges.len(), 2);
}

#[test]
fn test_leading_whitespace() {
    let fc = fc("graph TD\n    A-->B");
    assert_eq!(fc.nodes.len(), 2);
}

// ============================================================
//  14. COMPLEX REAL-WORLD DIAGRAMS
// ============================================================

#[test]
fn test_ci_cd_pipeline() {
    let fc = fc("graph LR\n  A[Code Commit]-->B[Build]-->C[Test]-->D[Deploy]");
    assert_eq!(fc.nodes.len(), 4);
    assert_eq!(fc.edges.len(), 3);
    assert_eq!(fc.direction, FlowDirection::LR);
    assert_eq!(fc.nodes[0].label.as_deref(), Some("Code Commit"));
    assert_eq!(fc.nodes[3].label.as_deref(), Some("Deploy"));
}

#[test]
fn test_decision_tree() {
    // Use diamond shape for decision node
    let fc = fc("graph TD\n  A[Start]-->B{Decision}\n  B-->C[Yes Path]\n  B-->D[No Path]");
    assert_eq!(fc.nodes.len(), 4);
    assert_eq!(fc.edges.len(), 3);
    let b = find_node(&fc, "B").unwrap();
    assert_eq!(b.shape, NodeShape::Diamond);
}

#[test]
fn test_state_machine_like() {
    let fc = fc("graph TD\n  Idle-->Running\n  Running-->Paused\n  Paused-->Running\n  Running-->Stopped\n  Idle-->Stopped");
    assert_eq!(fc.nodes.len(), 4);
    assert_eq!(fc.edges.len(), 5);
    let edges: Vec<_> = fc
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.to.as_str()))
        .collect();
    assert!(edges.contains(&("Idle", "Running")));
    assert!(edges.contains(&("Running", "Paused")));
    assert!(edges.contains(&("Paused", "Running")));
    assert!(edges.contains(&("Running", "Stopped")));
    assert!(edges.contains(&("Idle", "Stopped")));
}

#[test]
fn test_microservice_architecture() {
    let fc = fc("graph LR\n  Gateway-->AuthService\n  Gateway-->OrderService\n  Gateway-->UserService\n  OrderService-->Database\n  UserService-->Database\n  AuthService-->Cache");
    assert_eq!(fc.nodes.len(), 6);
    assert_eq!(fc.edges.len(), 6);
}

#[test]
fn test_multi_branch_with_merge() {
    let fc = fc("graph TD\n  A-->B\n  A-->C\n  A-->D\n  B-->E\n  C-->E\n  D-->E");
    assert_eq!(fc.nodes.len(), 5);
    assert_eq!(fc.edges.len(), 6);
    let e_incoming = fc.edges.iter().filter(|e| e.to == "E").count();
    assert_eq!(e_incoming, 3);
}

#[test]
fn test_wide_graph_10_nodes() {
    let fc = fc("graph LR\n  N1-->N2-->N3-->N4-->N5-->N6-->N7-->N8-->N9-->N10");
    assert_eq!(fc.nodes.len(), 10);
    assert_eq!(fc.edges.len(), 9);
}

#[test]
fn test_star_topology() {
    let fc = fc("graph TD\n  Hub-->S1\n  Hub-->S2\n  Hub-->S3\n  Hub-->S4\n  Hub-->S5");
    assert_eq!(fc.nodes.len(), 6);
    assert_eq!(fc.edges.len(), 5);
    let hub_outgoing = fc.edges.iter().filter(|e| e.from == "Hub").count();
    assert_eq!(hub_outgoing, 5);
}

#[test]
fn test_mixed_shapes_and_styles() {
    let fc = fc("graph TD\n  A[Start]-->B(Process)\n  B-.->C((Check))\n  C==>D[End]");
    assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
    assert_eq!(fc.nodes[1].shape, NodeShape::Rounded);
    assert_eq!(fc.nodes[2].shape, NodeShape::Circle);
    assert_eq!(fc.nodes[3].shape, NodeShape::Rect);
    assert_eq!(fc.edges[0].style, EdgeStyle::Arrow);
    assert_eq!(fc.edges[1].style, EdgeStyle::Dotted);
    assert_eq!(fc.edges[2].style, EdgeStyle::Thick);
}

// ============================================================
//  15. EDGE PROPERTIES
// ============================================================

#[test]
fn test_edge_min_length_always_one() {
    let fc = fc("graph TD\n  A-->B");
    for edge in &fc.edges {
        assert_eq!(edge.min_length, 1, "min_length always 1");
    }
}

#[test]
fn test_node_classes_always_empty() {
    let fc = fc("graph TD\n  A-->B");
    for node in &fc.nodes {
        assert!(node.classes.is_empty(), "Node classes not supported in MVP");
    }
}

#[test]
fn test_node_styles_always_empty() {
    // The `styles` field on Node is Vec<String> but style info
    // from classDef/style/class statements is not applied to nodes.
    let fc = fc("graph TD\n  A[Hello]-->B[World]");
    for node in &fc.nodes {
        assert!(
            node.styles.is_empty(),
            "node {} has styles: {:?}",
            node.id,
            node.styles
        );
    }
}

#[test]
fn test_subgraphs_not_empty_when_present() {
    // Subgraphs are now supported; a diagram with subgraphs should
    // have a non-empty subgraphs vec.
    let fc = fc("graph TD\n  subgraph sg\n    A-->B\n  end");
    assert!(
        !fc.subgraphs.is_empty(),
        "Subgraphs should be populated when defined"
    );
}

#[test]
fn test_subgraphs_empty_when_absent() {
    let fc = fc("graph TD\n  A-->B");
    assert!(
        fc.subgraphs.is_empty(),
        "Subgraphs should be empty when not defined"
    );
}

// ============================================================
//  16. YAML FRONT MATTER / CONFIG (metadata consumed, config ignored)
// ============================================================

// The accessibility layer consumes leading front matter (title and accDescr)
// and blanks it out, so the diagram body parses and renders; front-matter
// config values are deliberately ignored rather than applied.
#[test]
fn test_yaml_front_matter_is_consumed_and_ignored() {
    let result = parse("---\nconfig:\n  flowchart:\n    curve: stepBefore\n---\ngraph TD\n  A-->B");
    assert!(result.is_ok(), "front matter config must be consumed and ignored: {:?}", result.err());
}

#[test]
fn test_front_matter_title_before_line_based_diagrams() {
    // skip(1)-style family parsers must land on the real header after the
    // front matter block is blanked out.
    let gantt = parse("---\ntitle: T\n---\ngantt\n  section S\n  T : 2024-01-01, 1d");
    assert!(gantt.is_ok(), "front matter before gantt must parse: {:?}", gantt.err());
}

// ============================================================
//  17. OTHER DIAGRAM TYPES (not supported)
// ============================================================

#[test]
fn test_sequence_diagram_is_parsed() {
    assert!(matches!(
        parse("sequenceDiagram\n  A->>B: Hello"),
        Ok(DiagramAst::Sequence(_))
    ));
}

#[test]
fn test_class_diagram_is_parsed() {
    assert!(matches!(
        parse("classDiagram\n  class A"),
        Ok(DiagramAst::Class(_))
    ));
}

#[test]
fn test_class_diagram_classdef_and_class_assignment_apply_styles() {
    let Ok(DiagramAst::Class(ast)) = parse(
        "classDiagram\n  class Foo\n  Foo : +int size\n  classDef green fill:#9f6,stroke:#333,font-size:14px\n  class Foo green",
    ) else {
        panic!("classDef sources must parse");
    };
    assert_eq!(ast.styles.len(), 1, "assignment resolves the classDef to one style");
    assert_eq!(ast.styles[0].class, "Foo");
    assert_eq!(ast.styles[0].style.fill.as_deref(), Some("#9f6"));
    // Assignments referencing an unknown classDef are tolerated (no style).
    let unknown = parse("classDiagram\n  class Foo\n  class Foo missing");
    assert!(matches!(unknown, Ok(DiagramAst::Class(_))));
    // cssClass and click are accepted no-ops.
    let noops = parse("classDiagram\n  class Foo\n  cssClass foo green\n  click Foo callback \"tooltip\"");
    assert!(matches!(noops, Ok(DiagramAst::Class(_))));
}

#[test]
fn test_sequence_labels_are_sanitized() {
    let Ok(DiagramAst::Sequence(ast)) = parse("sequenceDiagram\n  A->>B: step 1<br/>step 2\n  Note over A: <b>warn</b>") else {
        panic!("sequence source must parse");
    };
    assert_eq!(ast.messages[0].label, "step 1\nstep 2");
    let note = ast.events.iter().find_map(|event| match event {
        SequenceEvent::Note { text, .. } => Some(text.clone()),
        _ => None,
    });
    assert_eq!(note.as_deref(), Some("warn"));
}

#[test]
fn test_state_diagram_pseudostates_are_supported() {
    match parse("stateDiagram-v2\n  [*]-->A\n  A --> [*]") {
        Ok(DiagramAst::State(state)) => {
            let ids: Vec<&str> = state.states.iter().map(|state| state.id.as_str()).collect();
            assert!(ids.contains(&"__start__"));
            assert!(ids.contains(&"__end__"));
        }
        _ => panic!("Expected State AST"),
    }
}

#[test]
fn test_er_diagram_is_parsed() {
    assert!(matches!(parse("erDiagram\n  A||--o{B:contains"), Ok(DiagramAst::Er(_))));
}

#[test]
fn test_falsify_gantt_diagram() {
    assert!(parse("gantt\n  title A").is_err());
}

#[test]
fn test_pie_diagram_basic_subset() {
    assert!(matches!(
        parse("pie title A\n  \"B\": 1"),
        Ok(DiagramAst::Pie(_))
    ));
}

#[test]
fn test_mindmap_diagram_basic_subset() {
    assert!(matches!(
        parse("mindmap\n  Root\n    Child"),
        Ok(DiagramAst::Mindmap(_))
    ));
}

// ============================================================
//  18. NODE DEDUPLICATION SEMANTICS
// ============================================================

#[test]
fn test_dedup_bare_reference_never_erases_an_existing_label() {
    let fc = fc("graph TD\n  A[First]-->B\n  A-->C");
    let a = fc.nodes.iter().find(|n| n.id == "A").unwrap();
    assert_eq!(a.label.as_deref(), Some("First"));
}

#[test]
fn test_dedup_target_appears_later_with_label() {
    let fc = fc("graph TD\n  A-->B\n  C-->B[Labeled]");
    // Mermaid flowDb.addVertex updates explicitly supplied text independently.
    assert_eq!(fc.nodes.iter().filter(|n| n.id == "B").count(), 1);
    assert_eq!(fc.nodes[1].id, "B", "the first endpoint preserves its insertion order");
    assert_eq!(fc.nodes[1].label.as_deref(), Some("Labeled"));
}

#[test]
fn test_dedup_same_node_different_edges() {
    let fc = fc("graph TD\n  A-->B\n  C-->B\n  D-->B");
    let b_count = fc.nodes.iter().filter(|n| n.id == "B").count();
    assert_eq!(b_count, 1);
}

#[test]
fn test_dedup_self_loop() {
    let fc = fc("graph TD\n  A-->A");
    assert_eq!(fc.nodes.len(), 1);
    assert_eq!(fc.edges[0].from, "A");
    assert_eq!(fc.edges[0].to, "A");
}

// ============================================================
//  19. AST SERIALIZATION COMPATIBILITY
// ============================================================

#[test]
fn test_json_contains_type_tag() {
    let ast = parse("graph TD\n  A-->B").unwrap();
    let json = serde_json::to_string(&ast).unwrap();
    assert!(
        json.contains("\"type\""),
        "JSON must contain type discriminator"
    );
}

#[test]
fn test_json_roundtrip_preserves_all_fields() {
    let ast = parse("graph LR\n  A[Start]-->B(End)").unwrap();
    let json = serde_json::to_string(&ast).unwrap();
    let back: DiagramAst = serde_json::from_str(&json).unwrap();

    match (ast, back) {
        (DiagramAst::Flowchart(a), DiagramAst::Flowchart(b)) => {
            assert_eq!(a.direction, b.direction);
            assert_eq!(a.nodes.len(), b.nodes.len());
            assert_eq!(a.edges.len(), b.edges.len());
            for i in 0..a.nodes.len() {
                assert_eq!(a.nodes[i].id, b.nodes[i].id);
                assert_eq!(a.nodes[i].label, b.nodes[i].label);
                assert_eq!(a.nodes[i].shape, b.nodes[i].shape);
            }
        }
        _ => panic!("Type mismatch"),
    }
}

// ============================================================
//  20. ERROR MESSAGES
// ============================================================

#[test]
fn test_error_missing_direction_contains_line_info() {
    let result = parse("graph\n  A-->B");
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("line"), "Error should mention line number");
}

#[test]
fn test_error_unexpected_token_describes_expected() {
    let result = parse("TD\n  A-->B");
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("Keyword") || msg.contains("Expected"),
        "Error should describe what was expected"
    );
}
