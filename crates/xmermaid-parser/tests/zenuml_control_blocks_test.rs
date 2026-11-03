//! ZenUML control-block parsing.
//!
//! `if` / `else` / `loop` / `for` / `foreach` / `while` blocks (including the
//! one-line `} else {` closer AI output prefers) parse into a sequence-style
//! event stream: one `alt` frame per if with `else` dividers, one `loop`
//! frame per loop-like keyword, and `BlockEnd` on each closing brace.

use xmermaid_parser::{parse, DiagramAst};

fn zenuml(source: &str) -> xmermaid_parser::ZenUmlAst {
    match parse(source).expect("source should parse") {
        DiagramAst::ZenUml(ast) => ast,
        other => panic!("expected zenuml, got {other:?}"),
    }
}

#[test]
fn if_block_emits_alt_frame_with_condition_label() {
    let ast = zenuml("zenuml\n  if (ok) {\n    A->B: yes\n  }");
    assert_eq!(ast.messages.len(), 1);
    assert!(matches!(
        ast.events.first(),
        Some(xmermaid_parser::SequenceEvent::BlockStart { block, label, .. })
            if matches!(block, xmermaid_parser::SequenceBlockKind::Alt) && label == "ok"
    ));
    assert!(matches!(ast.events.get(1), Some(xmermaid_parser::SequenceEvent::Message { message_index: 0 })));
    assert!(matches!(ast.events.get(2), Some(xmermaid_parser::SequenceEvent::BlockEnd)));
}

#[test]
fn one_line_else_closer_is_a_divider_not_a_new_frame() {
    // `} else {` must keep the if frame open and emit an Else divider —
    // exactly like sequence `alt` / `else` / `end`.
    let ast = zenuml("zenuml\n  if (ok) {\n    A->B: yes\n  } else {\n    B-->A: no\n  }");
    let kinds: Vec<&xmermaid_parser::SequenceEvent> = ast.events.iter().collect();
    assert!(matches!(kinds[0], xmermaid_parser::SequenceEvent::BlockStart { .. }));
    assert!(matches!(kinds[1], xmermaid_parser::SequenceEvent::Message { .. }));
    assert!(matches!(
        kinds[2],
        xmermaid_parser::SequenceEvent::BlockDivider { divider, .. }
            if matches!(divider, xmermaid_parser::SequenceBlockDividerKind::Else)
    ));
    assert!(matches!(kinds[3], xmermaid_parser::SequenceEvent::Message { .. }));
    assert!(matches!(kinds[4], xmermaid_parser::SequenceEvent::BlockEnd));
}

#[test]
fn else_if_becomes_a_labeled_divider() {
    let ast = zenuml("zenuml\n  if (a) {\n    A->B: x\n  } else if (b) {\n    B->A: y\n  }");
    assert!(matches!(
        ast.events.get(2),
        Some(xmermaid_parser::SequenceEvent::BlockDivider { divider, label })
            if matches!(divider, xmermaid_parser::SequenceBlockDividerKind::Else) && label == "b"
    ));
}

#[test]
fn loop_for_while_open_loop_frames_with_keyword_labels() {
    for source in [
        "zenuml\n  loop {\n    A->B: x\n  }",
        "zenuml\n  loop retry {\n    A->B: x\n  }",
        "zenuml\n  for (each item) {\n    A->B: x\n  }",
        "zenuml\n  while (ready) {\n    A->B: x\n  }",
    ] {
        let ast = zenuml(source);
        assert!(
            matches!(
                ast.events.first(),
                Some(xmermaid_parser::SequenceEvent::BlockStart { block, .. })
                    if matches!(block, xmermaid_parser::SequenceBlockKind::Loop)
            ),
            "expected a loop frame for {source}"
        );
    }
    let labeled = zenuml("zenuml\n  loop retry {\n    A->B: x\n  }");
    assert!(matches!(
        labeled.events.first(),
        Some(xmermaid_parser::SequenceEvent::BlockStart { label, .. }) if label == "loop retry"
    ));
    let while_frame = zenuml("zenuml\n  while (ready) {\n    A->B: x\n  }");
    assert!(matches!(
        while_frame.events.first(),
        Some(xmermaid_parser::SequenceEvent::BlockStart { label, .. }) if label == "while ready"
    ));
}

#[test]
fn nested_blocks_track_depth() {
    let ast = zenuml("zenuml\n  loop outer {\n    if (x) {\n      A->B: y\n    }\n  }");
    assert_eq!(
        ast.events
            .iter()
            .filter(|event| matches!(event, xmermaid_parser::SequenceEvent::BlockStart { .. }))
            .count(),
        2
    );
    assert_eq!(
        ast.events
            .iter()
            .filter(|event| matches!(event, xmermaid_parser::SequenceEvent::BlockEnd))
            .count(),
        2
    );
}

#[test]
fn unclosed_and_stray_braces_fail_closed() {
    let unclosed = parse("zenuml\n  if (x) {\n    A->B: y").unwrap_err();
    assert!(unclosed.to_string().contains("closed"), "{unclosed}");

    let stray = parse("zenuml\n  A->B: y\n  }").unwrap_err();
    assert!(stray.to_string().contains("control block"), "{stray}");

    let orphan_else = parse("zenuml\n  else {\n    A->B: y\n  }").unwrap_err();
    assert!(orphan_else.to_string().contains("if block"), "{orphan_else}");
}

#[test]
fn create_and_destroy_emit_sequence_lifecycle_events() {
    let ast = zenuml("zenuml\n  A->B: hi\n  destroy B\n  create C\n  A->C: again");
    let lifecycles: Vec<&xmermaid_parser::SequenceEvent> = ast
        .events
        .iter()
        .filter(|event| {
            matches!(
                event,
                xmermaid_parser::SequenceEvent::Create { .. } | xmermaid_parser::SequenceEvent::Destroy { .. }
            )
        })
        .collect();
    assert!(matches!(
        lifecycles[0],
        xmermaid_parser::SequenceEvent::Destroy { participant }
            if participant == "B"
    ));
    assert!(matches!(
        lifecycles[1],
        xmermaid_parser::SequenceEvent::Create { participant }
            if participant == "C"
    ));
    assert!(ast.participants.contains(&"C".to_string()));
}

#[test]
fn create_participant_form_registers_the_column() {
    let ast = zenuml("zenuml\n  create participant B\n  A->B: hi");
    assert!(ast.participants.contains(&"B".to_string()));
    assert!(matches!(
        ast.events.first(),
        Some(xmermaid_parser::SequenceEvent::Create { participant })
            if participant == "B"
    ));
}

#[test]
fn destroy_unknown_participant_fails_closed() {
    let error = parse("zenuml\n  A->B: hi\n  destroy Missing").unwrap_err();
    assert!(error.to_string().contains("declared participant"), "{error}");
}

#[test]
fn create_requires_a_name() {
    let error = parse("zenuml\n  create").unwrap_err();
    assert!(error.to_string().contains("participant name"), "{error}");
}

#[test]
fn sequence_style_multi_arrow_forms_alias_call_and_return() {
    // `->>` / `-->>` (and longer head runs) are accepted aliases: calls stay
    // solid, returns stay dashed.
    let ast = zenuml("zenuml\n  A->>B: call\n  B-->>A: back");
    assert_eq!(ast.messages[0].kind, "call");
    assert_eq!(ast.messages[1].kind, "return");
    let long = zenuml("zenuml\n  A->>>B: overdrawn");
    assert_eq!(long.messages[0].kind, "call");
    assert_eq!(long.messages[0].to, "B");
}
