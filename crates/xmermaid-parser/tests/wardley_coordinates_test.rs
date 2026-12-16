
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn wardley_beta_coordinates_are_visibility_then_evolution() {
    let DiagramAst::Wardley(map) = parse("wardley-beta\nanchor Customer [0.85, 0.15]\ncomponent Platform [0.25, 0.70]\nCustomer -> Platform\nevolve Platform 0.92").unwrap() else {
        panic!("expected Wardley");
    };
    assert_eq!((map.components[0].x, map.components[0].y), (0.15, 0.85));
    assert_eq!((map.components[1].x, map.components[1].y), (0.70, 0.25));
    assert_eq!((map.dependencies[0].from.as_str(), map.dependencies[0].to.as_str()), ("Customer", "Platform"));
    assert_eq!(map.evolutions[0].x, 0.92);
}

#[test]
fn wardley_native_keeps_its_existing_xy_order() {
    let DiagramAst::Wardley(map) = parse("wardley\nanchor Customer [0.85, 0.15]\ncomponent Platform [0.25, 0.70]\nCustomer -> Platform").unwrap() else {
        panic!("expected Wardley");
    };
    assert_eq!((map.components[0].x, map.components[0].y), (0.85, 0.15));
    assert_eq!((map.components[1].x, map.components[1].y), (0.25, 0.70));
}

#[test]
fn wardley_beta_comments_do_not_cut_quoted_names_or_labels() {
    let DiagramAst::Wardley(map) = parse(r#"wardley-beta
title "SLA %% internal" %% trailing
anchor "SLA %% target" [0.9, 0.2] %% anchor
component "Review %% continued" [0.4, 0.73] %% component
"SLA %% target" -> "Review %% continued" %% link
"#).unwrap() else { panic!("expected Wardley"); };
    assert_eq!(map.title, "SLA %% internal");
    assert_eq!(map.components[0].id, "SLA %% target");
    assert_eq!(map.dependencies[0].to, "Review %% continued");
}

#[test]
fn wardley_beta_reports_the_correct_invalid_axis_and_rejects_missing_endpoints() {
    let visibility = parse("wardley-beta\ncomponent A [1.1, 0.2]").unwrap_err().to_string();
    let evolution = parse("wardley-beta\ncomponent A [0.9, -0.2]").unwrap_err().to_string();
    assert!(visibility.contains("visibility"), "{visibility}");
    assert!(evolution.contains("evolution"), "{evolution}");
    assert!(parse("wardley-beta\ncomponent A [0.9, 0.2]\nA -> Ghost").is_err());
}
