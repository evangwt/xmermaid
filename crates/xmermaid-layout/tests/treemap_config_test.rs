use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::parse;

#[test]
fn genuine_200_unit_padding_changes_frame_not_relative_sibling_weights() {
    let padded = include_str!("treemap-config-5.mmd");
    let original = padded.split_once("\n---\n").unwrap().1;
    let a = compute_layout(&parse(original).unwrap(), &LayoutConfig::default());
    let b = compute_layout(&parse(padded).unwrap(), &LayoutConfig::default());
    let original_padding = LayoutConfig::default().padding;
    let shift = 200.0 - original_padding;
    assert_eq!(b.dimensions.width, a.dimensions.width + 2.0 * shift);
    assert_eq!(b.dimensions.height, a.dimensions.height + 2.0 * shift);
    let old = a.treemap.unwrap();
    let new = b.treemap.unwrap();
    for (before, after) in old.nodes.into_iter().zip(new.nodes) {
        assert_eq!(before.label, after.label);
        assert_eq!(before.value, after.value);
        assert_eq!(before.bounds.width, after.bounds.width);
        assert_eq!(before.bounds.height, after.bounds.height);
        assert!((before.bounds.x + shift - after.bounds.x).abs() < 0.0001);
        assert!((before.bounds.y + shift - after.bounds.y).abs() < 0.0001);
    }
}

#[test]
fn formatting_and_forest_options_keep_unchanged_native_numbers() {
    for (source, format, value, name) in [
        (include_str!("treemap-config-6.mmd"), "$0,0", 700000.0, "Salaries"),
        (include_str!("treemap-config-7.mmd"), "$.1%", 0.35, "Company A"),
    ] {
        let layout = compute_layout(&parse(source).unwrap(), &LayoutConfig::default());
        let tree = layout.treemap.unwrap();
        assert_eq!(tree.options.unwrap().value_format.as_deref(), Some(format));
        assert_eq!(tree.nodes.iter().find(|cell| cell.label == name).unwrap().value, value);
    }
    let forest = compute_layout(
        &parse(include_str!("treemap-config-4.mmd")).unwrap(), &LayoutConfig::default(),
    );
    assert!(forest.treemap.unwrap().options.unwrap().forest);
}

#[test]
fn rejects_other_config_trees_instead_of_ignoring_or_loading_them() {
    for invalid in [
        "config:\n  treemap:\n    diagramPadding: 1200",
        "config:\n  treemap:\n    diagramPadding: replace()",
        "config:\n  treemap:\n    diagramPadding: 4\n    diagramPadding: 5",
        "config:\n  treemap:\n    valueFormat: <img>",
        "config:\n  treemap:\n    valueFormat: .9%",
        "config:\n  treemap:\n    valueFormat: '$.1%'\n  themeCSS: 'url(about:blank)'",
        "config: { treemap: { diagramPadding: 200 } }",
        "config:\n  theme: external-custom-theme",
        "config:\n  theme: forest\n      treemap:\n        diagramPadding: 200",
    ] {
        assert!(parse(&format!("---\n{invalid}\n---\ntreemap-beta\n\"Root\"\n    \"Leaf\": 5")).is_err(), "{invalid}");
    }
}
