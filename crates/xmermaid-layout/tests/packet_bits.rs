mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{DiagramAst, parse};

const HEADER: &str = "---\ntitle: \"Register: phase 2\"\nconfig:\n  packet:\n    showBits: true\n    bitOrder: descending\n    bitsPerRow: 8\n---\n";
const BODY: &str = "packet\n0: \"Enable\" %% outside comment\n1-5: \"Payload %% inside\"\n+5: \"Boundary span\"\n+1: \"Tail\"";

#[test]
fn mirrored_rows_do_not_change_field_identity_or_width() {
    let ast = parse(&format!("{HEADER}{BODY}")).unwrap();
    let DiagramAst::Packet(packet) = &ast else {
        panic!("expected packet")
    };
    assert_eq!(packet.title, "Register: phase 2");
    assert_eq!(
        packet
            .fields
            .iter()
            .map(|f| (f.start, f.end))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 5), (6, 10), (11, 11)]
    );
    assert_eq!(packet.fields[1].label, "Payload %% inside");
    let cfg = config_for_ast(&ast);
    let descending = compute_layout(&ast, &cfg).packet.unwrap();
    let asc = parse(&format!("{HEADER}{BODY}").replace("descending", "ascending")).unwrap();
    let ascending = compute_layout(&asc, &cfg).packet.unwrap();
    for (d, a) in descending.fields.iter().zip(&ascending.fields) {
        assert_eq!((&d.label, d.start, d.end), (&a.label, a.start, a.end));
        for (d, a) in d.segments.iter().zip(&a.segments) {
            assert_eq!((d.y, d.width, d.height), (a.y, a.width, a.height));
            assert!((d.x + a.x + d.width - 2.0 * cfg.padding - 8.0 * 18.0).abs() < 0.01);
        }
    }
    assert_eq!(descending.fields[2].segments.len(), 2);
    assert_eq!(descending.fields[0].segments[0].x, cfg.padding + 7.0 * 18.0);
}

#[test]
fn packet_header_and_ranges_fail_closed_on_ambiguity_or_abuse() {
    for change in [
        "bitsPerRow: 0",
        "bitsPerRow: 8.5",
        "bitsPerRow: 129",
        "bitsPerRow: 8\n    bitsPerRow: 8",
        "bitWidth: 8",
        "themeVariables: url(https://example.invalid)",
        "bitsPerRow: [8]",
    ] {
        assert!(
            parse(&format!("{HEADER}{BODY}").replace("bitsPerRow: 8", change)).is_err(),
            "{change}"
        );
    }
    for text in [
        "packet\n7-1: \"Backwards\"",
        "packet\n0-2: \"A\"\n2: \"Duplicate\"",
        "packet\n0-4294967294: \"Too large\"",
        "packet\n+0: \"Empty\"",
        "packet\n0: \"Open",
        "packet\n+2: \"A\":::style",
        "packet\n0: \"A\" garbage",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
    assert!(parse(&format!("{HEADER}packet\ntitle conflicting\n+1: \"A\"")).is_err());
}

#[test]
fn start_color_belongs_to_visual_start_of_each_word_segment() {
    let src = "---\nconfig:\n  themeVariables:\n    packet:\n      startByteColor: '#17A'\n  packet:\n    bitsPerRow: 8\n    bitOrder: descending\n---\npacket\n0: \"Single\"\n1-10: \"Split\"";
    let ast = parse(src).unwrap();
    let cfg = config_for_ast(&ast);
    let chart = compute_layout(&ast, &cfg).packet.unwrap();
    let leading = |p: &xmermaid_layout::PacketLayout| {
        p.bit_labels
            .iter()
            .filter(|b| b.leading)
            .map(|b| b.bit)
            .collect::<Vec<_>>()
    };
    assert_eq!(chart.leading_bit_color.as_deref(), Some("#1177aa"));
    assert_eq!(leading(&chart), [0, 7, 10]);
    let asc = parse(&src.replace("descending", "ascending")).unwrap();
    assert_eq!(
        leading(&compute_layout(&asc, &cfg).packet.unwrap()),
        [0, 1, 8]
    );
    let silent = parse(&src.replace("    bitOrder: descending", "    showBits: false")).unwrap();
    assert!(
        compute_layout(&silent, &cfg)
            .packet
            .unwrap()
            .bit_labels
            .is_empty()
    );
    for invalid in [
        "transparent",
        "currentColor",
        "'red;stroke:green'",
        "'#1234'",
        "url(https://example.invalid)",
    ] {
        assert!(parse(&src.replace("'#17A'", invalid)).is_err(), "{invalid}");
    }
}
